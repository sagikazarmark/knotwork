//! Ribbon edges. The centreline is sampled with tangents and offset
//! by ±w/2 as a polyline — mitred outer joins at cusps (bevelled beyond the
//! `3·h` limit), folded inner loops culled — which decides the topology: where
//! joins and culls are and where an edge leaves an over Ribbon's halo. The
//! emitted geometry is then rebuilt from it as curves: every run of plain
//! offset vertices becomes the exact offset of the centreline over that arc
//! length (lines stay lines, cubics are offset by `kurbo` within 1 µm), joined
//! by straight lines through the join and cull points.

use alloc::sync::Arc;
use alloc::vec::Vec;

use kurbo::{BezPath, CubicBez, ParamCurve, PathEl, PathSeg, Point, Vec2};

use crate::geo::{hyp, left, seg_intersect, unit};
use crate::path::{Pos, SegPath};
use crate::width::WidthTrack;

/// Accuracy of offset curves (mm).
pub(crate) const OFFSET_TOL: f64 = 1e-3;

/// Sample spacing of variable-width offsets (mm).
const VAR_STEP: f64 = 0.2;

/// The half-width of a Ribbon: constant, or half a [`WidthTrack`] (shifted by
/// `shift` in arc length) plus `base`.
#[derive(Clone, Debug)]
pub(crate) struct HalfWidth {
    base: f64,
    track: Option<Arc<WidthTrack>>,
    shift: f64,
}

impl HalfWidth {
    pub(crate) fn constant(h: f64) -> HalfWidth {
        HalfWidth { base: h, track: None, shift: 0.0 }
    }

    /// Half the track's Width at `s + shift`, plus `extra`.
    pub(crate) fn track(t: Arc<WidthTrack>, shift: f64, extra: f64) -> HalfWidth {
        HalfWidth { base: extra, track: Some(t), shift }
    }

    /// The half-width at arc length `s`.
    pub(crate) fn at(&self, s: f64) -> f64 {
        match &self.track {
            None => self.base,
            Some(t) => 0.5 * t.at(s + self.shift) + self.base,
        }
    }

    /// The largest half-width.
    pub(crate) fn max(&self) -> f64 {
        match &self.track {
            None => self.base,
            Some(t) => 0.5 * t.max_mm() + self.base,
        }
    }

    pub(crate) fn is_const(&self) -> bool {
        self.track.is_none()
    }
}

/// A signed offset: `sign` (+1 = visual left of travel) times a half-width.
#[derive(Clone, Debug)]
pub(crate) struct Off {
    pub sign: f64,
    pub hw: HalfWidth,
}

impl Off {
    pub(crate) fn at(&self, s: f64) -> f64 {
        self.sign * self.hw.at(s)
    }
}

/// The centreline as a polyline with incoming/outgoing tangents per vertex.
struct Samples {
    p: Vec<Point>,
    s: Vec<f64>,
    pos: Vec<Pos>,
    tin: Vec<Vec2>,
    tout: Vec<Vec2>,
}

fn subdivisions(seg: &PathSeg, h: f64, tol: f64) -> usize {
    match seg {
        PathSeg::Line(_) => 1,
        _ => {
            let c = match *seg {
                PathSeg::Cubic(c) => c,
                PathSeg::Quad(q) => q.raise(),
                PathSeg::Line(_) => unreachable!(),
            };
            let dd1 = hyp(c.p0.to_vec2() - c.p1.to_vec2() * 2.0 + c.p2.to_vec2());
            let dd2 = hyp(c.p1.to_vec2() - c.p2.to_vec2() * 2.0 + c.p3.to_vec2());
            let m = 6.0 * dd1.max(dd2);
            let n1 = libm::ceil(libm::sqrt(m / (8.0 * tol)));
            let turn = |a: Vec2, b: Vec2| {
                if hyp(a) < 1e-12 || hyp(b) < 1e-12 { 0.0 } else { libm::acos(unit(a).dot(unit(b)).clamp(-1.0, 1.0)) }
            };
            let theta = turn(c.p1 - c.p0, c.p2 - c.p1) + turn(c.p2 - c.p1, c.p3 - c.p2);
            let n2 = if h > 0.0 { libm::ceil(theta / libm::sqrt(8.0 * tol / h)) } else { 0.0 };
            (n1.max(n2).max(1.0) as usize).min(200)
        }
    }
}

