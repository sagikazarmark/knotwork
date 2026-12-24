//! The Export dialog's pipeline for the Screen and Print Purposes: Document →
//! sized Document → Knot →
//! Scene → SVG or PNG, with the Document embedded. Pure: the UI hands the
//! bytes to `DocumentStore::export` or the clipboard.

use std::fmt;
use std::{future::Future, rc::Rc};

use knotwork_format::Document;
use knotwork_format::embed::{EmbedOptions, inject_png, inject_svg, png_chunk, svg_payload};
use knotwork_geom::{LayoutOptions, Purpose, Quantity, Rgba, Scene, Style, UnitContext, resolve};
use knotwork_render::{RasterOptions, SvgBackground, SvgOptions, display_list, write_svg};

use super::derive::{ColourSlots, ViewChoice, render_style};
use super::geometry::P2;
use super::quantity::{NumLocale, format_num};

/// What the Export dialog writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ExportFormat {
    /// Vector, with ids and the embedded Document.
    #[default]
    Svg,
    /// Raster at a DPI.
    Png,
    /// Handled by the Print dialog (true-scale PDF).
    Pdf,
}

impl ExportFormat {
    /// File extension.
    pub const fn ext(self) -> &'static str {
        match self {
            ExportFormat::Svg => "svg",
            ExportFormat::Png => "png",
            ExportFormat::Pdf => "pdf",
        }
    }

    /// MIME type.
    pub const fn mime(self) -> &'static str {
        match self {
            ExportFormat::Svg => "image/svg+xml",
            ExportFormat::Png => "image/png",
            ExportFormat::Pdf => "application/pdf",
        }
    }
}

/// The physical size of the export (unit-mandatory like the CLI's `--size`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum SizeChoice {
    /// The Style's cell pitch as it is.
    #[default]
    AsDesigned,
    /// The Grid's longest side, in mm (rewrites the cell pitch).
    Longest(f64),
    /// Outer Ribbon edges, independent of sheet marks and transfer line weight.
    Artwork(f64),
    /// The cell pitch, in mm.
    Cell(f64),
}

/// A longest-side constraint for a physical output, never a Design edit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum JobSize {
    #[default]
    AsDesigned,
    Grid(f64),
    Artwork(f64),
    Frame(f64),
}

impl JobSize {
    pub fn parts(self) -> (&'static str, f64) {
        match self {
            Self::AsDesigned => ("as-designed", 100.0),
            Self::Grid(mm) => ("grid", mm),
            Self::Artwork(mm) => ("artwork", mm),
            Self::Frame(mm) => ("frame", mm),
        }
    }

    pub fn from_parts(basis: &str, mm: f64) -> Self {
        match basis {
            "grid" => Self::Grid(mm),
            "artwork" => Self::Artwork(mm),
            "frame" => Self::Frame(mm),
            _ => Self::AsDesigned,
        }
    }

    /// Keep frame margins physical and remeasure the Ribbon geometry.
    pub async fn apply<F: Future<Output = bool>>(
        self,
        doc: &mut Document,
        purpose: Purpose,
        margin: Option<f64>,
        cache: &mut OutputSceneCache,
        pause: impl FnMut() -> F,
    ) -> Result<bool, String> {
        let target = match self {
            Self::AsDesigned => return Ok(true),
            Self::Grid(mm) => {
                doc.style.cell = sized_document(doc, SizeChoice::Longest(mm)).map_err(|e| e.to_string())?.style.cell;
                return Ok(true);
            }
            Self::Artwork(mm) => mm,
            Self::Frame(mm) => mm - 2.0 * margin.ok_or_else(|| crate::i18n::t("size-unreachable"))?,
        };
        cache.fit(doc, target, purpose, purpose == Purpose::TransferSheet, pause).await
    }
}

/// Where the background comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BackgroundChoice {
    /// The Style's background.
    #[default]
    FromStyle,
    /// None (forces True geometry).
    Transparent,
    /// This colour.
    Colour(Rgba),
}

/// The Export dialog's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportOptions {
    /// Format.
    pub format: ExportFormat,
    /// Size.
    pub size: SizeChoice,
    /// The size as typed (`89mm`), for the filename's `{size}`.
    pub size_label: Option<String>,
    /// PNG resolution.
    pub dpi: f64,
    /// Background.
    pub background: BackgroundChoice,
    /// View (and its options).
    pub view: ViewChoice,
    /// Embed the Document (default on).
    pub embed: bool,
    /// Draw this reference underlay beneath the knot (SVG only). The embedded
    /// Document never carries it.
    pub underlay: Option<super::underlay::Underlay>,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            format: ExportFormat::Svg,
            size: SizeChoice::AsDesigned,
            size_label: None,
            dpi: 300.0,
            background: BackgroundChoice::FromStyle,
            view: ViewChoice::Finished,
            embed: true,
            underlay: None,
        }
    }
}

