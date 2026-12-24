//! The Solid Purpose: a Scene's Centrelines, lifted, swept with a cross-section
//! into one closed mesh on a flat or
//! cylindrical surface, with the printability checks and the weight.
//!
//! **How the body is built.** Every Strand sweeps its [`CrossSection`] along
//! its lifted Centreline with the section's plane across the Centreline's plan
//! tangent and its height along the surface normal: at a plan point `u` from
//! the Centreline the Strand occupies `[z + lo(u), z + hi(u)]` (`z` the lift).
//! The body is the union of the sweeps, closed into **one interval per plan
//! point** — where an over Pass covers an under Pass, the space between them is
//! filled, so the Strands are **fused at every Crossing** and the knot is one
//! shell. A base band adds the interval `[−h/2 − s/2 − band, −h/2 − s/2]`
//! (in the section-centroid frame) under the whole strip, giving a smooth
//! inner surface.
//!
//! The union is meshed as a two-sided height field over its footprint: the
//! footprint's signed distance (distance to the nearest Centreline minus
//! `w/2`, or the band's rectangle) is sampled on a regular grid, boundary
//! points are found on the grid edges by root finding (marching squares, with
//! saddles resolved at the cell centre), and each cell's inside polygon is
//! emitted twice — on the upper and on the lower surface — with walls along
//! the footprint boundary wherever the section has height there (a round
//! section closes to a knife edge, so its upper and lower boundary vertices are
//! one vertex). The result is closed, consistently oriented and free of
//! self-intersections by construction; [`manifold_check`] verifies it.
//!
//! **Surfaces.** `Flat` extrudes in place (pendants, tiles): `+z` up, the
//! Scene's `y` flipped so the design reads from above, the lowest point at
//! `z = 0`. `Cylinder` maps the Scene's strip `x ∈ [x₀, x₀ + W)` to the angle
//! `θ = 2π (x − x₀)/W` — the seam closes exactly — and the height to the radius
//! `r = r_c + z`, `r_c = ID/2 + band + h/2 + s/2`, so the innermost surface is
//! at `ID/2 + band` (the inner diameter is preserved by construction) and the
//! width along the surface is arc length at `r_c` when `W = 2π·r_c` (the size
//! run makes it so via `batch::ring_run_cells`; otherwise a C13 warning reports
//! the stretch). The Scene's `y` becomes the ring axis `z`.

use alloc::borrow::Cow;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::f64::consts::PI;

use knotwork_geom::{LiftProfile, Scene, lift_paths};

use crate::Error;
use crate::material::Material;
use crate::mesh::{Mesh, norm};
use crate::report::{CheckCode, FixAction, Issue, Location, Measure, Param, Params, Severity, round3};
use crate::ring::{RingSize, ring_inner_diameter};
use crate::validate::{fix, issue, mm, params};

/// Default triangle budget (`max_triangles`, check M01).
pub const MAX_TRIANGLES: u32 = 500_000;
/// Largest height-field grid, in samples; the resolution coarsens to stay below it.
pub const MAX_GRID_POINTS: usize = 3_000_000;
/// Tolerance of the measured inner diameter against the ring size.
pub const RING_ID_TOL_MM: f64 = 0.02;
/// Stretch of the design around a cylinder above which C13 warns.
pub const RING_STRETCH_WARN: f64 = 0.005;
/// Thinnest wall at the edge of a section, mm: a round edge ends in a 20 µm
/// wall rather than a knife edge, so the mesh has no µm-thin slivers.
pub const MIN_EDGE_MM: f64 = 0.02;
/// Default flat fraction of the D section.
pub const D_FLAT_FRAC: f64 = 0.7;

/// The surface a Solid is built on.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum Surface {
    /// In the plane: pendants, tiles, plaques.
    Flat,
    /// A ring or bangle: the Scene's strip wraps once round a cylinder of
    /// this inner diameter (the band height is the design's).
    Cylinder {
        /// Inner diameter, mm.
        inner_dia_mm: f64,
    },
}

/// The cross-section swept along every Strand. The
/// width is always the Ribbon Width `w`; the thickness `s` depends on the kind.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum CrossSection {
    /// A round wire ⌀ `w` (`s = w`).
    Round,
    /// A half disc ⌀ `w`, flat face inward (`s = w/2`).
    HalfRound,
    /// A disc ⌀ `w` with a flat inner face `flat_frac · w` wide
    /// (`s = w/2 · (1 + √(1 − flat_frac²))`; 1 is the half-round).
    D {
        /// Width of the flat face as a fraction of `w`, `(0, 1]`.
        flat_frac: f64,
    },
    /// A flat strip `w × thick_mm` with square edges.
    Flat {
        /// Thickness, mm.
        thick_mm: f64,
    },
    /// A strip `w × thick_mm` with its four edges rounded to `r_mm`.
    RoundedRect {
        /// Thickness, mm.
        thick_mm: f64,
        /// Edge radius, mm (at most half the smaller side).
        r_mm: f64,
    },
}

impl CrossSection {
    /// The D section with the default flat ([`D_FLAT_FRAC`]).
    pub const fn d() -> CrossSection {
        CrossSection::D { flat_frac: D_FLAT_FRAC }
    }

    /// The CLI / report spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            CrossSection::Round => "round",
            CrossSection::HalfRound => "half_round",
            CrossSection::D { .. } => "d",
            CrossSection::Flat { .. } => "flat",
            CrossSection::RoundedRect { .. } => "rounded_rect",
        }
    }

    /// Thickness `s` for a Ribbon Width `w`, mm.
    pub fn thickness_mm(self, w: f64) -> f64 {
        let r = 0.5 * w;
        match self {
            CrossSection::Round => w,
            CrossSection::HalfRound => r,
            CrossSection::D { flat_frac } => {
                let f = flat_frac.clamp(1e-6, 1.0);
                r * (1.0 + libm::sqrt(1.0 - f * f))
            }
            CrossSection::Flat { thick_mm } | CrossSection::RoundedRect { thick_mm, .. } => thick_mm.max(0.0),
        }
    }

    /// The section's extent `(lo, hi)` at `u` from the Centreline (`|u| ≤
    /// w/2`, clamped), measured from the middle of its thickness, so that the
    /// lowest `lo` is `−s/2` and the highest `hi` is `s/2`.
    pub fn profile(self, w: f64, u: f64) -> (f64, f64) {
        let r = 0.5 * w;
        let u = u.abs().min(r);
        let s = self.thickness_mm(w);
        let circle = |r: f64, u: f64| libm::sqrt((r * r - u * u).max(0.0));
        match self {
            CrossSection::Round => {
                let c = circle(r, u);
                (-c, c)
            }
            CrossSection::HalfRound => (-0.5 * s, -0.5 * s + circle(r, u)),
            CrossSection::D { flat_frac } => {
                // Circle centred at 0, flat at −d; mid-thickness at (r − d)/2.
                let f = flat_frac.clamp(1e-6, 1.0);
                let d = r * libm::sqrt(1.0 - f * f);
                let mid = 0.5 * (r - d);
                let c = circle(r, u);
                ((-c).max(-d) - mid, c - mid)
            }
            CrossSection::Flat { .. } => (-0.5 * s, 0.5 * s),
            CrossSection::RoundedRect { r_mm, .. } => {
                let rr = r_mm.clamp(0.0, 0.5 * w.min(s));
                let straight = r - rr;
                if u <= straight || rr <= 0.0 {
                    (-0.5 * s, 0.5 * s)
                } else {
                    let h = 0.5 * s - rr + circle(rr, u - straight);
                    (-h, h)
                }
            }
        }
    }
}

