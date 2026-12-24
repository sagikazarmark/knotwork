//! Free-graph editing, the sandbox and the construction player through the
//! Session:
//! pointer gestures → commands → undo, the planarity guard, drags as one
//! entry, Relax determinism, Flips and Terminations with their Validity
//! fixes, and the player's announcements.

use knotwork_core::{Design, EdgeState, FreeVertexId, GridSource, KnownKnot, known_knot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::derive::{Derived, ViewChoice};
use knotwork_studio::core::explain::validity_key;
use knotwork_studio::core::free::{self, FreeHit};
use knotwork_studio::core::free_session::publication;
use knotwork_studio::core::geometry::P2;
use knotwork_studio::core::grid_tool::{Button, Input, Mods, PointerKind, Tool};
use knotwork_studio::core::playback::PlaybackAction;
use knotwork_studio::core::state::{Action, Fix, KeyName, Locate, Session};
use knotwork_studio::i18n::{Lang, with_lang};

const K: f64 = 96.0 / 25.4;

/// A Session with a viewport whose view box starts at list (0, 0), so a
/// list-mm point is at px = mm · K.
fn session(doc: Document) -> (Session, Derived) {
    let mut s = Session::new(doc);
    s.ui.reduced_motion = true;
    let sz = P2::new(4000.0, 4000.0);
    s.editor.viewport.size_px = sz;
    s.editor.viewport.zoom = 1.0;
    s.editor.viewport.centre = P2::new(sz.x / 2.0 / K, sz.y / 2.0 / K);
    let mut d = Derived::default();
    refresh(&mut s, &mut d);
    (s, d)
}

fn refresh(s: &mut Session, d: &mut Derived) {
    d.derive_sync(&s.doc, ViewChoice::Finished);
    s.editor.frame = d.lists.as_ref().and_then(|l| l.frame);
    let validity = d.knot.as_ref().map(|k| validity_key(k.validity()));
    s.finish_announcement(d.strand_count(), validity);
    let (o, c, h) = publication(s, d);
    s.publish_derived(o, c, h);
}

/// List mm of a scene-mm point.
fn list(s: &Session, scene: P2) -> P2 {
    P2::new(scene.x + s.editor.list_offset.x, scene.y + s.editor.list_offset.y)
}

fn input_down(mm: P2, button: Button, mods: Mods) -> Input {
    Input::Down { px: P2::new(mm.x * K, mm.y * K), mm, button, mods, pointer: PointerKind::Mouse, t_ms: 0.0 }
}

fn input_up(mm: P2, mods: Mods) -> Input {
    Input::Up { px: P2::new(mm.x * K, mm.y * K), mm, mods, t_ms: 10.0 }
}

fn input_move(mm: P2) -> Input {
    Input::Move { px: P2::new(mm.x * K, mm.y * K), mm, mods: Mods::default() }
}

/// A click at a scene-mm point; re-derives when the Document changed.
fn click_with(s: &mut Session, d: &mut Derived, scene: P2, button: Button, mods: Mods) -> bool {
    let mm = list(s, scene);
    let knot = d.knot.clone();
    s.pointer(input_move(mm), None, knot.as_deref(), 0.0);
    s.pointer(input_down(mm, button, mods), None, knot.as_deref(), 0.0);
    let changed = s.pointer(input_up(mm, mods), None, knot.as_deref(), 0.0);
    if changed {
        refresh(s, d);
    }
    changed
}

fn click(s: &mut Session, d: &mut Derived, scene: P2) -> bool {
    click_with(s, d, scene, Button::Primary, Mods::default())
}

fn act(s: &mut Session, d: &mut Derived, a: Action) -> bool {
    let knot = d.knot.clone();
    let r = s.act(a, knot.as_deref(), 0.0);
    refresh(s, d);
    r
}

fn key(s: &mut Session, d: &mut Derived, k: KeyName, mods: Mods) {
    let knot = d.knot.clone();
    s.key(k, mods, knot.as_deref(), 0.0);
    refresh(s, d);
}

const A: P2 = P2::new(100.0, 30.0);
const B: P2 = P2::new(140.0, 100.0);
const C: P2 = P2::new(60.0, 100.0);

/// The tracer gesture: three vertices, then an Edge chain round them.
fn draw_triangle() -> (Session, Derived) {
    let (mut s, mut d) = session(free::new_document());
    assert_eq!(s.editor.tool, Tool::AddVertex, "a Free graph opens with Add vertex");
    for p in [A, B, C] {
        assert!(click(&mut s, &mut d, p));
    }
    act(&mut s, &mut d, Action::SetTool(Tool::EdgeChain));
    for p in [A, B, C, A] {
        click(&mut s, &mut d, p);
    }
    key(&mut s, &mut d, KeyName::Escape, Mods::default());
    (s, d)
}

#[test]
fn m3_01_triangle_is_the_trefoil() {
    with_lang(Lang::En, || {
        let (s, d) = draw_triangle();
        let g = free::free(s.doc.design()).unwrap();
        assert_eq!((g.vertices.len(), g.edges.len()), (3, 3));
        assert!(s.editor.chain.is_none(), "Esc ends the chain");
        let k = d.knot.as_deref().unwrap();
        assert_eq!((k.strands().len(), k.crossings().len()), (1, 3));
        assert_eq!(validity_key(k.validity()), "alternating");
        assert_eq!(known_knot(k, s.doc.design()), Some(KnownKnot::Trefoil));
        // One entry per vertex and per edge.
        assert_eq!(s.history.entries().len(), 6);
        assert_eq!(s.ui.announcement.1, "Edge chain ended");
        let edge = s.history.entries().last().unwrap().label.render();
        assert_eq!(edge, "Edge from vertex 3 to vertex 1");
        // The SVG export of the tracer.
        let svg = knotwork_render::to_svg(
            d.scene.as_deref().unwrap(),
            &knotwork_render::View::finished(),
            &s.doc.document.style,
            &knotwork_render::SvgOptions::default(),
        )
        .unwrap();
        assert!(svg.contains("<svg") && svg.contains("strand-0"));
    });
}

#[test]
fn undo_round_trips_every_free_edit() {
    let (mut s, mut d) = draw_triangle();
    let full = s.doc.document.clone();
    let n = s.history.entries().len();
    for _ in 0..n {
        act(&mut s, &mut d, Action::Undo);
    }
    assert_eq!(s.doc.document, free::new_document(), "back to the empty graph");
    assert!(d.empty && d.knot.is_none() && d.error.is_none(), "an empty Free graph is empty, not an error");
    for _ in 0..n {
        act(&mut s, &mut d, Action::Redo);
    }
    assert_eq!(s.doc.document, full);
}

#[test]
fn crossing_edges_are_refused_with_a_message() {
    with_lang(Lang::En, || {
        let (mut s, mut d) = draw_triangle();
        // Two vertices on either side of the edge A–B, joined across it.
        act(&mut s, &mut d, Action::SetTool(Tool::AddVertex));
        click(&mut s, &mut d, P2::new(150.0, 50.0));
        click(&mut s, &mut d, P2::new(100.0, 70.0));
        let before = s.history.entries().len();
        act(&mut s, &mut d, Action::SetTool(Tool::EdgeChain));
        click(&mut s, &mut d, P2::new(150.0, 50.0));
        assert!(!click(&mut s, &mut d, P2::new(100.0, 70.0)), "refused");
        assert_eq!(s.history.entries().len(), before);
        let notice = s.ui.notice.clone().unwrap();
        assert!(notice.contains("would cross another edge"), "{notice}");
        assert_eq!(s.ui.announcement.1, notice, "refusals are announced");
        // The chain is still at its start: an allowed edge goes in.
        assert!(click(&mut s, &mut d, B));
    });
}

#[test]
fn a_drag_is_one_entry_and_esc_restores() {
    let (mut s, mut d) = draw_triangle();
    act(&mut s, &mut d, Action::SetTool(Tool::MoveVertex));
    let n = s.history.entries().len();
    let knot = d.knot.clone();
    // Screen px stay put while the drawing's list offset moves under the
    // drag (the view follows it): pointer mm always comes from the viewport.
    let px0 = s.editor.viewport.mm_to_px(list(&s, A));
    let at = |s: &Session, dy_mm: f64| {
        let px = P2::new(px0.x, px0.y - dy_mm * K);
        (px, s.editor.viewport.px_to_mm(px))
    };
    let (px, mm) = at(&s, 0.0);
    s.pointer(
        Input::Down { px, mm, button: Button::Primary, mods: Mods::default(), pointer: PointerKind::Mouse, t_ms: 0.0 },
        None,
        knot.as_deref(),
        0.0,
    );
    let mut live = false;
    for i in 1..=10 {
        let (px, mm) = at(&s, f64::from(i));
        live |= s.pointer(Input::Move { px, mm, mods: Mods::default() }, None, knot.as_deref(), 0.0);
        refresh(&mut s, &mut d);
    }
    assert!(live, "the drag shows live");
    assert!(s.history.entries().len() == n, "nothing in the log while dragging");
    let (px, mm) = at(&s, 10.0);
    s.pointer(Input::Up { px, mm, mods: Mods::default(), t_ms: 10.0 }, None, knot.as_deref(), 0.0);
    refresh(&mut s, &mut d);
    assert_eq!(s.history.entries().len(), n + 1, "one entry for the whole drag");
    let g = free::free(s.doc.design()).unwrap();
    assert_eq!(g.vertices[&FreeVertexId(0)].pos, [100.0, 20.0], "snapped to 5 mm");
    act(&mut s, &mut d, Action::Undo);
    assert_eq!(free::free(s.doc.design()).unwrap().vertices[&FreeVertexId(0)].pos, [A.x, A.y]);
    // Esc during a drag restores the vertex and records nothing.
    let start = list(&s, A);
    let n = s.history.entries().len();
    let knot = d.knot.clone();
    s.pointer(input_down(start, Button::Primary, Mods::default()), None, knot.as_deref(), 0.0);
    s.pointer(input_move(P2::new(start.x + 20.0, start.y)), None, knot.as_deref(), 0.0);
    s.pointer(Input::Cancel, None, knot.as_deref(), 0.0);
    assert_eq!(free::free(s.doc.design()).unwrap().vertices[&FreeVertexId(0)].pos, [A.x, A.y]);
    assert_eq!(s.history.entries().len(), n);
    // A drag through the opposite edge stops at the last planar position.
    let knot = d.knot.clone();
    s.pointer(input_down(start, Button::Primary, Mods::default()), None, knot.as_deref(), 0.0);
    for y in [60.0, 99.0, 130.0] {
        s.pointer(input_move(list(&s, P2::new(100.0, y))), None, knot.as_deref(), 0.0);
    }
    s.pointer(input_up(list(&s, P2::new(100.0, 130.0)), Mods::default()), None, knot.as_deref(), 0.0);
    refresh(&mut s, &mut d);
    let g = free::free(s.doc.design()).unwrap();
    assert!(free::layout_conflict(g).is_none(), "still planar");
    assert!(g.vertices[&FreeVertexId(0)].pos[1] < 100.0);
}

#[test]
fn state_cycle_pin_delete_and_keys() {
    with_lang(Lang::En, || {
        let (mut s, mut d) = draw_triangle();
        act(&mut s, &mut d, Action::SetTool(Tool::EdgeState));
        let mid_ab = P2::new((A.x + B.x) / 2.0, (A.y + B.y) / 2.0);
        click(&mut s, &mut d, mid_ab);
        let g = free::free(s.doc.design()).unwrap();
        assert_eq!(g.edges.values().next().unwrap().state, EdgeState::WallAlong, "Flip is sandbox-only");
        assert_eq!(d.knot.as_ref().unwrap().crossings().len(), 2);
        assert!(s.ui.announcement.1.starts_with("Edge 1: Wall-along"), "{}", s.ui.announcement.1);
        // Shift reverses.
        click_with(&mut s, &mut d, mid_ab, Button::Primary, Mods { shift: true, ..Mods::default() });
        assert_eq!(free::free(s.doc.design()).unwrap().edges.values().next().unwrap().state, EdgeState::Cross);
        // Pin tool.
        act(&mut s, &mut d, Action::SetTool(Tool::Pin));
        click(&mut s, &mut d, C);
        assert!(free::free(s.doc.design()).unwrap().vertices[&FreeVertexId(2)].pinned);
        // Keyboard: ] focuses the first vertex, Delete removes it with its edges.
        act(&mut s, &mut d, Action::Free(knotwork_studio::core::state::FreeAction::Focus(None)));
        key(&mut s, &mut d, KeyName::Char(']'), Mods::default());
        assert_eq!(s.editor.free_focus, Some(FreeHit::Vertex(FreeVertexId(0))));
        assert!(s.ui.announcement.1.starts_with("Vertex 1, 2 edges"), "{}", s.ui.announcement.1);
        key(&mut s, &mut d, KeyName::Delete, Mods::default());
        let g = free::free(s.doc.design()).unwrap();
        assert_eq!((g.vertices.len(), g.edges.len()), (2, 1));
        // Right-click deletes too.
        act(&mut s, &mut d, Action::SetTool(Tool::MoveVertex));
        click_with(&mut s, &mut d, B, Button::Secondary, Mods::default());
        assert_eq!(free::free(s.doc.design()).unwrap().vertices.len(), 1);
        act(&mut s, &mut d, Action::Undo);
        act(&mut s, &mut d, Action::Undo);
        assert_eq!(free::free(s.doc.design()).unwrap().edges.len(), 3);
        // Keyboard Edge state: ] to an edge, Enter cycles.
        act(&mut s, &mut d, Action::SetTool(Tool::EdgeState));
        for _ in 0..4 {
            key(&mut s, &mut d, KeyName::Char(']'), Mods::default());
        }
        assert!(matches!(s.editor.free_focus, Some(FreeHit::Edge(_))));
        key(&mut s, &mut d, KeyName::Enter, Mods::default());
        assert_eq!(d.knot.as_ref().unwrap().crossings().len(), 2);
        // Arrow keys move the focused vertex (Move by 1 mm).
        key(&mut s, &mut d, KeyName::Char('['), Mods::default());
        key(&mut s, &mut d, KeyName::Char('['), Mods::default());
        let Some(FreeHit::Vertex(v)) = s.editor.free_focus else { panic!("{:?}", s.editor.free_focus) };
        let before = free::free(s.doc.design()).unwrap().vertices[&v].pos;
        key(&mut s, &mut d, KeyName::Nav(knotwork_studio::core::cursor::Dir::Left), Mods::default());
        assert_eq!(free::free(s.doc.design()).unwrap().vertices[&v].pos, [before[0] - 1.0, before[1]]);
    });
}

#[test]
fn relax_is_one_deterministic_entry() {
    let run = || {
        let (mut s, mut d) = draw_triangle();
        // Squash the triangle with a keyboard move, then relax.
        act(&mut s, &mut d, Action::SetTool(Tool::MoveVertex));
        key(&mut s, &mut d, KeyName::Char(']'), Mods::default());
        for _ in 0..6 {
            key(
                &mut s,
                &mut d,
                KeyName::Nav(knotwork_studio::core::cursor::Dir::Down),
                Mods { shift: true, ..Mods::default() },
            );
        }
        let n = s.history.entries().len();
        act(&mut s, &mut d, Action::Free(knotwork_studio::core::state::FreeAction::Relax));
        assert_eq!(s.history.entries().len(), n + 1);
        assert_eq!(d.knot.as_ref().unwrap().crossings().len(), 3);
        s.doc.document.clone()
    };
    assert_eq!(run(), run());
}

#[test]
fn animated_relax_commits_once() {
    let (mut s, mut d) = draw_triangle();
    s.ui.reduced_motion = false;
    let n = s.history.entries().len();
    act(&mut s, &mut d, Action::SetTool(Tool::MoveVertex));
    key(&mut s, &mut d, KeyName::Char(']'), Mods::default());
    key(
        &mut s,
        &mut d,
        KeyName::Nav(knotwork_studio::core::cursor::Dir::Down),
        Mods { shift: true, ..Mods::default() },
    );
    act(&mut s, &mut d, Action::Free(knotwork_studio::core::state::FreeAction::Relax));
    assert!(s.editor.relax_anim.is_some());
    let mut frames = 0;
    while s.editor.relax_anim.is_some() {
        act(&mut s, &mut d, Action::Free(knotwork_studio::core::state::FreeAction::RelaxFrame));
        frames += 1;
    }
    assert!(frames > 2);
    assert_eq!(s.history.entries().len(), n + 2, "the move and one Relax");
    act(&mut s, &mut d, Action::Undo);
    act(&mut s, &mut d, Action::Undo);
    let g = free::free(s.doc.design()).unwrap();
    assert_eq!(g.vertices[&FreeVertexId(0)].pos, [A.x, A.y]);
}

fn grid(cols: u32, rows: u32) -> Document {
    Document::new(Design::grid(GridSource::new(cols, rows)), Style::default())
}

#[test]
fn sandbox_flip_explained_and_fixed_on_a_grid() {
    with_lang(Lang::En, || {
        let (mut s, mut d) = session(grid(3, 3));
        assert!(!act(&mut s, &mut d, Action::SetTool(Tool::Flip)), "Flip needs the sandbox");
        act(&mut s, &mut d, Action::SetSandbox(true));
        assert!(s.editor.sandbox_hits.is_some(), "sites published");
        act(&mut s, &mut d, Action::SetTool(Tool::Flip));
        let site = s.editor.sandbox_hits.as_ref().unwrap().crossings[4];
        // Click the crossing (list mm = scene + offset already).
        let scene = P2::new(site.at.x - s.editor.list_offset.x, site.at.y - s.editor.list_offset.y);
        assert!(click(&mut s, &mut d, scene));
        let k = d.knot.clone().unwrap();
        assert_eq!(validity_key(k.validity()), "non-alternating");
        assert!(s.ui.announcement.1.contains("Crossing 5 flipped"), "{}", s.ui.announcement.1);
        let r = knotwork_studio::core::sandbox::validity_report(s.doc.design(), &k);
        assert_eq!(r.crossings.len(), 1);
        // Locate the chip: selected and announced.
        act(&mut s, &mut d, Action::Locate(Some(Locate::Crossing(r.crossings[0].crossing))));
        assert_eq!(s.editor.located, Some(Locate::Crossing(4)));
        act(&mut s, &mut d, Action::Fix(Fix::RemoveFlip(4)));
        assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "alternating");
        assert_eq!(s.history.entries().last().unwrap().label.render(), "Remove Flip at Crossing 5");
        // Keyboard: I at the cursor flips; Make weave Plain undoes it in one entry.
        key(&mut s, &mut d, KeyName::Char('i'), Mods::default());
        assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "non-alternating");
        act(&mut s, &mut d, Action::Fix(Fix::MakePlain));
        assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "alternating");
        // Sandbox off: the Flip tool goes back to Break.
        act(&mut s, &mut d, Action::SetSandbox(false));
        assert_eq!(s.editor.tool, Tool::Break);
    });
}

