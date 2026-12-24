//! Mock previews from the fabrication models: a chart
//! worked in thread or beads ([`stitched_preview`]) and a heightmap carved in
//! wood or cut in metal ([`engraved_preview`]). Pure pixel functions over
//! [`ChartModel`] and [`Heightmap`]; noise from `knotwork_render::mock`, so the
//! images are identical on every platform. The wall preview lives in
//! `knotwork-render` (`wall_preview`), which owns the raster of the drawing.

use alloc::vec::Vec;

use knotwork_geom::{Rgb, Rgba};
use knotwork_render::RgbaImage;
use knotwork_render::mock::{fbm, mix, mul, value_noise};

use crate::chart::{CellLayout, ChartMode, ChartModel, backstitch_thread};
use crate::heightmap::Heightmap;

/// Settings of [`stitched_preview`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StitchPreview {
    /// Pixels per stitch (default 14).
    pub px_per_stitch: u32,
    /// Fabric colour (default Aida white `#f3eee2`).
    pub fabric: Rgb,
    /// Bare fabric around the chart, in stitches (default 4).
    pub margin_st: u32,
    /// Noise seed (default 0).
    pub seed: u32,
}

impl Default for StitchPreview {
    fn default() -> Self {
        StitchPreview { px_per_stitch: 14, fabric: Rgb(0xf3, 0xee, 0xe2), margin_st: 4, seed: 0 }
    }
}

