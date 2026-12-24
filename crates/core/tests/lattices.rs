//! S1 for Polar and lattice Sources: annulus `gcd(2p, q)`
//! including half-integer rings, disc and rosette, Mercat's triangle count,
//! hexagonal and tilted lattices, cylinder and torus wraps.

use knotwork_core::{
    Axis, Break, Cell, Design, EdgeRef, EdgeState, Half, KnownKnot, LatticeExtent, LatticeKind, LatticeSource, Pivot,
    PolarKind, PolarSource, Source, SymmetryOp, Theorem, Validity, Wrap, gcd, known_knot, orbits,
};

fn weave(d: &Design) -> knotwork_core::Knot {
    let k = d.weave().unwrap_or_else(|e| panic!("{e}"));
    let fails = k.scaffold().check_invariants();
    assert!(fails.is_empty(), "{fails:?}");
    k
}

fn annulus(q: u32, rings: Half) -> Design {
    Design::polar(PolarSource::annulus(q, rings))
}

/// Shadow Euler check: `V − E + F = χ` on the knot shadow, with
/// `V = crossings`, `E = 2·crossings`, `F = regions` and one extra unit per
/// further connected component; `χ = 2` in the plane, `0` on the torus.
fn shadow_euler_holds(k: &knotwork_core::Knot) -> bool {
    let c = k.counts();
    let chi = if k.scaffold().genus() == 1 { 0 } else { 2 };
    c.crossings as i64 - 2 * c.crossings as i64 + c.regions as i64 == chi + c.shadow_components as i64 - 1
}

#[test]
fn annulus_integer_rings_gcd_2p_q() {
    for p in 1..=6u32 {
        for q in 3..=12u32 {
            let k = weave(&annulus(q, Half::int(p)));
            let want = gcd(2 * u64::from(p), u64::from(q)) as usize;
            assert_eq!(k.strands().len(), want, "annulus {p}×{q}");
            assert_eq!(*k.validity(), Validity::Alternating, "annulus {p}×{q}");
            // q·p tangential + q·(p − 1) radial edges, one crossing each.
            assert_eq!(k.crossings().len() as u32, q * p + q * (p - 1), "annulus {p}×{q}");
            assert!(shadow_euler_holds(&k), "annulus {p}×{q}");
        }
    }
}

#[test]
fn annulus_half_integer_rings_gcd_2p_q() {
    // p = n + ½: 2p = 2n + 1 strings cross every radial line.
    let table = [
        (Half(3), 3, 3), // 1.5 × 3: Borromean rings
        (Half(3), 4, 1),
        (Half(3), 6, 3),
        (Half(5), 5, 5),
        (Half(5), 12, 1),
        (Half(5), 10, 5),
        (Half(7), 7, 7),
        (Half(7), 14, 7),
        (Half(9), 9, 9),
        (Half(1), 5, 1),
    ];
    for (rings, q, want) in table {
        let k = weave(&annulus(q, rings));
        assert_eq!(k.strands().len(), want, "annulus {rings}×{q}");
        assert_eq!(want as u64, gcd(u64::from(rings.0), u64::from(q)));
        assert_eq!(*k.validity(), Validity::Alternating, "annulus {rings}×{q}");
    }
    for n in 0..=5u32 {
        for q in 3..=12u32 {
            let rings = Half::half_more(n);
            let k = weave(&annulus(q, rings));
            assert_eq!(k.strands().len() as u64, gcd(u64::from(rings.0), u64::from(q)), "annulus {rings}×{q}");
            assert!(k.validity().is_alternating());
        }
    }
}

#[test]
fn known_knots_on_annuli() {
    let d = annulus(3, Half::int(1));
    let k = weave(&d);
    assert_eq!((k.strands().len(), k.crossings().len()), (1, 3));
    assert_eq!(known_knot(&k, &d), Some(KnownKnot::Trefoil));
    let d = annulus(3, Half(3));
    let k = weave(&d);
    assert_eq!((k.strands().len(), k.crossings().len()), (3, 6));
    assert_eq!(known_knot(&k, &d), Some(KnownKnot::BorromeanRings));
}

