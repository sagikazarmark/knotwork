//! Animation: reveal and travel frames as
//! DisplayLists, encoded as GIF (one global NeuQuant palette from the last
//! frame) or APNG (the `png` crate's animation chunks). Feature `anim`.
//!
//! A frame is the DisplayList of a *frame Scene*: the Scene with each
//! Strand's Centreline cut to what has been drawn so far, and the Painted
//! over redraws (`OverSegment`) of Crossings included —
//! [`RevealOrder::ByStrand`] includes a Crossing's redraw once its over
//! Strand has passed the Crossing's second midpoint; [`RevealOrder::ByCrossing`]
//! grows every Strand around each Crossing in turn and redraws the central
//! part of the OverSegment that has grown, so the over/under is right while
//! the weave appears. True-geometry Scenes reveal whole pieces. The frame at
//! `t = 1` is the Scene itself, so the last frame equals the static render.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, PathEl, Point, Rect, Vec2};
use knotwork_geom::{CellGrid, Layer, Rgba, Role, Scene, Style};

use crate::types::{DisplayItem, DisplayList, LineCap, RasterOptions, ResolvedPaint, SvgOptions, View};
use crate::{Error, display_list, list_to_image, tone};

/// What moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    /// The knot is drawn progressively.
    Reveal,
    /// The whole knot with a marker running along every Strand.
    Travel {
        /// Marker length, mm.
        marker_mm: f64,
    },
}

/// The order of a reveal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RevealOrder {
    /// One Strand after another, each in proportion to its length.
    #[default]
    ByStrand,
    /// Crossing after Crossing (along the first Strand's travel, then the
    /// others'), every Strand growing around each.
    ByCrossing,
}

/// An animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationSpec {
    /// Reveal or travel.
    pub kind: Anim,
    /// Reveal order.
    pub order: RevealOrder,
    /// Length of the motion, s (default 4).
    pub duration_s: f64,
    /// Nominal frames per second (default 24; GIF delays are whole
    /// centiseconds, so 24 fps plays at 25).
    pub fps: u8,
    /// Loop forever (else play once).
    pub loop_: bool,
    /// The final frame repeated for this long, s (default 1).
    pub hold_last_s: f64,
}

impl Default for AnimationSpec {
    fn default() -> Self {
        AnimationSpec {
            kind: Anim::Reveal,
            order: RevealOrder::ByStrand,
            duration_s: 4.0,
            fps: 24,
            loop_: true,
            hold_last_s: 1.0,
        }
    }
}

impl AnimationSpec {
    /// Motion frames `ceil(duration · fps)` (at least 1) and hold frames
    /// `round(hold · fps)`.
    pub fn frame_counts(&self) -> (usize, usize) {
        let fps = f64::from(self.fps.max(1));
        let d = if self.duration_s.is_finite() { self.duration_s.max(0.0) } else { 0.0 };
        let h = if self.hold_last_s.is_finite() { self.hold_last_s.max(0.0) } else { 0.0 };
        ((libm::ceil(d * fps - 1e-9) as usize).max(1), libm::round(h * fps) as usize)
    }

    /// The timeline position of frame `i` in `[0, 1]`: `i / (n − 1)` over the
    /// motion (a reveal starts empty and ends complete; a travel loops, so
    /// `i / n`), 1 while holding.
    pub fn time(&self, i: usize) -> f64 {
        let (n, _) = self.frame_counts();
        if i >= n {
            return if matches!(self.kind, Anim::Travel { .. }) { 0.0 } else { 1.0 };
        }
        match self.kind {
            Anim::Reveal if n > 1 => i as f64 / (n - 1) as f64,
            Anim::Reveal => 1.0,
            Anim::Travel { .. } => i as f64 / n as f64,
        }
    }
}

