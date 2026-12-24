//! Sheet layout / nesting.
//!
//! Parts are placed as their bounding rectangles (a knot's outline is close
//! to its box; true-shape nesting is later), turned 0° or 90°, on as many
//! sheets as it takes. The sheet keeps `margin_mm` clear at its edges and
//! parts keep `spacing_mm` between them: each part is packed as a
//! `(w + spacing) × (h + spacing)` slot into a `(W − 2m + spacing) ×
//! (H − 2m + spacing)` area, so neighbours are exactly `spacing` apart and
//! the outermost parts exactly `margin` from the edge.
//!
//! **Strategies.** [`NestStrategy::Shelf`] — first-fit decreasing height:
//! parts sorted by height (each turned so it is no taller than wide, when
//! turning is allowed and it fits), placed left to right on the first shelf
//! with room, a new shelf below when none has, a new sheet when the sheet is
//! full. [`NestStrategy::BottomLeft`] — a skyline packer: parts by area,
//! largest first; each goes where its top edge is lowest (then leftmost), in
//! whichever orientation gives the lower top — "bottom-left" with the
//! sheet's origin corner (top-left on screen, the Scene's +y down) as the
//! bottom. Both are deterministic: ties keep input order.
//!
//! **Utilisation** is the area of the placed parts' rectangles over the
//! sheet's area, per sheet ([`Nest::utilisation`]); a caller with the parts'
//! true areas can weight it ([`NestPart::area_mm2`] defaults to the box).

use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, Rect, Shape, Vec2};

use crate::Error;
use crate::prepare::Layered;

/// How parts are packed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NestStrategy {
    /// First-fit decreasing-height shelves.
    Shelf,
    /// Skyline bottom-left (default; denser on mixed sizes).
    #[default]
    BottomLeft,
}

/// Nesting settings.
#[derive(Clone, Debug, PartialEq)]
pub struct NestSpec {
    /// Sheet width, mm.
    pub sheet_w_mm: f64,
    /// Sheet height, mm.
    pub sheet_h_mm: f64,
    /// Clear distance between parts, mm (default 2).
    pub spacing_mm: f64,
    /// Clear distance from the sheet edges, mm (default 5).
    pub margin_mm: f64,
    /// Allow 90° turns (default true).
    pub rotate: bool,
    /// Packing strategy.
    pub strategy: NestStrategy,
    /// Most sheets to open (default 100); parts beyond are left unplaced.
    pub max_sheets: u32,
}

impl NestSpec {
    /// A sheet of `w × h` mm with the defaults.
    pub fn sheet(w_mm: f64, h_mm: f64) -> NestSpec {
        NestSpec {
            sheet_w_mm: w_mm,
            sheet_h_mm: h_mm,
            spacing_mm: 2.0,
            margin_mm: 5.0,
            rotate: true,
            strategy: NestStrategy::default(),
            max_sheets: 100,
        }
    }
}

/// One part to place (one copy; repeat it for copies).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NestPart {
    /// Width, mm.
    pub w_mm: f64,
    /// Height, mm.
    pub h_mm: f64,
    /// Area for utilisation, mm² (the box unless the caller knows better).
    pub area_mm2: f64,
}

impl NestPart {
    /// A rectangular part.
    pub fn rect(w_mm: f64, h_mm: f64) -> NestPart {
        NestPart { w_mm, h_mm, area_mm2: w_mm * h_mm }
    }

    /// The part a [`Layered`] makes: its bounds (`kerf_mm` added, as
    /// [`crate::layered_bed_fit`] does).
    pub fn of_layered(l: &Layered, kerf_mm: f64) -> NestPart {
        let k = if kerf_mm.is_finite() { kerf_mm.max(0.0) } else { 0.0 };
        NestPart::rect(l.bounds.width() + k, l.bounds.height() + k)
    }
}

/// Where one part went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Index into the parts given.
    pub part: usize,
    /// Sheet index (0-based).
    pub sheet: u32,
    /// Left edge of the placed part on its sheet, mm.
    pub x_mm: f64,
    /// Top edge (Scene +y down), mm.
    pub y_mm: f64,
    /// Turned 90° clockwise on screen.
    pub rotated: bool,
    /// Placed width, mm.
    pub w_mm: f64,
    /// Placed height, mm.
    pub h_mm: f64,
}

