//! Renders the fabrication Export panel with `dioxus-ssr`: a 4×4 Plait with a tiny
//! Gap as a Cut stencil on a
//! Cricut with PET 190 µm gives C02 errors, listed by severity with their
//! location, measured value and limit, and Fix buttons; Export is disabled
//! until the errors are fixed or forced. Also the Style panel's Tool picker
//! and the Design panel's Guides fieldset.

use dioxus::prelude::*;
use knotwork_core::{Design, GridSource};
use knotwork_format::Document;
use knotwork_geom::{Quantity, Style};
use knotwork_studio::core::fab_export::{FabRun, FabState, PurposeChoice};
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::canvas::Shared;
use knotwork_studio::ui::ctl::Ctl;
use knotwork_studio::ui::export::use_output;
use knotwork_studio::ui::fab_export::FabExport;

fn document() -> Document {
    let style = Style { gap: Quantity::mm(0.3), ..Style::default() };
    let mut d = Document::new(Design::grid(GridSource::new(4, 4)), style);
    d.meta.title = Some("plait".into());
    d
}

fn state() -> FabState {
    let mut s = FabState::default();
    s.set_purpose(PurposeChoice::CutStencil);
    assert!(s.set_profile("cricut_12x12"));
    assert!(s.set_material("pet_190"));
    s
}

#[component]
fn Root() -> Element {
    use_context_provider(|| Ctl::new(Session::new(document())));
    use_context_provider(knotwork_platform::Platform::memory);
    let out = use_output();
    use_hook(move || {
        let mut fab = out.fab;
        fab.set(state());
    });
    let initial = use_hook(|| {
        let doc = document();
        let knot = doc.design.weave().unwrap();
        Shared(std::rc::Rc::new(FabRun::new(&knot, &doc, &state(), (1, 1), None).finish().unwrap()))
    });
    rsx! { FabExport { initial } }
}

/// Whether an element with `data-testid="{testid}"` carries the class token
/// `class` (token membership, so added utility classes cannot break it).
fn has_class(html: &str, testid: &str, class: &str) -> bool {
    let marker = format!("data-testid=\"{testid}\"");
    html.match_indices(&marker).any(|(i, _)| {
        let start = html[..i].rfind('<').unwrap_or(0);
        let end = html[i..].find('>').map_or(html.len(), |e| i + e);
        html[start..end]
            .split("class=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .is_some_and(|c| c.split_whitespace().any(|t| t == class))
    })
}

#[test]
fn stencil_panel_lists_c02_with_fix_buttons() {
    let mut dom = VirtualDom::new(Root);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    // Profile, Material (with confidence badge) and Tool pickers.
    assert!(html.contains("id=\"export-profile\"") && html.contains("Cricut"), "profile");
    assert!(html.contains("id=\"export-material\"") && html.contains("Mylar/PET film 0.19 mm"), "material");
    assert!(has_class(&html, "badge", "conf-C"), "confidence badge");
    assert!(html.contains("id=\"export-tool\""), "tool picker");
    // Stencil settings with the Calibrate… entry.
    for id in ["st-margin", "st-pencil", "st-reg", "calibrate-pencil", "calibrate-tear"] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{id}");
    }
    // Validation: errors grouped, C02 with its location, measured vs limit, Fix buttons.
    assert!(html.contains(">Errors ("), "{html}");
    assert!(html.contains("data-code=\"C02\""));
    assert!(html.contains("Bridges are too narrow"), "C02 group diagnosis");
    assert_eq!(html.matches("data-code=\"C02\"").count(), 1, "one representative Bridge");
    assert!(html.contains("Bridge at Crossing"), "location");
    assert!(html.contains("limit 1"), "measured vs limit");
    assert!(html.contains("data-fix=\"scale_to_legal\"") && html.contains("Scale ×"), "Scale-to-legal Fix");
    assert!(html.contains("data-fix=\"widen_gap"), "Widen-Gap Fix");
    // The Stencil preview is drawn; Export waits for the errors.
    assert!(html.contains("<image") && html.contains("data:image/svg+xml"), "preview");
    assert!(html.contains("Preview — Stencil preview View"));
    let export = html.split("id=\"fab-export\"").nth(1).expect("export button");
    assert!(export.split('>').next().unwrap().contains("disabled"), "Export is disabled while errors remain");
    assert!(html.contains(">Force") || html.contains(" Force<"), "Force");
    assert!(html.contains("plait_cricut_12x12_"), "filename suggestion");
    assert!(!html.contains("{ $"), "no unfilled placeholders");
}

#[component]
fn Panels() -> Element {
    use_context_provider(|| Ctl::new(Session::new(document())));
    use_context_provider(knotwork_platform::Platform::memory);
    let out = use_output();
    use_hook(move || {
        out.restore_fab(&knotwork_platform::Platform::memory(), &document());
        let mut fab = out.fab;
        fab.set(FabState { tool: Some("gouge_8".into()), ..FabState::default() });
    });
    rsx! {
        knotwork_studio::ui::fab_export::ToolWarnings {}
        knotwork_studio::ui::guides::GuidesPanel {}
    }
}

#[test]
fn tool_warnings_and_guides_panel_render() {
    let mut dom = VirtualDom::new(Panels);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("id=\"style-tool\"") && html.contains("Gouge 8 mm"), "{html}");
    // An 8 mm gouge cannot work the default Width: a K01 warning.
    assert!(html.contains("data-code=\"K01\""), "{html}");
    assert!(html.contains(">Guides<") && html.contains("Dimensions") && html.contains("Snap to Pivots and Dots"));
    assert!(html.contains("Add guide"));
}

#[component]
fn PendingTool() -> Element {
    let ctl = use_context_provider(|| Ctl::new(Session::new(document())));
    use_context_provider(knotwork_platform::Platform::memory);
    let out = use_output();
    use_hook(move || {
        let mut derived = ctl.derived;
        derived.write().scene_complete = false;
        let mut fab = out.fab;
        fab.set(FabState { tool: Some("gouge_8".into()), ..FabState::default() });
    });
    rsx! { knotwork_studio::ui::fab_export::ToolWarnings {} }
}

#[test]
fn provisional_tool_geometry_shows_pending_without_issues_or_success() {
    let mut dom = VirtualDom::new(PendingTool);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("role=\"status\""), "{html}");
    assert!(!html.contains("text-success") && !html.contains("data-code=\"K01\""), "{html}");
    let doc = knotwork_studio::core::doc::DocState::new(document());
    let mut derived = knotwork_studio::core::derive::Derived::default();
    derived.derive_sync(&doc, knotwork_studio::core::derive::ViewChoice::Finished);
    assert!(knotwork_studio::ui::fab_export::tool_scene_current(&derived, &doc));
    let mut changed = doc.clone();
    changed.style_rev += 1;
    assert!(!knotwork_studio::ui::fab_export::tool_scene_current(&derived, &changed));
    changed = doc.clone();
    changed.design_rev += 1;
    assert!(!knotwork_studio::ui::fab_export::tool_scene_current(&derived, &changed));
    derived.glyph_for += 1;
    assert!(!knotwork_studio::ui::fab_export::tool_scene_current(&derived, &doc));
}
