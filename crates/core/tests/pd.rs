//! `Knot::pd_code`: label structure, arc continuity, and
//! writhe / linking numbers / Jones polynomial against the diagram.

use std::collections::BTreeMap;

use knotwork_core::*;

fn plait(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}
fn annulus(q: u32, rings: Half) -> Design {
    Design::polar(PolarSource::annulus(q, rings))
}
fn triangle() -> Design {
    Design::free(FreeSource::polygon(3, 10.0))
}

/// Checks the structural invariants and returns the code.
fn checked(d: &Design) -> (Knot, PdCode) {
    let k = d.weave().unwrap();
    let pd = k.pd_code().unwrap();
    assert_eq!(pd.crossings.len(), k.crossings().len());
    let n = pd.arc_count();
    assert_eq!(n as usize, 2 * pd.crossings.len());
    // Every label appears exactly twice.
    let mut seen = BTreeMap::new();
    for x in &pd.crossings {
        for l in x {
            *seen.entry(*l).or_insert(0) += 1;
        }
    }
    assert_eq!(seen.len() as u32, n);
    assert!(seen.iter().all(|(l, c)| *c == 2 && (1..=n).contains(l)), "{seen:?}");
    // Components hold consecutive runs from 1.
    let mut first = 1;
    for c in &pd.components {
        assert_eq!(c.first, first);
        first += c.arcs;
    }
    // Arc continuity: the under strand runs a → next(a); the over arcs are consecutive too.
    let mut incoming = BTreeMap::new();
    for x in &pd.crossings {
        let [a, b, c, d] = *x;
        let ca = &pd.components[pd.component_of(a).unwrap()];
        assert_eq!(ca.next(a), c, "{x:?}");
        let cb = &pd.components[pd.component_of(b).unwrap()];
        assert!(cb.next(b) == d || cb.next(d) == b, "{x:?}");
        // Each arc ends at exactly one Crossing (it is incoming once).
        assert!(incoming.insert(a, ()).is_none());
        let over_in = if cb.next(b) == d { b } else { d };
        assert!(incoming.insert(over_in, ()).is_none());
    }
    assert_eq!(incoming.len() as u32, n);
    (k, pd)
}

/// The sign of every Crossing from the drawing: Pass directions from the
/// Scaffold's vertex positions, mirrored to y-up, `sign(over × under)`.
fn diagram_signs(k: &Knot) -> Vec<i32> {
    let sc = k.scaffold();
    let dir = |p: &Pass| {
        let (a, b) = (sc.vertex_pos(sc.dart_vertex(p.entering)), sc.vertex_pos(sc.dart_vertex(p.entering.twin())));
        let t = [b[0] - a[0], -(b[1] - a[1])];
        let left = [-t[1], t[0]];
        let s = if p.hand == Hand::Left { 1.0 } else { -1.0 };
        [t[0] - s * left[0], t[1] - s * left[1]]
    };
    k.crossings()
        .iter()
        .map(|c| {
            let (o, u) = (dir(k.pass(c.over)), dir(k.pass(c.under)));
            let x = o[0] * u[1] - o[1] * u[0];
            assert!(x.abs() > 1e-9);
            if x > 0.0 { 1 } else { -1 }
        })
        .collect()
}

fn check_signs(k: &Knot, pd: &PdCode) {
    let ds = diagram_signs(k);
    let ps: Vec<i32> = pd.crossings.iter().map(|x| pd.sign(x)).collect();
    assert_eq!(ds, ps);
    assert_eq!(pd.writhe(), ds.iter().sum::<i32>());
    // Linking numbers from the Knot's own over/under Strands.
    for i in 0..pd.components.len() {
        for j in i + 1..pd.components.len() {
            let (si, sj) = (pd.components[i].strand, pd.components[j].strand);
            let mut s = 0;
            for (c, sign) in k.crossings().iter().zip(&ds) {
                let pair = (c.over.strand, c.under.strand);
                if pair == (si, sj) || pair == (sj, si) {
                    s += sign;
                }
            }
            assert_eq!(pd.linking_number(i, j), s / 2);
        }
    }
}