/// Coverage of a round-capped segment `a → b` of half-width `r` at `p`
/// (anti-aliased over one pixel), and the position across it (−1..1).
fn capsule(p: (f64, f64), a: (f64, f64), b: (f64, f64), r: f64) -> (f64, f64) {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let (wx, wy) = (p.0 - a.0, p.1 - a.1);
    let l2 = vx * vx + vy * vy;
    let t = if l2 > 0.0 { ((wx * vx + wy * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let (dx, dy) = (wx - t * vx, wy - t * vy);
    let d = libm::sqrt(dx * dx + dy * dy);
    let cross = if l2 > 0.0 { (wx * vy - wy * vx) / libm::sqrt(l2) } else { 0.0 };
    ((r - d + 0.5).clamp(0.0, 1.0), (cross / r.max(1e-9)).clamp(-1.0, 1.0))
}

/// A thread leg: shaded across like a twisted strand, with a faint twist.
fn thread_shade(c: Rgba, across: f64, along: f64) -> Rgba {
    let round = 1.0 - 0.35 * across * across;
    let twist = 1.0 + 0.06 * libm::sin(6.0 * along + 3.0 * across);
    mul(c, round * twist * 1.04)
}

fn legend_rgb(model: &ChartModel, i: u8) -> Option<Rgba> {
    let row = model.legend.get(usize::from(i))?;
    if row.background && !matches!(model.mode, ChartMode::Knit(_) | ChartMode::Bead(_)) {
        return None;
    }
    Some(row.thread.map_or(row.colour, |t| Rgba(t.rgb[0], t.rgb[1], t.rgb[2], 255)))
}

/// The "stitched" mock preview: the chart worked on fabric — cross
/// stitches (two shaded legs, the top leg `/`) on Aida with its holes,
/// backstitch in the backstitch thread; knitted Vs for knitting; round beads
/// with a highlight for beadwork. Opaque, `px_per_stitch` per stitch (beads
/// and knit stitches keep the chart's aspect), margin included; dpi from the
/// physical stitch pitch.
pub fn stitched_preview(model: &ChartModel, spec: &StitchPreview) -> RgbaImage {
    let p = f64::from(spec.px_per_stitch.max(4));
    let aspect = if model.pitch_mm[0] > 0.0 { model.pitch_mm[1] / model.pitch_mm[0] } else { 1.0 };
    let (sx, sy) = (p, p * aspect);
    let m = f64::from(spec.margin_st);
    let w = libm::ceil((f64::from(model.cols_st) + 2.0 * m + 0.5) * sx) as u32;
    let h = libm::ceil((f64::from(model.rows_st) + 2.0 * m + 0.5) * sy) as u32;
    let dpi = if model.pitch_mm[0] > 0.0 { p / model.pitch_mm[0] * 25.4 } else { 96.0 };
    let fabric = spec.fabric.opaque();
    let mut img = RgbaImage::new(w, h, fabric, dpi);
    let seed = spec.seed;
    let cross = matches!(model.mode, ChartMode::Cross);
    // Fabric: Aida's woven blocks with holes at the stitch corners.
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let weave = 0.96 + 0.06 * fbm(fx, fy, 0.25 * p, 2, seed);
            let mut c = mul(fabric, weave);
            if cross {
                let (u, v) = (fx / sx - m, fy / sy - m);
                let (du, dv) = (u - libm::round(u), v - libm::round(v));
                let hole = libm::sqrt(du * du + dv * dv) * sx;
                if hole < 0.12 * p + 0.5 {
                    c = mix(c, mul(fabric, 0.62), (0.12 * p + 0.5 - hole).clamp(0.0, 1.0));
                }
            }
            img.set(x, y, c);
        }
    }
    let cols = model.cols_st as usize;
    for (k, cell) in model.cells.iter().enumerate() {
        let Some(i) = cell else { continue };
        let Some(colour) = legend_rgb(model, *i) else { continue };
        let (col, row) = ((k % cols) as f64, (k / cols) as f64);
        let (ox, oy) = match model.layout {
            CellLayout::Grid => (0.0, 0.0),
            CellLayout::ColumnOffset => (0.0, if (k % cols) % 2 == 1 { 0.5 } else { 0.0 }),
            CellLayout::RowOffset => (if (k / cols) % 2 == 1 { 0.5 } else { 0.0 }, 0.0),
        };
        let x0 = (col + m + ox) * sx;
        let y0 = (row + m + oy) * sy;
        let jitter = (value_noise(col * 1.7, row * 1.3, seed ^ 0x77) - 0.5) * 0.08;
        let colour = mul(colour, 1.0 + jitter);
        let (px0, py0) = (libm::floor(x0) as i64, libm::floor(y0) as i64);
        let (px1, py1) = (libm::ceil(x0 + sx) as i64 + 1, libm::ceil(y0 + sy) as i64 + 1);
        for py in py0.max(0)..py1.min(i64::from(h)) {
            for px in px0.max(0)..px1.min(i64::from(w)) {
                let q = (px as f64 + 0.5, py as f64 + 0.5);
                let (u, v) = ((q.0 - x0) / sx, (q.1 - y0) / sy);
                let painted: Option<(Rgba, f64)> = match model.mode {
                    ChartMode::Cross => {
                        // Bottom leg `\`, then the top leg `/`.
                        let inset = 0.08 * p;
                        let r = 0.23 * p;
                        let (a1, b1) = ((x0 + inset, y0 + inset), (x0 + sx - inset, y0 + sy - inset));
                        let (a2, b2) = ((x0 + inset, y0 + sy - inset), (x0 + sx - inset, y0 + inset));
                        let (c1, t1) = capsule(q, a1, b1, r);
                        let (c2, t2) = capsule(q, a2, b2, r);
                        let mut out: Option<(Rgba, f64)> = None;
                        if c1 > 0.0 {
                            out = Some((mul(thread_shade(colour, t1, u + v), 0.9), c1));
                        }
                        if c2 > 0.0 {
                            let top = thread_shade(colour, t2, u - v);
                            out = Some(match out {
                                Some((under, cu)) => (mix(under, top, c2), cu.max(c2)),
                                None => (top, c2),
                            });
                        }
                        out
                    }
                    ChartMode::Knit(_) => {
                        // A V of two plump legs meeting at the bottom centre.
                        let r = 0.24 * sx;
                        let (c1, t1) = capsule(q, (x0 + 0.18 * sx, y0 + 0.1 * sy), (x0 + 0.5 * sx, y0 + 0.92 * sy), r);
                        let (c2, t2) = capsule(q, (x0 + 0.82 * sx, y0 + 0.1 * sy), (x0 + 0.5 * sx, y0 + 0.92 * sy), r);
                        if c1 >= c2 && c1 > 0.0 {
                            Some((thread_shade(colour, t1, 2.0 * v), c1))
                        } else if c2 > 0.0 {
                            Some((mul(thread_shade(colour, t2, 2.0 * v), 0.94), c2))
                        } else {
                            None
                        }
                    }
                    ChartMode::Bead(_) => {
                        let (cx, cy) = (x0 + 0.5 * sx, y0 + 0.5 * sy);
                        let (rx, ry) = (0.46 * sx, 0.46 * sy);
                        let (dx, dy) = ((q.0 - cx) / rx, (q.1 - cy) / ry);
                        let d = libm::sqrt(dx * dx + dy * dy);
                        let cov = ((1.0 - d) * rx.min(ry) + 0.5).clamp(0.0, 1.0);
                        (cov > 0.0).then(|| {
                            let lit = 1.0 - 0.35 * d * d;
                            let spec_d = libm::sqrt((dx + 0.35) * (dx + 0.35) + (dy + 0.35) * (dy + 0.35));
                            let shine = (1.0 - spec_d / 0.3).clamp(0.0, 1.0);
                            (mix(mul(colour, lit), Rgba(255, 255, 255, 255), 0.8 * shine), cov)
                        })
                    }
                };
                if let Some((c, cov)) = painted {
                    let _ = (u, v);
                    img.blend(px as u32, py as u32, c, cov);
                }
            }
        }
    }
    // Backstitch: thin dark thread along the merged runs.
    if cross && !model.backstitch.is_empty() {
        let t = backstitch_thread();
        let bc = Rgba(t.rgb[0], t.rgb[1], t.rgb[2], 255);
        let r = 0.07 * p + 0.3;
        for s in &model.backstitch {
            let a = ((f64::from(s.a[0]) + m) * sx, (f64::from(s.a[1]) + m) * sy);
            let b = ((f64::from(s.b[0]) + m) * sx, (f64::from(s.b[1]) + m) * sy);
            let (x0, x1) = (a.0.min(b.0) - r - 1.0, a.0.max(b.0) + r + 1.0);
            let (y0, y1) = (a.1.min(b.1) - r - 1.0, a.1.max(b.1) + r + 1.0);
            for py in (y0.max(0.0) as u32)..(y1.max(0.0) as u32).min(h) {
                for px in (x0.max(0.0) as u32)..(x1.max(0.0) as u32).min(w) {
                    let q = (f64::from(px) + 0.5, f64::from(py) + 0.5);
                    let (c, t) = capsule(q, a, b, r);
                    if c > 0.0 {
                        img.blend(px, py, mul(bc, 1.0 + 0.5 * (1.0 - t * t)), c);
                    }
                }
            }
        }
    }
    img
}

/// What an [`engraved_preview`] is cut in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EngraveFinish {
    /// Carved hardwood with a horizontal grain.
    #[default]
    Wood,
    /// Brushed metal with specular highlights.
    Metal,
}

