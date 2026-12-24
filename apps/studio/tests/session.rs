//! Session-level tests of the pure core: gestures → commands → undo,
//! symmetry and the Global flip offer, Join, Resize, Border, keyboard.

use knotwork_core::{Anchor, Border, Break, Cell, Design, GridSource, Pivot, SymmetryOp};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::cursor::Dir;
use knotwork_studio::core::derive::{Derived, ViewChoice};
use knotwork_studio::core::geometry::{GridFrame, P2};
use knotwork_studio::core::grid_tool::{Button, Input, Mods, PointerKind, Tool};
use knotwork_studio::core::ops::Op;
use knotwork_studio::core::state::{Action, KeyName, Session};
use proptest::prelude::*;

fn session(cols: u32, rows: u32) -> (Session, Derived) {
    let s = Session::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
    let mut d = Derived::default();
    d.derive_sync(&s.doc, ViewChoice::Finished);
    (s, d)
}

fn refresh(s: &mut Session, d: &mut Derived) {
    d.derive_sync(&s.doc, s.editor.view);
    s.editor.frame = d.lists.as_ref().and_then(|l| l.frame);
    let validity = d.knot.as_ref().map(|k| knotwork_studio::core::explain::validity_key(k.validity()));
    s.finish_announcement(d.strand_count(), validity);
}

fn frame(s: &Session) -> GridFrame {
    s.editor.frame.unwrap()
}

/// px at zoom 1 with the canvas origin at list (0,0).
fn px_of(mm: P2) -> P2 {
    let k = 96.0 / 25.4;
    P2::new(mm.x * k, mm.y * k)
}

fn setup_view(s: &mut Session) {
    // Viewport whose view box starts at list (0, 0) so px = mm · scale.
    let sz = P2::new(4000.0, 4000.0);
    s.editor.viewport.size_px = sz;
    s.editor.viewport.zoom = 1.0;
    let k = 96.0 / 25.4;
    s.editor.viewport.centre = P2::new(sz.x / 2.0 / k, sz.y / 2.0 / k);
}

fn tap(s: &mut Session, d: &Derived, p: Pivot, shift: bool) -> bool {
    let f = frame(s);
    let mm = f.pivot_mm(p);
    let px = px_of(mm);
    let mods = Mods { shift, ..Mods::default() };
    let k = d.knot.as_deref();
    s.pointer(Input::Move { px, mm, mods }, Some(&f), k, 0.0);
    s.pointer(
        Input::Down { px, mm, button: Button::Primary, mods, pointer: PointerKind::Mouse, t_ms: 0.0 },
        Some(&f),
        k,
        0.0,
    );
    s.pointer(Input::Up { px, mm, mods, t_ms: 50.0 }, Some(&f), k, 50.0)
}

fn brk(s: &Session, p: Pivot) -> Break {
    s.grid().unwrap().break_at(p)
}

#[test]
fn small_pivots_need_zoom_before_a_tap_but_not_for_keyboard_editing() {
    let (mut s, mut d) = session(8, 8);
    refresh(&mut s, &mut d);
    s.editor.viewport.zoom = 0.42;
    let p = Pivot::new(3, 2);
    let zoom = s.break_zoom().unwrap();
    assert!(!tap(&mut s, &d, p, false));
    assert!(!s.history.can_undo());
    s.act(Action::CanvasFocus(true), d.knot.as_deref(), 60.0);
    s.key(KeyName::Enter, Mods::default(), d.knot.as_deref(), 70.0);
    refresh(&mut s, &mut d);
    assert_eq!(s.editor.last_break, Some((s.editor.cursor.pivot, Break::Horizontal, 8)));
    s.act(Action::Undo, None, 80.0);
    refresh(&mut s, &mut d);
    assert!(s.editor.last_break.is_none());
    s.editor.viewport.zoom = zoom;
    assert_eq!(s.break_zoom(), None);
    assert!(tap(&mut s, &d, p, false));
}

