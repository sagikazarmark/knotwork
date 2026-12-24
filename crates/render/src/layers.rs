//! Layered raster export: the Finished
//! drawing in True mode split into named full-canvas layers — background,
//! regions, outline (kerbs, separators, glyph edges), one fill layer per
//! strand colour, shading (effects), marks — plus a hidden
//! `stencil-line` layer (ribbon edges in black at a line weight in mm) and a
//! hidden `guides` layer (the Construction sheet's dots and Break bars).
//! Every layer is the same size so Procreate's Gallery Import and image
//! editors keep them aligned; [`write_psd`](crate::write_psd) packs them.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::kurbo::Shape;
use knotwork_geom::{GeometryMode, Layer, Rgba, Role, Scene, Style};

use crate::psd::{LayerImage, composite};
use crate::types::{
    DisplayItem, DisplayList, DrawMode, LineCap, RasterOptions, ResolvedPaint, RgbaImage, SvgBackground, SvgOptions,
    View,
};
use crate::{Error, display_list, list_to_image};

/// Options of [`layered_images`].
#[derive(Clone, Debug, PartialEq)]
pub struct LayeredOptions {
    /// Resolution and the largest side; `background` is ignored (the
    /// background is its own layer, from the Style or `svg.background`).
    pub raster: RasterOptions,
    /// Line weight of the hidden `stencil-line` layer, mm; `None` leaves it out.
    pub stencil_line_mm: Option<f64>,
    /// Add the hidden `guides` layer (Construction dots and Break bars) when
    /// the Scene has construction data.
    pub guides: bool,
}

impl Default for LayeredOptions {
    fn default() -> Self {
        LayeredOptions { raster: RasterOptions::default(), stencil_line_mm: Some(0.35), guides: true }
    }
}

/// The pass group an item is drawn in (`pass-body`, `pass-kerb-1`, …).
fn pass_of<'a>(list: &'a DisplayList, item: &DisplayItem, by_id: &BTreeMap<&str, usize>) -> Option<&'a str> {
    let mut g = item.group.as_deref().and_then(|id| by_id.get(id).copied());
    while let Some(i) = g {
        let grp = &list.groups[i];
        if grp.id.starts_with("pass-") {
            return Some(grp.id.as_str());
        }
        g = grp.parent;
    }
    None
}

/// The layer name of a Finished (True) item.
fn layer_name(list: &DisplayList, item: &DisplayItem, by_id: &BTreeMap<&str, usize>) -> String {
    match item.layer {
        Layer::Regions => return "regions".to_string(),
        Layer::Strands => {}
        Layer::Marks => return "marks".to_string(),
        l => return crate::layer_key(l).to_string(),
    }
    let pass = pass_of(list, item, by_id).unwrap_or("");
    if pass.starts_with("pass-kerb") || pass.starts_with("pass-separator") || item.role == Role::GlyphEdge {
        return "outline".to_string();
    }
    if pass.contains("shade") || item.paint.pattern.is_some() {
        return "shading".to_string();
    }
    let c = item.paint.fill.or(item.paint.stroke).unwrap_or(Rgba::BLACK);
    format!("fill {}", c.hex_rgb())
}

/// `list` with only `keep` items, no background.
fn subset(list: &DisplayList, keep: &[usize]) -> DisplayList {
    let mut l = list.clone();
    l.items = keep.iter().map(|&i| list.items[i].clone()).collect();
    l.background = None;
    l.background_rect = false;
    l
}

