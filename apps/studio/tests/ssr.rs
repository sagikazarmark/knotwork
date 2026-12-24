//! Renders the whole app to HTML with `dioxus-ssr` (no browser) and checks the
//! Editor's structure: one `<path>` per DisplayList item of the start Document
//! inside an `<svg viewBox>`, and the status bar values;
//! and that the modal routes draw their dialog over the same shell.

use std::rc::Rc;

use dioxus::history::{History, MemoryHistory, provide_history_context};
use dioxus::prelude::*;
use knotwork_studio::core::derive::{Derived, ViewChoice};
use knotwork_studio::core::state::Session;

fn render_app() -> String {
    #[derive(Clone, Routable, PartialEq)]
    enum TestRoute {
        #[route("/")]
        Surface {},
    }
    #[component]
    fn Surface() -> Element {
        rsx! { knotwork_studio::ui::studio::EditorShell {} }
    }
    fn root() -> Element {
        let platform = use_context_provider(knotwork_platform::Platform::memory);
        use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
        use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
        use_context_provider(|| knotwork_studio::ui::ctl::Ctl::new(Session::default()));
        use_context_provider(|| knotwork_studio::ui::learn::LearnCtl::new(None, None));
        rsx! { knotwork_studio::ui::lifecycle::DocHost { Router::<TestRoute> {} } }
    }
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The app with its Router started at `path` (the Router takes the history
/// from context; without one it starts at `/`).
fn render_app_at(path: &'static str) -> String {
    #[component]
    fn At(path: &'static str) -> Element {
        use_hook(|| provide_history_context(Rc::new(MemoryHistory::with_initial_path(path)) as Rc<dyn History>));
        rsx! { knotwork_studio::ui::App {} }
    }
    let mut dom = VirtualDom::new_with_props(At, AtProps { path });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn editor_renders_plait_2x3_from_the_display_list() {
    let html = render_app();
    // The start Document is the plait-2x3 fixture.
    let s = Session::default();
    let g = s.grid().unwrap();
    assert_eq!((g.cols, g.cell_rows()), (2, 3));
    let mut d = Derived::default();
    d.derive_sync(&s.doc, ViewChoice::Finished);
    let lists = d.lists.as_deref().unwrap();
    let main_items = lists.main.list.len();
    let overlay_items = lists.overlay.as_ref().map_or(0, |(o, _)| o.list.len());

    let canvas = html.split("data-testid=\"canvas-wrap\"").nth(1).expect("canvas wrapper");
    let canvas = canvas.split("<svg").nth(1).expect("canvas SVG").split("</svg>").next().unwrap();
    assert!(canvas.contains("viewBox=\""), "canvas SVG has a viewBox in mm");
    assert!(html.contains("role=\"application\""), "canvas wrapper is an application region");
    let strands_layer = canvas.split("class=\"strands\"").nth(1).expect("strands layer");
    let strands_layer = strands_layer.split("class=\"construction-overlay\"").next().unwrap();
    assert_eq!(strands_layer.matches("<path").count(), main_items, "one <path> per DisplayItem");
    assert_eq!(canvas.matches("<path").count(), main_items + overlay_items);
    assert!(canvas.contains("data-strand=\"0\""), "Strand groups carry their index");
    assert!(canvas.contains("id=\"crossing-0\""), "DisplayItem ids are kept");

    // Status bar: 1 Strand (gcd(2,3)), Alternating, 7 Crossings · 9 Regions.
    assert!(html.contains("1 Strand"), "strand count");
    let status = html.split("data-testid=\"statusbar\"").nth(1).expect("status strip");
    assert!(status.split("</footer>").next().unwrap().contains(concat!("v", env!("CARGO_PKG_VERSION"))));
    let badge = status.split("data-testid=\"badge\"").nth(1).expect("Validity badge");
    assert!(badge.split("</button>").next().unwrap().ends_with(">Alternating"), "Validity badge text");
    assert!(html.contains("7 Crossings · 9 Regions"), "counts");
    assert!(html.contains("2 by 3 Grid; 1 Strand; Alternating"), "canvas summary");
    // Toolbar and panels.
    assert!(html.contains("role=\"toolbar\""));
    let rail = html.split("data-testid=\"toolbar\"").nth(1).expect("tool rail");
    let break_tool = rail.split("</button>").next().unwrap();
    assert!(break_tool.contains("data-tool-kind=\"tool-break\""));
    assert!(break_tool.contains("aria-pressed=true"), "the Break tool is pressed: {break_tool}");
    assert!(html.contains("Opened Document"), "history panel");
    assert!(!html.contains("role=\"dialog\""), "nothing modal on /");
}

/// The dialog routes are leaves of the Editor's layout: the page
/// holds one editor shell and the dialog, so the shell's DOM is not rebuilt
/// when a dialog opens or closes.
#[test]
fn content_routes_render_over_home_without_creating_a_document() {
    for (path, title) in [
        ("/templates", "New Document"),
        ("/new", "New Document"),
        ("/learn", "Learning"),
        ("/packs", "Packs"),
        ("/settings", "Settings"),
    ] {
        let html = render_app_at(path);
        assert_eq!(html.matches("role=\"application\"").count(), 0, "{path}: no canvas on Home");
        assert_eq!(html.matches("class=\"modal modal-open\"").count(), 1, "{path}: one modal layer");
        let dialog = html.split("aria-modal=\"true\"").nth(1).unwrap_or_else(|| panic!("{path}: a modal dialog"));
        assert!(dialog.contains(title), "{path}: the dialog is titled {title}");
        // The dialog comes after the shell in the layout, not inside it.
        let shell_at = html.find("data-testid=\"document-home\"").unwrap();
        let modal_at = html.find("class=\"modal modal-open\"").unwrap();
        assert!(shell_at < modal_at, "{path}: the shell precedes the dialog");
    }
    // Help, for reading, is the one full page: no shell.
    let html = render_app_at("/help");
    assert!(!html.contains("role=\"application\""), "/help: a full page, no canvas");
    assert!(html.contains("Back to the Editor"), "/help: a way back");
    // About: the version, the code licence and the bundled
    // typeface's OFL notice — the copyright line and the licence text travel
    // with the font bytes the app ships (OFL §2).
    assert!(html.contains(concat!("Knotwork Studio ", env!("CARGO_PKG_VERSION"))), "/help: the version");
    assert!(html.contains("MIT licence or the Apache licence 2.0"), "/help: the code licence");
    assert!(html.contains("Atkinson Hyperlegible Next"), "/help: the typeface by name");
    assert!(
        html.contains("Copyright 2020-2024 The Atkinson Hyperlegible Next Project Authors"),
        "/help: the OFL copyright line"
    );
    assert!(html.contains("SIL OPEN FONT LICENSE Version 1.1"), "/help: the licence text");
    assert!(html.contains(knotwork_fonts::SHA256), "/help: the file's hash");
}
