//! [`render_svg`] and [`render_png`]: Document → Knot → Scene → SVG | PNG in
//! a View (`knotwork render` for the Screen, Print and Transfer-sheet Purposes,
//! and the Stencil preview).

use knotwork_fab::{StencilSpec, default_profile, shipped_material};
use knotwork_format::Document;
use knotwork_format::embed::{EmbedError, EmbedOptions, inject_png, inject_svg, png_chunk, svg_payload};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Quantity, Scene, layout};
use knotwork_render::{RasterOptions, SvgOptions, UnderGap, View, display_list, to_png, write_svg};

use super::error::{self, Error, Result};
use super::fab::{framed_scene, material_of, parse_purpose};
use super::input::load;

/// Options of [`render_svg`] and [`render_png`].
#[derive(Clone, Debug, Default)]
pub struct RenderOptions {
    /// Embed the Document in the file so it reopens as an editable Design
    /// (default true, as `knotwork render`).
    pub embed: Option<bool>,
    /// PNG resolution (default 300).
    pub dpi: Option<f64>,
    /// The Purpose the Scene is laid out for: `screen` (default), `print` or
    /// `transfer_sheet` (True geometry).
    pub purpose: Option<String>,
    /// Skeleton View: `none` (default, whole Centrelines) or `break` (broken
    /// at the under-gaps).
    pub under_gap: Option<String>,
    /// Overrides the Style's cell pitch, mm.
    pub cell_mm: Option<f64>,
    /// Stencil preview View: the Material whose minimum Bridge flags narrow
    /// Bridges (default `pet_190`).
    pub material: Option<String>,
}

/// The View names: `finished`, `skeleton`, `construction`, `xray`,
/// `stencil` (the Stencil preview).
pub const VIEWS: &[&str] = &["finished", "skeleton", "construction", "xray", "stencil"];

enum Prepared {
    Drawing { doc: Box<Document>, scene: Box<Scene>, view: View },
    Stencil { scene: Box<Scene>, view: View },
}

fn prepare(input: &[u8], view: &str, o: &RenderOptions) -> Result<Prepared> {
    let mut doc = load(input)?.doc;
    if let Some(c) = o.cell_mm {
        if !(c.is_finite() && c > 0.0) {
            return Err(Error::usage("bad_cell", format!("cell_mm must be > 0, not {c}")));
        }
        doc.style.cell = Quantity::mm(c);
    }
    if view == "stencil" {
        return stencil_preview(&doc, o);
    }
    let purpose = match o.purpose.as_deref() {
        None => Purpose::Screen,
        Some(p) => match parse_purpose(p)? {
            p @ (Purpose::Screen | Purpose::Print | Purpose::TransferSheet) => p,
            _ => {
                return Err(Error::usage(
                    "purpose_view_conflict",
                    format!("render draws for screen, print or transfer_sheet, not {p:?}; use export"),
                ));
            }
        },
    };
    let view_value = match view {
        "finished" => View::finished(),
        "skeleton" => View::skeleton(match o.under_gap.as_deref() {
            None | Some("none") => UnderGap::None,
            Some("break") => UnderGap::Break,
            Some(other) => {
                return Err(Error::usage("bad_under_gap", format!("unknown under_gap {other:?} (none or break)")));
            }
        }),
        "construction" => View::construction_from(&doc.style.construction),
        "xray" => View::xray(),
        other => {
            return Err(Error::usage(
                "bad_view",
                format!("unknown View {other:?} (finished, skeleton, construction, xray or stencil)"),
            ));
        }
    };
    let design = load_design(&doc)?;
    let knot = design.weave().map_err(error::weave)?;
    let mode = (view == "xray" || purpose == Purpose::TransferSheet).then_some(GeometryMode::True);
    let opts = LayoutOptions { mode, ..LayoutOptions::default() };
    let scene = layout(&knot, &design, &doc.style, purpose, &opts).map_err(error::geom)?;
    let s = &doc.style;
    let scene = if matches!(s.colouring, knotwork_geom::Colouring::Region { .. }) || s.effects.region_pattern.is_some()
    {
        knotwork_geom::with_region_fills(scene)
    } else {
        scene
    };
    Ok(Prepared::Drawing { doc: Box::new(doc), scene: Box::new(scene), view: view_value })
}

fn load_design(doc: &Document) -> Result<knotwork_core::Design> {
    doc.design().cloned().map_err(|e| Error::input("unbuildable_design", e.to_string()))
}

