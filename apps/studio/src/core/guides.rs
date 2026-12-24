//! Guides, dimensions and the measure tool share the same mm frame as snapping.
//! Pure geometry and formatting; the canvas draws them.
//!
//! * A **guide** is a vertical (`X`) or horizontal (`Y`) line dragged out of a
//!   ruler. It is stored in mm relative to the Grid's doubled origin, so it
//!   stays attached to the Design when the drawing's bounds move, and it
//!   snaps to the lattice lines of the construction (every half cell: primary
//!   Dot / cell lines at even doubled coordinates, secondary Dot and Pivot
//!   lines at odd ones).
//! * The **measure** tool drags a segment whose ends snap to Pivots and Dots
//!   and shows its length and angle in the display unit.
//! * **Dimensions** label the Grid's overall width and height.
//!
//! Guides are editor state, not the Design: they are not undo entries and
//! persist in the Document's `editor` block (`editor.guides`, which
//! `knotwork-format` preserves as an unknown key of the `editor` object).

use knotwork_format::Document;
use serde_json::{Value, json};

use super::geometry::{GridFrame, P2};
use super::quantity::{NumLocale, format_num};
use crate::i18n::{LengthUnit, t, tf};

/// The key of the guides in the Document's `editor` block.
pub const EDITOR_KEY: &str = "guides";
/// Snap tolerance in screen px.
pub const SNAP_PX: f64 = 8.0;

/// Which way a guide runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuideAxis {
    /// A vertical line at an x (dragged from the top ruler).
    X,
    /// A horizontal line at a y (dragged from the left ruler).
    Y,
}

impl GuideAxis {
    const fn key(self) -> &'static str {
        match self {
            GuideAxis::X => "x",
            GuideAxis::Y => "y",
        }
    }
}

/// A guide: its axis and position in mm from the Grid's doubled origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    /// Axis.
    pub axis: GuideAxis,
    /// Position, mm (relative to the Grid origin).
    pub mm: f64,
}

/// What a guide or measure end snapped to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapKind {
    /// A primary Dot (cell corner) or a cell line.
    PrimaryDot,
    /// A secondary Dot (cell centre) or its line.
    SecondaryDot,
    /// A Pivot (cell edge midpoint).
    Pivot,
}

impl SnapKind {
    /// The message id naming it.
    pub const fn label_id(self) -> &'static str {
        match self {
            SnapKind::PrimaryDot => "snap-primary-dot",
            SnapKind::SecondaryDot => "snap-secondary-dot",
            SnapKind::Pivot => "snap-pivot",
        }
    }
}

/// A guide being dragged (from a ruler, or an existing one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideDrag {
    /// Axis.
    pub axis: GuideAxis,
    /// The guide moved (`None`: a new one).
    pub index: Option<usize>,
    /// Current position relative to the Grid origin, mm (`None` until the
    /// pointer is over the canvas).
    pub at: Option<f64>,
    /// What it snapped to.
    pub snap: Option<SnapKind>,
}

/// The measure tool's segment, list mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    /// Start.
    pub from: P2,
    /// End.
    pub to: P2,
    /// Still dragging.
    pub active: bool,
    /// What the ends snapped to.
    pub snaps: (Option<SnapKind>, Option<SnapKind>),
}

impl Measurement {
    /// Length, mm.
    pub fn length_mm(&self) -> f64 {
        self.from.dist(self.to)
    }

    /// Angle in degrees in [0, 360), counter-clockwise from +x as seen on
    /// screen (list y points down).
    pub fn angle_deg(&self) -> f64 {
        let a = (-(self.to.y - self.from.y)).atan2(self.to.x - self.from.x).to_degrees();
        let a = if a < 0.0 { a + 360.0 } else { a };
        if (a - 360.0).abs() < 1e-9 { 0.0 } else { a }
    }

    /// `Δx`, `Δy` in mm (y down).
    pub fn delta(&self) -> (f64, f64) {
        (self.to.x - self.from.x, self.to.y - self.from.y)
    }
}

/// A length in the display unit: mm with 2 decimals or inches with 3.
pub fn length_text(mm: f64, unit: LengthUnit, loc: NumLocale) -> String {
    match unit {
        LengthUnit::Mm => format!("{}\u{a0}{}", format_num(mm, 2, loc), t("unit-mm")),
        LengthUnit::In => format!("{}\u{a0}{}", format_num(mm / 25.4, 3, loc), t("unit-in")),
    }
}