#[test]
fn disc_is_an_annulus_with_a_half_centre() {
    for rings in 1..=5u32 {
        for q in 3..=12u32 {
            let k = weave(&Design::polar(PolarSource::disc(q, rings)));
            assert_eq!(k.strands().len() as u64, gcd(2 * u64::from(rings) - 1, u64::from(q)), "disc {rings}×{q}");
            assert_eq!(*k.validity(), Validity::Alternating);
        }
    }
    // Disc 2×3 (centre + one ring) is K4: the Borromean rings.
    let d = Design::polar(PolarSource::disc(3, 2));
    assert_eq!(known_knot(&weave(&d), &d), Some(KnownKnot::BorromeanRings));
}

#[test]
fn rosettes_build_and_alternate() {
    for (q, k) in [(6, 3), (8, 4), (12, 3), (12, 4), (12, 6), (10, 5)] {
        for rings in 1..=3 {
            let knot = weave(&Design::polar(PolarSource::rosette(q, rings, k)));
            assert_eq!(*knot.validity(), Validity::Alternating, "rosette {q}/{k} × {rings}");
            assert!(shadow_euler_holds(&knot));
        }
    }
    assert!(Design::polar(PolarSource::rosette(10, 2, 4)).weave().is_err(), "k must divide q");
    assert!(Design::polar(PolarSource::rosette(6, 2, 2)).weave().is_err(), "k ≥ 3");
}

#[test]
fn applicable_theorem_for_polar() {
    let d = annulus(12, Half(5));
    match knotwork_core::applicable_theorem(&d) {
        Some(knotwork_core::Fact::StrandCountTheorem { theorem: Theorem::AnnulusGcd, p, q, n, value }) => {
            assert_eq!((p, q, n, value), (2, 12, Some(Half(5)), 1));
        }
        f => panic!("{f:?}"),
    }
    let d = Design::polar(PolarSource::disc(9, 2));
    assert!(matches!(
        knotwork_core::applicable_theorem(&d),
        Some(knotwork_core::Fact::StrandCountTheorem { theorem: Theorem::AnnulusGcd, n: Some(Half(3)), value: 3, .. })
    ));
    let mut d = annulus(6, Half::int(2));
    d.set_break(Pivot::new(3, 2), Break::Vertical).unwrap();
    assert!(knotwork_core::applicable_theorem(&d).is_none(), "Breaks void the hypothesis");
}

#[test]
fn polar_breaks_masks_and_validation() {
    let mut d = annulus(6, Half::int(2));
    // Seam Pivot x = 0 is interior on a ring.
    d.set_break(Pivot::new(0, 1), Break::Vertical).unwrap();
    d.set_break(Pivot::new(5, 2), Break::Horizontal).unwrap();
    assert!(d.set_break(Pivot::new(12, 1), Break::Vertical).is_err(), "x wraps at 0, not 2q");
    assert!(d.set_break(Pivot::new(1, 0), Break::Vertical).is_err(), "inner boundary");
    assert!(d.set_break(Pivot::new(1, 4), Break::Vertical).is_err(), "outer boundary");
    let k = weave(&d);
    assert!(k.validity().is_alternating());
    d.set_mask(Cell::new(2, 1), true).unwrap();
    weave(&d);
    // Cells of merged rings cannot be masked; their inner Pivots take no Break.
    let mut d = Design::polar(PolarSource::disc(6, 3));
    assert!(d.set_mask(Cell::new(0, 0), true).is_err());
    assert!(d.set_break(Pivot::new(2, 1), Break::Vertical).is_err());
    d.set_break(Pivot::new(1, 2), Break::Vertical).unwrap();
    weave(&d);
    let mut d = annulus(6, Half(3));
    assert!(d.set_break(Pivot::new(2, 3), Break::Horizontal).is_err(), "half ring is merged");
    d.set_break(Pivot::new(1, 2), Break::Horizontal).unwrap();
    weave(&d);
    for bad in [PolarSource::annulus(2, Half::int(1)), PolarSource::annulus(5, Half(0))] {
        assert!(Design::polar(bad).weave().is_err());
    }
    let mut half_disc = PolarSource::disc(6, 2);
    half_disc.rings = Half(3);
    assert!(Design::polar(half_disc).weave().is_err());
}