#[test]
fn sandbox_cut_opens_a_strand_and_moves_a_termination() {
    let (mut s, mut d) = draw_triangle();
    act(&mut s, &mut d, Action::SetSandbox(true));
    act(&mut s, &mut d, Action::SetTool(Tool::Cut));
    let hits = s.editor.sandbox_hits.clone().unwrap();
    let cut = |s: &Session, i: usize| {
        let c = hits.corners[i].at;
        P2::new(c.x - s.editor.list_offset.x, c.y - s.editor.list_offset.y)
    };
    // The first strand piece, then the one one Pass further: odd parity.
    let k = d.knot.clone().unwrap();
    let st = &k.strands()[0];
    let sc = k.scaffold();
    let c0 = sc.corner_of(st.route[0]);
    let c1 = sc.corner_of(st.route[st.passes[0].route_index as usize + 1]);
    let i0 = hits.corners.iter().position(|c| c.corner == c0).unwrap();
    let i1 = hits.corners.iter().position(|c| c.corner == c1).unwrap();
    let (p0, p1) = (cut(&s, i0), cut(&s, i1));
    assert!(click(&mut s, &mut d, p0));
    assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "open");
    assert!(click(&mut s, &mut d, p1));
    let k = d.knot.clone().unwrap();
    let r = knotwork_studio::core::sandbox::validity_report(s.doc.design(), &k);
    let odd = r.strands.iter().find(|c| c.odd.is_some()).copied().expect("odd parity");
    assert!(odd.movable);
    act(&mut s, &mut d, Action::Fix(Fix::MoveTermination(odd.strand)));
    let k = d.knot.clone().unwrap();
    let r = knotwork_studio::core::sandbox::validity_report(s.doc.design(), &k);
    assert!(r.strands.iter().all(|c| c.odd.is_none()));
    assert_eq!(s.doc.design().terminations.len(), 2);
    // Undo the fix and both cuts: closed again.
    for _ in 0..3 {
        act(&mut s, &mut d, Action::Undo);
    }
    assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "alternating");
}