#[test]
fn tap_cycles_shift_reverses_one_entry_each() {
    let (mut s, mut d) = session(5, 7);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    let p = Pivot::new(3, 2);
    assert!(tap(&mut s, &d, p, false));
    assert_eq!(brk(&s, p), Break::Horizontal);
    assert!(tap(&mut s, &d, p, false));
    assert_eq!(brk(&s, p), Break::Vertical);
    assert!(tap(&mut s, &d, p, false));
    assert_eq!(brk(&s, p), Break::None);
    assert!(tap(&mut s, &d, p, true));
    assert_eq!(brk(&s, p), Break::Vertical);
    assert_eq!(s.history.entries().len(), 4);
    assert_eq!(s.history.entries()[0].label.render(), "Horizontal Break at row 2, column 2");
    refresh(&mut s, &mut d);
    assert!(s.ui.announcement.1.starts_with("row 2, column 2: Vertical Break; "), "{}", s.ui.announcement.1);
}

#[test]
fn drag_is_one_undo_entry_with_parity_snap() {
    let (mut s, mut d) = session(8, 8);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    let f = frame(&s);
    let start = Pivot::new(2, 3);
    let k = d.knot.clone();
    let k = k.as_deref();
    let at = |p: Pivot| {
        let mm = f.pivot_mm(p);
        (px_of(mm), mm)
    };
    let (px, mm) = at(start);
    s.pointer(Input::Move { px, mm, mods: Mods::default() }, Some(&f), k, 0.0);
    s.pointer(
        Input::Down { px, mm, button: Button::Primary, mods: Mods::default(), pointer: PointerKind::Mouse, t_ms: 0.0 },
        Some(&f),
        k,
        0.0,
    );
    // Wander towards x = 9.3 (snaps to 10 on the start row), slightly off-axis.
    for x in [3.0, 5.0, 7.5, 9.3] {
        let mm = f.at(0, 0);
        let mm = P2::new(mm.x + x * f.cell_mm / 2.0, f.pivot_mm(start).y + 0.8);
        s.pointer(Input::Move { px: px_of(mm), mm, mods: Mods::default() }, Some(&f), k, 10.0);
    }
    assert!(s.editor.dragging);
    assert_eq!(s.editor.ghost.len(), 5);
    let end = f.at(10, 3);
    s.pointer(Input::Up { px: px_of(end), mm: end, mods: Mods::default(), t_ms: 200.0 }, Some(&f), k, 200.0);
    assert!(!s.editor.dragging);
    assert_eq!(s.history.entries().len(), 1, "a drag run is one undo entry");
    for x in [2, 4, 6, 8, 10] {
        assert_eq!(brk(&s, Pivot::new(x, 3)), Break::Horizontal);
    }
    assert_eq!(s.history.entries()[0].label.render(), "5 Breaks painted");
    s.act(Action::Undo, None, 300.0);
    assert!(s.grid().unwrap().breaks.is_empty());
}

#[test]
fn symmetric_write_offers_global_flip_once() {
    let (mut s, mut d) = session(6, 6);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    s.act(Action::ToggleSymmetry(SymmetryOp::MirrorH), None, 0.0);
    let p = Pivot::new(2, 1);
    assert!(tap(&mut s, &d, p, false));
    // Orbit under Mirror H: (2,1) and (10,1).
    assert_eq!(brk(&s, Pivot::new(10, 1)), Break::Horizontal);
    assert_eq!(s.history.entries().len(), 1);
    assert_eq!(s.history.entries()[0].label.render(), "2 Pivots written by Mirror H");
    assert_eq!(s.editor.flip_offer, Some(SymmetryOp::MirrorH));
    s.act(Action::AcceptFlipOffer, None, 1.0);
    assert!(s.doc.design().global_flip);
    assert_eq!(s.editor.flip_offer, None);
    refresh(&mut s, &mut d);
    assert!(tap(&mut s, &d, Pivot::new(3, 2), false));
    assert_eq!(s.editor.flip_offer, None, "offered once per op");
    // Rotations never offer.
    let (mut s2, mut d2) = session(6, 6);
    refresh(&mut s2, &mut d2);
    setup_view(&mut s2);
    s2.act(Action::ToggleSymmetry(SymmetryOp::Rot2), None, 0.0);
    assert!(tap(&mut s2, &d2, Pivot::new(2, 1), false));
    assert_eq!(brk(&s2, Pivot::new(10, 11)), Break::Horizontal);
    assert_eq!(s2.editor.flip_offer, None);
}

