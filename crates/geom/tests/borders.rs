//! Borders and Terminations in geometry: Border embedding, Loop and Merge
//! drawing, Zoomorph neck frames, and Painted/True parity.

mod common;

use common::*;
use knotwork_core::{
    Border, BorderPath, BorderSource, Break, Capsule, CapsulePlacement, CornerStyle, DartRef, Design, EdgeEnd, EdgeRef,
    GridSource, Hand, Pivot, Side, SideSet, Termination, TerminationKind, UnitRef,
};
use knotwork_geom::{EndKind, GeometryMode, LayoutBuilder, LayoutOptions, Purpose, Role, Style, layout};

fn unit() -> GridSource {
    let mut g = GridSource::new(3, 2);
    g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    g
}

fn designs() -> Vec<(&'static str, Design)> {
    let circle: Vec<[f64; 2]> = (0..32)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 32.0;
            [12.0 * t.cos(), 12.0 * t.sin()]
        })
        .collect();
    let mut corner = GridSource::new(2, 2);
    corner.breaks.insert(Pivot::new(2, 1), Break::Vertical);
    vec![
        ("straight", Design::border(BorderSource::straight(unit(), 12))),
        ("rect", Design::border(BorderSource::new(BorderPath::Rectangle { w: 24.0, h: 16.0 }, unit()))),
        (
            "rect-unit",
            Design::border(BorderSource {
                corner: CornerStyle::Unit(UnitRef::Grid(corner)),
                ..BorderSource::new(BorderPath::Rectangle { w: 24.0, h: 16.0 }, unit())
            }),
        ),
        ("circle", Design::border(BorderSource::new(BorderPath::Closed(circle), unit()))),
        (
            "open-polyline",
            Design::border(BorderSource {
                terminations: (Some(TerminationKind::Point), Some(TerminationKind::Loop)),
                ..BorderSource::new(BorderPath::Polyline(vec![[0.0, 0.0], [18.0, 0.0], [18.0, 12.0]]), unit())
            }),
        ),
        ("capsule", capsule_design()),
        ("terminations", terminations()),
    ]
}

fn capsule_design() -> Design {
    let mut host = GridSource::new(4, 2);
    host.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let mut cg = GridSource::new(2, 2);
    cg.border = Border::Open { sides: SideSet::of(&[Side::W]) };
    cg.breaks.insert(Pivot::new(2, 1), Break::Vertical);
    let mut d = Design::grid(host);
    d.capsule_library
        .push(Capsule::new("c", Design::grid(cg)).with_port("w0", Pivot::new(0, 1)).with_port("w1", Pivot::new(0, 3)));
    d.capsules
        .push(CapsulePlacement::new("c", Pivot::new(8, 0)).link("w0", Pivot::new(8, 1)).link("w1", Pivot::new(8, 3)));
    d
}

fn at(x: i32, y: i32, end: EdgeEnd, hand: Hand) -> DartRef {
    DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand }
}

/// Loop, Zoomorph and a Merge of the two east run-offs.
fn terminations() -> Design {
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let mut d = Design::grid(g);
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A, Hand::Left), kind: TerminationKind::Loop });
    d.terminations.push(Termination {
        at: at(1, 2, EdgeEnd::B, Hand::Left),
        kind: TerminationKind::Zoomorph { glyph: "knot.heads.hound".into() },
    });
    d.terminations.push(Termination {
        at: at(12, 1, EdgeEnd::B, Hand::Left),
        kind: TerminationKind::Merge { with: at(12, 3, EdgeEnd::B, Hand::Left) },
    });
    d
}

#[test]
fn borders_lay_out_in_both_modes_and_incrementally() {
    for (name, d) in designs() {
        let k = knot(&d);
        for mode in [GeometryMode::Painted, GeometryMode::True] {
            let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
            let s = layout(&k, &d, &Style::default(), Purpose::Screen, &opts).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(s.summary.strands, k.strands().len(), "{name}");
            assert!(items(&s, Role::Centreline).count() >= k.strands().len(), "{name}");
            let mut b = LayoutBuilder::new(&k, &d, &Style::default(), Purpose::Screen, &opts).unwrap();
            while !b.step(5).is_finished() {}
            assert_eq!(b.finish().unwrap(), s, "{name}: LayoutBuilder == layout");
        }
    }
}

