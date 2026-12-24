//! Print and Transfer-sheet PDF emission through `krilla`.
//!
//! True scale: the page size in points is `mm × 72 / 25.4` and every page
//! draws under one user-space scale of `72 / 25.4`, so 1 user unit = 1 mm;
//! `UserUnit` is never used and nothing is ever fitted to the page. Vector
//! paths only: no text objects, no fonts, no images. Greys (`r = g = b`) are
//! written as DeviceGray so the construction sheet prints K-only.
//! Deterministic: no creation date, no XMP; krilla derives the file ID from
//! the content.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape};
use knotwork_geom::{Rgba, Scene, Style};
use knotwork_render::{FillRule, LineCap, LineJoin, ResolvedPaint};
use krilla::Document;
use krilla::color::{luma, rgb};
use krilla::geom::{Path, PathBuilder, Point as KPoint, Transform};
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Paint, Stroke, StrokeDash};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph, Tag};
use krilla::{SerializeSettings, paint};

use crate::boxwrap::{BoxPlan, band_rect, fit_rect, plan_box_wrap};
use crate::content::{Content, DrawItem, print_content, transfer_content};
use crate::font::stroke_text_face;
use crate::paper::PT_PER_MM;
use crate::plan::{PagePlan, PageRole, PrintPlan, plan_print};
use crate::report::ValidationReport;
use crate::sheet::{DotGridLabels, DotGridSpec, add_caption, dot_grid};
use crate::spec::{Labels, PrintSpec, TransferSheetSpec};
use crate::typeface::{EmbeddedFont, LIGHT_WGHT};
use crate::validate::{check_pages, check_t01};
use crate::worksheet::{
    TextRun, WorksheetLayout, WorksheetSpec, WorksheetText, page_paths, worksheet_layout, worksheet_set_layout,
};
use crate::{Artifact, Error, Format, Purpose};
use knotwork_core::Design;

/// Renders a Print PDF: one true-scale page when the
/// design fits, tiles with overlap, crop marks, registration crosses,
/// numbering and a page map when it does not and tiling is on. Returns
/// [`Error::Blocked`] with the report when validation finds errors (C05:
/// too large without tiling) unless `spec.force`.
pub fn print_pdf(scene: &Scene, style: &Style, spec: &PrintSpec, labels: &Labels) -> Result<Artifact, Error> {
    print_pdf_with_caption(scene, style, spec, labels, &[])
}

/// [`print_pdf`] with caption lines on the untiled page or the page map
/// ([`crate::add_caption`]): the counts caption of a construction sheet. An empty
/// `caption` gives exactly [`print_pdf`]'s bytes.
pub fn print_pdf_with_caption(
    scene: &Scene,
    style: &Style,
    spec: &PrintSpec,
    labels: &Labels,
    caption: &[String],
) -> Result<Artifact, Error> {
    let content = print_content(scene, style, spec)?;
    let report =
        check_pages(fit_rect(scene, content.drawn, spec), Purpose::Print, "print", spec, &scene.summary.validity);
    emit(scene, &content, report, spec, labels, caption)
}

/// Renders a Transfer-sheet PDF: ribbon edges and/or
/// broken centrelines stroked at exactly 0.25, 0.35 or 0.5 mm with butt
/// caps, stop-cut ticks, no fills (T01); pages, marks and mirror as
/// [`print_pdf`]. Edges need a True-geometry Scene
/// ([`Error::WrongGeometryMode`] otherwise). Depth annotations and the box
/// wrap come from `spec.print` (the Ribbon Width from the Scene); `style`
/// is unused.
pub fn transfer_pdf(
    scene: &Scene,
    style: &Style,
    spec: &TransferSheetSpec,
    labels: &Labels,
) -> Result<Artifact, Error> {
    let _ = style;
    let content = transfer_content(scene, spec)?;
    let mut report = check_pages(
        fit_rect(scene, content.drawn, &spec.print),
        Purpose::TransferSheet,
        "transfer",
        &spec.print,
        &scene.summary.validity,
    );
    check_t01(&mut report, &content);
    emit(scene, &content, report, &spec.print, labels, &[])
}

