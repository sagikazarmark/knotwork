//! Canvas coordinate frames: list mm, Grid doubled integers and
//! canvas-local CSS px, plus the Viewport (centre + zoom) that maps between
//! list mm and px.

use knotwork_core::{Cell, GridSource, Pivot};

/// CSS px per mm at zoom 1.0 (true size on a nominal 96 dpi screen).
pub const PX_PER_MM: f64 = 96.0 / 25.4;
/// Below this spacing the Pivot marks are too close for pointer editing.
pub const PIVOT_MIN_PX: f64 = 18.0;
/// Maximum number of visible Pivot marks in the interactive overlay.
pub const PIVOT_LIMIT: usize = 4000;
/// Smallest zoom (10 %).
pub const ZOOM_MIN: f64 = 0.10;
/// Largest zoom (800 %).
pub const ZOOM_MAX: f64 = 8.0;
/// Button zoom steps.
pub const ZOOM_STEPS: [f64; 9] = [0.10, 0.25, 0.50, 0.75, 1.0, 1.5, 2.0, 4.0, 8.0];

/// A 2-D point or vector (mm or px, by context).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct P2 {
    /// x
    pub x: f64,
    /// y
    pub y: f64,
}

impl P2 {
    /// A point.
    pub const fn new(x: f64, y: f64) -> P2 {
        P2 { x, y }
    }

    /// Euclidean distance.
    pub fn dist(self, o: P2) -> f64 {
        (self.x - o.x).hypot(self.y - o.y)
    }
}

/// An axis-aligned rectangle in list mm (`x0 ≤ x1`, `y0 ≤ y1` once normalised).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RectMm {
    /// Left.
    pub x0: f64,
    /// Top.
    pub y0: f64,
    /// Right.
    pub x1: f64,
    /// Bottom.
    pub y1: f64,
}

impl RectMm {
    /// The rectangle spanned by two corners, normalised.
    pub fn from_points(a: P2, b: P2) -> RectMm {
        RectMm { x0: a.x.min(b.x), y0: a.y.min(b.y), x1: a.x.max(b.x), y1: a.y.max(b.y) }
    }

    /// Width.
    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    /// Height.
    pub fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    /// Point containment (closed).
    pub fn contains(&self, p: P2) -> bool {
        p.x >= self.x0 && p.x <= self.x1 && p.y >= self.y0 && p.y <= self.y1
    }

    /// Overlap test (closed).
    pub fn intersects(&self, o: &RectMm) -> bool {
        self.x0 <= o.x1 && o.x0 <= self.x1 && self.y0 <= o.y1 && o.y0 <= self.y1
    }

    /// Grown by `f` × size on every side.
    pub fn padded(&self, f: f64) -> RectMm {
        let (dx, dy) = (self.width() * f, self.height() * f);
        RectMm { x0: self.x0 - dx, y0: self.y0 - dy, x1: self.x1 + dx, y1: self.y1 + dy }
    }
}

/// Where a Grid lies in list mm: `mm = origin + (x, y) · cell / 2` for doubled
/// coordinates `(x, y)`. Built from `Scene.construction` and the
/// DisplayList offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridFrame {
    /// List-mm position of doubled (0, 0).
    pub origin: P2,
    /// Cell size in mm.
    pub cell_mm: f64,
    /// Columns.
    pub cols: u32,
    /// Built cell rows (`⌈rows⌉`).
    pub rows: u32,
}

impl GridFrame {
    /// The list-mm position of a doubled coordinate.
    pub fn at(&self, x: i32, y: i32) -> P2 {
        let k = self.cell_mm / 2.0;
        P2::new(self.origin.x + f64::from(x) * k, self.origin.y + f64::from(y) * k)
    }

    /// The list-mm position of a Pivot.
    pub fn pivot_mm(&self, p: Pivot) -> P2 {
        self.at(p.x, p.y)
    }

    /// The fractional doubled coordinate of a list-mm point.
    pub fn doubled(&self, mm: P2) -> P2 {
        let k = self.cell_mm / 2.0;
        P2::new((mm.x - self.origin.x) / k, (mm.y - self.origin.y) / k)
    }