#[test]
fn symmetry_ghosts_on_hover() {
    let (mut s, mut d) = session(6, 6);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    s.act(Action::ToggleSymmetry(SymmetryOp::MirrorH), None, 0.0);
    s.act(Action::ToggleSymmetry(SymmetryOp::MirrorV), None, 0.0);
    let f = frame(&s);
    let mm = f.pivot_mm(Pivot::new(2, 1));
    s.pointer(Input::Move { px: px_of(mm), mm, mods: Mods::default() }, Some(&f), d.knot.as_deref(), 0.0);
    let mut g: Vec<Pivot> = s.editor.sym_ghost.iter().map(|(p, _)| *p).collect();
    g.sort();
    assert_eq!(g, vec![Pivot::new(10, 1), Pivot::new(2, 11), Pivot::new(10, 11)]);
    assert!(s.editor.what_if.is_some(), "what-if computed for the orbit write");
}

#[test]
fn what_if_matches_the_real_toggle() {
    let (mut s, mut d) = session(5, 7);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    let f = frame(&s);
    let p = Pivot::new(4, 3);
    let mm = f.pivot_mm(p);
    s.pointer(Input::Move { px: px_of(mm), mm, mods: Mods::default() }, Some(&f), d.knot.as_deref(), 0.0);
    let predicted = s.editor.what_if.clone().expect("what-if").strands_after;
    tap(&mut s, &d, p, false);
    refresh(&mut s, &mut d);
    assert_eq!(d.strand_count(), predicted);
}

#[test]
fn join_reduces_strands() {
    let (mut s, mut d) = session(6, 4); // gcd = 2
    refresh(&mut s, &mut d);
    assert_eq!(d.strand_count(), 2);
    let k = d.knot.clone().unwrap();
    assert!(s.act(Action::Join, Some(&k), 0.0));
    refresh(&mut s, &mut d);
    assert_eq!(d.strand_count(), 1);
    assert_eq!(s.history.entries().len(), 1);
    assert_eq!(s.history.entries()[0].label.render(), "Join Strands: 2 → 1");
    s.act(Action::Undo, None, 1.0);
    refresh(&mut s, &mut d);
    assert_eq!(d.strand_count(), 2);
    // Symmetric policy with the current symmetry.
    s.act(Action::ToggleSymmetry(SymmetryOp::Rot2), None, 2.0);
    s.act(Action::SetJoinSymmetric(true), None, 2.0);
    let k = d.knot.clone().unwrap();
    s.act(Action::Join, Some(&k), 3.0);
    refresh(&mut s, &mut d);
    assert!(d.strand_count() < 2);
}

#[test]
fn resize_keeps_breaks_and_prunes_cursor() {
    let (mut s, mut d) = session(8, 8);
    refresh(&mut s, &mut d);
    let op =
        Op::set_breaks(s.doc.design(), [(Pivot::new(4, 3), Break::Vertical), (Pivot::new(14, 13), Break::Horizontal)])
            .unwrap();
    s.history.dispatch(&mut s.doc, op, knotwork_studio::i18n::Msg::new("x"), None, 0.0).unwrap();
    s.editor.cursor.pivot = Pivot::new(14, 13);
    s.act(Action::SetAnchor(Anchor::TopLeft), None, 0.0);
    assert!(s.act(Action::Resize(5, 5), None, 0.0));
    let g = s.grid().unwrap();
    assert_eq!((g.cols, g.cell_rows()), (5, 5));
    assert_eq!(g.break_at(Pivot::new(4, 3)), Break::Vertical);
    assert_eq!(g.breaks.len(), 1);
    assert!(g.is_user_pivot(s.editor.cursor.pivot) || s.editor.cursor.pivot.x < 10);
    s.act(Action::Undo, None, 1.0);
    assert_eq!(s.grid().unwrap().break_at(Pivot::new(14, 13)), Break::Horizontal, "undo restores dropped Breaks");
}