/// A Strand's Centreline flattened, with arc length at every vertex.
struct Track {
    /// Points per sub-path.
    subs: Vec<Vec<Point>>,
    /// Arc length at each point (continuing across sub-paths).
    acc: Vec<Vec<f64>>,
    len: f64,
    /// The segments `(sub-path, end index)` on a grid, for [`Track::locate`].
    grid: CellGrid<(u32, u32)>,
}

impl Track {
    fn new(path: &BezPath) -> Track {
        let mut subs: Vec<Vec<Point>> = Vec::new();
        let mut start = Point::ZERO;
        knotwork_geom::kurbo::flatten(path.iter(), 0.01, |el| match el {
            PathEl::MoveTo(p) => {
                start = p;
                subs.push(alloc::vec![p]);
            }
            PathEl::LineTo(p) => {
                if let Some(s) = subs.last_mut() {
                    s.push(p);
                }
            }
            PathEl::ClosePath => {
                if let Some(s) = subs.last_mut() {
                    s.push(start);
                }
            }
            _ => {}
        });
        let mut acc = Vec::with_capacity(subs.len());
        let mut total = 0.0;
        for s in &subs {
            let mut a = Vec::with_capacity(s.len());
            for (i, p) in s.iter().enumerate() {
                if i > 0 {
                    total += (*p - s[i - 1]).hypot();
                }
                a.push(total);
            }
            acc.push(a);
        }
        let (mut bounds, mut n) = (None::<Rect>, 0usize);
        for s in &subs {
            n += s.len().saturating_sub(1);
            for p in s {
                bounds = Some(bounds.map_or(Rect::from_points(*p, *p), |b| b.union_pt(*p)));
            }
        }
        let mut grid = CellGrid::sized(bounds, n);
        for (si, s) in subs.iter().enumerate() {
            for i in 1..s.len() {
                grid.insert_segment(s[i - 1], s[i], (si as u32, i as u32));
            }
        }
        Track { subs, acc, len: total, grid }
    }

    /// The polyline over arc lengths `[a, b]` (clamped; sub-path breaks kept).
    fn range(&self, a: f64, b: f64) -> BezPath {
        let mut out = BezPath::new();
        if b <= a {
            return out;
        }
        for (s, acc) in self.subs.iter().zip(&self.acc) {
            let mut open = false;
            for i in 1..s.len() {
                let (a0, a1) = (acc[i - 1], acc[i]);
                if a1 <= a || a0 >= b || a1 <= a0 {
                    continue;
                }
                let at = |x: f64| s[i - 1].lerp(s[i], ((x - a0) / (a1 - a0)).clamp(0.0, 1.0));
                if !open {
                    out.move_to(at(a.max(a0)));
                    open = true;
                }
                out.line_to(at(b.min(a1)));
            }
        }
        out
    }

    /// Arc length of the point nearest `p` whose direction agrees with `dir`
    /// (`|cos| ≥ 0.3`; any direction when `dir` is zero), and its distance.
    /// The first segment in path order among equally near ones.
    fn locate(&self, p: Point, dir: Vec2) -> Option<(f64, f64)> {
        let mut best: Option<(f64, (u32, u32), f64)> = None;
        self.grid.search(p, |id @ (si, i)| {
            let (s, acc) = (&self.subs[si as usize], &self.acc[si as usize]);
            let i = i as usize;
            let (q0, q1) = (s[i - 1], s[i]);
            let d = q1 - q0;
            let l2 = d.hypot2();
            if l2 <= 1e-18 {
                return None;
            }
            if dir != Vec2::ZERO && (d.dot(dir) / (l2.sqrt() * dir.hypot())).abs() < 0.3 {
                return None;
            }
            let t = ((p - q0).dot(d) / l2).clamp(0.0, 1.0);
            let dist = (q0 + d * t - p).hypot();
            let better = match best {
                None => true,
                Some((bd, bid, _)) => match dist.total_cmp(&bd) {
                    core::cmp::Ordering::Less => true,
                    core::cmp::Ordering::Equal => id < bid,
                    core::cmp::Ordering::Greater => false,
                },
            };
            if better {
                best = Some((dist, id, acc[i - 1] + t * (acc[i] - acc[i - 1])));
            }
            Some(dist)
        });
        best.map(|(dist, _, arc)| (arc, dist))
    }

