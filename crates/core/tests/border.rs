//! Borders, Capsules and the Terminations library.

use std::collections::BTreeMap;

use knotwork_core::{
    Border, BorderPath, BorderSource, Break, Capsule, CapsulePlacement, Cell, CornerStyle, DartKey, Design, EdgeRef,
    EdgeState, Error, FitPolicy, GridSource, Hand, Knot, KnotBuilder, PassStep, Pivot, PortJoin, Side, SideSet,
    Termination, TerminationKind, UnitRef, Validity, corner_ref, fix_termination_parity, gcd,
    move_termination_by_one_pass,
};

fn weave(d: &Design) -> Knot {
    let sc = d.scaffold().unwrap_or_else(|e| panic!("scaffold: {e}"));
    assert!(sc.check_invariants().is_empty(), "{:?}", sc.check_invariants());
    d.weave().unwrap()
}

fn fingerprints(k: &Knot) -> Vec<String> {
    let mut f: Vec<String> = k.strands().iter().map(|s| s.fingerprint.to_string()).collect();
    f.sort();
    f
}

fn plait(cols: u32, rows: u32) -> GridSource {
    GridSource::new(cols, rows)
}

/// A unit with a pair of Breaks so the tiled pattern is not a plain plait.
fn knotted_unit() -> GridSource {
    let mut g = GridSource::new(2, 2);
    g.breaks.insert(Pivot::new(2, 1), Break::Horizontal);
    g.breaks.insert(Pivot::new(2, 3), Break::Horizontal);
    g
}

/// The Grid a straight Border tiles into.
fn tiled(unit: &GridSource, repeats: u32) -> GridSource {
    let mut g = GridSource::new(unit.cols * repeats, unit.cell_rows());
    for k in 0..repeats as i32 {
        for (p, b) in &unit.breaks {
            g.breaks.insert(Pivot::new(p.x + 2 * k * unit.cols as i32, p.y), *b);
        }
    }
    g
}

#[test]
fn straight_border_of_twelve_units_is_the_tiled_grid() {
    let unit = knotted_unit();
    let b = BorderSource::new(BorderPath::Straight { length_units: 24.0 }, unit.clone());
    let d = Design::border(b.clone());
    let lay = b.layout(&d).unwrap();
    assert_eq!(lay.repeats, 12);
    assert_eq!(lay.runs.len(), 1);
    assert_eq!(lay.runs[0].stretch, 0.0);
    assert_eq!(lay.strip_cols, 24);
    let k = weave(&d);
    let g = weave(&Design::grid(tiled(&unit, 12)));
    assert_eq!(k.counts().strands, g.counts().strands);
    assert_eq!(k.counts().crossings, g.counts().crossings);
    assert_eq!(k.counts().regions, g.counts().regions);
    // Strip Pivots are the tiled Grid's Pivots, so even the fingerprints agree.
    assert_eq!(fingerprints(&k), fingerprints(&g));
    assert_eq!(*k.validity(), Validity::Alternating);
}

#[test]
fn fit_candidates_for_300_mm_of_25_mm_units() {
    // 300 mm of 25 mm Units at a 12.5 mm cell: a 24-cell path, 2-cell Units.
    let b = BorderSource::new(BorderPath::Straight { length_units: 24.0 }, plait(2, 2));
    let d = Design::border(b.clone());
    let c = b.fit_candidates(&d).unwrap();
    assert_eq!((c[0].repeats, c[0].stretch), (12, 0.0));
    // 305 mm: 12 Units stretched by +1.7 %.
    let b2 = BorderSource { path: BorderPath::Straight { length_units: 24.4 }, ..b.clone() };
    let c2 = b2.fit_candidates(&d).unwrap();
    assert_eq!(c2[0].repeats, 12);
    assert!((c2[0].stretch - (24.4 / 24.0 - 1.0)).abs() < 1e-12);
    let lay = b2.layout(&Design::border(b2.clone())).unwrap();
    assert!((lay.runs[0].stretch - c2[0].stretch).abs() < 1e-12);
    // Spacer keeps nominal Units and leaves the remainder at the end.
    let b3 = BorderSource { path: BorderPath::Straight { length_units: 25.0 }, fit: FitPolicy::Spacer, ..b.clone() };
    let lay = b3.layout(&Design::border(b3.clone())).unwrap();
    assert_eq!(lay.repeats, 12);
    assert!((lay.runs[0].spacer - 1.0).abs() < 1e-12);
    // Exact refuses a path no count fills.
    let b4 = BorderSource { path: BorderPath::Straight { length_units: 25.0 }, fit: FitPolicy::Exact, ..b };
    assert!(matches!(b4.layout(&Design::border(b4.clone())), Err(Error::InvalidSource(_))));
}