/// Splits the Finished drawing into named layers (bottom first) and their
/// composite. The drawing is True mode (Painted halos cannot be layered);
/// each layer is rendered on its own over transparency at `lo.raster.dpi`.
pub fn layered_images(
    scene: &Scene,
    style: &Style,
    opts: &SvgOptions,
    lo: &LayeredOptions,
) -> Result<(Vec<LayerImage>, RgbaImage), Error> {
    let bg = opts.background.resolve(style);
    let o = SvgOptions { background: SvgBackground::Transparent, ..opts.clone() };
    let view = View::Finished { mode: DrawMode::True };
    let list = display_list(scene, &view, style, &o)?;
    let raster = RasterOptions { background: None, ..lo.raster };
    let (w, h) = crate::png_size(list.size, raster.dpi);
    let by_id: BTreeMap<&str, usize> = list.groups.iter().enumerate().map(|(i, g)| (g.id.as_str(), i)).collect();
    // Layer names in first-draw order (fills grouped per colour, in the
    // order their colours first appear).
    let mut order: Vec<String> = Vec::new();
    let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, it) in list.items.iter().enumerate() {
        let name = layer_name(&list, it, &by_id);
        if !members.contains_key(&name) {
            order.push(name.clone());
        }
        members.entry(name).or_default().push(i);
    }
    let mut layers = Vec::new();
    if let Some(c) = bg {
        layers.push(LayerImage {
            name: "background".to_string(),
            image: RgbaImage::new(w, h, c, raster.dpi),
            visible: true,
        });
    }
    for name in order {
        let keep = &members[&name];
        let image = list_to_image(&subset(&list, keep), &o, &raster)?;
        layers.push(LayerImage { name, image, visible: true });
    }
    if let Some(lw) = lo.stencil_line_mm.filter(|v| v.is_finite() && *v > 0.0)
        && let Some(img) = stencil_lines(scene, &o, &list, lw, &raster)?
    {
        layers.push(LayerImage { name: "stencil-line".to_string(), image: img, visible: false });
    }
    if lo.guides && scene.construction.is_some() {
        let mut cv = View::construction_from(&style.construction);
        if let View::Construction { bands, .. } = &mut cv {
            *bands = false;
        }
        let cl = display_list(scene, &cv, style, &o)?;
        // The construction list has its own extent: move its items onto the canvas.
        let shift = list.offset - cl.offset;
        let mut g = subset(&list, &[]);
        for it in cl.items.iter().filter(|it| it.layer == Layer::Construction) {
            let Ok(mut p) = knotwork_geom::kurbo::BezPath::from_svg(&it.d) else { continue };
            p.apply_affine(knotwork_geom::kurbo::Affine::translate(shift));
            let mut d = String::new();
            knotwork_geom::write_path_data(&mut d, &p, knotwork_geom::kurbo::Vec2::ZERO, 3);
            g.items.push(DisplayItem {
                path: crate::DisplayPath::from(d).into(),
                bbox: it.bbox + shift,
                group: None,
                id: None,
                hit: None,
                ..it.clone()
            });
        }
        if !g.items.is_empty() {
            let image = list_to_image(&g, &o, &raster)?;
            layers.push(LayerImage { name: "guides".to_string(), image, visible: false });
        }
    }
    let merged = composite(&layers, w, h, raster.dpi);
    Ok((layers, merged))
}

/// The ribbon edges (True Scenes) or broken centrelines (Painted Scenes)
/// in black at `lw` mm, on the list's canvas.
fn stencil_lines(
    scene: &Scene,
    o: &SvgOptions,
    list: &DisplayList,
    lw: f64,
    raster: &RasterOptions,
) -> Result<Option<RgbaImage>, Error> {
    let edges = scene.mode == GeometryMode::True;
    let mut l = subset(list, &[]);
    let paint = ResolvedPaint::stroke(Rgba::BLACK, lw, LineCap::Butt);
    for it in &scene.items {
        let want = if edges {
            matches!(it.role, Role::RibbonEdge | Role::GlyphEdge)
        } else {
            matches!(it.role, Role::OverSegment | Role::UnderPiece)
        };
        if !want {
            continue;
        }
        let mut d = String::new();
        knotwork_geom::write_path_data(&mut d, &it.path, list.offset, 3);
        let bbox = (it.path.bounding_box() + list.offset).inflate(lw, lw);
        l.items.push(DisplayItem {
            id: None,
            role: it.role,
            layer: Layer::Strands,
            z: 0,
            group: None,
            path: crate::DisplayPath::from(d).into(),
            bbox,
            paint: paint.clone(),
            hit: None,
        });
    }
    if l.items.is_empty() {
        return Ok(None);
    }
    list_to_image(&l, o, raster).map(Some)
}

/// The layers as PNG files named `NN-name.png` (1-based, bottom first;
/// spaces and `#` dropped from the name), full canvas, with `pHYs`.
pub fn layer_pngs(layers: &[LayerImage]) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let mut out = Vec::with_capacity(layers.len());
    for (i, l) in layers.iter().enumerate() {
        let slug: String = l
            .name
            .chars()
            .filter_map(|c| match c {
                ' ' => Some('-'),
                '#' => None,
                c if c.is_ascii_alphanumeric() || c == '-' => Some(c.to_ascii_lowercase()),
                _ => None,
            })
            .collect();
        out.push((format!("{:02}-{slug}.png", i + 1), crate::encode_png(&l.image)?));
    }
    Ok(out)
}