fn sample(path: &SegPath, h: f64, tol: f64, step: f64) -> Samples {
    let mut out = Samples { p: Vec::new(), s: Vec::new(), pos: Vec::new(), tin: Vec::new(), tout: Vec::new() };
    sample_range(path, h, tol, step, &mut out, 0..path.n());
    out
}

fn sample_range(path: &SegPath, h: f64, tol: f64, step: f64, out: &mut Samples, range: core::ops::Range<usize>) {
    let nseg = path.n();
    for i in range {
        let seg = &path.segs[i];
        let n = subdivisions(&seg.seg, h, tol).max((libm::ceil(seg.len / step) as usize).min(2000));
        let pts: Vec<Point> = (0..=n).map(|k| seg.seg.eval(k as f64 / n as f64)).collect();
        let mut chord = Vec::with_capacity(n + 1);
        let mut acc = 0.0;
        chord.push(0.0);
        for k in 1..=n {
            acc += hyp(pts[k] - pts[k - 1]);
            chord.push(acc);
        }
        let start_in = if i > 0 {
            path.segs[i - 1].tangent(1.0)
        } else if path.closed {
            path.segs[nseg - 1].tangent(1.0)
        } else {
            seg.tangent(0.0)
        };
        for k in 0..n {
            let t = k as f64 / n as f64;
            let tan = seg.tangent(t);
            out.p.push(pts[k]);
            let off = if acc > 0.0 { seg.len * chord[k] / acc } else { 0.0 };
            out.s.push(path.cum[i] + off);
            out.pos.push(Pos { seg: i, off });
            out.tin.push(if k == 0 { start_in } else { tan });
            out.tout.push(tan);
        }
        if i + 1 == nseg && !path.closed {
            let tan = seg.tangent(1.0);
            out.p.push(pts[n]);
            out.s.push(path.len);
            out.pos.push(path.end());
            out.tin.push(tan);
            out.tout.push(tan);
        }
    }
}

/// What a vertex of an edge polyline stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VK {
    /// The offset of the centreline at the vertex's arc length.
    Reg,
    /// An outer join point (mitre tip or bevel corner) at a tangent
    /// discontinuity: the incoming offset ends and the outgoing one starts at
    /// the same arc length.
    Tip,
    /// Anything else (inner joins, culled loops), joined to its neighbours by chords.
    Other,
}

/// A vertex of a sliced edge: point, centreline arc length and kind.
pub(crate) type V = (Point, f64, VK);

/// One side of a ribbon as a polyline with the centreline arc length `s` and
/// the kind of every vertex. Closed edges run from `s0` to `s0 + len` and
/// repeat their first vertex at the end.
#[derive(Clone, Debug)]
pub(crate) struct Edge {
    pub p: Vec<Point>,
    pub s: Vec<f64>,
    pub k: Vec<VK>,
    /// Original segment-local sample addresses. Culled vertices are deliberately
    /// unavailable: their old global midpoint arithmetic remains the fallback.
    pub pos: Vec<Option<Pos>>,
    pub closed: bool,
    pub s0: f64,
    pub len: f64,
    /// Signed offset (+ = visual left of travel).
    pub off: Off,
}

impl Edge {
    /// Slice using retained segment-local sample addresses. Global lengths are
    /// only a coarse index into the existing edge; all interpolation and exact
    /// offset evaluation uses the canonical local window. Unavailable culled
    /// addresses fall back to the original reach computation.
    pub(crate) fn local_slice(
        &self,
        source: &SegPath,
        local: &SegPath,
        first: usize,
        a: Pos,
        b: Pos,
    ) -> Option<Vec<V>> {
        let sa = local.s_of(local.local_pos(a, first, source.n())?);
        let sb = local.s_of(local.local_pos(b, first, source.n())?);
        let start = self.norm(source.s_of(a));
        let end = start + source.between(a, b, false, false);
        let top = self.s0 + self.len;
        let mut samples = Vec::new();
        let mut append = |lo: f64, hi: f64| -> Option<()> {
            let begin = self.s.partition_point(|s| *s < lo - 1e-6).saturating_sub(1);
            let end = (self.s.partition_point(|s| *s <= hi + 1e-6) + 1).min(self.s.len());
            for i in begin..end {
                let p = self.pos[i]?;
                let Some(p) = local.local_pos(p, first, source.n()) else { continue };
                samples.push((self.p[i], local.s_of(p), self.k[i]));
            }
            Some(())
        };
        if end <= top {
            append(start, end)?;
        } else {
            append(start, top)?;
            append(self.s0, end - self.len)?;
        }
        // The repeated seam sample may occur in both index ranges. Stable sort
        // preserves the order of bevel vertices sharing one address.
        samples.sort_by(|a, b| a.1.total_cmp(&b.1));
        samples.dedup();
        if samples.first()?.1 > sa || samples.last()?.1 < sb {
            return None;
        }
        let (p, rest): (Vec<_>, Vec<_>) = samples.into_iter().map(|(p, s, k)| (p, (s, k))).unzip();
        let (s, k) = rest.into_iter().unzip();
        let edge = Edge { p, s, k, pos: Vec::new(), closed: false, s0: 0.0, len: local.len, off: self.off.clone() };
        Some(edge.slice(sa, sb - sa))
    }

