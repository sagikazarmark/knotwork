//! Public render types.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ops::{Deref, DerefMut};

use knotwork_geom::kurbo::{BezPath, Point, Rect, Size, Vec2};
use knotwork_geom::{ConstructionStyle, Layer, Rgb, Rgba, Role, Style};

use crate::Warning;

/// How under-gaps are drawn in the Finished view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DrawMode {
    /// Painted unless the forcing rule calls for True.
    #[default]
    Auto,
    /// Continuous strands, then per-Crossing halo/kerb/body redraws.
    Painted,
    /// Geometry with the under-gaps really removed.
    True,
}

/// Whether Skeleton centrelines break at under-crossings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UnderGap {
    /// One continuous path per Strand.
    #[default]
    None,
    /// One path per Strand with a sub-path break at every under-gap.
    Break,
}

/// How the X-ray view shows hidden under passes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Hidden {
    /// Hidden-line convention: the hidden centreline and the hidden Ribbon's
    /// two edges as thin dashed lines in the kerb colour.
    #[default]
    Dashed,
    /// The hidden Ribbon solid in the Strand's colour at this opacity
    /// (default 0.35).
    Translucent(f32),
    /// Both: the translucent Ribbon with the dashed lines over it.
    Both(f32),
}

impl Hidden {
    /// The dashed lines are drawn.
    pub const fn dashed(self) -> bool {
        matches!(self, Hidden::Dashed | Hidden::Both(_))
    }

    /// The translucent Ribbon's opacity, if drawn.
    pub const fn translucent(self) -> Option<f32> {
        match self {
            Hidden::Dashed => None,
            Hidden::Translucent(a) | Hidden::Both(a) => Some(a),
        }
    }
}

/// A way of drawing a Scene.
#[derive(Clone, Debug, PartialEq)]
pub enum View {
    /// The finished knot with ribbons, kerbs and under-gaps.
    Finished {
        /// Painted, True or Auto.
        mode: DrawMode,
    },
    /// Centrelines only.
    Skeleton {
        /// Break under passes or not.
        under_gap: UnderGap,
        /// Line width in mm (default 0.35).
        width_mm: f64,
    },
    /// Construction sheet: dots, Break bars and faint bands, greyscale only.
    Construction {
        /// Draw primary and secondary Dots.
        dots: bool,
        /// Draw Break bars.
        breaks: bool,
        /// Draw faint bands.
        bands: bool,
        /// Draw cell lines.
        cell_lines: bool,
        /// Grey level of the bands in %K (default 15).
        grey_k: u8,
    },
    /// Finished (True) plus the hidden under passes on top.
    XRay {
        /// Dashed or translucent.
        hidden: Hidden,
    },
    /// Stencil material, windows, Bridges and Islands.
    StencilPreview {
        /// Material colour (default `#d9d2c5`).
        material: Rgb,
        /// Paper colour (default white; `None` = transparent).
        paper: Option<Rgb>,
        /// Draw Islands in red.
        highlight_islands: bool,
        /// Draw narrow Bridges dashed red.
        highlight_bridges: bool,
        /// Bridges narrower than this are "narrow" (normally the Material's
        /// minimum Bridge width, supplied by fab). `None` flags none.
        min_bridge_mm: Option<f64>,
    },
}

impl Default for View {
    fn default() -> Self {
        View::finished()
    }
}

impl View {
    /// Finished, Auto mode.
    pub const fn finished() -> View {
        View::Finished { mode: DrawMode::Auto }
    }

    /// Skeleton with the default 0.35 mm line.
    pub const fn skeleton(under_gap: UnderGap) -> View {
        View::Skeleton { under_gap, width_mm: 0.35 }
    }

    /// Construction sheet with the defaults (dots, breaks, bands at 15 %K).
    pub fn construction() -> View {
        View::construction_from(&ConstructionStyle::default())
    }

    /// Construction sheet from a Style's construction settings.
    pub fn construction_from(c: &ConstructionStyle) -> View {
        View::Construction {
            dots: c.dots,
            breaks: c.breaks,
            bands: c.bands,
            cell_lines: c.cell_lines,
            grey_k: c.grey_k,
        }
    }

    /// X-ray with dashed hidden passes.
    pub const fn xray() -> View {
        View::XRay { hidden: Hidden::Dashed }
    }

