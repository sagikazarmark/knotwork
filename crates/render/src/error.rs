//! The crate's error and warning types.

use alloc::string::String;
use core::fmt;

use knotwork_geom::{Layer, Purpose, Rgb, Role};

/// Why rendering could not produce output. Anything a user can fix without
/// changing the request is a [`Warning`] instead.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// An editor-only Screen representation was supplied to an incompatible View or emitter.
    NeedsFullScene,
    /// The Scene has no items to draw.
    EmptyScene,
    /// The View needs geometry the Scene does not carry (e.g. X-ray without
    /// `UnderHidden` items). Render never computes geometry itself.
    MissingRole {
        /// The View's name.
        view: &'static str,
        /// The missing Role.
        role: Role,
    },
    /// Fabrication mode met a layer without an entry in the `LayerColourMap`.
    MissingLayerColour(Layer),
    /// The View does not apply to this Scene (Construction sheet without
    /// construction data, Stencil preview without Frame/Window items).
    ViewNotApplicable {
        /// The View's name.
        view: &'static str,
        /// The Scene's Purpose.
        purpose: Purpose,
    },
    /// The raster would exceed the pixel limit.
    RasterTooLarge {
        /// Width in px.
        w: u32,
        /// Height in px.
        h: u32,
        /// The limit per side.
        max: u32,
    },
    /// `usvg` rejected the SVG (an internal bug when the SVG is our own).
    SvgParse(String),
    /// The image encoder failed.
    Encode(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NeedsFullScene => {
                f.write_str("this request needs a Full Scene; derive it for the requested Purpose and View")
            }
            Error::EmptyScene => f.write_str("the Scene has nothing to draw"),
            Error::MissingRole { view, role } => write!(f, "the {view} view needs {role:?} items the Scene lacks"),
            Error::MissingLayerColour(layer) => {
                write!(f, "no layer colour for the {layer:?} layer in fabrication mode")
            }
            Error::ViewNotApplicable { view, purpose } => {
                write!(f, "the {view} view does not apply to this Scene ({purpose:?})")
            }
            Error::RasterTooLarge { w, h, max } => write!(f, "raster {w}×{h} px exceeds the {max} px limit"),
            Error::SvgParse(m) => write!(f, "SVG parse error: {m}"),
            Error::Encode(m) => write!(f, "image encoding error: {m}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}

/// A non-fatal finding of rendering, reported in [`DisplayList::warnings`](crate::DisplayList::warnings).
#[derive(Clone, Debug, PartialEq)]
pub enum Warning {
    /// More colours were needed than the palette has; colours wrap.
    PaletteExhausted {
        /// Colours needed.
        needed: usize,
        /// Colours available.
        available: usize,
    },
    /// Two colours that meet are below the contrast minimum (WCAG 2.x).
    LowContrast {
        /// The foreground colour (a strand or kerb).
        a: Rgb,
        /// What it meets (the background or a crossing strand).
        b: Rgb,
        /// `(L1 + 0.05) / (L2 + 0.05)`.
        ratio: f64,
    },
    /// The requested draw mode could not be honoured.
    ModeForced {
        /// Why.
        reason: String,
    },
    /// A colour override names a Strand fingerprint that is not in the Scene.
    OrphanOverride {
        /// The unmatched fingerprint (`"{crossings}:{hash}"`).
        key: String,
    },
    /// Region colouring was requested but the Scene carries no `RegionFill` items.
    NoRegionGeometry,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Warning::PaletteExhausted { needed, available } => {
                write!(f, "palette has {available} colours but {needed} are needed; colours repeat")
            }
            Warning::LowContrast { a, b, ratio } => write!(
                f,
                "low contrast {ratio:.2}:1 between #{:02x}{:02x}{:02x} and #{:02x}{:02x}{:02x}",
                a.0, a.1, a.2, b.0, b.1, b.2
            ),
            Warning::ModeForced { reason } => write!(f, "draw mode forced to True: {reason}"),
            Warning::OrphanOverride { key } => write!(f, "colour override {key} matches no strand"),
            Warning::NoRegionGeometry => f.write_str("region colouring requested but the Scene has no region fills"),
        }
    }
}