/// Renders a dot-grid sheet as a one-page true-scale
/// PDF ([`crate::dot_grid`]): every dot a separate filled circle; the header,
/// the Name and Date rules and the 10 mm check bar as stroked paths. Returns
/// [`Error::Blocked`] when the grid does not fit the page at its pitch.
pub fn dot_grid_pdf(spec: &DotGridSpec, labels: &DotGridLabels) -> Result<Artifact, Error> {
    let sheet = dot_grid(spec, labels)?;
    let page = PagePlan {
        size_mm: sheet.size_mm,
        role: PageRole::Single,
        content: Affine::IDENTITY,
        content_scale: 1.0,
        clip: None,
        marks: sheet.marks.clone(),
    };
    let plan = PrintPlan { drawn: sheet.grid, fits_single: true, tiling: None, pages: alloc::vec![page] };
    let header = labels.header.replace("{cols}", &spec.cols.to_string()).replace("{rows}", &spec.rows.to_string());
    let title = spec.title.clone().unwrap_or(header);
    let bytes = write_pdf(&plan, &sheet.content(), &title, spec.generator.as_deref())?;
    let mut report = ValidationReport::new(Purpose::Print, "worksheet", [sheet.grid.width(), sheet.grid.height()]);
    report.summary.pages = 1;
    report.summary.bed_fit = true;
    Ok(Artifact {
        format: Format::Pdf,
        mime: Format::Pdf.mime(),
        ext: Format::Pdf.ext(),
        bytes,
        report,
        pages: Some(1),
        notes: Vec::new(),
    })
}

fn emit(
    scene: &Scene,
    content: &Content,
    mut report: ValidationReport,
    spec: &PrintSpec,
    labels: &Labels,
    caption: &[String],
) -> Result<Artifact, Error> {
    if report.has_errors() {
        if !spec.force {
            return Err(Error::Blocked(Box::new(report)));
        }
        report.notes.push(Cow::Borrowed("fab-note-forced"));
    }
    let title = spec.title.clone().unwrap_or_else(|| labels.title.replace("{source}", &scene.summary.source_label));
    if let Some(wrap) = &spec.box_wrap {
        let plan = plan_box_wrap(band_rect(scene, content.drawn), spec, wrap, labels);
        let pages = box_pages(&plan, content)?;
        let bytes = write_raw(&pages, &title, spec.generator.as_deref())?;
        let notes = report.notes.clone();
        return Ok(Artifact {
            format: Format::Pdf,
            mime: Format::Pdf.mime(),
            ext: Format::Pdf.ext(),
            bytes,
            report,
            pages: Some(pages.len() as u32),
            notes,
        });
    }
    let mut plan = plan_print(content.drawn, spec, labels);
    add_caption(&mut plan, spec, caption);
    if plan.pages.is_empty() {
        return Err(Error::Blocked(Box::new(report)));
    }
    let bytes = write_pdf(&plan, content, &title, spec.generator.as_deref())?;
    let notes = report.notes.clone();
    Ok(Artifact {
        format: Format::Pdf,
        mime: Format::Pdf.mime(),
        ext: Format::Pdf.ext(),
        bytes,
        report,
        pages: Some(plan.pages.len() as u32),
        notes,
    })
}

fn to_krilla(path: &BezPath) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let f = |v: f64| v as f32;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => pb.move_to(f(p.x), f(p.y)),
            PathEl::LineTo(p) => pb.line_to(f(p.x), f(p.y)),
            PathEl::QuadTo(a, p) => pb.quad_to(f(a.x), f(a.y), f(p.x), f(p.y)),
            PathEl::CurveTo(a, b, p) => pb.cubic_to(f(a.x), f(a.y), f(b.x), f(b.y), f(p.x), f(p.y)),
            PathEl::ClosePath => pb.close(),
        }
    }
    pb.finish()
}