/// Settings of [`engraved_preview`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngravePreview {
    /// Material look.
    pub finish: EngraveFinish,
    /// Light direction in degrees from +x, counter-clockwise on screen (default 135: top left).
    pub light_deg: f64,
    /// Relief exaggeration (default 2).
    pub relief: f64,
    /// Noise seed (default 0).
    pub seed: u32,
}

impl Default for EngravePreview {
    fn default() -> Self {
        EngravePreview { finish: EngraveFinish::Wood, light_deg: 135.0, relief: 2.0, seed: 0 }
    }
}

/// The "engraved" mock preview: a heightmap ([`crate::heightmap`]) lit
/// as a carved surface — normals from the height slopes, a low light from
/// `light_deg`, wood (grain, darker in the cuts) or metal (brushed, specular).
/// Opaque, one pixel per heightmap pixel, dpi from its `px_per_mm`.
pub fn engraved_preview(map: &Heightmap, spec: &EngravePreview) -> RgbaImage {
    let (w, h) = (map.width_px, map.height_px);
    let dpi = map.px_per_mm * 25.4;
    let mut img = RgbaImage::new(w, h, Rgba(0, 0, 0, 255), dpi);
    if w == 0 || h == 0 {
        return img;
    }
    let hmax = f64::from(map.heights.iter().copied().fold(0.0f32, f32::max)).max(1e-6);
    let at = |x: i64, y: i64| -> f64 {
        let x = x.clamp(0, i64::from(w) - 1) as usize;
        let y = y.clamp(0, i64::from(h) - 1) as usize;
        f64::from(map.heights[y * w as usize + x])
    };
    let a = spec.light_deg.to_radians();
    let (lx, ly, lz) = (libm::cos(a), -libm::sin(a), 1.1);
    let ln = libm::sqrt(lx * lx + ly * ly + lz * lz);
    let (lx, ly, lz) = (lx / ln, ly / ln, lz / ln);
    let flat = lz;
    let k = spec.relief.max(0.0) * map.px_per_mm;
    let seed = spec.seed;
    let ppm = map.px_per_mm.max(1e-6);
    let mut row: Vec<Rgba> = Vec::with_capacity(w as usize);
    for y in 0..h {
        row.clear();
        for x in 0..w {
            let (xi, yi) = (i64::from(x), i64::from(y));
            let gx = (at(xi + 1, yi) - at(xi - 1, yi)) * 0.5 * k;
            let gy = (at(xi, yi + 1) - at(xi, yi - 1)) * 0.5 * k;
            let (nx, ny, nz) = (-gx, -gy, 1.0);
            let nn = libm::sqrt(nx * nx + ny * ny + nz * nz);
            let (nx, ny, nz) = (nx / nn, ny / nn, nz / nn);
            let lambert = (nx * lx + ny * ly + nz * lz).max(0.0) / flat;
            let t = at(xi, yi) / hmax; // 0 = cut floor, 1 = top surface
            let (fx, fy) = (f64::from(x) / ppm, f64::from(y) / ppm);
            let c = match spec.finish {
                EngraveFinish::Wood => {
                    let warp = 3.0 * fbm(fx, fy, 6.0, 3, seed);
                    let ring = 0.5 + 0.5 * libm::sin((fy + warp) * core::f64::consts::TAU / 1.6);
                    let light = Rgba(0xd9, 0xae, 0x74, 255);
                    let dark = Rgba(0x8e, 0x5c, 0x2e, 255);
                    let base = mix(dark, light, 0.35 + 0.45 * t + 0.2 * ring * (0.4 + 0.6 * t));
                    let fibre = 0.95 + 0.1 * fbm(fx * 0.25, fy * 3.0, 1.0, 2, seed ^ 0x33);
                    mul(base, (0.45 + 0.55 * lambert) * fibre)
                }
                EngraveFinish::Metal => {
                    let brushed = 0.93 + 0.1 * fbm(fx * 0.05, fy * 4.0, 1.0, 2, seed ^ 0x44);
                    let base = mix(Rgba(0x5a, 0x5e, 0x66, 255), Rgba(0xc4, 0xc8, 0xcf, 255), 0.4 + 0.6 * t);
                    let (hx, hy, hz) = (lx, ly, lz + 1.0);
                    let hn = libm::sqrt(hx * hx + hy * hy + hz * hz);
                    let ndh = ((nx * hx + ny * hy + nz * hz) / hn).max(0.0);
                    let spec_l = libm::pow(ndh, 60.0) * 0.8;
                    let lit = mul(base, (0.35 + 0.65 * lambert) * brushed);
                    mix(lit, Rgba(255, 255, 255, 255), spec_l)
                }
            };
            row.push(c);
        }
        for (x, c) in row.iter().enumerate() {
            img.set(x as u32, y, *c);
        }
    }
    img
}
