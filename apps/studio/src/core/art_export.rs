//! The Export dialog's art outputs: layered PSD and
//! per-layer PNGs, mock previews (painted wall, stitched, engraved),
//! animations (GIF, APNG) and the thermal-transfer stencil. Pure: the UI
//! hands the bytes to `DocumentStore::export`.

use knotwork_format::Document;
use knotwork_geom::{LayoutOptions, Purpose};
use knotwork_render::{
    Anim, AnimationSpec, LayeredOptions, RasterOptions, RevealOrder, View, WallPreview, encode_png, frames,
};

use super::derive::{ColourSlots, render_style};
use super::export::{
    BackgroundChoice, ExportArtifact, ExportError, SizeChoice, screen_scene, sized_document, svg_options,
};

/// An art output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArtKind {
    /// Layered Photoshop document (Procreate's Gallery Import keeps the layers).
    Psd,
    /// One PNG per layer, zipped.
    LayerZip,
    /// The knot painted on a plaster wall.
    Wall,
    /// The chart worked in cross stitch (Grid Designs).
    Stitched,
    /// Carved in wood.
    EngravedWood,
    /// Cut in metal.
    EngravedMetal,
    /// Animated GIF: the knot drawn crossing by crossing.
    Gif,
    /// Animated PNG: the knot drawn strand by strand.
    Apng,
    /// Thermal-transfer stencil: 1-bit PNG at 300 dpi, mirrored.
    Thermal300,
    /// Thermal-transfer stencil at 203 dpi.
    Thermal203,
}

impl ArtKind {
    /// Every kind, in menu order.
    pub const ALL: &'static [ArtKind] = &[
        ArtKind::Psd,
        ArtKind::LayerZip,
        ArtKind::Wall,
        ArtKind::Stitched,
        ArtKind::EngravedWood,
        ArtKind::EngravedMetal,
        ArtKind::Gif,
        ArtKind::Apng,
        ArtKind::Thermal300,
        ArtKind::Thermal203,
    ];

    /// Stable key (`<select>` value).
    pub const fn key(self) -> &'static str {
        match self {
            ArtKind::Psd => "psd",
            ArtKind::LayerZip => "layers-zip",
            ArtKind::Wall => "wall",
            ArtKind::Stitched => "stitched",
            ArtKind::EngravedWood => "engraved-wood",
            ArtKind::EngravedMetal => "engraved-metal",
            ArtKind::Gif => "gif",
            ArtKind::Apng => "apng",
            ArtKind::Thermal300 => "thermal-300",
            ArtKind::Thermal203 => "thermal-203",
        }
    }

    /// Fluent id of the label.
    pub const fn label_id(self) -> &'static str {
        match self {
            ArtKind::Psd => "art-out-psd",
            ArtKind::LayerZip => "art-out-layers-zip",
            ArtKind::Wall => "art-out-wall",
            ArtKind::Stitched => "art-out-stitched",
            ArtKind::EngravedWood => "art-out-engraved-wood",
            ArtKind::EngravedMetal => "art-out-engraved-metal",
            ArtKind::Gif => "art-out-gif",
            ArtKind::Apng => "art-out-apng",
            ArtKind::Thermal300 => "art-out-thermal-300",
            ArtKind::Thermal203 => "art-out-thermal-203",
        }
    }

    /// From a key.
    pub fn from_key(k: &str) -> Option<ArtKind> {
        ArtKind::ALL.iter().copied().find(|a| a.key() == k)
    }

    /// File extension.
    pub const fn ext(self) -> &'static str {
        match self {
            ArtKind::Psd => "psd",
            ArtKind::LayerZip => "zip",
            ArtKind::Gif => "gif",
            _ => "png",
        }
    }

    /// MIME type.
    pub const fn mime(self) -> &'static str {
        match self {
            ArtKind::Psd => "image/vnd.adobe.photoshop",
            ArtKind::LayerZip => "application/zip",
            ArtKind::Gif => "image/gif",
            ArtKind::Apng => "image/apng",
            _ => "image/png",
        }
    }
}

