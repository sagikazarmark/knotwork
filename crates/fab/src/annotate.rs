//! V-bit depth annotations on Print and Transfer sheets:
//! `"d = {vbit_depth(w, θ):.2} mm"` in the mixed-case single-stroke
//! face at 2.5 mm, stroked at 0.25 mm (a T01 line weight), once per Strand
//! beside its longest straight piece or beside every Crossing, offset
//! `w/2 + 2 mm` from the Ribbon and pushed outward (2 mm steps, at most five)
//! until the label clears every Centreline by `w/2 + 0.5 mm`. A per-Strand label
//! with no clear spot (a dense knot)
//! goes above the design at its anchor's x, stacked with the others. Pure
//! (`no_std + alloc`); the items are part of the design, so they move (and
//! mirror) with it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, PathEl, Point, Rect, Shape, Vec2};
use knotwork_geom::{Layer, Rgba, Role, Scene, dist_to_segment};
use knotwork_render::{LineCap, ResolvedPaint};

use crate::content::DrawItem;
use crate::engine::vbit_depth;
use crate::font::{Face, stroke_text_face, text_width};
use crate::spec::{DepthAnnotations, DepthPer};

/// Cap height of a depth annotation, mm.
pub const DEPTH_TEXT_MM: f64 = 2.5;
/// Stroke of a depth annotation, mm (a Transfer-sheet line weight).
pub const DEPTH_STROKE_MM: f64 = 0.25;

/// One placed annotation.
#[derive(Clone, Debug, PartialEq)]
pub struct DepthLabel {
    /// The text.
    pub text: String,
    /// The depth, mm.
    pub depth_mm: f64,
    /// The Strand (per Strand) or Crossing (per Crossing) index.
    pub of: u32,
    /// Left end of the baseline, Scene mm.
    pub at: Point,
    /// The label's box, Scene mm.
    pub bbox: Rect,
}

/// The annotation text for a Ribbon Width: the label with `{d}` replaced by
/// the depth at two decimals.
pub fn depth_text(spec: &DepthAnnotations, width_mm: f64) -> (String, f64) {
    let d = vbit_depth(width_mm, spec.bit_deg);
    (spec.label.replace("{d}", &format!("{d:.2}")), d)
}

fn polylines(scene: &Scene) -> Vec<Vec<Point>> {
    let mut out = Vec::new();
    for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
        let mut cur: Vec<Point> = Vec::new();
        knotwork_geom::kurbo::flatten(it.path.iter(), 0.05, |el| match el {
            PathEl::MoveTo(p) => {
                if cur.len() > 1 {
                    out.push(core::mem::take(&mut cur));
                }
                cur.clear();
                cur.push(p);
            }
            PathEl::LineTo(p) => cur.push(p),
            PathEl::ClosePath => {
                if let Some(f) = cur.first().copied() {
                    cur.push(f);
                }
            }
            _ => {}
        });
        if cur.len() > 1 {
            out.push(cur);
        }
    }
    out
}

/// Smallest distance from `r` (sampled on its outline and centre) to any
/// Centreline.
fn clearance(r: Rect, lines: &[Vec<Point>]) -> f64 {
    let samples = [
        Point::new(r.x0, r.y0),
        Point::new(r.x1, r.y0),
        Point::new(r.x0, r.y1),
        Point::new(r.x1, r.y1),
        r.center(),
        Point::new(r.center().x, r.y0),
        Point::new(r.center().x, r.y1),
        Point::new(r.x0, r.center().y),
        Point::new(r.x1, r.center().y),
    ];
    let mut best = f64::INFINITY;
    for l in lines {
        for w in l.windows(2) {
            // A segment through the box counts as zero clearance.
            if r.contains(w[0]) || r.contains(w[1]) {
                return 0.0;
            }
            for s in samples {
                best = best.min(dist_to_segment(s, w[0], w[1]));
            }
        }
    }
    best
}

/// Places a `wd × h` label centred at `base + dir·(offset + extent)` for
/// each `(dir, offset)` candidate, pushing outward in 2 mm steps until it
/// clears `need`; `None` when no candidate does.
fn place(base: Point, cands: &[(Vec2, f64)], wd: f64, h: f64, need: f64, lines: &[Vec<Point>]) -> Option<Rect> {
    let rect_at = |dir: Vec2, off: f64| {
        let extent = dir.x.abs() * 0.5 * wd + dir.y.abs() * 0.5 * h;
        Rect::from_center_size(base + dir * (off + extent), (wd, h))
    };
    for step in 0..6 {
        let extra = 2.0 * f64::from(step);
        for (d, off) in cands {
            let r = rect_at(*d, off + extra);
            if clearance(r, lines) >= need {
                return Some(r);
            }
        }
    }
    None
}

/// The longest straight run of a polyline: midpoint and unit direction.
fn longest_straight(pts: &[Point]) -> Option<(Point, Vec2, f64)> {
    let cos_tol = libm::cos(2f64.to_radians());
    let mut best: Option<(Point, Vec2, f64)> = None;
    let mut i = 0;
    while i + 1 < pts.len() {
        let d0 = pts[i + 1] - pts[i];
        if d0.hypot() < 1e-9 {
            i += 1;
            continue;
        }
        let u = d0 / d0.hypot();
        let mut j = i + 1;
        while j + 1 < pts.len() {
            let d = pts[j + 1] - pts[j];
            let l = d.hypot();
            if l > 1e-9 && (d / l).dot(u) < cos_tol {
                break;
            }
            j += 1;
        }
        let len = (pts[j] - pts[i]).hypot();
        if best.is_none_or(|(_, _, b)| len > b + 1e-9) {
            best = Some((pts[i].midpoint(pts[j]), u, len));
        }
        i = j;
    }
    best
}