fn stencil_preview(doc: &Document, o: &RenderOptions) -> Result<Prepared> {
    let profile = default_profile(Purpose::CutStencil);
    let material = match o.material.as_deref() {
        Some(id) => material_of(id)?,
        None => shipped_material("pet_190").cloned().ok_or_else(|| Error::internal("no_material", "pet_190"))?,
    };
    let spec = StencilSpec::default();
    let scene = framed_scene(doc, Purpose::CutStencil, Some(spec.frame_margin_mm))?;
    let g = match knotwork_fab::stencil(&scene, &spec, &material, profile) {
        Ok(g) => g,
        // The pencil offset would close a window: preview without it.
        Err(knotwork_fab::Error::InvalidGeometry(_)) => {
            let no = StencilSpec { pencil_offset_mm: Some(0.0), ..spec.clone() };
            knotwork_fab::stencil(&scene, &no, &material, profile)
                .map_err(|e| Error::internal("export_failed", e.to_string()))?
        }
        Err(e) => return Err(Error::internal("export_failed", e.to_string())),
    };
    let min = material.min_bridge_mm.as_ref().map_or(1.5, |m| m.value);
    let preview = knotwork_fab::stencil_preview_scene(&scene, &g);
    let View::StencilPreview { material, paper, highlight_islands, highlight_bridges, .. } = View::stencil_preview()
    else {
        unreachable!("stencil_preview() is a StencilPreview")
    };
    let view = View::StencilPreview { material, paper, highlight_islands, highlight_bridges, min_bridge_mm: Some(min) };
    Ok(Prepared::Stencil { scene: Box::new(preview), view })
}

fn embed_or_skip<T>(r: std::result::Result<T, EmbedError>) -> Result<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        // Too large to embed: the file is written without it (as the CLI).
        Err(EmbedError::TooLarge { .. }) => Ok(None),
        Err(e) => Err(Error::internal("embed_failed", format!("cannot embed the Document: {e}"))),
    }
}

/// Renders a Document as SVG in a View (`finished`, `skeleton`,
/// `construction`, `xray` or `stencil`). With the defaults the bytes equal
/// `knotwork render INPUT -o OUT.svg` (`embed: false`: `--no-embed`).
pub fn render_svg(input: &[u8], view: &str, o: &RenderOptions) -> Result<String> {
    let opts = SvgOptions::default();
    match prepare(input, view, o)? {
        Prepared::Drawing { doc, scene, view } => {
            let list = display_list(&scene, &view, &doc.style, &opts).map_err(error::render)?;
            let svg = write_svg(&list, &opts);
            if !o.embed.unwrap_or(true) {
                return Ok(svg);
            }
            Ok(match embed_or_skip(svg_payload(&doc, Some(&scene), &svg, &EmbedOptions::default()))? {
                Some(p) => inject_svg(&svg, &p),
                None => svg,
            })
        }
        Prepared::Stencil { scene, view } => {
            knotwork_render::to_svg(&scene, &view, &knotwork_geom::Style::default(), &opts).map_err(error::render)
        }
    }
}

/// Renders a Document as PNG in a View at `dpi` (default 300) on the Style's
/// background, with the Document embedded unless `embed: false`.
pub fn render_png(input: &[u8], view: &str, o: &RenderOptions) -> Result<Vec<u8>> {
    let dpi = o.dpi.unwrap_or(300.0);
    if !(dpi.is_finite() && dpi > 0.0 && dpi <= 2400.0) {
        return Err(Error::usage("bad_dpi", format!("dpi must be within (0, 2400], not {dpi}")));
    }
    let opts = SvgOptions::default();
    match prepare(input, view, o)? {
        Prepared::Drawing { doc, scene, view } => {
            let raster = RasterOptions { dpi, background: doc.style.background, ..RasterOptions::default() };
            let png = to_png(&scene, &view, &doc.style, &opts, &raster).map_err(error::render)?;
            if !o.embed.unwrap_or(true) {
                return Ok(png);
            }
            match embed_or_skip(png_chunk(&doc, Some(&scene), &EmbedOptions::default()))? {
                Some(chunk) => inject_png(&png, &chunk).map_err(|e| Error::internal("embed_failed", e.to_string())),
                None => Ok(png),
            }
        }
        Prepared::Stencil { scene, view } => {
            let raster = RasterOptions { dpi, ..RasterOptions::default() };
            to_png(&scene, &view, &knotwork_geom::Style::default(), &opts, &raster).map_err(error::render)
        }
    }
}
