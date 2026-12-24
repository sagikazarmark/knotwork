//! Fixtures built in code (the shared corpus under `docs/spec/fixtures/` does not exist yet).
#![allow(dead_code)]

use knotwork_core::{Border, Break, Cell, Design, EdgeRef, FreeSource, GridSource, Half, Knot, Pivot, Side, SideSet};
use knotwork_geom::kurbo::{BezPath, Point, Vec2};
use knotwork_geom::{Role, Scene, flatten, write_path_data};

pub fn plait(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}

pub fn masked(cols: u32, rows: u32, cells: impl Iterator<Item = (u32, u32)>) -> Design {
    let mut d = plait(cols, rows);
    for (c, r) in cells {
        d.set_mask(Cell::new(c, r), true).unwrap();
    }
    d
}

/// All fixtures that a Grid or Free Source can express today.
pub fn fixtures() -> Vec<(&'static str, Design)> {
    let mut open = GridSource::new(4, 4);
    open.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let mut flip = plait(2, 3);
    flip.flips.insert(EdgeRef::Pivot(Pivot::new(2, 1)));
    let mut breaks = plait(5, 7);
    for (x, y, b) in [
        (2, 1, Break::Vertical),
        (4, 3, Break::Horizontal),
        (5, 4, Break::Vertical),
        (7, 6, Break::Horizontal),
        (3, 8, Break::Vertical),
        (6, 11, Break::Horizontal),
        (8, 9, Break::Vertical),
    ] {
        breaks.set_break(Pivot::new(x, y), b).unwrap();
    }
    vec![
        ("plait-2x3", plait(2, 3)),
        ("solomon-2x2", plait(2, 2)),
        ("frame-8x8-n2", masked(8, 8, (2..6).flat_map(|c| (2..6).map(move |r| (c, r))))),
        ("free-triangle-trefoil", Design::free(FreeSource::polygon(3, 20.0))),
        ("masked-L-6x6", masked(6, 6, (2..6).flat_map(|c| (0..4).map(move |r| (c, r))))),
        ("open-border-4x4", Design::grid(open)),
        ("flip-one-crossing", flip),
        ("frame-5x7-breaks", breaks),
        ("half-row-4x1.5", Design::grid(GridSource::with_rows(4, Half(3)))),
    ]
}

pub fn knot(d: &Design) -> Knot {
    d.weave().unwrap()
}

pub fn d(path: &BezPath) -> String {
    let mut s = String::new();
    write_path_data(&mut s, path, Vec2::ZERO, 3);
    s
}

pub fn items(scene: &Scene, role: Role) -> impl Iterator<Item = &knotwork_geom::SceneItem> {
    scene.items.iter().filter(move |i| i.role == role)
}

pub fn dist_to_poly(p: Point, poly: &[Point]) -> f64 {
    poly.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let t = if ab.hypot2() > 0.0 { ((p - a).dot(ab) / ab.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
            (p - (a + ab * t)).hypot()
        })
        .fold(f64::INFINITY, f64::min)
}

pub fn centreline_points(scene: &Scene, strand: u32) -> Vec<Point> {
    let c =
        scene.items.iter().find(|i| i.role == Role::Centreline && i.prov.strand == Some(strand)).expect("centreline");
    flatten(&c.path, 0.005)
}

/// The centreline of one piece (its OverSegment, UnderPiece and UnderHidden items).
pub fn piece_centre(scene: &Scene, strand: Option<u32>, piece: u32) -> Vec<Vec<Point>> {
    scene
        .items
        .iter()
        .filter(|i| {
            matches!(i.role, Role::OverSegment | Role::UnderPiece | Role::UnderHidden)
                && i.prov.strand == strand
                && i.prov.piece == piece
        })
        .map(|i| flatten(&i.path, 0.005))
        .collect()
}

pub fn dist_to_polys(p: Point, polys: &[Vec<Point>]) -> f64 {
    polys.iter().map(|q| dist_to_poly(p, q)).fold(f64::INFINITY, f64::min)
}

/// Points every `step` mm along a polyline, skipping `skip` mm at both ends.
pub fn resample(poly: &[Point], step: f64, skip: f64) -> Vec<Point> {
    let total: f64 = poly.windows(2).map(|w| (w[1] - w[0]).hypot()).sum();
    let mut out = Vec::new();
    let (mut acc, mut next) = (0.0, skip);
    for w in poly.windows(2) {
        let l = (w[1] - w[0]).hypot();
        while next <= acc + l && next <= total - skip {
            out.push(w[0].lerp(w[1], if l > 0.0 { (next - acc) / l } else { 0.0 }));
            next += step;
        }
        acc += l;
    }
    out
}

/// True mode: centreline samples (every 0.5 mm) of each Strand that lie outside
/// all of that Strand's `RibbonBody` polygons although they are more than
/// `margin` mm from every under-gap (`UnderHidden`) of the Strand.
pub fn uncovered_centreline(scene: &Scene, margin: f64) -> Vec<(u32, Point)> {
    use knotwork_geom::kurbo::Shape;
    let mut out = Vec::new();
    for st in &scene.strands {
        let s = Some(st.index);
        let bodies: Vec<&BezPath> =
            items(scene, Role::RibbonBody).filter(|i| i.prov.strand == s).map(|i| &i.path).collect();
        let hidden: Vec<Vec<Point>> =
            items(scene, Role::UnderHidden).filter(|i| i.prov.strand == s).map(|i| flatten(&i.path, 0.005)).collect();
        let cl = centreline_points(scene, st.index);
        for p in resample(&cl, 0.5, if st.closed { 0.0 } else { 0.05 }) {
            if dist_to_polys(p, &hidden) <= margin {
                continue;
            }
            // (nudged, as a sample can lie exactly on the line between two pieces)
            let nudges =
                [Vec2::ZERO, Vec2::new(1e-4, 0.0), Vec2::new(-1e-4, 0.0), Vec2::new(0.0, 1e-4), Vec2::new(0.0, -1e-4)];
            if !nudges.iter().any(|v| bodies.iter().any(|b| b.winding(p + *v) != 0)) {
                out.push((st.index, p));
            }
        }
    }
    out
}

/// Distance from `p` to a polyline stroked with butt caps and round joins: the
/// nearest point of a segment's interior, or of an interior vertex when `p` lies
/// in that vertex's outer join wedge; points beyond either end do not count.
pub fn dist_to_poly_butt(p: Point, poly: &[Point]) -> f64 {
    let mut best = f64::INFINITY;
    let n = poly.len();
    for (i, w) in poly.windows(2).enumerate() {
        let ab = w[1] - w[0];
        if ab.hypot2() == 0.0 {
            continue;
        }
        let t = (p - w[0]).dot(ab) / ab.hypot2();
        // A point on a butt cap line is outside the stroke.
        // (within 0.05 mm, as the flattened first and last chords lean off the end tangents).
        let e = 0.05 / ab.hypot();
        let lo = if i == 0 { e } else { 0.0 };
        let hi = if i + 2 == n { 1.0 - e } else { 1.0 };
        if (lo..=hi).contains(&t) {
            best = best.min((p - (w[0] + ab * t)).hypot());
        }
    }
    for w in poly.windows(3) {
        let (d, ui, uo) = (p - w[1], w[1] - w[0], w[2] - w[1]);
        if d.dot(ui) >= 0.0 && d.dot(uo) <= 0.0 {
            best = best.min(d.hypot());
        }
    }
    best
}
