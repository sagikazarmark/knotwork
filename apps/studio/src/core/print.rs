//! The Print dialog's pipeline:
//! Document + [`PrintOptions`] → `knotwork-fab` spec → page plan, validation
//! report and page-count summary for the dialog, and the PDF bytes for
//! `Printer::print_pdf` / Download PDF. Three sheets: the Design (Print
//! Purpose, optional counts caption), a Transfer sheet, and a dot-grid
//! sheet of the Grid. Pure: no Dioxus, no platform.

use std::fmt;
use std::fmt::Write as _;
use std::{future::Future, rc::Rc};

use knotwork_core::Knot;
use knotwork_fab::{
    Artifact, Content, DotGridLabels, DotGridSpec, FixAction, Issue, Labels, LineWeight, Orientation, PagePlan,
    PageRole, Paper, Param, PrintPlan, PrintSpec, Severity, TilingSpec, TransferLines, TransferSheetSpec,
    ValidationReport, add_caption, dot_grid, plan_print, print_content, shipped_papers, transfer_content,
    validate_print_content, validate_transfer_content,
};
use knotwork_format::Document;
use knotwork_geom::kurbo::Rect;
use knotwork_geom::{LayoutOptions, Purpose, Scene, Style, UnitContext, resolve};
use knotwork_render::paint_attrs;

use super::derive::{ColourSlots, ViewChoice, render_style};
use super::explain_text::counts_caption;
use super::quantity::{NumLocale, format_num};
use crate::i18n::{Arg, t, tf};

/// What is printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum SheetKind {
    /// The Design in a View (Print Purpose).
    #[default]
    Design,
    /// Lines only, for tracing or iron-on transfer.
    Transfer,
    /// The Grid's primary and secondary dots to draw on.
    DotGrid,
}

/// Construction-line ink of a Construction-sheet print.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ConstructionInk {
    /// K-only grey 15 %.
    #[default]
    Grey15,
    /// K-only grey 25 %.
    Grey25,
    /// Non-photo blue `#A4DDED`.
    NonPhotoBlue,
}

macro_rules! keyed {
    ($t:ty { $($v:path => $k:literal / $id:literal),+ $(,)? }) => {
        impl $t {
            /// Every choice, in menu order.
            pub const ALL: &'static [$t] = &[$($v),+];
            /// Stable key (`<select>` value).
            pub const fn key(self) -> &'static str { match self { $($v => $k),+ } }
            /// Message id of the label.
            pub const fn label_id(self) -> &'static str { match self { $($v => $id),+ } }
            /// Inverse of `key`.
            pub fn from_key(k: &str) -> Option<$t> { Self::ALL.iter().copied().find(|c| c.key() == k) }
        }
    };
}

keyed!(SheetKind {
    SheetKind::Design => "design" / "sheet-design",
    SheetKind::Transfer => "transfer" / "sheet-transfer",
    SheetKind::DotGrid => "dot-grid" / "sheet-dot-grid",
});
keyed!(ConstructionInk {
    ConstructionInk::Grey15 => "grey-15" / "construction-grey-15",
    ConstructionInk::Grey25 => "grey-25" / "construction-grey-25",
    ConstructionInk::NonPhotoBlue => "npb" / "construction-npb",
});

/// Key and label id of a transfer line set.
pub fn lines_key(l: TransferLines) -> (&'static str, &'static str) {
    match l {
        TransferLines::EdgesOnly => ("edges", "transfer-edges"),
        TransferLines::CentrelineOnly => ("centreline", "transfer-centreline"),
        TransferLines::Both => ("both", "transfer-both"),
    }
}

/// Every transfer line set, in menu order.
pub const LINES: [TransferLines; 3] = [TransferLines::EdgesOnly, TransferLines::CentrelineOnly, TransferLines::Both];

/// The Print dialog's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintOptions {
    /// What is printed.
    pub sheet: SheetKind,
    /// Paper preset id (`a4`) or `custom`.
    pub paper: String,
    /// Custom paper size, mm (portrait w × h).
    pub custom_mm: (f64, f64),
    /// Orientation.
    pub orientation: Orientation,
    /// Unprintable margin, mm.
    pub margin_mm: f64,
    /// Tile across pages when the design does not fit.
    pub tiling: bool,
    /// Tile overlap, mm.
    pub overlap_mm: f64,
    /// Crop marks on tiles.
    pub crop_marks: bool,
    /// Registration crosses on tiles.
    pub registration: bool,
    /// The 100 mm scale bar on every page.
    pub scale_bar: bool,
    /// Mirror for iron-on transfer.
    pub mirror: bool,
    /// The View printed (Design sheet).
    pub view: ViewChoice,
    /// Construction ink (Construction-sheet View).
    pub ink: ConstructionInk,
    /// Transfer lines.
    pub lines: TransferLines,
    /// Transfer line weight.
    pub line: LineWeight,
    /// Stop-cut ticks on a Transfer sheet.
    pub ticks: bool,
    /// The counts caption on a Design sheet.
    pub caption: bool,
    /// Dot pitch of a dot-grid sheet in mm (`None`: the Style's cell).
    pub dot_pitch_mm: Option<f64>,
}

impl Default for PrintOptions {
    fn default() -> Self {
        PrintOptions {
            sheet: SheetKind::Design,
            paper: "a4".into(),
            custom_mm: (210.0, 297.0),
            orientation: Orientation::Portrait,
            margin_mm: knotwork_fab::DEFAULT_MARGIN_MM,
            tiling: false,
            overlap_mm: 10.0,
            crop_marks: true,
            registration: true,
            scale_bar: true,
            mirror: false,
            view: ViewChoice::Finished,
            ink: ConstructionInk::Grey15,
            lines: TransferLines::EdgesOnly,
            line: LineWeight::W035,
            ticks: true,
            caption: true,
            dot_pitch_mm: None,
        }
    }
}

