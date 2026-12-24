//! Boundary-following shape fill: a Free graph that fills a
//! closed outline so that the knot's outer Strands follow the boundary.
//!
//! **Algorithm** (deterministic, `no_std`):
//!
//! 1. The outline (a simple polygon in mm, either orientation; a repeated
//!    closing point is dropped) is resampled at `n = max(3, round(L / s))`
//!    points evenly spaced along its perimeter `L` — the **boundary vertices**,
//!    which keep the outline's shape and corners within half a spacing.
//! 2. An interior point lattice of pitch `s` — square, or triangular for
//!    [`FillLattice::Hex`] — centred on the outline's bounding box is clipped
//!    to the points inside the polygon and at least `0.6·s` from its boundary
//!    (no slivers next to the boundary ring). Each lattice point is nudged by a
//!    tiny deterministic offset (`10⁻⁴·s`) so that no four points are
//!    co-circular.
//! 3. All points are Delaunay-triangulated (Bowyer–Watson, insertion in
//!    boundary-then-lattice order); triangles whose centroid or edge midpoints
//!    lie outside the polygon are dropped and only the largest edge-connected
//!    group of triangles is kept. A triangulation's edges never cross, so the
//!    graph is planar by construction.
//! 4. [`FillLattice::Square`] merges triangle pairs into quadrilaterals: edges
//!    are visited longest first and removed when both neighbours are still
//!    triangles and their union is strictly convex — the lattice diagonals go,
//!    leaving a square mesh that bends into the boundary ring.
//! 5. Every remaining edge becomes a Free-graph edge in state `Cross`, so the
//!    knot is Alternating (the chequerboard rule) with closed Strands only.
//!
//! Vertex positions are in mm (a Free graph's positions are millimetres).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::design::{FreeSource, FreeVertex, FreeVertexId};
use crate::{EdgeState, Error, FreeEdge, FreeEdgeId};

/// The interior arrangement of a shape fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FillLattice {
    /// Square points merged into quadrilaterals (the plait look).
    #[default]
    Square,
    /// Triangular points kept as triangles (the three-way, kagome look).
    Hex,
}

/// Most vertices a shape fill may produce.
pub const MAX_FILL_VERTICES: usize = 5_000;

type P = [f64; 2];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn dist(a: P, b: P) -> f64 {
    libm::hypot(a[0] - b[0], a[1] - b[1])
}

fn signed_area(poly: &[P]) -> f64 {
    let n = poly.len();
    (0..n).map(|i| cross(poly[i], poly[(i + 1) % n])).sum::<f64>() * 0.5
}

/// Even-odd point in polygon.
fn inside(poly: &[P], p: P) -> bool {
    let n = poly.len();
    let mut c = false;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

fn seg_dist(p: P, a: P, b: P) -> f64 {
    let ab = sub(b, a);
    let l2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, [a[0] + ab[0] * t, a[1] + ab[1] * t])
}

fn boundary_dist(poly: &[P], p: P) -> f64 {
    let n = poly.len();
    (0..n).map(|i| seg_dist(p, poly[i], poly[(i + 1) % n])).fold(f64::INFINITY, f64::min)
}

fn segments_cross(a: P, b: P, c: P, d: P) -> bool {
    let d1 = cross(sub(b, a), sub(c, a));
    let d2 = cross(sub(b, a), sub(d, a));
    let d3 = cross(sub(d, c), sub(a, c));
    let d4 = cross(sub(d, c), sub(b, c));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

/// The outline cleaned: finite, without repeated points or a closing repeat.
fn clean(outline: &[P]) -> Result<Vec<P>, Error> {
    let mut v: Vec<P> = Vec::with_capacity(outline.len());
    for &p in outline {
        if !(p[0].is_finite() && p[1].is_finite()) {
            return Err(Error::InvalidSource("shape fill: non-finite outline point"));
        }
        if v.last().is_none_or(|q| dist(*q, p) > 1e-9) {
            v.push(p);
        }
    }
    while v.len() > 1 && dist(v[0], v[v.len() - 1]) <= 1e-9 {
        v.pop();
    }
    if v.len() < 3 || signed_area(&v).abs() < 1e-9 {
        return Err(Error::InvalidSource("shape fill: the outline needs three points and an area"));
    }
    let n = v.len();
    if n <= 4096 {
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                if segments_cross(v[i], v[(i + 1) % n], v[j], v[(j + 1) % n]) {
                    return Err(Error::InvalidSource("shape fill: the outline crosses itself"));
                }
            }
        }
    }
    Ok(v)
}

