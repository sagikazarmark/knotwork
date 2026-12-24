//! Style edits: every Style panel control is a [`StyleEdit`],
//! applied purely by [`apply_edit`] and committed through
//! [`Session::edit_style`] as one `Op::SetStyle` undo entry; consecutive edits
//! of the same field within 1 s coalesce (a slider drag is one entry).

use std::collections::BTreeMap;

use knotwork_format::presets::Preset;
use knotwork_geom::{
    AlParams, Bevel, BiarcParams, Colouring, ConstructionStyle, CurveFamily, Cusp, Deformation, Depth, Envelope,
    FillPattern, FlowField, Kerb, MetaOffset, Ornament, Paint, Palette, PatternKind, Quantity, Rgb, Rgba, Ring,
    StrokeStyle, Style, Swell, Taper, TbParams, UnitContext, resolve,
};

use super::ops::Op;
use super::quantity::{NumLocale, format_num, format_quantity};
use super::state::Session;
use crate::i18n::{Msg, t};

/// Curve family as offered (`None` in the Style = the Purpose's default).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FamilyChoice {
    /// The Purpose's default (Tangent Bézier on screen and print).
    Auto,
    /// Kaplan & Cohen.
    TangentBezier,
    /// Bain.
    ArcLine,
    /// Circular arcs through the Tangent Bézier anchors.
    Biarc,
}

/// Cusp as offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CuspChoice {
    /// Pointed.
    Pointed,
    /// Round.
    Round,
    /// Ogee.
    Ogee,
    /// Polygonal.
    Polygonal,
}

/// Colouring as offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColouringChoice {
    /// One colour.
    Single,
    /// Palette per Strand (overrides kept).
    PerStrand,
    /// Crossing Strands differ.
    PerBraid,
    /// Region chequerboard.
    Region,
    /// An explicit map (loaded files; not offered for new Styles).
    Custom,
}

/// Palette as offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteChoice {
    /// Okabe–Ito.
    OkabeIto,
    /// Tol Bright.
    TolBright,
    /// High contrast.
    HighContrast,
    /// Greys.
    Greys,
    /// User colours.
    Custom,
}

/// Stroke style as offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StrokeChoice {
    /// Ribbon with an optional outline.
    Ribbon,
    /// Coloured edge with a separator.
    DoubleLine,
    /// Stacked outlines.
    Stacked,
    /// Centreline line art.
    Centreline,
}

macro_rules! keyed {
    ($t:ty { $($v:ident => $k:literal / $id:literal),+ $(,)? }) => {
        impl $t {
            /// Every choice, in menu order.
            pub const ALL: &'static [$t] = &[$(<$t>::$v),+];
            /// Stable key (`<select>` value).
            pub const fn key(self) -> &'static str { match self { $(<$t>::$v => $k),+ } }
            /// Message id of the label.
            pub const fn label_id(self) -> &'static str { match self { $(<$t>::$v => $id),+ } }
            /// Inverse of `key`.
            pub fn from_key(k: &str) -> Option<$t> { Self::ALL.iter().copied().find(|c| c.key() == k) }
        }
    };
}

/// Global taper as offered: Ribbons narrow towards Point ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TaperChoice {
    /// Constant Width.
    Off,
    /// To half the Width over two cells.
    Soft,
    /// To 15 % of the Width over three cells.
    Sharp,
    /// Any other taper (loaded files).
    Custom,
}

/// Swell as offered: the Width at Crossings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwellChoice {
    /// Constant Width.
    Off,
    /// 30 % wider at Crossings.
    Swell,
    /// 30 % narrower at Crossings (thick–thin).
    Pinch,
    /// Any other amount (loaded files).
    Custom,
}

/// Deformation presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeformChoice {
    /// None.
    None,
    /// Bent into an arc arching up (a band round a curve).
    ArcUp,
    /// Bent into an arc arching down.
    ArcDown,
    /// Swelling envelope.
    Bulge,
    /// Arched envelope.
    Arch,
    /// Trapezoid envelope (perspective).
    Taper,
    /// A sideways wave (flow field).
    Wave,
    /// Any other deformation (loaded files).
    Custom,
}

/// The Ornament ring as offered: a plain circular band around the
/// drawing, fitted to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RingChoice {
    /// None.
    None,
    /// Half the Width.
    Fine,
    /// The Width.
    Ribbon,
    /// One and a half Widths.
    Bold,
    /// Any other ring (loaded files).
    Custom,
}

/// A pattern over Ribbons or Regions as offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PatternChoice {
    /// None.
    Off,
    /// Diagonal hatch.
    Hatch,
    /// Diagonal cross-hatch.
    CrossHatch,
    /// Dots.
    Dots,
    /// Chequerboard.
    Checker,
    /// Any other pattern (loaded files).
    Custom,
}

/// Bevel and 3D-look strength as offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShadeChoice {
    /// None.
    Off,
    /// Gentle.
    Soft,
    /// Pronounced.
    Strong,
    /// Any other setting (loaded files).
    Custom,
}

keyed!(PatternChoice {
    Off => "off" / "art-off",
    Hatch => "hatch" / "pattern-hatch",
    CrossHatch => "cross-hatch" / "pattern-cross-hatch",
    Dots => "dots" / "pattern-dots",
    Checker => "checker" / "pattern-checker",
    Custom => "custom" / "art-custom",
});
keyed!(ShadeChoice {
    Off => "off" / "art-off",
    Soft => "soft" / "shade-soft",
    Strong => "strong" / "shade-strong",
    Custom => "custom" / "art-custom",
});

impl PatternChoice {
    /// The pattern: black ink on Ribbons, a light grey on Regions.
    fn pattern(self, region: bool) -> Option<FillPattern> {
        let kind = match self {
            PatternChoice::Hatch => PatternKind::Hatch,
            PatternChoice::CrossHatch => PatternKind::CrossHatch,
            PatternChoice::Dots => PatternKind::Dots,
            PatternChoice::Checker => PatternKind::Checker,
            PatternChoice::Off | PatternChoice::Custom => return None,
        };
        let ink = if region { Rgba(0x9a, 0x9a, 0x9a, 0xff) } else { Rgba::BLACK };
        Some(FillPattern { kind, ink, ..FillPattern::default() })
    }
}