/// Where the annotations of `spec` go on `scene` (Scene mm), in Strand or
/// Crossing order.
pub fn depth_labels(scene: &Scene, spec: &DepthAnnotations) -> Vec<DepthLabel> {
    let w = scene.width_mm;
    let (text, depth) = depth_text(spec, w);
    let h = DEPTH_TEXT_MM;
    let wd = text_width(&text, h, Face::Sans);
    let lines = polylines(scene);
    let need = 0.5 * w + 0.5;
    let offset = 0.5 * w + 2.0;
    let mut anchors: Vec<(u32, Point, Vec<(Vec2, f64)>)> = Vec::new();
    match spec.per {
        DepthPer::Strand => {
            for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
                let Some(k) = it.prov.strand else { continue };
                if anchors.iter().any(|a| a.0 == k) {
                    continue;
                }
                let mut pts = Vec::new();
                knotwork_geom::kurbo::flatten(it.path.iter(), 0.05, |el| match el {
                    PathEl::MoveTo(p) | PathEl::LineTo(p) => pts.push(p),
                    _ => {}
                });
                if let Some((mid, u, _)) = longest_straight(&pts) {
                    let n = Vec2::new(-u.y, u.x);
                    // Prefer the side above (−y), then below.
                    let n = if n.y <= 0.0 { n } else { -n };
                    anchors.push((k, mid, alloc::vec![(n, offset), (-n, offset)]));
                }
            }
        }
        DepthPer::Crossing => {
            for c in &scene.crossings {
                let t = c.over_tangent;
                let (s, co) = (libm::sin(c.angle_deg.to_radians()), libm::cos(c.angle_deg.to_radians()));
                let u = Vec2::new(t.x * co - t.y * s, t.x * s + t.y * co);
                // The four quadrant bisectors, upper ones first; along each,
                // the distance at which the label is `w/2 + 2` from the
                // nearer Centreline.
                let mut cands: Vec<(Vec2, f64)> = [t + u, t - u, -t + u, -t - u]
                    .into_iter()
                    .filter(|d| d.hypot() > 1e-9)
                    .map(|d| {
                        let d = d / d.hypot();
                        let sin_t = d.cross(t).abs().min(d.cross(u).abs()).max(0.2);
                        (d, offset / sin_t)
                    })
                    .collect();
                cands.sort_by(|a, b| a.0.y.total_cmp(&b.0.y).then(a.0.x.total_cmp(&b.0.x)));
                anchors.push((c.index, c.at, cands));
            }
        }
    }
    // A per-Strand label with no clear spot beside its Ribbon goes above the
    // design at the anchor's x, stacked so labels do not overlap; a
    // per-Crossing one stays at its first candidate (it names that Crossing).
    let per_strand = spec.per == DepthPer::Strand;
    let mut outside: Vec<Rect> = Vec::new();
    anchors
        .into_iter()
        .map(|(of, base, cands)| {
            let r = place(base, &cands, wd, h, need, &lines).unwrap_or_else(|| {
                if !per_strand {
                    let (d, off) = cands.first().copied().unwrap_or((Vec2::new(0.0, -1.0), offset));
                    let extent = d.x.abs() * 0.5 * wd + d.y.abs() * 0.5 * h;
                    return Rect::from_center_size(base + d * (off + extent), (wd, h));
                }
                let b = scene.bounds;
                let x0 = (base.x - 0.5 * wd).clamp(b.x0, (b.x1 - wd).max(b.x0));
                let mut r = Rect::new(x0, b.y0 - 2.0 - h, x0 + wd, b.y0 - 2.0);
                while outside.iter().any(|o| o.x0 < r.x1 && r.x0 < o.x1 && o.y0 < r.y1 && r.y0 < o.y1) {
                    r = r - Vec2::new(0.0, h + 1.5);
                }
                outside.push(r);
                r
            });
            DepthLabel { text: text.clone(), depth_mm: depth, of, at: Point::new(r.x0, r.y1), bbox: r }
        })
        .collect()
}

/// The annotations as drawable items (Layer Marks, black, 0.25 mm).
pub(crate) fn depth_items(scene: &Scene, spec: &DepthAnnotations) -> Vec<DrawItem> {
    let paint = ResolvedPaint::stroke(Rgba::BLACK, DEPTH_STROKE_MM, LineCap::Round);
    depth_labels(scene, spec)
        .into_iter()
        .filter_map(|l| {
            let path: BezPath = stroke_text_face(l.at, &l.text, DEPTH_TEXT_MM, Face::Sans);
            if path.elements().is_empty() {
                return None;
            }
            let bbox = path.bounding_box().inflate(DEPTH_STROKE_MM, DEPTH_STROKE_MM);
            Some(DrawItem { path, paint: paint.clone(), bbox, layer: Layer::Marks })
        })
        .collect()
}
