//! Heightmap PNG for CNC relief.
//!
//! A greyscale image of the knot as a relief: the background (between and
//! around the ribbons) is 0, every ribbon pixel is raised, and an over Pass
//! stands higher than the under Pass it crosses. Heights come from
//! `knotwork_geom::lift_paths`: along each Strand `z(t) ∈ [−h/2, h/2]`
//! with Glassner's blend, `+h/2` at its over Passes and `−h/2` at its under
//! Passes; the ribbon's top at the Centreline is `base + h/2 + z`, so an
//! under Pass sits at `base` and an over Pass at `base + h`.
//!
//! **Which ribbon a pixel shows.** The footprint is the True Scene's
//! `RibbonBody` pieces (under pieces already trimmed by the Gap, so the Gap
//! drops to the background). Each pixel takes the piece that covers it. A
//! piece is centred on one Crossing pass of its Strand, so it takes its
//! height only from that Strand's lifted Centreline between the passes
//! before and after it (by arc length; where a neighbour is the other
//! passage of the same Crossing — a Strand looping back over itself — a
//! Width's worth next to it is left out): where a Strand crosses itself the
//! over piece never shows the under passage beneath it. Within that stretch
//! the height is the weighted mean of the samples within `d₀ + r/2` of the
//! pixel (`d₀` the nearest, weight falling linearly to 0), so it runs
//! smoothly round corners and across piece joins. [`RibbonProfile::Rounded`]
//! lowers the top towards the ribbon's edges (an elliptical section, `edge` ×
//! the centre height at the edge).
//!
//! **Image.** One pixel per `1/px_per_mm` mm, row 0 at the top of the design
//! (Scene +y down), pixel centres sampled; the extent is the Scene bounds plus
//! `margin_mm`. Grey is `round(height / max_height × (2^bits − 1))` with
//! `max_height = base + h` (white = the top of an over Pass), never 0 inside
//! a ribbon. The PNG (feature `png`) is greyscale 16-bit by default (8-bit
//! on request), carries `pHYs` (pixels per metre = `px_per_mm × 1000`, unit
//! metre) and `tEXt` chunks naming the scale (`knot:heightmap`
//! `px_per_mm=… max_height_mm=… levels=…`); zlib level 6, no time chunk,
//! so the same inputs give the same bytes.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Point, Rect};
use knotwork_geom::{GeometryMode, LiftProfile, PassKind, Role, Scene, Tolerances, lift_paths};

use crate::Error;
use crate::laser::{contour, is_closed, split_sub_paths};

/// Most pixels a heightmap may have (8000 × 5000).
pub const MAX_HEIGHTMAP_PIXELS: u64 = 40_000_000;

/// Default resolution, pixels per mm (0.1 mm pixels).
pub const DEFAULT_PX_PER_MM: f64 = 10.0;

/// Grey depth of the PNG.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BitDepth {
    /// 8-bit greyscale (256 levels).
    Eight,
    /// 16-bit greyscale (65,536 levels).
    #[default]
    Sixteen,
}

impl BitDepth {
    /// Highest grey level.
    pub const fn max_level(self) -> u32 {
        match self {
            BitDepth::Eight => 255,
            BitDepth::Sixteen => 65_535,
        }
    }

    /// Bits per sample.
    pub const fn bits(self) -> u8 {
        match self {
            BitDepth::Eight => 8,
            BitDepth::Sixteen => 16,
        }
    }
}

/// The section across a ribbon.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum RibbonProfile {
    /// Flat top: the Centreline's height across the whole width.
    #[default]
    Flat,
    /// Elliptical top: the Centreline's height in the middle, `edge` × that
    /// at the ribbon's edge (`0 < edge < 1`; 0.5 is a half-round-ish bead).
    Rounded {
        /// Height at the edge as a fraction of the centre height.
        edge: f64,
    },
}

