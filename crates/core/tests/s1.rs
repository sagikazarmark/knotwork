//! Seam S1: `Design → Knot` theorems, oracles and invariants.

use std::collections::BTreeSet;
use std::sync::Arc;

use knotwork_core::*;
use proptest::prelude::*;

fn plait(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}

/// `true` when the over Pass at a Crossing runs "\" on screen (top-left to bottom-right).
fn over_is_backslash(knot: &Knot, c: &Crossing) -> bool {
    let sc = knot.scaffold();
    let p = knot.pass(c.over);
    let (u, v) = (sc.dart_vertex(p.entering), sc.dart_vertex(p.entering.twin()));
    let (pu, pv) = (sc.vertex_pos(u), sc.vertex_pos(v));
    let t = [pv[0] - pu[0], pv[1] - pu[1]];
    // Left normal on screen (+y down): east → north.
    let left = [t[1], -t[0]];
    let s = if p.hand == Hand::Left { 1.0 } else { -1.0 };
    let dir = [t[0] - s * left[0], t[1] - s * left[1]];
    dir[0] * dir[1] > 0.0
}

fn pivot_of(knot: &Knot, c: &Crossing) -> Pivot {
    match knot.scaffold().edge_ref(c.edge) {
        EdgeRef::Pivot(p) => p,
        r => panic!("not a grid edge: {r:?}"),
    }
}

fn arb_grid(max: u32) -> impl Strategy<Value = Design> {
    (1..=max, 1..=max).prop_flat_map(|(c, r)| {
        let g = GridSource::new(c, r);
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        let n = pivots.len();
        proptest::collection::vec(0u8..3, n).prop_map(move |states| {
            let mut d = Design::grid(GridSource::new(c, r));
            for (p, s) in pivots.iter().zip(states) {
                let b = [Break::None, Break::Horizontal, Break::Vertical][s as usize];
                d.set_break(*p, b).unwrap();
            }
            d
        })
    })
}

/// Breaks that delete the edge (Wall-across): Vertical on even-x Pivots, Horizontal on odd-x.
fn across_break(p: Pivot) -> Break {
    if p.joins_horizontal_neighbours() { Break::Vertical } else { Break::Horizontal }
}

fn arb_type0_grid(max: u32) -> impl Strategy<Value = Design> {
    (1..=max, 1..=max).prop_flat_map(|(c, r)| {
        let pivots: Vec<Pivot> = GridSource::new(c, r).user_pivots().collect();
        let n = pivots.len();
        proptest::collection::vec(prop::bool::weighted(0.3), n).prop_map(move |on| {
            let mut d = Design::grid(GridSource::new(c, r));
            for (p, b) in pivots.iter().zip(on) {
                if b {
                    d.set_break(*p, across_break(*p)).unwrap();
                }
            }
            d
        })
    })
}

fn break_count(d: &Design) -> usize {
    d.as_grid().unwrap().breaks.values().filter(|b| **b != Break::None).count()
}

// ---------------------------------------------------------------- fixtures

#[test]
fn plait_2x3_is_one_strand_seven_crossings() {
    let k = plait(2, 3).weave().unwrap();
    assert_eq!(k.strands().len(), 1);
    assert_eq!(k.crossings().len(), 7);
    assert_eq!(k.validity(), &Validity::Alternating);
    assert_eq!(k.regions().len(), 9);
    assert!(k.scaffold().check_invariants().is_empty());
}

#[test]
fn solomon_2x2_is_two_strands() {
    let k = plait(2, 2).weave().unwrap();
    assert_eq!(k.strands().len(), 2);
    assert_eq!(k.crossings().len(), 4);
    // Every strand passes all four crossings (Solomon's knot is the 4²₁ link).
    for s in k.strands() {
        assert_eq!(s.passes.len(), 4);
    }
    assert_ne!(k.strands()[0].fingerprint, k.strands()[1].fingerprint);
}

fn frame(p: u32, q: u32, n: u32) -> Design {
    let mut d = plait(p, q);
    for row in n..q - n {
        for col in n..p - n {
            d.set_mask(Cell::new(col, row), true).unwrap();
        }
    }
    d
}

#[test]
fn frame_8x8_n2_has_four_strands() {
    assert_eq!(frame(8, 8, 2).weave().unwrap().strands().len(), 4);
}

