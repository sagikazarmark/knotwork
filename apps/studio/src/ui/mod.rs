//! Dioxus components. The root provides one [`Ctl`] (Session + Derived
//! signals) above the Router, so the Editor's Document, zoom and undo history
//! survive route changes; the Editor and its modal routes share one layout,
//! so the shell itself stays mounted under a dialog.
//!
//! With the `wasm-split` feature (web release builds, docs/web-release.md)
//! the Router derive wraps every route in a lazily loaded wasm module whose
//! generated loader functions are not snake case.
#![cfg_attr(feature = "wasm-split", allow(non_snake_case))]

// --- accessibility & i18n ---
pub mod a11y;
pub mod canvas;
pub mod ctl;
pub mod design_panel;
pub mod editor;
pub mod free;
pub mod guides;
pub mod help;
pub mod icons;
pub mod prefs;
pub mod pwa;
pub mod settings;
// --- document & sharing ---
pub mod import;
pub mod lifecycle;
pub mod new_document;
pub mod random;
pub mod share;
pub mod templates;
// --- appearance & output ---
pub mod export;
pub mod fab_export;
pub mod playback;
pub mod print;
pub mod studio;
pub mod style_panel;
pub mod validity;
pub mod views;
pub mod wizards;
// --- pen/touch, underlay, layers, overrides, Polar and lattice Sources ---
pub mod layers;
pub mod sources;
// --- Borders and Capsules ---
pub mod border;
pub mod capsule;
// --- Pattern packs, lessons, exercises and corpus ---
pub mod corpus;
pub mod exercise;
pub mod learn;
pub mod learn_lists;
pub mod lesson;
pub mod pack_manager;
pub mod packs;
pub mod worksheet;
// --- Art ---
pub mod art;

use dioxus::prelude::*;

use ctl::Ctl;
use editor::EditorShell;

/// The app's one stylesheet: generated from `style.css` at the
/// crate root by `just build-assets`, which `@import`s the
/// hand-written `assets/*.css` into their cascade layers. Nothing else is
/// linked, so the layer order cannot drift and the CSP stays `'self'`.
#[used]
static STYLE: Asset = asset!("/assets/style.css", AssetOptions::css().with_static_head(true).with_minify(false));

/// Routes. The Editor is the main page; New, Templates, Learn, Packs, Export,
/// Print, Settings and the Worksheet are dialogs over it, leaves of
/// `EditorLayout`, which keeps the editor shell mounted while the dialog in
/// its `Outlet` comes and goes. Help, for
/// reading, is a full page. With `wasm-split` only the leaves are lazily
/// loaded; the layout, and so the shell, is in the main module. A local
/// suspense boundary isolates those loaders from the shell's retained DOM.
#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(EditorLayout)]
        #[route("/")]
        Editor {},
        #[route("/templates")]
        Templates {},
        #[route("/new")]
        NewDocument {},
        #[route("/learn")]
        Learn {},
        #[route("/packs")]
        Packs {},
        #[route("/export")]
        Export {},
        #[route("/print")]
        Print {},
        #[route("/settings")]
        Settings {},
        #[route("/worksheet")]
        Worksheet {},
    #[end_layout]
    #[route("/help")]
    Help {},
}

/// The root component.
#[component]
pub fn App() -> Element {
    // --- document & sharing --- the Platform in context; DocHost
    // sets the window title, runs autosave and shows prompts over every route.
    let platform = use_context_provider(knotwork_platform::Platform::detect);
    // --- accessibility & i18n --- Prefs → language, numbers, theme before the
    // first string is rendered.
    let prefs = use_context_provider(|| prefs::PrefsCtl::load(Some(platform.clone())));
    // Merge the bundled and installed Pattern packs' messages.
    use_context_provider(|| packs::PacksCtl::load(platform.clone()));
    use_context_provider(Ctl::empty);
    new_document::use_creation_provider();
    use_context_provider(|| learn::LearnCtl::new(None, None));
    // Offline and updates: registers the service worker on web release builds.
    pwa::use_pwa_provider();
    a11y::use_a11y_script();
    canvas::use_wheel_guard();
    use_effect(move || {
        let js = prefs.prefs.read().document_js(prefs.lang());
        let _ = document::eval(&js);
    });
    // Start-up `format!` canary (tests/e2e/prefs.ts): built in the main
    // module before any route module has loaded, with the two-placeholder
    // template (`{}{}`) that dx's splitter used to zero there
    // (docs/web-release.md, apps/studio/build.rs). `black_box` keeps the
    // arguments from being folded into the template.
    let boot = use_hook(|| format!("{}{}", std::hint::black_box("knot."), std::hint::black_box("boot")));
    rsx! {
        if cfg!(all(feature = "desktop", not(target_arch = "wasm32"))) {
            document::Stylesheet { href: STYLE }
        }
        document::Meta { name: "knot-boot", content: boot }
        lifecycle::DocHost {
            a11y::Announcer {}
            pwa::UpdateBar {}
            Router::<Route> {}
        }
    }
}