    // `direct` already found the first sample at or beyond x - E. If that
    // sample didn't snap to x, it's also the first at or beyond x.
    fn interp(&self, x: f64, j: usize) -> (Point, VK) {
        if j == 0 {
            return (self.p[0], self.k[0]);
        }
        if j >= self.p.len() {
            let n = self.p.len() - 1;
            return (self.p[n], self.k[n]);
        }
        let (s0, s1) = (self.s[j - 1], self.s[j]);
        if s1 - x < 1e-12 || s1 - s0 < 1e-15 {
            return (self.p[j], self.k[j]);
        }
        let t = (x - s0) / (s1 - s0);
        let k = if self.k[j - 1] == VK::Other || self.k[j] == VK::Other { VK::Other } else { VK::Reg };
        (self.p[j - 1].lerp(self.p[j], t), k)
    }

    /// Vertices from `a` to `b`. An end within 1 nm of a vertex snaps to it (the
    /// first of several at the same arc length), so that neighbouring slices
    /// share their join points exactly.
    fn direct(&self, a: f64, b: f64, out: &mut Vec<V>) {
        const E: f64 = 1e-9;
        let n = self.p.len();
        let ja = self.s.partition_point(|v| *v < a - E);
        let jb = self.s.partition_point(|v| *v < b - E);
        out.reserve(jb.saturating_sub(ja) + 2);
        let from = if ja < n && self.s[ja] <= a + E {
            out.push((self.p[ja], a, self.k[ja]));
            ja + 1
        } else {
            let (p, k) = self.interp(a, ja);
            out.push((p, a, k));
            ja
        };
        for i in from..jb.max(from) {
            out.push((self.p[i], self.s[i], self.k[i]));
        }
        if jb < n && self.s[jb] <= b + E {
            out.push((self.p[jb], b, self.k[jb]));
        } else {
            let (p, k) = self.interp(b, jb);
            out.push((p, b, k));
        }
    }

    /// Normalises an arc length into the edge's frame.
    pub(crate) fn norm(&self, x: f64) -> f64 {
        if !self.closed || self.len <= 0.0 {
            return x;
        }
        let mut r = (x - self.s0) % self.len;
        if r < 0.0 {
            r += self.len;
        }
        self.s0 + r
    }

    /// Certify that `slice` would give `side_curve` one regular offset run,
    /// with these exact endpoints. Leave seams and joins to the general path.
    pub(crate) fn regular_run(&self, a: f64, span: f64) -> Option<(f64, f64)> {
        let start = self.norm(a);
        let end = start + span;
        if !self.closed || span <= 0.0 || end >= self.s0 + self.len {
            return None;
        }
        // Include both interpolation neighbours and any vertex that could snap.
        let lo = self.s.partition_point(|s| *s < start - 1e-9).checked_sub(1)?;
        let hi = self.s.partition_point(|s| *s <= end + 1e-9);
        self.k.get(lo..=hi)?.iter().all(|k| *k == VK::Reg).then_some((start, end))
    }