    /// `locate` by scanning every segment (the reference the grid must match).
    #[cfg(test)]
    fn locate_scanning(&self, p: Point, dir: Vec2) -> Option<(f64, f64)> {
        let mut best: Option<(f64, f64)> = None;
        for (s, acc) in self.subs.iter().zip(&self.acc) {
            for i in 1..s.len() {
                let (q0, q1) = (s[i - 1], s[i]);
                let d = q1 - q0;
                let l2 = d.hypot2();
                if l2 <= 1e-18 {
                    continue;
                }
                if dir != Vec2::ZERO && (d.dot(dir) / (l2.sqrt() * dir.hypot())).abs() < 0.3 {
                    continue;
                }
                let t = ((p - q0).dot(d) / l2).clamp(0.0, 1.0);
                let dist = (q0 + d * t - p).hypot();
                if best.is_none_or(|(_, bd)| dist < bd) {
                    best = Some((acc[i - 1] + t * (acc[i] - acc[i - 1]), dist));
                }
            }
        }
        best
    }
}

/// The precomputed tracks and positions an animation cuts by.
struct Plan {
    tracks: Vec<Option<Track>>,
    /// Centreline item per Strand.
    centre: Vec<Option<usize>>,
    /// Per OverSegment item: (over strand, arc at its start, arc at its end).
    over: BTreeMap<usize, (usize, f64, f64)>,
    /// Per piece item of a True Scene: (strand, arc reached at its far end).
    pieces: BTreeMap<usize, (usize, f64)>,
    /// Strand start times and spans on the timeline (ByStrand).
    spans: Vec<(f64, f64)>,
    /// ByCrossing: per Crossing in reveal order, per involved Strand
    /// (strand, arc, left, right) and the OverSegment item.
    windows: Vec<(Vec<(usize, f64, f64, f64)>, Option<usize>)>,
    /// Per Strand, the arcs where it passes under, with the gap half-length.
    unders: Vec<Vec<(f64, f64)>>,
}

fn ends(p: &BezPath) -> Option<(Point, Point)> {
    let mut first = None;
    let mut last = None;
    for el in p.elements() {
        let q = match el {
            PathEl::MoveTo(q) | PathEl::LineTo(q) => *q,
            PathEl::QuadTo(_, q) => *q,
            PathEl::CurveTo(_, _, q) => *q,
            PathEl::ClosePath => continue,
        };
        first.get_or_insert(q);
        last = Some(q);
    }
    Some((first?, last?))
}