    /// Stencil preview with the default colours.
    pub const fn stencil_preview() -> View {
        View::StencilPreview {
            material: Rgb(0xd9, 0xd2, 0xc5),
            paper: Some(Rgb::WHITE),
            highlight_islands: true,
            highlight_bridges: true,
            min_bridge_mm: None,
        }
    }

    /// Stable short name, used in errors and `<desc>`.
    pub const fn name(&self) -> &'static str {
        match self {
            View::Finished { .. } => "finished",
            View::Skeleton { .. } => "skeleton",
            View::Construction { .. } => "construction sheet",
            View::XRay { .. } => "x-ray",
            View::StencilPreview { .. } => "stencil preview",
        }
    }
}

/// SVG dialect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Flavour {
    /// Plain SVG 1.1.
    Plain,
    /// Adds `xmlns:inkscape` and layer attributes.
    #[default]
    Inkscape,
}

/// Where the background colour comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SvgBackground {
    /// Use [`Style::background`].
    #[default]
    FromStyle,
    /// Transparent (forces True mode in Finished).
    Transparent,
    /// This colour.
    Colour(Rgba),
}

impl SvgBackground {
    /// The effective background for a Style.
    pub fn resolve(self, style: &Style) -> Option<Rgba> {
        match self {
            SvgBackground::FromStyle => style.background,
            SvgBackground::Transparent => None,
            SvgBackground::Colour(c) => Some(c),
        }
    }
}

/// Caller-supplied strings for titles and descriptions (English defaults).
///
/// Placeholders: `title` takes `{source}`, `{strands}`, `{crossings}`;
/// `desc` takes `{validity}`, `{width}`, `{gap}`, `{view}`; `strand` and
/// `strand_open` take `{n}` (1-based); `ornament` takes none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// Root `<title>`.
    pub title: String,
    /// Root `<desc>` (the generator string is appended after `"; "`).
    pub desc: String,
    /// Title of a closed Strand's group.
    pub strand: String,
    /// Title of an open Strand's group.
    pub strand_open: String,
    /// Title of the Ornament's group.
    pub ornament: String,
}

impl Default for Labels {
    fn default() -> Self {
        Labels {
            title: String::from("Celtic knot — {source}, {strands} strands, {crossings} crossings"),
            desc: String::from("{validity}; width {width} mm, gap {gap} mm; view {view}"),
            strand: String::from("Strand {n}"),
            strand_open: String::from("Strand {n} (open)"),
            ornament: String::from("Ring"),
        }
    }
}

/// Paint of one layer in fabrication mode (supplied by a fab Profile).
#[derive(Clone, Debug, PartialEq)]
pub struct LayerPaint {
    /// Layer label (`inkscape:label`).
    pub label: String,
    /// Stroke colour.
    pub stroke: Option<Rgb>,
    /// Stroke width in mm.
    pub stroke_width_mm: f64,
    /// Fill colour.
    pub fill: Option<Rgb>,
}

/// Layer paints for fabrication mode.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LayerColourMap {
    /// Entries by layer.
    pub entries: BTreeMap<Layer, LayerPaint>,
}

/// Options of the SVG writer (and of the DisplayList builder, which needs to
/// know the background, the labels and fabrication mode).
#[derive(Clone, Debug, PartialEq)]
pub struct SvgOptions {
    /// Plain or Inkscape.
    pub flavour: Flavour,
    /// Enforce the fabrication rules (forbidden constructs, layer paints).
    pub fabrication: bool,
    /// Layer paints; required for every present layer when `fabrication`.
    pub layer_colours: Option<LayerColourMap>,
    /// Background; the default follows the Style.
    pub background: SvgBackground,
    /// `<title>`/`<desc>` on the root and strand groups.
    pub a11y: bool,
    /// Title and description strings.
    pub labels: Labels,
    /// `xml:lang` on the root.
    pub lang: Option<String>,
    /// Indent one space per depth (otherwise one element per line).
    pub pretty: bool,
    /// Emit the `<?xml …?>` declaration.
    pub xml_decl: bool,
    /// Emit `strand-N` / `crossing-N` / `island-N` ids.
    pub ids: bool,
    /// Appended to `<desc>`; tests pass `None`.
    pub generator: Option<String>,
}

