//! Boundary-following shape fill: planar Free graphs, all
//! `Cross`, Alternating with closed Strands, deterministic, following the
//! outline — on a circle, a heart and an L.

use std::f64::consts::TAU;

use knotwork_core::{Design, EdgeState, Error, FillLattice, FreeSource, MAX_FILL_VERTICES, Validity, shape_fill};

fn circle(r: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let t = TAU * i as f64 / n as f64;
            [r * t.cos(), r * t.sin()]
        })
        .collect()
}

/// The classic heart curve, about 100 mm wide, point down (+y down).
fn heart() -> Vec<[f64; 2]> {
    (0..240)
        .map(|i| {
            let t = TAU * i as f64 / 240.0;
            let x = 16.0 * t.sin().powi(3);
            let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
            [3.0 * x, 3.0 * y]
        })
        .collect()
}

fn l_shape() -> Vec<[f64; 2]> {
    vec![[0.0, 0.0], [40.0, 0.0], [40.0, 80.0], [100.0, 80.0], [100.0, 120.0], [0.0, 120.0], [0.0, 0.0]]
}

fn outlines() -> Vec<(&'static str, Vec<[f64; 2]>)> {
    vec![("circle", circle(50.0, 180)), ("heart", heart()), ("l-shape", l_shape())]
}

fn crossing_edges(g: &FreeSource) -> usize {
    let e: Vec<([f64; 2], [f64; 2])> = g.edges.values().map(|e| (g.vertices[&e.a].pos, g.vertices[&e.b].pos)).collect();
    let cr = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut n = 0;
    for i in 0..e.len() {
        for j in i + 1..e.len() {
            let ((a, b), (c, d)) = (e[i], e[j]);
            if cr(a, b, c) * cr(a, b, d) < -1e-12 && cr(c, d, a) * cr(c, d, b) < -1e-12 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn fills_are_planar_alternating_and_closed() {
    for (name, outline) in outlines() {
        for lattice in [FillLattice::Square, FillLattice::Hex] {
            let g = shape_fill(&outline, 10.0, lattice).unwrap();
            assert!(g.vertices.len() > 20, "{name}");
            assert!(g.edges.values().all(|e| e.state == EdgeState::Cross && e.bend == 0));
            assert_eq!(crossing_edges(&g), 0, "{name} {lattice:?}: edges cross");
            let d = Design::free(g.clone());
            let sc = d.scaffold().unwrap();
            assert!(sc.check_invariants().is_empty(), "{name} {lattice:?}: {:?}", sc.check_invariants());
            let k = d.weave().unwrap();
            assert_eq!(*k.validity(), Validity::Alternating, "{name} {lattice:?}");
            assert!(k.strands().iter().all(|s| s.closed), "{name} {lattice:?}");
            eprintln!(
                "{name} {lattice:?}: {} vertices, {} edges, {} Strands, {} Crossings",
                g.vertices.len(),
                g.edges.len(),
                k.strands().len(),
                k.crossings().len()
            );
            // Deterministic.
            assert_eq!(shape_fill(&outline, 10.0, lattice).unwrap(), g);
        }
    }
}

/// The pinned boundary ring lies on the outline and its consecutive vertices are joined.
#[test]
fn fills_follow_the_boundary() {
    for (name, outline) in outlines() {
        let g = shape_fill(&outline, 10.0, FillLattice::Square).unwrap();
        let ring: Vec<_> = g.vertices.iter().filter(|(_, v)| v.pinned).map(|(id, _)| *id).collect();
        let perimeter: f64 = (0..outline.len())
            .map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
                (a[0] - b[0]).hypot(a[1] - b[1])
            })
            .sum();
        assert!(ring.len() as f64 >= 0.9 * (perimeter / 10.0).round(), "{name}: {} boundary vertices", ring.len());
        let joined = ring
            .windows(2)
            .filter(|w| g.edges.values().any(|e| (e.a == w[0] && e.b == w[1]) || (e.a == w[1] && e.b == w[0])))
            .count();
        assert!(joined as f64 >= 0.9 * (ring.len() - 1) as f64, "{name}: {joined} of {} ring edges", ring.len() - 1);
        // The square fill is mostly quads: about two edges per vertex.
        let ratio = g.edges.len() as f64 / g.vertices.len() as f64;
        assert!(ratio < 2.4, "{name}: {ratio}");
    }
}

#[test]
fn bad_outlines_are_refused() {
    assert!(matches!(shape_fill(&[[0.0, 0.0], [1.0, 1.0]], 1.0, FillLattice::Square), Err(Error::InvalidSource(_))));
    let bowtie = [[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]];
    assert!(matches!(shape_fill(&bowtie, 1.0, FillLattice::Square), Err(Error::InvalidSource(_))));
    assert!(matches!(shape_fill(&circle(10.0, 32), 0.0, FillLattice::Square), Err(Error::InvalidSource(_))));
    assert!(matches!(shape_fill(&circle(10.0, 32), f64::NAN, FillLattice::Hex), Err(Error::InvalidSource(_))));
    assert!(matches!(
        shape_fill(&circle(2000.0, 64), 5.0, FillLattice::Square),
        Err(Error::SizeLimit { max, .. }) if max == MAX_FILL_VERTICES as u64
    ));
}