#[test]
fn edge_state_cycle_includes_flip_in_the_sandbox() {
    let (mut s, mut d) = draw_triangle();
    act(&mut s, &mut d, Action::SetSandbox(true));
    act(&mut s, &mut d, Action::SetTool(Tool::EdgeState));
    click(&mut s, &mut d, P2::new((A.x + B.x) / 2.0, (A.y + B.y) / 2.0));
    assert_eq!(free::free(s.doc.design()).unwrap().edges.values().next().unwrap().state, EdgeState::Flip);
    assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "non-alternating");
    act(&mut s, &mut d, Action::Fix(Fix::RemoveAllFlips));
    assert_eq!(validity_key(d.knot.as_ref().unwrap().validity()), "alternating");
}

#[test]
fn playback_steps_and_announces_on_grids_only() {
    with_lang(Lang::En, || {
        let (mut s, mut d) = session(grid(4, 3));
        act(&mut s, &mut d, Action::Playback(PlaybackAction::Open));
        assert!(s.editor.playback.open);
        assert_eq!(s.ui.announcement.1, "Step 1 of 8: Dots");
        act(&mut s, &mut d, Action::Playback(PlaybackAction::Next));
        assert_eq!(s.ui.announcement.1, "Step 2 of 8: Diagonals");
        act(&mut s, &mut d, Action::Playback(PlaybackAction::Seek(8)));
        assert_eq!(s.ui.announcement.1, "Step 8 of 8: Break");
        // Reduced motion (the test session's default): Play does nothing.
        act(&mut s, &mut d, Action::Playback(PlaybackAction::Play));
        assert!(!s.editor.playback.playing);
        s.ui.reduced_motion = false;
        act(&mut s, &mut d, Action::Playback(PlaybackAction::Play));
        assert!(s.editor.playback.playing && s.editor.playback.step == 1);
        let (mut f, mut fd) = session(free::new_document());
        act(&mut f, &mut fd, Action::Playback(PlaybackAction::Open));
        assert!(!f.editor.playback.open);
        assert_eq!(f.ui.notice.as_deref(), Some("Construction playback needs a Grid Design."));
    });
}