    /// Vertices between arc lengths `a` and `a + span` (wrapping on closed edges).
    pub(crate) fn slice(&self, a: f64, span: f64) -> Vec<V> {
        let mut out = Vec::new();
        if self.p.is_empty() {
            return out;
        }
        let span = span.max(0.0);
        if !self.closed {
            self.direct(a.max(0.0), (a + span).min(self.len), &mut out);
            return out;
        }
        let a = self.norm(a);
        let b = a + span.min(self.len);
        let top = self.s0 + self.len;
        if b <= top + 1e-12 {
            self.direct(a, b.min(top), &mut out);
        } else {
            self.direct(a, top, &mut out);
            let mut rest = Vec::new();
            self.direct(self.s0, b - self.len, &mut rest);
            out.extend(rest.into_iter().skip(1).map(|(p, s, k)| (p, s + self.len, k)));
        }
        out
    }
}

/// The two sides of a ribbon and the arc lengths where tight turns were culled.
pub(crate) struct Ribbon {
    pub left: Edge,
    pub right: Edge,
    pub tight: Vec<f64>,
}

/// Samples and offsets a long Centreline in bounded slices. Rotation is done
/// through sample indices instead of moving four whole-Strand arrays.
pub(crate) struct RibbonBuild {
    sm: Samples,
    rib: Ribbon,
    phase: u8,
    next: usize,
    rotation: usize,
    tol: f64,
    s_rot: f64,
}

impl RibbonBuild {
    pub(crate) fn new(path: &SegPath, hw: HalfWidth, tol: f64, s_rot: f64) -> Self {
        let edge = |sign| Edge {
            p: Vec::new(),
            s: Vec::new(),
            k: Vec::new(),
            pos: Vec::new(),
            closed: path.closed,
            s0: 0.0,
            len: path.len,
            off: Off { sign, hw: hw.clone() },
        };
        Self {
            sm: Samples { p: Vec::new(), s: Vec::new(), pos: Vec::new(), tin: Vec::new(), tout: Vec::new() },
            rib: Ribbon { left: edge(1.0), right: edge(-1.0), tight: Vec::new() },
            phase: 0,
            next: 0,
            rotation: 0,
            tol,
            s_rot,
        }
    }

    pub(crate) fn step(&mut self, path: &SegPath, budget: usize) -> bool {
        let budget = budget.max(1);
        if self.phase == 0 {
            let end = self.next.saturating_add(budget).min(path.n());
            let hw = &self.rib.left.off.hw;
            sample_range(
                path,
                hw.max(),
                self.tol,
                if hw.is_const() { f64::INFINITY } else { 1.0 },
                &mut self.sm,
                self.next..end,
            );
            self.next = end;
            if end == path.n() {
                if path.closed && !self.sm.p.is_empty() {
                    self.rotation = self.sm.s.partition_point(|s| *s < self.s_rot - 1e-9).min(self.sm.p.len() - 1);
                }
                self.phase = 1;
                self.next = 0;
            }
        } else if self.phase <= 4 {
            let edge = if self.phase <= 2 { &mut self.rib.left } else { &mut self.rib.right };
            if self.phase % 2 == 1 {
                let end = self.next.saturating_add(budget).min(self.sm.p.len());
                side_range(&self.sm, path, edge, self.rotation, self.next..end);
                self.next = end;
                if end == self.sm.p.len() {
                    edge.s0 = if path.closed { edge.s.first().copied().unwrap_or(0.0) } else { 0.0 };
                    if path.closed && !edge.p.is_empty() {
                        edge.p.push(edge.p[0]);
                        edge.s.push(edge.s0 + path.len);
                        edge.k.push(edge.k[0]);
                        edge.pos.push(edge.pos[0]);
                    }
                    self.phase += 1;
                    self.next = 0;
                }
            } else if cull_step(
                &mut edge.p,
                &mut edge.s,
                &mut edge.k,
                &mut edge.pos,
                4.0 * edge.off.hw.max() + 0.5,
                &mut self.rib.tight,
                &mut self.next,
                budget,
            ) {
                self.phase += 1;
                self.next = 0;
            }
        }
        self.phase > 4
    }

    pub(crate) fn finish(self) -> Ribbon {
        self.rib
    }
}