fn colour(c: Rgba) -> Paint {
    if c.0 == c.1 && c.1 == c.2 { luma::Color::new(c.0).into() } else { rgb::Color::new(c.0, c.1, c.2).into() }
}

fn opacity(paint: &ResolvedPaint, c: Rgba) -> NormalizedF32 {
    let a = paint.opacity.clamp(0.0, 1.0) * f32::from(c.3) / 255.0;
    NormalizedF32::new(a).unwrap_or(NormalizedF32::ONE)
}

fn draw(s: &mut Surface<'_>, path: &BezPath, p: &ResolvedPaint, scale: f64) {
    let Some(kp) = to_krilla(path) else { return };
    let fill = p.fill.map(|c| Fill {
        paint: colour(c),
        opacity: opacity(p, c),
        rule: match p.fill_rule {
            FillRule::NonZero => paint::FillRule::NonZero,
            FillRule::EvenOdd => paint::FillRule::EvenOdd,
        },
    });
    let stroke = p.stroke.filter(|_| p.stroke_width > 0.0).map(|c| Stroke {
        paint: colour(c),
        width: (p.stroke_width * scale) as f32,
        miter_limit: knotwork_render::MITER_LIMIT as f32,
        line_cap: match p.linecap {
            LineCap::Butt => paint::LineCap::Butt,
            LineCap::Round => paint::LineCap::Round,
        },
        line_join: match p.linejoin {
            LineJoin::Round => paint::LineJoin::Round,
            LineJoin::Miter => paint::LineJoin::Miter,
        },
        opacity: opacity(p, c),
        dash: p
            .dash
            .as_ref()
            .map(|d| StrokeDash { array: d.iter().map(|v| (v * scale) as f32).collect(), offset: 0.0 }),
    });
    if fill.is_none() && stroke.is_none() {
        return;
    }
    s.set_fill(fill);
    s.set_stroke(stroke);
    s.draw_path(&kp);
}

/// True when consecutive items with this paint can share one path: opaque
/// strokes only (a stroke of a union is the union of the strokes).
fn mergeable(p: &ResolvedPaint) -> bool {
    p.fill.is_none() && p.stroke.is_some_and(|c| c.3 == 255) && p.opacity >= 1.0
}

/// Draws items in order, merging runs of identical opaque strokes.
fn draw_items<'a>(s: &mut Surface<'_>, items: impl Iterator<Item = (BezPath, &'a ResolvedPaint)>, scale: f64) {
    let mut run: Option<(BezPath, &ResolvedPaint)> = None;
    for (path, paint) in items {
        match &mut run {
            Some((acc, p)) if mergeable(paint) && *p == paint => acc.extend(path),
            _ => {
                if let Some((acc, p)) = run.take() {
                    draw(s, &acc, p, scale);
                }
                if mergeable(paint) {
                    run = Some((path, paint));
                } else {
                    draw(s, &path, paint, scale);
                }
            }
        }
    }
    if let Some((acc, p)) = run {
        draw(s, &acc, p, scale);
    }
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1
}

/// The pages of a box wrap: every side's stretch of the design under its
/// panel clip, then the marks.
fn box_pages(plan: &BoxPlan, content: &Content) -> Result<Vec<(knotwork_geom::kurbo::Size, Vec<RawGroup>)>, Error> {
    let mut pages = Vec::with_capacity(plan.pages.len());
    for page in &plan.pages {
        let mut groups = Vec::new();
        for pl in &page.placements {
            let items = content
                .items
                .iter()
                .filter(|it| overlaps(pl.content.transform_rect_bbox(it.bbox), pl.panel))
                .map(|it| {
                    let mut path = it.path.clone();
                    path.apply_affine(pl.content);
                    (path, it.paint.clone())
                })
                .collect();
            groups.push(RawGroup { clip: Some(pl.panel.to_path(0.1)), scale: pl.scale, items });
        }
        let mut marks = Vec::with_capacity(page.marks.len());
        for m in &page.marks {
            let path = BezPath::from_svg(&m.d).map_err(|_| Error::Internal("unparsable mark path"))?;
            marks.push((path, m.paint.clone()));
        }
        groups.push(RawGroup { clip: None, scale: 1.0, items: marks });
        pages.push((page.size_mm, groups));
    }
    Ok(pages)
}