#[test]
fn toggle_prediction_matches_reweave_on_polar() {
    let d = annulus(8, Half(5));
    let k = weave(&d);
    for p in d.source.user_pivots() {
        for b in [Break::Horizontal, Break::Vertical] {
            let eff = d.toggle_break(&k, p, b).unwrap();
            let mut e = d.clone();
            e.set_break(p, b).unwrap();
            let n = e.weave().unwrap().strands().len() as i64;
            assert_eq!(i64::from(eff.delta), n - k.strands().len() as i64, "{p:?} {b:?}");
        }
    }
}

#[test]
fn polar_rotation_orbits() {
    let src = Source::Polar(PolarSource::annulus(12, Half::int(2)));
    let os = orbits(&src, &[SymmetryOp::PolarRot(4)]);
    assert!(os.iter().all(|o| o.0.len() == 4), "every orbit has 4 images");
    let mut d = Design::new(src);
    let w = d.apply_symmetric(&[SymmetryOp::PolarRot(3)], Pivot::new(1, 2), Break::Vertical).unwrap();
    assert_eq!(w.written.len(), 3);
    assert!(!w.reversing);
    let k = weave(&d);
    // A 3-fold Break set on a 12-sector annulus keeps 3-fold symmetry: strand
    // counts divide evenly or the strands are invariant.
    assert!(k.validity().is_alternating());
    let w = d.apply_symmetric(&[SymmetryOp::MirrorH], Pivot::new(4, 1), Break::Horizontal).unwrap();
    assert!(w.reversing);
    assert!(w.written.iter().any(|(p, _)| *p == Pivot::new(20, 1)));
}

// ───────────── Lattices ─────────────

#[test]
fn mercat_triangle_count() {
    for p in 1..=10u32 {
        let d = Design::lattice(LatticeSource::triangle(p));
        let k = weave(&d);
        assert_eq!(k.strands().len() as u32, p.div_ceil(2), "triangle p = {p}: ⌊(p + 1)/2⌋");
        assert_eq!(*k.validity(), Validity::Alternating);
        assert_eq!(k.crossings().len() as u32, 3 * p * (p - 1) / 2, "one crossing per lattice edge");
        if p == 2 {
            assert_eq!(known_knot(&k, &d), Some(KnownKnot::Trefoil));
        }
        if p >= 2 {
            match knotwork_core::applicable_theorem(&d) {
                Some(knotwork_core::Fact::StrandCountTheorem {
                    theorem: Theorem::TriangleCount, p: pp, value, ..
                }) => {
                    assert_eq!((pp, value), (p, p.div_ceil(2)));
                }
                f => panic!("{f:?}"),
            }
        }
    }
}

#[test]
fn tri_and_hex_regions_build_and_alternate() {
    for e in [
        LatticeExtent::Triangle { side: 4 },
        LatticeExtent::Parallelogram { a: 3, b: 4 },
        LatticeExtent::Hexagon { radius: 2 },
    ] {
        for kind in [LatticeKind::Tri, LatticeKind::Hex] {
            let d = Design::lattice(LatticeSource::new(kind.clone(), e));
            let k = weave(&d);
            assert_eq!(*k.validity(), Validity::Alternating, "{kind:?} {e:?}");
            assert!(shadow_euler_holds(&k));
        }
    }
    // Hexagon radius 0 is one hexagon: a 6-cycle, the (2, 6) torus link.
    let k = weave(&Design::lattice(LatticeSource::hexagon(0)));
    assert_eq!((k.strands().len(), k.crossings().len()), (2, 6));
    // Radius 1: 7 hexagons, 30 honeycomb edges.
    let k = weave(&Design::lattice(LatticeSource::hexagon(1)));
    assert_eq!(k.crossings().len(), 30);
    assert_eq!(k.scaffold().vertex_count(), 24);
}