fn render_err(e: knotwork_render::Error) -> ExportError {
    ExportError::Render(e.to_string())
}

/// Builds an art output of `doc` at `size` and `dpi` (animations at most
/// 150 dpi), with the canvas's Strand colours when `slots` is given.
pub fn art_export(
    doc: &Document,
    kind: ArtKind,
    size: SizeChoice,
    dpi: f64,
    background: BackgroundChoice,
    slots: Option<&ColourSlots>,
) -> Result<ExportArtifact, ExportError> {
    let sized = sized_document(doc, size)?;
    let mut style = super::scene_prep::style(&sized.style, &sized.design);
    match background {
        BackgroundChoice::FromStyle => {}
        BackgroundChoice::Transparent => style.background = None,
        BackgroundChoice::Colour(c) => style.background = Some(c),
    }
    let opts = svg_options();
    let done = |bytes: Vec<u8>, size_mm: (f64, f64), px: Option<(u32, u32)>| ExportArtifact {
        bytes,
        mime: kind.mime(),
        ext: kind.ext(),
        size_mm,
        px,
        embedded: false,
    };
    match kind {
        ArtKind::Psd | ArtKind::LayerZip | ArtKind::Wall | ArtKind::Gif | ArtKind::Apng => {
            let (knot, scene) = screen_scene(&sized, &style)?;
            let draw = match slots {
                Some(s) => render_style(&style, &knot, s),
                None => style.clone(),
            };
            let size_mm = (scene.bounds.width(), scene.bounds.height());
            match kind {
                ArtKind::Psd | ArtKind::LayerZip => {
                    let lo = LayeredOptions {
                        raster: RasterOptions { dpi, ..RasterOptions::default() },
                        ..LayeredOptions::default()
                    };
                    let (layers, merged) =
                        knotwork_render::layered_images(&scene, &draw, &opts, &lo).map_err(render_err)?;
                    let px = Some((merged.width, merged.height));
                    let bytes = if kind == ArtKind::Psd {
                        knotwork_render::write_psd(&layers, &merged)
                    } else {
                        super::zip::write_stored_zip(&knotwork_render::layer_pngs(&layers).map_err(render_err)?)
                    };
                    Ok(done(bytes, size_mm, px))
                }
                ArtKind::Wall => {
                    let raster = RasterOptions { dpi, background: None, ..RasterOptions::default() };
                    let paint = knotwork_render::to_image(&scene, &View::finished(), &draw, &opts, &raster)
                        .map_err(render_err)?;
                    let img = knotwork_render::wall_preview(&paint, &WallPreview::default());
                    Ok(done(encode_png(&img).map_err(render_err)?, size_mm, Some((img.width, img.height))))
                }
                _ => {
                    let (kind_a, order) = if kind == ArtKind::Gif {
                        (Anim::Reveal, RevealOrder::ByCrossing)
                    } else {
                        (Anim::Reveal, RevealOrder::ByStrand)
                    };
                    let spec = AnimationSpec { kind: kind_a, order, fps: 12, ..AnimationSpec::default() };
                    let view = View::finished();
                    let lists: Vec<_> =
                        frames(&scene, &view, &draw, &opts, &spec).collect::<Result<_, _>>().map_err(render_err)?;
                    let raster =
                        RasterOptions { dpi: dpi.min(150.0), background: draw.background, ..RasterOptions::default() };
                    let bytes = if kind == ArtKind::Gif {
                        knotwork_render::to_gif(lists.into_iter(), &opts, &raster, &spec)
                    } else {
                        knotwork_render::to_apng(lists.into_iter(), &opts, &raster, &spec)
                    }
                    .map_err(render_err)?;
                    Ok(done(bytes, size_mm, None))
                }
            }
        }
        ArtKind::Stitched => {
            let grid =
                sized.design.as_grid().ok_or_else(|| ExportError::Size("a stitched preview needs a Grid".into()))?;
            let knot = sized.design.weave().map_err(|e| ExportError::Derive(e.to_string()))?;
            let fabric = knotwork_fab::shipped_material("aida_14");
            let model = knotwork_fab::chart(grid, &knot, &knotwork_fab::ChartSpec::for_grid(grid), fabric)
                .map_err(|e| ExportError::Derive(e.to_string()))?;
            let px = ((dpi / 300.0) * 14.0).round().clamp(6.0, 64.0) as u32;
            let img = knotwork_fab::stitched_preview(
                &model,
                &knotwork_fab::StitchPreview { px_per_stitch: px, ..Default::default() },
            );
            Ok(done(
                encode_png(&img).map_err(render_err)?,
                (model.finished_mm[0], model.finished_mm[1]),
                Some((img.width, img.height)),
            ))
        }
        ArtKind::EngravedWood | ArtKind::EngravedMetal => {
            let knot = sized.design.weave().map_err(|e| ExportError::Derive(e.to_string()))?;
            let scene =
                super::scene_prep::prepare(&knot, &sized.design, &style, Purpose::Cnc, false, LayoutOptions::default())
                    .map_err(|e| ExportError::Derive(e.to_string()))?;
            let spec = knotwork_fab::HeightmapSpec { px_per_mm: dpi / 25.4, ..knotwork_fab::HeightmapSpec::default() };
            let map = knotwork_fab::heightmap(&scene, &spec).map_err(|e| ExportError::Derive(e.to_string()))?;
            let finish = if kind == ArtKind::EngravedWood {
                knotwork_fab::EngraveFinish::Wood
            } else {
                knotwork_fab::EngraveFinish::Metal
            };
            let img =
                knotwork_fab::engraved_preview(&map, &knotwork_fab::EngravePreview { finish, ..Default::default() });
            let size_mm = (f64::from(map.width_px) / map.px_per_mm, f64::from(map.height_px) / map.px_per_mm);
            Ok(done(encode_png(&img).map_err(render_err)?, size_mm, Some((img.width, img.height))))
        }
        ArtKind::Thermal300 | ArtKind::Thermal203 => {
            let knot = sized.design.weave().map_err(|e| ExportError::Derive(e.to_string()))?;
            let scene = super::scene_prep::prepare(
                &knot,
                &sized.design,
                &style,
                Purpose::TransferSheet,
                true,
                LayoutOptions::default(),
            )
            .map_err(|e| ExportError::Derive(e.to_string()))?;
            let t = knotwork_fab::ThermalSpec {
                dpi: if kind == ArtKind::Thermal203 { 203 } else { 300 },
                ..knotwork_fab::ThermalSpec::default()
            };
            let mut spec = t.transfer();
            spec.print.force = true;
            let (pngs, plan) =
                knotwork_fab::thermal_png(&scene, &spec).map_err(|e| ExportError::Render(e.to_string()))?;
            let size_mm = (plan.design_mm.width, plan.design_mm.height);
            if pngs.len() == 1 {
                let px = super::export::png_dims(&pngs[0]);
                Ok(done(pngs.into_iter().next().unwrap_or_default(), size_mm, px))
            } else {
                // Several pieces: one zip of p01.png, p02.png, …
                let files: Vec<(String, Vec<u8>)> =
                    pngs.into_iter().enumerate().map(|(k, b)| (format!("p{:02}.png", k + 1), b)).collect();
                Ok(ExportArtifact {
                    bytes: super::zip::write_stored_zip(&files),
                    mime: "application/zip",
                    ext: "zip",
                    size_mm,
                    px: None,
                    embedded: false,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Style;

    #[test]
    fn every_art_output_builds() {
        let doc = Document::new(Design::grid(GridSource::new(3, 2)), Style::default());
        for k in ArtKind::ALL {
            let a = art_export(&doc, *k, SizeChoice::AsDesigned, 72.0, BackgroundChoice::FromStyle, None)
                .unwrap_or_else(|e| panic!("{k:?}: {e}"));
            assert!(!a.bytes.is_empty(), "{k:?}");
            assert_eq!(a.ext, k.ext(), "{k:?}");
            assert_eq!(ArtKind::from_key(k.key()), Some(*k));
        }
    }
}