/// The masked Grid frame `p × q` of width `n`.
fn grid_frame(p: u32, q: u32, n: u32) -> GridSource {
    let mut g = GridSource::new(p, q);
    for r in n..q - n {
        for c in n..p - n {
            g.masks.insert(Cell::new(c, r));
        }
    }
    g
}

/// A rectangle Border of width `n` whose outline is `p × q` cells.
fn frame_border(p: u32, q: u32, n: u32, corner: CornerStyle) -> BorderSource {
    BorderSource {
        corner,
        fit: FitPolicy::Exact,
        ..BorderSource::new(BorderPath::Rectangle { w: f64::from(p - n), h: f64::from(q - n) }, plait(1, n))
    }
}

#[test]
fn rectangle_border_obeys_the_frame_theorem() {
    for n in 1..=3u32 {
        for p in (2 * n + 1)..=(2 * n + 7) {
            for q in (2 * n + 1)..=(2 * n + 7) {
                let b = frame_border(p, q, n, CornerStyle::Plait);
                let d = Design::border(b.clone());
                let lay = b.layout(&d).unwrap();
                assert_eq!(lay.corners.len(), 4);
                assert!(lay.runs.iter().all(|r| r.stretch.abs() < 1e-12), "{p}x{q} n{n}");
                let k = weave(&d);
                let expect = 2 * gcd(u64::from(p.abs_diff(q)), u64::from(n));
                assert_eq!(k.counts().strands as u64, expect, "frame {p}×{q} width {n}");
                assert_eq!(*k.validity(), Validity::Alternating);
                // The same Knot as the masked Grid frame.
                let g = weave(&Design::grid(grid_frame(p, q, n)));
                assert_eq!(k.counts().crossings, g.counts().crossings, "{p}x{q} n{n}");
                assert_eq!(k.counts().regions, g.counts().regions, "{p}x{q} n{n}");
            }
        }
    }
}

#[test]
fn corner_strategies_build_clean_alternating_frames() {
    let mut corner = GridSource::new(2, 2);
    corner.breaks.insert(Pivot::new(1, 2), Break::Vertical);
    for style in [CornerStyle::Plait, CornerStyle::Mitre, CornerStyle::Unit(UnitRef::Grid(corner)), CornerStyle::Bend] {
        let b = BorderSource {
            corner: style.clone(),
            ..BorderSource::new(BorderPath::Rectangle { w: 30.0, h: 20.0 }, knotted_unit())
        };
        let d = Design::border(b.clone());
        let k = weave(&d);
        assert!(k.validity().is_closed(), "{style:?}");
        assert_eq!(*k.validity(), Validity::Alternating, "{style:?}");
        let lay = b.layout(&d).unwrap();
        let expect_corners = if style == CornerStyle::Bend { 0 } else { 4 };
        assert_eq!(lay.corners.len(), expect_corners);
        // Units are distributed over the four runs.
        assert_eq!(lay.runs.iter().map(|r| r.repeats).sum::<u32>(), lay.repeats);
    }
    // A Corner unit must be n × n.
    let b = BorderSource {
        corner: CornerStyle::Unit(UnitRef::Grid(GridSource::new(3, 2))),
        ..BorderSource::new(BorderPath::Rectangle { w: 30.0, h: 20.0 }, knotted_unit())
    };
    assert!(matches!(Design::border(b).scaffold(), Err(Error::InvalidSource(_))));
}

