//! Thermal-transfer preset:
//! a Transfer sheet for direct-thermal stencil printers — pure black lines
//! at a weight in mm (≥ 0.3), mirrored by default, 1:1 at the printer's
//! resolution (203 or 300 dpi), on an 8.5 in roll or a Letter/A4 sheet. A
//! design wider than the printable width but not longer runs along the
//! feed (rotated 90°); one longer than a piece (roll length, sheet height or
//! the raster limit) is split into pieces that overlap by `overlap_mm`, with
//! registration ticks at both edges and a `k/n` label.
//!
//! [`thermal_plan`] lays the pieces out as [`PagePlan`]s (page mm, the same
//! plan the PDF writer draws); [`thermal_svg`] draws one piece as SVG, which
//! `thermal_png` (feature `raster`) rasterises and thresholds to a 1-bit PNG.

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, Point, Rect, Shape, Size, Vec2};
use knotwork_geom::{Layer, Purpose, Scene, format_number, write_path_data};
use knotwork_render::{DisplayItem, LineCap};

use crate::Error;
use crate::content::{Content, transfer_content};
use crate::plan::{PagePlan, PageRole, PrintPlan, item, text};
use crate::report::{CheckCode, Measure, Param, Severity, ValidationReport, round3};
use crate::spec::TransferSheetSpec;
use crate::validate::{issue, mm, params};

/// The Profile id that implies a thermal Transfer sheet.
pub const THERMAL_PROFILE: &str = "thermal_transfer";

/// Thinnest line that transfers reliably from thermal paper (unverified practice):
/// thinner lines get a T01 Warning.
pub const THERMAL_MIN_LINE_MM: f64 = 0.3;

/// Registration tick length at piece boundaries, mm.
pub const THERMAL_TICK_MM: f64 = 3.0;

/// Height of the `k/n` piece label, mm.
const LABEL_MM: f64 = 3.0;

/// The paper a thermal printer feeds.
#[derive(Clone, Debug, PartialEq)]
pub struct ThermalMedia {
    /// Preset id (`"roll_8in5"`).
    pub id: Cow<'static, str>,
    /// Display name.
    pub label: Cow<'static, str>,
    /// Width across the feed, mm.
    pub width_mm: f64,
    /// Printable width across the feed, centred, mm.
    pub printable_mm: f64,
    /// Sheet length along the feed, mm; `None` for a continuous roll.
    pub sheet_mm: Option<f64>,
    /// Longest printable piece along the feed, mm (a roll's maximum length).
    pub max_length_mm: f64,
    /// Blank lead at both ends of a piece (and the label's room), mm.
    pub lead_mm: f64,
}

impl ThermalMedia {
    /// Brother PJ-7xx 8.5 in roll: 215.9 mm wide, 208.6 mm printable, pieces
    /// up to 2531.5 mm long (PJ-773 specification).
    pub fn roll_8in5() -> ThermalMedia {
        ThermalMedia {
            id: Cow::Borrowed("roll_8in5"),
            label: Cow::Borrowed("Thermal roll 8.5 in (208.6 mm printable)"),
            width_mm: 215.9,
            printable_mm: 208.6,
            sheet_mm: None,
            max_length_mm: 2531.5,
            lead_mm: 6.0,
        }
    }

    /// US Letter thermal stencil sheets (8.5 × 11 in, 208.6 mm printable).
    pub fn letter() -> ThermalMedia {
        ThermalMedia {
            id: Cow::Borrowed("letter"),
            label: Cow::Borrowed("Thermal sheet Letter"),
            width_mm: 215.9,
            printable_mm: 208.6,
            sheet_mm: Some(279.4),
            max_length_mm: 279.4,
            lead_mm: 6.0,
        }
    }

    /// A4 thermal stencil sheets (printable width 203.2 mm, unverified).
    pub fn a4() -> ThermalMedia {
        ThermalMedia {
            id: Cow::Borrowed("a4"),
            label: Cow::Borrowed("Thermal sheet A4"),
            width_mm: 210.0,
            printable_mm: 203.2,
            sheet_mm: Some(297.0),
            max_length_mm: 297.0,
            lead_mm: 6.0,
        }
    }

    /// The shipped media: `roll_8in5`, `letter`, `a4`.
    pub fn shipped() -> [ThermalMedia; 3] {
        [ThermalMedia::roll_8in5(), ThermalMedia::letter(), ThermalMedia::a4()]
    }

    /// A shipped medium by id.
    pub fn preset(id: &str) -> Option<ThermalMedia> {
        ThermalMedia::shipped().into_iter().find(|m| m.id == id)
    }
}