/// Heightmap settings.
#[derive(Clone, Debug, PartialEq)]
pub struct HeightmapSpec {
    /// Pixels per mm (default 10).
    pub px_per_mm: f64,
    /// Grey depth (default 16-bit).
    pub bit_depth: BitDepth,
    /// Weave height `h` (over minus under at a Crossing), mm; `None` = Width/2.
    pub weave_height_mm: Option<f64>,
    /// Height of an under Pass above the background, mm; `None` = Width/2.
    pub base_mm: Option<f64>,
    /// Section across the ribbon.
    pub profile: RibbonProfile,
    /// Background border around the design, mm (default 1).
    pub margin_mm: f64,
    /// Blend between Crossings (default Glassner, n = 3.5).
    pub lift: LiftProfile,
}

impl Default for HeightmapSpec {
    fn default() -> Self {
        HeightmapSpec {
            px_per_mm: DEFAULT_PX_PER_MM,
            bit_depth: BitDepth::Sixteen,
            weave_height_mm: None,
            base_mm: None,
            profile: RibbonProfile::Flat,
            margin_mm: 1.0,
            lift: LiftProfile::default(),
        }
    }
}

/// A rasterised relief.
#[derive(Clone, Debug, PartialEq)]
pub struct Heightmap {
    /// Width in pixels.
    pub width_px: u32,
    /// Height in pixels.
    pub height_px: u32,
    /// Pixels per mm.
    pub px_per_mm: f64,
    /// Scene point of the image's top-left corner, mm.
    pub origin: Point,
    /// The height white stands for, mm (`base + h`).
    pub max_height_mm: f64,
    /// Grey depth the levels use.
    pub bit_depth: BitDepth,
    /// Heights in mm, row-major from the top row; 0 = background.
    pub heights: Vec<f32>,
}

impl Heightmap {
    /// Height at pixel `(x, y)` in mm (0 outside the image).
    pub fn height(&self, x: u32, y: u32) -> f64 {
        if x >= self.width_px || y >= self.height_px {
            return 0.0;
        }
        f64::from(self.heights[(y as usize) * (self.width_px as usize) + x as usize])
    }

    /// The pixel whose centre is nearest the Scene point `p`, if inside.
    pub fn pixel_of(&self, p: Point) -> Option<(u32, u32)> {
        let x = libm::floor((p.x - self.origin.x) * self.px_per_mm);
        let y = libm::floor((p.y - self.origin.y) * self.px_per_mm);
        (x >= 0.0 && y >= 0.0 && x < f64::from(self.width_px) && y < f64::from(self.height_px))
            .then_some((x as u32, y as u32))
    }

    /// Grey level of a height: 0 for the background, at least 1 inside a
    /// ribbon, `max_level` at `max_height_mm`.
    pub fn level_of(&self, h: f64) -> u32 {
        let max = self.bit_depth.max_level();
        if h.is_nan() || h <= 0.0 || self.max_height_mm.is_nan() || self.max_height_mm <= 0.0 {
            return 0;
        }
        let v = libm::round(h / self.max_height_mm * f64::from(max));
        (v.clamp(1.0, f64::from(max))) as u32
    }

    /// Grey level at pixel `(x, y)`.
    pub fn level(&self, x: u32, y: u32) -> u32 {
        self.level_of(self.height(x, y))
    }

    /// Height of one grey step, mm.
    pub fn mm_per_level(&self) -> f64 {
        self.max_height_mm / f64::from(self.bit_depth.max_level())
    }
}

/// One lifted Centreline segment.
struct Seg {
    a: Point,
    b: Point,
    za: f64,
    zb: f64,
    ta: f64,
    tb: f64,
}

/// One Crossing pass on a Strand: arc length, Crossing index, which Pass.
#[derive(Clone, Copy, Debug)]
struct PassAt {
    t: f64,
    crossing: u32,
    pass: PassKind,
}