#[test]
fn border_open_closed() {
    let (mut s, mut d) = session(4, 4);
    refresh(&mut s, &mut d);
    assert!(s.act(Action::BorderOpen, None, 0.0));
    refresh(&mut s, &mut d);
    assert!(matches!(s.grid().unwrap().border, Border::Open { .. }));
    assert!(!d.knot.as_ref().unwrap().validity().is_closed());
    s.act(Action::ToggleBorderSide(knotwork_core::Side::N), None, 1.0);
    assert!(!s.grid().unwrap().border.open_sides().contains(knotwork_core::Side::N));
    s.act(Action::BorderClosed, None, 2.0);
    refresh(&mut s, &mut d);
    assert_eq!(s.grid().unwrap().border, Border::Closed);
    assert_eq!(d.strand_count(), 4);
}

#[test]
fn mask_tools_through_the_session() {
    let (mut s, mut d) = session(4, 4);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    s.act(Action::SetTool(Tool::MaskPaint), None, 0.0);
    let f = frame(&s);
    let k = d.knot.clone();
    let a = f.at(1, 1);
    let b = f.at(5, 1);
    s.pointer(
        Input::Down {
            px: px_of(a),
            mm: a,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        },
        Some(&f),
        k.as_deref(),
        0.0,
    );
    s.pointer(Input::Move { px: px_of(b), mm: b, mods: Mods::default() }, Some(&f), k.as_deref(), 1.0);
    s.pointer(Input::Up { px: px_of(b), mm: b, mods: Mods::default(), t_ms: 2.0 }, Some(&f), k.as_deref(), 2.0);
    assert_eq!(s.grid().unwrap().masks.len(), 2);
    assert_eq!(s.history.entries().len(), 1);
    s.act(Action::SetTool(Tool::MaskFlood), None, 3.0);
    let c = f.at(7, 7);
    s.pointer(
        Input::Down {
            px: px_of(c),
            mm: c,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 4.0,
        },
        Some(&f),
        k.as_deref(),
        4.0,
    );
    assert_eq!(s.grid().unwrap().masks.len(), 16, "flood fills the connected unmasked region");
    refresh(&mut s, &mut d);
    assert!(d.empty || d.strand_count() == 0);
    s.act(Action::Undo, None, 5.0);
    assert_eq!(s.grid().unwrap().masks.len(), 2);
}

#[test]
fn touch_flood_only_crosses_a_break_wall_when_requested() {
    let (mut s, mut d) = session(2, 2);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    for x in [1, 3] {
        assert!(tap(&mut s, &d, Pivot::new(x, 2), false));
        refresh(&mut s, &mut d);
    }
    let f = frame(&s);
    let mm = f.at(1, 1);
    let flood = |s: &mut Session| {
        s.pointer(
            Input::Down {
                px: px_of(mm),
                mm,
                button: Button::Primary,
                mods: Mods::default(),
                pointer: PointerKind::Touch,
                t_ms: 0.0,
            },
            Some(&f),
            d.knot.as_deref(),
            0.0,
        );
        s.grid().unwrap().masks.len()
    };
    s.act(Action::SetTool(Tool::MaskFlood), None, 0.0);
    assert_eq!(flood(&mut s), 2);
    s.act(Action::Undo, None, 1.0);
    s.act(Action::FloodIgnoreBreaks(true), None, 2.0);
    assert_eq!(flood(&mut s), 4);
    s.act(Action::Undo, None, 3.0);
    s.act(Action::SetTool(Tool::Break), None, 4.0);
    s.act(Action::SetTool(Tool::MaskFlood), None, 5.0);
    assert_eq!(flood(&mut s), 2);
}