    /// The nearest point of Pivot parity (`x + y` odd) to a list-mm point: of
    /// the four lattice corners around it, exactly two have Pivot parity; the
    /// nearer wins. Not range-checked.
    pub fn nearest_pivot(&self, mm: P2) -> Pivot {
        let d = self.doubled(mm);
        let (fx, fy) = (d.x.floor() as i32, d.y.floor() as i32);
        let mut best = Pivot::new(fx, fy + 1);
        let mut best_d = f64::INFINITY;
        for (x, y) in [(fx, fy), (fx + 1, fy), (fx, fy + 1), (fx + 1, fy + 1)] {
            let p = Pivot::new(x, y);
            if !p.has_pivot_parity() {
                continue;
            }
            let dd = (f64::from(x) - d.x).hypot(f64::from(y) - d.y);
            if dd < best_d {
                best_d = dd;
                best = p;
            }
        }
        best
    }

    /// The cell under a list-mm point, if inside the Grid rectangle.
    pub fn cell_at(&self, mm: P2) -> Option<Cell> {
        let cx = (mm.x - self.origin.x) / self.cell_mm;
        let cy = (mm.y - self.origin.y) / self.cell_mm;
        if cx < 0.0 || cy < 0.0 {
            return None;
        }
        let (col, row) = (cx.floor() as u32, cy.floor() as u32);
        (col < self.cols && row < self.rows).then_some(Cell::new(col, row))
    }

    /// The Grid rectangle in list mm.
    pub fn rect(&self) -> RectMm {
        let a = self.at(0, 0);
        let b = self.at(2 * self.cols as i32, 2 * self.rows as i32);
        RectMm::from_points(a, b)
    }
}

/// True when `p` is an interior lattice Pivot of the Grid rectangle that is not
/// a constructor-fixed Pivot of a half row — the set the keyboard cursor
/// walks and the Compact code enumerates, regardless of Masks.
pub fn is_interior(g: &GridSource, p: Pivot) -> bool {
    let w = 2 * g.cols as i32;
    let h = 2 * g.cell_rows() as i32;
    let fixed = !g.rows.is_integer() && p.joins_horizontal_neighbours() && p.y == h - 1;
    p.has_pivot_parity() && p.x > 0 && p.y > 0 && p.x < w && p.y < h && !fixed
}

/// Pan/zoom state: what part of list mm the canvas shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// List-mm point at the centre of the canvas.
    pub centre: P2,
    /// 1.0 = true size (1 mm = 96/25.4 CSS px).
    pub zoom: f64,
    /// Canvas size in CSS px.
    pub size_px: P2,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport { centre: P2::new(0.0, 0.0), zoom: 1.0, size_px: P2::new(800.0, 600.0) }
    }
}

impl Viewport {
    /// CSS px per list mm.
    pub fn scale(&self) -> f64 {
        self.zoom * PX_PER_MM
    }

    /// The visible rectangle (the SVG `viewBox`).
    pub fn view_box(&self) -> RectMm {
        let s = self.scale();
        let (w, h) = (self.size_px.x / s, self.size_px.y / s);
        RectMm {
            x0: self.centre.x - w / 2.0,
            y0: self.centre.y - h / 2.0,
            x1: self.centre.x + w / 2.0,
            y1: self.centre.y + h / 2.0,
        }
    }

    /// Canvas-local px → list mm.
    pub fn px_to_mm(&self, px: P2) -> P2 {
        let vb = self.view_box();
        let s = self.scale();
        P2::new(vb.x0 + px.x / s, vb.y0 + px.y / s)
    }

    /// List mm → canvas-local px.
    pub fn mm_to_px(&self, mm: P2) -> P2 {
        let vb = self.view_box();
        let s = self.scale();
        P2::new((mm.x - vb.x0) * s, (mm.y - vb.y0) * s)
    }

    /// Moves the view by a pointer drag of `(dx, dy)` px.
    pub fn pan_px(&mut self, dx: f64, dy: f64) {
        let s = self.scale();
        self.centre.x -= dx / s;
        self.centre.y -= dy / s;
    }

