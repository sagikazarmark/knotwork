//! 2.5D lift for the Solid Purpose.
//!
//! Every Strand's Centreline gets a height `z(t)`: `+h/2` at its over Passes,
//! `−h/2` at its under Passes (`h` the weave height), blended between
//! consecutive Crossings by [`LiftProfile`] — Glassner's smooth step
//! `s(x) = −2x³ + 3x²` applied as `t(x, n) = s((2x)ⁿ/2)` for `x < ½`
//! (mirrored above), `n = 3.5`, or a plain linear ramp. Fab sweeps a
//! cross-section along the lifted Centrelines.
//!
//! Arc length `t_mm` is measured along `flatten(centreline, flatten_mm)` with
//! the Centreline item's sub-paths concatenated in path order (an unrolled
//! wrapped Strand is drawn as several sub-paths; `t` continues across them).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kurbo::{BezPath, PathEl, Point, Vec2};

use crate::grid::CellGrid;
use crate::{LiftSample, Role, Scene, flatten};

/// Default spacing of [`lift`]'s samples along a Centreline, mm.
pub const LIFT_STEP_MM: f64 = 0.25;

/// Glassner's exponent: flat at the Crossings, a quick swap halfway.
pub const GLASSNER_N: f64 = 3.5;

/// Flattening tolerance of the lifted Centrelines, mm (`flatten_mm`).
const FLATTEN_MM: f64 = 0.02;

/// How the height moves between two Crossings.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum LiftProfile {
    /// Glassner's blend `t(x, n) = s((2x)ⁿ/2)`, `s(x) = −2x³ + 3x²`, for
    /// `x < ½` and `1 − t(1 − x, n)` above; `n` = [`GLASSNER_N`] by default.
    Glassner {
        /// Exponent; larger keeps the strand flat longer near each Crossing.
        n: f64,
    },
    /// A straight ramp.
    Linear,
}

impl Default for LiftProfile {
    fn default() -> Self {
        LiftProfile::Glassner { n: GLASSNER_N }
    }
}

impl LiftProfile {
    /// The blend at `x ∈ [0, 1]` (clamped): 0 at the first Crossing, 1 at the
    /// next, ½ halfway; symmetric (`blend(1 − x) = 1 − blend(x)`).
    pub fn blend(self, x: f64) -> f64 {
        let x = x.clamp(0.0, 1.0);
        match self {
            LiftProfile::Linear => x,
            LiftProfile::Glassner { n } => {
                let n = if n.is_finite() && n > 0.0 { n } else { GLASSNER_N };
                let half = |x: f64| smooth(libm::pow(2.0 * x, n) / 2.0);
                if x < 0.5 { half(x) } else { 1.0 - half(1.0 - x) }
            }
        }
    }
}

/// Glassner's `s(x) = −2x³ + 3x²`.
fn smooth(x: f64) -> f64 {
    x * x * (3.0 - 2.0 * x)
}

/// One sample of a lifted Centreline.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LiftPoint {
    /// Position in the Scene, mm.
    pub at: Point,
    /// Arc length along the Strand's Centreline (sub-paths concatenated), mm.
    pub t_mm: f64,
    /// Height, mm, in `[−h/2, h/2]`.
    pub z_mm: f64,
}

/// One sub-path of a Strand's Centreline with its heights.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LiftedPath {
    /// Strand index.
    pub strand: u32,
    /// The sub-path is closed (its last point repeats its first).
    pub closed: bool,
    /// Samples in path order, at most `step_mm` apart, including every vertex
    /// of the flattened sub-path.
    pub points: Vec<LiftPoint>,
}

/// The lift of every Strand at [`LIFT_STEP_MM`] spacing as flat samples, Strand by
/// Strand in Scene order.
pub fn lift(scene: &Scene, weave_height_mm: f64, profile: LiftProfile) -> Vec<LiftSample> {
    lift_paths(scene, weave_height_mm, profile, LIFT_STEP_MM)
        .into_iter()
        .flat_map(|p| {
            let s = p.strand;
            p.points.into_iter().map(move |q| LiftSample { strand: s, t_mm: q.t_mm, z_mm: q.z_mm })
        })
        .collect()
}

/// `scene` with [`Scene::lift`] filled by [`lift`].
pub fn with_lift(mut scene: Scene, weave_height_mm: f64, profile: LiftProfile) -> Scene {
    scene.lift = Some(lift(&scene, weave_height_mm, profile));
    scene
}

/// A Crossing on one Strand: where it is and which Pass the Strand takes.
struct Event {
    t: f64,
    z: f64,
}

/// One flattened sub-path.
struct Sub {
    pts: Vec<Point>,
    /// Arc length at each point, local to the sub-path.
    acc: Vec<f64>,
    closed: bool,
}

impl Sub {
    fn len(&self) -> f64 {
        self.acc.last().copied().unwrap_or(0.0)
    }
}

