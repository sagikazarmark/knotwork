//! Style: everything about appearance that is not topology.
//!
//! Colouring, stroke style and palette are *data* here so `knotwork-format` can
//! serialise one Style; their meaning is owned by `knotwork-render`.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{Purpose, Quantity, Unit};

/// An sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rgb(pub u8, pub u8, pub u8);

/// An sRGB colour with alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgb {
    /// Black.
    pub const BLACK: Rgb = Rgb(0, 0, 0);
    /// White.
    pub const WHITE: Rgb = Rgb(255, 255, 255);
    /// Opaque version.
    pub const fn opaque(self) -> Rgba {
        Rgba(self.0, self.1, self.2, 255)
    }
    /// Parses `#rrggbb`.
    pub fn parse_hex(s: &str) -> Option<Rgb> {
        let h = s.strip_prefix('#')?;
        if h.len() != 6 {
            return None;
        }
        let v = u32::from_str_radix(h, 16).ok()?;
        Some(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }
}

impl Rgba {
    /// Opaque black.
    pub const BLACK: Rgba = Rgba(0, 0, 0, 255);
    /// Opaque white.
    pub const WHITE: Rgba = Rgba(255, 255, 255, 255);
    /// The colour without alpha.
    pub const fn rgb(self) -> Rgb {
        Rgb(self.0, self.1, self.2)
    }
    /// True when alpha is 255.
    pub const fn is_opaque(self) -> bool {
        self.3 == 255
    }
    /// Parses `#rrggbb` or `#rrggbbaa`.
    pub fn parse_hex(s: &str) -> Option<Rgba> {
        let h = s.strip_prefix('#')?;
        match h.len() {
            6 => Rgb::parse_hex(s).map(Rgb::opaque),
            8 => {
                let v = u32::from_str_radix(h, 16).ok()?;
                Some(Rgba((v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8))
            }
            _ => None,
        }
    }
    /// `#rrggbb` when opaque, else `#rrggbbaa` (lowercase) — what
    /// [`Rgba::parse_hex`] reads.
    pub fn hex(self) -> String {
        let mut s = self.hex_rgb();
        if self.3 != 255 {
            push_hex2(&mut s, self.3);
        }
        s
    }
    /// `#rrggbb` (lowercase), the alpha dropped: SVG `fill` and `stroke`.
    pub fn hex_rgb(self) -> String {
        let mut s = String::with_capacity(9);
        s.push('#');
        for b in [self.0, self.1, self.2] {
            push_hex2(&mut s, b);
        }
        s
    }
}

fn push_hex2(s: &mut String, b: u8) {
    const H: &[u8; 16] = b"0123456789abcdef";
    s.push(H[(b >> 4) as usize] as char);
    s.push(H[(b & 15) as usize] as char);
}

/// A paint used by a kerb or fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Paint {
    /// A fixed colour.
    Colour(Rgba),
    /// The background colour.
    Background,
    /// The strand's resolved colour.
    Strand,
}

/// One outline band around a Ribbon.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Kerb {
    /// Band width (per side).
    pub width: Quantity,
    /// Band paint.
    pub colour: Paint,
}

/// How a Ribbon is stroked.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StrokeStyle {
    /// Body plus an optional single outline.
    Ribbon {
        /// The outline.
        outline: Option<Kerb>,
    },
    /// Edkins' coloured edge with an optional thin separator.
    DoubleLine {
        /// The edge band.
        kerb: Kerb,
        /// The separator line.
        separator: Option<Kerb>,
    },
    /// Up to four stacked outlines (index 0 innermost).
    Stacked {
        /// The outlines.
        outlines: Vec<Kerb>,
    },
    /// Line art: the centreline at a fixed width.
    Centreline {
        /// Line width in mm.
        width_mm: f64,
    },
}

/// A named or custom list of colours.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Palette {
    /// Okabe–Ito (CVD-safe default).
    OkabeIto,
    /// Paul Tol's bright scheme.
    TolBright,
    /// High-contrast set.
    HighContrast,
    /// Five greys.
    Greys,
    /// A custom list.
    Custom(Vec<Rgb>),
}