#[test]
fn marquee_then_h_sets_all_in_one_entry() {
    let (mut s, mut d) = session(4, 4);
    refresh(&mut s, &mut d);
    setup_view(&mut s);
    s.act(Action::SetTool(Tool::Select), None, 0.0);
    let f = frame(&s);
    let a = f.at(0, 0);
    let b = f.at(4, 4);
    s.pointer(
        Input::Down {
            px: px_of(a),
            mm: a,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        },
        Some(&f),
        None,
        0.0,
    );
    s.pointer(Input::Move { px: px_of(b), mm: b, mods: Mods::default() }, Some(&f), None, 1.0);
    s.pointer(Input::Up { px: px_of(b), mm: b, mods: Mods::default(), t_ms: 2.0 }, Some(&f), None, 2.0);
    let n = s.editor.selection.pivots.len();
    assert!(n >= 4, "{n}");
    s.key(KeyName::Char('h'), Mods::default(), None, 3.0);
    assert_eq!(s.history.entries().len(), 1);
    assert_eq!(s.grid().unwrap().breaks.len(), n);
    s.key(KeyName::Delete, Mods::default(), None, 4.0);
    assert!(s.grid().unwrap().breaks.is_empty());
    s.key(KeyName::Escape, Mods::default(), None, 5.0);
    assert!(s.editor.selection.is_empty());
}

#[test]
fn keyboard_cursor_cycles_and_undoes() {
    let (mut s, mut d) = session(5, 7);
    refresh(&mut s, &mut d);
    assert_eq!(s.editor.cursor.pivot, Pivot::new(2, 1));
    s.key(KeyName::Nav(Dir::Right), Mods::default(), None, 0.0);
    assert_eq!(s.editor.cursor.pivot, Pivot::new(4, 1));
    assert_eq!(s.ui.announcement.1, "row 1, column 2: no Break");
    s.key(KeyName::Nav(Dir::Up), Mods::default(), None, 0.0);
    assert_eq!(s.ui.announcement.1, "Edge of the Grid");
    // Space cycles on release (held Space + drag pans instead).
    s.key(KeyName::Space, Mods::default(), None, 1.0);
    s.key_up(KeyName::Space, Mods::default(), 1.0);
    assert_eq!(brk(&s, Pivot::new(4, 1)), Break::Horizontal);
    s.key(KeyName::Enter, Mods::default(), None, 2.0);
    assert_eq!(brk(&s, Pivot::new(4, 1)), Break::Vertical);
    s.key(KeyName::Char('n'), Mods::default(), None, 3.0);
    assert_eq!(brk(&s, Pivot::new(4, 1)), Break::None);
    s.key(KeyName::Char('z'), Mods { ctrl: true, ..Mods::default() }, None, 4.0);
    assert_eq!(brk(&s, Pivot::new(4, 1)), Break::Vertical);
    s.key(KeyName::Char('z'), Mods { ctrl: true, shift: true, ..Mods::default() }, None, 5.0);
    assert_eq!(brk(&s, Pivot::new(4, 1)), Break::None);
    // X masks the cell after the Pivot: (4,1) is on a vertical side → the cell to its right.
    s.key(KeyName::Char('x'), Mods::default(), None, 6.0);
    assert!(s.grid().unwrap().masks.contains(&Cell::new(2, 0)));
    // Shift+H toggles Mirror H.
    s.key(KeyName::Char('h'), Mods { shift: true, ..Mods::default() }, None, 7.0);
    assert!(s.editor.symmetry.contains(&SymmetryOp::MirrorH));
}