#[test]
fn border_source_label_and_bounds() {
    let d = Design::border(BorderSource::new(BorderPath::Rectangle { w: 24.0, h: 16.0 }, unit()));
    let s = layout(&knot(&d), &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    assert!(s.summary.source_label.starts_with("rectangle border"), "{}", s.summary.source_label);
    // A 10 mm cell: the frame's centre line is 240 × 160 mm, the band 2 cells wide.
    assert!((s.bounds.width() - 260.0).abs() < 3.0, "{:?}", s.bounds);
    assert!((s.bounds.height() - 180.0).abs() < 3.0, "{:?}", s.bounds);
    assert!(s.construction.is_none());
}

#[test]
fn straight_border_is_the_tiled_grid_drawing() {
    // A straight Border at zero stretch draws exactly like the tiled Grid.
    let b = BorderSource::straight(unit(), 4);
    let mut g = GridSource::new(12, 2);
    for k in 0..4 {
        g.breaks.insert(Pivot::new(3 + 6 * k, 2), Break::Horizontal);
    }
    let (db, dg) = (Design::border(b), Design::grid(g));
    let opts = LayoutOptions::default();
    let sb = layout(&knot(&db), &db, &Style::default(), Purpose::Screen, &opts).unwrap();
    let sg = layout(&knot(&dg), &dg, &Style::default(), Purpose::Screen, &opts).unwrap();
    // The Border is centred on its path (y = 0); the Grid starts at y = 0.
    // (Crossings are numbered block by block in a Border, row-major in a Grid.)
    let key = |c: &knotwork_geom::CrossingInfo, dy: f64| {
        let r = |v: f64| (v * 1000.0).round() as i64;
        (r(c.at.x), r(c.at.y + dy), r(c.over_tangent.x), r(c.over_tangent.y))
    };
    let mut a: Vec<_> = sb.crossings.iter().map(|c| key(c, 10.0)).collect();
    let mut b: Vec<_> = sg.crossings.iter().map(|c| key(c, 0.0)).collect();
    a.sort();
    b.sort();
    assert_eq!(a, b);
    let total = |s: &knotwork_geom::Scene| s.strands.iter().map(|s| s.length_mm).sum::<f64>();
    assert!((total(&sb) - total(&sg)).abs() < 1e-6);
}

#[test]
fn ends_report_loops_zoomorph_necks_and_merges_close() {
    let d = terminations();
    let k = knot(&d);
    let s = layout(&k, &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    let loops: Vec<_> = s.ends.iter().filter(|e| e.kind == EndKind::Loop).collect();
    assert_eq!(loops.len(), 2, "one Loop cuts a corner into two looped ends");
    let necks: Vec<_> = s
        .ends
        .iter()
        .filter(|e| matches!(&e.kind, EndKind::Zoomorph { glyph } if glyph == "knot.heads.hound"))
        .collect();
    assert_eq!(necks.len(), 2);
    for e in &s.ends {
        assert!((e.tangent.hypot() - 1.0).abs() < 1e-9);
        assert_eq!(e.width_mm, s.width_mm);
        // The anchor is the end of the strand's centreline.
        let pts = centreline_points(&s, e.strand);
        let p = if e.at_end { *pts.last().unwrap() } else { pts[0] };
        assert!((p - e.at).hypot() < 1e-6 || e.kind == EndKind::Loop, "{e:?} vs {p:?}");
    }
    // The merged run-offs leave no run-off ends.
    assert!(s.ends.iter().all(|e| e.kind != EndKind::RunOff));
    // Ends come in Strand order, start before end.
    let order: Vec<(u32, bool)> = s.ends.iter().map(|e| (e.strand, e.at_end)).collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted);
}

#[test]
fn merged_strand_is_one_continuous_centreline() {
    // Solomon's knot with one corner of each Strand merged: one closed Strand.
    let d0 = plait(2, 2);
    let k0 = knot(&d0);
    let sc = k0.scaffold();
    let a = sc.corner_of(k0.strands()[0].route[0]);
    let b = sc.corner_of(k0.strands()[1].route[0]);
    let mut d = d0.clone();
    d.terminations.push(Termination {
        at: knotwork_core::corner_ref(&k0, a),
        kind: TerminationKind::Merge { with: knotwork_core::corner_ref(&k0, b) },
    });
    let k = knot(&d);
    assert_eq!(k.strands().len(), 1);
    let s = layout(&k, &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    assert_eq!(s.strands.len(), 1);
    assert!(s.strands[0].closed);
    let c = items(&s, Role::Centreline).next().unwrap();
    assert!(matches!(c.path.elements().last(), Some(knotwork_geom::kurbo::PathEl::ClosePath)));
}

#[test]
fn painted_and_true_agree_on_borders() {
    let mut seen = Vec::new();
    for (name, d) in [
        ("rect", Design::border(BorderSource::new(BorderPath::Rectangle { w: 12.0, h: 8.0 }, unit()))),
        ("capsule", capsule_design()),
        ("grid-equivalent", grid_equivalent()),
    ] {
        let p = parity::parity(&d, 150.0, false);
        eprintln!("{name}: {:.2}", p.percent);
        assert!(p.percent >= 98.5, "{name}: {:.2} %", p.percent);
        seen.push(p.percent);
    }
    // The joined Capsule draws exactly like the equivalent Grid.
    assert_eq!(seen[1], seen[2]);
}

#[path = "common/parity.rs"]
mod parity;

fn grid_equivalent() -> Design {
    let mut g = GridSource::new(6, 2);
    g.breaks.insert(Pivot::new(10, 1), Break::Vertical);
    Design::grid(g)
}