/// The layout of the Editor and its modal routes: the shell once, and the
/// current route's dialog (nothing on `/`) in the `Outlet` over it. Going
/// `/` ↔ `/export` ↔ `/print` only swaps the Outlet, so the canvas DOM, the
/// panels' local state and the dialog's opener all stay put.
///
/// The boundary must wrap only the Outlet: a cold wasm-split route suspends
/// while its module loads. Letting that reach the root suspense boundary
/// detaches and recreates the shell's real DOM, even though its component
/// state survives. Keeping the shell outside preserves native drafts,
/// disclosures, scroll positions and focus-return elements as well.
#[component]
fn EditorLayout() -> Element {
    rsx! {
        new_document::CreationRouteBridge {}
        Shell {}
        SuspenseBoundary {
            fallback: |_| rsx! {
                div { class: "fixed bottom-4 start-1/2 -translate-x-1/2 z-50 alert bg-base-100 shadow-lg w-auto", role: "status",
                    {crate::i18n::t("route-loading")}
                }
            },
            Outlet::<Route> {}
        }
    }
}

/// Home until a Document is adopted, then the editor shell.
#[component]
fn Shell() -> Element {
    if !ctl::use_ctl().has_document() {
        return rsx! { new_document::Home {} };
    }
    rsx! { EditorShell {} }
}

/// `/`: the Editor — all of it is the layout's shell.
#[component]
pub fn Editor() -> Element {
    rsx! {}
}

/// `/templates`: the Templates dialog over the editor shell.
#[component]
pub fn Templates() -> Element {
    rsx! { new_document::NewDocumentDialog { templates: true } }
}

#[component]
pub fn NewDocument() -> Element {
    rsx! { new_document::NewDocumentDialog { templates: false } }
}

#[component]
pub fn Learn() -> Element {
    let nav = navigator();
    rsx! { lifecycle::Modal { title: crate::i18n::t("studio-learn"), size: lifecycle::ModalSize::Large,
        onclose: move |_| { nav.push(Route::Editor {}); },
        learn_lists::LessonList {} learn_lists::ExerciseList {} corpus::CorpusBrowser {}
    } }
}

/// `/packs`: the Pattern-pack dialog over the editor shell.
#[component]
pub fn Packs() -> Element {
    rsx! { pack_manager::PacksDialog {} }
}

/// `/export`: the Export dialog over the editor shell.
#[component]
pub fn Export() -> Element {
    if !ctl::use_ctl().has_document() {
        return rsx! {};
    }
    rsx! { design_panel::ResolveResize { onclose: move |_| { navigator().push(Route::Editor {}); }, export::ExportDialog {} } }
}

/// `/print`: the Print dialog over the editor shell.
#[component]
pub fn Print() -> Element {
    if !ctl::use_ctl().has_document() {
        return rsx! {};
    }
    rsx! { design_panel::ResolveResize { onclose: move |_| { navigator().push(Route::Editor {}); }, print::PrintDialog {} } }
}

/// `/settings`: the Settings dialog, over the shell of
/// `EditorLayout`, so a preference's effect is seen as it is set.
#[component]
pub fn Settings() -> Element {
    rsx! { settings::SettingsDialog {} }
}

/// `/help`: first edit, shortcuts, glossary, learning and licences.
#[component]
pub fn Help() -> Element {
    rsx! { help::HelpPage {} }
}

/// `/worksheet`: the Worksheet dialog over the active editor.
#[component]
pub fn Worksheet() -> Element {
    if !ctl::use_ctl().has_document() {
        return rsx! {};
    }
    rsx! { worksheet::WorksheetDialog {} }
}