/// Solid settings.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolidSpec {
    /// The surface.
    pub surface: Surface,
    /// The swept section.
    pub cross_section: CrossSection,
    /// Height between an over and an under Pass's centrelines, mm; `None` =
    /// the section thickness (the over section rests on the under one).
    pub weave_height_mm: Option<f64>,
    /// How the height moves between Crossings.
    pub lift: LiftProfile,
    /// A solid band under the knot (a comfortable inner surface), mm thick.
    pub base_band_mm: Option<f64>,
    /// The ring size the inner diameter came from (reported, and checked
    /// against the measured mesh).
    pub ring_size: Option<RingSize>,
    /// Height-field grid spacing, mm; `None` = `w/12` within 0.04–1 mm.
    pub resolution_mm: Option<f64>,
    /// Triangle budget (M01 warns above it).
    pub max_triangles: u32,
    /// Accept a body of several shells (separate pieces) without a C13 error.
    pub allow_multi_shell: bool,
}

impl Default for SolidSpec {
    fn default() -> Self {
        SolidSpec {
            surface: Surface::Flat,
            cross_section: CrossSection::Round,
            weave_height_mm: None,
            lift: LiftProfile::default(),
            base_band_mm: None,
            ring_size: None,
            resolution_mm: None,
            max_triangles: MAX_TRIANGLES,
            allow_multi_shell: false,
        }
    }
}

impl SolidSpec {
    /// A ring of `size`: a cylinder of its inner diameter.
    pub fn ring(size: RingSize) -> SolidSpec {
        SolidSpec {
            surface: Surface::Cylinder { inner_dia_mm: ring_inner_diameter(size) },
            ring_size: Some(size),
            ..SolidSpec::default()
        }
    }

    /// The weave height for Ribbon Width `w`, mm.
    pub fn weave_height(&self, w: f64) -> f64 {
        match self.weave_height_mm {
            Some(h) if h.is_finite() && h >= 0.0 => h,
            _ => self.cross_section.thickness_mm(w),
        }
    }

    /// The base band thickness, mm (0 without one).
    pub fn band(&self) -> f64 {
        self.base_band_mm.filter(|b| b.is_finite() && *b > 0.0).unwrap_or(0.0)
    }

    /// The section-centroid radius `r_c = ID/2 + band + h/2 + s/2` of a
    /// cylinder for Width `w`; `None` on a flat surface.
    pub fn centroid_radius_mm(&self, w: f64) -> Option<f64> {
        match self.surface {
            Surface::Cylinder { inner_dia_mm } => Some(
                0.5 * inner_dia_mm
                    + self.band()
                    + 0.5 * self.weave_height(w)
                    + 0.5 * self.cross_section.thickness_mm(w),
            ),
            Surface::Flat => None,
        }
    }

    /// The diameter at which the design's width is arc length, `2·r_c` — the
    /// `surface_dia_mm` of a `batch::SizeBase` and `ring_run_cells`.
    pub fn surface_diameter_mm(&self, w: f64) -> Option<f64> {
        self.centroid_radius_mm(w).map(|r| 2.0 * r)
    }
}

/// Measurements of a built Solid.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolidStats {
    /// Section width (the Ribbon Width), mm.
    pub width_mm: f64,
    /// Section thickness, mm.
    pub thickness_mm: f64,
    /// Weave height, mm.
    pub weave_height_mm: f64,
    /// Base band, mm (0 without).
    pub band_mm: f64,
    /// Height-field grid spacing used, mm.
    pub resolution_mm: f64,
    /// Cylinder: the inner diameter asked for, mm.
    pub inner_dia_mm: Option<f64>,
    /// Cylinder: the smallest radius of the mesh × 2, mm.
    pub measured_inner_dia_mm: Option<f64>,
    /// Cylinder: the largest radius of the mesh × 2, mm.
    pub outer_dia_mm: Option<f64>,
    /// Cylinder: the section-centroid radius `r_c`, mm.
    pub centroid_radius_mm: Option<f64>,
    /// The design's width (the strip `W` on a cylinder), mm.
    pub design_width_mm: f64,
    /// Cylinder: `W / (2π·r_c) − 1` (0 when the width is exact arc length).
    pub stretch: f64,
    /// Extent along the ring axis (cylinder) or the plan size (flat), mm.
    pub size_mm: [f64; 3],
    /// Openings through the body (holes between Strands).
    pub holes: u32,
    /// Narrowest opening, mm (a lower bound above 1 mm).
    pub min_hole_mm: Option<f64>,
    /// Share of the surface facing down more than 45° when printed as
    /// placed (cylinders stand on their axis), percent.
    pub overhang_pct: f64,
    /// Volume, mm³.
    pub volume_mm3: f64,
    /// Strands swept.
    pub strands: u32,
    /// The Source is wrapped (the seam joins Strands rather than Grid borders).
    pub seamless: bool,
}

/// A built Solid: the mesh and its measurements.
#[derive(Clone, Debug, PartialEq)]
pub struct Solid {
    /// The closed mesh.
    pub mesh: Mesh,
    /// Measurements.
    pub stats: SolidStats,
}

/// `volume_mm3 / 1000 × density_g_cm3`.
pub fn weight_g(volume_mm3: f64, density_g_cm3: f64) -> f64 {
    volume_mm3 / 1000.0 * density_g_cm3
}

/// The mesh of [`solid`].
pub fn solid_mesh(scene: &Scene, spec: &SolidSpec) -> Result<Mesh, Error> {
    solid(scene, spec).map(|s| s.mesh)
}

/// A 3D segment of a lifted Centreline in plan coordinates with heights.
#[derive(Clone, Copy, Debug)]
struct Seg {
    a: [f64; 2],
    b: [f64; 2],
    za: f64,
    zb: f64,
}

/// What the union occupies at a plan point.
#[derive(Clone, Copy, Debug)]
struct Sample {
    /// Signed distance to the footprint boundary (negative inside).
    phi: f64,
    /// Lowest and highest height (valid when `phi ≤ 0` or near the boundary).
    lo: f64,
    hi: f64,
    any: bool,
}

