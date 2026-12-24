//! Surface effects of the Finished drawing: pattern
//! fills as SVG `<pattern>`s, bevel shading as concentric opaque bands of
//! the strand colour, and the 3D look from the 2.5D lift — every
//! Strand darkened where it dips under a Crossing and lightened where it
//! rises over one, in a few opaque tone levels.
//!
//! Opaque bands keep Painted mode exact: a band redrawn on an over segment
//! (pass 2) covers the same pixels with the same colour as pass 1 did, so
//! overlapping redraws never accumulate. Fabrication output and the
//! Construction sheet never draw effects.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, PathEl, Point, Vec2};
use knotwork_geom::{FillPattern, LiftProfile, PatternKind, Rgba, Scene, Style, UnitContext, format_number};

use crate::types::{FillRule, LineCap, PatternDef, ResolvedPaint};

/// Id of the Ribbon pattern in [`crate::DisplayList::defs`].
pub const RIBBON_PATTERN_ID: &str = "pattern-ribbon";
/// Id of the Region pattern in [`crate::DisplayList::defs`].
pub const REGION_PATTERN_ID: &str = "pattern-region";

/// `c` toned by `t ∈ [−1, 1]`: towards black below 0, towards white above.
pub fn tone(c: Rgba, t: f64) -> Rgba {
    let t = t.clamp(-1.0, 1.0);
    let ch = |v: u8| -> u8 {
        let v = f64::from(v);
        let out = if t < 0.0 { v * (1.0 + t) } else { v + (255.0 - v) * t };
        libm::round(out).clamp(0.0, 255.0) as u8
    };
    Rgba(ch(c.0), ch(c.1), ch(c.2), c.3)
}

/// Resolved effects of one DisplayList.
pub(crate) struct Fx {
    /// Bevel bands: (width ratio, tone), widest first.
    pub bands: Vec<(f64, f64)>,
    /// Tone levels per side of the 3D look (0 = off), and its strengths.
    pub levels: i32,
    pub shadow: f64,
    pub highlight: f64,
    /// Ribbon and Region patterns: (id, ink).
    pub ribbon: Option<Rgba>,
    pub region: Option<Rgba>,
    pub defs: Vec<PatternDef>,
    /// The lift, built on first use.
    pub lift: Option<LiftIndex>,
}

impl Fx {
    /// The effects a Style asks for; `None` when it asks for none.
    pub fn new(scene: &Scene, style: &Style, cell_mm: f64) -> Option<Fx> {
        let e = &style.effects;
        if e.is_none() {
            return None;
        }
        let mut bands = Vec::new();
        if let Some(b) = e.bevel {
            let n = usize::from(b.steps.clamp(1, 8));
            let d = if b.depth.is_finite() { b.depth.clamp(0.0, 1.0) } else { 0.5 };
            for k in 0..n {
                let r = (n - k) as f64 / n as f64;
                bands.push((r, d * (-0.5 + 1.1 * (1.0 - r * r))));
            }
        }
        let (levels, shadow, highlight) = match e.depth {
            Some(d) => {
                let f = |v: f64, def: f64| if v.is_finite() { v.clamp(0.0, 1.0) } else { def };
                (i32::from(d.levels.clamp(1, 8)), f(d.shadow, 0.45), f(d.highlight, 0.3))
            }
            None => (0, 0.0, 0.0),
        };
        if levels > 0 && bands.is_empty() {
            bands.push((1.0, 0.0));
        }
        let ctx = UnitContext { cell_mm, width_mm: Some(scene.width_mm), stitch_mm: None };
        let mut defs = Vec::new();
        let mut def = |p: &FillPattern, id: &str| -> Option<Rgba> {
            let d = pattern_def(p, id, &ctx)?;
            defs.push(d);
            Some(p.ink)
        };
        let ribbon = e.ribbon_pattern.as_ref().and_then(|p| def(p, RIBBON_PATTERN_ID));
        let region = e.region_pattern.as_ref().and_then(|p| def(p, REGION_PATTERN_ID));
        Some(Fx { bands, levels, shadow, highlight, ribbon, region, defs, lift: None })
    }

    /// True when Ribbons get anything.
    pub fn on_ribbons(&self) -> bool {
        !self.bands.is_empty() || self.ribbon.is_some()
    }

    /// Tone shift of a lift level.
    pub fn zeta(&self, level: i32) -> f64 {
        if self.levels == 0 {
            return 0.0;
        }
        let x = f64::from(level) / f64::from(self.levels);
        if level < 0 { self.shadow * x } else { self.highlight * x }
    }
}