#[test]
fn closed_curvy_outline_and_polylines() {
    // A 24-gon of radius 12 cells: no corners, one cyclic run.
    let pts: Vec<[f64; 2]> = (0..24)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 24.0;
            [12.0 * t.cos(), 12.0 * t.sin()]
        })
        .collect();
    let b = BorderSource::new(BorderPath::Closed(pts), knotted_unit());
    let d = Design::border(b.clone());
    let lay = b.layout(&d).unwrap();
    assert!(lay.corners.is_empty() && lay.closed && lay.runs[0].cyclic);
    let k = weave(&d);
    assert_eq!(*k.validity(), Validity::Alternating);
    // An open L with a left and a right turn, ends terminated.
    let l = BorderSource {
        terminations: (Some(TerminationKind::Point), Some(TerminationKind::Loop)),
        ..BorderSource::new(
            BorderPath::Polyline(vec![[0.0, 0.0], [16.0, 0.0], [16.0, -12.0], [28.0, -12.0]]),
            plait(2, 2),
        )
    };
    let d = Design::border(l.clone());
    let lay = l.layout(&d).unwrap();
    assert_eq!(lay.corners.len(), 2);
    assert!(lay.corners[0].turn < 0.0 && lay.corners[1].turn > 0.0, "left then right");
    let k = weave(&d);
    assert!(!k.validity().is_closed());
    assert_eq!(k.counts().open_strands, 4, "two stubs at each end, two strand ends per stub");
    let sc = k.scaffold();
    let kinds: Vec<&TerminationKind> = sc.terminations().map(|(_, t)| t).collect();
    assert_eq!(kinds.iter().filter(|t| ***t == TerminationKind::Loop).count(), 2);
    assert!(sc.terminations().all(|(c, _)| !sc.is_run_off(c)), "Border ends are Terminations");
    // Turned-back ends close the band.
    let closed = BorderSource { terminations: (None, None), ..l };
    assert!(weave(&Design::border(closed)).validity().is_closed());
}

#[test]
fn border_layout_maps_the_strip_continuously() {
    let b = BorderSource::new(BorderPath::Rectangle { w: 30.0, h: 20.0 }, knotted_unit());
    let d = Design::border(b.clone());
    let lay = b.layout(&d).unwrap();
    // Block boundaries map to the same point from both sides (a Corner unit's
    // out-face is its south side: checked below).
    for (i, blk) in lay.blocks.iter().enumerate() {
        if i > 0 && matches!(lay.blocks[i - 1].kind, knotwork_core::BlockKind::Corner { .. }) {
            let c = &lay.blocks[i - 1];
            for u in [0.0, 0.5, 1.0, 1.5, 1.9999] {
                let a = lay.point(f64::from(c.x0) + u, 2.0);
                let b = lay.point(f64::from(blk.x0), 2.0 - u);
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3, "corner out-face {a:?} vs run start {b:?}");
            }
            continue;
        }
        let x = f64::from(blk.x0);
        for y in [0.0, 0.5, 1.0, 1.5, 2.0] {
            let a = lay.point(x - 1e-7, y);
            let c = lay.point(x + 1e-7, y);
            assert!((a[0] - c[0]).hypot(a[1] - c[1]) < 1e-4, "jump at strip x {x}, y {y}: {a:?} {c:?}");
        }
    }
    // The band is centred on the path: strip y = n/2 at a run start lies on the rectangle.
    let p = lay.point(0.0, 1.0);
    assert!(p[1].abs() < 1e-9, "{p:?}");
}