impl PrintOptions {
    /// The transfer-sheet preset: a Transfer sheet of ribbon
    /// edges at 0.35 mm with stop-cut ticks; mirror kept as chosen.
    pub fn transfer_preset(&self) -> PrintOptions {
        PrintOptions {
            sheet: SheetKind::Transfer,
            lines: TransferLines::EdgesOnly,
            line: LineWeight::W035,
            ticks: true,
            ..self.clone()
        }
    }
}

/// Message id of a paper preset (`paper-a4`).
pub fn paper_label_id(id: &str) -> &'static str {
    match id {
        "a5" => "paper-a5",
        "a4" => "paper-a4",
        "a3" => "paper-a3",
        "letter" => "paper-letter",
        "legal" => "paper-legal",
        "tabloid" => "paper-tabloid",
        _ => "paper-custom",
    }
}

/// Every paper id offered, then `custom`.
pub fn paper_ids() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = shipped_papers()
        .iter()
        .filter_map(|p| match &p.id {
            std::borrow::Cow::Borrowed(s) => Some(*s),
            std::borrow::Cow::Owned(_) => None,
        })
        .collect();
    v.push("custom");
    v
}

/// The paper of the options.
pub fn paper(o: &PrintOptions) -> Paper {
    let p = Paper::preset(&o.paper).unwrap_or_else(|| Paper::custom(o.custom_mm.0, o.custom_mm.1));
    p.with_orientation(o.orientation).with_margin(o.margin_mm.max(0.0))
}

/// The Print-Purpose spec. The View is drawn with `style` (Construction
/// settings come from it, the ink from the options).
pub fn print_spec(o: &PrintOptions, style: &Style, title: Option<String>) -> PrintSpec {
    let view = if o.sheet == SheetKind::Design { o.view.view(style) } else { knotwork_render::View::finished() };
    PrintSpec {
        paper: paper(o),
        tiling: TilingSpec {
            enabled: o.tiling,
            overlap_mm: o.overlap_mm.max(0.0),
            crop_marks: o.crop_marks,
            registration: o.registration,
            ..TilingSpec::default()
        },
        scale_bar: o.scale_bar,
        mirror: o.mirror,
        grey_k: match o.ink {
            ConstructionInk::Grey25 => 25,
            _ => 15,
        },
        non_photo_blue: o.ink == ConstructionInk::NonPhotoBlue,
        view,
        title,
        ..PrintSpec::default()
    }
}

/// The Transfer-sheet spec.
pub fn transfer_spec(o: &PrintOptions, style: &Style, title: Option<String>) -> TransferSheetSpec {
    TransferSheetSpec {
        print: print_spec(o, style, title),
        line_mm: o.line,
        lines: o.lines,
        stop_cut_ticks: o.ticks,
        ..TransferSheetSpec::default()
    }
}

/// The page labels in the UI language (the single-stroke font upper-cases them).
pub fn labels() -> Labels {
    Labels {
        print_at_100: t("print-at-100.pdf"),
        scale_bar: t("label-scale-bar"),
        page_map: t("print-page-map-heading"),
        ..Labels::default()
    }
}

/// The dot-grid labels in the UI language.
pub fn dot_grid_labels() -> DotGridLabels {
    DotGridLabels {
        header: tf("caption-grid", &[("cols", Arg::from("{cols}")), ("rows", Arg::from("{rows}"))]),
        name: t("dotgrid-name"),
        date: t("dotgrid-date"),
        check_bar: t("dotgrid-check-bar"),
    }
}

/// The Style's cell pitch in mm.
pub fn cell_mm(style: &Style) -> Option<f64> {
    resolve(style.cell, &UnitContext::default()).ok().filter(|v| v.is_finite() && *v > 0.0)
}

/// The dot-grid spec of a Grid Document (`None` for other Sources).
pub fn dot_grid_spec(doc: &Document, o: &PrintOptions) -> Option<DotGridSpec> {
    let g = doc.design.as_grid()?;
    let pitch = o.dot_pitch_mm.or_else(|| cell_mm(&doc.style)).unwrap_or(10.0);
    Some(DotGridSpec {
        cols: g.cols,
        rows: g.cell_rows(),
        pitch_mm: pitch,
        paper: paper(o),
        title: doc.meta.title.clone(),
        ..DotGridSpec::default()
    })
}

/// Why no preview or PDF was produced.
#[derive(Clone, Debug, PartialEq)]
pub enum PrintError {
    /// Weaving or layout failed.
    Derive(String),
    /// Dot grids need a Grid Source.
    NotGrid,
    /// Validation errors block the PDF (the report says why).
    Blocked(Box<ValidationReport>),
    /// The PDF writer or renderer failed.
    Fab(String),
}

impl fmt::Display for PrintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrintError::Derive(m) | PrintError::Fab(m) => f.write_str(m),
            PrintError::NotGrid => f.write_str("dot-grid sheets need a Grid"),
            PrintError::Blocked(r) => write!(f, "{} validation error(s)", r.summary.errors),
        }
    }
}

impl From<knotwork_fab::Error> for PrintError {
    fn from(e: knotwork_fab::Error) -> Self {
        match e {
            knotwork_fab::Error::Blocked(r) => PrintError::Blocked(r),
            e => PrintError::Fab(e.to_string()),
        }
    }
}

/// The page count and what it is made of.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintSummary {
    /// Pages in the PDF.
    pub pages: u32,
    /// Tile grid `(cols, rows)` of a tiled print.
    pub tiles: Option<(u32, u32)>,
    /// A page map precedes the tiles.
    pub page_map: bool,
    /// The design fits one page.
    pub fits_single: bool,
    /// The drawn size in mm.
    pub drawn_mm: (f64, f64),
    /// Errors in the report.
    pub errors: u32,
    /// Warnings in the report.
    pub warnings: u32,
}

/// Everything the dialog shows: the planned pages, the design paths and
/// the report.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintPrep {
    /// The pages (empty when the sheet cannot be planned).
    pub plan: PrintPlan,
    /// The design paths in Scene mm (dots of a dot-grid sheet in page mm).
    pub content: Rc<Content>,
    /// The validation report (C05 page fit, T01, S12).
    pub report: ValidationReport,
    /// The page count.
    pub summary: PrintSummary,
}

