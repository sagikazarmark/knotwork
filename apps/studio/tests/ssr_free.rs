//! SSR checks of the Free-graph, sandbox, Validity and playback panels.

use dioxus::prelude::*;
use knotwork_core::{Break, Design, EdgeRef, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::free;
use knotwork_studio::core::ops::Op;
use knotwork_studio::core::playback::PlaybackAction;
use knotwork_studio::core::state::{Action, Session};
use knotwork_studio::ui::ctl::{Ctl, use_ctl};

/// The tracer's triangle, built through the same commands the tools commit.
fn triangle() -> Document {
    let mut doc = free::new_document();
    let mut ids = Vec::new();
    for (x, y) in [(100.0, 30.0), (140.0, 100.0), (60.0, 100.0)] {
        let (op, id) = free::add_vertex(&doc.design, knotwork_studio::core::geometry::P2::new(x, y)).unwrap();
        op.apply(&mut doc).unwrap();
        ids.push(id);
    }
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        let (op, _) = free::add_edge(&doc.design, ids[a], ids[b]).unwrap();
        op.apply(&mut doc).unwrap();
    }
    doc
}

fn render(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn FreeRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(triangle())));
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        knotwork_studio::ui::canvas::Canvas {}
        knotwork_studio::ui::free::FreePanel {}
        knotwork_studio::ui::free::SandboxFieldset {}
        knotwork_studio::ui::validity::ValidityPanel {}
        knotwork_studio::ui::editor::ExplainList {}
    }
}

#[test]
fn free_graph_editor_renders_the_trefoil() {
    let html = render(FreeRoot);
    assert!(html.contains("data-vertices=\"0 1 2\""), "three vertices in the combined path");
    assert!(html.contains("data-edges=\"0 1 2\""), "three edges in the combined path");
    assert_eq!(html.matches("data-state=\"cross\"").count(), 1, "combined Cross glyphs");
    assert!(html.contains("class=\"artboard\""));
    assert!(html.contains("3 vertices, 3 edges"), "Free-graph counts");
    assert!(html.contains("Free graph, 3 vertices, 3 edges; 1 Strand; Alternating"), "canvas summary");
    assert!(html.contains("data-strand=\"0\""), "the knot is drawn");
    assert!(html.contains("This is the trefoil."), "Explain names it");
    assert!(html.contains("data-fact=\"fact-crossings-observed\""));
    assert!(html.contains("data-validity=\"alternating\"") && html.contains("✓ Alternating"));
    assert!(html.contains("Sandbox: Flip and Cut") && html.contains("id=\"free-relax\""));
    assert!(!html.contains("{ $"), "no unfilled placeholders");
}

#[test]
fn per_vertex_cusp_is_unavailable_but_preserves_the_document_override() {
    use std::{cell::RefCell, rc::Rc};
    fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
        let ctl = use_context_provider(|| {
            let mut document = triangle();
            knotwork_studio::core::overrides::vertex_cusp_op(&document, "v0", Some("ogee"))
                .apply(&mut document)
                .unwrap();
            let mut session = Session::new(document);
            session.editor.free_focus = Some(free::FreeHit::Vertex(knotwork_core::FreeVertexId(0)));
            Ctl::new(session)
        });
        *out.borrow_mut() = Some(ctl);
        rsx! { knotwork_studio::ui::layers::VertexCuspRow {} }
    }
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, out.clone());
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let select = html.split("<select").nth(1).unwrap().split('>').next().unwrap();
    assert!(select.contains("disabled"));
    assert!(select.contains("aria-describedby=\"vertex-cusp-note\""));
    assert!(html.contains("value=\"ogee\" selected"));
    assert!(html.contains("id=\"vertex-cusp-note\""));
    let ctl = out.borrow().unwrap();
    dom.in_runtime(|| {
        assert_eq!(
            knotwork_studio::core::overrides::vertex_cusp(&ctl.session.peek().doc.document, "v0").as_deref(),
            Some("ogee")
        );
        assert!(!ctl.session.peek().history.is_dirty());
    });
}

/// The triangle with one Crossing flipped, the sandbox on and that Crossing located.
fn flipped() -> Document {
    let mut doc = triangle();
    Op::SetFlips(vec![knotwork_studio::core::ops::FlipEdit {
        edge: EdgeRef::Free(knotwork_core::FreeEdgeId(1)),
        before: false,
        after: true,
    }])
    .apply(&mut doc)
    .unwrap();
    doc
}