impl Plan {
    fn new(scene: &Scene, order: RevealOrder) -> Plan {
        let ns = scene.strands.len();
        let mut centre = alloc::vec![None; ns];
        for (i, it) in scene.items.iter().enumerate() {
            if it.role == Role::Centreline
                && let Some(s) = it.prov.strand.map(|s| s as usize).filter(|s| *s < ns)
                && centre[s].is_none()
            {
                centre[s] = Some(i);
            }
        }
        let tracks: Vec<Option<Track>> = centre.iter().map(|c| c.map(|i| Track::new(&scene.items[i].path))).collect();
        let total: f64 = tracks.iter().flatten().map(|t| t.len).sum();
        let mut spans = Vec::with_capacity(ns);
        let mut t0 = 0.0;
        for t in &tracks {
            let span = match t {
                Some(t) if total > 0.0 => t.len / total,
                _ => 0.0,
            };
            spans.push((t0, span));
            t0 += span;
        }
        let mut over = BTreeMap::new();
        let mut pieces = BTreeMap::new();
        for (i, it) in scene.items.iter().enumerate() {
            let Some(s) = it.prov.strand.map(|s| s as usize).filter(|s| *s < ns) else { continue };
            let Some(Some(track)) = tracks.get(s) else { continue };
            let Some((a, b)) = ends(&it.path) else { continue };
            match it.role {
                Role::OverSegment => {
                    let (sa, sb) = (
                        track.locate(a, Vec2::ZERO).map_or(0.0, |x| x.0),
                        track.locate(b, Vec2::ZERO).map_or(track.len, |x| x.0),
                    );
                    over.insert(i, (s, sa, sb));
                }
                Role::RibbonBody | Role::RibbonEdge | Role::UnderPiece | Role::UnderHidden | Role::UnderHiddenBody => {
                    let reach =
                        [a, b].iter().filter_map(|p| track.locate(*p, Vec2::ZERO)).map(|x| x.0).fold(0.0f64, f64::max);
                    pieces.insert(i, (s, reach));
                }
                _ => {}
            }
        }
        // Where every Crossing lies on its Strands.
        let mut on: Vec<Vec<(f64, usize)>> = alloc::vec![Vec::new(); ns];
        let mut unders: Vec<Vec<(f64, f64)>> = alloc::vec![Vec::new(); ns];
        let mut at: Vec<Vec<(usize, f64)>> = Vec::with_capacity(scene.crossings.len());
        for (ci, c) in scene.crossings.iter().enumerate() {
            let mut here = Vec::new();
            let (o, u) = (c.over as usize, c.under as usize);
            let normal = Vec2::new(-c.over_tangent.y, c.over_tangent.x);
            if let Some(Some(t)) = tracks.get(o)
                && let Some((a, _)) = t.locate(c.at, c.over_tangent)
            {
                here.push((o, a));
                on[o].push((a, ci));
            }
            let udir = if o == u { normal } else { Vec2::ZERO };
            if let Some(Some(t)) = tracks.get(u)
                && let Some((a, _)) = t.locate(c.at, udir)
            {
                here.push((u, a));
                on[u].push((a, ci));
                let w =
                    if c.over_width_mm.is_finite() && c.over_width_mm > 0.0 { c.over_width_mm } else { scene.width_mm };
                let o_mm: f64 = scene.outline_mm.iter().sum();
                unders[u].push((a, 0.5 * w + o_mm + scene.gap_mm));
            }
            at.push(here);
        }
        for v in &mut on {
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        let mut windows = Vec::new();
        if order == RevealOrder::ByCrossing {
            let over_item: BTreeMap<u32, usize> = scene
                .items
                .iter()
                .enumerate()
                .filter(|(_, it)| it.role == Role::OverSegment)
                .filter_map(|(i, it)| it.prov.crossing.map(|c| (c, i)))
                .collect();
            // Half the distance to the neighbouring Crossings along the Strand.
            let side = |s: usize, a: f64| -> (f64, f64) {
                let v = &on[s];
                let len = tracks[s].as_ref().map_or(0.0, |t| t.len);
                let closed = scene.strands.get(s).is_some_and(|x| x.closed);
                let k = v.iter().position(|(x, _)| (*x - a).abs() < 1e-9).unwrap_or(0);
                let prev = if k > 0 {
                    Some(v[k - 1].0)
                } else if closed && v.len() > 1 {
                    Some(v[v.len() - 1].0 - len)
                } else {
                    None
                };
                let next = if k + 1 < v.len() {
                    Some(v[k + 1].0)
                } else if closed && v.len() > 1 {
                    Some(v[0].0 + len)
                } else {
                    None
                };
                let left = prev.map_or(a + if closed { 0.5 * len } else { 0.0 }, |p| 0.5 * (a - p));
                let right = next.map_or(if closed { 0.5 * len } else { len - a }, |n| 0.5 * (n - a));
                (left.max(0.0), right.max(0.0))
            };
            let mut seen = alloc::vec![false; scene.crossings.len()];
            for s in 0..ns {
                for &(_, ci) in &on[s] {
                    if core::mem::replace(&mut seen[ci], true) {
                        continue;
                    }
                    let w: Vec<(usize, f64, f64, f64)> = at[ci]
                        .iter()
                        .map(|&(st, a)| {
                            let (l, r) = side(st, a);
                            (st, a, l, r)
                        })
                        .collect();
                    windows.push((w, over_item.get(&(ci as u32)).copied()));
                }
            }
        }
        Plan { tracks, centre, over, pieces, spans, windows, unders }
    }

    /// Revealed arc length of Strand `s` at `t` (ByStrand).
    fn reach(&self, s: usize, t: f64) -> f64 {
        let (t0, dt) = self.spans[s];
        let len = self.tracks[s].as_ref().map_or(0.0, |x| x.len);
        if dt <= 0.0 {
            return if t >= 1.0 { len } else { 0.0 };
        }
        len * ((t - t0) / dt).clamp(0.0, 1.0)
    }
}

/// The frame Scene of a reveal at `t ∈ [0, 1]`; `None` when nothing is drawn yet.
fn reveal_scene(scene: &Scene, plan: &Plan, order: RevealOrder, t: f64) -> Option<Scene> {
    if t >= 1.0 {
        return Some(scene.clone());
    }
    let mut out = scene.clone();
    let mut items = Vec::with_capacity(scene.items.len());
    match order {
        RevealOrder::ByStrand => {
            for (i, it) in scene.items.iter().enumerate() {
                let s = it.prov.strand.map(|s| s as usize);
                match it.role {
                    Role::Centreline => {
                        let Some(s) = s.filter(|s| plan.centre[*s] == Some(i)) else { continue };
                        let Some(track) = &plan.tracks[s] else { continue };
                        let r = plan.reach(s, t);
                        if r >= track.len {
                            items.push(it.clone());
                        } else if r > 0.0 {
                            let mut c = it.clone();
                            c.path = track.range(0.0, r);
                            items.push(c);
                        }
                    }
                    Role::OverSegment => {
                        if let Some(&(s, a, b)) = plan.over.get(&i)
                            && plan.reach(s, t) >= a.max(b) - 1e-9
                        {
                            items.push(it.clone());
                        }
                    }
                    Role::RibbonBody
                    | Role::RibbonEdge
                    | Role::UnderPiece
                    | Role::UnderHidden
                    | Role::UnderHiddenBody => {
                        if let Some(&(s, reach)) = plan.pieces.get(&i)
                            && plan.reach(s, t) >= reach - 1e-9
                        {
                            items.push(it.clone());
                        }
                    }
                    Role::Glyph | Role::GlyphEdge => {
                        if s.is_some_and(|s| plan.tracks[s].as_ref().is_some_and(|tr| plan.reach(s, t) >= tr.len)) {
                            items.push(it.clone());
                        }
                    }
                    Role::RegionFill => {}
                    _ => items.push(it.clone()),
                }
            }
        }
        RevealOrder::ByCrossing => {
            let n = plan.windows.len().max(1);
            let x = t * n as f64;
            // Per Strand, the arc windows drawn so far; per OverSegment its fraction.
            let mut spans: Vec<Vec<(f64, f64)>> = alloc::vec![Vec::new(); plan.tracks.len()];
            let mut over_frac: BTreeMap<usize, f64> = BTreeMap::new();
            for (k, (w, ov)) in plan.windows.iter().enumerate() {
                let f = (x - k as f64).clamp(0.0, 1.0);
                if f <= 0.0 {
                    break;
                }
                for &(s, a, l, r) in w {
                    spans[s].push((a - f * l, a + f * r));
                }
                if let Some(o) = ov {
                    over_frac.insert(*o, f);
                }
            }
            for (i, it) in scene.items.iter().enumerate() {
                match it.role {
                    Role::Centreline => {
                        let Some(s) = it.prov.strand.map(|s| s as usize).filter(|s| plan.centre[*s] == Some(i)) else {
                            continue;
                        };
                        let Some(track) = &plan.tracks[s] else { continue };
                        let mut p = BezPath::new();
                        let len = track.len;
                        for &(a, b) in &spans[s] {
                            // Windows may wrap round a closed Strand's start.
                            for (a, b) in [(a, b), (a + len, b + len), (a - len, b - len)] {
                                let q = track.range(a.max(0.0), b.min(len));
                                p.extend(q.iter());
                            }
                        }
                        if p.elements().len() > 1 {
                            let mut c = it.clone();
                            c.path = p;
                            items.push(c);
                        }
                    }
                    Role::OverSegment => {
                        let Some(&f) = over_frac.get(&i) else { continue };
                        if f >= 1.0 {
                            items.push(it.clone());
                        } else {
                            let tr = Track::new(&it.path);
                            let mut c = it.clone();
                            c.path = tr.range(0.5 * (1.0 - f) * tr.len, 0.5 * (1.0 + f) * tr.len);
                            if c.path.elements().len() > 1 {
                                items.push(c);
                            }
                        }
                    }
                    Role::RibbonBody
                    | Role::RibbonEdge
                    | Role::UnderPiece
                    | Role::UnderHidden
                    | Role::UnderHiddenBody
                    | Role::Glyph
                    | Role::GlyphEdge
                    | Role::RegionFill => {}
                    _ => items.push(it.clone()),
                }
            }
        }
    }
    if items.is_empty() {
        return None;
    }
    out.items = items;
    Some(out)
}

/// The frames of an animation: `ceil(duration · fps)`
/// motion frames then the hold, one DisplayList per `next()`. Reveal frame 0
/// is empty (background only) and the last motion frame is the static
/// drawing of `scene`.
pub fn frames<'a>(
    scene: &'a Scene,
    view: &'a View,
    style: &'a Style,
    opts: &'a SvgOptions,
    spec: &'a AnimationSpec,
) -> impl Iterator<Item = Result<DisplayList, Error>> + 'a {
    let (n, hold) = spec.frame_counts();
    let mut plan: Option<Plan> = None;
    let mut full: Option<Result<DisplayList, Error>> = None;
    (0..n + hold).map(move |i| {
        if scene.detail != knotwork_geom::ScreenDetail::Full {
            return Err(Error::NeedsFullScene);
        }
        let plan = plan.get_or_insert_with(|| Plan::new(scene, spec.order));
        let full = full.get_or_insert_with(|| display_list(scene, view, style, opts)).clone()?;
        let t = spec.time(i);
        match spec.kind {
            Anim::Reveal => match reveal_scene(scene, plan, spec.order, t) {
                Some(s) if t >= 1.0 => {
                    let _ = s;
                    Ok(full)
                }
                Some(s) => display_list(&s, view, style, opts),
                None => {
                    let mut l = full;
                    l.items.clear();
                    l.groups.clear();
                    l.hits.clear();
                    Ok(l)
                }
            },
            Anim::Travel { marker_mm } => {
                let mut l = full;
                add_markers(&mut l, scene, plan, t, marker_mm);
                Ok(l)
            }
        }
    })
}