/// Whether the design is turned to run along the feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThermalRotate {
    /// Turned 90° when it is wider than the printable width and its height
    /// fits across (an armband runs along the roll).
    #[default]
    Auto,
    /// Never turned.
    Never,
    /// Always turned.
    Always,
}

/// The thermal-transfer settings of a Transfer sheet
/// ([`TransferSheetSpec::thermal`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ThermalSpec {
    /// Roll or sheet.
    pub media: ThermalMedia,
    /// Printer resolution in dpi: 300 (Brother PJ-7xx) or 203 (PJ-6xx and
    /// most tattoo stencil printers).
    pub dpi: u32,
    /// Mirror the design (default on: the stencil is applied face down).
    pub mirror: bool,
    /// Line weight in mm (default 0.35; ≥ [`THERMAL_MIN_LINE_MM`]).
    pub line_mm: f64,
    /// 1-bit threshold on luma over white (default 128).
    pub threshold: u8,
    /// Turn the design along the feed.
    pub rotate: ThermalRotate,
    /// Overlap of consecutive pieces, mm (default 10).
    pub overlap_mm: f64,
    /// Longest raster side in px (render's 16 384 default); pieces are
    /// shortened so a piece never exceeds it.
    pub max_px: u32,
}

impl Default for ThermalSpec {
    fn default() -> Self {
        ThermalSpec {
            media: ThermalMedia::roll_8in5(),
            dpi: 300,
            mirror: true,
            line_mm: 0.35,
            threshold: 128,
            rotate: ThermalRotate::Auto,
            overlap_mm: 10.0,
            max_px: 16_384,
        }
    }
}

impl ThermalSpec {
    /// The defaults at 203 dpi.
    pub fn dpi_203() -> ThermalSpec {
        ThermalSpec { dpi: 203, ..ThermalSpec::default() }
    }

    /// The Transfer sheet these settings make: edges only, no stop-cut
    /// ticks (they read as lines on skin), black.
    pub fn transfer(self) -> TransferSheetSpec {
        TransferSheetSpec { stop_cut_ticks: false, thermal: Some(self), ..TransferSheetSpec::default() }
    }

    /// The piece length limit along the feed, mm (roll or sheet length minus
    /// the leads, and the raster limit).
    pub fn max_piece_mm(&self) -> f64 {
        let lead = 2.0 * self.media.lead_mm.max(0.0);
        let px_limit = f64::from(self.max_px.max(1)) / f64::from(self.dpi.max(1)) * 25.4;
        (self.media.max_length_mm.min(px_limit) - lead).max(1.0)
    }
}

/// The thermal pages and what was done to fit them.
#[derive(Clone, Debug, PartialEq)]
pub struct ThermalPlan {
    /// One page per piece, page mm.
    pub plan: PrintPlan,
    /// The design was turned 90° to run along the feed.
    pub rotated: bool,
    /// The design's size across and along the feed (after turning), mm.
    pub design_mm: Size,
    /// The validation report (C05 width, T01 line weight, notes).
    pub report: ValidationReport,
}