/// "25.40 mm · 45.0°" (numbers in the UI locale).
pub fn measure_label(m: &Measurement, unit: LengthUnit, loc: NumLocale) -> String {
    tf(
        "measure-label",
        &[
            ("length", length_text(m.length_mm(), unit, loc).into()),
            ("angle", format_num(m.angle_deg(), 1, loc).into()),
        ],
    )
}

/// The snap kind of a doubled lattice point.
pub fn kind_at(x: i64, y: i64) -> SnapKind {
    match (x.rem_euclid(2), y.rem_euclid(2)) {
        (0, 0) => SnapKind::PrimaryDot,
        (1, 1) => SnapKind::SecondaryDot,
        _ => SnapKind::Pivot,
    }
}

/// Snaps a list-mm point to the nearest Pivot or Dot within `tol_mm`.
pub fn snap_point(mm: P2, frame: &GridFrame, tol_mm: f64) -> (P2, Option<SnapKind>) {
    let d = frame.doubled(mm);
    let (x, y) = (d.x.round(), d.y.round());
    let at = frame.at(x as i32, y as i32);
    if at.dist(mm) <= tol_mm { (at, Some(kind_at(x as i64, y as i64))) } else { (mm, None) }
}

/// Snaps a coordinate along an axis to the nearest half-cell line within
/// `tol_mm`; works in Grid-relative mm (`rel`). Even half-cells are the cell
/// lines with the primary Dots, odd ones carry the secondary Dots.
pub fn snap_line(rel: f64, cell_mm: f64, tol_mm: f64) -> (f64, Option<SnapKind>) {
    if !(cell_mm.is_finite() && cell_mm > 0.0) {
        return (rel, None);
    }
    let k = (rel / (cell_mm / 2.0)).round();
    let at = k * cell_mm / 2.0;
    if (at - rel).abs() <= tol_mm {
        let kind = if (k as i64).rem_euclid(2) == 0 { SnapKind::PrimaryDot } else { SnapKind::SecondaryDot };
        (at, Some(kind))
    } else {
        (rel, None)
    }
}

/// The list-mm origin guides are relative to.
pub fn origin(frame: Option<&GridFrame>) -> P2 {
    frame.map_or(P2::default(), |f| f.origin)
}

/// A guide's position in list mm.
pub fn guide_list_mm(g: &Guide, frame: Option<&GridFrame>) -> f64 {
    let o = origin(frame);
    match g.axis {
        GuideAxis::X => o.x + g.mm,
        GuideAxis::Y => o.y + g.mm,
    }
}

/// The Grid-relative position of a list-mm pointer for a guide on `axis`,
/// snapped (`tol_mm`, 0 = off).
pub fn guide_at(axis: GuideAxis, mm: P2, frame: Option<&GridFrame>, tol_mm: f64) -> (f64, Option<SnapKind>) {
    let o = origin(frame);
    let rel = match axis {
        GuideAxis::X => mm.x - o.x,
        GuideAxis::Y => mm.y - o.y,
    };
    match frame {
        Some(f) if tol_mm > 0.0 => snap_line(rel, f.cell_mm, tol_mm),
        _ => (rel, None),
    }
}

/// The overall size the dimension labels show: the Grid's width and height, mm.
pub fn dimensions(frame: &GridFrame) -> (f64, f64) {
    let r = frame.rect();
    (r.width(), r.height())
}

/// The guides stored in a Document's `editor` block.
pub fn read(doc: &Document) -> Vec<Guide> {
    let Some(Value::Array(items)) = doc.editor.ext.get(EDITOR_KEY) else { return Vec::new() };
    items
        .iter()
        .filter_map(|v| {
            let axis = match v.get("axis")?.as_str()? {
                "x" => GuideAxis::X,
                "y" => GuideAxis::Y,
                _ => return None,
            };
            let mm = v.get("mm")?.as_f64().filter(|m| m.is_finite())?;
            Some(Guide { axis, mm })
        })
        .collect()
}

