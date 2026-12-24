use core::fmt;

/// The single error type of `knotwork-geom`. Warnings live on the Scene.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The explicit Painted Screen representation does not support these inputs.
    UnsupportedScreenDetail,
    /// A relative unit needs context that is missing (e.g. Stitch without a pitch).
    MissingContext(&'static str),
    /// A computed value is NaN or infinite.
    NonFinite,
    /// The Width is so large that geometry degenerates.
    WidthTooLarge {
        /// Width.
        width_mm: f64,
        /// Cell pitch.
        cell_mm: f64,
    },
    /// An edge of zero length.
    DegenerateEdge(u32),
    /// The requested family is not implemented.
    UnsupportedFamily(&'static str),
    /// Something this release does not support.
    Unsupported(&'static str),
    /// An offset distance is negative or not finite ([`crate::apply_offset`]).
    InvalidOffset {
        /// The requested distance.
        delta_mm: f64,
    },
    /// An offset would close a window or a hole (`δ ≥ ½ · min(gap, narrowest
    /// width)`; [`crate::apply_offset`]).
    OffsetTooLarge {
        /// The requested distance.
        delta_mm: f64,
        /// The largest distance that keeps every window and hole open (to
        /// 1 µm), and below half the Gap when one was given.
        max_mm: f64,
    },
    /// The operation needs a True-mode Scene (stencil geometry).
    NeedsTrueGeometry,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsupportedScreenDetail => {
                write!(f, "Painted Screen detail requires default closed Grid Screen geometry without a custom warp")
            }
            Error::MissingContext(what) => write!(f, "missing unit context: {what}"),
            Error::NonFinite => write!(f, "non-finite geometry"),
            Error::WidthTooLarge { width_mm, cell_mm } => {
                write!(f, "width {width_mm} mm is too large for a {cell_mm} mm cell")
            }
            Error::DegenerateEdge(e) => write!(f, "edge {e} has zero length"),
            Error::UnsupportedFamily(n) => write!(f, "unsupported curve family: {n}"),
            Error::Unsupported(w) => write!(f, "unsupported: {w}"),
            Error::InvalidOffset { delta_mm } => write!(f, "invalid offset {delta_mm} mm"),
            Error::OffsetTooLarge { delta_mm, max_mm } => {
                write!(f, "offset {delta_mm} mm would close a window or hole (largest safe offset {max_mm} mm)")
            }
            Error::NeedsTrueGeometry => write!(f, "stencil geometry needs a True-mode Scene"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}