// ── Kauffman bracket → Jones polynomial (Laurent polynomials in A) ──────────

type Poly = BTreeMap<i32, i64>;

fn add(p: &mut Poly, q: &Poly, shift: i32, scale: i64) {
    for (e, c) in q {
        *p.entry(e + shift).or_insert(0) += c * scale;
    }
    p.retain(|_, c| *c != 0);
}
fn mul(p: &Poly, q: &Poly) -> Poly {
    let mut r = Poly::new();
    for (e1, c1) in p {
        for (e2, c2) in q {
            *r.entry(e1 + e2).or_insert(0) += c1 * c2;
        }
    }
    r.retain(|_, c| *c != 0);
    r
}

/// The normalised bracket `(−A³)^(−w)·⟨K⟩`, normalised so the unknot is 1.
/// A-smoothing of `[a, b, c, d]` joins `a–b` and `c–d`; B-smoothing `a–d`, `b–c`.
fn jones_in_a(pd: &PdCode) -> Poly {
    let n = pd.crossings.len();
    let arcs = pd.arc_count() as usize;
    let delta: Poly = [(2, -1), (-2, -1)].into_iter().collect();
    let mut bracket = Poly::new();
    for state in 0u32..(1 << n) {
        let mut uf: Vec<usize> = (0..=arcs).collect();
        fn find(uf: &mut [usize], x: usize) -> usize {
            let mut x = x;
            while uf[x] != x {
                uf[x] = uf[uf[x]];
                x = uf[x];
            }
            x
        }
        let mut join = |a: u32, b: u32| {
            let (ra, rb) = (find(&mut uf, a as usize), find(&mut uf, b as usize));
            uf[ra] = rb;
        };
        let mut na = 0i32;
        for (i, [a, b, c, d]) in pd.crossings.iter().enumerate() {
            if state & (1 << i) == 0 {
                join(*a, *b);
                join(*c, *d);
                na += 1;
            } else {
                join(*a, *d);
                join(*b, *c);
            }
        }
        let loops = (1..=arcs).filter(|x| find(&mut uf, *x) == *x).count();
        let mut term: Poly = [(na - (n as i32 - na), 1)].into_iter().collect();
        for _ in 1..loops {
            term = mul(&term, &delta);
        }
        add(&mut bracket, &term, 0, 1);
    }
    let w = pd.writhe();
    let sign = if w % 2 == 0 { 1 } else { -1 };
    let mut out = Poly::new();
    add(&mut out, &bracket, -3 * w, sign);
    out
}

/// `V(t)` with `A = t^(−1/4)`: exponents of `t` times 4.
fn jones(pd: &PdCode) -> Vec<(i32, i64)> {
    jones_in_a(pd).into_iter().map(|(e, c)| (-e, c)).rev().collect()
}

#[test]
fn trefoil_from_a_free_triangle_and_an_annulus() {
    for d in [triangle(), annulus(3, Half::int(1))] {
        let (k, pd) = checked(&d);
        check_signs(&k, &pd);
        assert_eq!(pd.components.len(), 1);
        assert_eq!(pd.crossings.len(), 3);
        assert_eq!(pd.writhe().abs(), 3);
        // Right-handed trefoil: V = t + t³ − t⁴; left-handed: t⁻¹ + t⁻³ − t⁻⁴.
        let want: Vec<(i32, i64)> =
            if pd.writhe() > 0 { vec![(4, 1), (12, 1), (16, -1)] } else { vec![(-16, -1), (-12, 1), (-4, 1)] };
        assert_eq!(jones(&pd), want, "{pd:?}");
    }
}