#[test]
fn frame_theorem() {
    // Fisher & Mellor Thm 3: 2·gcd(|p − q|, n)
    for p in 3..=12u32 {
        for q in 3..=12u32 {
            for n in 1..=4u32 {
                if 2 * n >= p || 2 * n >= q {
                    continue;
                }
                let k = frame(p, q, n).weave().unwrap();
                let expect = 2 * gcd(u64::from(p.abs_diff(q)), u64::from(n));
                assert_eq!(k.strands().len() as u64, expect, "frame {p}x{q} width {n}");
                assert!(k.scaffold().check_invariants().is_empty());
            }
        }
    }
}

#[test]
fn l_shape_theorem() {
    // Fisher & Mellor Thm 4: an L of width n in a p×q box has gcd(|p − q|, n) strands.
    for p in 2..=10u32 {
        for q in 2..=10u32 {
            for n in 1..p.min(q) {
                let mut d = plait(p, q);
                for row in n..q {
                    for col in n..p {
                        d.set_mask(Cell::new(col, row), true).unwrap();
                    }
                }
                let k = d.weave().unwrap();
                let expect = gcd(u64::from(p.abs_diff(q)), u64::from(n));
                assert_eq!(k.strands().len() as u64, expect, "L {p}x{q} width {n}");
            }
        }
    }
}

#[test]
fn masked_component_inside_frame_regions() {
    // A frame with an isolated centre cell: the centre's outer face must merge with
    // the frame's hole, so regions = crossings + 1 + shadow components.
    let mut d = plait(5, 5);
    for row in 1..4 {
        for col in 1..4 {
            if (row, col) != (2, 2) {
                d.set_mask(Cell::new(col, row), true).unwrap();
            }
        }
    }
    let k = d.weave().unwrap();
    let st = k.counts();
    assert_eq!(st.regions, st.crossings + 1 + st.shadow_components);
}