#[test]
fn tri_and_hex_breaks_are_relative_to_the_edge() {
    let mut d = Design::lattice(LatticeSource::triangle(3));
    let p = Pivot::new(1, 0); // edge (0,0)–(1,0)
    d.set_break(p, Break::Horizontal).unwrap();
    let sc = d.scaffold().unwrap();
    let e = sc.edge_at(EdgeRef::Pivot(p)).unwrap();
    assert_eq!(sc.edge_state(e), EdgeState::WallAlong);
    d.set_break(p, Break::Vertical).unwrap();
    let sc = d.scaffold().unwrap();
    assert_eq!(sc.edge_state(sc.edge_at(EdgeRef::Pivot(p)).unwrap()), EdgeState::WallAcross);
    assert!(d.set_break(Pivot::new(2, 2), Break::Vertical).is_err(), "a lattice point is no Pivot");
    assert!(d.set_break(Pivot::new(9, 0), Break::Vertical).is_err(), "outside the triangle");
    let n = d.source.user_pivots().len();
    assert_eq!(n, 9, "a side-3 triangle has 9 edges");
    let mut h = Design::lattice(LatticeSource::hexagon(1));
    let pivots = h.source.user_pivots();
    assert_eq!(pivots.len(), 30);
    h.set_break(pivots[7], Break::Vertical).unwrap();
    let k = weave(&h);
    assert!(k.validity().is_alternating());
    // A Hex Mask removes a hexagon from the region: its edges stay while a
    // neighbouring hexagon is live, so only edges between two masked hexagons go.
    h.set_mask(Cell::new(1, 1), true).unwrap();
    assert_eq!(weave(&h).crossings().len(), 29);
    // The boundary hexagon (2, 1) borders the outside on 3 sides and the masked
    // centre on one: those 4 edges go.
    h.set_mask(Cell::new(2, 1), true).unwrap();
    assert_eq!(weave(&h).crossings().len(), 25);
}

#[test]
fn tilted_is_the_same_knot_as_the_grid() {
    for (c, r) in [(2, 3), (4, 4), (5, 3)] {
        let mut t = LatticeSource::tilted(c, r);
        t.breaks.insert(Pivot::new(2, 1), Break::Vertical);
        let mut g = knotwork_core::GridSource::new(c, r);
        g.breaks.insert(Pivot::new(2, 1), Break::Vertical);
        let (kt, kg) = (weave(&Design::lattice(t)), weave(&Design::grid(g)));
        assert_eq!(kt.counts(), kg.counts());
        let fp = |k: &knotwork_core::Knot| k.strands().iter().map(|s| s.fingerprint).collect::<Vec<_>>();
        assert_eq!(fp(&kt), fp(&kg));
    }
}

fn wrapped(c: u32, r: u32, wrap: Wrap) -> Design {
    Design::lattice(LatticeSource::wrapped(c, r, wrap))
}

#[test]
fn cylinder_strip_is_an_annulus() {
    // A cols × rows strip with left and right glued: rows rings, cols sectors.
    for rows in 1..=5u32 {
        for cols in 2..=12u32 {
            let k = weave(&wrapped(cols, rows, Wrap::Cylinder { axis: Axis::Y }));
            assert_eq!(k.strands().len() as u64, gcd(2 * u64::from(rows), u64::from(cols)), "{cols}×{rows}");
            assert_eq!(*k.validity(), Validity::Alternating);
            assert!(shadow_euler_holds(&k));
            let k2 = weave(&wrapped(rows, cols, Wrap::Cylinder { axis: Axis::X }));
            assert_eq!(k2.strands().len(), k.strands().len(), "the transposed cylinder");
        }
    }
    // A Break on the seam is an ordinary Break.
    let mut d = wrapped(6, 2, Wrap::Cylinder { axis: Axis::Y });
    d.set_break(Pivot::new(0, 1), Break::Vertical).unwrap();
    assert!(d.set_break(Pivot::new(1, 0), Break::Vertical).is_err(), "top is still a border");
    assert!(d.set_break(Pivot::new(12, 1), Break::Vertical).is_err(), "the seam is x = 0");
    weave(&d);
}