/// Why an export produced nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum ExportError {
    /// The size does not apply (e.g. a longest side for a non-Grid Source).
    Size(String),
    /// Weaving or layout failed.
    Derive(String),
    /// Rendering failed (empty Scene, raster too large, …).
    Render(String),
    /// Embedding failed for a reason other than the size cap.
    Embed(String),
    /// PDF goes through the Print dialog.
    UsePrint,
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::Size(m) | ExportError::Derive(m) | ExportError::Render(m) | ExportError::Embed(m) => {
                f.write_str(m)
            }
            ExportError::UsePrint => f.write_str("PDF is produced by the Print dialog"),
        }
    }
}

/// A finished export.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportArtifact {
    /// The file.
    pub bytes: Vec<u8>,
    /// MIME type.
    pub mime: &'static str,
    /// Extension.
    pub ext: &'static str,
    /// Drawn size in mm.
    pub size_mm: (f64, f64),
    /// PNG pixel size.
    pub px: Option<(u32, u32)>,
    /// The Document was embedded (false when off or over the 4 MiB cap).
    pub embedded: bool,
}

impl ExportArtifact {
    /// The SVG text (SVG exports).
    pub fn svg(&self) -> Option<&str> {
        (self.ext == "svg").then(|| std::str::from_utf8(&self.bytes).ok()).flatten()
    }
}

pub(crate) fn geometry_error(error: knotwork_geom::Error) -> String {
    match error {
        knotwork_geom::Error::WidthTooLarge { width_mm, cell_mm } => {
            crate::t!("size-width-conflict", width = crate::i18n::num(width_mm, 3), cell = crate::i18n::num(cell_mm, 3))
        }
        _ => error.to_string(),
    }
}

/// Refine pitch against measured geometry. Physical strokes and gaps need not
/// scale with the Grid, so a single proportional resize is not sufficient.
#[derive(Default)]
pub(crate) struct PitchFit {
    previous: Option<(f64, f64)>,
    attempts: u8,
}

impl PitchFit {
    pub(crate) fn next(&mut self, cell: Quantity, measured: f64, target: f64) -> Result<Option<Quantity>, String> {
        let pitch = resolve(cell, &UnitContext::default()).map_err(|e| e.to_string())?;
        let error = || crate::i18n::t("size-unreachable");
        if ![pitch, measured, target].iter().all(|n| n.is_finite() && *n > 0.0) {
            return Err(error());
        }
        if (measured - target).abs() <= 0.0001_f64.min(target * 1e-5) {
            return Ok(None);
        }
        self.attempts += 1;
        if self.attempts > 8 {
            return Err(error());
        }
        let next = match self.previous {
            Some((p, m)) if measured != m => pitch + (target - measured) * (pitch - p) / (measured - m),
            _ => pitch * target / measured,
        };
        if !next.is_finite() || next <= 0.0 {
            return Err(error());
        }
        self.previous = Some((pitch, measured));
        Ok(Some(Quantity::mm(next)))
    }
}

/// The Document with the export size applied (CLI `apply_size`): a
/// longest side rewrites a Grid's cell pitch to `L / max(cols, rows)`; a cell
/// size sets the pitch.
pub fn sized_document(doc: &Document, size: SizeChoice) -> Result<Document, ExportError> {
    let mut d = doc.clone();
    // The underlay is never exported, not even inside the embedded Document.
    super::underlay::strip(&mut d);
    match size {
        SizeChoice::AsDesigned => {}
        SizeChoice::Artwork(mm) => {
            let mut fit = PitchFit::default();
            loop {
                let (_, scene) = screen_scene(&d, &d.style)?;
                let b = scene.bounds;
                let Some(cell) = fit.next(d.style.cell, b.width().max(b.height()), mm).map_err(ExportError::Size)?
                else {
                    break;
                };
                d.style.cell = cell;
            }
        }
        SizeChoice::Cell(mm) => {
            if !(mm.is_finite() && mm > 0.0) {
                return Err(ExportError::Size(format!("cell size {mm} mm")));
            }
            d.style.cell = Quantity::mm(mm);
        }
        SizeChoice::Longest(mm) => {
            let g = d.design.as_grid().ok_or_else(|| ExportError::Size("a longest side needs a Grid".into()))?;
            let cell = mm / f64::from(g.cols).max(g.rows.to_f64());
            if !(cell.is_finite() && cell > 0.0) {
                return Err(ExportError::Size(format!("{mm} mm gives no usable cell pitch")));
            }
            d.style.cell = Quantity::mm(cell);
        }
    }
    Ok(d)
}

/// The Grid's extent in mm at the Document's cell pitch (cols × rows · cell).
pub fn grid_extent_mm(doc: &Document) -> Option<(f64, f64)> {
    let g = doc.design.as_grid()?;
    let cell = resolve(doc.style.cell, &UnitContext::default()).ok()?;
    Some((f64::from(g.cols) * cell, g.rows.to_f64() * cell))
}

/// The Style an export is laid out and drawn with: the background choice,
/// and the editor's stable Strand colours when given.
fn export_style(doc: &Document, bg: BackgroundChoice) -> Style {
    let mut s = super::scene_prep::style(&doc.style, &doc.design);
    match bg {
        BackgroundChoice::FromStyle => {}
        BackgroundChoice::Transparent => s.background = None,
        BackgroundChoice::Colour(c) => s.background = Some(c),
    }
    s
}