#[test]
fn open_border_east_4x4() {
    let mut g = GridSource::new(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let k = Design::grid(g).weave().unwrap();
    assert!(matches!(k.validity(), Validity::Open { .. }));
    assert_eq!(k.scaffold().terminations().count(), 4);
    assert_eq!(k.counts().open_strands, 4);
    // Four extra crossings on the open perimeter.
    assert_eq!(k.crossings().len(), 2 * 16 - 8 + 4);
    // Every crossing still has two passes.
    for c in k.crossings() {
        assert_ne!(c.over, c.under);
    }
}

#[test]
fn termination_pair_keeps_alternation() {
    let mut d = plait(6, 2);
    d.terminations.push(Termination {
        at: DartRef { edge: EdgeRef::Pivot(Pivot::new(2, 1)), end: EdgeEnd::A, hand: Hand::Left },
        kind: TerminationKind::Point,
    });
    let k = d.weave().unwrap();
    match k.validity() {
        Validity::Open { strands } => assert_eq!(strands.len(), 1),
        v => panic!("{v:?}"),
    }
    let open = k.strands().iter().find(|s| !s.closed).unwrap();
    assert!(open.end.is_some());
}

#[test]
fn flip_one_crossing_reports_exactly_it() {
    let mut d = plait(2, 3);
    let p = Pivot::new(2, 3);
    d.flips.insert(EdgeRef::Pivot(p));
    let k = d.weave().unwrap();
    let c = k.crossing_at(k.scaffold().edge_at(EdgeRef::Pivot(p)).unwrap()).unwrap();
    assert_eq!(k.validity(), &Validity::NonAlternating { violations: vec![c] });
    // Global flip of everything keeps alternation.
    let mut d = plait(3, 4);
    d.global_flip = true;
    assert_eq!(d.weave().unwrap().validity(), &Validity::Alternating);
}

#[test]
fn free_triangle_is_a_trefoil() {
    let k = Design::free(FreeSource::polygon(3, 10.0)).weave().unwrap();
    assert_eq!(k.strands().len(), 1);
    assert_eq!(k.crossings().len(), 3);
    assert_eq!(k.validity(), &Validity::Alternating);
    assert!(k.scaffold().check_invariants().is_empty());
}

#[test]
fn free_k4_is_borromean() {
    // The wheel W3 = K4 drawn planar: its medial link is the Borromean rings.
    let mut g = FreeSource::polygon(3, 10.0);
    let c = g.add_vertex([0.0, 0.0]);
    for v in [FreeVertexId(0), FreeVertexId(1), FreeVertexId(2)] {
        g.add_edge(c, v);
    }
    let k = Design::free(g).weave().unwrap();
    assert_eq!(k.strands().len(), 3);
    assert_eq!(k.crossings().len(), 6);
    assert!(k.scaffold().check_invariants().is_empty());
}

#[test]
fn free_leaf_and_loop_and_parallel_edges() {
    let mut g = FreeSource::new();
    let a = g.add_vertex([0.0, 0.0]);
    let b = g.add_vertex([10.0, 0.0]);
    let c = g.add_vertex([20.0, 0.0]);
    g.add_edge(a, b);
    let e = g.add_edge(a, b);
    g.edges.get_mut(&e).unwrap().bend = 1;
    g.add_edge(b, c); // leaf
    let l = g.add_edge(c, c); // loop
    g.edges.get_mut(&l).unwrap().bend = -1;
    let k = Design::free(g).weave().unwrap();
    assert!(k.scaffold().check_invariants().is_empty(), "{:?}", k.scaffold().check_invariants());
    for c in k.crossings() {
        assert_ne!(c.over, c.under);
    }
    assert!(k.validity().is_alternating());
}

#[test]
fn half_rows_build_and_alternate() {
    for cols in 1..=8 {
        for rows in [Half(1), Half(3), Half(5)] {
            let k = Design::grid(GridSource::with_rows(cols, rows)).weave().unwrap();
            assert!(k.scaffold().check_invariants().is_empty());
            assert_eq!(k.validity(), &Validity::Alternating);
            // The half row's horizontal Pivots cannot carry a Break.
            let g = GridSource::with_rows(cols, rows);
            if cols > 1 {
                let y = 2 * g.cell_rows() as i32 - 1;
                assert!(g.check_pivot(Pivot::new(2, y)).is_err());
            }
        }
    }
    // 1.5 × 2 is a 3-braid strip: a trefoil (fan graph of a triangle).
    let k = Design::grid(GridSource::with_rows(2, Half(3))).weave().unwrap();
    assert_eq!(k.crossings().len(), 3);
    assert_eq!(k.strands().len(), 1);
}

#[test]
fn invalid_pivots_and_masks() {
    let mut d = plait(3, 3);
    assert_eq!(d.set_break(Pivot::new(2, 2), Break::Horizontal), Err(Error::InvalidPivot(Pivot::new(2, 2))));
    assert_eq!(d.set_break(Pivot::new(0, 1), Break::Horizontal), Err(Error::InvalidPivot(Pivot::new(0, 1))));
    // A Break next to a masked cell is kept but inactive; unmasking revives it.
    let before = d.weave().unwrap().strands().len();
    d.set_mask(Cell::new(0, 0), true).unwrap();
    let masked = d.weave().unwrap();
    d.set_break(Pivot::new(2, 1), Break::Vertical).unwrap();
    assert_eq!(d.weave().unwrap().strands().len(), masked.strands().len());
    assert!(d.as_grid().unwrap().is_user_pivot(Pivot::new(2, 1)));
    assert!(!d.as_grid().unwrap().is_active_pivot(Pivot::new(2, 1)));
    d.set_mask(Cell::new(0, 0), false).unwrap();
    assert_eq!(d.as_grid().unwrap().break_at(Pivot::new(2, 1)), Break::Vertical);
    assert_ne!(d.weave().unwrap().strands().len(), before);
    // A Pivot with both cells masked is not editable but may still store a Break.
    let mut g = GridSource::new(3, 3);
    g.masks.extend([Cell::new(0, 1), Cell::new(1, 1)]);
    g.breaks.insert(Pivot::new(2, 3), Break::Vertical);
    assert!(!g.is_user_pivot(Pivot::new(2, 3)));
    assert!(Design::grid(g).weave().is_ok());
}

#[test]
fn resize_keeps_breaks_and_parity() {
    let mut d = plait(4, 4);
    d.set_break(Pivot::new(3, 4), Break::Horizontal).unwrap();
    d.resize_grid(6, Half::int(6), Anchor::Centre).unwrap();
    assert_eq!(d.as_grid().unwrap().break_at(Pivot::new(5, 6)), Break::Horizontal);
    d.resize_grid(2, Half::int(2), Anchor::TopLeft).unwrap();
    assert!(d.as_grid().unwrap().breaks.is_empty());
}

#[test]
fn flood_mask_stops_at_breaks() {
    let mut d = plait(4, 1);
    d.set_break(Pivot::new(4, 1), Break::Vertical).unwrap();
    let changed = d.flood_mask(Cell::new(0, 0), true, true).unwrap();
    assert_eq!(changed, vec![Cell::new(0, 0), Cell::new(1, 0)]);
}

#[test]
fn enumeration_3x2_type1_has_48_dihedral_classes() {
    let g = GridSource::new(3, 2);
    let pivots: Vec<Pivot> = g.user_pivots().collect();
    assert_eq!(pivots.len(), 7);
    let w = 6;
    let h = 4;
    let maps: [fn(Pivot, i32, i32) -> Pivot; 4] = [
        |p, _, _| p,
        |p, w, _| Pivot::new(w - p.x, p.y),
        |p, _, h| Pivot::new(p.x, h - p.y),
        |p, w, h| Pivot::new(w - p.x, h - p.y),
    ];
    let mut classes = BTreeSet::new();
    let mut total = 0;
    for mask in 0u32..128 {
        total += 1;
        let set: BTreeSet<Pivot> =
            pivots.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, p)| *p).collect();
        let canon = maps.iter().map(|m| set.iter().map(|p| m(*p, w, h)).collect::<BTreeSet<_>>()).min().unwrap();
        classes.insert(canon);
    }
    assert_eq!(total, 128);
    assert_eq!(classes.len(), 48);
    // The same count from orbits (Burnside): Σ 2^orbits(op) / |G|.
    let src = Source::Grid(g);
    let fix = |ops: &[SymmetryOp]| 1u32 << orbits(&src, ops).len();
    let burnside =
        (fix(&[]) + fix(&[SymmetryOp::MirrorH]) + fix(&[SymmetryOp::MirrorV]) + fix(&[SymmetryOp::Rot2])) / 4;
    assert_eq!(burnside, 48);
}

