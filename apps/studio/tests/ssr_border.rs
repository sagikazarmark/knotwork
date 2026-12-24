//! SSR checks of the Border and Capsule editors.

use dioxus::prelude::*;
use knotwork_format::Document;
use knotwork_studio::core::borders::{BorderAction, BorderSpec, CornerChoice, PathKind};
use knotwork_studio::core::state::{Action, Session};
use knotwork_studio::ui::ctl::Ctl;

fn render(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn rectangle() -> Document {
    BorderSpec { corner: CornerChoice::Unit, ..BorderSpec::default() }.document().unwrap()
}

#[component]
fn BorderRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(rectangle())));
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        knotwork_studio::ui::canvas::Canvas {}
        knotwork_studio::ui::border::BorderPanel {}
    }
}

#[test]
fn border_panel_renders_path_unit_corner_and_fit() {
    let html = render(BorderRoot);
    assert!(html.contains("Rectangle Border, 22 Units, 4 corners"), "the label");
    assert!(html.contains("id=\"border-rect-w\"") && html.contains("id=\"border-rect-h\""));
    // The inline Unit editor: a 2 × 2 Grid has 4 editable Pivots and 4 cells.
    assert_eq!(html.matches("id=\"unit-pivot-").count(), 4);
    assert_eq!(html.matches("id=\"unit-cell-").count(), 4);
    // The dedicated Corner unit has its own editor.
    assert_eq!(html.matches("id=\"corner-pivot-").count(), 4);
    assert!(html.contains("id=\"border-corner-unit\""));
    // Fit candidates with millimetres at the default 10 mm cell.
    assert!(html.contains("id=\"border-fit-auto\""));
    assert!(html.contains("data-repeats=\"22\""), "the exact fit is a candidate");
    assert!(html.contains("22 Units, stretch 0 %: one Unit 20 mm of 520 mm"), "{html}");
    // A closed path has no open ends.
    assert!(!html.contains("id=\"border-end-start\""));
    assert!(!html.contains("{ $"), "no unfilled placeholders");
}

#[component]
fn StraightRoot() -> Element {
    let doc = BorderSpec { kind: PathKind::Straight, ..BorderSpec::default() }.document().unwrap();
    let ctl = use_context_provider(|| Ctl::new(Session::new(doc)));
    use_context_provider(knotwork_platform::Platform::memory);
    use_hook(move || ctl.act(Action::Border(BorderAction::DrawPath(false))));
    rsx! { knotwork_studio::ui::border::BorderPanel {} }
}

#[test]
fn an_open_border_offers_end_terminations_and_shows_path_drawing() {
    let html = render(StraightRoot);
    assert!(html.contains("id=\"border-end-start\"") && html.contains("id=\"border-end-end\""));
    assert!(html.contains("Zoomorph") && html.contains("Loop"));
    assert!(html.contains("id=\"border-path-finish\""), "the path being drawn has its controls");
}

/// A 4 × 2 Grid open on the east with its east half made a Capsule and
/// placed twice east of it, the second mirrored.
fn placed() -> Document {
    use knotwork_core::{Border, Cell, Design, GridSource, Pivot, Placement, Side, SideSet};
    use knotwork_studio::core::capsules::{make_op, place_op};
    let mut g = GridSource::new(4, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let mut doc = Document::new(Design::grid(g), knotwork_geom::Style::default());
    let cells = [Cell::new(2, 0), Cell::new(3, 0), Cell::new(2, 1), Cell::new(3, 1)].into();
    make_op(&doc.design, &cells).unwrap().0.apply(&mut doc).unwrap();
    for (x, mirror) in [(8, false), (12, true)] {
        let at = Placement { anchor: Pivot::new(x, 0), rotate: 0, mirror };
        place_op(&doc.design, "capsule-1", at).unwrap().apply(&mut doc).unwrap();
    }
    doc
}

#[component]
fn CapsuleRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(placed())));
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        knotwork_studio::ui::canvas::Canvas {}
        knotwork_studio::ui::capsule::CapsulePanel {}
    }
}

#[test]
fn capsule_panel_lists_the_library_and_placements_and_the_canvas_outlines_them() {
    // Canvas effects use desktop timers when the resource is polled.
    #[cfg(feature = "desktop")]
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    #[cfg(feature = "desktop")]
    let _guard = runtime.enter();
    let mut dom = VirtualDom::new(CapsuleRoot);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("id=\"capsule-make\""), "Make Capsule from selection");
    assert!(html.contains("data-capsule=\"capsule-1\""), "the library row");
    assert!(html.contains("2 × 2 cells, 4 ports"));
    assert!(!html.contains("data:image/svg+xml"), "thumbnail work is deferred past the initial render");
    assert_eq!(html.matches("data-testid=\"placement-row\"").count(), 2);
    assert!(html.contains("“capsule-1” at row 1, column 7, 0°, mirrored"), "{html}");
    assert!(html.contains("Ports: 2 of 4 joined"));
    assert_eq!(html.matches("class=\"placed-capsule\"").count(), 2, "outlined on the canvas");
    assert!(!html.contains("{ $"), "no unfilled placeholders");
    let settled = pollster::block_on(async {
        // Pump executor turns rather than sleeping or rebuilding the root.
        // Bound the attempts so a broken resource fails instead of hanging.
        for _ in 0..32 {
            knotwork_studio::ui::ctl::yield_frame().await;
            dom.process_events();
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            let html = dioxus_ssr::render(&dom);
            if html.contains("data:image/svg+xml") {
                return html;
            }
        }
        panic!("Capsule thumbnail did not settle: {}", dioxus_ssr::render(&dom));
    });
    assert!(settled.contains("<img") && settled.contains("data:image/svg+xml"), "the lazy thumbnail completes");
    assert_eq!(settled.matches("data-testid=\"placement-row\"").count(), 2);
    assert_eq!(settled.matches("class=\"placed-capsule\"").count(), 2);
}

#[component]
fn LeftoversRoot() -> Element {
    use knotwork_core::{Design, Half, PolarSource};
    let doc = Document::new(Design::polar(PolarSource::annulus(6, Half::int(2))), knotwork_geom::Style::default());
    let ctl = use_context_provider(|| Ctl::new(Session::new(doc)));
    use_context_provider(knotwork_platform::Platform::memory);
    use_hook(move || {
        ctl.act(Action::SetSandbox(true));
        ctl.act(Action::SetCutKind(knotwork_studio::core::sandbox::CutKind::Zoomorph));
    });
    rsx! {
        knotwork_studio::ui::sources::SourcePanel {}
        knotwork_studio::ui::free::SandboxFieldset {}
    }
}

#[test]
fn polar_designs_resize_and_the_cut_tool_offers_every_termination() {
    let html = render(LeftoversRoot);
    assert!(
        html.contains("id=\"source-a\"") && html.contains("id=\"source-b\"") && html.contains("id=\"source-resize\"")
    );
    assert!(html.contains("value=\"6\"") && html.contains("value=\"2\""), "sectors × rings");
    for k in ["point", "loop", "merge", "zoomorph"] {
        assert!(html.contains(&format!("id=\"cut-kind-{k}\"")), "{k}");
    }
    assert!(html.contains("id=\"cut-glyph\""), "a Zoomorph asks for its glyph id");
}