impl Placement {
    /// The placed rectangle on its sheet.
    pub fn rect(&self) -> Rect {
        Rect::new(self.x_mm, self.y_mm, self.x_mm + self.w_mm, self.y_mm + self.h_mm)
    }
}

/// The result of [`nest`].
#[derive(Clone, Debug, PartialEq)]
pub struct Nest {
    /// Placements in input order of the placed parts.
    pub placements: Vec<Placement>,
    /// Parts that fit no sheet (too large either way, or `max_sheets` reached).
    pub unplaced: Vec<usize>,
    /// Sheets used.
    pub sheets: u32,
    /// Per sheet: placed part area / sheet area.
    pub utilisation: Vec<f64>,
}

impl Nest {
    /// The placements on one sheet.
    pub fn on_sheet(&self, sheet: u32) -> impl Iterator<Item = &Placement> {
        self.placements.iter().filter(move |p| p.sheet == sheet)
    }
}

/// A skyline segment: `[x, x + w)` at height `y`.
#[derive(Clone, Copy, Debug)]
struct Sky {
    x: f64,
    y: f64,
    w: f64,
}

/// One open sheet of the packer.
struct Sheet {
    shelves: Vec<(f64, f64, f64)>, // (y, height, x used)
    sky: Vec<Sky>,
}

const EPS: f64 = 1e-9;

impl Sheet {
    fn new(w: f64) -> Sheet {
        Sheet { shelves: Vec::new(), sky: alloc::vec![Sky { x: 0.0, y: 0.0, w }] }
    }

    /// Shelf: where a `w × h` slot goes, if it does.
    fn shelf_fit(&self, w: f64, h: f64, aw: f64, ah: f64) -> Option<(f64, f64, Option<usize>)> {
        for (i, (y, sh, used)) in self.shelves.iter().enumerate() {
            if h <= sh + EPS && used + w <= aw + EPS {
                return Some((*used, *y, Some(i)));
            }
        }
        let y = self.shelves.last().map_or(0.0, |(y, h, _)| y + h);
        (y + h <= ah + EPS && w <= aw + EPS).then_some((0.0, y, None))
    }

    fn shelf_place(&mut self, w: f64, h: f64, at: (f64, f64, Option<usize>)) {
        match at.2 {
            Some(i) => self.shelves[i].2 += w,
            None => self.shelves.push((at.1, h, w)),
        }
    }

    /// Skyline: the lowest top (then leftmost) position for a `w × h` slot.
    fn sky_fit(&self, w: f64, h: f64, aw: f64, ah: f64) -> Option<(f64, f64)> {
        let mut best: Option<(f64, f64)> = None;
        for i in 0..self.sky.len() {
            let x = self.sky[i].x;
            if x + w > aw + EPS {
                break;
            }
            let mut y: f64 = 0.0;
            let mut span = 0.0;
            for s in &self.sky[i..] {
                y = y.max(s.y);
                span += s.w;
                if span >= w - EPS {
                    break;
                }
            }
            if span < w - EPS || y + h > ah + EPS {
                continue;
            }
            if best.is_none_or(|(bx, by)| y + h < by + h - EPS || ((y - by).abs() <= EPS && x < bx)) {
                best = Some((x, y));
            }
        }
        best
    }

    fn sky_place(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let mut out: Vec<Sky> = Vec::new();
        let (x0, x1) = (x, x + w);
        for s in &self.sky {
            let (s0, s1) = (s.x, s.x + s.w);
            if s1 <= x0 + EPS || s0 >= x1 - EPS {
                out.push(*s);
                continue;
            }
            if s0 < x0 - EPS {
                out.push(Sky { x: s0, y: s.y, w: x0 - s0 });
            }
            if s1 > x1 + EPS {
                out.push(Sky { x: x1, y: s.y, w: s1 - x1 });
            }
        }
        out.push(Sky { x: x0, y: y + h, w });
        out.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut merged: Vec<Sky> = Vec::new();
        for s in out {
            match merged.last_mut() {
                Some(m) if (m.y - s.y).abs() <= EPS && (m.x + m.w - s.x).abs() <= EPS => m.w += s.w,
                _ => merged.push(s),
            }
        }
        self.sky = merged;
    }
}