#[test]
fn random_is_deterministic_and_filtered() {
    for seed in 0..32u64 {
        let spec = RandomSpec::new(12, 8);
        let a = random(&spec, &mut ChaCha8Rng::seed_from_u64(seed)).unwrap();
        let b = random(&spec, &mut ChaCha8Rng::seed_from_u64(seed)).unwrap();
        assert_eq!(a, b);
        assert!(filter_violations(a.as_grid().unwrap(), &Filters::default()).is_empty(), "seed {seed}");
        assert!(a.weave().unwrap().scaffold().check_invariants().is_empty());
    }
    let a = random(&RandomSpec::new(12, 8), &mut ChaCha8Rng::seed_from_u64(1)).unwrap();
    let b = random(&RandomSpec::new(12, 8), &mut ChaCha8Rng::seed_from_u64(2)).unwrap();
    assert_ne!(a, b);
}

#[test]
fn random_single_strand_and_symmetry() {
    for seed in 0..8u64 {
        let mut spec = RandomSpec::new(8, 6);
        spec.single_strand = true;
        spec.symmetry = Some(SymmetryOp::MirrorH);
        let d = random(&spec, &mut ChaCha8Rng::seed_from_u64(seed)).unwrap();
        assert_eq!(d.weave().unwrap().strands().len(), 1, "seed {seed}");
    }
}

#[test]
fn join_minimal_uses_k_minus_one_breaks() {
    for (p, q) in [(4, 6), (6, 6), (8, 12), (5, 10)] {
        let mut d = plait(p, q);
        let k = d.weave().unwrap();
        let before = k.strands().len();
        let out = join_strands(&mut d, &k, &JoinPolicy::Minimal, &mut ChaCha8Rng::seed_from_u64(0)).unwrap();
        assert_eq!(out.before, before);
        assert_eq!(out.after, 1);
        assert_eq!(out.edits.len(), before - 1);
    }
}