impl ShadeChoice {
    fn bevel(self) -> Option<Bevel> {
        match self {
            ShadeChoice::Soft => Some(Bevel { depth: 0.35, steps: 6 }),
            ShadeChoice::Strong => Some(Bevel { depth: 0.7, steps: 8 }),
            ShadeChoice::Off | ShadeChoice::Custom => None,
        }
    }

    fn depth(self) -> Option<Depth> {
        match self {
            ShadeChoice::Soft => Some(Depth { shadow: 0.3, highlight: 0.2, levels: 4 }),
            ShadeChoice::Strong => Some(Depth { shadow: 0.55, highlight: 0.35, levels: 6 }),
            ShadeChoice::Off | ShadeChoice::Custom => None,
        }
    }
}

fn pattern_of(p: Option<FillPattern>, region: bool) -> PatternChoice {
    match p {
        None => PatternChoice::Off,
        p => PatternChoice::ALL.iter().copied().find(|c| c.pattern(region) == p).unwrap_or(PatternChoice::Custom),
    }
}

/// The Ribbon pattern a Style shows.
pub fn ribbon_pattern_of(s: &Style) -> PatternChoice {
    pattern_of(s.effects.ribbon_pattern, false)
}

/// The Region pattern a Style shows.
pub fn region_pattern_of(s: &Style) -> PatternChoice {
    pattern_of(s.effects.region_pattern, true)
}

/// The bevel a Style shows.
pub fn bevel_of(s: &Style) -> ShadeChoice {
    match s.effects.bevel {
        None => ShadeChoice::Off,
        b => ShadeChoice::ALL.iter().copied().find(|c| c.bevel() == b).unwrap_or(ShadeChoice::Custom),
    }
}

/// The 3D look a Style shows.
pub fn depth_of(s: &Style) -> ShadeChoice {
    match s.effects.depth {
        None => ShadeChoice::Off,
        d => ShadeChoice::ALL.iter().copied().find(|c| c.depth() == d).unwrap_or(ShadeChoice::Custom),
    }
}

keyed!(TaperChoice {
    Off => "off" / "art-off",
    Soft => "soft" / "taper-soft",
    Sharp => "sharp" / "taper-sharp",
    Custom => "custom" / "art-custom",
});
keyed!(SwellChoice {
    Off => "off" / "art-off",
    Swell => "swell" / "swell-swell",
    Pinch => "pinch" / "swell-pinch",
    Custom => "custom" / "art-custom",
});
keyed!(DeformChoice {
    None => "none" / "art-off",
    ArcUp => "arc-up" / "deform-arc-up",
    ArcDown => "arc-down" / "deform-arc-down",
    Bulge => "bulge" / "deform-bulge",
    Arch => "arch" / "deform-arch",
    Taper => "taper" / "deform-taper",
    Wave => "wave" / "deform-wave",
    Custom => "custom" / "art-custom",
});
keyed!(RingChoice {
    None => "none" / "art-off",
    Fine => "fine" / "ring-fine",
    Ribbon => "ribbon" / "ring-ribbon",
    Bold => "bold" / "ring-bold",
    Custom => "custom" / "art-custom",
});

impl TaperChoice {
    fn taper(self) -> Option<Taper> {
        match self {
            TaperChoice::Soft => Some(Taper { tip: 0.5, length: Quantity::cell(2.0), ..Taper::default() }),
            TaperChoice::Sharp => Some(Taper { tip: 0.15, length: Quantity::cell(3.0), ..Taper::default() }),
            TaperChoice::Off | TaperChoice::Custom => None,
        }
    }
}

impl SwellChoice {
    fn swell(self) -> Option<Swell> {
        match self {
            SwellChoice::Swell => Some(Swell { amount: 0.3 }),
            SwellChoice::Pinch => Some(Swell { amount: -0.3 }),
            SwellChoice::Off | SwellChoice::Custom => None,
        }
    }
}

impl DeformChoice {
    /// The preset's deformation.
    pub fn deformation(self) -> Option<Deformation> {
        match self {
            DeformChoice::ArcUp => Some(Deformation::Arc { bend_deg: 90.0 }),
            DeformChoice::ArcDown => Some(Deformation::Arc { bend_deg: -90.0 }),
            DeformChoice::Bulge => Some(Deformation::Envelope(Envelope::bulge(0.15))),
            DeformChoice::Arch => Some(Deformation::Envelope(Envelope::arch(0.2))),
            DeformChoice::Taper => Some(Deformation::Envelope(Envelope::taper(0.15))),
            DeformChoice::Wave => Some(Deformation::Flow(FlowField::wave(5.0, 1.0))),
            DeformChoice::None | DeformChoice::Custom => None,
        }
    }
}

impl RingChoice {
    /// The preset's ornament: a ring fitted to the drawing, so many Widths wide.
    pub fn ornament(self) -> Option<Ornament> {
        let w = match self {
            RingChoice::Fine => 0.5,
            RingChoice::Ribbon => 1.0,
            RingChoice::Bold => 1.5,
            RingChoice::None | RingChoice::Custom => return None,
        };
        Some(Ornament::Ring(Ring { width: Quantity::width(w), ..Ring::default() }))
    }
}

/// The taper choice a Style shows.
pub fn taper_of(s: &Style) -> TaperChoice {
    match s.variable_width.taper {
        None => TaperChoice::Off,
        t => TaperChoice::ALL.iter().copied().find(|c| c.taper() == t).unwrap_or(TaperChoice::Custom),
    }
}

/// The swell choice a Style shows.
pub fn swell_of(s: &Style) -> SwellChoice {
    match s.variable_width.swell {
        None => SwellChoice::Off,
        w => SwellChoice::ALL.iter().copied().find(|c| c.swell() == w).unwrap_or(SwellChoice::Custom),
    }
}

/// The deformation choice a Style shows.
pub fn deform_of(s: &Style) -> DeformChoice {
    match &s.deformation {
        None => DeformChoice::None,
        d => DeformChoice::ALL.iter().copied().find(|c| c.deformation() == *d).unwrap_or(DeformChoice::Custom),
    }
}