fn summary(plan: &PrintPlan, report: &ValidationReport) -> PrintSummary {
    let map = plan.pages.iter().any(|p| matches!(p.role, PageRole::PageMap));
    PrintSummary {
        pages: if plan.pages.is_empty() { report.summary.pages } else { plan.pages.len() as u32 },
        tiles: plan.tiling.as_ref().map(|t| (t.cols, t.rows)),
        page_map: map,
        fits_single: plan.fits_single,
        drawn_mm: (plan.drawn.width(), plan.drawn.height()),
        errors: report.summary.errors,
        warnings: report.summary.warnings,
    }
}

/// The Knot, the Scene for the sheet and the Style it is drawn with (the
/// editor's stable Strand colours when `slots` is given).
pub fn print_scene(
    doc: &Document,
    o: &PrintOptions,
    slots: Option<&ColourSlots>,
) -> Result<(Knot, Scene, Style), PrintError> {
    let knot = doc.design.weave().map_err(|e| PrintError::Derive(e.to_string()))?;
    let (purpose, forced_true) = match o.sheet {
        SheetKind::Transfer => (Purpose::TransferSheet, true),
        _ => (Purpose::Print, o.view.kind.forces_true()),
    };
    let style = super::scene_prep::style(&doc.style, &doc.design);
    let scene = super::scene_prep::prepare(&knot, &doc.design, &style, purpose, forced_true, LayoutOptions::default())
        .map_err(|e| PrintError::Derive(e.to_string()))?;
    let style = match slots {
        Some(s) => render_style(&style, &knot, s),
        None => style,
    };
    Ok((knot, scene, style))
}

/// The counts caption of a Design sheet, when on.
pub fn caption_lines(doc: &Document, knot: &Knot, o: &PrintOptions) -> Vec<String> {
    if o.caption && o.sheet == SheetKind::Design { counts_caption(&doc.design, knot) } else { Vec::new() }
}

/// Content settings only: changing paper, margins, tiling, caption or mirror
/// does not regenerate the Scene or its painted paths.
#[derive(Clone, Debug, PartialEq)]
enum ContentKey {
    Design(ViewChoice, ConstructionInk),
    Transfer(TransferLines, LineWeight, bool),
}

impl ContentKey {
    fn new(o: &PrintOptions) -> Option<Self> {
        match o.sheet {
            SheetKind::Design => Some(Self::Design(o.view, o.ink)),
            SheetKind::Transfer => Some(Self::Transfer(o.lines, o.line, o.ticks)),
            SheetKind::DotGrid => None,
        }
    }
}

#[derive(Clone)]
struct PreparedContent {
    key: ContentKey,
    scene: Rc<super::export::OutputScene>,
    style: Style,
    content: Rc<Content>,
    paths: String,
}

/// Paper-dependent result, with serialization already complete.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintPreview {
    /// Validated pitch for the PDF and the associated proof dimensions.
    pub cell: knotwork_geom::Quantity,
    pub grid_mm: Option<(f64, f64)>,
    pub artwork_mm: Option<(f64, f64)>,
    /// Plan, report and shared content from the same request.
    pub prep: PrintPrep,
    /// First-page image, encoded once per plan.
    pub data_uri: Option<String>,
}

/// Bounded, dialog-local cache. Layout and content survive paper-only edits.
#[derive(Clone, Default)]
pub struct PrintPreviewCache {
    scenes: super::export::OutputSceneCache,
    content: Option<Rc<PreparedContent>>,
    caption: Option<(Rc<Knot>, crate::i18n::Lang, Vec<String>)>,
}

fn scene_key(doc: &Document, o: &PrintOptions) -> super::export::OutputSceneKey {
    let transfer = o.sheet == SheetKind::Transfer;
    super::export::OutputSceneKey::new(
        doc,
        &doc.style,
        if transfer { Purpose::TransferSheet } else { Purpose::Print },
        transfer || o.view.kind.forces_true(),
    )
}

/// Plan and validate already prepared content; never lays out or renders.
fn plan_content(
    doc: &Document,
    o: &PrintOptions,
    scene: &Scene,
    style: &Style,
    content: Rc<Content>,
    caption: &[String],
) -> PrintPrep {
    let spec = print_spec(o, style, doc.meta.title.clone());
    let report = if o.sheet == SheetKind::Transfer {
        validate_transfer_content(scene, &content, &transfer_spec(o, style, doc.meta.title.clone()))
    } else {
        validate_print_content(scene, &content, &spec)
    };
    let mut plan = plan_print(content.drawn, &spec, &labels());
    add_caption(&mut plan, &spec, caption);
    let summary = summary(&plan, &report);
    PrintPrep { plan, content, report, summary }
}

impl PrintPreviewCache {
    pub async fn prepare_sized<F: Future<Output = bool>>(
        &mut self,
        mut doc: Document,
        o: &PrintOptions,
        size: super::export::JobSize,
        slots: Option<&ColourSlots>,
        mut pause: impl FnMut() -> F,
    ) -> Result<Option<Rc<PrintPreview>>, String> {
        let purpose = if o.sheet == SheetKind::Transfer { Purpose::TransferSheet } else { Purpose::Print };
        if o.sheet != SheetKind::DotGrid && !size.apply(&mut doc, purpose, None, &mut self.scenes, &mut pause).await? {
            return Ok(None);
        }
        self.prepare(&doc, o, slots, pause).await
    }