/// How Strands are coloured. Override maps are keyed by
/// the Strand fingerprint's text form (`"{crossings}:{hash}"`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Colouring {
    /// One colour.
    Single(Rgba),
    /// Palette by strand index, with per-fingerprint overrides.
    PerStrand {
        /// Overrides by fingerprint.
        overrides: BTreeMap<String, Rgba>,
    },
    /// Greedy colouring so crossing strands differ.
    PerBraid,
    /// Region chequerboard.
    Region {
        /// Colour of one class.
        a: Rgba,
        /// Colour of the other class.
        b: Rgba,
        /// Strand colour.
        strands: Rgba,
    },
    /// Explicit map with a fallback.
    Custom {
        /// Colours by fingerprint.
        map: BTreeMap<String, Rgba>,
        /// Unmatched strands.
        fallback: Rgba,
    },
}

/// Construction-sheet appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConstructionStyle {
    /// Grey level of the bands in %K (default 15).
    pub grey_k: u8,
    /// Draw dots.
    pub dots: bool,
    /// Draw Break marks.
    pub breaks: bool,
    /// Draw faint bands.
    pub bands: bool,
    /// Draw cell lines.
    pub cell_lines: bool,
}

impl Default for ConstructionStyle {
    fn default() -> Self {
        ConstructionStyle { grey_k: 15, dots: true, breaks: true, bands: true, cell_lines: false }
    }
}

/// Where Kaplan & Cohen meta points sit at Walls: how far the turn-back
/// point sits from the Wall's centre along the edge. The one shape
/// knob of the Tangent Bézier and Biarc families — smaller: turn-backs reach
/// deeper towards the Break and lobes round a Free vertex grow (the virtual
/// bounces sit at `|e|/2 − offset`); larger: shallower turns, smaller lobes.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MetaOffset {
    /// The family's own: `0.25·|e|` (Tangent Bézier), `(1 − 1/√2)·|e|` (Biarc).
    Auto,
    /// A fixed distance in mm (clamped to `0.45·|e|`).
    Mm(f64),
    /// A fraction of the edge length `|e|` (clamped to `0..=0.45`): Auto's own
    /// parametrisation, so it means the same on a Grid cell and a Free edge
    /// and scales with the Design.
    Ratio(f64),
}

/// Parameters of the Tangent Bézier family.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TbParams {
    /// K&C UserScale, 5..=15 (default 8).
    pub user_scale: f64,
    /// Blend directions toward the chord (default true).
    pub blend: bool,
    /// Blend weight (default 0.5).
    pub blend_weight: f64,
    /// Meta-point offset at Walls.
    pub meta_offset: MetaOffset,
}

impl Default for TbParams {
    fn default() -> Self {
        TbParams { user_scale: 8.0, blend: true, blend_weight: 0.5, meta_offset: MetaOffset::Auto }
    }
}

/// Parameters of the Arc-line family.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AlParams {
    /// Turn-back radius (default 0.5 cell).
    pub turn_radius: Quantity,
    /// Pointed Cusps where a Strand turns at a Grid corner (default true).
    pub pointed_corners: bool,
}

impl Default for AlParams {
    fn default() -> Self {
        AlParams { turn_radius: Quantity::cell(0.5), pointed_corners: true }
    }
}

/// Parameters of the Biarc family: circular arcs fitted to the
/// same anchors as the Tangent Bézier family.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BiarcParams {
    /// Meta-point offset at Walls.
    pub meta_offset: MetaOffset,
}

impl Default for BiarcParams {
    fn default() -> Self {
        BiarcParams { meta_offset: MetaOffset::Auto }
    }
}

/// The rule that turns a crossing sequence into a Centreline.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CurveFamily {
    /// Kaplan & Cohen tangent-continuous cubics.
    TangentBezier(TbParams),
    /// Bain's lines and circular arcs.
    ArcLine(AlParams),
    /// Circular arcs through the same anchors as the Tangent Bézier family:
    /// one arc where one fits both tangents (every symmetric span), a
    /// tangent-continuous pair otherwise, a line where the tangents run along
    /// the chord; a Pointed Cusp's arms continue the neighbouring arcs to
    /// the apex (a pointed arch). Constant curvature between anchors — the
    /// vesica lobes and sweeping corners of carved and mosaic knotwork — on
    /// every Source (Arc-line's turn radius is a Grid constant).
    Biarc(BiarcParams),
}