/// The ring choice a Style shows.
pub fn ring_of(s: &Style) -> RingChoice {
    match &s.ornament {
        None => RingChoice::None,
        o => RingChoice::ALL.iter().copied().find(|c| c.ornament() == *o).unwrap_or(RingChoice::Custom),
    }
}
keyed!(FamilyChoice {
    Auto => "auto" / "family-auto",
    TangentBezier => "tangent-bezier" / "family-tangent-bezier",
    ArcLine => "arc-line" / "family-arc-line",
    Biarc => "biarc" / "family-biarc",
});
keyed!(CuspChoice {
    Pointed => "pointed" / "cusp-pointed",
    Round => "round" / "cusp-round",
    Ogee => "ogee" / "cusp-ogee",
    Polygonal => "polygonal" / "cusp-polygonal",
});
keyed!(ColouringChoice {
    Single => "single" / "colouring-single",
    PerStrand => "per-strand" / "colouring-per-strand",
    PerBraid => "per-braid" / "colouring-per-braid",
    Region => "region" / "colouring-region",
    Custom => "custom" / "colouring-custom",
});
keyed!(PaletteChoice {
    OkabeIto => "okabe-ito" / "palette-okabe-ito",
    TolBright => "tol-bright" / "palette-tol-bright",
    HighContrast => "high-contrast" / "palette-high-contrast",
    Greys => "greys" / "palette-greys",
    Custom => "custom" / "palette-custom",
});
keyed!(StrokeChoice {
    Ribbon => "ribbon" / "stroke-ribbon",
    DoubleLine => "double-line" / "stroke-double-line",
    Stacked => "stacked" / "stroke-stacked",
    Centreline => "centreline" / "stroke-centreline",
});

/// The current choices of a Style, for the panel.
pub fn family_of(s: &Style) -> FamilyChoice {
    match s.family {
        None => FamilyChoice::Auto,
        Some(CurveFamily::TangentBezier(_)) => FamilyChoice::TangentBezier,
        Some(CurveFamily::ArcLine(_)) => FamilyChoice::ArcLine,
        Some(CurveFamily::Biarc(_)) => FamilyChoice::Biarc,
    }
}

/// The turn offset of the Tangent Bézier and Biarc families as the panel
/// shows it: `None` for Auto (and for Arc-line, which has none), else the
/// fraction of the edge length; a legacy mm offset shows against the cell.
pub fn meta_offset_of(s: &Style) -> Option<f64> {
    let m = match s.family {
        None => return None,
        Some(CurveFamily::TangentBezier(TbParams { meta_offset, .. })) => meta_offset,
        Some(CurveFamily::Biarc(BiarcParams { meta_offset })) => meta_offset,
        Some(CurveFamily::ArcLine(_)) => return None,
    };
    match m {
        MetaOffset::Auto => None,
        MetaOffset::Ratio(r) => Some(r),
        MetaOffset::Mm(mm) => {
            let cell = resolve(s.cell, &UnitContext::default()).ok().filter(|c| *c > 0.0)?;
            Some(mm / cell)
        }
    }
}

/// True when the Style's family has a turn offset to edit (Auto resolves to
/// Tangent Bézier on screen; Arc-line has a turn radius instead).
pub fn has_meta_offset(s: &Style) -> bool {
    !matches!(s.family, Some(CurveFamily::ArcLine(_)))
}

/// See [`family_of`].
pub fn cusp_of(s: &Style) -> CuspChoice {
    match s.cusp {
        Cusp::Pointed => CuspChoice::Pointed,
        Cusp::Round { .. } => CuspChoice::Round,
        Cusp::Ogee => CuspChoice::Ogee,
        Cusp::Polygonal { .. } => CuspChoice::Polygonal,
    }
}

/// See [`family_of`].
pub fn colouring_of(s: &Style) -> ColouringChoice {
    match s.colouring {
        Colouring::Single(_) => ColouringChoice::Single,
        Colouring::PerStrand { .. } => ColouringChoice::PerStrand,
        Colouring::PerBraid => ColouringChoice::PerBraid,
        Colouring::Region { .. } => ColouringChoice::Region,
        Colouring::Custom { .. } => ColouringChoice::Custom,
    }
}

/// See [`family_of`].
pub fn palette_of(s: &Style) -> PaletteChoice {
    match s.palette {
        Palette::OkabeIto => PaletteChoice::OkabeIto,
        Palette::TolBright => PaletteChoice::TolBright,
        Palette::HighContrast => PaletteChoice::HighContrast,
        Palette::Greys => PaletteChoice::Greys,
        Palette::Custom(_) => PaletteChoice::Custom,
    }
}

/// See [`family_of`].
pub fn stroke_of(s: &Style) -> StrokeChoice {
    match s.stroke {
        StrokeStyle::Ribbon { .. } => StrokeChoice::Ribbon,
        StrokeStyle::DoubleLine { .. } => StrokeChoice::DoubleLine,
        StrokeStyle::Stacked { .. } => StrokeChoice::Stacked,
        StrokeStyle::Centreline { .. } => StrokeChoice::Centreline,
    }
}

/// The outline (Ribbon), edge band (Double line) or innermost outline
/// (Stacked) — the kerb the panel's Outline row edits.
pub fn outline_of(s: &Style) -> Option<Kerb> {
    match &s.stroke {
        StrokeStyle::Ribbon { outline } => *outline,
        StrokeStyle::DoubleLine { kerb, .. } => Some(*kerb),
        StrokeStyle::Stacked { outlines } => outlines.first().copied(),
        StrokeStyle::Centreline { .. } => None,
    }
}

/// The single colour, Region colours or the first custom palette entry, for
/// the colour pickers.
pub fn single_colour_of(s: &Style) -> Rgba {
    match &s.colouring {
        Colouring::Single(c) => *c,
        Colouring::Region { strands, .. } => *strands,
        _ => Rgba::BLACK,
    }
}

/// `#rrggbb` of a colour.
pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// Parses a custom palette: `#rrggbb` (or `rrggbb`) separated by spaces,
/// commas or semicolons; 1–16 colours.
pub fn parse_palette(text: &str) -> Result<Vec<Rgb>, String> {
    let mut out = Vec::new();
    for tok in text.split([' ', ',', ';', '\n', '\t']).filter(|s| !s.is_empty()) {
        let h = if tok.starts_with('#') { tok.to_string() } else { format!("#{tok}") };
        out.push(Rgb::parse_hex(&h).ok_or_else(|| tok.to_string())?);
    }
    if out.is_empty() || out.len() > 16 { Err(text.trim().to_string()) } else { Ok(out) }
}

