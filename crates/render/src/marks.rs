//! Print helpers: scale bar, crop and registration marks, and a
//! built-in single-stroke font, so labels are paths and never `<text>`.
//! Positions are chosen by knotwork-fab; these only draw.

use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, Point, Rect, Vec2};
use knotwork_geom::{Layer, Rgba, Role};

use crate::paths::{bbox, circle, fmt_d};
use crate::types::{DisplayItem, LineCap, ResolvedPaint};

/// Line width of marks and labels in mm.
const MARK_MM: f64 = 0.25;

/// Glyphs on a 4 × 6 grid (x right, y down from the cap line), as polylines.
fn glyph(c: char) -> &'static [&'static [(f64, f64)]] {
    match c {
        '0' => &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 0.0)], &[(4.0, 0.0), (0.0, 6.0)]],
        '1' => &[&[(1.0, 1.0), (2.0, 0.0), (2.0, 6.0)], &[(1.0, 6.0), (3.0, 6.0)]],
        '2' => &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0), (0.0, 6.0), (4.0, 6.0)]],
        '3' => &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0)], &[(0.0, 3.0), (4.0, 3.0)]],
        '4' => &[&[(0.0, 0.0), (0.0, 3.0), (4.0, 3.0)], &[(4.0, 0.0), (4.0, 6.0)]],
        '5' => &[&[(4.0, 0.0), (0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (4.0, 6.0), (0.0, 6.0)]],
        '6' => &[&[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0), (4.0, 6.0), (4.0, 3.0), (0.0, 3.0)]],
        '7' => &[&[(0.0, 0.0), (4.0, 0.0), (1.0, 6.0)]],
        '8' => &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 0.0)], &[(0.0, 3.0), (4.0, 3.0)]],
        '9' => &[&[(4.0, 3.0), (0.0, 3.0), (0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0)]],
        '.' => &[&[(2.0, 5.4), (2.0, 6.0)]],
        '-' => &[&[(0.5, 3.0), (3.5, 3.0)]],
        '%' => &[
            &[(0.0, 6.0), (4.0, 0.0)],
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
            &[(3.0, 5.0), (4.0, 5.0), (4.0, 6.0), (3.0, 6.0), (3.0, 5.0)],
        ],
        '×' => &[&[(0.5, 1.5), (3.5, 4.5)], &[(3.5, 1.5), (0.5, 4.5)]],
        'm' => &[&[(0.0, 6.0), (0.0, 2.0), (4.0, 2.0), (4.0, 6.0)], &[(2.0, 2.0), (2.0, 6.0)]],
        'c' => &[&[(4.0, 2.0), (0.0, 2.0), (0.0, 6.0), (4.0, 6.0)]],
        'i' => &[&[(2.0, 2.0), (2.0, 6.0)], &[(2.0, 0.4), (2.0, 1.0)]],
        'n' => &[&[(0.0, 6.0), (0.0, 2.0), (4.0, 2.0), (4.0, 6.0)]],
        _ => &[],
    }
}

/// `text` in the built-in single-stroke font (`0-9 . % × m c i n -` and
/// space; other characters leave a blank), cap height `height_mm`, with the
/// baseline's left end at `at`. Stroke it at about `height_mm / 10`.
pub fn stroke_text(at: Point, text: &str, height_mm: f64) -> BezPath {
    let k = height_mm / 6.0;
    let mut p = BezPath::new();
    let mut x = at.x;
    for c in text.chars() {
        for line in glyph(c) {
            for (i, (gx, gy)) in line.iter().enumerate() {
                let q = Point::new(x + gx * k, at.y - height_mm + gy * k);
                if i == 0 { p.move_to(q) } else { p.line_to(q) }
            }
        }
        x += 6.0 * k;
    }
    p
}

fn mark(path: &BezPath, layer: Layer) -> DisplayItem {
    DisplayItem {
        id: None,
        role: Role::Mark,
        layer,
        z: 0,
        group: None,
        path: crate::DisplayPath::from(fmt_d(path, Vec2::ZERO)).into(),
        bbox: bbox(path, Vec2::ZERO, 0.5 * MARK_MM),
        paint: ResolvedPaint::stroke(Rgba::BLACK, MARK_MM, LineCap::Butt),
        hit: None,
    }
}

