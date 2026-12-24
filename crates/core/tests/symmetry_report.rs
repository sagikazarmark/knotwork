//! Symmetry classification: dihedral classes of Grid Break
//! sets, the weave effect of each element, and the seven frieze
//! groups of Border Units.

use knotwork_core::{
    Border, BorderPath, BorderSource, Break, Cell, Design, DihedralClass, EdgeRef, FriezeClass, GridSource, Half,
    PanelOp, Pivot, PolarSource, Side, SideSet, SymmetryOp, WeaveSymmetry, classify_symmetry,
};

fn grid(cols: u32, rows: u32, breaks: &[(i32, i32, Break)]) -> GridSource {
    let mut g = GridSource::new(cols, rows);
    for (x, y, b) in breaks {
        g.breaks.insert(Pivot::new(*x, *y), *b);
    }
    g
}

const H: Break = Break::Horizontal;
const V: Break = Break::Vertical;

fn class(g: GridSource) -> (Option<DihedralClass>, Vec<PanelOp>) {
    let r = classify_symmetry(&Design::grid(g));
    (r.break_set, r.ops)
}

#[test]
fn plaits_have_the_full_group_of_their_rectangle() {
    let r = classify_symmetry(&Design::grid(GridSource::new(4, 4)));
    assert_eq!(r.break_set, Some(DihedralClass::Full));
    assert_eq!(r.ops, PanelOp::ALL);
    for s in &r.knot {
        let want = if s.op.is_reversing() { WeaveSymmetry::TurnedOver } else { WeaveSymmetry::Exact };
        assert_eq!(s.weave, want, "{:?}", s.op);
    }
    assert_eq!(r.frieze, None);
    assert_eq!(
        class(GridSource::new(4, 6)),
        (Some(DihedralClass::MirrorHV), vec![PanelOp::Rot180, PanelOp::MirrorH, PanelOp::MirrorV])
    );
}

#[test]
fn the_mirror_4x4_fixture_is_mirror_h_and_turned_over() {
    // docs/spec/fixtures/1.0.0/mirror-4x4.
    let g = grid(4, 4, &[(2, 1, V), (6, 1, V), (4, 3, V), (1, 4, H), (7, 4, H)]);
    let r = classify_symmetry(&Design::grid(g));
    assert_eq!(r.break_set, Some(DihedralClass::MirrorH));
    assert_eq!(r.ops, [PanelOp::MirrorH]);
    assert_eq!(r.knot[0].weave, WeaveSymmetry::TurnedOver);
}

#[test]
fn each_dihedral_class() {
    // Quarter-turns: the Rot4 orbit of one Break, written by the editor's own op.
    let mut d = Design::grid(GridSource::new(4, 4));
    d.apply_symmetric(&[SymmetryOp::Rot4], Pivot::new(2, 1), H).unwrap();
    let r = classify_symmetry(&d);
    assert_eq!(r.break_set, Some(DihedralClass::Rot4));
    assert_eq!(r.ops, [PanelOp::Rot90, PanelOp::Rot180, PanelOp::Rot270]);
    assert!(r.knot.iter().all(|s| s.weave == WeaveSymmetry::Exact), "rotations keep the weave");
    // The editor's MirrorHV gives MirrorHV on any rectangle.
    let mut d = Design::grid(GridSource::new(5, 3));
    d.apply_symmetric(&[SymmetryOp::MirrorHV], Pivot::new(2, 1), V).unwrap();
    assert_eq!(classify_symmetry(&d).break_set, Some(DihedralClass::MirrorHV));

    assert_eq!(class(grid(4, 6, &[(2, 1, H), (6, 11, H)])), (Some(DihedralClass::Rot2), vec![PanelOp::Rot180]));
    assert_eq!(class(grid(4, 6, &[(2, 1, V), (2, 11, V)])), (Some(DihedralClass::MirrorV), vec![PanelOp::MirrorV]));
    assert_eq!(class(grid(4, 6, &[(2, 1, H)])), (Some(DihedralClass::Trivial), vec![]));
    // A diagonal mirror turns a Horizontal Break into a Vertical one.
    assert_eq!(class(grid(4, 4, &[(2, 1, H), (1, 2, V)])), (Some(DihedralClass::Diag), vec![PanelOp::MirrorDiag]));
    assert_eq!(class(grid(4, 4, &[(2, 1, H), (1, 2, H)])), (Some(DihedralClass::Trivial), vec![]));
    assert_eq!(class(grid(4, 4, &[(2, 1, H), (7, 6, V)])), (Some(DihedralClass::Diag), vec![PanelOp::MirrorAntiDiag]));
    // A diagonal mirror and the half-turn bring the other diagonal with them.
    assert_eq!(
        class(grid(4, 4, &[(2, 1, H), (1, 2, V), (6, 7, H), (7, 6, V)])),
        (Some(DihedralClass::Diag), vec![PanelOp::Rot180, PanelOp::MirrorDiag, PanelOp::MirrorAntiDiag])
    );
}

