//! Printable sheets beside the design itself: the dot-grid sheet a pupil draws a
//! plait on, and the counts
//! caption on a construction-sheet print. Pure (`no_std + alloc`): the PDF
//! emitters in `pdf` draw what is planned here.

use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, Point, Rect, Shape, Size, Vec2};
use knotwork_geom::{Layer, Rgba, Role, write_path_data};
use knotwork_render::{DisplayItem, FillRule, LineCap, ResolvedPaint};

use crate::content::{Content, DrawItem};
use crate::font::{label_width, stroke_label};
use crate::paper::Paper;
use crate::plan::{PageRole, PrintPlan, scale_bar_mm};
use crate::report::{CheckCode, Issue, Location, Measure, Param, Params, Severity, ValidationReport};
use crate::spec::PrintSpec;
use crate::tile::single_area;
use crate::{Error, Purpose};

/// Length of the check bar on a dot-grid sheet, mm ("exactly 10.000 mm").
pub const CHECK_BAR_MM: f64 = 10.0;

/// Smallest margin of a dot-grid sheet, mm.
pub const SHEET_MARGIN_MM: f64 = 15.0;

/// Height of the header band of a dot-grid sheet, mm.
pub const SHEET_HEADER_MM: f64 = 32.0;

/// Height of the footer band of a dot-grid sheet, mm.
pub const SHEET_FOOTER_MM: f64 = 14.0;

const MARK_MM: f64 = 0.25;

/// Settings of a dot-grid sheet (Bain's step 1 pre-drawn).
#[derive(Clone, Debug, PartialEq)]
pub struct DotGridSpec {
    /// Cells across (`p`).
    pub cols: u32,
    /// Cells down (`q`).
    pub rows: u32,
    /// Cell pitch in mm (the distance between neighbouring primary dots).
    pub pitch_mm: f64,
    /// Paper and orientation; the margin is at least [`SHEET_MARGIN_MM`].
    pub paper: Paper,
    /// Grey of the secondary dots in %K (default 50).
    pub secondary_grey_k: u8,
    /// PDF Info `/Title`; `None` uses the header text.
    pub title: Option<String>,
    /// PDF Info `/Creator`; default `"Knotwork {version}"`.
    pub generator: Option<String>,
}

impl Default for DotGridSpec {
    fn default() -> Self {
        DotGridSpec {
            cols: 5,
            rows: 7,
            pitch_mm: 10.0,
            paper: Paper::a4(),
            secondary_grey_k: 50,
            title: None,
            generator: Some(alloc::format!("Knotwork {}", env!("CARGO_PKG_VERSION"))),
        }
    }
}

/// Caller-supplied strings of a dot-grid sheet (English defaults; drawn in the
/// single-stroke font, so upper-cased).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DotGridLabels {
    /// Header; `{cols}` and `{rows}` are the cell counts.
    pub header: String,
    /// Label of the name rule.
    pub name: String,
    /// Label of the date rule.
    pub date: String,
    /// Label beside the check bar.
    pub check_bar: String,
}

impl Default for DotGridLabels {
    fn default() -> Self {
        DotGridLabels {
            header: String::from("{cols} × {rows} cells"),
            name: String::from("Name"),
            date: String::from("Date"),
            check_bar: String::from("10 mm - measure to check the print is true size"),
        }
    }
}

/// A planned dot-grid sheet, in page mm (origin top-left, +y down).
#[derive(Clone, Debug, PartialEq)]
pub struct DotGridSheet {
    /// Page size.
    pub size_mm: Size,
    /// The field the grid is centred in (printable area minus header and footer).
    pub field: Rect,
    /// The grid: primary dot `(0, 0)` to `(cols, rows)`.
    pub grid: Rect,
    /// Primary dots (cell corners), row-major.
    pub primary: Vec<Point>,
    /// Secondary dots (cell centres), row-major.
    pub secondary: Vec<Point>,
    /// Radius of a primary dot, mm.
    pub primary_r_mm: f64,
    /// Radius of a secondary dot, mm.
    pub secondary_r_mm: f64,
    /// The check bar: one path, [`CHECK_BAR_MM`] long, with end ticks.
    pub check_bar: DisplayItem,
    /// Header, rules, labels and the check bar (stroked marks).
    pub marks: Vec<DisplayItem>,
    /// Grey of the secondary dots.
    pub secondary_grey: Rgba,
}