#[test]
fn torus_alternates_for_every_size() {
    // The over/under rule is local to the rotation system (the Left-hand Pass is
    // over), and a torus is orientable, so every closed Plain weave on it alternates:
    // the chequerboard is vertex Regions against face Regions, which exists on any
    // cellularly embedded graph. Even and odd sides behave the same.
    for c in 1..=7u32 {
        for r in 1..=7u32 {
            let k = weave(&wrapped(c, r, Wrap::Torus));
            assert_eq!(k.scaffold().genus(), 1);
            assert_eq!(*k.validity(), Validity::Alternating, "torus {c}×{r}");
            if c >= 2 && r >= 2 {
                assert_eq!(k.crossings().len() as u32, 2 * c * r);
                assert_eq!(k.regions().len() as u32, 2 * c * r, "V + F = cr + cr, no outer Region");
            }
            assert!(shadow_euler_holds(&k), "torus {c}×{r}");
        }
    }
}

#[test]
fn torus_strand_counts() {
    // An unbroken c × r torus: every strand is a (1, ±1) diagonal loop. Diagonals in
    // one direction close after lcm(2c, 2r)/2 = lcm(c, r) cells... counted by tracing;
    // each direction contributes gcd(c, r) strands.
    for c in 2..=8u32 {
        for r in 2..=8u32 {
            let k = weave(&wrapped(c, r, Wrap::Torus));
            assert_eq!(k.strands().len() as u64, 2 * gcd(u64::from(c), u64::from(r)), "torus {c}×{r}");
        }
    }
}

#[test]
fn flips_on_the_torus_seam_are_reported() {
    let mut d = wrapped(3, 3, Wrap::Torus);
    d.flips.insert(EdgeRef::Pivot(Pivot::new(0, 1)));
    let k = weave(&d);
    match k.validity() {
        Validity::NonAlternating { violations } => {
            assert_eq!(violations.len(), 1);
            let e = k.crossing(violations[0]).edge;
            assert_eq!(k.scaffold().edge_ref(e), EdgeRef::Pivot(Pivot::new(0, 1)));
        }
        v => panic!("{v:?}"),
    }
}

#[test]
fn unrolled_drawing_maps_back() {
    for wrap in [Wrap::Torus, Wrap::Cylinder { axis: Axis::Y }, Wrap::Cylinder { axis: Axis::X }] {
        let mut d = wrapped(4, 3, wrap);
        d.set_break(Pivot::new(2, 1), Break::Vertical).unwrap();
        if wrap.wraps_x() {
            d.set_break(Pivot::new(0, 3), Break::Horizontal).unwrap();
            d.set_break(Pivot::new(0, 5), Break::Vertical).unwrap();
        }
        let k = weave(&d);
        let u = k.unrolled(&d).unwrap().expect("wrapped");
        assert!(u.knot.scaffold().check_invariants().is_empty());
        assert_eq!(u.knot.scaffold().genus(), 0);
        assert_eq!(u.strand_of.len(), u.knot.strands().len());
        // Every torus Strand is drawn, every Crossing at least once (seam ones twice).
        let mut drawn: Vec<u32> = u.strand_of.iter().map(|s| s.0).collect();
        drawn.sort();
        drawn.dedup();
        assert_eq!(drawn.len(), k.strands().len(), "{wrap:?}");
        for (i, c) in u.knot.crossings().iter().enumerate() {
            let tc = k.crossing(u.crossing_of[i]);
            assert_eq!(u.strand_of[c.over.strand.0 as usize], tc.over.strand, "{wrap:?}: over strand");
            assert_eq!(u.strand_of[c.under.strand.0 as usize], tc.under.strand, "{wrap:?}: under strand");
        }
        let mut seen: Vec<u32> = u.crossing_of.iter().map(|c| c.0).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), k.crossings().len());
    }
    assert!(weave(&annulus(5, Half::int(1))).unrolled(&annulus(5, Half::int(1))).unwrap().is_none());
}