/// A marker on every Strand at `t` of its length, hidden in under-gaps.
fn add_markers(list: &mut DisplayList, scene: &Scene, plan: &Plan, t: f64, marker_mm: f64) {
    let m = if marker_mm.is_finite() && marker_mm > 0.0 { marker_mm } else { 2.0 * scene.width_mm };
    let w = 0.6 * scene.width_mm.max(0.1);
    // On top of everything, cut where the Strand passes under (the gaps).
    let (pos, group, z): (usize, Option<String>, u32) =
        (list.items.len(), None, list.items.last().map_or(0, |i| i.z + 1));
    let mut markers = Vec::new();
    for (s, track) in plan.tracks.iter().enumerate() {
        let Some(track) = track else { continue };
        if track.len <= 0.0 {
            continue;
        }
        let at = t * track.len;
        let mut visible = alloc::vec![((at - 0.5 * m).max(0.0), (at + 0.5 * m).min(track.len))];
        for &(a, half) in &plan.unders[s] {
            visible = visible
                .into_iter()
                .flat_map(|(x0, x1)| [(x0, x1.min(a - half)), (x0.max(a + half), x1)])
                .filter(|(x0, x1)| x1 - x0 > 1e-6)
                .collect();
        }
        let mut p = BezPath::new();
        for (x0, x1) in visible {
            p.extend(track.range(x0, x1).iter());
        }
        if p.elements().len() < 2 {
            continue;
        }
        let colour = list.strands.get(s).map_or(Rgba::WHITE, |x| tone(x.colour, 0.85));
        let mut d = String::new();
        knotwork_geom::write_path_data(&mut d, &p, list.offset, 3);
        let bbox = knotwork_geom::kurbo::Shape::bounding_box(&p) + list.offset;
        markers.push(DisplayItem {
            id: Some(format!("marker-{s}")),
            role: Role::Mark,
            layer: Layer::Strands,
            z,
            group: group.clone(),
            path: crate::DisplayPath::from(d).into(),
            bbox: bbox.inflate(0.5 * w, 0.5 * w),
            paint: ResolvedPaint::stroke(colour, w, LineCap::Round),
            hit: None,
        });
    }
    list.items.splice(pos..pos, markers);
}