impl DotGridSheet {
    /// Number of dots: `(cols + 1)(rows + 1) + cols·rows`.
    pub fn dot_count(&self) -> usize {
        self.primary.len() + self.secondary.len()
    }

    /// The dots as filled circles, primary first.
    pub fn dot_items(&self) -> Vec<DrawItem> {
        let black = ResolvedPaint::fill(Rgba::BLACK, FillRule::NonZero);
        let grey = ResolvedPaint::fill(self.secondary_grey, FillRule::NonZero);
        let dot = |c: Point, r: f64, paint: &ResolvedPaint| {
            let path = knotwork_geom::kurbo::Circle::new(c, r).to_path(0.01);
            DrawItem {
                bbox: Rect::from_center_size(c, Size::new(2.0 * r, 2.0 * r)),
                path,
                paint: paint.clone(),
                layer: Layer::Construction,
            }
        };
        let mut out = Vec::with_capacity(self.dot_count());
        out.extend(self.primary.iter().map(|c| dot(*c, self.primary_r_mm, &black)));
        out.extend(self.secondary.iter().map(|c| dot(*c, self.secondary_r_mm, &grey)));
        out
    }

    /// The dots and their extent as PDF content.
    #[cfg_attr(not(feature = "pdf"), allow(dead_code))]
    pub(crate) fn content(&self) -> Content {
        Content { items: self.dot_items(), drawn: self.grid }
    }
}

fn item(path: &BezPath, width: f64) -> DisplayItem {
    let mut d = String::new();
    write_path_data(&mut d, path, Vec2::ZERO, 3);
    let bbox = if path.elements().is_empty() { Rect::ZERO } else { path.bounding_box().inflate(width, width) };
    DisplayItem {
        id: None,
        role: Role::Mark,
        layer: Layer::Marks,
        z: 0,
        group: None,
        path: knotwork_render::DisplayPath::from(d).into(),
        bbox,
        paint: ResolvedPaint::stroke(Rgba::BLACK, width, LineCap::Butt),
        hit: None,
    }
}

fn text(at: Point, s: &str, h: f64) -> DisplayItem {
    let mut it = item(&stroke_label(at, s, h), (h / 10.0).max(0.2));
    it.paint.linecap = LineCap::Round;
    it
}

/// Text scaled down from cap height `h` so it is at most `max_w` wide.
fn fit_text(at: Point, s: &str, h: f64, max_w: f64) -> DisplayItem {
    let w = label_width(s, h);
    let h = if w > max_w && w > 0.0 { (h * max_w / w).max(0.8) } else { h };
    text(at, s, h)
}

/// The check bar path: `M x0 y L x0+10 y` plus 3 mm end ticks centred on it.
fn check_bar_path(origin: Point) -> BezPath {
    let mut p = BezPath::new();
    p.move_to(origin);
    p.line_to(origin + Vec2::new(CHECK_BAR_MM, 0.0));
    for x in [0.0, CHECK_BAR_MM] {
        p.move_to(origin + Vec2::new(x, -1.5));
        p.line_to(origin + Vec2::new(x, 1.5));
    }
    p
}

fn grid_too_large(spec: &DotGridSpec, field: Rect) -> ValidationReport {
    let pitch = spec.pitch_mm;
    let max = |len: f64| if pitch > 0.0 { libm::floor(len / pitch + 1e-9).max(0.0) as i64 } else { 0 };
    let w = f64::from(spec.cols) * pitch;
    let h = f64::from(spec.rows) * pitch;
    let mut r = ValidationReport::new(Purpose::Print, "worksheet", [w, h]);
    let mut params = Params::new();
    params.insert(Cow::Borrowed("max_cols"), Param::Int(max(field.width())));
    params.insert(Cow::Borrowed("max_rows"), Param::Int(max(field.height())));
    params.insert(Cow::Borrowed("pitch"), Param::Quantity(Measure::mm(pitch)));
    let overflow_w = w / field.width().max(1e-9) >= h / field.height().max(1e-9);
    r.issues.push(Issue {
        code: CheckCode::C05,
        severity: Severity::Error,
        message_id: Cow::Borrowed("worksheet-grid-too-large"),
        params,
        location: Location::Global,
        measured: Some(Measure::mm(if overflow_w { w } else { h })),
        limit: Some(Measure::mm(if overflow_w { field.width() } else { field.height() })),
        fixes: Vec::new(),
    });
    r.finish();
    r
}