/// The shape of a Ribbon where a Strand turns back.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Cusp {
    /// Tangent discontinuity with a mitred outer edge.
    Pointed,
    /// A fillet of radius `r` (default 0.34 cell).
    Round {
        /// Fillet radius.
        r: Quantity,
    },
    /// Two opposed arcs.
    Ogee,
    /// `n` straight segments inscribed in the Round fillet.
    Polygonal {
        /// Segment count.
        n: u8,
    },
}

/// How a width factor eases between two values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ease {
    /// Straight interpolation.
    Linear,
    /// Smoothstep `3u² − 2u³` (zero slope at both ends).
    #[default]
    Smooth,
}

impl Ease {
    /// The eased parameter for `u ∈ [0, 1]`.
    pub fn apply(self, u: f64) -> f64 {
        let u = u.clamp(0.0, 1.0);
        match self {
            Ease::Linear => u,
            Ease::Smooth => u * u * (3.0 - 2.0 * u),
        }
    }
}

/// A global taper: Ribbons narrow towards the ends of open Strands.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Taper {
    /// How far from the end the narrowing starts, along the Strand (default 2 cells).
    pub length: Quantity,
    /// Width factor at the end itself, `0.05..=1` (default 0.25).
    pub tip: f64,
    /// Ease of the narrowing.
    pub ease: Ease,
    /// Also taper open-border run-offs (default false: only Point Terminations
    /// and Border ends; Zoomorph necks keep the Width their glyph is fitted to).
    pub run_offs: bool,
}

impl Default for Taper {
    fn default() -> Self {
        Taper { length: Quantity::cell(2.0), tip: 0.25, ease: Ease::Smooth, run_offs: false }
    }
}

/// A swell: the Width times `1 + amount` at every Crossing, easing back to the
/// Width half-way between Crossings; a negative amount pinches the Ribbons at
/// the Crossings (the calligraphic thick–thin look). `amount ∈ −0.6..=0.6`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Swell {
    /// Relative change at the Crossings.
    pub amount: f64,
}

/// One stop of a [`WidthProfile`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WidthStop {
    /// Normalised arc length along the Strand's Centreline, `0..=1`.
    pub t: f64,
    /// Width factor there, `0.05..=3`.
    pub factor: f64,
}

/// A width profile of one Strand: factors at normalised arc lengths, eased
/// between stops and held before the first and after the last. On a closed Strand `t = 0` is where
/// its Centreline starts.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WidthProfile {
    /// Stops in increasing `t`.
    pub stops: Vec<WidthStop>,
    /// Ease between stops.
    pub ease: Ease,
}

impl WidthProfile {
    /// The factor at normalised arc length `t` (1 without stops).
    pub fn factor(&self, t: f64) -> f64 {
        let st = &self.stops;
        let Some(first) = st.first() else { return 1.0 };
        if t <= first.t || st.len() == 1 {
            return first.factor;
        }
        for w in st.windows(2) {
            let (a, b) = (w[0], w[1]);
            if t <= b.t {
                let u = if b.t - a.t > 1e-12 { (t - a.t) / (b.t - a.t) } else { 1.0 };
                return a.factor + (b.factor - a.factor) * self.ease.apply(u);
            }
        }
        st[st.len() - 1].factor
    }
}

/// Variable width: a global [`Taper`] and [`Swell`] and per-Strand
/// [`WidthProfile`]s keyed by the Strand fingerprint's text form
/// (`"{crossings}:{hash}"`, as colour overrides). The factors multiply; the
/// local Width is clamped to `0.02 mm..=cell`. Empty (the default) = constant Width.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VariableWidth {
    /// Taper towards open ends.
    pub taper: Option<Taper>,
    /// Swell (or pinch) at Crossings.
    pub swell: Option<Swell>,
    /// Per-Strand profiles by fingerprint.
    pub strands: BTreeMap<String, WidthProfile>,
}