impl Default for SvgOptions {
    fn default() -> Self {
        SvgOptions {
            flavour: Flavour::Inkscape,
            fabrication: false,
            layer_colours: None,
            background: SvgBackground::FromStyle,
            a11y: true,
            labels: Labels::default(),
            lang: None,
            pretty: true,
            xml_decl: true,
            ids: true,
            generator: Some(alloc::format!("Knotwork {}", env!("CARGO_PKG_VERSION"))),
        }
    }
}

/// Fill rule of a filled path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FillRule {
    /// SVG `nonzero`.
    #[default]
    NonZero,
    /// SVG `evenodd` (compound stencil paths).
    EvenOdd,
}

/// Stroke cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LineCap {
    /// Butt.
    Butt,
    /// Round.
    #[default]
    Round,
}

/// Stroke join.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LineJoin {
    /// Round.
    #[default]
    Round,
    /// Miter, bevelled beyond [`MITER_LIMIT`] (the join on the outer edge of a Pointed Cusp).
    Miter,
}

/// The miter limit of every [`LineJoin::Miter`] stroke (SVG
/// `stroke-miterlimit`): a corner whose miter would reach further than
/// `MITER_LIMIT × half the stroke width` from the path is bevelled. Matches the
/// `3·h` limit at which `knotwork-geom` bevels the True outer edge of a Pointed Cusp.
pub const MITER_LIMIT: f64 = 3.0;

/// Fully resolved paint of one item.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ResolvedPaint {
    /// Fill colour; `None` = no fill.
    pub fill: Option<Rgba>,
    /// Fill rule (meaningful when filled).
    pub fill_rule: FillRule,
    /// Stroke colour; `None` = no stroke.
    pub stroke: Option<Rgba>,
    /// Stroke width in mm.
    pub stroke_width: f64,
    /// Stroke cap.
    pub linecap: LineCap,
    /// Stroke join.
    pub linejoin: LineJoin,
    /// Dash pattern in mm.
    pub dash: Option<Vec<f64>>,
    /// Whole-item opacity.
    pub opacity: f32,
    /// Id of a [`PatternDef`] in [`DisplayList::defs`] that paints the fill
    /// (when `fill` is set) or the stroke (when `stroke` is set) instead of
    /// the colour (never in fabrication output).
    pub pattern: Option<String>,
}

/// An SVG `<pattern>`: a square tile in user space (mm), repeated
/// from the origin of the list, holding painted paths in tile mm.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternDef {
    /// Element id (`pattern-ribbon`, `pattern-region`).
    pub id: String,
    /// Tile side, mm.
    pub tile_mm: f64,
    /// Path data and paint of the tile's shapes.
    pub shapes: Vec<(String, ResolvedPaint)>,
}

impl ResolvedPaint {
    /// A stroke.
    pub fn stroke(colour: Rgba, width: f64, linecap: LineCap) -> ResolvedPaint {
        ResolvedPaint {
            fill: None,
            stroke: Some(colour),
            stroke_width: width,
            linecap,
            linejoin: LineJoin::Round,
            opacity: 1.0,
            ..Default::default()
        }
    }

    /// A fill.
    pub fn fill(colour: Rgba, rule: FillRule) -> ResolvedPaint {
        ResolvedPaint { fill: Some(colour), fill_rule: rule, opacity: 1.0, ..Default::default() }
    }
}

/// What a hit test can return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitTarget {
    /// A Strand by index.
    Strand(u32),
    /// A Crossing by index.
    Crossing(u32),
    /// A Grid Pivot in doubled coordinates.
    Pivot {
        /// Doubled x.
        x: i32,
        /// Doubled y.
        y: i32,
    },
    /// A Region by index.
    Region(u32),
    /// A stencil Island by index.
    Island(u32),
}

/// The geometry a hit is tested against, in list coordinates (mm).
#[derive(Clone, Debug, PartialEq)]
pub enum HitShape {
    /// Within `half_width` (+ tolerance) of the path.
    Stroke {
        /// Half the stroke width.
        half_width: f64,
        /// The stroked path.
        path: Arc<BezPath>,
    },
    /// Within `r` (+ tolerance) of `centre`.
    Disc {
        /// Centre.
        centre: Point,
        /// Radius.
        r: f64,
    },
    /// Inside the (nonzero) path or within the tolerance of its boundary.
    Polygon {
        /// The filled path.
        path: Arc<BezPath>,
    },
}