    /// Cooperative Scene/list work; paper planning consumes the same content
    /// used by validation and by the first-page image. Cancellation is silent.
    pub async fn prepare<F: Future<Output = bool>>(
        &mut self,
        doc: &Document,
        o: &PrintOptions,
        slots: Option<&ColourSlots>,
        mut pause: impl FnMut() -> F,
    ) -> Result<Option<Rc<PrintPreview>>, String> {
        let Some(key) = ContentKey::new(o) else {
            if !pause().await {
                return Ok(None);
            }
            let prep = prepare(doc, o, slots).map_err(|e| e.to_string())?;
            if !pause().await {
                return Ok(None);
            }
            let data_uri = match page_svg(&prep, 0) {
                Some(svg) => {
                    let Some(uri) = super::export::svg_data_uri_stepped(&svg, &mut pause).await else {
                        return Ok(None);
                    };
                    Some(uri)
                }
                None => None,
            };
            return Ok(Some(Rc::new(PrintPreview {
                cell: doc.style.cell,
                grid_mm: Some(prep.summary.drawn_mm),
                artwork_mm: None,
                prep,
                data_uri,
            })));
        };
        let Some(scene) = self.scenes.prepare(scene_key(doc, o), &mut pause).await? else { return Ok(None) };
        let style = slots.map_or_else(|| scene.style.clone(), |s| render_style(&scene.style, &scene.knot, s));
        let reuse =
            self.content.as_ref().is_some_and(|c| c.key == key && Rc::ptr_eq(&c.scene, &scene) && c.style == style);
        if !reuse {
            let content = match o.sheet {
                SheetKind::Design => {
                    let spec = print_spec(o, &style, None);
                    let view = knotwork_fab::print_view(&spec);
                    let options = knotwork_fab::print_list_options();
                    let Some(list) =
                        super::export::output_list(&scene.scene, &view, &style, &options, &mut pause).await?
                    else {
                        return Ok(None);
                    };
                    if !pause().await {
                        return Ok(None);
                    }
                    knotwork_fab::print_content_from_list(&scene.scene, &list, &spec)
                }
                _ => {
                    if !pause().await {
                        return Ok(None);
                    }
                    transfer_content(&scene.scene, &transfer_spec(o, &style, None))
                }
            }
            .map_err(|e| e.to_string())?;
            if !pause().await {
                return Ok(None);
            }
            let mut paths = String::new();
            for items in content.items.chunks(32) {
                if !pause().await {
                    return Ok(None);
                }
                content_items_svg(&mut paths, items);
            }
            self.content = Some(Rc::new(PreparedContent {
                key,
                scene: scene.clone(),
                style: style.clone(),
                content: Rc::new(content),
                paths,
            }));
        }
        if !pause().await {
            return Ok(None);
        }
        let cached = self.content.as_ref().expect("prepared content");
        let caption = if o.caption && o.sheet == SheetKind::Design {
            let lang = crate::i18n::lang();
            if !self.caption.as_ref().is_some_and(|(k, l, _)| Rc::ptr_eq(k, &scene.knot) && *l == lang) {
                self.caption = Some((scene.knot.clone(), lang, counts_caption(&doc.design, &scene.knot)));
            }
            self.caption.as_ref().unwrap().2.as_slice()
        } else {
            &[]
        };
        let prep = plan_content(doc, o, &scene.scene, &style, cached.content.clone(), caption);
        if !pause().await {
            return Ok(None);
        }
        let data_uri = match page_svg_with_paths(&prep, 0, &cached.paths) {
            Some(svg) => {
                let Some(uri) = super::export::svg_data_uri_stepped(&svg, &mut pause).await else { return Ok(None) };
                Some(uri)
            }
            None => None,
        };
        let b = scene.scene.bounds;
        Ok(Some(Rc::new(PrintPreview {
            cell: doc.style.cell,
            grid_mm: super::export::grid_extent_mm(doc),
            artwork_mm: Some((b.width(), b.height())),
            prep,
            data_uri,
        })))
    }
}

/// Plans the sheet for the dialog: pages, report and summary.
pub fn prepare(doc: &Document, o: &PrintOptions, slots: Option<&ColourSlots>) -> Result<PrintPrep, PrintError> {
    match o.sheet {
        SheetKind::DotGrid => {
            let spec = dot_grid_spec(doc, o).ok_or(PrintError::NotGrid)?;
            match dot_grid(&spec, &dot_grid_labels()) {
                Ok(sheet) => {
                    let page = PagePlan {
                        size_mm: sheet.size_mm,
                        role: PageRole::Single,
                        content: knotwork_geom::kurbo::Affine::IDENTITY,
                        content_scale: 1.0,
                        clip: None,
                        marks: sheet.marks.clone(),
                    };
                    let plan = PrintPlan { drawn: sheet.grid, fits_single: true, tiling: None, pages: vec![page] };
                    let mut report =
                        ValidationReport::new(Purpose::Print, "worksheet", [sheet.grid.width(), sheet.grid.height()]);
                    report.summary.pages = 1;
                    report.summary.bed_fit = true;
                    let content = Content { items: sheet.dot_items(), drawn: sheet.grid };
                    let summary = summary(&plan, &report);
                    Ok(PrintPrep { plan, content: Rc::new(content), report, summary })
                }
                Err(knotwork_fab::Error::Blocked(report)) => {
                    let plan = PrintPlan { drawn: Rect::ZERO, fits_single: false, tiling: None, pages: Vec::new() };
                    let content = Content { items: Vec::new(), drawn: Rect::ZERO };
                    let summary = summary(&plan, &report);
                    Ok(PrintPrep { plan, content: Rc::new(content), report: *report, summary })
                }
                Err(e) => Err(e.into()),
            }
        }
        SheetKind::Design => {
            let (knot, scene, style) = print_scene(doc, o, slots)?;
            let spec = print_spec(o, &style, doc.meta.title.clone());
            let content = print_content(&scene, &style, &spec)?;
            Ok(plan_content(doc, o, &scene, &style, Rc::new(content), &caption_lines(doc, &knot, o)))
        }
        SheetKind::Transfer => {
            let (_, scene, style) = print_scene(doc, o, slots)?;
            let spec = transfer_spec(o, &style, doc.meta.title.clone());
            let content = transfer_content(&scene, &spec)?;
            Ok(plan_content(doc, o, &scene, &style, Rc::new(content), &[]))
        }
    }
}

