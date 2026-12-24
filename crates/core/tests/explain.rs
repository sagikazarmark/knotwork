//! Golden Explain facts: theorem facts appear iff their hypothesis holds,
//! known knots are named, hover facts agree with toggle_break.

use knotwork_core::*;
use proptest::prelude::*;

fn plait(c: u32, r: u32) -> Design {
    Design::grid(GridSource::new(c, r))
}

fn theorem(d: &Design) -> Option<(Theorem, u32)> {
    match applicable_theorem(d)? {
        Fact::StrandCountTheorem { theorem, value, .. } => Some((theorem, value)),
        _ => None,
    }
}

#[test]
fn plait_2x3_facts() {
    let d = plait(2, 3);
    let k = d.weave().unwrap();
    let e = k.explain(&d);
    let ids: Vec<&str> = e.facts.iter().map(Fact::id).collect();
    assert_eq!(
        ids,
        [
            "fact-grid-size",
            "fact-strands-plait",
            "fact-crossings",
            "fact-regions",
            "fact-parity-holds",
            "fact-validity-alternating",
            "fact-known-knot",
            "fact-alternation-theorem",
            "fact-max-strands",
            "fact-monolinear-budget"
        ]
    );
    assert!(e.facts.contains(&Fact::GridSize { cols: 2, rows: Half::int(3), primary: 12, secondary: 6, pivots: 7 }));
    assert!(e.facts.contains(&Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p: 2, q: 3, n: None, value: 1 }));
    assert!(e.facts.contains(&Fact::KnownKnot { name: KnownKnot::SevenFour }));
    assert!(e.facts.contains(&Fact::RegionCount { value: 9, at_centres: 6, at_corners: 3 }));
}

#[test]
fn theorem_hypotheses() {
    let mut frame = plait(8, 8);
    for r in 2..6 {
        for c in 2..6 {
            frame.set_mask(Cell::new(c, r), true).unwrap();
        }
    }
    assert_eq!(theorem(&frame), Some((Theorem::FrameGcd, 4)));
    let mut l = plait(6, 6);
    for r in 2..6 {
        for c in 2..6 {
            l.set_mask(Cell::new(c, r), true).unwrap();
        }
    }
    assert_eq!(theorem(&l), Some((Theorem::LShapeGcd, 2)));
    assert_eq!(l.weave().unwrap().strands().len(), 2);
    let mut broken = plait(4, 4);
    broken.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
    assert_eq!(theorem(&broken), None);
    let mut open = GridSource::new(4, 4);
    open.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    assert_eq!(theorem(&Design::grid(open)), None);
}

#[test]
fn known_knots() {
    let named = |d: &Design| known_knot(&d.weave().unwrap(), d);
    assert_eq!(named(&plait(2, 2)), Some(KnownKnot::SolomonsKnot));
    assert_eq!(named(&Design::free(FreeSource::polygon(3, 10.0))), Some(KnownKnot::Trefoil));
    let mut k4 = FreeSource::polygon(3, 10.0);
    let c = k4.add_vertex([0.0, 0.0]);
    for v in [FreeVertexId(0), FreeVertexId(1), FreeVertexId(2)] {
        k4.add_edge(c, v);
    }
    assert_eq!(named(&Design::free(k4)), Some(KnownKnot::BorromeanRings));
    // 1 × 4: three nugatory crossings — an unknot, not a trefoil.
    assert_eq!(named(&plait(1, 4)), None);
    assert_eq!(named(&plait(3, 3)), None);
    // A 1.5 × 2 strip is a reduced 3-crossing diagram: the trefoil.
    assert_eq!(named(&Design::grid(GridSource::with_rows(2, Half(3)))), Some(KnownKnot::Trefoil));
}

#[test]
fn validity_facts() {
    let mut d = plait(2, 3);
    d.flips.insert(EdgeRef::Pivot(Pivot::new(2, 3)));
    let k = d.weave().unwrap();
    let v = k.validity_facts(&d);
    assert!(matches!(&v[..], [Fact::ValidityFlip { crossings }] if crossings.len() == 1));
    let mut g = GridSource::new(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let d = Design::grid(g);
    let k = d.weave().unwrap();
    assert!(k.validity_facts(&d).iter().any(|f| f.id() == "fact-validity-open"));
}

#[test]
fn pass_facts_follow_the_grid_rule() {
    let mut d = plait(3, 3);
    d.global_flip = true;
    let k = d.weave().unwrap();
    for c in k.crossings() {
        let f = k.explain_pass(c.id, &d);
        let Fact::PassOverGrid { even, diag, .. } = f[0] else { panic!() };
        // With Global flip the rule inverts: even x ⇒ "/" over.
        assert_eq!(diag == Diagonal::Backslash, !even);
        assert!(f.contains(&Fact::PassOverGlobalFlip));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    #[test]
    fn break_facts_agree_with_toggle(c in 1u32..8, r in 1u32..8, seed in any::<u64>()) {
        let d = random(&RandomSpec { density: 0.6, filters: Filters::NONE, ..RandomSpec::new(c, r) }, &mut ChaCha8Rng::seed_from_u64(seed)).unwrap();
        let k = d.weave().unwrap();
        let g = d.as_grid().unwrap();
        for p in g.user_pivots() {
            let facts = explain_break(&d, &k, p).unwrap();
            for f in facts {
                match f {
                    Fact::BreakPrediction { brk, delta, .. } => {
                        let mut d2 = d.clone();
                        d2.set_break(p, brk).unwrap();
                        prop_assert_eq!(i64::from(delta), d2.weave().unwrap().strands().len() as i64 - k.strands().len() as i64);
                    }
                    Fact::BreakEffect { delta, .. } => {
                        let mut d2 = d.clone();
                        d2.set_break(p, Break::None).unwrap();
                        prop_assert_eq!(i64::from(delta), k.strands().len() as i64 - d2.weave().unwrap().strands().len() as i64);
                    }
                    Fact::BreakMapping { .. } => {}
                    f => prop_assert!(false, "unexpected {:?}", f),
                }
            }
        }
    }
}
