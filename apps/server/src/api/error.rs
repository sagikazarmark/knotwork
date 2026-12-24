//! Document errors use the same categories and codes as `knotwork --json`. The
//! HTTP layer maps them to response statuses.

use std::fmt;

use serde_json::{Value, json};

/// What went wrong, by who can fix it (the CLI's exit codes 1–4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// A bad argument or option value (CLI exit 1).
    Usage,
    /// The Validation report has errors, or the input cannot be expressed
    /// (CLI exit 2).
    Validation,
    /// The input is unreadable: not a Document, a bad Compact code, an
    /// unbuildable Design (CLI exit 3).
    Input,
    /// A bug, or a Purpose/format this build does not include (CLI exit 4).
    Internal,
}

impl ErrorKind {
    /// The snake_case name (`usage`, `validation`, `input`, `internal`).
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorKind::Usage => "usage",
            ErrorKind::Validation => "validation",
            ErrorKind::Input => "input",
            ErrorKind::Internal => "internal",
        }
    }
}

/// A failed call.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    /// Category.
    pub kind: ErrorKind,
    /// Stable snake_case code, e.g. `bad_compact_code`, `validation_failed`.
    pub code: &'static str,
    /// Human message (English).
    pub message: String,
    /// Structured details (an object; `{}` when there are none). A blocked
    /// export carries its Validation report under `report`.
    pub details: Value,
}

impl Error {
    /// A new error with empty details.
    pub fn new(kind: ErrorKind, code: &'static str, message: impl Into<String>) -> Error {
        Error { kind, code, message: message.into(), details: json!({}) }
    }

    /// A usage error.
    pub fn usage(code: &'static str, message: impl Into<String>) -> Error {
        Error::new(ErrorKind::Usage, code, message)
    }

    /// A validation error.
    pub fn validation(code: &'static str, message: impl Into<String>) -> Error {
        Error::new(ErrorKind::Validation, code, message)
    }

    /// An input error.
    pub fn input(code: &'static str, message: impl Into<String>) -> Error {
        Error::new(ErrorKind::Input, code, message)
    }

    /// An internal error.
    pub fn internal(code: &'static str, message: impl Into<String>) -> Error {
        Error::new(ErrorKind::Internal, code, message)
    }

    /// Attaches details.
    pub fn with_details(mut self, details: Value) -> Error {
        self.details = details;
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}

impl std::error::Error for Error {}

/// Result of a Document operation.
pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn geom(e: knotwork_geom::Error) -> Error {
    use knotwork_geom::Error as E;
    match e {
        E::WidthTooLarge { .. } => Error::validation("style_invalid", format!("cannot lay out: {e}")),
        E::MissingContext(_) | E::NonFinite | E::DegenerateEdge(_) => {
            Error::input("invalid_input", format!("cannot lay out: {e}"))
        }
        _ => Error::internal("layout_failed", format!("cannot lay out: {e}")),
    }
}

pub(crate) fn render(e: knotwork_render::Error) -> Error {
    use knotwork_render::Error as E;
    match e {
        E::RasterTooLarge { .. } => Error::usage("raster_too_large", format!("{e}; lower dpi or cell_mm")),
        E::ViewNotApplicable { .. } | E::EmptyScene => Error::validation("view_not_applicable", e.to_string()),
        _ => Error::internal("render_failed", e.to_string()),
    }
}

pub(crate) fn format(label: &str, e: &knotwork_format::Error) -> Error {
    use knotwork_format::Error as E;
    let code = match e {
        E::UnsupportedMajor { .. } | E::BadVersion(_) => "unsupported_format_version",
        E::NotKnotDocument => "not_a_document",
        E::Json(_) => "invalid_json",
        E::Limit { .. } => "input_too_large",
        _ => "invalid_document",
    };
    Error::input(code, format!("{label}: {e}"))
}

pub(crate) fn weave(e: knotwork_core::Error) -> Error {
    Error::input("invalid_design", format!("cannot build the Design: {e}"))
}
