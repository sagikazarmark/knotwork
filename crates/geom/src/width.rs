//! Variable width: per-Strand width tracks, the local Width every
//! offset, halo and trim uses, and variable-width outlines for renderers.

use alloc::sync::Arc;
use alloc::vec::Vec;

use kurbo::{BezPath, PathSeg};

use crate::path::{Seg, SegPath};
use crate::ribbon::{HalfWidth, el_end, reversed, ribbon, side_curve};
use crate::{EndKind, VariableWidth};

/// Longest step between samples of a [`WidthTrack`] (mm).
pub const WIDTH_STEP_MM: f64 = 0.5;

/// Local Width along one Strand's Centreline: Width in mm at
/// increasing arc lengths, linear in between. A closed Strand's track starts at
/// 0 and ends at its length with the same Width; arc lengths outside are taken
/// modulo the length (closed) or clamped (open). `Scene::strands[i].width` is
/// `None` where the Width is constant ([`crate::Scene::width_mm`]).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WidthTrack {
    /// Arc lengths along the Centreline item (mm), increasing, from 0 to `length_mm`.
    pub s_mm: Vec<f64>,
    /// Width at each arc length (mm).
    pub width_mm: Vec<f64>,
    /// Length of the Centreline.
    pub length_mm: f64,
    /// True for a closed Strand.
    pub closed: bool,
}

impl WidthTrack {
    /// The Width at arc length `s`.
    pub fn at(&self, s: f64) -> f64 {
        let n = self.s_mm.len();
        if n == 0 {
            return 0.0;
        }
        let len = self.length_mm;
        let s = if self.closed && len > 0.0 {
            let r = libm::fmod(s, len);
            if r < 0.0 { r + len } else { r }
        } else {
            s.clamp(0.0, len.max(0.0))
        };
        let j = self.s_mm.partition_point(|v| *v < s);
        if j == 0 {
            return self.width_mm[0];
        }
        if j >= n {
            return self.width_mm[n - 1];
        }
        let (s0, s1) = (self.s_mm[j - 1], self.s_mm[j]);
        let u = if s1 - s0 > 1e-12 { (s - s0) / (s1 - s0) } else { 1.0 };
        self.width_mm[j - 1] + (self.width_mm[j] - self.width_mm[j - 1]) * u
    }

    /// The largest Width.
    pub fn max_mm(&self) -> f64 {
        self.width_mm.iter().copied().fold(0.0, f64::max)
    }

    /// The smallest Width.
    pub fn min_mm(&self) -> f64 {
        self.width_mm.iter().copied().fold(f64::INFINITY, f64::min)
    }
}

/// What a track needs to know about a Strand.
pub(crate) struct StrandShape<'a> {
    pub len: f64,
    pub closed: bool,
    /// Arc lengths of its Passes, increasing.
    pub crossings: &'a [f64],
    /// What ends it (open Strands).
    pub ends: [Option<&'a EndKind>; 2],
    /// Fingerprint text.
    pub fingerprint: &'a str,
}

/// The width track of a Strand, or `None` when the variation leaves it constant.
pub(crate) fn build_track(
    var: &VariableWidth,
    width_mm: f64,
    cell_mm: f64,
    taper_mm: f64,
    sh: &StrandShape<'_>,
) -> Option<WidthTrack> {
    let len = sh.len;
    if !(len > 0.0 && len.is_finite()) {
        return None;
    }
    let profile = var.strands.get(sh.fingerprint);
    let taper = var.taper.filter(|t| t.tip < 1.0 && taper_mm > 0.0);
    let tapered = |k: Option<&EndKind>| match k {
        Some(EndKind::Point) => true,
        Some(EndKind::RunOff) => taper.is_some_and(|t| t.run_offs),
        _ => false,
    };
    let taper_ends = [!sh.closed && tapered(sh.ends[0]), !sh.closed && tapered(sh.ends[1])];
    let swell = var.swell.filter(|s| s.amount != 0.0 && s.amount.is_finite() && !sh.crossings.is_empty());
    let profiled = profile.is_some_and(|p| p.stops.iter().any(|s| s.factor != 1.0));
    if !profiled && !(taper.is_some() && (taper_ends[0] || taper_ends[1])) && swell.is_none() {
        return None;
    }
    let xs = sh.crossings;
    let factor = |s: f64| {
        let mut f = profile.map_or(1.0, |p| p.factor(s / len)).clamp(0.05, 3.0);
        if let Some(t) = taper {
            let tip = t.tip.clamp(0.05, 1.0);
            for (i, d) in [s, len - s].into_iter().enumerate() {
                if taper_ends[i] && d < taper_mm {
                    f *= tip + (1.0 - tip) * t.ease.apply(d / taper_mm);
                }
            }
        }
        if let Some(sw) = swell {
            f *= 1.0 + sw.amount.clamp(-0.6, 0.6) * bump(s, xs, len, sh.closed);
        }
        f
    };
    let n = (libm::ceil(len / WIDTH_STEP_MM) as usize).clamp(8, 1 << 16);
    let mut s_mm = Vec::with_capacity(n + 1);
    let mut w = Vec::with_capacity(n + 1);
    for k in 0..=n {
        let s = if k == n { len } else { len * k as f64 / n as f64 };
        s_mm.push(s);
        w.push((width_mm * factor(s)).clamp(0.02, cell_mm.max(0.02)));
    }
    if sh.closed {
        w[n] = w[0];
    }
    Some(WidthTrack { s_mm, width_mm: w, length_mm: len, closed: sh.closed })
}

