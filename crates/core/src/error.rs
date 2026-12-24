use core::fmt;

use crate::{Cell, DartRef, EdgeRef, Pivot};

/// The single error type of `knotwork-core`.
///
/// Validation-type results (Validity, toggle predictions) are values, never
/// errors; an `Error` means the input cannot be turned into a Scaffold.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The Source has no cells or vertices at all.
    EmptySource,
    /// A Pivot that is not an interior Pivot of the Grid (wrong parity, out of range,
    /// or a fixed Pivot of a half row).
    InvalidPivot(Pivot),
    /// A cell outside the Grid.
    InvalidCell(Cell),
    /// An edge reference that does not exist in the Source.
    InvalidEdge(EdgeRef),
    /// A Termination at a dart that does not exist.
    InvalidTermination(DartRef),
    /// A Free graph edge refers to a missing vertex.
    MissingVertex(u32),
    /// The rotation system is not planar (Euler characteristic check failed).
    NonPlanar,
    /// The Source exceeds the supported size.
    SizeLimit {
        /// What exceeded the limit.
        what: &'static str,
        /// The limit.
        max: u64,
    },
    /// A feature that is specified but not implemented in this release.
    Unsupported(&'static str),
    /// Source parameters that do not describe a buildable Source (e.g. a Polar
    /// Source with fewer than 3 sectors).
    InvalidSource(&'static str),
    /// A Capsule id that is not in the Design's library.
    UnknownCapsule(alloc::string::String),
    /// A port that the Capsule does not declare, that is not a stub, or that is
    /// linked to something other than a free stub.
    PortMismatch {
        /// The Capsule.
        capsule: alloc::string::String,
        /// The port.
        port: alloc::string::String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::EmptySource => write!(f, "the source has no cells or vertices"),
            Error::InvalidPivot(p) => write!(f, "({}, {}) is not an interior pivot", p.x, p.y),
            Error::InvalidCell(c) => write!(f, "cell ({}, {}) is outside the grid", c.col, c.row),
            Error::InvalidEdge(e) => write!(f, "edge {e:?} does not exist"),
            Error::InvalidTermination(d) => write!(f, "termination at {d:?} does not exist"),
            Error::MissingVertex(v) => write!(f, "edge refers to missing vertex v{v}"),
            Error::NonPlanar => write!(f, "the rotation system is not planar"),
            Error::SizeLimit { what, max } => write!(f, "{what} exceeds the limit of {max}"),
            Error::Unsupported(what) => write!(f, "unsupported: {what}"),
            Error::InvalidSource(what) => write!(f, "invalid source: {what}"),
            Error::UnknownCapsule(id) => write!(f, "no Capsule {id:?} in the library"),
            Error::PortMismatch { capsule, port } => write!(f, "port {port:?} of Capsule {capsule:?} cannot be joined"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}