/// A scale bar from `origin` (left end) to the right: the bar, ticks every
/// `tick_mm` (2 mm; 3 mm at the ends) below it, and `label` under the bar.
pub fn scale_bar(origin: Point, length_mm: f64, tick_mm: f64, label: &str) -> Vec<DisplayItem> {
    let mut p = BezPath::new();
    p.move_to(origin);
    p.line_to(origin + Vec2::new(length_mm, 0.0));
    let n = if tick_mm > 0.0 { libm::floor(length_mm / tick_mm + 1e-9) as usize } else { 0 };
    for i in 0..=n {
        let x = (i as f64 * tick_mm).min(length_mm);
        let h = if i == 0 || i == n { 3.0 } else { 2.0 };
        p.move_to(origin + Vec2::new(x, 0.0));
        p.line_to(origin + Vec2::new(x, h));
    }
    if n == 0 || (n as f64) * tick_mm < length_mm - 1e-9 {
        p.move_to(origin + Vec2::new(length_mm, 0.0));
        p.line_to(origin + Vec2::new(length_mm, 3.0));
    }
    let mut out = vec![mark(&p, Layer::Marks)];
    if !label.is_empty() {
        out.push(mark(&stroke_text(origin + Vec2::new(0.0, 6.0), label, 2.5), Layer::Marks));
    }
    out
}

/// Crop marks at the four corners of `trim`: two lines per corner of
/// `length_mm`, starting `offset_mm` outside the trim edge.
pub fn crop_marks(trim: Rect, length_mm: f64, offset_mm: f64) -> Vec<DisplayItem> {
    let mut p = BezPath::new();
    for (x, y, sx, sy) in [
        (trim.x0, trim.y0, -1.0, -1.0),
        (trim.x1, trim.y0, 1.0, -1.0),
        (trim.x1, trim.y1, 1.0, 1.0),
        (trim.x0, trim.y1, -1.0, 1.0),
    ] {
        // Horizontal mark on the trim's horizontal line, vertical on its vertical line.
        p.move_to((x + sx * offset_mm, y));
        p.line_to((x + sx * (offset_mm + length_mm), y));
        p.move_to((x, y + sy * offset_mm));
        p.line_to((x, y + sy * (offset_mm + length_mm)));
    }
    vec![mark(&p, Layer::Marks)]
}

/// Registration marks: a circle of `diameter_mm` with a cross through it at
/// every centre.
pub fn registration_marks(centres: &[Point], diameter_mm: f64) -> Vec<DisplayItem> {
    if centres.is_empty() {
        return Vec::new();
    }
    let r = 0.5 * diameter_mm;
    let mut p = BezPath::new();
    for c in centres {
        circle(&mut p, *c, 0.6 * r);
        p.move_to((c.x - r, c.y));
        p.line_to((c.x + r, c.y));
        p.move_to((c.x, c.y - r));
        p.line_to((c.x, c.y + r));
    }
    vec![mark(&p, Layer::Registration)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_paths() {
        let p = stroke_text(Point::new(0.0, 6.0), "10 mm", 6.0);
        assert_eq!(fmt_d(&p, Vec2::ZERO).matches('M').count(), 2 + 2 + 2 + 2);
        let b = p.elements().len();
        assert!(b > 10);
        assert!(stroke_text(Point::ZERO, "?", 3.0).elements().is_empty());
    }

    #[test]
    fn scale_bar_ticks() {
        let items = scale_bar(Point::new(10.0, 10.0), 100.0, 10.0, "100 mm");
        assert_eq!(items.len(), 2);
        // bar + 11 ticks
        assert_eq!(items[0].d.matches('M').count(), 12);
        assert!(items[0].d.starts_with("M 10 10 L 110 10"));
        let crop = crop_marks(Rect::new(0.0, 0.0, 100.0, 50.0), 5.0, 3.0);
        assert_eq!(crop[0].d.matches('M').count(), 8);
        assert!(crop[0].d.starts_with("M -3 0 L -8 0 M 0 -3 L 0 -8"));
        let reg = registration_marks(&[Point::new(5.0, 5.0)], 5.0);
        assert_eq!(reg[0].layer, Layer::Registration);
    }
}