#[component]
fn FlippedRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(flipped())));
    use_context_provider(knotwork_platform::Platform::memory);
    let ctl = use_ctl();
    use_hook(move || {
        ctl.act(Action::SetSandbox(true));
        ctl.act(Action::Locate(Some(knotwork_studio::core::state::Locate::Crossing(1))));
    });
    rsx! {
        knotwork_studio::ui::canvas::Canvas {}
        knotwork_studio::ui::validity::ValidityPanel {}
        knotwork_studio::ui::editor::ExplainList {}
    }
}

#[test]
fn validity_panel_shows_reasons_chips_and_fixes() {
    let html = render(FlippedRoot);
    assert!(html.contains("data-validity=\"non-alternating\""), "{html}");
    assert!(html.contains("⚠ Non-alternating"));
    assert!(html.contains("data-fact=\"fact-validity-flip\""), "reason Facts");
    assert!(html.contains("data-crossing=\"1\"") && html.contains("Crossing 2"), "a chip per violating Crossing");
    assert!(html.contains(">Remove Flip<"), "per-Crossing fix");
    assert!(html.contains("Remove all Flips (1)") && html.contains("Make weave Plain"));
    assert!(html.contains("Why not Global flip?"), "the disclosure");
    assert!(html.contains("class=\"flip-mark\""), "flipped Crossings are marked in the sandbox");
    assert!(html.contains("class=\"located\""), "the located Crossing is ringed");
    // Explain shows the located Crossing's facts first.
    let explain = html.split("Show the maths").last().unwrap_or(&html);
    let first = explain.split("data-fact=\"").nth(1).unwrap_or("");
    assert!(first.starts_with("fact-pass-over-region"), "{first}");
    assert!(html.contains("data-fact=\"fact-pass-flipped\""));
}

fn grid_with_breaks() -> Document {
    let mut d = Design::grid(GridSource::new(4, 3));
    d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
    Document::new(d, Style::default())
}

#[component]
fn PlaybackRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(grid_with_breaks())));
    use_context_provider(knotwork_platform::Platform::memory);
    let ctl = use_ctl();
    use_hook(move || {
        ctl.act(Action::SetReducedMotion(true));
        ctl.act(Action::Playback(PlaybackAction::Open));
        ctl.act(Action::Playback(PlaybackAction::Seek(3)));
        ctl.act(Action::Playback(PlaybackAction::SetMaths(true)));
    });
    rsx! { knotwork_studio::ui::playback::PlaybackPanel {} }
}

#[test]
fn playback_panel_draws_the_step_layers_and_controls() {
    let html = render(PlaybackRoot);
    assert!(html.contains("role=\"region\"") && html.contains("Construction playback"));
    assert!(html.contains("data-step=\"3\""));
    for layer in ["construction/dots", "construction/diagonals", "construction/extensions"] {
        assert!(html.contains(&format!("data-layer=\"{layer}\"")), "{layer}");
    }
    assert!(!html.contains("data-layer=\"construction/arches\""), "arches arrive at step 4");
    assert!(html.contains("Step 3 of 8: Extend"));
    assert!(html.contains("Extend the diagonals past the edge of the panel"));
    for c in ["Previous step", "Next step", "aria-label=\"Step\"", "Speed", "Loop", "Show the maths"] {
        assert!(html.contains(c), "{c}");
    }
    // Reduced motion: Play is disabled and the panel says why.
    assert!(html.contains("Reduced motion is on"));
    let play = html.split("id=\"playback-play\"").nth(1).unwrap_or("");
    assert!(play.split('>').next().unwrap_or("").contains("disabled"), "{play}");
}

#[component]
fn PlaybackHuRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(grid_with_breaks())));
    use_context_provider(knotwork_platform::Platform::memory);
    let ctl = use_ctl();
    use_hook(move || {
        ctl.act(Action::Playback(PlaybackAction::Open));
        ctl.act(Action::Playback(PlaybackAction::Seek(8)));
    });
    rsx! { knotwork_studio::ui::playback::PlaybackPanel {} }
}

#[test]
fn playback_step_eight_is_the_design_in_hungarian() {
    let html = knotwork_studio::i18n::with_lang(knotwork_studio::i18n::Lang::Hu, || render(PlaybackHuRoot));
    assert!(html.contains("8. lépés a 8-ból: Törés"), "{html}");
    assert!(html.contains("data-layer=\"construction/breaks\"") && html.contains("data-layer=\"finished/under-gaps\""));
}