impl VariableWidth {
    /// True when nothing varies the Width.
    pub fn is_constant(&self) -> bool {
        self.taper.is_none_or(|t| t.tip >= 1.0)
            && self.swell.is_none_or(|s| s.amount == 0.0)
            && self.strands.values().all(|p| p.stops.iter().all(|s| s.factor == 1.0))
    }
}

/// A plain circular band around the drawing: the circle that so
/// often surrounds a Grid knot in the tradition. Not a Strand — it crosses
/// nothing and the Knot is unchanged. Centred on the drawing's bounds.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ring {
    /// Radius of the band's inner edge; `None` fits the drawing: its
    /// circumradius (half the bounds' diagonal) plus half the band's width.
    /// A given radius is never less than the circumradius, so the band never
    /// cuts across the drawing.
    pub radius: Option<Quantity>,
    /// The band's width (default 1 Width).
    pub width: Quantity,
    /// Fill colour; `None` = the outermost kerb's colour, else black.
    pub colour: Option<Rgba>,
}

impl Default for Ring {
    fn default() -> Self {
        Ring { radius: None, width: Quantity::width(1.0), colour: None }
    }
}

/// A decoration drawn with the Scene that is no part of the Knot.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum Ornament {
    /// A circular band around the drawing.
    Ring(Ring),
}

/// Everything about appearance that is not topology.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Style {
    /// Curve family; `None` = the Purpose's default ([`default_family`]).
    pub family: Option<CurveFamily>,
    /// Ribbon Width (default 0.30 cell).
    pub width: Quantity,
    /// Gap per side at under-crossings (default 0.5 Width).
    pub gap: Quantity,
    /// Cell pitch for Grid Sources; the scale of Free graphs' Width ratios (default 10 mm).
    pub cell: Quantity,
    /// Turn-back shape.
    pub cusp: Cusp,
    /// Port angle to the edge, 30..=60 (default 45).
    pub crossing_angle_deg: f64,
    /// Crossing position along its edge, 0..1 (Free graphs; default 0.5).
    pub slide: f64,
    /// K&C corner sharpening near Walls.
    pub sharpen_corners: bool,
    /// Strand colouring.
    pub colouring: Colouring,
    /// Stroke style; kerb widths feed `Scene::outline_mm`.
    pub stroke: StrokeStyle,
    /// Palette.
    pub palette: Palette,
    /// Background; `None` = transparent.
    pub background: Option<Rgba>,
    /// Construction sheet.
    pub construction: ConstructionStyle,
    /// Variable width (default constant).
    #[cfg_attr(feature = "serde", serde(default))]
    pub variable_width: VariableWidth,
    /// Deformation of the whole drawing (default none).
    #[cfg_attr(feature = "serde", serde(default))]
    pub deformation: Option<crate::Deformation>,
    /// Surface effects: pattern fills, bevel, 3D look (default none).
    #[cfg_attr(feature = "serde", serde(default))]
    pub effects: Effects,
    /// An ornament around the drawing (default none).
    #[cfg_attr(feature = "serde", serde(default))]
    pub ornament: Option<Ornament>,
}

impl Default for Style {
    /// THE default Style.
    fn default() -> Self {
        Style {
            family: None,
            width: Quantity::cell(0.30),
            gap: Quantity::width(0.5),
            cell: Quantity::mm(10.0),
            cusp: Cusp::Pointed,
            crossing_angle_deg: 45.0,
            slide: 0.5,
            sharpen_corners: false,
            colouring: Colouring::PerStrand { overrides: BTreeMap::new() },
            stroke: StrokeStyle::Ribbon {
                outline: Some(Kerb {
                    width: Quantity { value: 0.15, unit: Unit::WidthRatio },
                    colour: Paint::Colour(Rgba::BLACK),
                }),
            },
            palette: Palette::OkabeIto,
            background: Some(Rgba::WHITE),
            construction: ConstructionStyle::default(),
            variable_width: VariableWidth::default(),
            deformation: None,
            effects: Effects::default(),
            ornament: None,
        }
    }
}