/// A group of page paths drawn under one optional clip (page mm).
pub(crate) struct RawGroup {
    /// Clip path, page mm.
    pub clip: Option<BezPath>,
    /// Stroke-width multiplier (a scaled placement).
    pub scale: f64,
    /// Paths in page mm, in draw order.
    pub items: Vec<(BezPath, ResolvedPaint)>,
}

/// Writes pages given as groups of page-mm paths (worksheets, box wraps).
pub(crate) fn write_raw(
    pages: &[(knotwork_geom::kurbo::Size, Vec<RawGroup>)],
    title: &str,
    generator: Option<&str>,
) -> Result<Vec<u8>, Error> {
    let settings = SerializeSettings {
        compress_content_streams: true,
        xmp_metadata: false,
        enable_tagging: false,
        ascii_compatible: false,
        ..SerializeSettings::default()
    };
    let mut doc = Document::new_with(settings);
    let k = PT_PER_MM as f32;
    for (size, groups) in pages {
        let (w, h) = (size.width * PT_PER_MM, size.height * PT_PER_MM);
        let ps = PageSettings::from_wh(w as f32, h as f32).ok_or(Error::Internal("page size"))?;
        let mut p = doc.start_page_with(ps);
        let mut s = p.surface();
        s.push_transform(&Transform::from_scale(k, k));
        for g in groups {
            if let Some(clip) = &g.clip {
                let cp = to_krilla(clip).ok_or(Error::Internal("clip path"))?;
                s.push_clip_path(&cp, &paint::FillRule::NonZero);
            }
            draw_items(&mut s, g.items.iter().map(|(p, paint)| (p.clone(), paint)), g.scale);
            if g.clip.is_some() {
                s.pop();
            }
        }
        s.pop();
        s.finish();
        p.finish();
    }
    let mut meta = Metadata::new().title(String::from(title));
    if let Some(g) = generator {
        meta = meta.creator(String::from(g));
    }
    doc.set_metadata(meta);
    doc.finish().map_err(|e| Error::Pdf(format!("{e:?}")))
}

fn worksheet_artifact(layout: WorksheetLayout, generator: Option<&str>) -> Result<Artifact, Error> {
    let bytes = write_worksheet(&layout, generator)?;
    Ok(Artifact {
        format: Format::Pdf,
        mime: Format::Pdf.mime(),
        ext: Format::Pdf.ext(),
        bytes,
        pages: Some(layout.pages.len() as u32),
        notes: layout.report.notes.clone(),
        report: layout.report,
    })
}