#[test]
fn join_symmetric_keeps_symmetry_when_it_can() {
    let mut d = plait(6, 6);
    let k = d.weave().unwrap();
    let out = join_strands(
        &mut d,
        &k,
        &JoinPolicy::Symmetric { ops: vec![SymmetryOp::Rot2], passes: 4 },
        &mut ChaCha8Rng::seed_from_u64(3),
    )
    .unwrap();
    assert!(out.after < out.before);
}

#[test]
fn builder_steps_equal_one_shot() {
    let designs = [plait(7, 5), frame(8, 8, 2), {
        let mut g = GridSource::new(4, 4);
        g.border = Border::Open { sides: SideSet::ALL };
        Design::grid(g)
    }];
    for d in designs {
        let sc = Arc::new(d.scaffold().unwrap());
        let one = Knot::from_scaffold(sc.clone());
        for budget in [1, 3, 17, 1000] {
            let mut b = KnotBuilder::new(sc.clone());
            let mut last = 0;
            loop {
                let p = b.step(budget);
                assert!(p.done >= last);
                last = p.done;
                if p.is_finished() {
                    break;
                }
            }
            let k = b.finish();
            assert_eq!(k.strands(), one.strands());
            assert_eq!(k.crossings(), one.crossings());
            assert_eq!(k.validity(), one.validity());
        }
    }
}

#[test]
fn fingerprint_round_trips_as_text() {
    let k = plait(5, 7).weave().unwrap();
    let f = k.strands()[0].fingerprint;
    let s = f.to_string();
    assert_eq!(s.parse::<StrandFingerprint>(), Ok(f));
    assert!(s.starts_with("116:"));
}