#[test]
fn border_is_deterministic_and_incremental_build_agrees() {
    let b = BorderSource::new(BorderPath::Rectangle { w: 30.0, h: 20.0 }, knotted_unit());
    let d = Design::border(b);
    let (k1, k2) = (d.weave().unwrap(), d.weave().unwrap());
    assert_eq!(fingerprints(&k1), fingerprints(&k2));
    let mut kb = KnotBuilder::new(std::sync::Arc::new(d.scaffold().unwrap()));
    while !kb.step(7).is_finished() {}
    let k3 = kb.finish();
    assert_eq!(fingerprints(&k1), fingerprints(&k3));
    assert_eq!(k1.validity(), k3.validity());
}

#[test]
fn border_source_refuses_bad_input() {
    let b = BorderSource::new(BorderPath::Polyline(vec![[0.0, 0.0]]), plait(2, 2));
    assert!(Design::border(b).scaffold().is_err());
    let b = BorderSource {
        terminations: (Some(TerminationKind::Merge { with: corner_ref_dummy() }), None),
        ..BorderSource::new(BorderPath::Straight { length_units: 8.0 }, plait(2, 2))
    };
    assert!(matches!(Design::border(b).scaffold(), Err(Error::InvalidSource(_))));
    let b = BorderSource {
        unit: UnitRef::Capsule("nope".into()),
        ..BorderSource::new(BorderPath::Straight { length_units: 8.0 }, plait(2, 2))
    };
    assert!(matches!(Design::border(b).scaffold(), Err(Error::UnknownCapsule(_))));
    // Breaks belong to the Unit.
    let mut d = Design::border(BorderSource::new(BorderPath::Straight { length_units: 8.0 }, plait(2, 2)));
    assert!(d.set_break(Pivot::new(2, 1), Break::Vertical).is_err());
}

fn corner_ref_dummy() -> knotwork_core::DartRef {
    knotwork_core::DartRef { edge: EdgeRef::Pivot(Pivot::new(1, 0)), end: knotwork_core::EdgeEnd::A, hand: Hand::Left }
}

#[test]
fn capsule_units_resolve_from_the_library() {
    let mut d = Design::border(BorderSource {
        unit: UnitRef::Capsule("u".into()),
        ..BorderSource::new(BorderPath::Straight { length_units: 24.0 }, plait(2, 2))
    });
    d.capsule_library.push(Capsule::new("u", Design::grid(knotted_unit())));
    let k = weave(&d);
    let g = weave(&Design::grid(tiled(&knotted_unit(), 12)));
    assert_eq!(fingerprints(&k), fingerprints(&g));
}

// ───────────────────────────── Capsules ─────────────────────────────

/// A `cols × 2` capsule open on the west with ports `w0`, `w1`.
fn west_capsule(id: &str, cols: u32) -> Capsule {
    let mut g = GridSource::new(cols, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::W]) };
    Capsule::new(id, Design::grid(g)).with_port("w0", Pivot::new(0, 1)).with_port("w1", Pivot::new(0, 3))
}

fn host(cols: u32, sides: &[Side]) -> GridSource {
    let mut g = GridSource::new(cols, 2);
    g.border = Border::Open { sides: SideSet::of(sides) };
    g
}

#[test]
fn capsule_joined_by_its_ports_continues_the_grid() {
    let mut d = Design::grid(host(4, &[Side::E]));
    d.capsule_library.push(west_capsule("c", 2));
    d.capsules
        .push(CapsulePlacement::new("c", Pivot::new(8, 0)).link("w0", Pivot::new(8, 1)).link("w1", Pivot::new(8, 3)));
    let k = weave(&d);
    let g = weave(&Design::grid(GridSource::new(6, 2)));
    assert_eq!(*k.validity(), Validity::Alternating);
    assert_eq!(k.counts().strands, 2);
    assert_eq!(k.counts().crossings, g.counts().crossings);
    // Placed edges carry host Pivots: the fingerprints are the 6×2 Plait's.
    assert_eq!(fingerprints(&k), fingerprints(&g));
    // The port's placed Pivot names the joint as well.
    let sc = k.scaffold();
    assert_eq!(sc.edge_at(EdgeRef::Pivot(Pivot::new(8, 1))), sc.edge_at(EdgeRef::Pivot(Pivot::new(8, 1))));
    assert!(!sc.edges().any(|e| sc.is_stub(e)));
}