/// The swept union as a field over the plan.
struct Field {
    segs: Vec<Seg>,
    /// Bucket grid over the domain.
    bx0: f64,
    by0: f64,
    bsize: f64,
    bnx: usize,
    bny: usize,
    buckets: Vec<Vec<u32>>,
    half_w: f64,
    section: CrossSection,
    w: f64,
    /// Query reach beyond `w/2`, mm.
    reach: f64,
    /// Width of the edge band where the section is linearised, mm.
    edge_band: f64,
    /// Boundary points take every component whose edge is this close, mm.
    edge_tol: f64,
    /// Band: `y` range (and `x` range when flat) and its height interval.
    band: Option<([f64; 2], Option<[f64; 2]>, f64, f64)>,
}

impl Field {
    fn bucket_range(&self, v: f64, origin: f64, n: usize) -> (usize, usize) {
        let lo = libm::floor((v - self.half_w - self.reach - origin) / self.bsize).max(0.0) as usize;
        let hi = libm::floor((v + self.half_w + self.reach - origin) / self.bsize).max(0.0) as usize;
        (lo.min(n.saturating_sub(1)), hi.min(n.saturating_sub(1)))
    }

    /// The union at `p`: heights of every Strand within `w/2`; on the
    /// boundary (`edge`), of every Strand (or the band) whose edge is within
    /// `edge_tol` of the nearest one — near a re-entrant corner of a Crossing
    /// that spans both Passes (a short wall, the end of the fill between
    /// them), so the surface never steps a weave height between two
    /// neighbouring thin boundary walls (nearly coplanar after the cylinder
    /// map, they could cross).
    fn eval(&self, p: [f64; 2], edge: bool) -> Sample {
        let mut best = f64::INFINITY;
        let mut near: Vec<(f64, f64)> = Vec::new();
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        let (i0, i1) = self.bucket_range(p[0], self.bx0, self.bnx);
        let (j0, j1) = self.bucket_range(p[1], self.by0, self.bny);
        for j in j0..=j1 {
            for i in i0..=i1 {
                for &k in &self.buckets[j * self.bnx + i] {
                    let s = &self.segs[k as usize];
                    let d = [s.b[0] - s.a[0], s.b[1] - s.a[1]];
                    let l2 = d[0] * d[0] + d[1] * d[1];
                    let f = if l2 > 0.0 {
                        (((p[0] - s.a[0]) * d[0] + (p[1] - s.a[1]) * d[1]) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let q = [s.a[0] + f * d[0], s.a[1] + f * d[1]];
                    let dist = libm::hypot(p[0] - q[0], p[1] - q[1]);
                    if dist < best {
                        best = dist;
                    }
                    if edge && dist <= self.half_w + self.edge_tol + self.reach {
                        near.push((dist, s.za + f * (s.zb - s.za)));
                    }
                    if !edge && dist <= self.half_w {
                        let z = s.za + f * (s.zb - s.za);
                        let (a, b) = self.section_at(dist);
                        lo = lo.min(z + a);
                        hi = hi.max(z + b);
                    }
                }
            }
        }
        let mut phi = if best.is_finite() { best - self.half_w } else { self.reach };
        phi = phi.min(self.reach);
        if edge {
            for &(d, z) in near.iter().filter(|(d, _)| *d <= best + self.edge_tol) {
                let (a, b) = self.section_at(d.min(self.half_w));
                lo = lo.min(z + a);
                hi = hi.max(z + b);
            }
        }
        if let Some((ys, xs, blo, bhi)) = self.band {
            let mut pb = (ys[0] - p[1]).max(p[1] - ys[1]);
            if let Some(xs) = xs {
                pb = pb.max(xs[0] - p[0]).max(p[0] - xs[1]);
            }
            if edge && pb < phi - self.edge_tol {
                (lo, hi) = (blo, bhi);
            } else if (edge && pb <= phi + self.edge_tol) || (!edge && pb <= 0.0) {
                lo = lo.min(blo);
                hi = hi.max(bhi);
            }
            phi = phi.min(pb);
        }
        Sample { phi, lo, hi, any: lo <= hi }
    }

    /// The section at `dist` from the Centreline, linear in the distance to the
    /// edge over the last `edge_band` (a round edge is steep there; sampled on
    /// the grid it would come out saw-toothed, linear it meshes as a plane).
    fn section_at(&self, dist: f64) -> (f64, f64) {
        let e = self.half_w - dist;
        if e >= self.edge_band {
            return self.section.profile(self.w, dist);
        }
        let edge = self.section.profile(self.w, self.half_w);
        let inner = self.section.profile(self.w, self.half_w - self.edge_band);
        let k = (e / self.edge_band).clamp(0.0, 1.0);
        let lo = edge.0 + k * (inner.0 - edge.0);
        // A knife edge would leave µm-thin slivers that rounding can fold;
        // the edge keeps a wall of MIN_EDGE_MM.
        (lo, (edge.1 + k * (inner.1 - edge.1)).max(lo + MIN_EDGE_MM))
    }

    fn phi(&self, p: [f64; 2]) -> f64 {
        nudge(self.eval(p, true).phi)
    }
}

/// Keeps grid samples off the boundary: `|φ| < 1e-9` counts as outside.
fn nudge(phi: f64) -> f64 {
    if phi.abs() < 1e-9 { 1e-9 } else { phi }
}

/// The strip of a Scene on a cylinder: `(x₀, W)` from the Construction sheet's
/// dots (wrapped Sources draw the strip from the seam), else from the second
/// drawing of a seam Crossing, else the bounds.
fn strip(scene: &Scene) -> (f64, f64, bool) {
    let seamless = scene.crossings.iter().enumerate().any(|(i, c)| c.index as usize != i);
    if let Some(c) = &scene.construction
        && !c.primary_dots.is_empty()
    {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &c.primary_dots {
            lo = lo.min(p.x);
            hi = hi.max(p.x);
        }
        if hi > lo {
            return (lo, hi - lo, seamless);
        }
    }
    for (i, c) in scene.crossings.iter().enumerate() {
        if c.index as usize != i
            && let Some(first) = scene.crossings.get(c.index as usize)
        {
            let w = (c.at.x - first.at.x).abs();
            if w > 1e-6 {
                return (c.at.x.min(first.at.x), w, true);
            }
        }
    }
    (scene.bounds.x0, scene.bounds.width(), seamless)
}

/// Clips a plan segment to `x ∈ [x0, x1]`.
fn clip_x(s: Seg, x0: f64, x1: f64) -> Option<Seg> {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let dx = s.b[0] - s.a[0];
    for (edge, sign) in [(x0, 1.0), (x1, -1.0)] {
        // Keep sign·(x − edge) ≥ 0.
        let fa = sign * (s.a[0] - edge);
        let fd = sign * dx;
        if fd.abs() < 1e-15 {
            if fa < 0.0 {
                return None;
            }
        } else {
            let t = -fa / fd;
            if fd > 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if t1 - t0 <= 1e-12 {
        return None;
    }
    let at = |t: f64| [s.a[0] + t * dx, s.a[1] + t * (s.b[1] - s.a[1])];
    let z = |t: f64| s.za + t * (s.zb - s.za);
    Some(Seg { a: at(t0), b: at(t1), za: z(t0), zb: z(t1) })
}

/// What [`solid`] and [`solid_curves`] sweep: the lifted Centrelines as plan
/// segments with heights (clipped to the strip on a cylinder), in pieces of
/// consecutive segments per Strand, and the footprint's extent.
struct Input {
    w: f64,
    s: f64,
    h: f64,
    band: f64,
    section: CrossSection,
    cylinder: Option<f64>,
    sx0: f64,
    sw: f64,
    seamless: bool,
    pieces: Vec<(u32, Vec<Seg>)>,
    fx0: f64,
    fx1: f64,
    fy0: f64,
    fy1: f64,
}

fn input(scene: &Scene, spec: &SolidSpec, curves: bool) -> Result<Input, Error> {
    crate::require_full_scene(scene)?;
    let w = scene.width_mm;
    if !(w.is_finite() && w > 0.0) {
        return Err(Error::InvalidSetting("the Ribbon Width must be positive"));
    }
    let section = spec.cross_section;
    let s = section.thickness_mm(w);
    if !(s.is_finite() && s > 0.0) {
        return Err(Error::InvalidSetting("the cross-section has no thickness"));
    }
    let h = spec.weave_height(w);
    let band = spec.band();
    let cylinder = match spec.surface {
        Surface::Cylinder { inner_dia_mm } => {
            if !(inner_dia_mm.is_finite() && inner_dia_mm > 0.0) {
                return Err(Error::InvalidSetting("the inner diameter must be positive"));
            }
            if scene.summary.validity.contains("open") {
                return Err(Error::RequiresClosedStrands);
            }
            Some(inner_dia_mm)
        }
        Surface::Flat => None,
    };
    // The lift is steep halfway between Crossings (Glassner n = 3.5): curves
    // for hand-off sample it finer than the mesh needs.
    let step = if curves { 0.1_f64.min(w / 10.0) } else { 0.25_f64.min(w / 4.0) };
    let lifted = lift_paths(scene, h, spec.lift, step);
    if lifted.is_empty() {
        return Err(Error::InvalidGeometry("the Scene has no Centrelines"));
    }
    let (sx0, sw, seamless) = strip(scene);
    // Pieces of consecutive segments (a cylinder clips them to the strip).
    let mut pieces: Vec<(u32, Vec<Seg>)> = Vec::new();
    for l in &lifted {
        let mut cur: Vec<Seg> = Vec::new();
        for p in l.points.windows(2) {
            let seg = Seg { a: [p[0].at.x, p[0].at.y], b: [p[1].at.x, p[1].at.y], za: p[0].z_mm, zb: p[1].z_mm };
            let kept = if cylinder.is_some() { clip_x(seg, sx0, sx0 + sw) } else { (seg.a != seg.b).then_some(seg) };
            match kept {
                Some(c) if cur.last().is_none_or(|q| q.b == c.a) => cur.push(c),
                Some(c) => {
                    pieces.push((l.strand, core::mem::take(&mut cur)));
                    cur.push(c);
                }
                None if !cur.is_empty() => pieces.push((l.strand, core::mem::take(&mut cur))),
                None => {}
            }
        }
        if !cur.is_empty() {
            pieces.push((l.strand, cur));
        }
    }
    if pieces.is_empty() {
        return Err(Error::InvalidGeometry("the Scene has no Centrelines on its strip"));
    }
    let (mut fx0, mut fx1, mut fy0, mut fy1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for g in pieces.iter().flat_map(|(_, p)| p) {
        for p in [g.a, g.b] {
            fx0 = fx0.min(p[0]);
            fx1 = fx1.max(p[0]);
            fy0 = fy0.min(p[1]);
            fy1 = fy1.max(p[1]);
        }
    }
    let hw = 0.5 * w;
    Ok(Input {
        w,
        s,
        h,
        band,
        section,
        cylinder,
        sx0,
        sw,
        seamless,
        pieces,
        fx0: fx0 - hw,
        fx1: fx1 + hw,
        fy0: fy0 - hw,
        fy1: fy1 + hw,
    })
}

/// A lifted Centreline in the Solid's 3D frame: the middle of the section,
/// in the same coordinates as [`solid`]'s mesh (the Blender hand-off).
#[derive(Clone, Debug, PartialEq)]
pub struct SolidCurve {
    /// Strand index.
    pub strand: u32,
    /// Closed (the last point joins the first).
    pub closed: bool,
    /// Points, mm, at most a tenth of the Width apart along the plan.
    pub points: Vec<[f64; 3]>,
}

/// The lifted Centrelines of [`solid`] mapped onto its surface: each Strand's
/// pieces, joined across the seam on a cylinder (so a closed Strand is one
/// closed curve), at the height of the section's middle. The mesh is these
/// curves swept with the section (and fused at the Crossings).
pub fn solid_curves(scene: &Scene, spec: &SolidSpec) -> Result<Vec<SolidCurve>, Error> {
    let inp = input(scene, spec, true)?;
    let r_c = spec.centroid_radius_mm(inp.w);
    let flat_lift = 0.5 * inp.h + 0.5 * inp.s + inp.band;
    let map = |x: f64, y: f64, v: f64| -> [f64; 3] {
        match r_c {
            Some(rc) => {
                let t = 2.0 * PI * (x - inp.sx0) / inp.sw;
                let r = rc + v;
                [r * libm::cos(t), r * libm::sin(t), inp.fy1 - y]
            }
            None => [x - inp.fx0, inp.fy1 - y, v + flat_lift],
        }
    };
    // Plan polylines per piece: (strand, points [x, y, z]).
    let mut open: Vec<(u32, Vec<[f64; 3]>)> = inp
        .pieces
        .iter()
        .map(|(k, segs)| {
            let mut pts = Vec::with_capacity(segs.len() + 1);
            pts.push([segs[0].a[0], segs[0].a[1], segs[0].za]);
            for g in segs {
                pts.push([g.b[0], g.b[1], g.zb]);
            }
            (*k, pts)
        })
        .collect();
    // Join pieces end to start: the same point, or across the seam (x ± W).
    let same = |a: [f64; 3], b: [f64; 3]| {
        let dx = a[0] - b[0];
        let seam = inp.cylinder.is_some() && ((dx - inp.sw).abs() < 1e-6 || (dx + inp.sw).abs() < 1e-6);
        (dx.abs() < 1e-6 || seam) && (a[1] - b[1]).abs() < 1e-6
    };
    let mut out = Vec::new();
    while let Some((k, mut pts)) = open.pop() {
        loop {
            let end = pts[pts.len() - 1];
            let Some(j) = open.iter().position(|(kk, q)| *kk == k && (same(end, q[0]) || same(end, q[q.len() - 1])))
            else {
                break;
            };
            let (_, mut q) = open.swap_remove(j);
            if !same(end, q[0]) {
                q.reverse();
            }
            pts.extend(q.into_iter().skip(1));
        }
        loop {
            let start = pts[0];
            let Some(j) =
                open.iter().position(|(kk, q)| *kk == k && (same(start, q[q.len() - 1]) || same(start, q[0])))
            else {
                break;
            };
            let (_, mut q) = open.swap_remove(j);
            if !same(start, q[q.len() - 1]) {
                q.reverse();
            }
            q.pop();
            q.extend(pts);
            pts = q;
        }
        let closed = pts.len() > 2 && same(pts[0], pts[pts.len() - 1]);
        if closed {
            pts.pop();
        }
        out.push(SolidCurve { strand: k, closed, points: pts.iter().map(|p| map(p[0], p[1], p[2])).collect() });
    }
    out.sort_by_key(|c| c.strand);
    Ok(out)
}

/// Builds the Solid of a Scene. `Err` for a Scene
/// without Centrelines, non-finite settings, or Open Strands on a cylinder
/// ([`Error::RequiresClosedStrands`]).
pub fn solid(scene: &Scene, spec: &SolidSpec) -> Result<Solid, Error> {
    let Input { w, s, h, band, section, cylinder, sx0, sw, seamless, pieces, fx0, fx1, fy0, fy1 } =
        input(scene, spec, false)?;
    let mut segs: Vec<Seg> = pieces.into_iter().flat_map(|(_, p)| p).collect();
    let hw = 0.5 * w;
    if cylinder.is_some() {
        // Copies of the segments near the seam, shifted by ±W.
        let n = segs.len();
        for k in 0..n {
            let g = segs[k];
            let reach = w + 1.0;
            if g.a[0].min(g.b[0]) < sx0 + reach {
                segs.push(Seg { a: [g.a[0] + sw, g.a[1]], b: [g.b[0] + sw, g.b[1]], ..g });
            }
            if g.a[0].max(g.b[0]) > sx0 + sw - reach {
                segs.push(Seg { a: [g.a[0] - sw, g.a[1]], b: [g.b[0] - sw, g.b[1]], ..g });
            }
        }
    }
    // Grid.
    let mut res = spec.resolution_mm.filter(|r| r.is_finite() && *r > 0.0).unwrap_or(w / 12.0).clamp(0.04, 1.0);
    let extent = |r: f64| -> (f64, f64, f64, f64) {
        let m = 3.0 * r;
        let (x, wd) = if cylinder.is_some() { (sx0, sw) } else { (fx0 - m, fx1 - fx0 + 2.0 * m) };
        (x, wd, fy0 - m, fy1 - fy0 + 2.0 * m)
    };
    while {
        let (_, wd, _, ht) = extent(res);
        (wd / res) * (ht / res) > MAX_GRID_POINTS as f64
    } {
        res *= 1.25;
    }
    let (dom_x, dom_w, dom_y, dom_h) = extent(res);
    let nx = libm::ceil(dom_w / res).max(3.0) as usize;
    let ny = libm::ceil(dom_h / res).max(2.0) as usize;
    let dx = dom_w / nx as f64;
    let dy = dom_h / ny as f64;
    // Heights in the section-centroid frame: the lowest point of the knot is
    // at −h/2 − s/2; the band sits below it.
    let floor = -0.5 * h - 0.5 * s;
    let band_spec = (band > 0.0).then(|| {
        let xs = cylinder.is_none().then_some([fx0, fx1]);
        ([fy0, fy1], xs, floor - band, floor)
    });
    let reach = (3.0 * res).max(0.5);
    let bsize = (0.5 * w).max(2.0 * res);
    let (bx0, by0) = (dom_x - w - 1.0, dom_y - w - 1.0);
    let bnx = libm::ceil((dom_w + 2.0 * (w + 1.0)) / bsize) as usize + 1;
    let bny = libm::ceil((dom_h + 2.0 * (w + 1.0)) / bsize) as usize + 1;
    let mut buckets: Vec<Vec<u32>> = alloc::vec![Vec::new(); bnx * bny];
    for (k, g) in segs.iter().enumerate() {
        let key = |v: f64, o: f64, n: usize| (libm::floor((v - o) / bsize).max(0.0) as usize).min(n - 1);
        let (i0, i1) = (key(g.a[0].min(g.b[0]), bx0, bnx), key(g.a[0].max(g.b[0]), bx0, bnx));
        let (j0, j1) = (key(g.a[1].min(g.b[1]), by0, bny), key(g.a[1].max(g.b[1]), by0, bny));
        for j in j0..=j1 {
            for i in i0..=i1 {
                buckets[j * bnx + i].push(k as u32);
            }
        }
    }
    let field = Field {
        segs,
        bx0,
        by0,
        bsize,
        bnx,
        bny,
        buckets,
        half_w: hw,
        section,
        w,
        reach,
        edge_band: (1.5 * res).min(0.4 * w),
        edge_tol: 0.75 * res,
        band: band_spec,
    };
    let periodic = cylinder.is_some();
    let cols = if periodic { nx } else { nx + 1 };
    let rows = ny + 1;
    let gx = |i: usize| dom_x + i as f64 * dx;
    let gy = |j: usize| dom_y + j as f64 * dy;
    // Sample the grid. A sample closer to the boundary than `snap` is moved
    // away from it along the gradient (at most ~`snap`), so boundary points
    // never fall within µm of a grid corner (slivers that rounding would fold).
    let snap = 0.2 * dx.min(dy);
    let mut grid: Vec<Sample> = Vec::with_capacity(cols * rows);
    let mut pos: Vec<[f64; 2]> = Vec::with_capacity(cols * rows);
    for j in 0..rows {
        for i in 0..cols {
            let mut p = [gx(i), gy(j)];
            let mut smp = field.eval(p, false);
            if smp.phi.abs() < snap {
                let e = 0.25 * snap;
                let g = [
                    (field.phi([p[0] + e, p[1]]) - field.phi([p[0] - e, p[1]])) / (2.0 * e),
                    (field.phi([p[0], p[1] + e]) - field.phi([p[0], p[1] - e])) / (2.0 * e),
                ];
                let gl = libm::hypot(g[0], g[1]);
                if gl > 0.5 {
                    let target = if smp.phi < 0.0 { -snap } else { snap };
                    let k = (target - smp.phi) / (gl * gl);
                    let q = [p[0] + k * g[0], p[1] + k * g[1]];
                    let s2 = field.eval(q, false);
                    if s2.phi.abs() >= 0.5 * snap && (s2.phi < 0.0) == (target < 0.0) {
                        p = q;
                        smp = s2;
                    }
                }
            }
            smp.phi = nudge(smp.phi);
            if smp.phi < 0.0 && !smp.any {
                smp.phi = 1e-9;
            }
            grid.push(smp);
            pos.push(p);
        }
    }
    // The map from plan + height to 3D.
    let r_c = spec.centroid_radius_mm(w);
    let flat_lift = 0.5 * h + 0.5 * s + band;
    let map = |x: f64, y: f64, v: f64| -> [f64; 3] {
        match r_c {
            Some(rc) => {
                let t = 2.0 * PI * (x - sx0) / sw;
                let r = rc + v;
                [r * libm::cos(t), r * libm::sin(t), fy1 - y]
            }
            None => [x - fx0, fy1 - y, v + flat_lift],
        }
    };
    let mut b = Builder { verts: Vec::new(), vals: Vec::new(), tris: Vec::new() };
    // Corner vertices: [top, bottom] per inside grid point.
    let none = [u32::MAX; 2];
    let mut corner = alloc::vec![none; cols * rows];
    for j in 0..rows {
        for i in 0..cols {
            let smp = grid[j * cols + i];
            if smp.phi < 0.0 {
                let [x, y] = pos[j * cols + i];
                let lo = smp.lo.min(smp.hi - 1e-3);
                corner[j * cols + i] = [b.vert(map(x, y, smp.hi), smp.hi), b.vert(map(x, y, lo), lo)];
            }
        }
    }
    // Iso vertices per grid edge: horizontal edges (i, j)→(i+1, j) and
    // vertical edges (i, j)→(i, j+1).
    let mut iso_h = alloc::vec![none; cols * rows];
    let mut iso_v = alloc::vec![none; cols * rows];
    let inside = |i: usize, j: usize| grid[j * cols + i].phi < 0.0;
    let iso_vertex = |b: &mut Builder, pa: [f64; 2], pb: [f64; 2], fa: f64, fb: f64| -> [u32; 2] {
        // Regula falsi (Illinois) for φ = 0 between an inside and an outside sample.
        let (mut a, mut c) = (0.0f64, 1.0f64);
        let (mut fa_, mut fc_) = (fa, fb);
        let at = |t: f64| [pa[0] + t * (pb[0] - pa[0]), pa[1] + t * (pb[1] - pa[1])];
        let mut t = fa_ / (fa_ - fc_);
        let mut side = 0;
        for _ in 0..12 {
            t = (a * fc_ - c * fa_) / (fc_ - fa_);
            if !t.is_finite() {
                t = 0.5 * (a + c);
            }
            let ft = field.phi(at(t));
            if ft.abs() < 1e-7 {
                break;
            }
            if (ft < 0.0) == (fa_ < 0.0) {
                a = t;
                fa_ = ft;
                if side == -1 {
                    fc_ *= 0.5;
                }
                side = -1;
            } else {
                c = t;
                fc_ = ft;
                if side == 1 {
                    fa_ *= 0.5;
                }
                side = 1;
            }
        }
        let t = t.clamp(0.05, 0.95);
        let p = at(t);
        let smp = field.eval(p, true);
        let (lo, hi) = if smp.any { (smp.lo, smp.hi) } else { (0.0, 0.0) };
        if hi - lo < 2e-3 {
            let m = 0.5 * (lo + hi);
            let v = b.vert(map(p[0], p[1], m), m);
            [v, v]
        } else {
            [b.vert(map(p[0], p[1], hi), hi), b.vert(map(p[0], p[1], lo), lo)]
        }
    };
    for j in 0..rows {
        for i in 0..cols {
            let a = (i, j);
            if i + 1 < cols || periodic {
                let bb = ((i + 1) % cols, j);
                if inside(a.0, a.1) != inside(bb.0, bb.1) {
                    let (fa, fb) = (grid[j * cols + i].phi, grid[bb.1 * cols + bb.0].phi);
                    let pa = pos[j * cols + i];
                    let mut pb = pos[bb.1 * cols + bb.0];
                    if bb.0 < i {
                        pb[0] += dom_w; // across the seam
                    }
                    // Root-find from the inside end.
                    iso_h[j * cols + i] =
                        if fa < 0.0 { iso_vertex(&mut b, pa, pb, fa, fb) } else { iso_vertex(&mut b, pb, pa, fb, fa) };
                }
            }
            if j + 1 < rows && inside(i, j) != inside(i, j + 1) {
                let (fa, fb) = (grid[j * cols + i].phi, grid[(j + 1) * cols + i].phi);
                let (pa, pb) = (pos[j * cols + i], pos[(j + 1) * cols + i]);
                iso_v[j * cols + i] =
                    if fa < 0.0 { iso_vertex(&mut b, pa, pb, fa, fb) } else { iso_vertex(&mut b, pb, pa, fb, fa) };
            }
        }
    }
    // Cells.
    let cell_cols = if periodic { cols } else { cols - 1 };
    for j in 0..ny {
        for i in 0..cell_cols {
            let i1 = (i + 1) % cols;
            let cs = [(i, j), (i1, j), (i1, j + 1), (i, j + 1)];
            let ins = cs.map(|(a, c)| inside(a, c));
            if !ins.iter().any(|&v| v) {
                continue;
            }
            // Walk the square: corners and edge crossings, counter-clockwise in
            // grid coordinates.
            let edge_iso = [iso_h[j * cols + i], iso_v[j * cols + i1], iso_h[(j + 1) * cols + i], iso_v[j * cols + i]];
            let mut ring: Vec<([u32; 2], bool)> = Vec::with_capacity(8);
            for k in 0..4 {
                if ins[k] {
                    let (a, c) = cs[k];
                    ring.push((corner[c * cols + a], false));
                }
                if ins[k] != ins[(k + 1) % 4] {
                    ring.push((edge_iso[k], true));
                }
            }
            let saddle = ins == [true, false, true, false] || ins == [false, true, false, true];
            let joined = saddle && field.phi([gx(i) + 0.5 * dx, gy(j) + 0.5 * dy]) < 0.0;
            if saddle && !joined {
                let n = ring.len();
                for k in 0..n {
                    if !ring[k].1 {
                        let poly = [ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]];
                        b.polygon(&poly);
                    }
                }
            } else {
                b.polygon(&ring);
            }
        }
    }
    if cylinder.is_none() {
        // On the bed: the lowest point at z = 0.
        let zmin = b.verts.iter().map(|v| v[2]).fold(f64::INFINITY, f64::min);
        if zmin.is_finite() {
            for v in &mut b.verts {
                v[2] -= zmin;
            }
        }
    }
    let mut mesh = Mesh::new(b.verts, b.tris);
    if mesh.volume_mm3 < 0.0 {
        mesh = mesh.flipped();
    }
    // Measurements.
    let mut stats = SolidStats {
        width_mm: w,
        thickness_mm: s,
        weave_height_mm: h,
        band_mm: band,
        resolution_mm: res,
        design_width_mm: if cylinder.is_some() { sw } else { fx1 - fx0 },
        volume_mm3: mesh.volume_mm3,
        strands: scene.strands.len() as u32,
        seamless,
        ..SolidStats::default()
    };
    let bb = mesh.bbox;
    stats.size_mm = [bb[1][0] - bb[0][0], bb[1][1] - bb[0][1], bb[1][2] - bb[0][2]];
    if let (Some(id), Some(rc)) = (cylinder, r_c) {
        let (mut rmin, mut rmax) = (f64::INFINITY, 0.0f64);
        for v in &mesh.vertices {
            let r = libm::hypot(v[0], v[1]);
            rmin = rmin.min(r);
            rmax = rmax.max(r);
        }
        stats.inner_dia_mm = Some(id);
        stats.measured_inner_dia_mm = Some(2.0 * rmin);
        stats.outer_dia_mm = Some(2.0 * rmax);
        stats.centroid_radius_mm = Some(rc);
        stats.stretch = sw / (2.0 * PI * rc) - 1.0;
    }
    let (holes, min_hole) = holes(&grid, cols, rows, periodic);
    stats.holes = holes;
    stats.min_hole_mm = min_hole;
    stats.overhang_pct = overhang_pct(&mesh);
    Ok(Solid { mesh, stats })
}

/// Collects vertices and triangles.
struct Builder {
    verts: Vec<[f64; 3]>,
    /// Height of each vertex (the field value before mapping).
    vals: Vec<f64>,
    tris: Vec<[u32; 3]>,
}

impl Builder {
    fn vert(&mut self, p: [f64; 3], val: f64) -> u32 {
        self.verts.push(p);
        self.vals.push(val);
        (self.verts.len() - 1) as u32
    }

    /// Emits a cell polygon: the fan on top, the reversed fan below, and the
    /// walls along consecutive boundary vertices.
    fn polygon(&mut self, ring: &[([u32; 2], bool)]) {
        let n = ring.len();
        if n < 3 {
            return;
        }
        // A quad is split along the diagonal whose ends are closer in height on
        // the upper surface (along a ridge rather than across it); both surfaces
        // use the same split, so the upper stays above the lower everywhere.
        let start = if n == 4 {
            let v = |k: usize| self.vals[ring[k].0[0] as usize];
            usize::from((v(1) - v(3)).abs() < (v(0) - v(2)).abs())
        } else {
            0
        };
        for side in 0..2 {
            let at = |k: usize| ring[(start + k) % n].0[side];
            for k in 1..n - 1 {
                if side == 0 {
                    self.tri([at(0), at(k), at(k + 1)]);
                } else {
                    self.tri([at(0), at(k + 1), at(k)]);
                }
            }
        }
        for k in 0..n {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            if a.1 && b.1 {
                let ([at, ab], [bt, bb]) = (a.0, b.0);
                if at == ab && bt == bb {
                    continue; // a knife edge: the surfaces meet
                }
                // A fan round the wall's centre, so each end's whole vertical edge
                // is in one triangle and neighbouring walls meet edge to edge (a
                // diagonal from one end's top to the other's foot would pass within
                // µm of the next wall where a thin wall meets a tall one).
                let ids = [at, ab, bt, bb];
                let mut c = [0.0; 3];
                let mut val = 0.0;
                for &i in &ids {
                    let v = self.verts[i as usize];
                    c = [c[0] + 0.25 * v[0], c[1] + 0.25 * v[1], c[2] + 0.25 * v[2]];
                    val += 0.25 * self.vals[i as usize];
                }
                let m = self.vert(c, val);
                self.tri([bt, at, m]);
                self.tri([at, ab, m]);
                self.tri([ab, bb, m]);
                self.tri([bb, bt, m]);
            }
        }
    }

    /// Adds a triangle unless two of its corners are one vertex (a wall at a
    /// knife edge).
    fn tri(&mut self, t: [u32; 3]) {
        if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
            self.tris.push(t);
        }
    }
}

/// Openings of the footprint that do not reach the domain's border: their
/// count and the narrowest (twice the largest distance to a Ribbon inside).
fn holes(grid: &[Sample], cols: usize, rows: usize, periodic: bool) -> (u32, Option<f64>) {
    let mut comp = alloc::vec![u32::MAX; grid.len()];
    let mut count = 0u32;
    let mut min_width: Option<f64> = None;
    let mut stack = Vec::new();
    for start in 0..grid.len() {
        if grid[start].phi < 0.0 || comp[start] != u32::MAX {
            continue;
        }
        let id = start as u32;
        comp[start] = id;
        stack.push(start);
        let mut border = false;
        let mut max_phi = 0.0f64;
        while let Some(k) = stack.pop() {
            let (i, j) = (k % cols, k / cols);
            max_phi = max_phi.max(grid[k].phi);
            if j == 0 || j + 1 == rows || (!periodic && (i == 0 || i + 1 == cols)) {
                border = true;
            }
            let mut nb = Vec::with_capacity(4);
            if j > 0 {
                nb.push(k - cols);
            }
            if j + 1 < rows {
                nb.push(k + cols);
            }
            if i > 0 {
                nb.push(k - 1);
            } else if periodic {
                nb.push(k + cols - 1);
            }
            if i + 1 < cols {
                nb.push(k + 1);
            } else if periodic {
                nb.push(k + 1 - cols);
            }
            for n in nb {
                if grid[n].phi > 0.0 && comp[n] == u32::MAX {
                    comp[n] = id;
                    stack.push(n);
                }
            }
        }
        if !border {
            count += 1;
            let wdt = 2.0 * max_phi;
            min_width = Some(min_width.map_or(wdt, |m: f64| m.min(wdt)));
        }
    }
    (count, min_width)
}

/// Downward-facing surface (normal more than 45° below horizontal), percent of
/// the area, ignoring faces on the lowest plane (the bed).
fn overhang_pct(mesh: &Mesh) -> f64 {
    let zmin = mesh.bbox[0][2];
    let (mut total, mut down) = (0.0, 0.0);
    for t in &mesh.triangles {
        let n = mesh.cross(t);
        let a = 0.5 * norm(n);
        total += a;
        if a > 0.0 && n[2] / (2.0 * a) < -core::f64::consts::FRAC_1_SQRT_2 {
            let on_bed = t.iter().all(|&i| (mesh.vertices[i as usize][2] - zmin).abs() < 1e-6);
            if !on_bed {
                down += a;
            }
        }
    }
    if total > 0.0 { 100.0 * down / total } else { 0.0 }
}

fn measured(mut i: Issue, m: f64, limit: Option<f64>) -> Issue {
    i.measured = Some(Measure::mm(m));
    i.limit = limit.map(Measure::mm);
    i
}

/// The Solid checks of a built [`Solid`] (C13, C03, M01) and
/// its notes (mesh summary, weight, shrink, overhang).
pub fn solid_issues(solid: &Solid, spec: &SolidSpec, material: Option<&Material>) -> Vec<Issue> {
    let st = &solid.stats;
    let m = &solid.mesh.manifold;
    let mut out = Vec::new();
    // C13 manifold, orientation, volume.
    if !m.ok {
        let mut i = issue(
            CheckCode::C13,
            Severity::Error,
            "fab-c13-manifold",
            params(&[
                ("edges", Param::Int(i64::from(m.edges_non_2))),
                ("inconsistent", Param::Int(i64::from(m.inconsistent))),
                ("vertices", Param::Int(i64::from(m.nonmanifold_vertices))),
                ("degenerate", Param::Int(i64::from(m.degenerate))),
                ("inward", Param::Text(m.inward.to_string())),
            ]),
        );
        i.measured = Some(Measure { value: round3(m.volume_mm3), unit: Cow::Borrowed("mm3") });
        out.push(i);
    }
    if m.shells > 1 && !spec.allow_multi_shell {
        let mut i = issue(
            CheckCode::C13,
            Severity::Error,
            "fab-c13-shells",
            params(&[("shells", Param::Int(i64::from(m.shells)))]),
        );
        i.measured = Some(Measure::count(m.shells, "shells"));
        i.limit = Some(Measure::count(1, "shells"));
        out.push(i);
    }
    // Ring inner diameter vs the size table.
    if let Some(measured_id) = st.measured_inner_dia_mm {
        let want = spec.ring_size.map(ring_inner_diameter).or(st.inner_dia_mm).unwrap_or(measured_id);
        if (measured_id - want).abs() > RING_ID_TOL_MM {
            out.push(measured(
                issue(CheckCode::C13, Severity::Error, "fab-c13-ring-id", params(&[("id", mm(want))])),
                measured_id,
                Some(want),
            ));
        }
        if st.stretch.abs() > RING_STRETCH_WARN {
            let mut i = issue(
                CheckCode::C13,
                Severity::Warning,
                "fab-c13-ring-stretch",
                params(&[
                    ("pct", Param::Number(round3(100.0 * st.stretch))),
                    ("design", mm(st.design_width_mm)),
                    ("circumference", mm(2.0 * PI * st.centroid_radius_mm.unwrap_or(0.0))),
                ]),
            );
            i.measured = Some(Measure { value: round3(100.0 * st.stretch), unit: Cow::Borrowed("%") });
            out.push(i);
        }
        if !st.seamless {
            out.push(issue(CheckCode::C13, Severity::Note, "fab-c13-seam", Params::new()));
        }
    }
    // Printability.
    if let Some(p) = material.and_then(|m| m.printability.as_ref()) {
        for k in 0..st.strands {
            if st.thickness_mm + 1e-9 < p.min_wall_mm {
                let mut i = measured(
                    issue(CheckCode::C13, Severity::Error, "fab-c13-wall", params(&[("min", mm(p.min_wall_mm))])),
                    st.thickness_mm,
                    Some(p.min_wall_mm),
                );
                i.location = Location::Strand { id: k };
                i.fixes.push(thicken(p.min_wall_mm));
                out.push(i);
            }
            if st.width_mm + 1e-9 < p.min_wire_mm {
                let mut i = measured(
                    issue(CheckCode::C13, Severity::Error, "fab-c13-wire", params(&[("min", mm(p.min_wire_mm))])),
                    st.width_mm,
                    Some(p.min_wire_mm),
                );
                i.location = Location::Strand { id: k };
                i.fixes.push(thicken(p.min_wire_mm));
                out.push(i);
            }
        }
        if let Some(hole) = st.min_hole_mm
            && hole + 1e-9 < p.clearance_mm
        {
            out.push(measured(
                issue(CheckCode::C03, Severity::Error, "fab-c03-clearance", params(&[("min", mm(p.clearance_mm))])),
                hole,
                Some(p.clearance_mm),
            ));
        }
        if st.weave_height_mm > 0.0 && st.weave_height_mm + 1e-9 < p.detail_mm {
            out.push(measured(
                issue(CheckCode::C03, Severity::Warning, "fab-c03-detail", params(&[("min", mm(p.detail_mm))])),
                st.weave_height_mm,
                Some(p.detail_mm),
            ));
        }
    }
    // M01 triangle budget.
    let tris = solid.mesh.triangles.len();
    if tris as u64 > u64::from(spec.max_triangles) {
        let mut i = issue(
            CheckCode::M01,
            Severity::Warning,
            "fab-m01-triangles",
            params(&[("max", Param::Int(i64::from(spec.max_triangles)))]),
        );
        i.measured = Some(Measure { value: tris as f64, unit: Cow::Borrowed("triangles") });
        i.limit = Some(Measure::count(spec.max_triangles, "triangles"));
        out.push(i);
    }
    // Notes: what was built, the weight, overhangs.
    let mut summary = params(&[
        ("triangles", Param::Int(tris as i64)),
        ("volume", Param::Quantity(Measure { value: round3(st.volume_mm3), unit: Cow::Borrowed("mm3") })),
        ("shells", Param::Int(i64::from(m.shells))),
        ("section", Param::Text(spec.cross_section.as_str().to_string())),
        ("width", mm(st.width_mm)),
        ("thickness", mm(st.thickness_mm)),
        ("weave_height", mm(st.weave_height_mm)),
    ]);
    if let Some(id) = st.measured_inner_dia_mm {
        summary.insert(Cow::Borrowed("inner_dia"), mm(id));
    }
    if let Some(od) = st.outer_dia_mm {
        summary.insert(Cow::Borrowed("outer_dia"), mm(od));
    }
    out.push(issue(CheckCode::C13, Severity::Note, "fab-c13-mesh", summary));
    if let Some(d) = material.and_then(|m| m.density_g_cm3.as_ref()) {
        let g = weight_g(st.volume_mm3, d.value);
        let mut i = issue(
            CheckCode::C13,
            Severity::Note,
            "fab-c13-weight",
            params(&[
                ("grams", Param::Quantity(Measure { value: round3(g), unit: Cow::Borrowed("g") })),
                ("density", Param::Number(d.value)),
            ]),
        );
        i.measured = Some(Measure { value: round3(g), unit: Cow::Borrowed("g") });
        out.push(i);
    }
    if st.overhang_pct > 0.5 {
        out.push(issue(
            CheckCode::C13,
            Severity::Note,
            "fab-c13-overhang",
            params(&[("pct", Param::Number(round3(st.overhang_pct)))]),
        ));
    }
    out
}

fn thicken(to: f64) -> crate::report::Fix {
    let mut f = fix(
        "thicken_strand",
        "fab-fix-thicken-strand",
        params(&[("to", mm(to))]),
        FixAction::ThickenStrand { to_mm: to },
    );
    f.auto = false;
    f
}

/// The report notes of a Solid export (Fluent ids): the casting shrink note
/// for Materials with a shrink, the STL units note.
pub(crate) fn solid_notes(material: Option<&Material>) -> Vec<Cow<'static, str>> {
    let mut n = Vec::new();
    if material.and_then(|m| m.printability.as_ref()).is_some_and(|p| p.shrink_pct.is_some()) {
        n.push(Cow::Borrowed("fab-note-casting-shrink"));
    }
    n
}