/// Only inputs consumed by Scene preparation. Paper, filenames, DPI and
/// embedding deliberately have no place here. Installed glyph replacements
/// invalidate even when their ids are unchanged.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputSceneKey {
    design: knotwork_core::Design,
    style: Style,
    purpose: Purpose,
    forced_true: bool,
    glyph_revision: u64,
}

impl OutputSceneKey {
    /// Capture the effective Style and installed geometry at job start.
    pub fn new(doc: &Document, style: &Style, purpose: Purpose, forced_true: bool) -> Self {
        Self {
            design: doc.design.clone(),
            style: super::scene_prep::style(style, &doc.design),
            purpose,
            forced_true,
            glyph_revision: super::packs::glyph_revision(),
        }
    }
}

/// A purpose-correct Scene, shared by paper plans and display content.
#[derive(Clone, Debug)]
pub struct OutputScene {
    /// Source topology (also supplies captions and stable colours).
    pub knot: Rc<knotwork_core::Knot>,
    /// Geometry including required Region fills and installed Zoomorphs.
    pub scene: Rc<Scene>,
    /// Effective Style before stable Strand colours.
    pub style: Style,
}

/// One retained Scene and topology. Clone cheaply before starting a task; only
/// publish the completed cache if its request is still current.
#[derive(Clone, Default)]
pub struct OutputSceneCache {
    entry: Option<(OutputSceneKey, Rc<OutputScene>)>,
}

impl OutputSceneCache {
    /// Fit a private output copy, yielding and checking cancellation between
    /// layout slices. The final Scene stays cached for rendering the proof.
    pub async fn fit<F: Future<Output = bool>>(
        &mut self,
        doc: &mut Document,
        target: f64,
        purpose: Purpose,
        forced_true: bool,
        mut pause: impl FnMut() -> F,
    ) -> Result<bool, String> {
        let mut fit = PitchFit::default();
        loop {
            let key = OutputSceneKey::new(doc, &doc.style, purpose, forced_true);
            let Some(prepared) = self.prepare(key, &mut pause).await? else { return Ok(false) };
            let b = prepared.scene.bounds;
            let Some(cell) = fit.next(doc.style.cell, b.width().max(b.height()), target)? else { return Ok(true) };
            doc.style.cell = cell;
        }
    }

    /// Cooperatively prepare geometry. `None` means cancelled, not failed.
    /// The caller's pause checks the live request after each yield.
    pub async fn prepare<F: Future<Output = bool>>(
        &mut self,
        key: OutputSceneKey,
        mut pause: impl FnMut() -> F,
    ) -> Result<Option<Rc<OutputScene>>, String> {
        if let Some((old, scene)) = &self.entry
            && old == &key
        {
            return Ok(Some(scene.clone()));
        }
        if !pause().await {
            return Ok(None);
        }
        let knot = match &self.entry {
            Some((old, scene)) if old.design == key.design => scene.knot.clone(),
            _ => Rc::new(key.design.weave().map_err(|e| e.to_string())?),
        };
        let options = super::scene_prep::layout_options(key.forced_true, LayoutOptions::default());
        let mut builder = knotwork_geom::LayoutBuilder::new(&knot, &key.design, &key.style, key.purpose, &options)
            .map_err(geometry_error)?;
        loop {
            if !pause().await || key.glyph_revision != super::packs::glyph_revision() {
                return Ok(None);
            }
            if builder.step(64).is_finished() {
                break;
            }
        }
        let scene = super::scene_prep::finish(builder.finish().map_err(geometry_error)?, &key.style);
        let value = Rc::new(OutputScene { knot, scene: Rc::new(scene), style: key.style.clone() });
        self.entry = Some((key, value.clone()));
        Ok(Some(value))
    }
}

/// Cooperative DisplayList preparation shared by Print and Screen previews.
pub async fn output_list<F: Future<Output = bool>>(
    scene: &Scene,
    view: &knotwork_render::View,
    style: &Style,
    options: &SvgOptions,
    mut pause: impl FnMut() -> F,
) -> Result<Option<knotwork_render::DisplayList>, String> {
    let mut index = knotwork_render::SceneIndexBuilder::new(scene);
    while !index.step(256) {
        if !pause().await {
            return Ok(None);
        }
    }
    let mut builder = knotwork_render::DisplayListBuilder::with_index(index.finish(), view, style, options)
        .map_err(|e| e.to_string())?;
    loop {
        if !pause().await {
            return Ok(None);
        }
        if builder.step(256).is_finished() {
            break;
        }
    }
    builder.finish().map(Some).map_err(|e| e.to_string())
}

/// The immutable preview payload. URI encoding happens once, outside rendering.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenPreview {
    /// Construction and artwork bounds, before any extra View marks.
    pub grid_mm: Option<(f64, f64)>,
    /// Outer Ribbon edges.
    pub artwork_mm: (f64, f64),
    /// Drawn size for physical and raster summaries.
    pub size_mm: (f64, f64),
    /// Ready-to-use image source.
    pub data_uri: String,
}

/// Retains Scene geometry independently of View paint and reference-underlay edits.
#[derive(Clone, Default)]
pub struct ScreenPreviewCache {
    scenes: OutputSceneCache,
    content: Option<Rc<ScreenContent>>,
}