/// The lifted Centrelines: one [`LiftedPath`] per sub-path of
/// every Strand's Centreline item, in Strand order, sampled at most `step_mm`
/// apart (clamped to ≥ 0.01 mm). A Crossing is located on a Strand where its
/// Centreline passes within 0.05 mm of the Crossing point; a Strand crossing
/// itself takes the over Pass on the passage whose tangent is closer to the
/// Crossing's `over_tangent`. Before the first and after the last Crossing of
/// an open sub-path the height stays level; a closed sub-path blends cyclically;
/// a sub-path without Crossings lies at `z = 0`.
pub fn lift_paths(scene: &Scene, weave_height_mm: f64, profile: LiftProfile, step_mm: f64) -> Vec<LiftedPath> {
    let half = if weave_height_mm.is_finite() { 0.5 * weave_height_mm.max(0.0) } else { 0.0 };
    let step = if step_mm.is_finite() { step_mm.max(0.01) } else { LIFT_STEP_MM };
    // The Crossings of each Strand.
    let mut by_strand: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, c) in scene.crossings.iter().enumerate() {
        by_strand.entry(c.over).or_default().push(i);
        if c.under != c.over {
            by_strand.entry(c.under).or_default().push(i);
        }
    }
    let mut out = Vec::new();
    for info in &scene.strands {
        let s = info.index;
        let Some(item) = scene.items.iter().find(|it| it.role == Role::Centreline && it.prov.strand == Some(s)) else {
            continue;
        };
        let subs = subpaths(&item.path);
        let mut events: Vec<Vec<Event>> = subs.iter().map(|_| Vec::new()).collect();
        let index = seg_index(&subs);
        for &ci in by_strand.get(&s).map_or(&[][..], |v| &v[..]) {
            let c = &scene.crossings[ci];
            let mut hits = hits(&index, &subs, c.at, 0.05);
            if hits.is_empty() {
                continue;
            }
            // Cluster passages along each sub-path (a vertex hit shows up in
            // both adjacent segments).
            hits.sort_by(|a, b| (a.sub, a.t).partial_cmp(&(b.sub, b.t)).unwrap_or(core::cmp::Ordering::Equal));
            let mut passes: Vec<Hit> = Vec::new();
            for h in hits {
                match passes.last_mut() {
                    Some(p) if p.sub == h.sub && (h.t - p.t).abs() < 0.5 => {
                        if h.dist < p.dist {
                            *p = h;
                        }
                    }
                    _ => passes.push(h),
                }
            }
            if c.over == c.under {
                // Self-crossing: the passage along the over tangent is over.
                if passes.len() < 2 {
                    continue;
                }
                passes.sort_by(|a, b| a.dist.partial_cmp(&b.dist).unwrap_or(core::cmp::Ordering::Equal));
                passes.truncate(2);
                let along = |h: &Hit| h.tangent.dot(c.over_tangent).abs();
                let over_first = along(&passes[0]) >= along(&passes[1]);
                for (k, p) in passes.iter().enumerate() {
                    let over = (k == 0) == over_first;
                    events[p.sub].push(Event { t: p.t, z: if over { half } else { -half } });
                }
            } else {
                let best = passes
                    .iter()
                    .min_by(|a, b| a.dist.partial_cmp(&b.dist).unwrap_or(core::cmp::Ordering::Equal))
                    .copied();
                if let Some(p) = best {
                    events[p.sub].push(Event { t: p.t, z: if c.over == s { half } else { -half } });
                }
            }
        }
        let mut base = 0.0;
        for (sub, mut ev) in subs.iter().zip(events) {
            ev.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(core::cmp::Ordering::Equal));
            let mut points = Vec::new();
            let z_at = |t: f64| height(&ev, t, sub.len(), sub.closed, profile);
            for k in 0..sub.pts.len() {
                if k > 0 {
                    let (a, b) = (sub.pts[k - 1], sub.pts[k]);
                    let (ta, tb) = (sub.acc[k - 1], sub.acc[k]);
                    let n = libm::ceil((tb - ta) / step) as usize;
                    for j in 1..n {
                        let f = j as f64 / n as f64;
                        let t = ta + f * (tb - ta);
                        points.push(LiftPoint { at: a.lerp(b, f), t_mm: base + t, z_mm: z_at(t) });
                    }
                }
                let t = sub.acc[k];
                points.push(LiftPoint { at: sub.pts[k], t_mm: base + t, z_mm: z_at(t) });
            }
            base += sub.len();
            out.push(LiftedPath { strand: s, closed: sub.closed, points });
        }
    }
    out
}