/// Plans a dot-grid sheet (L1): primary dots at the cell corners and
/// secondary dots at the cell centres of a `cols × rows` grid at `pitch_mm`,
/// centred in the field between a header (`"{cols} × {rows} cells"`, Name and
/// Date rules) and a footer with the 10 mm check bar. Never rescales: when the
/// grid does not fit the field the result is [`Error::Blocked`] with a C05
/// `worksheet-grid-too-large` issue carrying the largest `max_cols × max_rows`
/// at that pitch.
pub fn dot_grid(spec: &DotGridSpec, labels: &DotGridLabels) -> Result<DotGridSheet, Error> {
    let paper = spec.paper.clone().with_margin(spec.paper.margin_mm.max(SHEET_MARGIN_MM));
    let size = paper.size();
    let p = paper.printable();
    let field = Rect::new(p.x0, p.y0 + SHEET_HEADER_MM, p.x1, (p.y1 - SHEET_FOOTER_MM).max(p.y0 + SHEET_HEADER_MM));
    let pitch = spec.pitch_mm;
    let (w, h) = (f64::from(spec.cols) * pitch, f64::from(spec.rows) * pitch);
    if spec.cols == 0 || spec.rows == 0 || !(pitch.is_finite() && pitch > 0.0) {
        return Err(Error::Blocked(alloc::boxed::Box::new(grid_too_large(spec, field))));
    }
    if w > field.width() + 1e-3 || h > field.height() + 1e-3 {
        return Err(Error::Blocked(alloc::boxed::Box::new(grid_too_large(spec, field))));
    }
    let origin = Point::new(field.center().x - 0.5 * w, field.center().y - 0.5 * h);
    let grid = Rect::from_origin_size(origin, Size::new(w, h));
    let mut primary = Vec::with_capacity(((spec.cols + 1) * (spec.rows + 1)) as usize);
    for j in 0..=spec.rows {
        for i in 0..=spec.cols {
            primary.push(origin + Vec2::new(f64::from(i) * pitch, f64::from(j) * pitch));
        }
    }
    let mut secondary = Vec::with_capacity((spec.cols * spec.rows) as usize);
    for j in 0..spec.rows {
        for i in 0..spec.cols {
            secondary.push(origin + Vec2::new((f64::from(i) + 0.5) * pitch, (f64::from(j) + 0.5) * pitch));
        }
    }
    let primary_r_mm = (0.06 * pitch).clamp(0.35, 1.0);
    let secondary_r_mm = 0.7 * primary_r_mm;
    // Header: the size, then the Name and Date rules.
    let header = labels.header.replace("{cols}", &spec.cols.to_string()).replace("{rows}", &spec.rows.to_string());
    let mut marks = vec![fit_text(Point::new(p.x0, p.y0 + 7.0), &header, 6.0, p.width())];
    let rule_y = p.y0 + 20.0;
    let half = 0.5 * p.width();
    for (k, label) in [&labels.name, &labels.date].into_iter().enumerate() {
        let x0 = p.x0 + k as f64 * (half + 5.0);
        let lw = label_width(label, 3.5) + 2.0;
        marks.push(fit_text(Point::new(x0, rule_y), label, 3.5, half - 10.0));
        let mut rule = BezPath::new();
        rule.move_to((x0 + lw.min(half - 20.0), rule_y + 0.5));
        rule.line_to((x0 + half - 5.0, rule_y + 0.5));
        marks.push(item(&rule, MARK_MM));
    }
    // Footer: the check bar and its label.
    let bar_at = Point::new(p.x0, p.y1 - 6.0);
    let check_bar = item(&check_bar_path(bar_at), MARK_MM);
    marks.push(check_bar.clone());
    marks.push(fit_text(
        Point::new(p.x0 + CHECK_BAR_MM + 4.0, bar_at.y + 1.25),
        &labels.check_bar,
        2.5,
        p.width() - CHECK_BAR_MM - 4.0,
    ));
    let k = f64::from(spec.secondary_grey_k.min(100));
    Ok(DotGridSheet {
        size_mm: size,
        field,
        grid,
        primary,
        secondary,
        primary_r_mm,
        secondary_r_mm,
        check_bar,
        marks,
        secondary_grey: knotwork_render::grey_k(k).opaque(),
    })
}