/// Builds a ribbon of half-width `hw`; closed ribbons start at arc length `s_rot`.
pub(crate) fn ribbon(path: &SegPath, hw: HalfWidth, tol: f64, s_rot: f64) -> Ribbon {
    let step = if hw.is_const() { f64::INFINITY } else { 1.0 };
    let mut sm = sample(path, hw.max(), tol, step);
    if path.closed && !sm.p.is_empty() {
        let k = sm.s.partition_point(|v| *v < s_rot - 1e-9).min(sm.p.len() - 1);
        sm.p.rotate_left(k);
        sm.s.rotate_left(k);
        sm.pos.rotate_left(k);
        sm.tin.rotate_left(k);
        sm.tout.rotate_left(k);
        let s0 = sm.s[0];
        for v in &mut sm.s {
            if *v < s0 {
                *v += path.len;
            }
        }
    }
    let mut tight = Vec::new();
    let left = side(&sm, path, Off { sign: 1.0, hw: hw.clone() }, &mut tight);
    let right = side(&sm, path, Off { sign: -1.0, hw }, &mut tight);
    Ribbon { left, right, tight }
}

fn side(sm: &Samples, path: &SegPath, off: Off, tight: &mut Vec<f64>) -> Edge {
    let n = sm.p.len();
    let mut edge = Edge {
        p: Vec::with_capacity(n + 4),
        s: Vec::with_capacity(n + 4),
        k: Vec::with_capacity(n + 4),
        pos: Vec::with_capacity(n + 4),
        closed: path.closed,
        s0: 0.0,
        len: path.len,
        off,
    };
    side_range(sm, path, &mut edge, 0, 0..n);
    let Edge { p, s, k, pos, off, .. } = &mut edge;
    let s0 = s.first().copied().unwrap_or(0.0);
    if path.closed && !p.is_empty() {
        p.push(p[0]);
        s.push(s0 + path.len);
        k.push(k[0]);
        pos.push(pos[0]);
    }
    cull_step(p, s, k, pos, 4.0 * off.hw.max() + 0.5, tight, &mut 0, usize::MAX);
    edge.s0 = if path.closed { s0 } else { 0.0 };
    edge
}

fn side_range(sm: &Samples, path: &SegPath, edge: &mut Edge, rotation: usize, range: core::ops::Range<usize>) {
    let Edge { p, s, k, pos, off, .. } = edge;
    let sign = off.sign;
    for j in range {
        let i = (j + rotation) % sm.p.len();
        let ss = sm.s[i] + if sm.s[i] < sm.s[rotation] { path.len } else { 0.0 };
        let hh = off.hw.at(ss);
        let (ti, to) = (sm.tin[i], sm.tout[i]);
        let (ni, no) = (left(ti) * sign, left(to) * sign);
        let c = sm.p[i];
        let outer = ni.dot(to) < 0.0;
        // Every join vertex retains its sample address, including both bevel
        // corners. This metadata does not change emitted Ribbon geometry.
        if ti.dot(to) > 1.0 - 1e-12 {
            pos.push(Some(sm.pos[i]));
            p.push(c + no * hh);
            s.push(ss);
            k.push(VK::Reg);
            continue;
        }
        if ti.dot(to) > 0.9994 {
            pos.push(Some(sm.pos[i]));
            // A barely visible kink: the two offset lines meet near the centre normal.
            let m = unit(ni + no);
            let kk = m.dot(ni).max(0.5);
            p.push(c + m * (hh / kk));
            s.push(ss);
            k.push(if outer { VK::Tip } else { VK::Other });
            continue;
        }
        if outer {
            // Mitre within the 3·h limit, bevel beyond it — what an SVG
            // stroke with `stroke-linejoin="miter" stroke-miterlimit="3"` draws.
            let den = 1.0 + ni.dot(no);
            let mitre = if den > 1e-9 { (ni + no) * (hh / den) } else { Vec2::new(f64::INFINITY, 0.0) };
            if hyp(mitre) <= 3.0 * hh {
                pos.push(Some(sm.pos[i]));
                p.push(c + mitre);
                s.push(ss);
                k.push(VK::Tip);
            } else {
                pos.extend([Some(sm.pos[i]); 2]);
                p.extend([c + ni * hh, c + no * hh]);
                s.extend([ss, ss]);
                k.extend([VK::Tip, VK::Tip]);
            }
        } else {
            pos.extend([Some(sm.pos[i]); 2]);
            p.extend([c + ni * hh, c + no * hh]);
            s.extend([ss, ss]);
            k.extend([VK::Other, VK::Other]);
        }
    }
}