/// `n` points evenly spaced along the closed polygon's perimeter, starting at its first point.
fn resample(poly: &[P], n: usize) -> Vec<P> {
    let m = poly.len();
    let lens: Vec<f64> = (0..m).map(|i| dist(poly[i], poly[(i + 1) % m])).collect();
    let total: f64 = lens.iter().sum();
    let mut out = Vec::with_capacity(n);
    let (mut seg, mut acc) = (0usize, 0.0);
    for k in 0..n {
        let target = total * k as f64 / n as f64;
        while seg + 1 < m && acc + lens[seg] < target {
            acc += lens[seg];
            seg += 1;
        }
        let (a, b) = (poly[seg], poly[(seg + 1) % m]);
        let t = if lens[seg] > 0.0 { ((target - acc) / lens[seg]).clamp(0.0, 1.0) } else { 0.0 };
        out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
    out
}

/// A tiny deterministic offset in `[-1, 1]²` for point `i` (splitmix64).
fn jitter(i: u64) -> P {
    let mut z = i.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next = || {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = z;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    [next(), next()]
}

/// Bowyer–Watson Delaunay triangulation; triangles as counter-clockwise
/// (in the raw coordinates) index triples.
fn delaunay(pts: &[P]) -> Vec<[usize; 3]> {
    let n = pts.len();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in pts {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    let d = (x1 - x0).max(y1 - y0).max(1.0) * 20.0;
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let mut all: Vec<P> = pts.to_vec();
    all.extend([[cx - d, cy - d], [cx + d, cy - d], [cx, cy + d]]);
    let ccw = |t: [usize; 3], all: &[P]| {
        if cross(sub(all[t[1]], all[t[0]]), sub(all[t[2]], all[t[0]])) < 0.0 { [t[0], t[2], t[1]] } else { t }
    };
    let mut tris: Vec<[usize; 3]> = alloc::vec![ccw([n, n + 1, n + 2], &all)];
    // Circumcircle containment (strict).
    let in_circle = |t: [usize; 3], p: P, all: &[P]| {
        let (a, b, c) = (sub(all[t[0]], p), sub(all[t[1]], p), sub(all[t[2]], p));
        let det = (a[0] * a[0] + a[1] * a[1]) * cross(b, c) - (b[0] * b[0] + b[1] * b[1]) * cross(a, c)
            + (c[0] * c[0] + c[1] * c[1]) * cross(a, b);
        det > 0.0
    };
    for i in 0..n {
        let p = all[i];
        let mut bad = Vec::new();
        let mut keep = Vec::with_capacity(tris.len());
        for t in tris.drain(..) {
            if in_circle(t, p, &all) { bad.push(t) } else { keep.push(t) }
        }
        tris = keep;
        // Boundary of the cavity: edges of bad triangles not shared by two of them.
        let mut count: BTreeMap<(usize, usize), (usize, (usize, usize))> = BTreeMap::new();
        for t in &bad {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                let key = (a.min(b), a.max(b));
                count.entry(key).or_insert((0, (a, b))).0 += 1;
            }
        }
        for (_, (c, (a, b))) in count {
            if c == 1 {
                tris.push(ccw([a, b, i], &all));
            }
        }
    }
    tris.retain(|t| t.iter().all(|&v| v < n));
    tris.sort_unstable();
    tris
}

/// Fills a closed outline (mm) with a Free graph whose edges are all `Cross`
/// (see the module documentation): `spacing` is the lattice pitch in mm.
///
/// Errors: [`Error::InvalidSource`] for an outline with fewer than three
/// points, no area, a self-crossing, or a spacing that is not positive and
/// finite; [`Error::SizeLimit`] beyond [`MAX_FILL_VERTICES`]; [`Error::EmptySource`]
/// when nothing is left inside.
pub fn shape_fill(outline: &[[f64; 2]], spacing: f64, lattice: FillLattice) -> Result<FreeSource, Error> {
    if !(spacing.is_finite() && spacing > 0.0) {
        return Err(Error::InvalidSource("shape fill: the spacing must be positive"));
    }
    let poly = clean(outline)?;
    let m = poly.len();
    let perimeter: f64 = (0..m).map(|i| dist(poly[i], poly[(i + 1) % m])).sum();
    let nb = (libm::round(perimeter / spacing) as usize).max(3);
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &poly {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    let est = nb as f64 + (x1 - x0) * (y1 - y0) / (spacing * spacing) * 1.2;
    if est > MAX_FILL_VERTICES as f64 * 1.5 {
        return Err(Error::SizeLimit { what: "shape fill vertices", max: MAX_FILL_VERTICES as u64 });
    }
    let boundary = resample(&poly, nb);
    // Interior lattice, centred on the bounding box.
    let (dx, dy) = match lattice {
        FillLattice::Square => (spacing, spacing),
        FillLattice::Hex => (spacing, spacing * libm::sqrt(3.0) * 0.5),
    };
    let cols = libm::floor((x1 - x0) / dx) as i64 + 2;
    let rows = libm::floor((y1 - y0) / dy) as i64 + 2;
    let ox = (x0 + x1) * 0.5 - (cols as f64 - 1.0) * dx * 0.5;
    let oy = (y0 + y1) * 0.5 - (rows as f64 - 1.0) * dy * 0.5;
    let mut pts: Vec<P> = boundary.clone();
    let margin = 0.6 * spacing;
    for r in 0..rows {
        for c in 0..cols {
            let shift = if lattice == FillLattice::Hex && r % 2 == 1 { 0.5 * dx } else { 0.0 };
            let p = [ox + c as f64 * dx + shift, oy + r as f64 * dy];
            if inside(&poly, p) && boundary_dist(&poly, p) >= margin && boundary_dist(&boundary, p) >= margin {
                let j = jitter(pts.len() as u64);
                pts.push([p[0] + j[0] * 1e-4 * spacing, p[1] + j[1] * 1e-4 * spacing]);
            }
        }
    }
    if pts.len() > MAX_FILL_VERTICES {
        return Err(Error::SizeLimit { what: "shape fill vertices", max: MAX_FILL_VERTICES as u64 });
    }
    // Triangles inside the resampled outline.
    let mid = |a: P, b: P| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let tris: Vec<[usize; 3]> = delaunay(&pts)
        .into_iter()
        .filter(|t| {
            let (a, b, c) = (pts[t[0]], pts[t[1]], pts[t[2]]);
            let g = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
            cross(sub(b, a), sub(c, a)).abs() > 1e-9 * spacing * spacing
                && [g, mid(a, b), mid(b, c), mid(c, a)].iter().all(|q| {
                    // Pulled a hair towards the centroid: a boundary edge's midpoint
                    // lies on the outline itself.
                    inside(&boundary, [q[0] + (g[0] - q[0]) * 1e-3, q[1] + (g[1] - q[1]) * 1e-3])
                })
        })
        .collect();
    if tris.is_empty() {
        return Err(Error::EmptySource);
    }
    // Faces (triangles, later quads) and edge → faces.
    let key = |a: usize, b: usize| (a.min(b), a.max(b));
    let mut edge_faces: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (f, t) in tris.iter().enumerate() {
        for k in 0..3 {
            edge_faces.entry(key(t[k], t[(k + 1) % 3])).or_default().push(f);
        }
    }
    // Largest edge-connected group of triangles.
    let mut comp = alloc::vec![usize::MAX; tris.len()];
    let mut best = (0usize, 0usize);
    for s in 0..tris.len() {
        if comp[s] != usize::MAX {
            continue;
        }
        let mut stack = alloc::vec![s];
        comp[s] = s;
        let mut size = 0;
        while let Some(f) = stack.pop() {
            size += 1;
            let t = tris[f];
            for k in 0..3 {
                for &g in &edge_faces[&key(t[k], t[(k + 1) % 3])] {
                    if comp[g] == usize::MAX {
                        comp[g] = s;
                        stack.push(g);
                    }
                }
            }
        }
        if size > best.1 {
            best = (s, size);
        }
    }
    let kept: Vec<usize> = (0..tris.len()).filter(|&f| comp[f] == best.0).collect();
    let kept_set: BTreeSet<usize> = kept.iter().copied().collect();
    let mut edges: BTreeSet<(usize, usize)> = BTreeSet::new();
    for &f in &kept {
        let t = tris[f];
        for k in 0..3 {
            edges.insert(key(t[k], t[(k + 1) % 3]));
        }
    }
    if lattice == FillLattice::Square {
        // Merge triangle pairs across their longest shared edges into convex quads.
        let mut order: Vec<(usize, usize)> = edges
            .iter()
            .copied()
            .filter(|e| edge_faces[e].iter().filter(|f| kept_set.contains(f)).count() == 2)
            .collect();
        order.sort_by(|a, b| dist(pts[b.0], pts[b.1]).total_cmp(&dist(pts[a.0], pts[a.1])).then(a.cmp(b)));
        let mut merged = alloc::vec![false; tris.len()];
        for e in order {
            let fs: Vec<usize> = edge_faces[&e].iter().copied().filter(|f| kept_set.contains(f)).collect();
            let (f, g) = (fs[0], fs[1]);
            if merged[f] || merged[g] {
                continue;
            }
            let other = |t: [usize; 3]| t.into_iter().find(|v| *v != e.0 && *v != e.1).unwrap_or(e.0);
            let (u, w) = (other(tris[f]), other(tris[g]));
            // Quad u, e.0, w, e.1 is strictly convex iff its diagonals cross properly.
            let long = dist(pts[e.0], pts[e.1]);
            let short = dist(pts[u], pts[w]);
            if segments_cross(pts[e.0], pts[e.1], pts[u], pts[w]) && long >= 0.9 * short {
                let (a, b, c, d) = (pts[u], pts[e.0], pts[w], pts[e.1]);
                let corners = [(d, a, b), (a, b, c), (b, c, d), (c, d, a)];
                let flat = corners.iter().any(|(p, q, r)| {
                    let (v1, v2) = (sub(*p, *q), sub(*r, *q));
                    let c = (v1[0] * v2[0] + v1[1] * v2[1]) / (dist(*p, *q) * dist(*r, *q)).max(1e-12);
                    c < -0.94 // a corner wider than ~160°
                });
                if !flat {
                    edges.remove(&e);
                    merged[f] = true;
                    merged[g] = true;
                }
            }
        }
    }
    // Vertices used by the remaining edges, in point order.
    let used: BTreeSet<usize> = edges.iter().flat_map(|e| [e.0, e.1]).collect();
    let mut id_of = BTreeMap::new();
    let mut g = FreeSource::new();
    for (k, &v) in used.iter().enumerate() {
        id_of.insert(v, FreeVertexId(k as u32));
        g.vertices.insert(FreeVertexId(k as u32), FreeVertex { pos: pts[v], pinned: v < nb });
    }
    for (k, e) in edges.iter().enumerate() {
        g.edges.insert(
            FreeEdgeId(k as u32),
            FreeEdge { a: id_of[&e.0], b: id_of[&e.1], state: EdgeState::Cross, bend: 0 },
        );
    }
    Ok(g)
}