/// Writes a worksheet's pages: every path, then — in an embedded typeface
/// — every text run as PDF text, glyph by glyph from the face's
/// advances, a character the face lacks as a stroke glyph. `/Lang` carries the
/// primary language when the texts give one.
fn write_worksheet(layout: &WorksheetLayout, generator: Option<&str>) -> Result<Vec<u8>, Error> {
    let settings = SerializeSettings {
        compress_content_streams: true,
        xmp_metadata: false,
        enable_tagging: false,
        ascii_compatible: false,
        ..SerializeSettings::default()
    };
    let mut doc = Document::new_with(settings);
    let k = PT_PER_MM as f32;
    let faces = match layout.typeface.embedded() {
        Some(f) => {
            let data: krilla::Data = f.bytes().clone().into();
            let regular = Font::new(data.clone(), 0).ok_or(Error::Pdf("the embedded typeface is not a font".into()))?;
            let light = if f.metrics().has_light() {
                Font::new_variable(data, 0, &[(Tag::new(b"wght"), LIGHT_WGHT)])
            } else {
                None
            };
            Some((f, regular, light))
        }
        None => None,
    };
    for page in &layout.pages {
        let (size, items) = page_paths(page);
        let (w, h) = (size.width * PT_PER_MM, size.height * PT_PER_MM);
        let ps = PageSettings::from_wh(w as f32, h as f32).ok_or(Error::Internal("page size"))?;
        let mut p = doc.start_page_with(ps);
        let mut s = p.surface();
        s.push_transform(&Transform::from_scale(k, k));
        draw_items(&mut s, items.iter().map(|(p, paint)| (p.clone(), paint)), 1.0);
        if let Some((f, regular, light)) = &faces {
            for run in page.texts.iter().filter(|r| r.text_object) {
                draw_text_run(&mut s, run, f, regular, light.as_ref(), page.letter_em, page.word_em);
            }
        }
        s.pop();
        s.finish();
        p.finish();
    }
    let mut meta = Metadata::new().title(layout.title.clone());
    if let Some(g) = generator {
        meta = meta.creator(String::from(g));
    }
    if let Some(lang) = &layout.lang {
        meta = meta.language(lang.clone());
    }
    doc.set_metadata(meta);
    doc.finish().map_err(|e| Error::Pdf(format!("{e:?}")))
}

/// One text run as PDF text. Advances come from the face (plus the preset's
/// letter and word spacing), exactly as the layout measured them; the font
/// size is the cap height over the face's cap-height ratio, so the baseline
/// and the width are the layout's. A character without a glyph is drawn as a
/// stroke glyph at the same cap height between the text objects around it.
fn draw_text_run(
    s: &mut Surface<'_>,
    run: &TextRun,
    face: &EmbeddedFont,
    regular: &Font,
    light: Option<&Font>,
    letter_em: f64,
    word_em: f64,
) {
    let m = face.metrics();
    let em = run.height_mm / m.cap_height_em().max(1e-6);
    let (font, use_light) = match light {
        Some(l) if run.lang > 0 => (l, true),
        _ => (regular, false),
    };
    s.set_stroke(None);
    s.set_fill(Some(Fill { paint: colour(run.colour), opacity: NormalizedF32::ONE, rule: paint::FillRule::NonZero }));
    let text = run.text.as_str();
    let mut x = run.at.x;
    let mut glyphs: Vec<KrillaGlyph> = Vec::new();
    let mut group = (run.at.x, 0usize);
    let n = text.chars().count();
    for (idx, (byte, c)) in text.char_indices().enumerate() {
        let last = idx + 1 == n;
        let spacing = if last { 0.0 } else { letter_em } + if c == ' ' || c == '\u{a0}' { word_em } else { 0.0 };
        if let Some(gid) = m.glyph(c) {
            if glyphs.is_empty() {
                group = (x, byte);
            }
            let adv = m.advance_em(c, use_light) + spacing;
            let range = (byte - group.1)..(byte + c.len_utf8() - group.1);
            glyphs.push(KrillaGlyph::new(GlyphId::new(gid), adv as f32, 0.0, 0.0, 0.0, range, None));
            x += adv * em;
            continue;
        }
        // Flush the text before the fallback, then the fallback as strokes.
        if !glyphs.is_empty() {
            s.draw_glyphs(
                KPoint::from_xy(group.0 as f32, run.at.y as f32),
                &glyphs,
                font.clone(),
                &text[group.1..byte],
                em as f32,
                false,
            );
            glyphs.clear();
        }
        let path = stroke_text_face(Point::new(x, run.at.y), c.encode_utf8(&mut [0u8; 4]), run.height_mm, run.face);
        let mut w = run.face.stroke_mm(run.height_mm);
        if run.lang > 0 {
            w *= 0.75;
        }
        let paint = ResolvedPaint { linejoin: LineJoin::Round, ..ResolvedPaint::stroke(run.colour, w, LineCap::Round) };
        draw(s, &path, &paint, 1.0);
        s.set_stroke(None);
        s.set_fill(Some(Fill {
            paint: colour(run.colour),
            opacity: NormalizedF32::ONE,
            rule: paint::FillRule::NonZero,
        }));
        x += run.face.advance() / 6.0 * run.height_mm + spacing * em;
    }
    if !glyphs.is_empty() {
        s.draw_glyphs(
            KPoint::from_xy(group.0 as f32, run.at.y as f32),
            &glyphs,
            font.clone(),
            &text[group.1..],
            em as f32,
            false,
        );
    }
}