/// Default kerb (0.15 × Width, black).
fn default_kerb() -> Kerb {
    Kerb { width: Quantity::width(0.15), colour: Paint::Colour(Rgba::BLACK) }
}

/// One Style panel edit.
#[derive(Clone, Debug, PartialEq)]
pub enum StyleEdit {
    /// Ribbon Width.
    Width(Quantity),
    /// Gap.
    Gap(Quantity),
    /// Cell pitch (scale).
    Cell(Quantity),
    /// Curve family (parameters kept when the family does not change).
    Family(FamilyChoice),
    /// The turn offset of the Tangent Bézier and Biarc families as a fraction
    /// of the edge (`None`: Auto); under the Auto family it materialises
    /// Tangent Bézier.
    MetaOffset(Option<f64>),
    /// Where a crossing sits along its edge: on a Grid, from the
    /// even-parity corner Dot of its cell edge (½ is the Pivot; below it the
    /// holes round those Dots shrink and the lobes grow, the carved Solomon's
    /// knot); on a Free graph, from the edge's first vertex.
    Slide(f64),
    /// Cusp (the Round radius / Polygonal count keep their values).
    Cusp(CuspChoice),
    /// Round / Polygonal fillet radius.
    CuspRadius(Quantity),
    /// Polygonal segment count (2–12).
    CuspSegments(u8),
    /// Colouring (Per Strand overrides are kept when re-chosen).
    Colouring(ColouringChoice),
    /// The Single colour (or the Region strand colour).
    SingleColour(Rgba),
    /// Region colours.
    RegionColours(Rgba, Rgba),
    /// Palette.
    Palette(PaletteChoice),
    /// Custom palette colours.
    CustomPalette(Vec<Rgb>),
    /// Stroke style.
    Stroke(StrokeChoice),
    /// Outline on/off (Ribbon).
    OutlineOn(bool),
    /// Outline width.
    OutlineWidth(Quantity),
    /// Outline colour.
    OutlineColour(Rgba),
    /// Centreline line width in mm.
    LineWidth(f64),
    /// Background; `None` = transparent (forces True mode).
    Background(Option<Rgba>),
    /// Construction sheet settings (grey, dots, breaks, bands, cell lines).
    Construction(ConstructionStyle),
    /// Global taper towards Point ends.
    Taper(TaperChoice),
    /// Swell or pinch at Crossings.
    Swell(SwellChoice),
    /// Deformation preset.
    Deform(DeformChoice),
    /// Ornament ring preset.
    Ring(RingChoice),
    /// Ribbon pattern.
    RibbonPattern(PatternChoice),
    /// Region pattern.
    RegionPattern(PatternChoice),
    /// Bevel.
    Bevel(ShadeChoice),
    /// 3D look.
    Depth(ShadeChoice),
    /// Replace the whole Style with a preset's.
    Preset {
        /// Preset name, for the history label.
        name: String,
        /// The Style.
        style: Box<Style>,
    },
    /// Back to the default Style.
    Reset,
}

impl StyleEdit {
    /// The coalescing key: consecutive edits with the same key within 1 s are
    /// one undo entry.
    pub fn field(&self) -> &'static str {
        match self {
            StyleEdit::Width(_) => "style-width",
            StyleEdit::Gap(_) => "style-gap",
            StyleEdit::Cell(_) => "style-cell",
            StyleEdit::Family(_) => "style-family",
            StyleEdit::MetaOffset(_) => "style-meta-offset",
            StyleEdit::Slide(_) => "style-slide",
            StyleEdit::Cusp(_) | StyleEdit::CuspRadius(_) | StyleEdit::CuspSegments(_) => "style-cusp",
            StyleEdit::Colouring(_) | StyleEdit::SingleColour(_) | StyleEdit::RegionColours(..) => "style-colouring",
            StyleEdit::Palette(_) | StyleEdit::CustomPalette(_) => "style-palette",
            StyleEdit::Stroke(_)
            | StyleEdit::OutlineOn(_)
            | StyleEdit::OutlineWidth(_)
            | StyleEdit::OutlineColour(_)
            | StyleEdit::LineWidth(_) => "style-stroke",
            StyleEdit::Background(_) => "style-background",
            StyleEdit::Construction(_) => "style-construction",
            StyleEdit::Taper(_) => "style-taper",
            StyleEdit::Swell(_) => "style-swell",
            StyleEdit::Deform(_) => "style-deformation",
            StyleEdit::Ring(_) => "style-ring",
            StyleEdit::RibbonPattern(_) => "style-ribbon-pattern",
            StyleEdit::RegionPattern(_) => "style-region-pattern",
            StyleEdit::Bevel(_) => "style-bevel",
            StyleEdit::Depth(_) => "style-depth",
            StyleEdit::Preset { .. } | StyleEdit::Reset => "style-preset",
        }
    }

    /// The history label.
    pub fn label(&self, loc: NumLocale) -> Msg {
        let q = |id: &'static str, v: &Quantity| Msg::new(id).arg("value", format_quantity(*v, loc));
        match self {
            StyleEdit::Width(v) => q("history-style-width", v),
            StyleEdit::Gap(v) => q("history-style-gap", v),
            StyleEdit::Cell(v) => q("history-style-cell", v),
            StyleEdit::Family(c) => Msg::new("history-style-family").arg("value", t(c.label_id())),
            StyleEdit::MetaOffset(None) => {
                Msg::new("history-style-meta-offset").arg("value", t("style-meta-offset-auto"))
            }
            StyleEdit::MetaOffset(Some(r)) => {
                Msg::new("history-style-meta-offset").arg("value", format_num(*r, 2, loc))
            }
            StyleEdit::Slide(v) => Msg::new("history-style-slide").arg("value", format_num(*v, 2, loc)),
            StyleEdit::Cusp(c) => Msg::new("history-style-cusp").arg("value", t(c.label_id())),
            StyleEdit::CuspRadius(v) => q("history-style-cusp-radius", v),
            StyleEdit::CuspSegments(n) => Msg::new("history-style-cusp-segments").arg("value", u32::from(*n)),
            StyleEdit::Colouring(c) => Msg::new("history-style-colouring").arg("value", t(c.label_id())),
            StyleEdit::SingleColour(_) | StyleEdit::RegionColours(..) => Msg::new("history-style-colours"),
            StyleEdit::Palette(c) => Msg::new("history-style-palette").arg("value", t(c.label_id())),
            StyleEdit::CustomPalette(v) => Msg::new("history-style-custom-palette").arg("n", v.len()),
            StyleEdit::Stroke(c) => Msg::new("history-style-stroke").arg("value", t(c.label_id())),
            StyleEdit::OutlineOn(_) | StyleEdit::OutlineColour(_) => Msg::new("history-style-outline"),
            StyleEdit::OutlineWidth(v) => q("history-style-outline-width", v),
            StyleEdit::LineWidth(v) => {
                Msg::new("history-style-line-width").arg("value", format!("{} mm", format_num(*v, 3, loc)))
            }
            StyleEdit::Background(_) => Msg::new("history-style-background"),
            StyleEdit::Construction(_) => Msg::new("history-style-construction"),
            StyleEdit::Taper(c) => Msg::new("history-style-taper").arg("value", t(c.label_id())),
            StyleEdit::Swell(c) => Msg::new("history-style-swell").arg("value", t(c.label_id())),
            StyleEdit::Deform(c) => Msg::new("history-style-deformation").arg("value", t(c.label_id())),
            StyleEdit::Ring(c) => Msg::new("history-style-ring").arg("value", t(c.label_id())),
            StyleEdit::RibbonPattern(c) => Msg::new("history-style-ribbon-pattern").arg("value", t(c.label_id())),
            StyleEdit::RegionPattern(c) => Msg::new("history-style-region-pattern").arg("value", t(c.label_id())),
            StyleEdit::Bevel(c) => Msg::new("history-style-bevel").arg("value", t(c.label_id())),
            StyleEdit::Depth(c) => Msg::new("history-style-depth").arg("value", t(c.label_id())),
            StyleEdit::Preset { name, .. } => Msg::new("history-style-preset").arg("name", name.clone()),
            StyleEdit::Reset => Msg::new("history-style-reset"),
        }
    }
}