/// Builds the PDF (Print / Download PDF). Errors block unless `force`.
pub fn build_pdf(
    doc: &Document,
    o: &PrintOptions,
    slots: Option<&ColourSlots>,
    force: bool,
) -> Result<Artifact, PrintError> {
    let labels = labels();
    match o.sheet {
        SheetKind::DotGrid => {
            let spec = dot_grid_spec(doc, o).ok_or(PrintError::NotGrid)?;
            Ok(knotwork_fab::dot_grid_pdf(&spec, &dot_grid_labels())?)
        }
        SheetKind::Design => {
            let (knot, scene, style) = print_scene(doc, o, slots)?;
            let spec = PrintSpec { force, ..print_spec(o, &style, doc.meta.title.clone()) };
            let caption = caption_lines(doc, &knot, o);
            Ok(knotwork_fab::print_pdf_with_caption(&scene, &style, &spec, &labels, &caption)?)
        }
        SheetKind::Transfer => {
            let (_, scene, style) = print_scene(doc, o, slots)?;
            let mut spec = transfer_spec(o, &style, doc.meta.title.clone());
            spec.print.force = force;
            Ok(knotwork_fab::transfer_pdf(&scene, &style, &spec, &labels)?)
        }
    }
}

/// The suggested PDF filename: `{design}.pdf`, `{design}_transfer.pdf`,
/// `{design}_dots.pdf`.
pub fn pdf_filename(doc: &Document, o: &PrintOptions) -> String {
    let stem = super::export::sanitise(doc.meta.title.as_deref().unwrap_or("knot"));
    match o.sheet {
        SheetKind::Design => format!("{stem}.pdf"),
        SheetKind::Transfer => format!("{stem}_transfer.pdf"),
        SheetKind::DotGrid => format!("{stem}_dots.pdf"),
    }
}

/// Applies a C05 fix to the options. Returns true when
/// something changed.
pub fn apply_fix(o: &mut PrintOptions, a: &FixAction) -> bool {
    let before = o.clone();
    match a {
        FixAction::RotateToFit { orientation } => o.orientation = *orientation,
        FixAction::EnableTiling => o.tiling = true,
        FixAction::ChoosePaper { paper, orientation } => {
            o.paper = paper.to_string();
            o.orientation = *orientation;
        }
        _ => {}
    }
    *o != before
}

fn param_arg(key: &str, p: &Param, loc: NumLocale) -> Arg {
    match p {
        Param::Int(i) => Arg::Num(*i),
        Param::Number(v) => Arg::Str(format_num(*v, 1, loc)),
        Param::Quantity(m) => Arg::Str(format!("{} {}", format_num(m.value, 1, loc), m.unit)),
        Param::Text(s) if key == "paper" => Arg::Str(t(paper_label_id(s))),
        Param::Text(s) if key == "validity" => {
            let id = match s.as_str() {
                "non-alternating" => "validity-non-alternating",
                "open" => "validity-open",
                "non-alternating, open" => "validity-non-alternating-open",
                _ => "validity-alternating",
            };
            Arg::Str(t(id).to_lowercase())
        }
        Param::Text(s) => Arg::Str(s.clone()),
    }
}

fn render(id: &str, params: &knotwork_fab::Params, loc: NumLocale) -> String {
    let args: Vec<(&str, Arg)> = params.iter().map(|(k, v)| (k.as_ref(), param_arg(k, v, loc))).collect();
    tf(id, &args)
}

/// An issue's sentence in the UI language.
pub fn issue_text(i: &Issue, loc: NumLocale) -> String {
    render(&i.message_id, &i.params, loc)
}

/// A fix button's label.
pub fn fix_label(f: &knotwork_fab::Fix, loc: NumLocale) -> String {
    render(&f.label_id, &f.params, loc)
}

/// `✖` / `⚠` / `ℹ` of a severity.
pub const fn severity_icon(s: Severity) -> &'static str {
    match s {
        Severity::Error => "✖",
        Severity::Warning => "⚠",
        Severity::Note => "ℹ",
    }
}

/// The page-count preview lines: drawn size, then pages ("2 × 3 pages plus
/// a page map — 7 pages" or "Fits one page — 1 page").
pub fn summary_lines(s: &PrintSummary, loc: NumLocale) -> Vec<String> {
    let mut out = Vec::new();
    if s.drawn_mm.0 > 0.0 {
        let (w, h, unit) = crate::core::export::format_mm_pair(s.drawn_mm, loc);
        out.push(tf("print-drawn", &[("w", w.into()), ("h", h.into()), ("unit", unit.into())]));
    }
    let pages = crate::t!("print-pages", n = s.pages);
    let mut line = match s.tiles {
        Some((c, r)) => {
            let mut l = tf("print-tiles", &[("cols", c.into()), ("rows", r.into())]);
            if s.page_map {
                l.push(' ');
                l.push_str(&t("print-page-map"));
            }
            l
        }
        None if s.fits_single => t("print-fits"),
        None => String::new(),
    };
    if !line.is_empty() {
        line.push_str(" — ");
    }
    line.push_str(&pages);
    out.push(line);
    out
}

/// The report header (`✓ No issues` or `● 2 errors · 1 warnings`).
pub fn report_header(r: &ValidationReport) -> String {
    if r.summary.errors == 0 && r.summary.warnings == 0 {
        t("print-no-issues")
    } else {
        tf("print-summary-errors", &[("errors", r.summary.errors.into()), ("warnings", r.summary.warnings.into())])
    }
}

/// Paint attributes (the transform scales strokes with the page map's content).
fn attrs(out: &mut String, p: &knotwork_render::ResolvedPaint) {
    for (k, v) in paint_attrs(p, false) {
        let _ = write!(out, " {k}=\"{v}\"");
    }
}

/// One planned page as an SVG in page mm (white paper, the printable area
/// dashed, the design through the page's transform and clip, then the
/// marks) for the dialog's preview `<img>`.
pub fn page_svg(prep: &PrintPrep, index: usize) -> Option<String> {
    page_svg_with_paths(prep, index, &content_svg(&prep.content))
}