/// Lays a Transfer sheet out for a thermal printer (`spec.thermal`, or the
/// defaults). Content as [`transfer_content`] with the thermal line weight
/// in black.
pub fn thermal_plan(scene: &Scene, spec: &TransferSheetSpec) -> Result<(Content, ThermalPlan), Error> {
    let t = spec.thermal.clone().unwrap_or_default();
    let spec = TransferSheetSpec { thermal: Some(t.clone()), ..spec.clone() };
    let content = transfer_content(scene, &spec)?;
    let drawn = content.drawn;
    let (w, h) = (drawn.width(), drawn.height());
    let pw = t.media.printable_mm;
    let rotated = match t.rotate {
        ThermalRotate::Never => false,
        ThermalRotate::Always => true,
        ThermalRotate::Auto => w > pw + 1e-6 && h <= pw + 1e-6,
    };
    // Turn (a quarter turn clockwise), then mirror about the vertical centre.
    let turn = if rotated { Affine::new([0.0, 1.0, -1.0, 0.0, 0.0, 0.0]) } else { Affine::IDENTITY };
    let turned = turn.transform_rect_bbox(drawn);
    let mirror =
        if t.mirror { Affine::new([-1.0, 0.0, 0.0, 1.0, turned.x0 + turned.x1, 0.0]) } else { Affine::IDENTITY };
    let design = mirror * turn;
    let d = turned;
    let (across, along) = (d.width(), d.height());

    let mut report = ValidationReport::new(Purpose::TransferSheet, THERMAL_PROFILE, [round3(across), round3(along)]);
    let max_piece = t.max_piece_mm();
    let overlap = t.overlap_mm.clamp(0.0, 0.5 * max_piece);
    let n = if along <= max_piece + 1e-6 {
        1
    } else {
        libm::ceil((along - overlap) / (max_piece - overlap).max(1e-6)).max(1.0) as usize
    };
    let pitch = if n > 1 { (along - overlap) / n as f64 } else { along };
    let piece = if n > 1 { pitch + overlap } else { along };
    report.summary.pages = n as u32;
    report.summary.bed_fit = across <= pw + 1e-6;
    if across > pw + 1e-6 {
        let mut i = issue(
            CheckCode::C05,
            Severity::Error,
            "fab-c05-thermal-width",
            params(&[("w", mm(across)), ("avail_w", mm(pw)), ("media", Param::Text(t.media.id.to_string()))]),
        );
        i.measured = Some(Measure::mm(round3(across)));
        i.limit = Some(Measure::mm(pw));
        report.issues.push(i);
    }
    let px_per_line = t.line_mm * f64::from(t.dpi) / 25.4;
    if t.line_mm < THERMAL_MIN_LINE_MM - 1e-9 || px_per_line < 2.0 {
        let mut i = issue(
            CheckCode::T01,
            Severity::Warning,
            "fab-t01-thermal-thin",
            params(&[("line", mm(t.line_mm)), ("min", mm(THERMAL_MIN_LINE_MM)), ("dpi", Param::Int(t.dpi.into()))]),
        );
        i.measured = Some(Measure::mm(round3(t.line_mm)));
        i.limit = Some(Measure::mm(THERMAL_MIN_LINE_MM));
        report.issues.push(i);
    }
    let fills = content.items.iter().filter(|i| i.paint.fill.is_some()).count();
    if fills > 0 {
        report.issues.push(issue(
            CheckCode::T01,
            Severity::Error,
            "fab-t01-fill",
            params(&[("count", Param::Int(fills as i64))]),
        ));
    }
    if scene.summary.validity != "alternating" && !scene.summary.validity.is_empty() {
        report.issues.push(issue(
            CheckCode::S12,
            Severity::Note,
            "fab-s12-validity",
            params(&[("validity", Param::Text(scene.summary.validity.clone()))]),
        ));
    }
    if t.mirror {
        report.notes.push(Cow::Borrowed("fab-note-mirrored"));
    }
    if rotated {
        report.notes.push(Cow::Borrowed("fab-note-thermal-rotated"));
    }
    if n > 1 {
        report.notes.push(Cow::Borrowed("fab-note-thermal-split"));
    }
    report.finish();

    let lead = t.media.lead_mm.max(0.0);
    let page_w = match t.media.sheet_mm {
        Some(_) => t.media.width_mm,
        None => pw,
    };
    let x_area = 0.5 * (page_w - pw);
    let mut pages = Vec::with_capacity(n);
    for k in 0..n {
        let page_h = t.media.sheet_mm.unwrap_or(piece + 2.0 * lead);
        let top = lead;
        let y0 = d.y0 + k as f64 * pitch;
        let to_page = Affine::translate(Vec2::new(x_area + 0.5 * pw - d.center().x, top - y0));
        let clip = Rect::new(x_area, top, x_area + pw, top + piece);
        let mut marks: Vec<DisplayItem> = Vec::new();
        if n > 1 {
            let label = format!("{}/{}", k + 1, n);
            marks.push(text(
                Point::new(x_area + THERMAL_TICK_MM + 2.0, (top - 1.5).max(LABEL_MM + 0.5)),
                &label,
                LABEL_MM,
            ));
            let mut p = BezPath::new();
            let mut tick = |y: f64| {
                p.move_to((x_area, y));
                p.line_to((x_area + THERMAL_TICK_MM, y));
                p.move_to((x_area + pw - THERMAL_TICK_MM, y));
                p.line_to((x_area + pw, y));
            };
            if k > 0 {
                tick(top);
                tick(top + overlap);
            }
            if k + 1 < n {
                tick(top + piece - overlap);
                tick(top + piece);
            }
            marks.push(item(&p, t.line_mm.max(THERMAL_MIN_LINE_MM), LineCap::Butt, Layer::Marks));
        }
        pages.push(PagePlan {
            size_mm: Size::new(page_w, page_h),
            role: PageRole::Single,
            content: to_page * design,
            content_scale: 1.0,
            clip: Some(clip),
            marks,
        });
    }
    let plan = PrintPlan { drawn, fits_single: n == 1, tiling: None, pages };
    Ok((content, ThermalPlan { plan, rotated, design_mm: Size::new(across, along), report }))
}