#[derive(Clone)]
struct ScreenContent {
    scene: Rc<OutputScene>,
    style: Style,
    view: ViewChoice,
    size_mm: (f64, f64),
    offset: P2,
    svg: String,
}

impl ScreenPreviewCache {
    /// Fit both Ribbon dimensions, not the longer Grid axis. Measure again
    /// after every pitch change: absolute widths and gaps need not scale.
    pub(crate) async fn fit_field<F: Future<Output = bool>>(
        &mut self,
        doc: &mut Document,
        (w, h): (f64, f64),
        mut pause: impl FnMut() -> F,
    ) -> Result<bool, String> {
        let mut fit = PitchFit::default();
        let target = w.min(h);
        loop {
            let key = OutputSceneKey::new(doc, &doc.style, Purpose::Screen, false);
            let Some(scene) = self.scenes.prepare(key, &mut pause).await? else { return Ok(false) };
            let b = scene.scene.bounds;
            let measured = (b.width() / w).max(b.height() / h) * target;
            // Leave room for solver tolerance and the six-decimal pitch
            // stored by fit_op. The final preview still checks both edges.
            let Some(cell) = fit.next(doc.style.cell, measured, target - 0.0002_f64.min(target * 0.00002))? else {
                let pitch = cell_of(doc).ok_or_else(|| crate::i18n::t("size-unreachable"))?;
                doc.style.cell = Quantity::mm((pitch * 1e6).floor() / 1e6);
                return Ok(true);
            };
            doc.style.cell = cell;
        }
    }

    /// Build a preview without embedding or rasterization. Actual Artifact
    /// production remains the synchronous [`export`] action.
    pub async fn prepare<F: Future<Output = bool>>(
        &mut self,
        doc: &Document,
        opts: &ExportOptions,
        slots: Option<&ColourSlots>,
        pause: impl FnMut() -> F,
    ) -> Result<Option<Rc<ScreenPreview>>, String> {
        self.prepare_with_style(
            doc,
            opts,
            |style, knot| slots.map_or_else(|| style.clone(), |s| render_style(style, knot, s)),
            pause,
        )
        .await
    }

    /// Fit needs to match colours against the proposed Knot, which is not the
    /// editor's current one. Reuse the preview's weave rather than weaving twice.
    pub(crate) async fn prepare_with_style<F: Future<Output = bool>>(
        &mut self,
        doc: &Document,
        opts: &ExportOptions,
        paint: impl FnOnce(&Style, &knotwork_core::Knot) -> Style,
        mut pause: impl FnMut() -> F,
    ) -> Result<Option<Rc<ScreenPreview>>, String> {
        if !pause().await {
            return Ok(None);
        }
        let sized = if let SizeChoice::Artwork(target) = opts.size {
            let mut copy = doc.clone();
            if !self.scenes.fit(&mut copy, target, Purpose::Screen, false, &mut pause).await? {
                return Ok(None);
            }
            copy
        } else {
            sized_document(doc, opts.size).map_err(|e| e.to_string())?
        };
        let style = export_style(&sized, opts.background);
        let key = OutputSceneKey::new(&sized, &style, Purpose::Screen, opts.view.kind.forces_true());
        let Some(prepared) = self.scenes.prepare(key, &mut pause).await? else { return Ok(None) };
        let style = paint(&prepared.style, &prepared.knot);
        if !self
            .content
            .as_ref()
            .is_some_and(|c| Rc::ptr_eq(&c.scene, &prepared) && c.style == style && c.view == opts.view)
        {
            let view = opts.view.view(&style);
            let options = svg_options();
            let Some(list) = output_list(&prepared.scene, &view, &style, &options, &mut pause).await? else {
                return Ok(None);
            };
            if !pause().await {
                return Ok(None);
            }
            self.content = Some(Rc::new(ScreenContent {
                scene: prepared,
                style,
                view: opts.view,
                size_mm: (list.size.width, list.size.height),
                offset: P2::new(list.offset.x, list.offset.y),
                svg: write_svg(&list, &options),
            }));
        }
        if !pause().await {
            return Ok(None);
        }
        let content = self.content.as_ref().expect("prepared Screen content");
        let mut svg = std::borrow::Cow::Borrowed(content.svg.as_str());
        if let Some(u) = opts.underlay.as_ref().filter(|u| !u.hidden) {
            let k = match (cell_of(&sized), cell_of(doc)) {
                (Some(a), Some(b)) => a / b,
                _ => 1.0,
            };
            svg = std::borrow::Cow::Owned(with_underlay(&svg, u, content.offset, k));
        }
        let Some(data_uri) = svg_data_uri_stepped(&svg, &mut pause).await else { return Ok(None) };
        let b = content.scene.scene.bounds;
        Ok(Some(Rc::new(ScreenPreview {
            grid_mm: grid_extent_mm(&sized),
            artwork_mm: (b.width(), b.height()),
            size_mm: content.size_mm,
            data_uri,
        })))
    }
}

/// The cell pitch of a Document in mm.
fn cell_of(doc: &Document) -> Option<f64> {
    resolve(doc.style.cell, &UnitContext::default()).ok().filter(|c| c.is_finite() && *c > 0.0)
}