/// Applies an edit (pure). Edits that do not apply to the current Style
/// (an Outline width with Centreline strokes) return it unchanged.
pub fn apply_edit(style: &Style, edit: &StyleEdit) -> Style {
    let mut s = style.clone();
    match edit {
        StyleEdit::Width(q) => s.width = *q,
        StyleEdit::Gap(q) => s.gap = *q,
        StyleEdit::Cell(q) => s.cell = *q,
        StyleEdit::Family(c) => {
            s.family = match (c, s.family) {
                (FamilyChoice::Auto, _) => None,
                (FamilyChoice::TangentBezier, Some(f @ CurveFamily::TangentBezier(_))) => Some(f),
                (FamilyChoice::TangentBezier, _) => Some(CurveFamily::TangentBezier(TbParams::default())),
                (FamilyChoice::ArcLine, Some(f @ CurveFamily::ArcLine(_))) => Some(f),
                (FamilyChoice::ArcLine, _) => Some(CurveFamily::ArcLine(AlParams::default())),
                (FamilyChoice::Biarc, Some(f @ CurveFamily::Biarc(_))) => Some(f),
                (FamilyChoice::Biarc, _) => Some(CurveFamily::Biarc(BiarcParams::default())),
            }
        }
        StyleEdit::MetaOffset(r) => {
            let m = match r {
                None => MetaOffset::Auto,
                Some(r) => MetaOffset::Ratio(r.clamp(0.0, 0.45)),
            };
            s.family = Some(match s.family {
                Some(CurveFamily::Biarc(_)) => CurveFamily::Biarc(BiarcParams { meta_offset: m }),
                Some(CurveFamily::TangentBezier(tb)) => CurveFamily::TangentBezier(TbParams { meta_offset: m, ..tb }),
                Some(f @ CurveFamily::ArcLine(_)) => f,
                None => CurveFamily::TangentBezier(TbParams { meta_offset: m, ..TbParams::default() }),
            });
        }
        StyleEdit::Slide(v) => s.slide = if v.is_finite() { v.clamp(0.05, 0.95) } else { 0.5 },
        StyleEdit::Cusp(c) => {
            let r = match s.cusp {
                Cusp::Round { r } => r,
                _ => Quantity::cell(0.34),
            };
            s.cusp = match c {
                CuspChoice::Pointed => Cusp::Pointed,
                CuspChoice::Round => Cusp::Round { r },
                CuspChoice::Ogee => Cusp::Ogee,
                CuspChoice::Polygonal => match s.cusp {
                    Cusp::Polygonal { n } => Cusp::Polygonal { n },
                    _ => Cusp::Polygonal { n: 3 },
                },
            }
        }
        StyleEdit::CuspRadius(q) => {
            if let Cusp::Round { r } = &mut s.cusp {
                *r = *q;
            }
        }
        StyleEdit::CuspSegments(n) => {
            if let Cusp::Polygonal { n: m } = &mut s.cusp {
                *m = (*n).clamp(2, 12);
            }
        }
        StyleEdit::Colouring(c) => {
            let single = single_colour_of(&s);
            s.colouring = match (c, &s.colouring) {
                (ColouringChoice::PerStrand, Colouring::PerStrand { .. })
                | (ColouringChoice::Region, Colouring::Region { .. })
                | (ColouringChoice::Custom, _) => s.colouring.clone(),
                (ColouringChoice::Single, _) => Colouring::Single(single),
                (ColouringChoice::PerStrand, _) => Colouring::PerStrand { overrides: BTreeMap::new() },
                (ColouringChoice::PerBraid, _) => Colouring::PerBraid,
                (ColouringChoice::Region, _) => Colouring::Region {
                    a: Rgba(0xe8, 0xe2, 0xd0, 255),
                    b: Rgba(0x3a, 0x5a, 0x40, 255),
                    strands: single,
                },
            }
        }
        StyleEdit::SingleColour(c) => match &mut s.colouring {
            Colouring::Single(x) => *x = *c,
            Colouring::Region { strands, .. } => *strands = *c,
            _ => {}
        },
        StyleEdit::RegionColours(a2, b2) => {
            if let Colouring::Region { a, b, .. } = &mut s.colouring {
                *a = *a2;
                *b = *b2;
            }
        }
        StyleEdit::Palette(c) => {
            s.palette = match c {
                PaletteChoice::OkabeIto => Palette::OkabeIto,
                PaletteChoice::TolBright => Palette::TolBright,
                PaletteChoice::HighContrast => Palette::HighContrast,
                PaletteChoice::Greys => Palette::Greys,
                PaletteChoice::Custom => match &s.palette {
                    Palette::Custom(v) => Palette::Custom(v.clone()),
                    // Start from the current colours.
                    p => Palette::Custom(knotwork_render::palette_colours(p).to_vec()),
                },
            }
        }
        StyleEdit::CustomPalette(v) => {
            if !v.is_empty() {
                s.palette = Palette::Custom(v.clone());
            }
        }
        StyleEdit::Stroke(c) => {
            let kerb = outline_of(&s).unwrap_or_else(default_kerb);
            s.stroke = match (c, &s.stroke) {
                (StrokeChoice::Ribbon, StrokeStyle::Ribbon { .. })
                | (StrokeChoice::DoubleLine, StrokeStyle::DoubleLine { .. })
                | (StrokeChoice::Stacked, StrokeStyle::Stacked { .. })
                | (StrokeChoice::Centreline, StrokeStyle::Centreline { .. }) => s.stroke.clone(),
                (StrokeChoice::Ribbon, _) => StrokeStyle::Ribbon { outline: Some(kerb) },
                (StrokeChoice::DoubleLine, _) => StrokeStyle::DoubleLine {
                    kerb: Kerb { width: Quantity::width(0.2), colour: kerb.colour },
                    separator: Some(Kerb { width: Quantity::mm(0.2), colour: Paint::Background }),
                },
                (StrokeChoice::Stacked, _) => StrokeStyle::Stacked {
                    outlines: vec![kerb, Kerb { width: Quantity::width(0.1), colour: Paint::Background }, kerb],
                },
                (StrokeChoice::Centreline, _) => StrokeStyle::Centreline { width_mm: 0.5 },
            }
        }
        StyleEdit::OutlineOn(on) => {
            if let StrokeStyle::Ribbon { outline } = &mut s.stroke {
                *outline = if *on { Some(outline.unwrap_or_else(default_kerb)) } else { None };
            }
        }
        StyleEdit::OutlineWidth(q) => with_kerb(&mut s, |k| k.width = *q),
        StyleEdit::OutlineColour(c) => with_kerb(&mut s, |k| k.colour = Paint::Colour(*c)),
        StyleEdit::LineWidth(w) => {
            if let StrokeStyle::Centreline { width_mm } = &mut s.stroke
                && w.is_finite()
                && *w > 0.0
            {
                *width_mm = *w;
            }
        }
        StyleEdit::Background(b) => s.background = *b,
        StyleEdit::Construction(c) => s.construction = *c,
        StyleEdit::Taper(c) => {
            if *c != TaperChoice::Custom {
                s.variable_width.taper = c.taper();
            }
        }
        StyleEdit::Swell(c) => {
            if *c != SwellChoice::Custom {
                s.variable_width.swell = c.swell();
            }
        }
        StyleEdit::Deform(c) => {
            if *c != DeformChoice::Custom {
                s.deformation = c.deformation();
            }
        }
        StyleEdit::Ring(c) => {
            if *c != RingChoice::Custom {
                s.ornament = c.ornament();
            }
        }
        StyleEdit::RibbonPattern(c) => {
            if *c != PatternChoice::Custom {
                s.effects.ribbon_pattern = c.pattern(false);
            }
        }
        StyleEdit::RegionPattern(c) => {
            if *c != PatternChoice::Custom {
                s.effects.region_pattern = c.pattern(true);
            }
        }
        StyleEdit::Bevel(c) => {
            if *c != ShadeChoice::Custom {
                s.effects.bevel = c.bevel();
            }
        }
        StyleEdit::Depth(c) => {
            if *c != ShadeChoice::Custom {
                s.effects.depth = c.depth();
            }
        }
        StyleEdit::Preset { style, .. } => s = (**style).clone(),
        StyleEdit::Reset => s = Style::default(),
    }
    s
}