#[test]
fn grid_tools_are_not_offered_on_a_free_graph() {
    let (mut s, mut d) = session(free::new_document());
    assert!(!act(&mut s, &mut d, Action::SetTool(Tool::Break)));
    assert_eq!(s.editor.tool, Tool::AddVertex);
    let (mut g, mut gd) = session(grid(2, 2));
    act(&mut g, &mut gd, Action::SetTool(Tool::AddVertex));
    assert_eq!(g.editor.tool, Tool::Break);
    // Loading a Free graph into a Grid session switches to a Free tool.
    knotwork_studio::core::lifecycle::load_document(&mut g, free::new_document());
    assert_eq!(g.editor.tool, Tool::AddVertex);
}

#[test]
fn a_free_graph_exports_svg_and_png_and_prints() {
    use knotwork_studio::core::export::{ExportFormat, ExportOptions, export};
    let (s, d) = draw_triangle();
    let doc = &s.doc.document;
    let svg = export(doc, &ExportOptions::default(), Some(&d.slots)).unwrap();
    let text = String::from_utf8(svg.bytes).unwrap();
    assert!(svg.ext == "svg" && text.contains("strand-0") && text.contains("crossing-2"));
    let png = export(doc, &ExportOptions { format: ExportFormat::Png, ..ExportOptions::default() }, None).unwrap();
    assert_eq!(&png.bytes[1..4], b"PNG");
    let print = knotwork_studio::core::print::prepare(
        doc,
        &knotwork_studio::core::print::PrintOptions::default(),
        Some(&d.slots),
    )
    .unwrap();
    assert!(print.summary.pages >= 1, "{:?}", print.summary);
    // Share is Grid-only, with the explanation.
    assert_eq!(
        knotwork_studio::core::share::share_code(s.doc.design()),
        Err(knotwork_studio::core::share::ShareBlocked::NotGrid)
    );
}