/// Removes loops of a folded offset (Kaplan & Cohen §3.4): the first segment
/// pair that properly intersects within `window` of arc length is joined at the
/// intersection. Records the arc length of culls that are not at cusps.
fn cull_step(
    p: &mut Vec<Point>,
    s: &mut Vec<f64>,
    k: &mut Vec<VK>,
    pos: &mut Vec<Option<Pos>>,
    window: f64,
    tight: &mut Vec<f64>,
    next: &mut usize,
    budget: usize,
) -> bool {
    let mut i = *next;
    let mut spent = 0;
    while i + 3 < p.len() && spent < budget {
        spent += 1;
        let (a, b) = (p[i], p[i + 1]);
        let mut found = None;
        let mut j = i + 2;
        while j + 1 < p.len() && s[j] - s[i + 1] <= window {
            if let Some((t, _)) = seg_intersect(a, b, p[j], p[j + 1]) {
                found = Some((j, a.lerp(b, t)));
                break;
            }
            j += 1;
        }
        match found {
            Some((j, q)) => {
                let at_cusp = k[i + 1..=j].iter().any(|d| *d != VK::Reg);
                let sq = 0.5 * (s[i + 1] + s[j]);
                if !at_cusp {
                    tight.push(sq);
                }
                p.splice(i + 1..=j, [q]);
                s.splice(i + 1..=j, [sq]);
                k.splice(i + 1..=j, [VK::Other]);
                pos.splice(i + 1..=j, [None]);
            }
            None => i += 1,
        }
    }
    *next = i;
    i + 3 >= p.len()
}

/// The offset by `off` (+ = visual left) of the centreline at arc length `s`.
pub(crate) fn offset_point(path: &SegPath, s: f64, off: &Off) -> Point {
    let pos = path.pos_at(s);
    path.point(pos) + left(path.tangent_at(pos)) * off.at(s)
}

fn to(out: &mut BezPath, p: Point) {
    match out.elements().last().and_then(el_end) {
        None => out.move_to(p),
        Some(q) if hyp(p - q) <= 1e-9 => {}
        Some(_) => out.line_to(p),
    }
}

pub(crate) fn el_end(el: &PathEl) -> Option<Point> {
    match *el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(p),
        PathEl::ClosePath => None,
    }
}

/// True for a cubic whose control points lie on its chord (in order).
fn straight(c: &CubicBez) -> bool {
    let d = c.p3 - c.p0;
    let l = hyp(d);
    if l < 1e-12 {
        return false;
    }
    let off = |p: Point| ((p - c.p0).cross(d) / l).abs();
    let t = |p: Point| (p - c.p0).dot(d) / (l * l);
    off(c.p1) < 1e-9 && off(c.p2) < 1e-9 && (0.0..=1.0).contains(&t(c.p1)) && (0.0..=1.0).contains(&t(c.p2))
}

/// Appends the exact offset of the centreline between arc lengths `a < b`; a
/// variable half-width is sampled every 0.2 mm along the
/// centreline instead (its local normal times the local half-width).
fn offset_run(path: &SegPath, off: &Off, a: f64, b: f64, out: &mut BezPath) {
    if b - a <= 1e-9 {
        return;
    }
    if !off.hw.is_const() {
        let n = (libm::ceil((b - a) / VAR_STEP) as usize).clamp(1, 1 << 16);
        for k in 0..n {
            let s = a + (b - a) * k as f64 / n as f64;
            to(out, offset_point(path, s, off));
        }
        // The run's end belongs to the segment before it (a join may follow).
        let mut pos = path.pos_at(b);
        if pos.off <= 0.0 && b > a + 1e-9 {
            pos = if pos.seg > 0 {
                crate::path::Pos { seg: pos.seg - 1, off: path.segs[pos.seg - 1].len }
            } else if path.closed {
                crate::path::Pos { seg: path.n() - 1, off: path.segs[path.n() - 1].len }
            } else {
                pos
            };
        }
        to(out, path.point(pos) + left(path.tangent_at(pos)) * off.at(b));
        return;
    }
    let h = off.at(a);
    let full = path.closed && b - a >= path.len - 1e-9;
    let mut tmp = BezPath::new();
    path.slice_segments(path.pos_at(a), path.pos_at(b), full, |seg| {
        let c = match seg {
            PathSeg::Line(l) => {
                let n = left(unit(l.p1 - l.p0)) * h;
                to(out, l.p0 + n);
                out.line_to(l.p1 + n);
                return;
            }
            PathSeg::Quad(q) => q.raise(),
            PathSeg::Cubic(c) => c,
        };
        if straight(&c) {
            let n = left(unit(c.p3 - c.p0)) * h;
            to(out, c.p0 + n);
            out.line_to(c.p3 + n);
            return;
        }
        // kurbo offsets towards `turn_90` (visual right); `left` is its negation.
        #[cfg(feature = "layout-profile")]
        let started = std::time::Instant::now();
        kurbo::offset::offset_cubic(c, -h, OFFSET_TOL, &mut tmp);
        #[cfg(feature = "layout-profile")]
        crate::profile::record(0, started);
        let mut els = tmp.elements().iter();
        if let Some(PathEl::MoveTo(p)) = els.next() {
            to(out, *p);
        }
        for el in els {
            out.push(*el);
        }
    });
}