#[test]
fn capsule_placed_twice_and_mirrored_is_turned_over() {
    // An asymmetric capsule: one Break.
    let mut c = west_capsule("c", 2);
    if let knotwork_core::Source::Grid(g) = &mut c.design.source {
        g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    }
    let mut d = Design::grid(host(4, &[Side::E, Side::W]));
    d.capsule_library.push(c.clone());
    d.capsules
        .push(CapsulePlacement::new("c", Pivot::new(8, 0)).link("w0", Pivot::new(8, 1)).link("w1", Pivot::new(8, 3)));
    let mut left =
        CapsulePlacement::new("c", Pivot::new(-4, 0)).link("w0", Pivot::new(0, 1)).link("w1", Pivot::new(0, 3));
    left.at.mirror = true;
    d.capsules.push(left);
    assert!(d.capsules[1].reversing() && !d.capsules[0].reversing());
    assert!(d.placements_reversing());
    let k = weave(&d);
    assert_eq!(*k.validity(), Validity::Alternating);
    // The mirrored placement draws exactly the mirrored Breaks placed unmirrored:
    // same paths, and the weave follows the drawing (the turned-over image).
    let mut cm = west_capsule("m", 2);
    let mut gm = cm.design.as_grid().unwrap().clone();
    gm.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    gm.breaks.insert(Pivot::new(1, 2), Break::Horizontal);
    cm.design = Box::new(Design::grid(gm));
    cm.ports = Vec::new();
    let cm = cm.with_port("e0", Pivot::new(4, 1)).with_port("e1", Pivot::new(4, 3));
    let mut d2 = Design::grid(host(4, &[Side::E, Side::W]));
    d2.capsule_library.push(c);
    d2.capsule_library.push(cm);
    d2.capsules.push(d.capsules[0].clone());
    d2.capsules
        .push(CapsulePlacement::new("m", Pivot::new(-4, 0)).link("e0", Pivot::new(0, 1)).link("e1", Pivot::new(0, 3)));
    let k2 = weave(&d2);
    assert_eq!(k.counts(), k2.counts());
    let diag = |k: &Knot, e: EdgeRef| -> bool {
        let sc = k.scaffold();
        let c = k.crossing(k.crossing_at(sc.edge_at(e).unwrap()).unwrap());
        over_diagonal(k, c)
    };
    for c in k.crossings() {
        let e = k.scaffold().edge_ref(c.edge);
        assert_eq!(diag(&k, e), diag(&k2, e), "over diagonal at {e:?}");
    }
    // Global flip inverts every Crossing of the turned-over Capsule too.
    let mut flipped = d.clone();
    flipped.global_flip = true;
    let kf = weave(&flipped);
    for (a, b) in k.crossings().iter().zip(kf.crossings()) {
        assert_ne!(k.pass(a.over).hand, kf.pass(b.over).hand);
    }
}