fn content_svg(content: &Content) -> String {
    let mut s = String::new();
    for items in content.items.chunks(32) {
        content_items_svg(&mut s, items);
    }
    s
}

fn content_items_svg(s: &mut String, items: &[knotwork_fab::DrawItem]) {
    use knotwork_geom::kurbo::Shape;
    let mut start = 0;
    while start < items.len() {
        let paint = &items[start].paint;
        // Disjoint opaque strokes have identical compositing. Keep fills,
        // transparency, patterns and dashes separate (their subpath semantics
        // can differ). Bounded batches also bound serialization slices.
        let merge = paint.fill.is_none()
            && paint.stroke.is_some_and(|c| c.3 == 255)
            && paint.opacity == 1.0
            && paint.dash.is_none()
            && paint.pattern.is_none();
        let mut end = start + 1;
        let extent = paint.stroke_width * 2.0 + 0.1;
        let mut bounds = vec![items[start].path.bounding_box().inflate(extent, extent)];
        if merge {
            while end < items.len() && end - start < 32 && items[end].paint == *paint {
                let next = items[end].path.bounding_box().inflate(extent, extent);
                if bounds.iter().any(|b| b.intersect(next).area() > 0.0) {
                    break;
                }
                bounds.push(next);
                end += 1;
            }
        }
        s.push_str("<path d=\"");
        for it in &items[start..end] {
            s.push_str(&it.path.to_svg());
        }
        s.push('"');
        attrs(s, paint);
        s.push_str("/>");
        start = end;
    }
}