/// The tile of a pattern: `<pattern>` contents in tile mm.
fn pattern_def(p: &FillPattern, id: &str, ctx: &UnitContext) -> Option<PatternDef> {
    let s = knotwork_geom::resolve(p.spacing, ctx).ok().filter(|v| v.is_finite() && *v > 0.01)?;
    let lw = knotwork_geom::resolve(p.weight, ctx).ok().filter(|v| v.is_finite() && *v > 0.0)?;
    let f = |v: f64| format_number(v, 3);
    let line = |a: (f64, f64), b: (f64, f64)| format!("M{} {} L{} {}", f(a.0), f(a.1), f(b.0), f(b.1));
    let snapped = {
        let a = libm::fmod(libm::fmod(p.angle_deg, 180.0) + 180.0, 180.0);
        (libm::round(a / 45.0) as i64 % 4) * 45
    };
    let stroke = ResolvedPaint::stroke(p.ink, lw, LineCap::Butt);
    let fill = ResolvedPaint::fill(p.ink, FillRule::NonZero);
    let hatch = |angle: i64, t: f64| -> String {
        match angle {
            0 => line((-t, 0.5 * t), (2.0 * t, 0.5 * t)),
            90 => line((0.5 * t, -t), (0.5 * t, 2.0 * t)),
            45 => [
                line((0.0, t), (t, 0.0)),
                line((-0.5 * t, 0.5 * t), (0.5 * t, -0.5 * t)),
                line((0.5 * t, 1.5 * t), (1.5 * t, 0.5 * t)),
            ]
            .join(" "),
            _ => [
                line((0.0, 0.0), (t, t)),
                line((-0.5 * t, 0.5 * t), (0.5 * t, 1.5 * t)),
                line((0.5 * t, -0.5 * t), (1.5 * t, 0.5 * t)),
            ]
            .join(" "),
        }
    };
    let (tile, shapes) = match p.kind {
        // Diagonal hatches repeat every s·√2 along the axes for a spacing s.
        PatternKind::Hatch => {
            let t = if snapped % 90 == 0 { s } else { s * core::f64::consts::SQRT_2 };
            (t, vec![(hatch(snapped, t), stroke)])
        }
        PatternKind::CrossHatch => {
            let t = if snapped % 90 == 0 { s } else { s * core::f64::consts::SQRT_2 };
            let (a, b) = if snapped % 90 == 0 { (0, 90) } else { (45, 135) };
            (t, vec![(format!("{} {}", hatch(a, t), hatch(b, t)), stroke)])
        }
        PatternKind::Dots => {
            let r = lw.min(0.45 * s);
            let mut d = String::new();
            for (cx, cy) in [(0.5 * s, 0.5 * s), (0.0, 0.0), (s, 0.0), (0.0, s), (s, s)] {
                d.push_str(&circle_d(cx, cy, r));
            }
            (s, vec![(d, fill)])
        }
        PatternKind::Checker => {
            let sq = |x: f64, y: f64| {
                format!("M{} {} L{} {} L{} {} L{} {} Z", f(x), f(y), f(x + s), f(y), f(x + s), f(y + s), f(x), f(y + s))
            };
            (2.0 * s, vec![(format!("{} {}", sq(0.0, 0.0), sq(s, s)), fill)])
        }
    };
    Some(PatternDef { id: String::from(id), tile_mm: tile, shapes })
}

/// A circle as four cubic arcs.
fn circle_d(cx: f64, cy: f64, r: f64) -> String {
    let k = 0.552_284_75 * r;
    let f = |v: f64| format_number(v, 3);
    format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
        f(cx + r),
        f(cy),
        f(cx + r),
        f(cy + k),
        f(cx + k),
        f(cy + r),
        f(cx),
        f(cy + r),
        f(cx - k),
        f(cy + r),
        f(cx - r),
        f(cy + k),
        f(cx - r),
        f(cy),
        f(cx - r),
        f(cy - k),
        f(cx - k),
        f(cy - r),
        f(cx),
        f(cy - r),
        f(cx + k),
        f(cy - r),
        f(cx + r),
        f(cy - k),
        f(cx + r),
        f(cy)
    )
}

/// The lifted Centrelines in a grid, for the height of any point on a Strand.
pub(crate) struct LiftIndex {
    cell: f64,
    step: f64,
    /// (strand, cell x, cell y) → (point, z ∈ [−1, 1], unit tangent).
    map: BTreeMap<(u32, i64, i64), Vec<(Point, f64, Vec2)>>,
}