/// A hit-testable area.
#[derive(Clone, Debug, PartialEq)]
pub struct HitRegion {
    /// What is hit.
    pub target: HitTarget,
    /// Where.
    pub shape: HitShape,
}

/// An SVG layer of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerInfo {
    /// The layer.
    pub layer: Layer,
    /// Human label (Inkscape layer name).
    pub label: String,
    /// Element id (`layer-strands`).
    pub id: String,
    /// Shown.
    pub visible: bool,
}

/// What a group is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupKind {
    /// A top-level layer.
    Layer,
    /// A draw pass (`pass-body`, `pass-over-halo`, …).
    Pass,
    /// A per-Strand group (`strand-N`, id subject to [`SvgOptions::ids`]).
    Strand,
    /// A Zoomorph glyph at a Strand end (`glyph-N-start`, `glyph-N-end`):
    /// its kerbs and body, kept together so the head stays one editable
    /// group in an SVG export.
    Glyph,
    /// The Ornament (`ornament-N`): its kerbs and body, one
    /// editable group in an SVG export.
    Ornament,
}

/// One SVG attribute: name and formatted value.
pub type Attr = (&'static str, String);

/// A group of the list. Groups are listed parents first.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Element id.
    pub id: String,
    /// Kind.
    pub kind: GroupKind,
    /// Parent group index.
    pub parent: Option<usize>,
    /// Layer it belongs to.
    pub layer: Layer,
    /// Inkscape layer label (layers only).
    pub label: Option<String>,
    /// `<title>` text.
    pub title: Option<String>,
    /// Paint attributes emitted on this group (hoisted, minus what the parent carries).
    pub attrs: Vec<Attr>,
    /// Every paint attribute in effect inside the group (own plus inherited).
    pub inherited: Vec<Attr>,
}

/// Immutable SVG geometry shared by prepared results and successive lists.
/// `DisplayItem` dereferences to this payload, preserving `item.d` String
/// access. Mutating it detaches only this item's payload (copy on write).
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayPath {
    /// Absolute SVG path data, 3 decimals, origin-shifted.
    pub d: String,
}

impl From<String> for DisplayPath {
    fn from(d: String) -> Self {
        Self { d }
    }
}

/// One drawable path. Construct `path` with `DisplayPath::from(d).into()`;
/// geometry is shared while paint, identity, bounds and hit targets are current.
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayItem {
    /// `strand-3`, `crossing-17`, `island-0`, …
    pub id: Option<String>,
    /// The Scene role it draws (`Mark` for render-made marks such as Dots).
    pub role: Role,
    /// Layer.
    pub layer: Layer,
    /// Global draw order (ascending).
    pub z: u32,
    /// Innermost enclosing group id.
    pub group: Option<String>,
    /// Shared path data; `item.d` is available through [`Deref`].
    pub path: Arc<DisplayPath>,
    /// Bounds in list coordinates, including half the stroke width.
    pub bbox: Rect,
    /// Paint.
    pub paint: ResolvedPaint,
    /// Hit area.
    pub hit: Option<HitRegion>,
}

impl Deref for DisplayItem {
    type Target = DisplayPath;

    fn deref(&self) -> &DisplayPath {
        &self.path
    }
}

impl DerefMut for DisplayItem {
    fn deref_mut(&mut self) -> &mut DisplayPath {
        Arc::make_mut(&mut self.path)
    }
}

/// Title and colour of one Strand.
#[derive(Clone, Debug, PartialEq)]
pub struct StrandLabel {
    /// `strand-N`.
    pub id: String,
    /// `"Strand {N+1}"`.
    pub title: String,
    /// Resolved colour.
    pub colour: Rgba,
}