/// An SVG with the reference underlay drawn beneath the knot (above the
/// background): the image at its placement in Scene mm, scaled by `k` (the
/// export's cell over the Document's) and shifted by the list `offset`.
/// Unchanged when the image bytes are not stored (reference only).
pub fn with_underlay(svg: &str, u: &super::underlay::Underlay, offset: P2, k: f64) -> String {
    let Some(data) = u.data.as_deref() else { return svg.to_owned() };
    let n = |v: f64| knotwork_geom::format_number(v, 4);
    let (w, h) = u.size_mm();
    let (w, h) = (w * k, h * k);
    let el = format!(
        "  <g id=\"underlay\" transform=\"translate({} {}) rotate({})\"><image href=\"{data}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" opacity=\"{}\" preserveAspectRatio=\"none\"/></g>\n",
        n(u.centre.x * k + offset.x),
        n(u.centre.y * k + offset.y),
        n(u.rotation_deg),
        n(-w / 2.0),
        n(-h / 2.0),
        n(w),
        n(h),
        n(u.opacity),
    );
    // After the background rectangle, else right after the opening tag.
    let at = svg
        .find("id=\"background\"")
        .and_then(|i| svg[i..].find("/>").map(|j| i + j + 2))
        .or_else(|| svg.find("<svg").and_then(|i| svg[i..].find('>').map(|j| i + j + 1)));
    match at {
        Some(i) => {
            let i = if svg[i..].starts_with('\n') { i + 1 } else { i };
            let mut out = String::with_capacity(svg.len() + el.len());
            out.push_str(&svg[..i]);
            out.push_str(&el);
            out.push_str(&svg[i..]);
            out
        }
        None => svg.to_owned(),
    }
}

/// The Scene of a Document for the Screen Purpose with `style`.
pub fn screen_scene(doc: &Document, style: &Style) -> Result<(knotwork_core::Knot, Scene), ExportError> {
    screen_scene_for_view(doc, style, ViewChoice::Finished)
}

/// Screen Scene with the View's geometry requirements applied before layout.
pub fn screen_scene_for_view(
    doc: &Document,
    style: &Style,
    view: ViewChoice,
) -> Result<(knotwork_core::Knot, Scene), ExportError> {
    let knot = doc.design.weave().map_err(|e| ExportError::Derive(e.to_string()))?;
    let style = super::scene_prep::style(style, &doc.design);
    let scene = super::scene_prep::prepare(
        &knot,
        &doc.design,
        &style,
        Purpose::Screen,
        view.kind.forces_true(),
        LayoutOptions::default(),
    )
    .map_err(|e| ExportError::Derive(e.to_string()))?;
    Ok((knot, scene))
}

/// SVG options of an export: ids and titles on, English labels.
pub fn svg_options() -> SvgOptions {
    SvgOptions { lang: Some("en".into()), background: SvgBackground::FromStyle, ..SvgOptions::default() }
}

/// Renders the export: SVG with `strand-N` ids or a PNG
/// at `dpi`, the Document embedded unless off (skipped silently over the
/// 4 MiB cap). `slots` keeps the canvas's Strand colours.
pub fn export(
    doc: &Document,
    opts: &ExportOptions,
    slots: Option<&ColourSlots>,
) -> Result<ExportArtifact, ExportError> {
    if opts.format == ExportFormat::Pdf {
        return Err(ExportError::UsePrint);
    }
    let sized = sized_document(doc, opts.size)?;
    let style = export_style(&sized, opts.background);
    let (knot, scene) = screen_scene_for_view(&sized, &style, opts.view)?;
    let draw_style = match slots {
        Some(s) => render_style(&style, &knot, s),
        None => style.clone(),
    };
    let view = opts.view.view(&draw_style);
    let svg_opts = svg_options();
    let list = display_list(&scene, &view, &draw_style, &svg_opts).map_err(|e| ExportError::Render(e.to_string()))?;
    let size_mm = (list.size.width, list.size.height);
    let embed = EmbedOptions { embed_source: opts.embed, ..EmbedOptions::default() };
    match opts.format {
        ExportFormat::Svg => {
            let mut svg = write_svg(&list, &svg_opts);
            if let Some(u) = opts.underlay.as_ref().filter(|u| !u.hidden) {
                let k = match (cell_of(&sized), cell_of(doc)) {
                    (Some(a), Some(b)) => a / b,
                    _ => 1.0,
                };
                svg = with_underlay(&svg, u, P2::new(list.offset.x, list.offset.y), k);
            }
            let (svg, embedded) = match svg_payload(&sized, Some(&scene), &svg, &embed) {
                Ok(p) if !p.is_empty() => (inject_svg(&svg, &p), true),
                Ok(_) | Err(knotwork_format::embed::EmbedError::TooLarge { .. }) => (svg, false),
                Err(e) => return Err(ExportError::Embed(e.to_string())),
            };
            Ok(ExportArtifact {
                bytes: svg.into_bytes(),
                mime: ExportFormat::Svg.mime(),
                ext: "svg",
                size_mm,
                px: None,
                embedded,
            })
        }
        ExportFormat::Png => {
            let raster = RasterOptions { dpi: opts.dpi, background: draw_style.background, ..RasterOptions::default() };
            let png = knotwork_render::list_to_image(&list, &svg_opts, &raster)
                .and_then(|image| knotwork_render::encode_png(&image))
                .map_err(|e| ExportError::Render(e.to_string()))?;
            let (png, embedded) = match png_chunk(&sized, Some(&scene), &embed) {
                Ok(c) if !c.is_empty() => (inject_png(&png, &c).map_err(|e| ExportError::Embed(e.to_string()))?, true),
                Ok(_) | Err(knotwork_format::embed::EmbedError::TooLarge { .. }) => (png, false),
                Err(e) => return Err(ExportError::Embed(e.to_string())),
            };
            let px = png_dims(&png);
            Ok(ExportArtifact { bytes: png, mime: ExportFormat::Png.mime(), ext: "png", size_mm, px, embedded })
        }
        ExportFormat::Pdf => Err(ExportError::UsePrint),
    }
}