/// Caption lines placed on a page (e.g. the counts caption of a construction
/// sheet): right-aligned in the footer band beside
/// the scale bar, at a 3 mm cap height scaled down to fit. With no footer
/// (no scale bar and no instruction) they go at the top left of the design
/// area. `area` is the page's design area ([`single_area`]).
pub fn caption_marks(area: Rect, spec: &PrintSpec, lines: &[String]) -> Vec<DisplayItem> {
    let footer = spec.scale_bar || spec.instruction;
    let bar = if spec.scale_bar { scale_bar_mm(spec.paper.printable().width()) + 5.0 } else { 0.0 };
    let max_w = (area.width() - bar).max(10.0);
    let mut out = Vec::new();
    for (k, s) in lines.iter().filter(|s| !s.is_empty()).enumerate() {
        let h = 3.0;
        let w = label_width(s, h).min(max_w);
        let at = if footer {
            Point::new(area.x1 - w, area.y1 + 8.0 + 4.5 * k as f64)
        } else {
            Point::new(area.x0, area.y0 + 4.0 + 4.5 * k as f64)
        };
        out.push(fit_text(at, s, h, max_w));
    }
    out
}

/// Adds [`caption_marks`] to the untiled page or the page map of a plan (tile
/// pages keep their numbering in that slot). Returns true when a page took it.
pub fn add_caption(plan: &mut PrintPlan, spec: &PrintSpec, lines: &[String]) -> bool {
    if lines.iter().all(String::is_empty) {
        return false;
    }
    let footer = spec.scale_bar || spec.instruction;
    let mut placed = false;
    for page in &mut plan.pages {
        if matches!(page.role, PageRole::Single | PageRole::PageMap) {
            let area = single_area(&spec.paper, footer);
            page.marks.extend(caption_marks(area, spec, lines));
            placed = true;
        }
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_count_and_check_bar() {
        let s = dot_grid(&DotGridSpec { cols: 5, rows: 7, ..Default::default() }, &DotGridLabels::default()).unwrap();
        assert_eq!(s.dot_count(), 6 * 8 + 5 * 7);
        assert_eq!(s.dot_items().len(), s.dot_count());
        assert!(s.check_bar.d.starts_with("M "), "{}", s.check_bar.d);
        let p = BezPath::from_svg(&s.check_bar.d).unwrap();
        let first = p.segments().next().unwrap();
        let len = knotwork_geom::kurbo::ParamCurveArclen::arclen(&first, 1e-9);
        assert!((len - CHECK_BAR_MM).abs() < 1e-9, "{len}");
        // Centred in the field, true pitch.
        assert!((s.grid.width() - 50.0).abs() < 1e-9 && (s.grid.height() - 70.0).abs() < 1e-9);
        assert!((s.grid.center().x - s.field.center().x).abs() < 1e-9);
        assert!((s.primary[1].x - s.primary[0].x - 10.0).abs() < 1e-12);
    }

    #[test]
    fn too_large_is_refused_with_the_maximum() {
        let e = dot_grid(&DotGridSpec { cols: 30, rows: 7, ..Default::default() }, &DotGridLabels::default());
        let Err(Error::Blocked(r)) = e else { panic!("expected Blocked") };
        let i = &r.issues[0];
        assert_eq!(i.code, CheckCode::C05);
        assert_eq!(i.message_id, "worksheet-grid-too-large");
        // A4 printable width with a 15 mm margin: 180 mm → 18 cells at 10 mm.
        assert_eq!(i.params.get("max_cols"), Some(&Param::Int(18)));
    }

    #[test]
    fn caption_goes_to_single_pages_footer() {
        let spec = PrintSpec::default();
        let mut plan = crate::plan_print(Rect::new(0.0, 0.0, 60.0, 80.0), &spec, &crate::Labels::default());
        let n = plan.pages[0].marks.len();
        assert!(add_caption(&mut plan, &spec, &["5 × 7 cells".into(), "1 Strand, 58 Crossings".into()]));
        assert_eq!(plan.pages[0].marks.len(), n + 2);
        let area = single_area(&spec.paper, true);
        for m in &plan.pages[0].marks[n..] {
            assert!(m.bbox.y0 >= area.y1 && m.bbox.x1 <= area.x1 + 1.0, "{:?}", m.bbox);
        }
    }
}