/// Packs parts onto sheets (see the module docs). Errors:
/// [`Error::InvalidSetting`] for a non-positive or non-finite sheet, spacing
/// or margin that leaves no room, or a part with a non-finite size.
pub fn nest(parts: &[NestPart], spec: &NestSpec) -> Result<Nest, Error> {
    let (sw, sh, sp, m) = (spec.sheet_w_mm, spec.sheet_h_mm, spec.spacing_mm, spec.margin_mm);
    if ![sw, sh, sp, m].iter().all(|v| v.is_finite())
        || sp < 0.0
        || m < 0.0
        || sw - 2.0 * m <= 0.0
        || sh - 2.0 * m <= 0.0
    {
        return Err(Error::InvalidSetting("the sheet must be larger than twice its margin; spacing and margin ≥ 0"));
    }
    if parts.iter().any(|p| !(p.w_mm.is_finite() && p.h_mm.is_finite()) || p.w_mm < 0.0 || p.h_mm < 0.0) {
        return Err(Error::InvalidSetting("a part has no finite size"));
    }
    let (aw, ah) = (sw - 2.0 * m + sp, sh - 2.0 * m + sp);
    let fits = |w: f64, h: f64| w + sp <= aw + EPS && h + sp <= ah + EPS;
    // Orientation candidates per part: (rotated, w, h).
    let options = |p: &NestPart| -> Vec<(bool, f64, f64)> {
        let mut v = Vec::new();
        if fits(p.w_mm, p.h_mm) {
            v.push((false, p.w_mm, p.h_mm));
        }
        if spec.rotate && (p.w_mm - p.h_mm).abs() > EPS && fits(p.h_mm, p.w_mm) {
            v.push((true, p.h_mm, p.w_mm));
        }
        v
    };
    let mut order: Vec<usize> = (0..parts.len()).collect();
    match spec.strategy {
        NestStrategy::Shelf => {
            // Shelf height: the shorter side when turning is allowed.
            let key = |p: &NestPart| {
                let o = options(p);
                o.iter().map(|(_, _, h)| *h).fold(f64::INFINITY, f64::min)
            };
            order.sort_by(|&a, &b| key(&parts[b]).total_cmp(&key(&parts[a])).then(a.cmp(&b)));
        }
        NestStrategy::BottomLeft => {
            order.sort_by(|&a, &b| {
                let (pa, pb) = (&parts[a], &parts[b]);
                (pb.w_mm * pb.h_mm)
                    .total_cmp(&(pa.w_mm * pa.h_mm))
                    .then(pb.w_mm.max(pb.h_mm).total_cmp(&pa.w_mm.max(pa.h_mm)))
                    .then(a.cmp(&b))
            });
        }
    }
    let mut sheets: Vec<Sheet> = Vec::new();
    let mut placements: Vec<Placement> = Vec::new();
    let mut unplaced: Vec<usize> = Vec::new();
    for &i in &order {
        let p = &parts[i];
        let mut opts = options(p);
        if opts.is_empty() {
            unplaced.push(i);
            continue;
        }
        if spec.strategy == NestStrategy::Shelf {
            // Lowest shelf first: the orientation with the smaller height.
            opts.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
        }
        let mut done = false;
        let mut s = 0usize;
        while !done {
            if s == sheets.len() {
                if sheets.len() as u32 >= spec.max_sheets {
                    break;
                }
                sheets.push(Sheet::new(aw));
            }
            let sheet = &mut sheets[s];
            match spec.strategy {
                NestStrategy::Shelf => {
                    if let Some((rot, w, h, at)) = opts
                        .iter()
                        .find_map(|&(rot, w, h)| sheet.shelf_fit(w + sp, h + sp, aw, ah).map(|at| (rot, w, h, at)))
                    {
                        sheet.shelf_place(w + sp, h + sp, at);
                        placements.push(Placement {
                            part: i,
                            sheet: s as u32,
                            x_mm: m + at.0,
                            y_mm: m + at.1,
                            rotated: rot,
                            w_mm: w,
                            h_mm: h,
                        });
                        done = true;
                    }
                }
                NestStrategy::BottomLeft => {
                    let best = opts
                        .iter()
                        .filter_map(|&(rot, w, h)| {
                            sheet.sky_fit(w + sp, h + sp, aw, ah).map(|(x, y)| (rot, w, h, x, y))
                        })
                        .min_by(|a, b| (a.4 + a.2).total_cmp(&(b.4 + b.2)).then(a.3.total_cmp(&b.3)));
                    if let Some((rot, w, h, x, y)) = best {
                        sheet.sky_place(x, y, w + sp, h + sp);
                        placements.push(Placement {
                            part: i,
                            sheet: s as u32,
                            x_mm: m + x,
                            y_mm: m + y,
                            rotated: rot,
                            w_mm: w,
                            h_mm: h,
                        });
                        done = true;
                    }
                }
            }
            s += 1;
        }
        if !done {
            unplaced.push(i);
        }
    }
    placements.sort_by_key(|p| p.part);
    unplaced.sort_unstable();
    let n = sheets.len() as u32;
    let utilisation = (0..n)
        .map(|s| {
            let a: f64 = placements.iter().filter(|p| p.sheet == s).map(|p| parts[p.part].area_mm2).sum();
            a / (sw * sh)
        })
        .collect();
    Ok(Nest { placements, unplaced, sheets: n, utilisation })
}