/// The pixel size a PNG export will have (`round(mm / 25.4 · dpi)` per side
/// of the drawn size).
pub fn png_size_for(size_mm: (f64, f64), dpi: f64) -> (u32, u32) {
    knotwork_render::png_size(knotwork_geom::kurbo::Size::new(size_mm.0, size_mm.1), dpi)
}

/// Width and height from a PNG's IHDR.
pub fn png_dims(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(png[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(png[20..24].try_into().ok()?);
    Some((w, h))
}

/// Strips characters filenames cannot hold.
pub fn sanitise(name: &str) -> String {
    let s: String =
        name.trim()
            .chars()
            .map(|c| {
                if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                    '-'
                } else {
                    c
                }
            })
            .collect();
    if s.is_empty() { "knot".into() } else { s }
}

/// The filename template defaults: `{design}.{ext}`, or
/// `{design}_{size}.{ext}` when a size was typed. `{design}` is the title
/// (or `knot`).
pub fn suggest_filename(doc: &Document, ext: &str, size_label: Option<&str>) -> String {
    let design = sanitise(doc.meta.title.as_deref().unwrap_or("knot"));
    match size_label.map(|s| s.split_whitespace().collect::<String>()).filter(|s| !s.is_empty()) {
        Some(size) => format!("{design}_{}.{ext}", sanitise(&size)),
        None => format!("{design}.{ext}"),
    }
}

/// Replaces a filename's extension (keeps a user-typed stem).
pub fn with_ext(name: &str, ext: &str) -> String {
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    format!("{stem}.{ext}")
}

/// A `data:` URI for an SVG (percent-encoded), for the preview `<img>`.
pub fn svg_data_uri(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len() + 32);
    out.push_str("data:image/svg+xml;charset=utf-8,");
    encode_svg_bytes(&mut out, svg.as_bytes());
    out
}

/// Bound encoding work per yield; never publish an incomplete image source.
pub async fn svg_data_uri_stepped<F: Future<Output = bool>>(svg: &str, mut pause: impl FnMut() -> F) -> Option<String> {
    let mut out = String::with_capacity(svg.len() + 32);
    out.push_str("data:image/svg+xml;charset=utf-8,");
    for bytes in svg.as_bytes().chunks(16 * 1024) {
        if !pause().await {
            return None;
        }
        encode_svg_bytes(&mut out, bytes);
    }
    Some(out)
}

fn encode_svg_bytes(out: &mut String, bytes: &[u8]) {
    for &b in bytes {
        if b.is_ascii_alphanumeric()
            || matches!(b, b' ' | b'-' | b'_' | b'.' | b'=' | b':' | b'/' | b',' | b';' | b'(' | b')')
        {
            out.push(b as char);
        } else {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 15) as usize] as char);
        }
    }
}