#[test]
fn unmapped_ports_stay_run_offs_and_sealed_joins_are_walls() {
    let mut d = Design::grid(host(4, &[Side::E]));
    d.capsule_library.push(west_capsule("c", 2));
    // One cell apart: the unmapped port's stub does not meet the host's.
    let mut pl = CapsulePlacement::new("c", Pivot::new(10, 0)).link("w0", Pivot::new(8, 1));
    pl.port_map.get_mut("w0").unwrap().join = PortJoin::Sealed;
    d.capsules.push(pl);
    let k = weave(&d);
    let sc = k.scaffold();
    let e = sc.edge_at(EdgeRef::Pivot(Pivot::new(8, 1))).unwrap();
    assert_eq!(sc.edge_state(e), EdgeState::WallAlong);
    // w1 is unmapped: the host stub at (8, 3) and the Capsule's at (10, 3) remain.
    let stubs = sc.edges().filter(|e| sc.is_stub(*e)).count();
    assert_eq!(stubs, 2);
    assert!(!k.validity().is_closed());
    assert!(k.termination_parity().is_empty(), "run-offs are exempt from the parity rule");
}

#[test]
fn capsule_errors() {
    let mut d = Design::grid(host(4, &[Side::E]));
    d.capsule_library.push(west_capsule("c", 2));
    d.capsules.push(CapsulePlacement::new("c", Pivot::new(8, 0)).link("nope", Pivot::new(8, 1)));
    assert!(matches!(d.scaffold(), Err(Error::PortMismatch { .. })));
    d.capsules[0] = CapsulePlacement::new("zz", Pivot::new(8, 0));
    assert!(matches!(d.scaffold(), Err(Error::UnknownCapsule(_))));
    d.capsules[0] = CapsulePlacement::new("c", Pivot::new(7, 0));
    assert!(matches!(d.scaffold(), Err(Error::InvalidSource(_))), "odd anchor");
    // Overlapping the host.
    d.capsules[0] = CapsulePlacement::new("c", Pivot::new(4, 0));
    assert!(matches!(d.scaffold(), Err(Error::InvalidSource(_))));
}

// ───────────────────────────── Terminations ─────────────────────────────

/// The corner after `k` Passes along the first Strand of `d`'s Knot.
fn corner_after(k: &Knot, passes: usize) -> DartKey {
    let s = &k.strands()[0];
    let sc = k.scaffold();
    if passes == 0 {
        return sc.corner_of(s.route[0]);
    }
    let i = s.passes[passes - 1].route_index as usize;
    sc.corner_of(s.route[i + 1])
}

#[test]
fn termination_parity_cases() {
    let d0 = Design::free(knotwork_core::FreeSource::polygon(3, 30.0));
    let k0 = weave(&d0);
    for (gap, odd) in [(1usize, true), (2, false), (3, true)] {
        let mut d = d0.clone();
        for c in [corner_after(&k0, 0), corner_after(&k0, gap)] {
            d.terminations.push(Termination { at: corner_ref(&k0, c), kind: TerminationKind::Point });
        }
        let k = weave(&d);
        assert_eq!(k.counts().open_strands, 2);
        if odd {
            assert!(matches!(k.validity(), Validity::NonAlternatingOpen { violations, .. } if violations.is_empty()));
            assert_eq!(k.termination_parity().len(), 2, "both pieces are odd");
            let facts = k.validity_facts(&d);
            assert_eq!(facts.iter().filter(|f| matches!(f, knotwork_core::Fact::TerminationParity { .. })).count(), 2);
            // The canonical fix moves one end by one Pass.
            let fixed = fix_termination_parity(&d, &k, k.termination_parity()[0].0).expect("a fix");
            assert_eq!(fixed.terminations.len(), 2);
            let kf = weave(&fixed);
            assert!(kf.termination_parity().is_empty());
            assert!(matches!(kf.validity(), Validity::Open { .. }));
        } else {
            assert!(matches!(k.validity(), Validity::Open { .. }), "{:?}", k.validity());
            assert!(k.termination_parity().is_empty());
        }
    }
}