#[test]
fn compact_model_round_trip() {
    let mut d = plait(5, 4);
    d.set_break(Pivot::new(3, 2), Break::Vertical).unwrap();
    d.set_mask(Cell::new(4, 3), true).unwrap();
    d.global_flip = true;
    let m = d.compact_model().unwrap();
    assert_eq!(Design::from_compact(&m).unwrap(), d);
    assert!(Design::grid(GridSource::with_rows(2, Half(3))).compact_model().is_none());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn plait_strands_equal_gcd(c in 1u32..=24, r in 1u32..=24) {
        let k = plait(c, r).weave().unwrap();
        prop_assert_eq!(k.strands().len() as u64, gcd(c.into(), r.into()));
        prop_assert!(k.scaffold().check_invariants().is_empty());
    }

    #[test]
    fn crossings_formula_alternation_and_parity_oracle(d in arb_grid(12)) {
        let g = d.as_grid().unwrap();
        let (p, q) = (g.cols as usize, g.rows.floor() as usize);
        let k = d.weave().unwrap();
        prop_assert_eq!(k.crossings().len() + break_count(&d), 2 * p * q - p - q);
        prop_assert_eq!(k.validity(), &Validity::Alternating);
        prop_assert!(k.scaffold().check_invariants().is_empty());
        for c in k.crossings() {
            let piv = pivot_of(&k, c);
            // Grid shortcut: even x ⇒ "\" over.
            prop_assert_eq!(over_is_backslash(&k, c), piv.x % 2 == 0, "pivot {:?}", piv);
            prop_assert_eq!(k.pass(c.over).crossing, c.id);
            prop_assert!(k.pass(c.over).over && !k.pass(c.under).over);
        }
        let st = k.counts();
        prop_assert_eq!(st.regions, st.crossings + 1 + st.shadow_components);
    }

    #[test]
    fn toggle_prediction_matches_reweave(d in arb_grid(10), pick in any::<prop::sample::Index>(), to in 0u8..3) {
        let g = d.as_grid().unwrap();
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        prop_assume!(!pivots.is_empty());
        let p = pivots[pick.index(pivots.len())];
        let to = [Break::None, Break::Horizontal, Break::Vertical][to as usize];
        let k = d.weave().unwrap();
        let eff = d.toggle_break(&k, p, to).unwrap();
        let mut d2 = d.clone();
        d2.set_break(p, to).unwrap();
        let k2 = d2.weave().unwrap();
        prop_assert_eq!(i64::from(eff.delta), k2.strands().len() as i64 - k.strands().len() as i64);
        prop_assert!(eff.exact);
        prop_assert_eq!(&eff.new_validity, k2.validity());
    }

    #[test]
    fn type0_toggles_are_plus_minus_one_and_parity_holds(d in arb_type0_grid(10), pick in any::<prop::sample::Index>()) {
        let g = d.as_grid().unwrap().clone();
        let k = d.weave().unwrap();
        let parity = (gcd(g.cols.into(), g.rows.floor().into()) as usize + break_count(&d)) % 2;
        prop_assert_eq!(k.strands().len() % 2, parity);
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        prop_assume!(!pivots.is_empty());
        let p = pivots[pick.index(pivots.len())];
        let to = if g.break_at(p) == Break::None { across_break(p) } else { Break::None };
        let eff = d.toggle_break(&k, p, to).unwrap();
        prop_assert_eq!(eff.delta.abs(), 1);
    }

    #[test]
    fn identity_is_stable_for_unchanged_strands(d in arb_grid(8), pick in any::<prop::sample::Index>(), to in 0u8..3) {
        let g = d.as_grid().unwrap();
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        prop_assume!(!pivots.is_empty());
        let p = pivots[pick.index(pivots.len())];
        let mut d2 = d.clone();
        d2.set_break(p, [Break::None, Break::Horizontal, Break::Vertical][to as usize]).unwrap();
        let (k1, k2) = (d.weave().unwrap(), d2.weave().unwrap());
        let m = strand_identity_match(&k1, &k2);
        let values: BTreeSet<_> = m.values().collect();
        prop_assert_eq!(values.len(), m.len());
        // A Strand is unchanged when it owns exactly the same corners (a Break toggle
        // keeps every dart key). Equal fingerprints are not enough: walls do not
        // enter the crossing sequence.
        let corners = |k: &Knot, s: &Strand| -> BTreeSet<DartKey> {
            s.route.iter().map(|h| k.scaffold().corner_of(*h)).collect()
        };
        for s in k1.strands().iter().filter(|s| s.around.is_none()) {
            let cs = corners(&k1, s);
            if let Some(t) = k2.strands().iter().find(|t| t.around.is_none() && corners(&k2, t) == cs) {
                prop_assert_eq!(m.get(&s.id), Some(&t.id));
            }
        }
    }

    #[test]
    fn symmetric_writes_are_invariant_and_turned_over(n in 2u32..=8, pick in any::<prop::sample::Index>(), b in 1u8..3, op in 0u8..4) {
        let op = [SymmetryOp::MirrorH, SymmetryOp::MirrorV, SymmetryOp::Rot2, SymmetryOp::Rot4][op as usize];
        let mut d = plait(n, n);
        let pivots: Vec<Pivot> = d.as_grid().unwrap().user_pivots().collect();
        let p = pivots[pick.index(pivots.len())];
        let brk = [Break::None, Break::Horizontal, Break::Vertical][b as usize];
        let w = d.apply_symmetric(&[op], p, brk).unwrap();
        prop_assert_eq!(w.reversing, op.is_reversing());
        let g = d.as_grid().unwrap().clone();
        let w2 = 2 * n as i32;
        let img = |q: Pivot| match op {
            SymmetryOp::MirrorH => (Pivot::new(w2 - q.x, q.y), false),
            SymmetryOp::MirrorV => (Pivot::new(q.x, w2 - q.y), false),
            SymmetryOp::Rot2 => (Pivot::new(w2 - q.x, w2 - q.y), false),
            _ => (Pivot::new(w2 - q.y, q.x), true),
        };
        for (q, bq) in &g.breaks {
            let (r, rot) = img(*q);
            prop_assert_eq!(g.break_at(r), if rot { bq.rotated() } else { *bq });
        }
        let k = d.weave().unwrap();
        let sc = k.scaffold();
        for c in k.crossings() {
            let q = pivot_of(&k, c);
            let (r, rot) = img(q);
            let cr = k.crossing_at(sc.edge_at(EdgeRef::Pivot(r)).unwrap()).unwrap();
            let here = over_is_backslash(&k, c);
            let there = over_is_backslash(&k, k.crossing(cr));
            // A reflection or a quarter turn maps "\" to "/". Rotations carry the weave
            // with them; mirrors give the turned-over weave.
            let mapped = if op.is_reversing() || rot { !here } else { here };
            let expect = if op.is_reversing() { !mapped } else { mapped };
            prop_assert_eq!(there, expect);
        }
    }
}