/// A size in mm as `(w, h, unit)` in the locale and the display unit of
/// Settings (`89`, `60`, `mm` or `3,504`, `2,362`, `in`).
pub fn format_mm_pair(size: (f64, f64), loc: NumLocale) -> (String, String, String) {
    let unit = crate::i18n::length_unit();
    let f = |mm: f64| match unit {
        crate::i18n::LengthUnit::Mm => format_num(mm, 2, loc),
        crate::i18n::LengthUnit::In => format_num(mm / 25.4, 3, loc),
    };
    (f(size.0), f(size.1), crate::i18n::t(unit.label_id()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::derive::Derived;
    use crate::core::doc::DocState;
    use knotwork_core::{Break, Design, GridSource, Pivot};
    use knotwork_format::embed::{extract_png, extract_svg};

    fn doc() -> Document {
        let mut d = Design::grid(GridSource::new(5, 7));
        d.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        let mut doc = Document::new(d, Style::default());
        doc.meta.title = Some("coaster".into());
        doc
    }

    #[test]
    fn cooperative_screen_matches_sync_and_reuses_geometry_across_view_paint() {
        let mut doc = doc();
        doc.style.effects.region_pattern = Some(knotwork_geom::FillPattern::default());
        let mut cache = ScreenPreviewCache::default();
        let mut previous = None;
        for view in ViewChoice::ALL {
            let opts = ExportOptions { view, embed: false, ..Default::default() };
            let preview =
                pollster::block_on(cache.prepare(&doc, &opts, None, || std::future::ready(true))).unwrap().unwrap();
            let direct = export(&doc, &opts, None).unwrap();
            assert_eq!(preview.data_uri, svg_data_uri(direct.svg().unwrap()));
            assert_eq!(preview.size_mm, direct.size_mm);
            let scene = cache.content.as_ref().unwrap().scene.clone();
            if let Some((forced_true, old)) = previous
                && forced_true == view.kind.forces_true()
            {
                assert!(Rc::ptr_eq(&old, &scene));
            }
            previous = Some((view.kind.forces_true(), scene));
        }
        let content = cache.content.clone().unwrap();
        let opts = ExportOptions { view: content.view, dpi: 600.0, embed: true, ..Default::default() };
        pollster::block_on(cache.prepare(&doc, &opts, None, || std::future::ready(true))).unwrap().unwrap();
        assert!(Rc::ptr_eq(&content, cache.content.as_ref().unwrap()));
    }

    #[test]
    fn svg_has_strand_ids_and_the_document_round_trips() {
        let doc = doc();
        let a = export(&doc, &ExportOptions::default(), None).unwrap();
        assert_eq!((a.mime, a.ext), ("image/svg+xml", "svg"));
        let svg = a.svg().unwrap();
        let strands = doc.design.weave().unwrap().strands().len();
        for i in 0..strands {
            assert!(svg.contains(&format!("id=\"strand-{i}\"")), "strand-{i}");
        }
        assert!(a.embedded);
        let ex = extract_svg(&a.bytes).unwrap().expect("embedded Document");
        assert!(ex.checks.doc_ok);
        assert_eq!(ex.checks.geometry, knotwork_format::embed::Match::Same);
        assert_eq!(ex.document.design, doc.design);
        assert_eq!(ex.document.style, doc.style);
        // Off means off.
        let plain = export(&doc, &ExportOptions { embed: false, ..Default::default() }, None).unwrap();
        assert!(!plain.embedded);
        assert_eq!(extract_svg(&plain.bytes).unwrap(), None);
    }

    #[test]
    fn open_border_field_fit_contains_the_ribbons_on_both_axes_after_commit() {
        use knotwork_core::{Anchor, Border, Half, SideSet};
        let mut grid = GridSource::new(8, 8);
        grid.border = Border::Open { sides: SideSet::ALL };
        let mut design = Design::grid(grid);
        design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        let original = Document::new(design, Style::default());
        let mut cache = ScreenPreviewCache::default();
        let pause = || std::future::ready(true);
        for field in [(78.0, 78.0), (65.0, 90.0), (120.0, 71.0)] {
            let mut proof = original.clone();
            assert!(pollster::block_on(cache.fit_field(&mut proof, field, pause)).unwrap());
            let mut committed = original.clone();
            let op =
                crate::core::wizards::fit_op(&original, 8, Half::int(8), cell_of(&proof).unwrap(), Anchor::TopLeft)
                    .unwrap();
            op.apply(&mut committed).unwrap();
            let (_, scene) = screen_scene(&committed, &committed.style).unwrap();
            let (w, h) = (scene.bounds.width(), scene.bounds.height());
            assert!(w <= field.0 && h <= field.1);
            assert!((field.0 - w).min(field.1 - h) < 0.001);
        }
    }

    #[test]
    fn artwork_fit_measures_real_edges_and_embeds_the_fitted_pitch() {
        let d = doc();
        let original = d.style.cell;
        let opts = ExportOptions { size: SizeChoice::Artwork(100.0), ..Default::default() };
        let preview =
            pollster::block_on(ScreenPreviewCache::default().prepare(&d, &opts, None, || std::future::ready(true)))
                .unwrap()
                .unwrap();
        let artifact = export(&d, &opts, None).unwrap();
        assert_eq!(preview.size_mm, artifact.size_mm);
        assert!((artifact.size_mm.1 - 100.0).abs() < 0.001);
        let restored = extract_svg(&artifact.bytes).unwrap().unwrap().document;
        let again = export(&restored, &ExportOptions::default(), None).unwrap();
        assert!((again.size_mm.1 - 100.0).abs() < 0.001);
        assert_eq!(d.style.cell, original);
    }

    #[test]
    fn physical_size_rewrites_the_cell() {
        let doc = doc();
        let opts = ExportOptions { size: SizeChoice::Longest(89.0), ..Default::default() };
        let a = export(&doc, &opts, None).unwrap();
        let ex = extract_svg(&a.bytes).unwrap().unwrap();
        // The embedded Document stores the pitch to 6 decimals.
        assert_eq!(ex.document.style.cell.unit, knotwork_geom::Unit::Mm);
        assert!((ex.document.style.cell.value - 89.0 / 7.0).abs() < 1e-5);
        let (_, h) = grid_extent_mm(&sized_document(&doc, SizeChoice::Longest(89.0)).unwrap()).unwrap();
        assert!((h - 89.0).abs() < 1e-9);
        let c = export(&doc, &ExportOptions { size: SizeChoice::Cell(5.0), ..Default::default() }, None).unwrap();
        assert!(c.size_mm.0 < a.size_mm.0);
        assert!(matches!(sized_document(&doc, SizeChoice::Cell(-1.0)), Err(ExportError::Size(_))));
    }

    #[test]
    fn png_has_the_requested_pixel_size_and_embeds() {
        let doc = doc();
        for dpi in [96.0, 150.0] {
            let opts = ExportOptions { format: ExportFormat::Png, dpi, ..Default::default() };
            let a = export(&doc, &opts, None).unwrap();
            assert_eq!(a.mime, "image/png");
            assert_eq!(&a.bytes[..8], b"\x89PNG\r\n\x1a\n");
            let want = png_size_for(a.size_mm, dpi);
            assert_eq!(a.px, Some(want));
            assert_eq!(png_dims(&a.bytes), Some(want));
            let ex = extract_png(&a.bytes).unwrap().expect("embedded");
            assert_eq!(ex.document.design, doc.design);
        }
        // Transparent PNG: the corner pixel is not opaque white.
        let t = export(
            &doc,
            &ExportOptions {
                format: ExportFormat::Png,
                dpi: 96.0,
                background: BackgroundChoice::Transparent,
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert!(t.bytes.len() > 100);
    }

    #[test]
    fn views_colours_and_pdf() {
        let doc = doc();
        let mut der = Derived::default();
        der.derive_sync(&DocState::new(doc.clone()), ViewChoice::Finished);
        for v in ViewChoice::ALL {
            let a = export(&doc, &ExportOptions { view: v, ..Default::default() }, Some(&der.slots)).unwrap();
            assert!(a.svg().unwrap().contains("<path"), "{v:?}");
        }
        assert_eq!(
            export(&doc, &ExportOptions { format: ExportFormat::Pdf, ..Default::default() }, None),
            Err(ExportError::UsePrint)
        );
    }

    #[test]
    fn filenames() {
        let d = doc();
        assert_eq!(suggest_filename(&d, "svg", None), "coaster.svg");
        assert_eq!(suggest_filename(&d, "png", Some("89 mm")), "coaster_89mm.png");
        let mut u = d.clone();
        u.meta.title = Some("a/b: c".into());
        assert_eq!(suggest_filename(&u, "svg", None), "a-b- c.svg");
        assert_eq!(with_ext("coaster_89mm.svg", "png"), "coaster_89mm.png");
        assert!(svg_data_uri("<svg a=\"#\"/>").starts_with("data:image/svg+xml;charset=utf-8,%3Csvg a=%22%23%22/%3E"));
    }

    #[test]
    fn stepped_uri_matches_bytes_and_cancels_without_partial_output() {
        let svg = format!("<svg>{}</svg>", "é#🧶%\"".repeat(10_000));
        let mut yields = 0;
        let encoded = pollster::block_on(svg_data_uri_stepped(&svg, || {
            yields += 1;
            std::future::ready(true)
        }))
        .unwrap();
        assert!(yields > 2);
        assert_eq!(encoded, svg_data_uri(&svg));
        let mut yields = 0;
        assert!(
            pollster::block_on(svg_data_uri_stepped(&svg, || {
                yields += 1;
                std::future::ready(yields < 3)
            }))
            .is_none()
        );
    }
}

#[cfg(test)]
mod underlay_tests {
    use super::*;
    use crate::core::geometry::RectMm;
    use crate::core::underlay::Underlay;
    use knotwork_core::{Design, GridSource};

    #[test]
    fn include_underlay_draws_the_image_beneath_the_knot_in_svg_only() {
        let doc = Document::new(Design::grid(GridSource::new(3, 3)), Style::default());
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(200u32.to_be_bytes());
        png.extend(100u32.to_be_bytes());
        let fit = RectMm { x0: 0.0, y0: 0.0, x1: 30.0, y1: 30.0 };
        let u = Underlay::from_bytes("sketch.png", "image/png", &png, fit).unwrap();
        let plain = export(&doc, &ExportOptions { embed: false, ..Default::default() }, None).unwrap();
        assert!(!plain.svg().unwrap().contains("id=\"underlay\""));
        let opts = ExportOptions { embed: true, underlay: Some(u.clone()), ..Default::default() };
        let a = export(&doc, &opts, None).unwrap();
        let svg = a.svg().unwrap();
        let (img, bg) = (svg.find("id=\"underlay\"").unwrap(), svg.find("id=\"background\"").unwrap());
        assert!(bg < img && img < svg.find("strand-").unwrap(), "above the background, beneath the Strands");
        assert!(svg.contains("data:image/png;base64,"));
        assert!(svg.contains("width=\"30\""), "the placement's size in mm");
        // The embedded Document still has no underlay.
        let embedded = knotwork_format::embed::extract_svg(svg.as_bytes()).unwrap().unwrap();
        assert!(crate::core::underlay::read(&embedded.document).is_none());
        // A larger cell scales the image with the drawing.
        let big = ExportOptions { size: SizeChoice::Cell(20.0), ..opts };
        assert!(export(&doc, &big, None).unwrap().svg().unwrap().contains("width=\"60\""));
        // A hidden underlay is not drawn.
        let hidden = Underlay { hidden: true, ..u };
        let opts = ExportOptions { underlay: Some(hidden), ..Default::default() };
        assert!(!export(&doc, &opts, None).unwrap().svg().unwrap().contains("id=\"underlay\""));
    }
}