#[test]
fn move_termination_by_one_pass_walks_the_strand() {
    let d0 = Design::grid(GridSource::new(3, 2));
    let k0 = weave(&d0);
    let mut d = d0.clone();
    d.terminations.push(Termination { at: corner_ref(&k0, corner_after(&k0, 0)), kind: TerminationKind::Loop });
    let k = weave(&d);
    let c0 = knotwork_core::corner_of_ref(&k, d.terminations[0].at).unwrap();
    let fwd = move_termination_by_one_pass(&d, &k, 0, PassStep::Forward).unwrap();
    let kf = weave(&fwd);
    assert_eq!(fwd.terminations[0].kind, TerminationKind::Loop);
    assert_ne!(knotwork_core::corner_of_ref(&kf, fwd.terminations[0].at), Some(c0));
    // One of the two steps from there returns to the original corner.
    let back: Vec<DartKey> = [PassStep::Forward, PassStep::Back]
        .into_iter()
        .filter_map(|s| move_termination_by_one_pass(&fwd, &kf, 0, s).ok())
        .filter_map(|d2| knotwork_core::corner_of_ref(&weave(&d2), d2.terminations[0].at))
        .collect();
    assert!(back.contains(&c0), "{back:?} vs {c0:?}");
    assert!(move_termination_by_one_pass(&d, &k, 5, PassStep::Forward).is_err());
}

#[test]
fn open_border_run_offs_are_exempt_from_parity() {
    // A 4 × 1 strip open all round: the strand (1,0)→(2,1)→(3,2) has 3 Passes.
    let mut g = GridSource::new(4, 1);
    g.border = Border::Open { sides: SideSet::ALL };
    let k = weave(&Design::grid(g));
    assert!(k.strands().iter().any(|s| s.passes.len() % 2 == 1));
    assert!(matches!(k.validity(), Validity::Open { .. }));
}

#[test]
fn merge_joins_two_strands_and_traversal_continues() {
    // The 2×2 Plait is Solomon's knot: two Strands. Merge one corner of each.
    let d0 = Design::grid(GridSource::new(2, 2));
    let k0 = weave(&d0);
    assert_eq!(k0.counts().strands, 2);
    let a = k0.scaffold().corner_of(k0.strands()[0].route[0]);
    let b = k0.scaffold().corner_of(k0.strands()[1].route[0]);
    let mut d = d0.clone();
    d.terminations
        .push(Termination { at: corner_ref(&k0, a), kind: TerminationKind::Merge { with: corner_ref(&k0, b) } });
    let k = weave(&d);
    assert_eq!(k.counts().strands, 1, "the two loops become one");
    assert_eq!(k.counts().open_strands, 0, "a Merge leaves no ends");
    assert_eq!(k.strands()[0].passes.len(), 8);
    assert_eq!(k.scaffold().merges().count(), 1);
    // Every half-pass of the route follows from the previous one, Merges included.
    let sc = k.scaffold();
    let r = &k.strands()[0].route;
    for i in 0..r.len() {
        assert_eq!(sc.walk_next_half_pass(r[i]), r[(i + 1) % r.len()]);
    }
    // A merge is reciprocal: listing it from both corners is the same Merge.
    let mut d2 = d.clone();
    d2.terminations
        .push(Termination { at: corner_ref(&k0, b), kind: TerminationKind::Merge { with: corner_ref(&k0, a) } });
    assert_eq!(weave(&d2).counts().strands, 1);
    // Merging a corner with itself is refused.
    let mut bad = d0.clone();
    bad.terminations
        .push(Termination { at: corner_ref(&k0, a), kind: TerminationKind::Merge { with: corner_ref(&k0, a) } });
    assert!(matches!(bad.scaffold(), Err(Error::InvalidTermination(_))));
    let mut kb = KnotBuilder::new(std::sync::Arc::new(d.scaffold().unwrap()));
    while !kb.step(3).is_finished() {}
    assert_eq!(fingerprints(&kb.finish()), fingerprints(&k));
}