/// The resolved, ordered drawing of a Scene: what the SVG writer serialises
/// and what the app maps to DOM elements.
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayList {
    /// Size in mm; the viewBox is `0 0 size.width size.height`.
    pub size: Size,
    /// Scene → list translation (`list = scene + offset`).
    pub offset: Vec2,
    /// Effective background colour.
    pub background: Option<Rgba>,
    /// Emit a background `<rect>` (Screen/Print with a background, not fabrication).
    pub background_rect: bool,
    /// The resolved draw mode.
    pub mode: DrawMode,
    /// The View's name.
    pub view: &'static str,
    /// Fabrication mode.
    pub fabrication: bool,
    /// Root `<title>`.
    pub title: String,
    /// Root `<desc>`.
    pub desc: String,
    /// Layers present, in emission order.
    pub layers: Vec<LayerInfo>,
    /// Groups, parents first.
    pub groups: Vec<Group>,
    /// Items in draw order.
    pub items: Vec<DisplayItem>,
    /// Hit areas that are not drawn (e.g. Pivots), tested before items.
    pub hits: Vec<HitRegion>,
    /// Per Strand.
    pub strands: Vec<StrandLabel>,
    /// Warnings.
    pub warnings: Vec<Warning>,
    /// Paint servers referenced by [`ResolvedPaint::pattern`] (emitted as
    /// `<defs>`; empty in fabrication mode).
    pub defs: Vec<PatternDef>,
}

/// Options of PNG rendering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterOptions {
    /// Resolution (default 300).
    pub dpi: f64,
    /// Background; `None` = transparent (forces True mode).
    pub background: Option<Rgba>,
    /// Largest side in px (default 16 384).
    pub max_px: u32,
}

impl Default for RasterOptions {
    fn default() -> Self {
        RasterOptions { dpi: 300.0, background: None, max_px: 16_384 }
    }
}

/// A straight-alpha RGBA8 image (row-major from the top row) with its
/// resolution: what raster outputs, layered exports, mock previews and
/// animation frames are made of before they are encoded.
#[derive(Clone, Debug, PartialEq)]
pub struct RgbaImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `4 · width · height` bytes, straight (not premultiplied) alpha.
    pub data: Vec<u8>,
    /// Resolution, dots per inch (written as `pHYs`).
    pub dpi: f64,
}

impl RgbaImage {
    /// A `width × height` image filled with `fill`.
    pub fn new(width: u32, height: u32, fill: Rgba, dpi: f64) -> RgbaImage {
        let n = width as usize * height as usize;
        let mut data = Vec::with_capacity(4 * n);
        for _ in 0..n {
            data.extend_from_slice(&[fill.0, fill.1, fill.2, fill.3]);
        }
        RgbaImage { width, height, data, dpi }
    }

    /// The pixel at `(x, y)`; transparent outside the image.
    pub fn get(&self, x: u32, y: u32) -> Rgba {
        if x >= self.width || y >= self.height {
            return Rgba(0, 0, 0, 0);
        }
        let i = 4 * (y as usize * self.width as usize + x as usize);
        Rgba(self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3])
    }

    /// Sets the pixel at `(x, y)` (ignored outside the image).
    pub fn set(&mut self, x: u32, y: u32, c: Rgba) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = 4 * (y as usize * self.width as usize + x as usize);
        self.data[i..i + 4].copy_from_slice(&[c.0, c.1, c.2, c.3]);
    }

    /// Composites `c` over the pixel at `(x, y)` with extra coverage
    /// `cover ∈ [0, 1]` (source-over, straight alpha).
    pub fn blend(&mut self, x: u32, y: u32, c: Rgba, cover: f64) {
        if x >= self.width || y >= self.height {
            return;
        }
        let a = (f64::from(c.3) / 255.0) * cover.clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let i = 4 * (y as usize * self.width as usize + x as usize);
        let d = &mut self.data[i..i + 4];
        let da = f64::from(d[3]) / 255.0;
        let oa = a + da * (1.0 - a);
        if oa <= 0.0 {
            return;
        }
        for k in 0..3 {
            let s = f64::from([c.0, c.1, c.2][k]);
            let v = (s * a + f64::from(d[k]) * da * (1.0 - a)) / oa;
            d[k] = libm::round(v).clamp(0.0, 255.0) as u8;
        }
        d[3] = libm::round(oa * 255.0).clamp(0.0, 255.0) as u8;
    }

    /// This image composited over an opaque `bg`.
    pub fn flattened(&self, bg: Rgb) -> RgbaImage {
        let mut out = RgbaImage::new(self.width, self.height, bg.opaque(), self.dpi);
        for y in 0..self.height {
            for x in 0..self.width {
                out.blend(x, y, self.get(x, y), 1.0);
            }
        }
        out
    }
}