/// The pixels of one frame on an opaque background (the list's, else white).
fn pixels(list: &DisplayList, opts: &SvgOptions, raster: &RasterOptions) -> Result<crate::RgbaImage, Error> {
    let bg = raster.background.or(list.background).filter(|c| c.is_opaque()).unwrap_or(Rgba::WHITE);
    let r = RasterOptions { background: Some(bg), ..*raster };
    let mut img = list_to_image(list, opts, &r)?;
    // Flatten any remaining translucency onto the background.
    for p in img.data.chunks_mut(4) {
        p[3] = 255;
    }
    Ok(img)
}

fn gif_err(e: gif::EncodingError) -> Error {
    Error::Encode(e.to_string())
}

/// GIF delay of one frame, centiseconds: `round(100 / fps)`.
pub fn gif_delay_cs(fps: u8) -> u16 {
    libm::round(100.0 / f64::from(fps.max(1))).clamp(1.0, 65_535.0) as u16
}

/// Encodes frames as an animated GIF: one global palette of 256
/// colours computed by NeuQuant (sample factor 10) from the *last* frame,
/// every frame a full frame indexed into it, disposal Keep, delay
/// [`gif_delay_cs`], looping when `spec.loop_`. Deterministic.
pub fn to_gif(
    frames: impl Iterator<Item = DisplayList>,
    opts: &SvgOptions,
    raster: &RasterOptions,
    spec: &AnimationSpec,
) -> Result<Vec<u8>, Error> {
    let lists: Vec<DisplayList> = frames.collect();
    let Some(last) = lists.last() else { return Err(Error::EmptyScene) };
    let last_px = pixels(last, opts, raster)?;
    let (w, h) = (last_px.width, last_px.height);
    if w > u32::from(u16::MAX) || h > u32::from(u16::MAX) {
        return Err(Error::RasterTooLarge { w, h, max: u32::from(u16::MAX) });
    }
    let nq = color_quant::NeuQuant::new(10, 256, &last_px.data);
    let palette = nq.color_map_rgb();
    let mut out = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut out, w as u16, h as u16, &palette).map_err(gif_err)?;
        enc.set_repeat(if spec.loop_ { gif::Repeat::Infinite } else { gif::Repeat::Finite(0) }).map_err(gif_err)?;
        let delay = gif_delay_cs(spec.fps);
        let n = lists.len();
        for (k, l) in lists.iter().enumerate() {
            let img = if k + 1 == n { last_px.clone() } else { pixels(l, opts, raster)? };
            if (img.width, img.height) != (w, h) {
                return Err(Error::Encode("frames differ in size".to_string()));
            }
            let idx: Vec<u8> = img.data.chunks(4).map(|p| nq.index_of(p) as u8).collect();
            let mut f = gif::Frame::from_indexed_pixels(w as u16, h as u16, idx, None);
            f.delay = delay;
            f.dispose = gif::DisposalMethod::Keep;
            enc.write_frame(&f).map_err(gif_err)?;
        }
    }
    Ok(out)
}