#[test]
fn compact_code_stays_grid_only() {
    for d in [annulus(6, Half::int(2)), Design::lattice(LatticeSource::triangle(3)), wrapped(4, 4, Wrap::Torus)] {
        assert!(d.compact_model().is_none());
        assert!(d.compact_losses().contains(&"non-grid source"));
    }
}

#[test]
fn polar_kinds_round_trip_the_helpers() {
    let p = PolarSource { kind: PolarKind::Rosette { k: 4 }, ..PolarSource::annulus(8, Half::int(2)) };
    assert_eq!(p.annulus_rings(), None);
    assert_eq!(PolarSource::disc(8, 3).annulus_rings(), Some(Half(5)));
    assert!(PolarSource::annulus(24, Half::int(8)).ring_ratio() > 2.0);
    assert!(PolarSource::annulus(24, Half::int(2)).ring_ratio() < 2.0);
}

// ───────────── Properties ─────────────

fn source_of(kind: u8, a: u32, b: u32) -> Design {
    match kind % 8 {
        0 => annulus(a + 3, Half(b % 8 + 1)),
        1 => Design::polar(PolarSource::disc(a + 3, b % 4 + 1)),
        2 => Design::polar(PolarSource::rosette(3 * (a % 4 + 1), b % 3 + 1, 3)),
        3 => Design::lattice(LatticeSource::triangle(a % 6 + 2)),
        4 => Design::lattice(LatticeSource::new(LatticeKind::Hex, LatticeExtent::Hexagon { radius: a % 3 })),
        5 => Design::lattice(LatticeSource::tilted(a % 5 + 1, b % 5 + 1)),
        6 => wrapped(a % 5 + 2, b % 5 + 2, Wrap::Torus),
        _ => {
            wrapped(a % 6 + 2, b % 4 + 1, Wrap::Cylinder { axis: if a.is_multiple_of(2) { Axis::X } else { Axis::Y } })
        }
    }
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(96))]

    /// Random Breaks on every new Source: the rotation system stays valid (Euler per
    /// surface), the Plain weave alternates, the incremental build equals the
    /// one-shot one, and toggle prediction equals a re-weave.
    #[test]
    fn random_breaks_on_new_sources(kind in 0u8..8, a in 0u32..9, b in 0u32..9, picks in proptest::collection::vec((0usize..400, 0u8..3), 0..12)) {
        let mut d = source_of(kind, a, b);
        let pivots = d.source.user_pivots();
        proptest::prop_assume!(!pivots.is_empty());
        for (i, s) in picks {
            let brk = [Break::None, Break::Horizontal, Break::Vertical][s as usize];
            d.set_break(pivots[i % pivots.len()], brk).unwrap();
        }
        let k = weave(&d);
        proptest::prop_assert!(k.validity().is_alternating(), "{:?}", k.validity());
        // On a torus, Breaks may contract a cycle that wraps around, leaving an annular
        // Region (not a disc): Euler's count is checked on planar Sources only.
        if k.scaffold().genus() == 0 {
            proptest::prop_assert!(shadow_euler_holds(&k));
        }
        let mut builder = knotwork_core::KnotBuilder::new(k.scaffold().clone());
        while !builder.step(7).is_finished() {}
        let stepped = builder.finish();
        proptest::prop_assert_eq!(stepped.counts(), k.counts());
        let p = pivots[(a as usize * 7 + b as usize) % pivots.len()];
        if d.source.is_active_pivot(p) {
            for brk in [Break::None, Break::Horizontal, Break::Vertical] {
                let eff = d.toggle_break(&k, p, brk).unwrap();
                let mut e = d.clone();
                e.set_break(p, brk).unwrap();
                let n = e.weave().unwrap().strands().len() as i64;
                proptest::prop_assert_eq!(i64::from(eff.delta), n - k.strands().len() as i64);
            }
        }
    }
}