/// One side of a ribbon rebuilt as curves from its sliced vertices: runs of
/// plain offset vertices become exact offsets of the centreline, join and cull
/// points are reached by straight lines.
pub(crate) fn side_curve(path: &SegPath, off: &Off, vs: &[V]) -> BezPath {
    #[cfg(feature = "layout-profile")]
    let started = std::time::Instant::now();
    let mut out = BezPath::new();
    let mut run: Option<f64> = None;
    let mut last = 0.0;
    for &(p, s, k) in vs {
        match k {
            VK::Reg => {
                if run.is_none() {
                    to(&mut out, offset_point(path, s, off));
                    run = Some(s);
                }
                last = s;
            }
            VK::Tip => {
                if let Some(a) = run {
                    offset_run(path, off, a, s, &mut out);
                }
                to(&mut out, p);
                run = Some(s);
                last = s;
            }
            VK::Other => {
                if let Some(a) = run {
                    offset_run(path, off, a, last, &mut out);
                }
                to(&mut out, p);
                run = None;
            }
        }
    }
    if let Some(a) = run {
        offset_run(path, off, a, last, &mut out);
    }
    #[cfg(feature = "layout-profile")]
    crate::profile::record(2, started);
    out
}

/// The segments of a single-sub-path curve in reverse order and direction.
pub(crate) fn reversed(p: &BezPath) -> Vec<PathSeg> {
    let mut v: Vec<PathSeg> = p.segments().map(|s| s.reverse()).collect();
    v.reverse();
    v
}

#[cfg(test)]
mod local_tests {
    use super::*;
    use crate::path::{Seg, arc_cubics};