/// Encodes frames as an APNG: `acTL` with the frame count and
/// `num_plays` 0 (loop) or 1, every frame full size, 8-bit RGBA, delay
/// `1/fps` s, no blending, `pHYs` from the dpi. Deterministic.
pub fn to_apng(
    frames: impl Iterator<Item = DisplayList>,
    opts: &SvgOptions,
    raster: &RasterOptions,
    spec: &AnimationSpec,
) -> Result<Vec<u8>, Error> {
    let lists: Vec<DisplayList> = frames.collect();
    let Some(first) = lists.first() else { return Err(Error::EmptyScene) };
    let (w, h) = crate::png_size(first.size, raster.dpi);
    let err = |e: png::EncodingError| Error::Encode(e.to_string());
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let ppm = libm::round(raster.dpi / 0.0254).clamp(1.0, f64::from(u32::MAX)) as u32;
        enc.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm, yppu: ppm, unit: png::Unit::Meter }));
        enc.set_animated(lists.len() as u32, if spec.loop_ { 0 } else { 1 }).map_err(err)?;
        enc.set_frame_delay(1, u16::from(spec.fps.max(1))).map_err(err)?;
        enc.set_blend_op(png::BlendOp::Source).map_err(err)?;
        enc.set_dispose_op(png::DisposeOp::None).map_err(err)?;
        let mut wr = enc.write_header().map_err(err)?;
        for l in &lists {
            let img = pixels(l, opts, raster)?;
            if (img.width, img.height) != (w, h) {
                return Err(Error::Encode("frames differ in size".to_string()));
            }
            wr.write_image_data(&img.data).map_err(err)?;
        }
        wr.finish().map_err(err)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(s: &mut u64) -> f64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s % 10_000) as f64 / 100.0
    }

    #[test]
    fn locate_on_the_grid_is_the_scan() {
        for seed in 1..16u64 {
            let mut s = seed | 1;
            let mut path = BezPath::new();
            // Several sub-paths of curves and lines, one long straight run
            // (listed as `long`), one closed, and a zero-length segment.
            for k in 0..4 {
                let mut q = || Point::new(rng(&mut s), rng(&mut s));
                let (a, b, c, d) = (q(), q(), q(), q());
                path.move_to(a);
                path.curve_to(b, c, d);
                path.line_to(d);
                path.line_to(Point::new(d.x + 60.0, d.y - 60.0));
                path.quad_to(a, b);
                if k % 2 == 0 {
                    path.close_path();
                }
            }
            let track = Track::new(&path);
            let mut probes: Vec<Point> = (0..200).map(|_| Point::new(rng(&mut s), rng(&mut s))).collect();
            // Points on the track itself, where ties between neighbours occur.
            probes.extend(track.subs.iter().flatten().copied().step_by(7));
            probes.push(Point::new(-50.0, -50.0));
            probes.push(Point::new(500.0, 20.0));
            for p in probes {
                for dir in [Vec2::ZERO, Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(1.0, -1.0)] {
                    assert_eq!(track.locate(p, dir), track.locate_scanning(p, dir), "seed {seed}, {p:?}, {dir:?}");
                }
            }
        }
        // An empty track.
        let t = Track::new(&BezPath::new());
        assert_eq!(t.locate(Point::ZERO, Vec2::ZERO), None);
    }
}
