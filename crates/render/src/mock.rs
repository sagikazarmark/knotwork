//! Mock previews: pixel effects that show a design as it
//! would look made — painted on a wall here; stitched and engraved in
//! `knotwork-fab`, which has the chart and heightmap models. Pure functions of
//! their inputs: the noise is an integer hash, so previews are identical on
//! every platform.

use crate::types::RgbaImage;
use knotwork_geom::{Rgb, Rgba};

/// A hash of a lattice point to `[0, 1)`.
fn hash(x: i64, y: i64, seed: u32) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ u64::from(seed).wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth value noise in `[0, 1]` at `(x, y)` (lattice spacing 1).
pub fn value_noise(x: f64, y: f64, seed: u32) -> f64 {
    let (x0, y0) = (libm::floor(x), libm::floor(y));
    let (fx, fy) = (x - x0, y - y0);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(fx), s(fy));
    let (ix, iy) = (x0 as i64, y0 as i64);
    let a = hash(ix, iy, seed);
    let b = hash(ix + 1, iy, seed);
    let c = hash(ix, iy + 1, seed);
    let d = hash(ix + 1, iy + 1, seed);
    let top = a + (b - a) * u;
    let bot = c + (d - c) * u;
    top + (bot - top) * v
}

/// Fractal value noise in `[0, 1]`: `octaves` layers, each at twice the
/// frequency and half the amplitude of the last; `scale` is the feature size
/// of the first, in the units of `x` and `y`.
pub fn fbm(x: f64, y: f64, scale: f64, octaves: u32, seed: u32) -> f64 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    let mut f = 1.0 / scale.max(1e-9);
    for o in 0..octaves.max(1) {
        sum += amp * value_noise(x * f, y * f, seed.wrapping_add(o * 101));
        norm += amp;
        amp *= 0.5;
        f *= 2.0;
    }
    sum / norm
}

/// Bilinear sample of `img` at pixel coordinates `(x, y)` (pixel centres at
/// `+0.5`), premultiplied while mixing; transparent outside.
pub fn sample(img: &RgbaImage, x: f64, y: f64) -> Rgba {
    let (x, y) = (x - 0.5, y - 0.5);
    let (x0, y0) = (libm::floor(x), libm::floor(y));
    let (fx, fy) = (x - x0, y - y0);
    let mut acc = [0.0f64; 4];
    for (dx, dy, w) in
        [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)]
    {
        let (px, py) = (x0 as i64 + dx, y0 as i64 + dy);
        if px < 0 || py < 0 {
            continue;
        }
        let c = img.get(px as u32, py as u32);
        let a = f64::from(c.3) / 255.0;
        acc[0] += w * a * f64::from(c.0);
        acc[1] += w * a * f64::from(c.1);
        acc[2] += w * a * f64::from(c.2);
        acc[3] += w * a;
    }
    if acc[3] <= 1e-9 {
        return Rgba(0, 0, 0, 0);
    }
    let ch = |v: f64| libm::round(v / acc[3]).clamp(0.0, 255.0) as u8;
    Rgba(ch(acc[0]), ch(acc[1]), ch(acc[2]), libm::round(acc[3] * 255.0).clamp(0.0, 255.0) as u8)
}

/// Settings of [`wall_preview`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallPreview {
    /// Plaster colour (default warm white `#e6dfd0`).
    pub plaster: Rgb,
    /// Plaster relief, 0..=1 (default 0.5): bumps lit from the top left.
    pub texture: f64,
    /// Edge roughness of the paint, mm (default 0.25): how far brush edges wander.
    pub roughness_mm: f64,
    /// Patchiness of the paint, 0..=1 (default 0.25): thin, dry-brushed spots.
    pub patchiness: f64,
    /// Bare wall around the design, mm (default 10).
    pub margin_mm: f64,
    /// Noise seed (default 0).
    pub seed: u32,
}

impl Default for WallPreview {
    fn default() -> Self {
        WallPreview {
            plaster: Rgb(0xe6, 0xdf, 0xd0),
            texture: 0.5,
            roughness_mm: 0.25,
            patchiness: 0.25,
            margin_mm: 10.0,
            seed: 0,
        }
    }
}

/// The "painted wall" mock preview: `paint` — the Finished drawing
/// rendered over transparency at its dpi — painted on rough plaster: the
/// plaster's relief shades wall and paint alike, brush edges wander by up to
/// `roughness_mm`, and the paint thins in patches. Opaque, the size of
/// `paint` plus the margin on every side, same dpi.
pub fn wall_preview(paint: &RgbaImage, spec: &WallPreview) -> RgbaImage {
    let px_mm = paint.dpi / 25.4;
    let m = libm::round(spec.margin_mm.max(0.0) * px_mm) as u32;
    let (w, h) = (paint.width + 2 * m, paint.height + 2 * m);
    let mut out = RgbaImage::new(w, h, spec.plaster.opaque(), paint.dpi);
    let seed = spec.seed;
    let tex = spec.texture.clamp(0.0, 1.0);
    let rough = spec.roughness_mm.max(0.0) * px_mm;
    let patch = spec.patchiness.clamp(0.0, 1.0);
    // Feature sizes in pixels: plaster lumps ~3 mm, grit ~0.3 mm.
    let lump = 3.0 * px_mm;
    let grit = (0.3 * px_mm).max(1.0);
    let height = |x: f64, y: f64| 0.7 * fbm(x, y, lump, 3, seed) + 0.3 * fbm(x, y, grit, 2, seed ^ 0x55);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            // Relief: the height's slope towards the light (top left).
            let hz = height(fx, fy);
            let slope = (height(fx - 1.0, fy - 1.0) - height(fx + 1.0, fy + 1.0)) * lump / 4.0;
            let shade = 1.0 + tex * (0.6 * slope + 0.12 * (hz - 0.5));
            let wall = mul(spec.plaster.opaque(), shade);
            // Paint: sampled with wandering edges, thinned in patches.
            let dx = (fbm(fx, fy, 2.0 * grit + rough, 2, seed ^ 0xA1) - 0.5) * 2.0 * rough;
            let dy = (fbm(fx, fy, 2.0 * grit + rough, 2, seed ^ 0xB2) - 0.5) * 2.0 * rough;
            let p = sample(paint, fx - f64::from(m) + dx, fy - f64::from(m) + dy);
            let mut c = wall;
            if p.3 > 0 {
                let thin = 1.0 - patch * smoothstep(0.55, 0.85, fbm(fx, fy, 1.5 * lump, 3, seed ^ 0xC3));
                let a = f64::from(p.3) / 255.0 * thin * (0.92 + 0.08 * hz);
                let painted = mul(p, shade);
                c = mix(wall, painted, a);
            }
            out.set(x, y, c);
        }
    }
    out
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `c` with its colour channels scaled by `k` (alpha kept).
pub fn mul(c: Rgba, k: f64) -> Rgba {
    let ch = |v: u8| libm::round(f64::from(v) * k).clamp(0.0, 255.0) as u8;
    Rgba(ch(c.0), ch(c.1), ch(c.2), c.3)
}

/// `a` mixed towards `b` by `t ∈ [0, 1]` (alpha of `a`).
pub fn mix(a: Rgba, b: Rgba, t: f64) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| libm::round(f64::from(x) + (f64::from(y) - f64::from(x)) * t).clamp(0.0, 255.0) as u8;
    Rgba(ch(a.0, b.0), ch(a.1, b.1), ch(a.2, b.2), a.3)
}