impl LiftIndex {
    pub fn new(scene: &Scene) -> LiftIndex {
        let w = if scene.width_mm.is_finite() && scene.width_mm > 0.0 { scene.width_mm } else { 1.0 };
        let step = (0.25 * w).clamp(0.05, 2.0);
        let cell = w.max(0.5);
        let mut map: BTreeMap<(u32, i64, i64), Vec<(Point, f64, Vec2)>> = BTreeMap::new();
        for lp in knotwork_geom::lift_paths(scene, 2.0, LiftProfile::default(), step) {
            let pts = &lp.points;
            for (i, q) in pts.iter().enumerate() {
                let a = if i > 0 { pts[i - 1].at } else { q.at };
                let b = if i + 1 < pts.len() { pts[i + 1].at } else { q.at };
                let d = b - a;
                let t = if d.hypot() > 1e-12 { d / d.hypot() } else { Vec2::ZERO };
                let key = (lp.strand, libm::floor(q.at.x / cell) as i64, libm::floor(q.at.y / cell) as i64);
                map.entry(key).or_default().push((q.at, q.z_mm, t));
            }
        }
        LiftIndex { cell, step, map }
    }

    /// Height of the Strand `s` at `p` going along `t` (0 when unknown).
    pub fn z(&self, s: u32, p: Point, t: Vec2) -> f64 {
        let (cx, cy) = (libm::floor(p.x / self.cell) as i64, libm::floor(p.y / self.cell) as i64);
        let mut best: Option<(f64, f64)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(v) = self.map.get(&(s, cx + dx, cy + dy)) else { continue };
                for (q, z, qt) in v {
                    // Along the same passage (a Strand crossing itself passes twice).
                    if t != Vec2::ZERO && *qt != Vec2::ZERO && qt.dot(t).abs() < 0.3 {
                        continue;
                    }
                    let d = (*q - p).hypot2();
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, *z));
                    }
                }
            }
        }
        best.map_or(0.0, |(_, z)| z)
    }

    /// `path` (a piece of Strand `s`) cut where its quantised height changes:
    /// per level in `−levels..=levels`, the pieces at that level.
    pub fn split(&self, s: u32, path: &BezPath, levels: i32) -> Vec<(i32, BezPath)> {
        let mut out: BTreeMap<i32, BezPath> = BTreeMap::new();
        let level = |z: f64| (libm::round(z * f64::from(levels)) as i32).clamp(-levels, levels);
        let mut sub: Vec<Point> = Vec::new();
        let flush = |sub: &mut Vec<Point>, out: &mut BTreeMap<i32, BezPath>| {
            if sub.len() >= 2 {
                self.split_polyline(s, sub, &level, out);
            }
            sub.clear();
        };
        let mut start = Point::ZERO;
        knotwork_geom::kurbo::flatten(path.iter(), 0.01, |el| match el {
            PathEl::MoveTo(p) => {
                flush(&mut sub, &mut out);
                start = p;
                sub.push(p);
            }
            PathEl::LineTo(p) => sub.push(p),
            PathEl::ClosePath => {
                sub.push(start);
            }
            _ => {}
        });
        flush(&mut sub, &mut out);
        out.into_iter().collect()
    }

    fn split_polyline(&self, s: u32, pts: &[Point], level: &dyn Fn(f64) -> i32, out: &mut BTreeMap<i32, BezPath>) {
        // Resample so heights are read at most `step` apart.
        let mut v: Vec<(Point, Vec2)> = Vec::with_capacity(pts.len());
        for w in pts.windows(2) {
            let d = w[1] - w[0];
            let len = d.hypot();
            if len < 1e-12 {
                continue;
            }
            let t = d / len;
            let n = libm::ceil(len / self.step).max(1.0) as usize;
            for k in 0..n {
                v.push((w[0] + d * (k as f64 / n as f64), t));
            }
        }
        if let (Some(last), Some(&(_, t))) = (pts.last(), v.last()) {
            v.push((*last, t));
        }
        if v.len() < 2 {
            return;
        }
        let lv: Vec<i32> = v.iter().map(|(p, t)| level(self.z(s, *p, *t))).collect();
        let mut cur = lv[0];
        let mut piece = BezPath::new();
        piece.move_to(v[0].0);
        for i in 1..v.len() {
            if lv[i] != cur {
                let m = v[i - 1].0.midpoint(v[i].0);
                piece.line_to(m);
                out.entry(cur).or_default().extend(piece.iter());
                piece = BezPath::new();
                piece.move_to(m);
                cur = lv[i];
            }
            piece.line_to(v[i].0);
        }
        out.entry(cur).or_default().extend(piece.iter());
    }
}