#[test]
fn history_jump_and_dirty() {
    let (mut s, mut d) = session(5, 5);
    refresh(&mut s, &mut d);
    let orig = s.doc.document.clone();
    for p in [Pivot::new(2, 1), Pivot::new(4, 1), Pivot::new(3, 2)] {
        s.editor.cursor.pivot = p;
        s.key(KeyName::Enter, Mods::default(), None, 0.0);
    }
    assert!(s.history.is_dirty());
    s.act(Action::Jump(1), None, 0.0);
    assert_eq!(s.grid().unwrap().breaks.len(), 1);
    s.act(Action::Jump(0), None, 0.0);
    assert_eq!(s.doc.document, orig);
    assert!(!s.history.is_dirty());
    s.act(Action::Jump(3), None, 0.0);
    assert_eq!(s.grid().unwrap().breaks.len(), 3);
}

#[derive(Clone, Debug)]
enum RandomOp {
    Break(i32, i32, u8),
    Mask(u32, u32, bool),
    Flood(u32, u32, bool),
    Resize(u32, u32, u8),
    Border(bool),
    Flip,
}

fn random_op() -> impl Strategy<Value = RandomOp> {
    prop_oneof![
        4 => (1i32..15, 1i32..15, 0u8..3).prop_map(|(x, y, b)| RandomOp::Break(x, y, b)),
        2 => (0u32..8, 0u32..8, any::<bool>()).prop_map(|(c, r, on)| RandomOp::Mask(c, r, on)),
        1 => (0u32..8, 0u32..8, any::<bool>()).prop_map(|(c, r, b)| RandomOp::Flood(c, r, b)),
        1 => (2u32..9, 2u32..9, 0u8..3).prop_map(|(c, r, a)| RandomOp::Resize(c, r, a)),
        1 => any::<bool>().prop_map(RandomOp::Border),
        1 => Just(RandomOp::Flip),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    /// Random command sequences: undo all → the original Design; redo all →
    /// the final Design; jump(i) equals the state after i commands.
    #[test]
    fn undo_all_restores_original(ops in proptest::collection::vec(random_op(), 1..30)) {
        let mut s = Session::new(Document::new(Design::grid(GridSource::new(6, 5)), Style::default()));
        let orig = s.doc.document.clone();
        let mut states = vec![orig.clone()];
        for (i, o) in ops.iter().enumerate() {
            let design = s.doc.design().clone();
            let op = match o {
                RandomOp::Break(x, y, b) => {
                    let b = [Break::None, Break::Horizontal, Break::Vertical][*b as usize];
                    Op::set_breaks(&design, [(Pivot::new(*x, *y), b)]).ok()
                }
                RandomOp::Mask(c, r, on) => Op::set_masks(&design, [Cell::new(*c, *r)], *on).ok(),
                RandomOp::Flood(c, r, b) => Op::flood(&design, Cell::new(*c, *r), true, *b).ok(),
                RandomOp::Resize(c, r, a) => {
                    let a = [Anchor::TopLeft, Anchor::Centre, Anchor::BottomRight][*a as usize];
                    Op::resize(&design, *c, knotwork_core::Half::int(*r), a).ok()
                }
                RandomOp::Border(open) => Op::border(&design, if *open { Border::Open { sides: knotwork_core::SideSet::ALL } } else { Border::Closed }).ok(),
                RandomOp::Flip => Some(Op::global_flip(&design, !design.global_flip)),
            };
            if let Some(op) = op
                && s.history.dispatch(&mut s.doc, op, knotwork_studio::i18n::Msg::new("x"), None, i as f64).unwrap_or(false)
            {
                states.push(s.doc.document.clone());
            }
        }
        let n = s.history.entries().len();
        prop_assert_eq!(n + 1, states.len());
        let last = s.doc.document.clone();
        for i in (0..=n).rev() {
            s.act(Action::Jump(i), None, 0.0);
            prop_assert_eq!(&s.doc.document, &states[i]);
        }
        prop_assert_eq!(&s.doc.document, &orig);
        for _ in 0..n {
            s.act(Action::Redo, None, 0.0);
        }
        prop_assert_eq!(&s.doc.document, &last);
    }
}