/// The height at local arc length `t` from the sorted events.
fn height(ev: &[Event], t: f64, len: f64, closed: bool, profile: LiftProfile) -> f64 {
    let Some(first) = ev.first() else { return 0.0 };
    let last = &ev[ev.len() - 1];
    let ramp = |t0: f64, z0: f64, t1: f64, z1: f64, t: f64| {
        if (z1 - z0).abs() < 1e-15 || t1 - t0 <= 1e-12 {
            return z0;
        }
        z0 + (z1 - z0) * profile.blend((t - t0) / (t1 - t0))
    };
    if t <= first.t || t >= last.t {
        if !closed || ev.len() < 2 || len <= 0.0 {
            return if t <= first.t { first.z } else { last.z };
        }
        // Wrap: from the last event round the closure to the first.
        let t1 = first.t + len;
        let tt = if t <= first.t { t + len } else { t };
        return ramp(last.t, last.z, t1, first.z, tt);
    }
    let k = ev.partition_point(|e| e.t <= t);
    let (a, b) = (&ev[k - 1], &ev[k]);
    ramp(a.t, a.z, b.t, b.z, t)
}

/// Splits a path into flattened sub-paths with arc lengths.
fn subpaths(path: &BezPath) -> Vec<Sub> {
    let mut out = Vec::new();
    let mut cur = BezPath::new();
    let mut flush = |cur: &mut BezPath| {
        if cur.elements().len() > 1 {
            let closed = matches!(cur.elements().last(), Some(PathEl::ClosePath));
            let mut pts = flatten(cur, FLATTEN_MM);
            pts.dedup_by(|a, b| a.distance(*b) < 1e-9);
            let closed = closed || (pts.len() > 2 && pts[0].distance(pts[pts.len() - 1]) < 1e-6);
            if closed && pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) >= 1e-9 {
                pts.push(pts[0]);
            }
            let mut acc = Vec::with_capacity(pts.len());
            let mut s = 0.0;
            for k in 0..pts.len() {
                if k > 0 {
                    s += pts[k - 1].distance(pts[k]);
                }
                acc.push(s);
            }
            if pts.len() >= 2 {
                out.push(Sub { pts, acc, closed });
            }
        }
        *cur = BezPath::new();
    };
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) {
            flush(&mut cur);
        }
        cur.push(*el);
    }
    flush(&mut cur);
    out
}

/// A Centreline passage near a point.
#[derive(Clone, Copy, Debug)]
struct Hit {
    sub: usize,
    t: f64,
    dist: f64,
    tangent: Vec2,
}

/// The segments `(sub-path, end index)` of a Strand's sub-paths on 2 mm cells,
/// each listed in every cell it covers.
fn seg_index(subs: &[Sub]) -> CellGrid<(u32, u32)> {
    let mut index = CellGrid::with_cell(2.0);
    for (si, s) in subs.iter().enumerate() {
        for k in 1..s.pts.len() {
            index.insert_segment(s.pts[k - 1], s.pts[k], (si as u32, k as u32));
        }
    }
    index
}

/// Segments passing within `eps` of `p`, in the index's visiting order (a
/// segment once, however many cells list it).
fn hits(index: &CellGrid<(u32, u32)>, subs: &[Sub], p: Point, eps: f64) -> Vec<Hit> {
    let mut out = Vec::new();
    let mut seen: Vec<(u32, u32)> = Vec::new();
    index.within(p, eps, |(si, k)| {
        if seen.contains(&(si, k)) {
            return;
        }
        seen.push((si, k));
        let s = &subs[si as usize];
        let (a, b) = (s.pts[k as usize - 1], s.pts[k as usize]);
        let d = b - a;
        let l2 = d.hypot2();
        let f = if l2 > 0.0 { ((p - a).dot(d) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let q = a.lerp(b, f);
        let dist = q.distance(p);
        if dist <= eps {
            let t = s.acc[k as usize - 1] + f * (s.acc[k as usize] - s.acc[k as usize - 1]);
            let tangent = if l2 > 0.0 { d / libm::sqrt(l2) } else { Vec2::ZERO };
            out.push(Hit { sub: si as usize, t, dist, tangent });
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glassner_blend_values() {
        let g = LiftProfile::default();
        assert_eq!(g.blend(0.0), 0.0);
        assert_eq!(g.blend(1.0), 1.0);
        assert!((g.blend(0.5) - 0.5).abs() < 1e-15);
        // x = 0.25: (2x)^3.5 / 2 = 0.5^4.5 = 0.0441942 → s = 0.0057150.
        let u: f64 = libm::pow(0.5, 4.5);
        assert!((g.blend(0.25) - (3.0 * u * u - 2.0 * u * u * u)).abs() < 1e-15);
        assert!((g.blend(0.25) - 0.005_686_74).abs() < 1e-6, "{}", g.blend(0.25));
        for x in [0.1, 0.2, 0.3, 0.4, 0.45] {
            assert!((g.blend(1.0 - x) - (1.0 - g.blend(x))).abs() < 1e-15);
        }
        assert_eq!(LiftProfile::Linear.blend(0.3), 0.3);
    }
}