fn with_kerb(s: &mut Style, f: impl FnOnce(&mut Kerb)) {
    match &mut s.stroke {
        StrokeStyle::Ribbon { outline: Some(k) } | StrokeStyle::DoubleLine { kerb: k, .. } => f(k),
        StrokeStyle::Stacked { outlines } => {
            if let Some(k) = outlines.first_mut() {
                f(k);
            }
        }
        _ => {}
    }
}

/// What relative units resolve against for this Style (cell pitch and
/// ribbon Width in mm), for unit conversion in the panel.
pub fn unit_context(s: &Style) -> UnitContext {
    let base = UnitContext::default();
    let cell_mm = resolve(s.cell, &base).ok().filter(|v| *v > 0.0).unwrap_or(10.0);
    let ctx = UnitContext { cell_mm, ..base };
    let width_mm = resolve(s.width, &ctx).ok().filter(|v| *v > 0.0);
    UnitContext { width_mm, ..ctx }
}

/// A preset file id for a user-named preset: `user.<slug>` (ids are lowercase
/// `[a-z0-9_-]` segments).
pub fn preset_slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() { "style".into() } else { slug.into() }
}

/// A user Style preset of `style` named `name` (Save as…), ready for
/// [`knotwork_format::presets::write_style`].
pub fn user_preset(name: &str, style: &Style) -> Preset<Style> {
    let name = name.trim();
    Preset {
        id: format!("user.{}", preset_slug(name)),
        name: if name.is_empty() { "Style".into() } else { name.into() },
        version: "1.0.0".into(),
        description: None,
        author: None,
        licence: None,
        tested_by: Vec::new(),
        values: style.clone(),
        ext: Default::default(),
        values_ext: Default::default(),
    }
}