    #[test]
    fn signed_offsets_bevel_seams_and_negative_arc_addresses_match_reference() {
        // Acute outer joins exceed the 3h mitre limit; the opposite edge has
        // inner culls. Put the geometry in negative XY as well as querying the
        // old edge one revolution before its global origin.
        let points = [
            (-30.0, -20.0),
            (-20.0, -20.0),
            (-29.0, -19.0),
            (-20.0, -10.0),
            (-30.0, -10.0),
            (-21.0, -11.0),
            (-40.0, -10.0),
            (-40.0, -20.0),
        ];
        let segs: Vec<_> = (0..points.len())
            .map(|i| Seg::new(crate::path::line(points[i].into(), points[(i + 1) % points.len()].into()), None))
            .collect();
        let mut bevels = 0;
        let mut checked = 0;
        let mut fallbacks = 0;
        let mut checked_bevels = 0;
        for reverse in [false, true] {
            let segs = if reverse {
                segs.iter().rev().map(|s| Seg::new(s.seg.reverse(), None)).collect()
            } else {
                segs.clone()
            };
            let path = SegPath::new(segs, true);
            for rotation in [0.0, path.cum[1], path.cum[7]] {
                let rib = ribbon(&path, HalfWidth::constant(0.2), 0.01, rotation);
                // Also isolate the join calculation before culling so the
                // bevel itself is exercised, rather than only its fallback.
                let sm = sample(&path, 0.2, 0.01, f64::INFINITY);
                let mut raw = rib.left.clone();
                raw.p.clear();
                raw.s.clear();
                raw.k.clear();
                raw.pos.clear();
                let r = sm.s.partition_point(|s| *s < rotation - 1e-9).min(sm.p.len() - 1);
                side_range(&sm, &path, &mut raw, r, 0..sm.p.len());
                raw.s0 = raw.s[0];
                raw.p.push(raw.p[0]);
                raw.s.push(raw.s0 + path.len);
                raw.k.push(raw.k[0]);
                raw.pos.push(raw.pos[0]);
                for edge in [&rib.left, &rib.right, &raw] {
                    bevels += edge
                        .k
                        .windows(2)
                        .zip(edge.s.windows(2))
                        .filter(|(k, s)| k[0] == VK::Tip && k[1] == VK::Tip && s[0] == s[1])
                        .count();
                    for start in 0..path.n() {
                        for eps in [-1e-8, 0.0, 1e-8] {
                            let a = path.backward(Pos { seg: start, off: 0.0 }, 0.1 + eps);
                            let b = path.forward(Pos { seg: start, off: 0.0 }, 0.1 + eps, false);
                            let (local, first) = path.local_window(a, b).unwrap();
                            let Some(new) = edge.local_slice(&path, &local, first, a, b) else {
                                fallbacks += 1;
                                continue;
                            };
                            let old = edge.slice(path.s_of(a) - path.len, path.between(a, b, false, false));
                            checked_bevels += new
                                .windows(2)
                                .filter(|w| w[0].2 == VK::Tip && w[1].2 == VK::Tip && w[0].1 == w[1].1)
                                .count();
                            assert_eq!(new.len(), old.len());
                            for (new, old) in new.iter().zip(old) {
                                assert_eq!(new.2, old.2);
                                assert!((new.0 - old.0).hypot() < 1e-9);
                                // At a discontinuous tangent a global roundoff
                                // may select the preceding segment. Test exact
                                // offset points only away from the join itself.
                                if new.2 == VK::Reg {
                                    assert!(
                                        (offset_point(&local, new.1, &edge.off)
                                            - offset_point(&path, old.1, &edge.off))
                                        .hypot()
                                            < 1e-9
                                    );
                                }
                            }
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(bevels > 0 && checked > 30 && fallbacks > 0, "bevels={bevels} checked={checked} fallbacks={fallbacks}");
        assert!(checked_bevels > 0, "compare accepted bevel vertices, not only fallback windows");
    }

    #[test]
    fn local_slices_cover_both_directions_wraps_and_near_endpoints() {
        let mut arcs = Vec::new();
        arc_cubics(Point::ZERO, 10.0, 0.0, core::f64::consts::TAU, &mut arcs);
        // Split the circle into enough segments for a window plus neighbours.
        let segs: Vec<_> = arcs
            .iter()
            .flat_map(|s| (0..4).map(move |i| Seg::new(s.subsegment(i as f64 / 4.0..(i + 1) as f64 / 4.0), None)))
            .collect();
        for reverse in [false, true] {
            let segs = if reverse {
                segs.iter().rev().map(|s| Seg::new(s.seg.reverse(), None)).collect()
            } else {
                segs.clone()
            };
            let path = SegPath::new(segs, true);
            for rotation in [0.0, path.cum[5], path.cum[15]] {
                let rib = ribbon(&path, HalfWidth::constant(1.5), 0.01, rotation);
                for start in [0, 4, 14, 15] {
                    for eps in [0.0, 1e-10, 1e-8, 1e-6] {
                        let a = Pos { seg: start, off: eps };
                        let b = Pos { seg: (start + 2) % path.n(), off: eps };
                        let (local, first) = path.local_window(a, b).unwrap();
                        for edge in [&rib.left, &rib.right] {
                            let mut new = edge.local_slice(&path, &local, first, a, b).unwrap();
                            let mut old = edge.slice(path.s_of(a), path.between(a, b, false, false));
                            // The old wrapped slice can repeat the seam when
                            // its endpoint lies inside the 1 nm snap radius.
                            let dedup = |v: &mut Vec<V>| v.dedup_by(|a, b| a.2 == b.2 && (a.0 - b.0).hypot() < 1e-9);
                            dedup(&mut new);
                            dedup(&mut old);
                            assert_eq!(
                                new.len(),
                                old.len(),
                                "reverse={reverse} rotation={rotation} start={start} eps={eps}"
                            );
                            for (new, old) in new.iter().zip(old) {
                                assert!((new.0 - old.0).hypot() < 1e-9);
                                assert_eq!(new.2, old.2);
                                assert!(
                                    (offset_point(&local, new.1, &edge.off) - offset_point(&path, old.1, &edge.off))
                                        .hypot()
                                        < 1e-9
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