/// Stores the guides in the Document's `editor` block (removes the key when
/// there are none). Not an undo entry (editor settings).
pub fn write(doc: &mut Document, guides: &[Guide]) {
    if guides.is_empty() {
        doc.editor.ext.remove(EDITOR_KEY);
        return;
    }
    let items: Vec<Value> =
        guides.iter().map(|g| json!({ "axis": g.axis.key(), "mm": (g.mm * 1000.0).round() / 1000.0 })).collect();
    doc.editor.ext.insert(EDITOR_KEY.into(), Value::Array(items));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, with_lang};
    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Style;

    fn frame() -> GridFrame {
        GridFrame { origin: P2::new(5.0, 7.0), cell_mm: 10.0, cols: 4, rows: 3 }
    }

    #[test]
    fn measure_math() {
        let m = Measurement { from: P2::new(0.0, 0.0), to: P2::new(30.0, -40.0), active: false, snaps: (None, None) };
        assert!((m.length_mm() - 50.0).abs() < 1e-12);
        assert!((m.angle_deg() - 53.130_102_354).abs() < 1e-6, "{}", m.angle_deg());
        let down = Measurement { to: P2::new(0.0, 10.0), ..m };
        assert!((down.angle_deg() - 270.0).abs() < 1e-9);
        let left = Measurement { to: P2::new(-1.0, 0.0), ..m };
        assert!((left.angle_deg() - 180.0).abs() < 1e-9);
        assert_eq!(Measurement { to: P2::new(2.0, 0.0), ..m }.angle_deg(), 0.0);
        with_lang(Lang::En, || {
            let l = measure_label(&Measurement { to: P2::new(25.4, 0.0), ..m }, LengthUnit::In, NumLocale::Point);
            assert_eq!(l, "1\u{a0}in · 0°");
        });
        with_lang(Lang::Hu, || {
            let l = measure_label(&m, LengthUnit::Mm, NumLocale::CommaSpace);
            assert!(l.starts_with("50\u{a0}mm") && l.contains("53,1"), "{l}");
        });
    }

    #[test]
    fn snapping_to_pivots_and_dots() {
        let f = frame();
        // Doubled (2, 1) is a Pivot; (1, 1) a secondary Dot; (2, 2) a primary Dot.
        let (p, k) = snap_point(P2::new(5.0 + 10.4, 7.0 + 5.3), &f, 1.0);
        assert_eq!((p, k), (f.at(2, 1), Some(SnapKind::Pivot)));
        assert_eq!(snap_point(f.at(1, 1), &f, 0.5).1, Some(SnapKind::SecondaryDot));
        assert_eq!(snap_point(f.at(2, 2), &f, 0.5).1, Some(SnapKind::PrimaryDot));
        let off = P2::new(5.0 + 2.5, 7.0 + 2.5);
        assert_eq!(snap_point(off, &f, 1.0), (off, None));
        // Lines: every half cell; even = cell lines, odd = secondary Dots.
        assert_eq!(snap_line(9.6, 10.0, 0.5), (10.0, Some(SnapKind::PrimaryDot)));
        assert_eq!(snap_line(15.3, 10.0, 0.5), (15.0, Some(SnapKind::SecondaryDot)));
        assert_eq!(snap_line(12.0, 10.0, 0.5), (12.0, None));
        let (rel, k) = guide_at(GuideAxis::Y, P2::new(0.0, 7.0 + 20.2), Some(&f), 0.5);
        assert_eq!((rel, k), (20.0, Some(SnapKind::PrimaryDot)));
        assert_eq!(guide_list_mm(&Guide { axis: GuideAxis::Y, mm: rel }, Some(&f)), 27.0);
        assert_eq!(dimensions(&f), (40.0, 30.0));
    }

    #[test]
    fn guides_persist_in_the_editor_block_and_survive_save() {
        let mut doc = Document::new(Design::grid(GridSource::new(3, 3)), Style::default());
        let gs = vec![Guide { axis: GuideAxis::X, mm: 12.5 }, Guide { axis: GuideAxis::Y, mm: -3.0 }];
        write(&mut doc, &gs);
        let bytes = knotwork_format::write(&doc, knotwork_format::Layout::Pretty).unwrap();
        let back = knotwork_format::parse(&bytes).unwrap().document;
        assert_eq!(read(&back), gs);
        write(&mut doc, &[]);
        assert!(read(&doc).is_empty() && doc.editor.is_empty());
    }
}