fn page_svg_with_paths(prep: &PrintPrep, index: usize, paths: &str) -> Option<String> {
    let page = prep.plan.pages.get(index)?;
    let (w, h) = (page.size_mm.width, page.size_mm.height);
    let mut s = String::with_capacity(4096 + prep.content.items.len() * 256);
    let _ = write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>"
    );
    if let Some(c) = page.clip {
        let _ = write!(
            s,
            "<clipPath id=\"clip\"><rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\"/></clipPath>",
            c.x0,
            c.y0,
            c.width(),
            c.height()
        );
    }
    let [a, b, c, d, e, f] = page.content.as_coeffs();
    let _ = write!(
        s,
        "<g{}><g transform=\"matrix({a:.6} {b:.6} {c:.6} {d:.6} {e:.4} {f:.4})\">",
        if page.clip.is_some() { " clip-path=\"url(#clip)\"" } else { "" }
    );
    s.push_str(paths);
    s.push_str("</g></g>");
    for m in &page.marks {
        let _ = write!(s, "<path d=\"{}\"", m.d);
        attrs(&mut s, &m.paint);
        s.push_str("/>");
    }
    s.push_str("</svg>");
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, Design, GridSource, Pivot};
    use knotwork_fab::CheckCode;
    use knotwork_geom::Quantity;

    fn doc(cols: u32, rows: u32, cell_mm: f64) -> Document {
        let mut d = Design::grid(GridSource::new(cols, rows));
        d.set_break(Pivot::new(2, 1), Break::Horizontal).unwrap();
        let style = Style { cell: Quantity::mm(cell_mm), ..Style::default() };
        let mut doc = Document::new(d, style);
        doc.meta.title = Some("coaster".into());
        doc
    }

    fn preview(cache: &mut PrintPreviewCache, d: &Document, o: &PrintOptions) -> Rc<PrintPreview> {
        pollster::block_on(cache.prepare(d, o, None, || std::future::ready(true))).unwrap().unwrap()
    }

    #[test]
    fn compact_preview_preserves_strokes_and_excludes_sensitive_paints() {
        let prep = prepare(&doc(8, 8, 10.0), &PrintOptions::default(), None).unwrap();
        let mut original = String::new();
        for it in &prep.content.items {
            write!(original, "<path d=\"{}\"", it.path.to_svg()).unwrap();
            attrs(&mut original, &it.paint);
            original.push_str("/>");
        }
        let compact = content_svg(&prep.content);
        assert!(compact.matches("<path ").count() < original.matches("<path ").count());
        let options = knotwork_render::RasterOptions::default();
        let image = |paths: &str| {
            knotwork_render::svg_to_image(&page_svg_with_paths(&prep, 0, paths).unwrap(), &options).unwrap()
        };
        assert!(image(&compact).data == image(&original).data, "exact preview raster");
        let item = prep.content.items.iter().find(|i| i.paint.fill.is_none()).unwrap();
        for variant in 0..3 {
            let mut item = item.clone();
            match variant {
                0 => item.paint.opacity = 0.5,
                1 => item.paint.fill = Some(knotwork_geom::Rgba(0, 0, 0, 255)),
                _ => item.paint.stroke = Some(knotwork_geom::Rgba(0, 0, 0, 128)),
            }
            let mut svg = String::new();
            content_items_svg(&mut svg, &[item.clone(), item]);
            assert_eq!(svg.matches("<path ").count(), 2);
        }
    }

    #[test]
    fn paper_planning_reuses_scene_content_and_serialized_paths_but_width_gap_invalidate() {
        let mut d = doc(5, 7, 10.0);
        let mut cache = PrintPreviewCache::default();
        let mut o = PrintOptions::default();
        let original = preview(&mut cache, &d, &o);
        let content = cache.content.clone().unwrap();
        for edit in 0..7 {
            match edit {
                0 => o.paper = "a3".into(),
                1 => o.margin_mm = 23.0,
                2 => o.orientation = Orientation::Landscape,
                3 => {
                    o.tiling = true;
                    o.overlap_mm = 15.0;
                }
                4 => o.mirror = true,
                5 => o.caption = false,
                _ => {
                    o.scale_bar = false;
                    o.crop_marks = false;
                    o.registration = false;
                }
            }
            let p = preview(&mut cache, &d, &o);
            assert!(Rc::ptr_eq(&content, cache.content.as_ref().unwrap()), "paper edit {edit} regenerated content");
            assert!(Rc::ptr_eq(&original.prep.content, &p.prep.content));
            let direct = prepare(&d, &o, None).unwrap();
            assert_eq!(p.prep, direct);
            assert_eq!(p.data_uri, page_svg(&direct, 0).map(|s| super::super::export::svg_data_uri(&s)));
            let (_, scene, style) = print_scene(&d, &o, None).unwrap();
            assert_eq!(
                p.prep.report,
                knotwork_fab::validate_print(&scene, &style, &print_spec(&o, &style, d.meta.title.clone()))
            );
        }
        let old_scene = content.scene.clone();
        d.style.width = Quantity::mm(2.0);
        preview(&mut cache, &d, &o);
        let width_scene = cache.content.as_ref().unwrap().scene.clone();
        assert!(!Rc::ptr_eq(&old_scene, &width_scene));
        assert!(Rc::ptr_eq(&old_scene.knot, &width_scene.knot), "Style edits reuse topology");
        d.style.gap = Quantity::mm(1.0);
        preview(&mut cache, &d, &o);
        assert!(!Rc::ptr_eq(&width_scene, &cache.content.as_ref().unwrap().scene));
    }

    #[test]
    fn stepped_print_transfer_and_region_patterns_match_synchronous_artifacts() {
        let mut d = doc(3, 4, 10.0);
        d.style.effects.region_pattern = Some(knotwork_geom::FillPattern::default());
        let mut cache = PrintPreviewCache::default();
        for o in [
            PrintOptions::default(),
            PrintOptions { view: ViewChoice::Construction, ink: ConstructionInk::NonPhotoBlue, ..Default::default() },
            PrintOptions { sheet: SheetKind::Transfer, mirror: true, lines: TransferLines::Both, ..Default::default() },
        ] {
            let p = preview(&mut cache, &d, &o);
            assert_eq!(p.prep, prepare(&d, &o, None).unwrap());
            let scene = &cache.content.as_ref().unwrap().scene.scene;
            assert!(scene.items.iter().any(|i| i.role == knotwork_geom::Role::RegionFill));
            if o.sheet == SheetKind::Transfer {
                assert_eq!(scene.mode, knotwork_geom::GeometryMode::True);
                assert_eq!(p.prep.report.purpose, Purpose::TransferSheet);
                assert_eq!(
                    p.prep.report,
                    knotwork_fab::validate_transfer(scene, &transfer_spec(&o, &d.style, d.meta.title.clone()))
                );
            }
        }
    }

    #[test]
    fn cancelled_preview_does_not_replace_retained_content() {
        let mut cache = PrintPreviewCache::default();
        let mut d = doc(5, 7, 10.0);
        let o = PrintOptions::default();
        preview(&mut cache, &d, &o);
        let content = cache.content.clone().unwrap();
        d.style.width = Quantity::mm(1.0);
        let mut slices = 0;
        let result = pollster::block_on(cache.prepare(&d, &o, None, || {
            slices += 1;
            std::future::ready(slices < 3)
        }))
        .unwrap();
        assert!(result.is_none());
        assert!(Rc::ptr_eq(&content, cache.content.as_ref().unwrap()));
        preview(&mut cache, &d, &o);
        assert!(!Rc::ptr_eq(&content, cache.content.as_ref().unwrap()));
    }

    #[test]
    fn small_design_fits_one_page_with_caption() {
        let d = doc(5, 7, 10.0);
        let p = prepare(&d, &PrintOptions::default(), None).unwrap();
        assert!(p.report.ok(), "{:?}", p.report.issues);
        assert_eq!(p.summary.pages, 1);
        assert!(p.summary.fits_single);
        assert_eq!(summary_lines(&p.summary, NumLocale::Point).last().unwrap(), "Fits one page — 1 page");
        assert_eq!(report_header(&p.report), "✓ No issues");
        // The caption adds marks; without it there are fewer.
        let plain = prepare(&d, &PrintOptions { caption: false, ..Default::default() }, None).unwrap();
        assert!(p.plan.pages[0].marks.len() > plain.plan.pages[0].marks.len());
        let svg = page_svg(&p, 0).unwrap();
        assert!(svg.starts_with("<svg") && svg.contains("<path"));
        assert!(page_svg(&p, 1).is_none());
        let pdf = build_pdf(&d, &PrintOptions::default(), None, false).unwrap();
        assert_eq!(&pdf.bytes[..5], b"%PDF-");
        assert_eq!(pdf.pages, Some(1));
        assert_eq!(pdf_filename(&d, &PrintOptions::default()), "coaster.pdf");
    }

    #[test]
    fn oversize_design_reports_c05_and_fixes_apply() {
        let d = doc(12, 12, 22.0); // 264 mm square: larger than A4, fits A3
        let mut o = PrintOptions::default();
        let p = prepare(&d, &o, None).unwrap();
        let c05: Vec<&Issue> = p.report.with_code(CheckCode::C05).collect();
        assert_eq!(c05.len(), 1);
        assert_eq!(c05[0].severity, Severity::Error);
        let text = issue_text(c05[0], NumLocale::Comma);
        assert!(text.starts_with("The design (") && text.contains(" mm"), "{text}");
        assert!(!text.contains("{ $"), "{text}");
        assert!(matches!(build_pdf(&d, &o, None, false), Err(PrintError::Blocked(_))));
        assert!(build_pdf(&d, &o, None, true).is_ok(), "force prints anyway");
        let labels: Vec<String> = c05[0].fixes.iter().map(|f| fix_label(f, NumLocale::Point)).collect();
        assert!(labels.contains(&"Enable tiling".to_string()), "{labels:?}");
        assert!(labels.iter().any(|l| l.starts_with("Choose larger paper (")), "{labels:?}");
        // Choose larger paper fixes it on one page.
        let choose = c05[0].fixes.iter().find(|f| matches!(f.action, FixAction::ChoosePaper { .. })).unwrap();
        let mut bigger = o.clone();
        assert!(apply_fix(&mut bigger, &choose.action));
        assert_ne!(bigger.paper, "a4");
        assert!(prepare(&d, &bigger, None).unwrap().report.ok());
        // Enable tiling: no errors, several pages with a page map.
        assert!(apply_fix(&mut o, &FixAction::EnableTiling));
        assert!(!apply_fix(&mut o, &FixAction::EnableTiling), "already on");
        let t = prepare(&d, &o, None).unwrap();
        assert!(t.report.ok(), "{:?}", t.report.issues);
        let (c, r) = t.summary.tiles.unwrap();
        assert!(c * r > 1);
        assert!(t.summary.page_map);
        assert_eq!(t.summary.pages, c * r + 1);
        let lines = summary_lines(&t.summary, NumLocale::Point);
        assert_eq!(lines[1], format!("{c} × {r} pages plus a page map — {} pages", c * r + 1));
        assert!(page_svg(&t, 1).unwrap().contains("clip-path"));
        let pdf = build_pdf(&d, &o, None, false).unwrap();
        assert_eq!(pdf.pages, Some(c * r + 1));
    }

    #[test]
    fn rotate_fix_for_a_wide_design() {
        let d = doc(16, 4, 15.0); // 240 × 60 mm: fits A4 landscape
        let p = prepare(&d, &PrintOptions::default(), None).unwrap();
        let i = p.report.with_code(CheckCode::C05).next().expect("C05");
        let rot = i.fixes.iter().find(|f| matches!(f.action, FixAction::RotateToFit { .. })).expect("rotate");
        assert_eq!(fix_label(rot, NumLocale::Point), "Rotate");
        let mut o = PrintOptions::default();
        apply_fix(&mut o, &rot.action);
        assert_eq!(o.orientation, Orientation::Landscape);
        assert!(prepare(&d, &o, None).unwrap().report.ok());
    }

    #[test]
    fn transfer_fit_holds_ribbon_edges_across_line_weights_and_pdf_plans() {
        let mut cache = PrintPreviewCache::default();
        let mut document = doc(5, 7, 10.0);
        for line in [LineWeight::W025, LineWeight::W050] {
            let options = PrintOptions { line, ..PrintOptions::default().transfer_preset() };
            let proof = pollster::block_on(cache.prepare_sized(
                document.clone(),
                &options,
                super::super::export::JobSize::Artwork(100.0),
                None,
                || std::future::ready(true),
            ))
            .unwrap()
            .unwrap();
            assert!((proof.artwork_mm.unwrap().1 - 100.0).abs() < 0.001);
            document.style.cell = proof.cell;
            assert_eq!(prepare(&document, &options, None).unwrap(), proof.prep);
            let pdf = build_pdf(&document, &options, None, false).unwrap();
            assert!(pdf.bytes.starts_with(b"%PDF-"));
        }
    }

    #[test]
    fn transfer_sheet_and_mirror() {
        let d = doc(5, 7, 10.0);
        let o = PrintOptions { mirror: true, ..PrintOptions::default() }.transfer_preset();
        assert_eq!(o.sheet, SheetKind::Transfer);
        assert!(o.mirror);
        let p = prepare(&d, &o, None).unwrap();
        assert!(p.report.ok(), "{:?}", p.report.issues);
        assert!(p.report.notes.iter().any(|n| n == "fab-note-mirrored"));
        assert!(p.content.items.iter().all(|i| i.paint.fill.is_none()), "no fills on a transfer sheet");
        let pdf = build_pdf(&d, &o, None, false).unwrap();
        assert_eq!(&pdf.bytes[..5], b"%PDF-");
        assert_eq!(pdf_filename(&d, &o), "coaster_transfer.pdf");
        for l in LINES {
            let p = prepare(&d, &PrintOptions { lines: l, ..o.clone() }, None).unwrap();
            assert!(!p.content.items.is_empty(), "{l:?}");
        }
    }

    #[test]
    fn dot_grid_sheet_and_counts() {
        let d = doc(5, 7, 10.0);
        let o = PrintOptions { sheet: SheetKind::DotGrid, ..PrintOptions::default() };
        let p = prepare(&d, &o, None).unwrap();
        assert_eq!(p.content.items.len(), 6 * 8 + 5 * 7, "primary + secondary dots");
        assert_eq!(p.summary.pages, 1);
        let pdf = build_pdf(&d, &o, None, false).unwrap();
        assert_eq!(pdf.pages, Some(1));
        assert_eq!(pdf_filename(&d, &o), "coaster_dots.pdf");
        assert_eq!(dot_grid_labels().header, "{cols} × {rows} cells");
        // Too large at this pitch: C05 with the largest grid that fits.
        let big = PrintOptions { dot_pitch_mm: Some(60.0), ..o.clone() };
        let p = prepare(&d, &big, None).unwrap();
        assert!(p.plan.pages.is_empty());
        let i = &p.report.issues[0];
        assert!(issue_text(i, NumLocale::Point).starts_with("The grid does not fit at this pitch: at most "));
        assert!(build_pdf(&d, &big, None, false).is_err());
    }

    #[test]
    fn construction_sheet_inks_and_views() {
        let d = doc(5, 7, 10.0);
        for ink in ConstructionInk::ALL {
            let o = PrintOptions { view: ViewChoice::Construction, ink: *ink, ..Default::default() };
            let spec = print_spec(&o, &d.style, None);
            assert_eq!(spec.non_photo_blue, *ink == ConstructionInk::NonPhotoBlue);
            assert!(prepare(&d, &o, None).is_ok());
        }
        for v in ViewChoice::ALL {
            let o = PrintOptions { view: v, ..Default::default() };
            assert!(prepare(&d, &o, None).unwrap().report.ok(), "{v:?}");
        }
        assert_eq!(paper_ids().first(), Some(&"a5"));
        assert_eq!(paper_ids().last(), Some(&"custom"));
        let custom = PrintOptions { paper: "custom".into(), custom_mm: (100.0, 150.0), ..Default::default() };
        assert_eq!(paper(&custom).size().width, 100.0);
    }
}