/// Renders a worksheet as a true-scale PDF: the pupil page and,
/// with `answer_key`, the answer key ([`crate::worksheet_layout`]).
/// `Purpose::Print`, Profile `worksheet`. Vector paths only; the alt text is
/// printed as a caption line (no tagged PDF). Returns [`Error::Blocked`] with
/// the `worksheet-*` issue when the grid does not fit or the input is refused.
pub fn worksheet(
    spec: &WorksheetSpec,
    design: Option<&Design>,
    texts: &[&dyn WorksheetText],
) -> Result<Artifact, Error> {
    worksheet_artifact(worksheet_layout(spec, design, texts)?, spec.generator.as_deref())
}

/// Renders a worksheet set as one PDF: every spec's pupil page,
/// then their answer keys — 3 or 6 pages for [`WorksheetSpec::set`].
pub fn worksheet_set(
    specs: &[WorksheetSpec],
    design: Option<&Design>,
    texts: &[&dyn WorksheetText],
) -> Result<Artifact, Error> {
    let generator = specs.first().and_then(|s| s.generator.clone());
    worksheet_artifact(worksheet_set_layout(specs, design, texts)?, generator.as_deref())
}

/// Writes the planned pages.
pub(crate) fn write_pdf(
    plan: &PrintPlan,
    content: &Content,
    title: &str,
    generator: Option<&str>,
) -> Result<Vec<u8>, Error> {
    let settings = SerializeSettings {
        compress_content_streams: true,
        xmp_metadata: false,
        enable_tagging: false,
        ascii_compatible: false,
        ..SerializeSettings::default()
    };
    let mut doc = Document::new_with(settings);
    let k = PT_PER_MM as f32;
    for page in &plan.pages {
        let (w, h) = (page.size_mm.width * PT_PER_MM, page.size_mm.height * PT_PER_MM);
        let ps = PageSettings::from_wh(w as f32, h as f32).ok_or(Error::Internal("page size"))?;
        let mut p = doc.start_page_with(ps);
        let mut s = p.surface();
        s.push_transform(&Transform::from_scale(k, k));
        let visible = page.clip.unwrap_or_else(|| Rect::from_origin_size((0.0, 0.0), page.size_mm));
        if let Some(clip) = page.clip {
            if let Some(cp) = to_krilla(&clip.to_path(0.1)) {
                s.push_clip_path(&cp, &paint::FillRule::NonZero);
            } else {
                return Err(Error::Internal("clip path"));
            }
        }
        let t = page.content;
        let items =
            content.items.iter().filter(|it: &&DrawItem| overlaps(t.transform_rect_bbox(it.bbox), visible)).map(|it| {
                let mut path = it.path.clone();
                path.apply_affine(t);
                (path, &it.paint)
            });
        draw_items(&mut s, items, page.content_scale);
        if page.clip.is_some() {
            s.pop();
        }
        let mut marks = Vec::with_capacity(page.marks.len());
        for m in &page.marks {
            let path = BezPath::from_svg(&m.d).map_err(|_| Error::Internal("unparsable mark path"))?;
            marks.push((path, &m.paint));
        }
        draw_items(&mut s, marks.into_iter(), 1.0);
        s.pop();
        s.finish();
        p.finish();
    }
    let mut meta = Metadata::new().title(String::from(title));
    if let Some(g) = generator {
        meta = meta.creator(String::from(g));
    }
    doc.set_metadata(meta);
    doc.finish().map_err(|e| Error::Pdf(format!("{e:?}")))
}