/// The affine that moves a part with bounds `b` to its placement: a 90°
/// clockwise turn on screen (`(x, y) → (−y, x)` in +y-down coordinates)
/// when rotated, then the part's top-left to `(x_mm, y_mm)`.
pub fn placement_affine(b: Rect, p: &Placement) -> Affine {
    if p.rotated {
        // (x, y) → (x_mm + (b.y1 − y), y_mm + (x − b.x0)).
        Affine::new([0.0, 1.0, -1.0, 0.0, p.x_mm + b.y1, p.y_mm - b.x0])
    } else {
        Affine::translate(Vec2::new(p.x_mm - b.x0, p.y_mm - b.y0))
    }
}

fn moved(paths: &[BezPath], a: Affine) -> impl Iterator<Item = BezPath> + '_ {
    paths.iter().map(move |p| {
        let mut q = p.clone();
        q.apply_affine(a);
        q
    })
}

/// One sheet's layers: every part placed on `sheet` moved into position
/// (layer by layer), bounds = the sheet `0 0 W H`. `parts[i]` is the
/// [`Layered`] of [`Placement::part`] `i`; `kerf_mm` is the allowance
/// [`NestPart::of_layered`] added (half of it on each side).
pub fn nest_layered(parts: &[&Layered], nest: &Nest, sheet: u32, spec: &NestSpec, kerf_mm: f64) -> Layered {
    let k = if kerf_mm.is_finite() { 0.5 * kerf_mm.max(0.0) } else { 0.0 };
    let mut out = Layered::default();
    for p in nest.on_sheet(sheet) {
        let Some(l) = parts.get(p.part) else { continue };
        let inset = Placement { x_mm: p.x_mm + k, y_mm: p.y_mm + k, ..*p };
        let a = placement_affine(l.bounds, &inset);
        out.cut.extend(moved(&l.cut, a));
        out.score.extend(moved(&l.score, a));
        out.engrave.extend(moved(&l.engrave, a));
        out.registration.extend(moved(&l.registration, a));
    }
    out.bounds = Rect::new(0.0, 0.0, spec.sheet_w_mm, spec.sheet_h_mm);
    out
}

/// Bounds of every path of a [`Layered`] (for tests and reports).
pub fn layered_extent(l: &Layered) -> Option<Rect> {
    l.cut
        .iter()
        .chain(&l.score)
        .chain(&l.engrave)
        .chain(&l.registration)
        .filter(|p| !p.elements().is_empty())
        .map(Shape::bounding_box)
        .reduce(|a, b| a.union(b))
}

/// One nested sheet as a fabrication SVG (render's fabrication mode with the
/// Profile's layer map, as [`crate::layered_svg`]): the page is the whole
/// sheet `W × H` mm, so the parts sit where the bed will cut them. `base` is
/// any Scene of the job (only its non-geometric fields are read); `shaded`
/// strokes the Engrave layer for hatch lines ([`crate::shading_profile`]).
pub fn sheet_svg(
    base: &knotwork_geom::Scene,
    sheet: &Layered,
    profile: &crate::profile::Profile,
    shaded: bool,
) -> Result<alloc::string::String, Error> {
    let shading;
    let profile = if shaded {
        shading = crate::laser::shading_profile(profile);
        &shading
    } else {
        profile
    };
    let mut fab = crate::laser::layered_scene(base, sheet, profile);
    fab.bounds = sheet.bounds;
    crate::laser::laser_svg(&fab, profile, &crate::laser::svg_options(profile))
}