/// One planned thermal page as SVG in page mm (white page, black strokes,
/// the piece clipped to its area, marks on top). What `thermal_png`
/// rasterises; also a preview.
pub fn thermal_svg(content: &Content, page: &PagePlan) -> String {
    let (w, h) = (format_number(page.size_mm.width, 3), format_number(page.size_mm.height, 3));
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n"
    ));
    s.push_str(&format!("<rect width=\"{w}\" height=\"{h}\" fill=\"#ffffff\"/>\n"));
    let visible = page.clip.unwrap_or_else(|| Rect::from_origin_size((0.0, 0.0), page.size_mm));
    if let Some(c) = page.clip {
        let mut d = String::new();
        write_path_data(&mut d, &c.to_path(0.1), Vec2::ZERO, 3);
        s.push_str(&format!("<clipPath id=\"piece\"><path d=\"{d}\"/></clipPath>\n<g clip-path=\"url(#piece)\">\n"));
    } else {
        s.push_str("<g>\n");
    }
    for it in &content.items {
        let bb = page.content.transform_rect_bbox(it.bbox);
        if bb.x1 < visible.x0 || bb.x0 > visible.x1 || bb.y1 < visible.y0 || bb.y0 > visible.y1 {
            continue;
        }
        let mut p = it.path.clone();
        p.apply_affine(page.content);
        push_path(&mut s, &p, &it.paint, page.content_scale);
    }
    s.push_str("</g>\n");
    for m in &page.marks {
        if let Ok(p) = BezPath::from_svg(&m.d) {
            push_path(&mut s, &p, &m.paint, 1.0);
        }
    }
    s.push_str("</svg>\n");
    s
}

fn push_path(s: &mut String, p: &BezPath, paint: &knotwork_render::ResolvedPaint, scale: f64) {
    let mut d = String::new();
    write_path_data(&mut d, p, Vec2::ZERO, 3);
    let fill = if paint.fill.is_some() { "#000000" } else { "none" };
    let stroke = if paint.stroke.is_some() {
        format!(
            " stroke=\"#000000\" stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"round\"",
            format_number(paint.stroke_width * scale, 3),
            if paint.linecap == LineCap::Round { "round" } else { "butt" }
        )
    } else {
        String::new()
    };
    s.push_str(&format!("<path fill=\"{fill}\"{stroke} d=\"{d}\"/>\n"));
}

/// The thermal pieces as 1-bit PNGs at the printer's dpi (feature `raster`):
/// one file per piece in order, with the plan's report.
#[cfg(feature = "raster")]
pub fn thermal_png(scene: &Scene, spec: &TransferSheetSpec) -> Result<(Vec<Vec<u8>>, ThermalPlan), Error> {
    let (content, plan) = thermal_plan(scene, spec)?;
    if plan.report.has_errors() && !spec.print.force {
        return Err(Error::Blocked(alloc::boxed::Box::new(plan.report)));
    }
    let t = spec.thermal.clone().unwrap_or_default();
    let raster = knotwork_render::RasterOptions {
        dpi: f64::from(t.dpi.max(1)),
        background: Some(knotwork_geom::Rgba::WHITE),
        max_px: t.max_px.max(1),
    };
    let mut out = Vec::with_capacity(plan.plan.pages.len());
    for page in &plan.plan.pages {
        let img = knotwork_render::svg_to_image(&thermal_svg(&content, page), &raster).map_err(Error::Render)?;
        out.push(knotwork_render::encode_png_mono(&img, t.threshold).map_err(Error::Render)?);
    }
    Ok((out, plan))
}

/// The thermal pieces as one PDF, a page per piece at true scale (feature
/// `pdf`): the same plan as [`thermal_plan`], drawn as vectors.
#[cfg(feature = "pdf")]
pub fn thermal_pdf(scene: &Scene, spec: &TransferSheetSpec, title: &str) -> Result<crate::Artifact, Error> {
    use crate::Format;
    let (content, plan) = thermal_plan(scene, spec)?;
    let mut report = plan.report;
    if report.has_errors() {
        if !spec.print.force {
            return Err(Error::Blocked(alloc::boxed::Box::new(report)));
        }
        report.notes.push(Cow::Borrowed("fab-note-forced"));
    }
    let bytes = crate::pdf::write_pdf(&plan.plan, &content, title, spec.print.generator.as_deref())?;
    let notes = report.notes.clone();
    Ok(crate::Artifact {
        format: Format::Pdf,
        mime: Format::Pdf.mime(),
        ext: Format::Pdf.ext(),
        bytes,
        report,
        pages: Some(plan.plan.pages.len() as u32),
        notes,
    })
}