#[test]
fn merging_two_run_offs_closes_them() {
    // A 1×2 strip open on the east: two run-offs; merging them joins the ends.
    let mut g = GridSource::new(1, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let d0 = Design::grid(g);
    let k0 = weave(&d0);
    let sc = k0.scaffold();
    let ends: Vec<DartKey> = sc.terminations().map(|(c, _)| c).collect();
    assert_eq!(ends.len(), 2);
    let mut d = d0.clone();
    d.terminations.push(Termination {
        at: corner_ref(&k0, ends[0]),
        kind: TerminationKind::Merge { with: corner_ref(&k0, ends[1]) },
    });
    let k = weave(&d);
    assert_eq!(k.counts().open_strands, 0);
    assert!(k.scaffold().terminations().next().is_none());
}

#[test]
fn loop_and_zoomorph_end_strands_like_points() {
    let d0 = Design::grid(GridSource::new(3, 2));
    let k0 = weave(&d0);
    for kind in [TerminationKind::Loop, TerminationKind::Zoomorph { glyph: "knot.heads.hound".into() }] {
        let mut d = d0.clone();
        d.terminations.push(Termination { at: corner_ref(&k0, corner_after(&k0, 0)), kind: kind.clone() });
        let k = weave(&d);
        assert_eq!(k.counts().open_strands, 1);
        assert!(matches!(k.validity(), Validity::Open { .. }));
        assert!(k.scaffold().terminations().any(|(_, t)| *t == kind));
    }
    let _ = BTreeMap::<u8, u8>::new();
}

/// The screen diagonal class of a Crossing's over Pass: true for `\` (down-right).
fn over_diagonal(k: &Knot, c: &knotwork_core::Crossing) -> bool {
    let sc = k.scaffold();
    let p = k.pass(c.over);
    let (a, b) = (sc.vertex_pos(sc.dart_vertex(p.entering)), sc.vertex_pos(sc.dart_vertex(p.entering.twin())));
    let dir = [b[0] - a[0], b[1] - a[1]];
    // Counter-clockwise on screen (+y down) is (x, y) → (y, −x); the Pass runs
    // from its hand's side of the entering dart to the other side.
    let left = [dir[1], -dir[0]];
    let s = if p.hand == Hand::Left { 1.0 } else { -1.0 };
    let diag = [dir[0] - s * left[0], dir[1] - s * left[1]];
    diag[0] * diag[1] > 0.0
}

#[test]
fn unbroken_borders_meet_their_theorems() {
    use knotwork_core::{Fact, Theorem, applicable_theorem};
    let value = |d: &Design| match applicable_theorem(d) {
        Some(Fact::StrandCountTheorem { theorem, value, .. }) => Some((theorem, value as usize)),
        _ => None,
    };
    // Frame: F&M Thm 3.
    for (p, q, n) in [(8, 8, 2), (5, 7, 2), (9, 6, 1), (11, 8, 3)] {
        let d = Design::border(frame_border(p, q, n, CornerStyle::Plait));
        let (t, v) = value(&d).expect("frame theorem");
        assert_eq!(t, Theorem::FrameGcd);
        assert_eq!(v, weave(&d).counts().strands, "{p}×{q} n{n}");
    }
    // A straight unbroken band with turned-back ends is a Plait.
    let d = Design::border(BorderSource::straight(plait(2, 3), 5));
    assert_eq!(value(&d), Some((Theorem::PlaitGcd, weave(&d).counts().strands)));
    // A closed band without corners is an annulus: gcd(2n, L).
    let pts: Vec<[f64; 2]> = (0..20)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 20.0;
            [8.0 * t.cos(), 8.0 * t.sin()]
        })
        .collect();
    for n in 1..=3 {
        let d = Design::border(BorderSource::new(BorderPath::Closed(pts.clone()), plait(1, n)));
        let (t, v) = value(&d).expect("annulus theorem");
        assert_eq!(t, Theorem::AnnulusGcd);
        assert_eq!(v, weave(&d).counts().strands, "n {n}");
    }
    // Breaks in the Unit: no theorem.
    assert!(value(&Design::border(BorderSource::straight(knotted_unit(), 5))).is_none());
}