    /// Sets the zoom (clamped) keeping the mm point under `px` fixed.
    pub fn zoom_about(&mut self, px: P2, zoom: f64) {
        let before = self.px_to_mm(px);
        self.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        let after = self.px_to_mm(px);
        self.centre.x += before.x - after.x;
        self.centre.y += before.y - after.y;
    }

    /// Next preset step up (`dir > 0`) or down, about the canvas centre.
    pub fn step_zoom(&mut self, dir: i32) {
        let z = self.zoom;
        let next = if dir > 0 {
            ZOOM_STEPS.iter().copied().find(|s| *s > z + 1e-9).unwrap_or(ZOOM_MAX)
        } else {
            ZOOM_STEPS.iter().rev().copied().find(|s| *s < z - 1e-9).unwrap_or(ZOOM_MIN)
        };
        let c = P2::new(self.size_px.x / 2.0, self.size_px.y / 2.0);
        self.zoom_about(c, next);
    }

    /// Keep the 10 mm margin and room for fixed-pixel dimension labels even
    /// when a docked inspector leaves a very short drawing board.
    pub fn fit(&mut self, bounds: RectMm) {
        let (w, h) = (bounds.width() + 20.0, bounds.height() + 20.0);
        let axis = |px: f64, mm: f64| {
            let physical = px / mm;
            let annotated = (px - 64.0) / (mm - 20.0).max(0.001);
            physical.min(annotated) / PX_PER_MM
        };
        let zx = axis(self.size_px.x, w);
        let zy = axis(self.size_px.y, h);
        self.zoom = zx.min(zy).clamp(ZOOM_MIN, ZOOM_MAX);
        self.centre = P2::new((bounds.x0 + bounds.x1) / 2.0, (bounds.y0 + bounds.y1) / 2.0);
    }

    /// Clamps the centre so at least a quarter of `bounds` stays visible.
    pub fn clamp_to(&mut self, bounds: RectMm) {
        let vb = self.view_box();
        let (hw, hh) = (vb.width() / 2.0, vb.height() / 2.0);
        let (qw, qh) = (bounds.width() / 4.0, bounds.height() / 4.0);
        let (lo_x, hi_x) = (bounds.x0 + qw - hw, bounds.x1 - qw + hw);
        let (lo_y, hi_y) = (bounds.y0 + qh - hh, bounds.y1 - qh + hh);
        if lo_x <= hi_x {
            self.centre.x = self.centre.x.clamp(lo_x, hi_x);
        }
        if lo_y <= hi_y {
            self.centre.y = self.centre.y.clamp(lo_y, hi_y);
        }
    }

    /// Zoom as a whole percentage.
    pub fn percent(&self) -> u32 {
        (self.zoom * 100.0).round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn px_mm_round_trip() {
        let mut v = Viewport { centre: P2::new(20.0, 30.0), zoom: 1.5, size_px: P2::new(640.0, 480.0) };
        let px = P2::new(100.0, 50.0);
        let mm = v.px_to_mm(px);
        let back = v.mm_to_px(mm);
        assert!((back.x - px.x).abs() < 1e-9 && (back.y - px.y).abs() < 1e-9);
        v.zoom_about(px, 3.0);
        let mm2 = v.px_to_mm(px);
        assert!((mm2.x - mm.x).abs() < 1e-9 && (mm2.y - mm.y).abs() < 1e-9);
    }

    #[test]
    fn nearest_pivot_has_parity() {
        let f = GridFrame { origin: P2::new(1.0, 2.0), cell_mm: 10.0, cols: 4, rows: 4 };
        for i in 0..50 {
            for j in 0..50 {
                let p = f.nearest_pivot(P2::new(1.0 + f64::from(i) * 0.83, 2.0 + f64::from(j) * 0.77));
                assert!(p.has_pivot_parity());
            }
        }
        assert_eq!(f.nearest_pivot(f.at(3, 2)), Pivot::new(3, 2));
    }

    #[test]
    fn zoom_steps_clamp() {
        let mut v = Viewport::default();
        for _ in 0..20 {
            v.step_zoom(1);
        }
        assert_eq!(v.zoom, ZOOM_MAX);
        for _ in 0..20 {
            v.step_zoom(-1);
        }
        assert_eq!(v.zoom, ZOOM_MIN);
    }
}