/// 1 at a Crossing, easing (cosine) to 0 half-way to the next.
fn bump(s: f64, xs: &[f64], len: f64, closed: bool) -> f64 {
    let n = xs.len();
    let j = xs.partition_point(|v| *v <= s);
    let (prev, next) = if closed {
        let prev = if j == 0 { xs[n - 1] - len } else { xs[j - 1] };
        let next = if j == n { xs[0] + len } else { xs[j] };
        (Some(prev), Some(next))
    } else {
        (j.checked_sub(1).map(|i| xs[i]), xs.get(j).copied())
    };
    let half = match (prev, next) {
        (Some(a), Some(b)) => 0.5 * (b - a),
        // Beyond the last (or before the first) Crossing of an open Strand: the
        // neighbouring span's half, or half the Strand.
        (Some(_), None) if n >= 2 => 0.5 * (xs[n - 1] - xs[n - 2]),
        (None, Some(_)) if n >= 2 => 0.5 * (xs[1] - xs[0]),
        _ => 0.5 * len,
    };
    let d = match (prev, next) {
        (Some(a), Some(b)) => (s - a).min(b - s),
        (Some(a), None) => s - a,
        (None, Some(b)) => b - s,
        (None, None) => return 0.0,
    };
    if half <= 1e-9 || d >= half {
        return 0.0;
    }
    0.5 * (1.0 + libm::cos(core::f64::consts::PI * d / half))
}

/// The filled outline of a variable-width stroke of `path`: `path`
/// is a piece of a Strand's Centreline that starts at arc length `s0` of its
/// [`WidthTrack`], drawn at half-width `track.at(s) / 2 + extra_mm` with butt
/// ends, mitred outer joins (bevelled beyond 3 half-widths, as Ribbon edges)
/// and folded inner offsets culled — the same offsetter that builds the Ribbon
/// edges, so a filled outline matches the True-mode body. Fill it non-zero; a
/// closed `path` gives two rings. Renderers draw Painted strands, kerbs and
/// over redraws of variable-width Strands with it.
pub fn variable_outline(path: &BezPath, s0: f64, track: &WidthTrack, extra_mm: f64, tol: f64) -> BezPath {
    let mut out = BezPath::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut closed = false;
    let flush = |segs: &mut Vec<Seg>, closed: bool, out: &mut BezPath, s0: f64| {
        if segs.is_empty() {
            return 0.0;
        }
        let sp = SegPath::new(core::mem::take(segs), closed);
        let hw = HalfWidth::track(Arc::new(track.clone()), s0, extra_mm);
        outline_of(&sp, hw, tol, out);
        sp.len
    };
    let mut s = s0;
    let els = path.elements();
    let mut start = None;
    let mut cur = None;
    for el in els {
        match *el {
            kurbo::PathEl::MoveTo(p) => {
                s += flush(&mut segs, closed, &mut out, s);
                closed = false;
                start = Some(p);
                cur = Some(p);
            }
            kurbo::PathEl::ClosePath => {
                if let (Some(a), Some(b)) = (cur, start)
                    && (a - b).hypot() > 1e-9
                {
                    segs.push(Seg::new(PathSeg::Line(kurbo::Line::new(a, b)), None));
                }
                closed = true;
                cur = start;
            }
            e => {
                let Some(p0) = cur else { continue };
                let seg = match e {
                    kurbo::PathEl::LineTo(p) => PathSeg::Line(kurbo::Line::new(p0, p)),
                    kurbo::PathEl::QuadTo(a, p) => PathSeg::Quad(kurbo::QuadBez::new(p0, a, p)),
                    kurbo::PathEl::CurveTo(a, b, p) => PathSeg::Cubic(kurbo::CubicBez::new(p0, a, b, p)),
                    _ => continue,
                };
                cur = el_end(&e);
                let sg = Seg::new(seg, None);
                if sg.len > 1e-9 {
                    segs.push(sg);
                }
            }
        }
    }
    flush(&mut segs, closed, &mut out, s);
    out
}

/// Appends the outline of a SegPath at half-width `hw` to `out`.
fn outline_of(sp: &SegPath, hw: HalfWidth, tol: f64, out: &mut BezPath) {
    let rib = ribbon(sp, hw, tol, 0.0);
    let (le, re) = (&rib.left, &rib.right);
    let l = side_curve(sp, &le.off, &le.slice(le.s0, sp.len));
    let r = side_curve(sp, &re.off, &re.slice(re.s0, sp.len));
    if l.elements().len() < 2 || r.elements().len() < 2 {
        return;
    }
    let push_rev = |out: &mut BezPath, p: &BezPath, first: bool| {
        for (i, s) in reversed(p).into_iter().enumerate() {
            if i == 0 {
                if first {
                    out.move_to(crate::path::seg_start(s));
                } else {
                    out.line_to(crate::path::seg_start(s));
                }
            }
            match s {
                PathSeg::Line(l) => out.line_to(l.p1),
                PathSeg::Quad(q) => out.quad_to(q.p1, q.p2),
                PathSeg::Cubic(c) => out.curve_to(c.p1, c.p2, c.p3),
            }
        }
    };
    out.extend(l.iter());
    if sp.closed {
        out.close_path();
        push_rev(out, &r, true);
    } else {
        push_rev(out, &r, false);
    }
    out.close_path();
}

/// The constant or tracked half-width of a Strand's Ribbon.
pub(crate) fn strand_half_width(track: Option<&WidthTrack>, width_mm: f64) -> HalfWidth {
    match track {
        Some(t) => HalfWidth::track(Arc::new(t.clone()), 0.0, 0.0),
        None => HalfWidth::constant(0.5 * width_mm),
    }
}