/// Where each Strand passes its Crossings, by arc length (sorted). A
/// Crossing lies on a Strand where a lifted segment passes within 0.05 mm of
/// it (as `lift_paths` finds them); on a self-crossing the passage whose
/// direction is closer to `over_tangent` is over.
fn crossing_passes(scene: &Scene, segs: &[Vec<Seg>], periods: &[Option<f64>]) -> Vec<Vec<PassAt>> {
    let mut out: Vec<Vec<PassAt>> = vec![Vec::new(); segs.len()];
    for c in &scene.crossings {
        // Pieces name their Crossing by `CrossingInfo::index` (the Knot's id).
        let ci = c.index;
        let mut strands = vec![c.over];
        if c.under != c.over {
            strands.push(c.under);
        }
        for s in strands {
            let Some(ss) = segs.get(s as usize) else { continue };
            // (t, |tangent · over_tangent|, distance) per passage.
            let mut hits: Vec<(f64, f64, f64)> = Vec::new();
            for g in ss {
                let ab = g.b - g.a;
                let len2 = ab.hypot2();
                let u = if len2 > 0.0 { ((c.at - g.a).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
                let d = (c.at - (g.a + ab * u)).hypot();
                if d > 0.05 {
                    continue;
                }
                let t = g.ta + u * (g.tb - g.ta);
                let along = if len2 > 0.0 { (ab.dot(c.over_tangent) / libm::sqrt(len2)).abs() } else { 0.0 };
                // One passage (also across the seam of a closed Strand: t ≈ 0 ≈ length).
                let period = periods.get(s as usize).copied().flatten();
                let same = |h: f64| {
                    let d = (h - t).abs();
                    d < 0.5 || period.is_some_and(|p| (d - p).abs() < 0.5)
                };
                match hits.iter_mut().find(|h| same(h.0)) {
                    Some(h) if d < h.2 => *h = (t, along, d),
                    Some(_) => {}
                    None => hits.push((t, along, d)),
                }
            }
            if hits.is_empty() {
                continue;
            }
            let v = &mut out[s as usize];
            if c.over == c.under && hits.len() >= 2 {
                hits.sort_by(|a, b| a.2.total_cmp(&b.2));
                let (a, b) = (hits[0], hits[1]);
                let (over, under) = if a.1 >= b.1 { (a, b) } else { (b, a) };
                v.push(PassAt { t: over.0, crossing: ci, pass: PassKind::Over });
                v.push(PassAt { t: under.0, crossing: ci, pass: PassKind::Under });
            } else {
                let best = hits.iter().copied().min_by(|a, b| a.2.total_cmp(&b.2)).unwrap_or(hits[0]);
                let pass = if s == c.over { PassKind::Over } else { PassKind::Under };
                v.push(PassAt { t: best.0, crossing: ci, pass });
            }
        }
    }
    for v in &mut out {
        v.sort_by(|a, b| a.t.total_cmp(&b.t));
    }
    out
}

/// The stretch of a Strand's arc length a ribbon piece may take its height
/// from: between the passes before and after the piece's own Crossing pass
/// (cyclic on a closed Strand of length `period`); everything when the
/// piece has no Crossing or its Strand only one pass.
#[derive(Clone, Copy, Debug)]
struct Span {
    all: bool,
    t: f64,
    back: f64,
    fwd: f64,
    period: Option<f64>,
}

impl Span {
    fn admits(&self, t: f64) -> bool {
        const EPS: f64 = 1e-3;
        if self.all {
            return true;
        }
        match self.period {
            Some(p) if p > 0.0 => {
                let x = crate::rem_euclid(t - self.t, p);
                x <= self.fwd + EPS || x >= p - self.back - EPS
            }
            _ => t >= self.t - self.back - EPS && t <= self.t + self.fwd + EPS,
        }
    }
}

/// Where the neighbouring pass is the other passage of the piece's own
/// Crossing (a Strand that loops back over itself, e.g. round a corner of a
/// frame), `exclude` (at most half the stretch) keeps that much arc length
/// clear of it, so the piece never takes the height of the passage it
/// crosses. Other neighbours bound the stretch as they are: geom ends a piece
/// somewhere between two passes, not always halfway.
fn piece_span(
    passes: &[PassAt],
    crossing: Option<u32>,
    pass: Option<PassKind>,
    period: Option<f64>,
    exclude: f64,
) -> Span {
    let all = Span { all: true, t: 0.0, back: 0.0, fwd: 0.0, period: None };
    let (Some(c), Some(k)) = (crossing, pass) else { return all };
    let n = passes.len();
    let Some(i) = passes.iter().position(|p| p.crossing == c && p.pass == k) else { return all };
    if n < 2 {
        return all;
    }
    let t = passes[i].t;
    let trim = |d: f64, other: &PassAt| {
        if d.is_finite() && other.crossing == c { d - exclude.min(0.5 * d) } else { d }
    };
    match period.filter(|p| *p > 0.0) {
        Some(p) => {
            let (next, prev) = (&passes[(i + 1) % n], &passes[(i + n - 1) % n]);
            let full = |d: f64| if d <= 0.0 { p } else { d };
            let fwd = trim(full(crate::rem_euclid(next.t - t, p)), next);
            let back = trim(full(crate::rem_euclid(t - prev.t, p)), prev);
            Span { all: false, t, back, fwd, period: Some(p) }
        }
        None => Span {
            all: false,
            t,
            back: if i == 0 { f64::INFINITY } else { trim(t - passes[i - 1].t, &passes[i - 1]) },
            fwd: if i + 1 == n { f64::INFINITY } else { trim(passes[i + 1].t - t, &passes[i + 1]) },
            period: None,
        },
    }
}

/// Scanline fill of closed contours (even-odd) into `owner` with `id`.
fn fill(owner: &mut [u32], w: usize, h: usize, origin: Point, ppm: f64, contours: &[Vec<Point>], id: u32) {
    let mut xs: Vec<f64> = Vec::new();
    for row in 0..h {
        let y = origin.y + (row as f64 + 0.5) / ppm;
        xs.clear();
        for c in contours {
            let n = c.len();
            for i in 0..n {
                let (p, q) = (c[i], c[(i + 1) % n]);
                if (p.y > y) != (q.y > y) {
                    xs.push(p.x + (y - p.y) * (q.x - p.x) / (q.y - p.y));
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks(2) {
            let [x0, x1] = pair else { continue };
            // Pixel centres within [x0, x1).
            let i0 = libm::ceil((x0 - origin.x) * ppm - 0.5).max(0.0);
            let i1 = libm::ceil((x1 - origin.x) * ppm - 0.5).min(w as f64);
            if i1 <= i0 {
                continue;
            }
            for i in (i0 as usize)..(i1 as usize) {
                owner[row * w + i] = id;
            }
        }
    }
}

/// The heightmap of a True Scene. Errors:
/// [`Error::WrongGeometryMode`] for a Painted Scene; [`Error::InvalidSetting`]
/// for a non-positive resolution or heights, or more than
/// [`MAX_HEIGHTMAP_PIXELS`] pixels.
pub fn heightmap(scene: &Scene, spec: &HeightmapSpec) -> Result<Heightmap, Error> {
    crate::require_full_scene(scene)?;
    if scene.mode != GeometryMode::True {
        return Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode });
    }
    let ppm = spec.px_per_mm;
    if !(ppm.is_finite() && ppm > 0.0) {
        return Err(Error::InvalidSetting("heightmap resolution must be a positive number of pixels per mm"));
    }
    let w_mm = scene.width_mm;
    if !(w_mm.is_finite() && w_mm > 0.0) {
        return Err(Error::InvalidGeometry("the Scene has no ribbon width"));
    }
    let hw = spec.weave_height_mm.unwrap_or(0.5 * w_mm);
    let base = spec.base_mm.unwrap_or(0.5 * w_mm);
    if !(hw.is_finite() && hw >= 0.0 && base.is_finite() && base > 0.0) {
        return Err(Error::InvalidSetting("heightmap heights must be finite; the base above zero"));
    }
    let edge = match spec.profile {
        RibbonProfile::Flat => 1.0,
        RibbonProfile::Rounded { edge } if edge.is_finite() && edge > 0.0 && edge < 1.0 => edge,
        RibbonProfile::Rounded { .. } => {
            return Err(Error::InvalidSetting("a rounded profile's edge height must lie strictly between 0 and 1"));
        }
    };
    let margin = if spec.margin_mm.is_finite() { spec.margin_mm.max(0.0) } else { 0.0 };
    let b = scene.bounds;
    if ![b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.is_finite()) {
        return Err(Error::InvalidGeometry("non-finite bounds"));
    }
    let area: Rect = b.inflate(margin, margin);
    let wpx = libm::ceil(area.width() * ppm).max(1.0);
    let hpx = libm::ceil(area.height() * ppm).max(1.0);
    if wpx * hpx > MAX_HEIGHTMAP_PIXELS as f64 {
        return Err(Error::InvalidSetting("the heightmap would exceed 40 million pixels; lower --px-per-mm"));
    }
    let (w, h) = (wpx as usize, hpx as usize);
    let origin = Point::new(area.x0, area.y0);

    // Which RibbonBody covers each pixel.
    let tol = Tolerances::default().flatten_mm.max(0.25 / ppm);
    let bodies: Vec<_> = scene.items.iter().filter(|i| i.role == Role::RibbonBody && is_closed(&i.path)).collect();
    let mut owner = vec![u32::MAX; w * h];
    for (k, it) in bodies.iter().enumerate() {
        let contours: Vec<Vec<Point>> =
            split_sub_paths(&it.path).iter().map(|p| contour(p, tol)).filter(|c| c.len() >= 3).collect();
        fill(&mut owner, w, h, origin, ppm, &contours, k as u32);
    }

    // Lifted Centrelines, per Strand, with arc length.
    let step = (2.0 / ppm).clamp(0.02, knotwork_geom::LIFT_STEP_MM);
    let n_strands = scene.strands.len();
    let mut segs: Vec<Vec<Seg>> = (0..n_strands).map(|_| Vec::new()).collect();
    let mut closed_len: Vec<Option<f64>> = vec![None; n_strands];
    for lp in lift_paths(scene, hw, spec.lift, step) {
        let s = lp.strand as usize;
        let Some(v) = segs.get_mut(s) else { continue };
        if lp.closed {
            closed_len[s] = lp.points.last().map(|p| p.t_mm);
        }
        for pair in lp.points.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            v.push(Seg { a: p.at, b: q.at, za: p.z_mm, zb: q.z_mm, ta: p.t_mm, tb: q.t_mm });
        }
        if let [p] = lp.points[..] {
            v.push(Seg { a: p.at, b: p.at, za: p.z_mm, zb: p.z_mm, ta: p.t_mm, tb: p.t_mm });
        }
    }
    let passes = crossing_passes(scene, &segs, &closed_len);

    // Stamp, in two passes. Each pixel considers only its piece's own
    // stretch of Centreline — between the neighbouring Crossing passes of the
    // piece's Crossing — so a self-crossing never shows the other passage.
    // Pass 0 finds the nearest distance `d₀`; pass 1 averages the heights of
    // every sample within `d₀ + BLEND·r`, weighted `1 − (d − d₀)/(BLEND·r)`,
    // so where two arms of a Strand meet at a corner the height runs
    // smoothly across the mitre instead of stepping.
    const BLEND: f64 = 0.5;
    let r = 0.5 * w_mm;
    let reach = 1.5 * r + 1.5 / ppm;
    let band = (BLEND * r).max(1.0 / ppm);
    let mut best_d = vec![f32::INFINITY; w * h];
    let mut sum_w = vec![0f64; w * h];
    let mut sum_z = vec![0f64; w * h];
    for pass in 0..2 {
        for (k, it) in bodies.iter().enumerate() {
            let Some(strand) = it.prov.strand else { continue };
            let Some(ss) = segs.get(strand as usize) else { continue };
            let span =
                piece_span(&passes[strand as usize], it.prov.crossing, it.prov.pass, closed_len[strand as usize], w_mm);
            let bb = knotwork_geom::kurbo::Shape::bounding_box(&it.path).inflate(1.0 / ppm, 1.0 / ppm);
            let px = |x: f64, lo: bool, n: usize| -> usize {
                let v = (x - if lo { origin.x } else { origin.y }) * ppm;
                (libm::floor(v).max(0.0) as usize).min(n)
            };
            let (i0, i1) = (px(bb.x0, true, w), (px(bb.x1, true, w) + 1).min(w));
            let (j0, j1) = (px(bb.y0, false, h), (px(bb.y1, false, h) + 1).min(h));
            for s in ss {
                let sb = Rect::from_points(s.a, s.b).inflate(reach, reach);
                if sb.x1 < bb.x0 || sb.x0 > bb.x1 || sb.y1 < bb.y0 || sb.y0 > bb.y1 {
                    continue;
                }
                if !span.admits(s.ta) && !span.admits(s.tb) {
                    continue;
                }
                let ab = s.b - s.a;
                let len2 = ab.hypot2();
                let (ci0, ci1) = (px(sb.x0, true, w).max(i0), (px(sb.x1, true, w) + 1).min(i1));
                let (cj0, cj1) = (px(sb.y0, false, h).max(j0), (px(sb.y1, false, h) + 1).min(j1));
                for j in cj0..cj1 {
                    let y = origin.y + (j as f64 + 0.5) / ppm;
                    for i in ci0..ci1 {
                        let idx = j * w + i;
                        if owner[idx] != k as u32 {
                            continue;
                        }
                        let p = Point::new(origin.x + (i as f64 + 0.5) / ppm, y);
                        let u = if len2 > 0.0 { ((p - s.a).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
                        if !span.admits(s.ta + u * (s.tb - s.ta)) {
                            continue;
                        }
                        let d = (p - (s.a + ab * u)).hypot();
                        if d > reach {
                            continue;
                        }
                        if pass == 0 {
                            best_d[idx] = best_d[idx].min(d as f32);
                        } else {
                            let wgt = 1.0 - (d - f64::from(best_d[idx])) / band;
                            if wgt > 0.0 {
                                sum_w[idx] += wgt;
                                sum_z[idx] += wgt * (s.za + u * (s.zb - s.za));
                            }
                        }
                    }
                }
            }
        }
    }

    let max_height = base + hw;
    let mut heights = vec![0f32; w * h];
    for idx in 0..w * h {
        if owner[idx] == u32::MAX {
            continue;
        }
        let (z, d) = if sum_w[idx] > 0.0 { (sum_z[idx] / sum_w[idx], f64::from(best_d[idx])) } else { (-0.5 * hw, r) };
        let level = (base + 0.5 * hw + z).max(f64::MIN_POSITIVE);
        let t = (d / r).min(1.0);
        let top = if edge < 1.0 { level * (edge + (1.0 - edge) * libm::sqrt(1.0 - t * t)) } else { level };
        heights[idx] = top as f32;
    }
    Ok(Heightmap {
        width_px: w as u32,
        height_px: h as u32,
        px_per_mm: ppm,
        origin,
        max_height_mm: max_height,
        bit_depth: spec.bit_depth,
        heights,
    })
}

/// The `tEXt` value naming the scale: `px_per_mm=10 max_height_mm=3 levels=65535`.
pub fn heightmap_text(map: &Heightmap) -> String {
    alloc::format!(
        "px_per_mm={} max_height_mm={} levels={} mm_per_level={}",
        knotwork_geom::format_number(map.px_per_mm, 6),
        knotwork_geom::format_number(map.max_height_mm, 6),
        map.bit_depth.max_level(),
        knotwork_geom::format_number(map.mm_per_level(), 9),
    )
}

#[cfg(feature = "png")]
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crate::crc::crc32_parts(&[kind, data]).to_be_bytes());
}

/// The heightmap as a greyscale PNG (feature `png`): 8- or 16-bit per
/// [`Heightmap::bit_depth`], `pHYs` in pixels per metre, `tEXt` `Software`
/// and `knot:heightmap` ([`heightmap_text`]), each row under the PNG filter
/// that compresses it best, zlib level 6. Deterministic.
#[cfg(feature = "png")]
pub fn heightmap_png(map: &Heightmap) -> Vec<u8> {
    let (w, h) = (map.width_px as usize, map.height_px as usize);
    let bpp = if map.bit_depth == BitDepth::Sixteen { 2 } else { 1 };
    let mut rows = Vec::with_capacity(h * w * bpp);
    for y in 0..h {
        for x in 0..w {
            let v = map.level(x as u32, y as u32);
            if bpp == 2 {
                rows.extend_from_slice(&(v as u16).to_be_bytes());
            } else {
                rows.push(v as u8);
            }
        }
    }
    let raw = filter_rows(&rows, w * bpp, bpp);
    let mut out = Vec::new();
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&map.width_px.to_be_bytes());
    ihdr.extend_from_slice(&map.height_px.to_be_bytes());
    ihdr.extend_from_slice(&[map.bit_depth.bits(), 0, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    let ppm = libm::round(map.px_per_mm * 1000.0).clamp(1.0, f64::from(u32::MAX)) as u32;
    let mut phys = Vec::with_capacity(9);
    phys.extend_from_slice(&ppm.to_be_bytes());
    phys.extend_from_slice(&ppm.to_be_bytes());
    phys.push(1);
    chunk(&mut out, b"pHYs", &phys);
    for (k, v) in [("Software", String::from("Knotwork")), ("knot:heightmap", heightmap_text(map))] {
        let mut t = Vec::new();
        t.extend_from_slice(k.as_bytes());
        t.push(0);
        t.extend_from_slice(v.as_bytes());
        chunk(&mut out, b"tEXt", &t);
    }
    chunk(&mut out, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6));
    chunk(&mut out, b"IEND", &[]);
    out
}

/// PNG scanline filtering (the five PNG filters), each
/// row under the one with the smallest sum of its filtered bytes as signed
/// values — the heuristic every encoder uses — the lowest type among equals:
/// a heightmap's smooth ramps compress far better under `Up` or `Paeth` than
/// under `None`. `rows` is `height` rows of `stride` bytes; `bpp` bytes per
/// pixel. Returns the rows with their filter byte in front.
#[cfg(feature = "png")]
fn filter_rows(rows: &[u8], stride: usize, bpp: usize) -> Vec<u8> {
    if stride == 0 {
        return Vec::new();
    }
    let paeth = |a: u8, b: u8, c: u8| -> u8 {
        let (ia, ib, ic) = (i16::from(a), i16::from(b), i16::from(c));
        let p = ia + ib - ic;
        let (pa, pb, pc) = ((p - ia).abs(), (p - ib).abs(), (p - ic).abs());
        if pa <= pb && pa <= pc {
            a
        } else if pb <= pc {
            b
        } else {
            c
        }
    };
    let height = rows.len() / stride;
    let mut out = Vec::with_capacity(height * (stride + 1));
    let zero = alloc::vec![0u8; stride];
    let mut candidates: [Vec<u8>; 5] = core::array::from_fn(|_| alloc::vec![0u8; stride]);
    for y in 0..height {
        let row = &rows[y * stride..(y + 1) * stride];
        let prev = if y == 0 { &zero[..] } else { &rows[(y - 1) * stride..y * stride] };
        for x in 0..stride {
            let a = if x >= bpp { row[x - bpp] } else { 0 };
            let b = prev[x];
            let c = if x >= bpp { prev[x - bpp] } else { 0 };
            let v = row[x];
            candidates[0][x] = v;
            candidates[1][x] = v.wrapping_sub(a);
            candidates[2][x] = v.wrapping_sub(b);
            candidates[3][x] = v.wrapping_sub(((u16::from(a) + u16::from(b)) / 2) as u8);
            candidates[4][x] = v.wrapping_sub(paeth(a, b, c));
        }
        let cost = |f: &[u8]| f.iter().map(|&b| u64::from((b as i8).unsigned_abs())).sum::<u64>();
        let best = (0..5).min_by_key(|&k| cost(&candidates[k])).unwrap_or(0);
        out.push(best as u8);
        out.extend_from_slice(&candidates[best]);
    }
    out
}

/// Emits the heightmap Artifact of a CNC export (`Format::Png`).
pub(crate) fn emit(
    scene: &Scene,
    settings: &crate::ExportSettings,
    report: &crate::ValidationReport,
) -> Result<crate::Artifact, Error> {
    let spec = settings.heightmap.clone().unwrap_or_default();
    let map = heightmap(scene, &spec)?;
    let bytes = png_bytes(&map)?;
    let format = crate::Format::Png;
    Ok(crate::Artifact {
        format,
        mime: format.mime(),
        ext: format.ext(),
        bytes,
        report: report.clone(),
        pages: None,
        notes: vec![alloc::borrow::Cow::Borrowed("fab-note-heightmap")],
    })
}

#[cfg(feature = "png")]
fn png_bytes(map: &Heightmap) -> Result<Vec<u8>, Error> {
    Ok(heightmap_png(map))
}

#[cfg(not(feature = "png"))]
fn png_bytes(_: &Heightmap) -> Result<Vec<u8>, Error> {
    Err(Error::FeatureDisabled("png"))
}