#[test]
fn masks_open_sides_and_half_rows_shape_the_panel() {
    let mut g = GridSource::new(4, 4);
    g.masks.insert(Cell::new(0, 0));
    assert_eq!(class(g), (Some(DihedralClass::Diag), vec![PanelOp::MirrorDiag]));
    // An inactive Break next to a Mask does not count.
    let mut g = GridSource::new(4, 4);
    g.masks.insert(Cell::new(0, 0));
    g.breaks.insert(Pivot::new(2, 1), H);
    assert_eq!(class(g).0, Some(DihedralClass::Diag));
    let mut g = GridSource::new(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::W]) };
    assert_eq!(class(g), (Some(DihedralClass::MirrorV), vec![PanelOp::MirrorV]));
    let g = GridSource::with_rows(4, Half::half_more(1));
    assert_eq!(class(g), (Some(DihedralClass::MirrorH), vec![PanelOp::MirrorH]));
}

#[test]
fn flips_that_are_not_invariant_break_the_weave_symmetry() {
    let mut d = Design::grid(GridSource::new(4, 6));
    d.flips.insert(EdgeRef::Pivot(Pivot::new(2, 1)));
    let r = classify_symmetry(&d);
    assert_eq!(r.break_set, Some(DihedralClass::MirrorHV), "Flips are weave, not Breaks");
    assert!(r.knot.iter().all(|s| s.weave == WeaveSymmetry::Broken));
    d.flips.insert(EdgeRef::Pivot(Pivot::new(6, 1))); // its MirrorH image
    let r = classify_symmetry(&d);
    let weave = |op| r.knot.iter().find(|s| s.op == op).unwrap().weave;
    assert_eq!(weave(PanelOp::MirrorH), WeaveSymmetry::TurnedOver);
    assert_eq!(weave(PanelOp::MirrorV), WeaveSymmetry::Broken);
    assert_eq!(weave(PanelOp::Rot180), WeaveSymmetry::Broken);
}

fn frieze(cols: u32, breaks: &[(i32, i32, Break)]) -> (FriezeClass, u32) {
    let unit = grid(cols, 2, breaks);
    let b = BorderSource::new(BorderPath::Straight { length_units: f64::from(4 * cols) }, unit);
    let d = Design::border(b);
    d.weave().expect("the Border weaves");
    let r = classify_symmetry(&d);
    assert_eq!(r.break_set, None);
    let f = r.frieze.expect("a Border has a frieze class");
    (f.class, f.period_cells)
}

#[test]
fn all_seven_frieze_groups() {
    let cases = [
        (FriezeClass::P1, frieze(4, &[(2, 1, H), (3, 2, V)]), 4),
        (FriezeClass::P11g, frieze(4, &[(2, 1, H), (3, 2, V), (6, 3, H), (7, 2, V)]), 4),
        (FriezeClass::P1m1, frieze(2, &[(2, 1, H)]), 2),
        (FriezeClass::P2, frieze(4, &[(2, 1, H), (3, 2, V), (5, 2, V), (6, 3, H)]), 4),
        (FriezeClass::P2mg, frieze(4, &[(2, 1, H), (6, 3, H)]), 4),
        (FriezeClass::P11m, frieze(3, &[(2, 1, H), (2, 3, H), (4, 1, V), (4, 3, V)]), 3),
        (FriezeClass::P2mm, frieze(2, &[(2, 1, H), (2, 3, H)]), 2),
    ];
    for (want, (got, period), p) in cases {
        assert_eq!((got, period), (want, p), "{} ({})", want.iuc(), want.conway());
    }
    let hit: std::collections::BTreeSet<_> = cases.iter().map(|c| c.1.0).collect();
    assert_eq!(hit.len(), FriezeClass::ALL.len());
}

#[test]
fn plait_and_allen_units() {
    // An unbroken Unit repeats every cell and has every symmetry of the band.
    assert_eq!(frieze(3, &[]), (FriezeClass::P2mm, 1));
    // Allen's No. 3 (a Horizontal Break mid-row every 3 cells) and No. 6 (every 2).
    assert_eq!(frieze(3, &[(1, 2, H)]), (FriezeClass::P2mm, 3));
    assert_eq!(frieze(2, &[(1, 2, H)]), (FriezeClass::P2mm, 2));
    // A Unit of two identical halves reports the shorter period.
    assert_eq!(frieze(4, &[(1, 2, H), (5, 2, H)]), (FriezeClass::P2mm, 2));
}

#[test]
fn other_sources_report_nothing() {
    let r = classify_symmetry(&Design::polar(PolarSource::disc(8, 2)));
    assert_eq!((r.break_set, r.frieze, r.ops.len()), (None, None, 0));
}