#[test]
fn solomon_is_two_components_four_crossings() {
    let (k, pd) = checked(&plait(2, 2));
    check_signs(&k, &pd);
    assert_eq!(pd.components.len(), 2);
    assert_eq!(pd.crossings.len(), 4);
    assert!(pd.components.iter().all(|c| c.arcs == 4));
    assert_eq!(pd.linking_number(0, 1).abs(), 2);
}

#[test]
fn seven_four_from_a_two_by_three_plait() {
    let (k, pd) = checked(&plait(2, 3));
    check_signs(&k, &pd);
    assert_eq!(pd.components.len(), 1);
    assert_eq!(pd.crossings.len(), 7);
    let v = jones(&pd);
    assert_ne!(v, vec![(0, 1)], "7₄ is not the unknot");
    // 7₄ (alternating, reduced): span of V = crossing number = 7, i.e. 28 in t/4 units.
    assert_eq!(v.last().unwrap().0 - v.first().unwrap().0, 28);
    assert_eq!(pd.writhe().abs(), 7);
}

#[test]
fn borromean_rings_from_a_half_ring_annulus() {
    let (k, pd) = checked(&annulus(3, Half(3)));
    check_signs(&k, &pd);
    assert_eq!(pd.components.len(), 3);
    assert_eq!(pd.crossings.len(), 6);
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        assert_eq!(pd.linking_number(i, j), 0);
    }
    // Borromean rings: V = −t³ + 3t² − 2t + 4 − 2t⁻¹ + 3t⁻² − t⁻³ (amphichiral).
    let want = vec![(-12, -1), (-8, 3), (-4, -2), (0, 4), (4, -2), (8, 3), (12, -1)];
    assert_eq!(jones(&pd), want);
}

#[test]
fn larger_plaits_keep_signs_and_labels() {
    for (c, r) in [(3, 3), (3, 4), (4, 2), (5, 3)] {
        let (k, pd) = checked(&plait(c, r));
        check_signs(&k, &pd);
    }
    let mut d = plait(3, 4);
    d.global_flip = true;
    let (k, pd) = checked(&d);
    check_signs(&k, &pd);
}

#[test]
fn global_flip_mirrors_the_code() {
    let (_, a) = checked(&triangle());
    let mut d = triangle();
    d.global_flip = true;
    let (_, b) = checked(&d);
    assert_eq!(a.writhe(), -b.writhe());
    let mirrored: Vec<(i32, i64)> = jones(&a).into_iter().map(|(e, c)| (-e, c)).rev().collect();
    assert_eq!(jones(&b), mirrored);
}

#[test]
fn non_alternating_is_produced_with_its_validity() {
    let mut d = plait(2, 3);
    d.flips.insert(EdgeRef::Pivot(Pivot::new(2, 3)));
    let (k, pd) = checked(&d);
    check_signs(&k, &pd);
    assert!(matches!(pd.validity, Validity::NonAlternating { .. }));
}

#[test]
fn open_knots_and_crossingless_knots_are_unsupported() {
    let mut g = GridSource::new(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let k = Design::grid(g).weave().unwrap();
    assert_eq!(k.pd_code(), Err(Error::Unsupported("open strands have no PD code")));
    let mut g = FreeSource::new();
    g.add_vertex([0.0, 0.0]);
    let k = Design::free(g).weave().unwrap();
    assert!(matches!(k.pd_code(), Err(Error::Unsupported(_))));
}

#[test]
fn crossing_free_components_are_omitted() {
    let mut g = FreeSource::polygon(3, 10.0);
    g.add_vertex([100.0, 100.0]);
    let k = Design::free(g).weave().unwrap();
    assert_eq!(k.strands().len(), 2);
    let pd = k.pd_code().unwrap();
    assert_eq!(pd.components.len(), 1);
    assert_eq!(pd.omitted.len(), 1);
}

#[test]
fn deterministic() {
    let a = plait(4, 3).weave().unwrap().pd_code().unwrap();
    let b = plait(4, 3).weave().unwrap().pd_code().unwrap();
    assert_eq!(a, b);
}