impl Session {
    /// Applies a Style edit as one undo entry (coalesced with the previous one
    /// on the same field within 1 s). Returns true when the Style changed.
    pub fn edit_style(&mut self, edit: StyleEdit, loc: NumLocale, now_ms: f64) -> bool {
        let before = self.doc.document.style.clone();
        let after = apply_edit(&before, &edit);
        if after == before {
            return false;
        }
        let op = Op::SetStyle { before: Box::new(before), after: Box::new(after) };
        match self.history.dispatch(&mut self.doc, op, edit.label(loc), Some(edit.field()), now_ms) {
            Ok(changed) => {
                if changed {
                    self.ui.notice = None;
                }
                changed
            }
            Err(e) => {
                self.ui.notice = Some(e.to_string());
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::state::{Action, Session};

    #[test]
    fn art_presets_apply_and_read_back() {
        let s = Style::default();
        assert_eq!(
            (taper_of(&s), swell_of(&s), deform_of(&s)),
            (TaperChoice::Off, SwellChoice::Off, DeformChoice::None)
        );
        let mut t = s.clone();
        for c in TaperChoice::ALL.iter().copied().filter(|c| *c != TaperChoice::Custom) {
            t = apply_edit(&t, &StyleEdit::Taper(c));
            assert_eq!(taper_of(&t), c);
        }
        for c in SwellChoice::ALL.iter().copied().filter(|c| *c != SwellChoice::Custom) {
            t = apply_edit(&t, &StyleEdit::Swell(c));
            assert_eq!(swell_of(&t), c);
        }
        for c in DeformChoice::ALL.iter().copied().filter(|c| *c != DeformChoice::Custom) {
            t = apply_edit(&t, &StyleEdit::Deform(c));
            assert_eq!(deform_of(&t), c);
        }
        // A loaded value the presets do not name shows as Custom and is kept.
        t.deformation = Some(Deformation::Arc { bend_deg: 33.0 });
        assert_eq!(deform_of(&t), DeformChoice::Custom);
        assert_eq!(apply_edit(&t, &StyleEdit::Deform(DeformChoice::Custom)), t);
        assert_eq!(ring_of(&s), RingChoice::None);
        for c in RingChoice::ALL.iter().copied().filter(|c| *c != RingChoice::Custom) {
            t = apply_edit(&t, &StyleEdit::Ring(c));
            assert_eq!(ring_of(&t), c);
        }
        t.ornament = Some(Ornament::Ring(Ring { radius: Some(Quantity::cell(5.0)), ..Ring::default() }));
        assert_eq!(ring_of(&t), RingChoice::Custom);
        assert_eq!(apply_edit(&t, &StyleEdit::Ring(RingChoice::Custom)), t);
        t = apply_edit(&t, &StyleEdit::Ring(RingChoice::None));
        assert_eq!(t.ornament, None);
        for c in PatternChoice::ALL.iter().copied().filter(|c| *c != PatternChoice::Custom) {
            t = apply_edit(&t, &StyleEdit::RibbonPattern(c));
            assert_eq!(ribbon_pattern_of(&t), c);
            t = apply_edit(&t, &StyleEdit::RegionPattern(c));
            assert_eq!(region_pattern_of(&t), c);
        }
        for c in ShadeChoice::ALL.iter().copied().filter(|c| *c != ShadeChoice::Custom) {
            t = apply_edit(&t, &StyleEdit::Bevel(c));
            assert_eq!(bevel_of(&t), c);
            t = apply_edit(&t, &StyleEdit::Depth(c));
            assert_eq!(depth_of(&t), c);
        }
        // Every preset lays out.
        let d = knotwork_core::Design::grid(knotwork_core::GridSource::new(3, 2));
        let k = d.weave().unwrap();
        for c in DeformChoice::ALL {
            let st = apply_edit(&s, &StyleEdit::Deform(*c));
            knotwork_geom::layout(
                &k,
                &d,
                &st,
                knotwork_geom::Purpose::Screen,
                &knotwork_geom::LayoutOptions::default(),
            )
            .unwrap();
        }
    }

    #[test]
    fn edits_apply_and_undo_restores() {
        let mut s = Session::default();
        let orig = s.doc.document.style.clone();
        let rev = s.doc.style_rev;
        assert!(s.edit_style(StyleEdit::Width(Quantity::mm(2.5)), NumLocale::Comma, 0.0));
        assert_eq!(s.doc.document.style.width, Quantity::mm(2.5));
        assert!(s.doc.style_rev > rev, "a Style edit bumps style_rev only");
        let design_rev = s.doc.design_rev;
        assert!(s.edit_style(StyleEdit::Cusp(CuspChoice::Round), NumLocale::Comma, 5000.0));
        assert_eq!(s.history.entries().len(), 2);
        assert_eq!(s.history.entries()[0].label.render(), "Width 2,5 mm");
        s.act(Action::Undo, None, 6000.0);
        assert_eq!(s.doc.document.style.cusp, orig.cusp);
        s.act(Action::Undo, None, 6100.0);
        assert_eq!(s.doc.document.style, orig);
        assert_eq!(s.doc.design_rev, design_rev);
        s.act(Action::Redo, None, 6200.0);
        assert_eq!(s.doc.document.style.width, Quantity::mm(2.5));
        // A no-op edit records nothing.
        assert!(!s.edit_style(StyleEdit::Width(Quantity::mm(2.5)), NumLocale::Point, 7000.0));
    }

    #[test]
    fn slider_drag_coalesces_into_one_entry() {
        let mut s = Session::default();
        let orig = s.doc.document.style.clone();
        for (i, v) in [0.31, 0.32, 0.33, 0.34, 0.35].into_iter().enumerate() {
            s.edit_style(StyleEdit::Width(Quantity::cell(v)), NumLocale::Point, i as f64 * 100.0);
        }
        assert_eq!(s.history.entries().len(), 1, "one drag, one entry");
        assert_eq!(s.doc.document.style.width, Quantity::cell(0.35));
        // A different field, or a pause over 1 s, starts a new entry.
        s.edit_style(StyleEdit::Gap(Quantity::width(0.4)), NumLocale::Point, 500.0);
        s.edit_style(StyleEdit::Width(Quantity::cell(0.4)), NumLocale::Point, 3000.0);
        assert_eq!(s.history.entries().len(), 3);
        s.act(Action::Jump(0), None, 4000.0);
        assert_eq!(s.doc.document.style, orig);
    }

    #[test]
    fn choices_round_trip_and_keep_parameters() {
        let st = Style::default();
        for c in StrokeChoice::ALL {
            let s = apply_edit(&st, &StyleEdit::Stroke(*c));
            assert_eq!(stroke_of(&s), *c);
        }
        for c in ColouringChoice::ALL.iter().filter(|c| **c != ColouringChoice::Custom) {
            assert_eq!(colouring_of(&apply_edit(&st, &StyleEdit::Colouring(*c))), *c);
        }
        for c in PaletteChoice::ALL {
            assert_eq!(palette_of(&apply_edit(&st, &StyleEdit::Palette(*c))), *c);
        }
        for c in FamilyChoice::ALL {
            assert_eq!(family_of(&apply_edit(&st, &StyleEdit::Family(*c))), *c);
        }
        // The turn offset: a ratio of the edge; Auto clears it; under the Auto
        // family it materialises Tangent Bézier; Arc-line has none.
        assert_eq!(meta_offset_of(&st), None);
        let m = apply_edit(&st, &StyleEdit::MetaOffset(Some(0.3)));
        assert_eq!(family_of(&m), FamilyChoice::TangentBezier);
        assert_eq!(meta_offset_of(&m), Some(0.3));
        let m = apply_edit(&m, &StyleEdit::Family(FamilyChoice::Biarc));
        let m = apply_edit(&m, &StyleEdit::MetaOffset(Some(0.9)));
        assert_eq!(meta_offset_of(&m), Some(0.45), "clamped");
        assert_eq!(meta_offset_of(&apply_edit(&m, &StyleEdit::MetaOffset(None))), None);
        let al = apply_edit(&m, &StyleEdit::Family(FamilyChoice::ArcLine));
        assert!(!has_meta_offset(&al));
        assert_eq!(family_of(&apply_edit(&al, &StyleEdit::MetaOffset(Some(0.2)))), FamilyChoice::ArcLine);
        let legacy = Style {
            family: Some(CurveFamily::TangentBezier(TbParams {
                meta_offset: MetaOffset::Mm(2.0),
                ..TbParams::default()
            })),
            ..Style::default()
        };
        assert_eq!(meta_offset_of(&legacy), Some(0.2), "a mm offset shows against the 10 mm cell");
        // The crossing slide: clamped to the edge's interior, ½ by default.
        assert_eq!(st.slide, 0.5);
        assert_eq!(apply_edit(&st, &StyleEdit::Slide(0.3)).slide, 0.3);
        assert_eq!(apply_edit(&st, &StyleEdit::Slide(1.5)).slide, 0.95, "clamped");
        assert_eq!(apply_edit(&st, &StyleEdit::Slide(f64::NAN)).slide, 0.5);
        let r = apply_edit(&st, &StyleEdit::Cusp(CuspChoice::Round));
        let r = apply_edit(&r, &StyleEdit::CuspRadius(Quantity::mm(2.0)));
        let p = apply_edit(&r, &StyleEdit::Cusp(CuspChoice::Pointed));
        assert_eq!(apply_edit(&p, &StyleEdit::Cusp(CuspChoice::Round)).cusp, Cusp::Round { r: Quantity::cell(0.34) });
        assert_eq!(cusp_of(&r), CuspChoice::Round);
        // Outline edits reach the kerb; turning it off and on keeps a default.
        let o = apply_edit(&st, &StyleEdit::OutlineWidth(Quantity::mm(0.4)));
        assert_eq!(outline_of(&o).unwrap().width, Quantity::mm(0.4));
        let off = apply_edit(&o, &StyleEdit::OutlineOn(false));
        assert_eq!(outline_of(&off), None);
        assert!(outline_of(&apply_edit(&off, &StyleEdit::OutlineOn(true))).is_some());
        let custom = apply_edit(&st, &StyleEdit::Palette(PaletteChoice::Custom));
        assert_eq!(custom.palette, Palette::Custom(knotwork_render::palette_colours(&Palette::OkabeIto).to_vec()));
        assert_eq!(apply_edit(&st, &StyleEdit::Background(None)).background, None);
        assert_eq!(apply_edit(&o, &StyleEdit::Reset), Style::default());
    }

    #[test]
    fn custom_palette_parse() {
        assert_eq!(parse_palette("#ff0000, 00ff00;#0000FF"), Ok(vec![Rgb(255, 0, 0), Rgb(0, 255, 0), Rgb(0, 0, 255)]));
        assert_eq!(parse_palette("#ff00"), Err("#ff00".into()));
        assert!(parse_palette("  ").is_err());
        assert_eq!(hex(Rgb(1, 2, 255)), "#0102ff");
    }

    #[test]
    fn presets_load_and_reset() {
        let mut s = Session::default();
        let bold = knotwork_format::presets::bundled_styles().into_iter().find(|p| p.id == "knot.bold").unwrap();
        assert!(s.edit_style(
            StyleEdit::Preset { name: bold.name.clone(), style: Box::new(bold.values.clone()) },
            NumLocale::Point,
            0.0
        ));
        assert_eq!(s.doc.document.style, bold.values);
        assert_eq!(s.history.entries()[0].label.render(), "Style preset Bold");
        // Saving writes a preset that parses back to the same Style.
        let bytes = knotwork_format::presets::write_style(&knotwork_format::presets::Preset {
            id: "user.mine".into(),
            name: "Mine".into(),
            ..bold.clone()
        })
        .unwrap();
        assert_eq!(knotwork_format::presets::parse_style(&bytes).unwrap().values, bold.values);
        assert!(s.edit_style(StyleEdit::Reset, NumLocale::Point, 5000.0));
        assert_eq!(s.doc.document.style, Style::default());
        // A user preset of the current Style round-trips through the file format.
        let mine = user_preset("  Ingrid's Bold #2 ", &bold.values);
        assert_eq!(mine.id, "user.ingrid-s-bold-2");
        assert_eq!(mine.name, "Ingrid's Bold #2");
        assert!(knotwork_format::presets::is_valid_id(&mine.id));
        let bytes = knotwork_format::presets::write_style(&mine).unwrap();
        assert_eq!(knotwork_format::presets::parse_style(&bytes).unwrap().values, bold.values);
        assert_eq!(preset_slug("!!!"), "style");
        let ctx = unit_context(&Style::default());
        assert!(ctx.cell_mm > 0.0 && ctx.width_mm.is_some());
    }
}