/// The default Curve family for a Purpose: Tangent Bézier for Screen, Print,
/// Transfer sheet and Chart; Arc-line where a machine follows the edges.
pub fn default_family(purpose: Purpose) -> CurveFamily {
    match purpose {
        Purpose::Screen | Purpose::Print | Purpose::TransferSheet | Purpose::Chart => {
            CurveFamily::TangentBezier(TbParams::default())
        }
        Purpose::CutStencil | Purpose::Laser | Purpose::Plotter | Purpose::Cnc | Purpose::Solid => {
            CurveFamily::ArcLine(AlParams::default())
        }
    }
}

/// A Style with every Quantity in mm.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedStyle {
    /// The family actually used.
    pub family: CurveFamily,
    /// Cell pitch.
    pub cell_mm: f64,
    /// Width.
    pub width_mm: f64,
    /// Gap per side.
    pub gap_mm: f64,
    /// Kerb widths per side, innermost first (`Σ` = total outline `o`).
    pub outline_mm: Vec<f64>,
    /// Cusp with its radius resolved (`None` for Pointed/Ogee).
    pub cusp: Cusp,
    /// Round/Polygonal fillet radius in mm.
    pub cusp_radius_mm: f64,
    /// Arc-line turn radius in mm.
    pub turn_radius_mm: f64,
    /// Port angle in degrees, clamped to 30..=60.
    pub crossing_angle_deg: f64,
}

/// The motif of a [`FillPattern`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum PatternKind {
    /// Parallel lines.
    #[default]
    Hatch,
    /// Two sets of lines at right angles.
    CrossHatch,
    /// Dots on a staggered grid.
    Dots,
    /// A chequerboard.
    Checker,
}

/// A pattern drawn over Ribbons or Regions: an SVG
/// `<pattern>` in Screen and Print output, never in fabrication output.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FillPattern {
    /// Motif.
    pub kind: PatternKind,
    /// Line direction in degrees, snapped to 0, 45, 90 or 135 (hatches; a
    /// cross-hatch at 0 or 90 is a grid, at 45 or 135 diagonal).
    pub angle_deg: f64,
    /// Repeat distance (line spacing, dot pitch, square size); default 0.3 Width.
    pub spacing: Quantity,
    /// Line width or dot radius; default 0.05 Width.
    pub weight: Quantity,
    /// Ink colour (default black); translucent ink forces True mode.
    pub ink: Rgba,
}

impl Default for FillPattern {
    fn default() -> Self {
        FillPattern {
            kind: PatternKind::Hatch,
            angle_deg: 45.0,
            spacing: Quantity::width(0.3),
            weight: Quantity::width(0.05),
            ink: Rgba::BLACK,
        }
    }
}

/// Bevel: the Ribbon shaded across its width as a rounded band, darker at
/// the edges and lighter along the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Bevel {
    /// Strength, 0..=1 (default 0.5).
    pub depth: f64,
    /// Concentric bands, 1..=8 (default 6).
    pub steps: u8,
}

impl Default for Bevel {
    fn default() -> Self {
        Bevel { depth: 0.5, steps: 6 }
    }
}

/// The 3D look: each Strand darkened as it dips under a Crossing and lightened
/// where it rises over one, from the 2.5D lift.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Depth {
    /// Darkening at the lowest point, 0..=1 (default 0.45).
    pub shadow: f64,
    /// Lightening at the highest point, 0..=1 (default 0.3).
    pub highlight: f64,
    /// Tone steps on each side of level, 1..=8 (default 4).
    pub levels: u8,
}

impl Default for Depth {
    fn default() -> Self {
        Depth { shadow: 0.45, highlight: 0.3, levels: 4 }
    }
}

/// Surface effects of the Finished drawing. Screen and
/// Print only: fabrication output and the Construction sheet never draw them.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Effects {
    /// A pattern over every Ribbon.
    pub ribbon_pattern: Option<FillPattern>,
    /// A pattern over every Region (the background between Strands).
    pub region_pattern: Option<FillPattern>,
    /// Bevel shading across the Ribbon.
    pub bevel: Option<Bevel>,
    /// The 3D look.
    pub depth: Option<Depth>,
}

impl Effects {
    /// True when nothing is drawn.
    pub fn is_none(&self) -> bool {
        *self == Effects::default()
    }
}
