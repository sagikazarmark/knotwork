#![doc = include_str!("../README.md")]
//!
//! ## API map
//!
//! * [`parse()`] / [`parse_value`] → [`Parsed`] { [`Document`], [`Notice`]s }; [`write()`] with a
//!   [`Layout`]; [`canonical_crc32`]; hard limits in [`limits`];
//! * versioning: [`FORMAT_VERSION`], [`FORMAT_VERSION_SUPPORTED`], [`required_version`],
//!   [`migrate`], [`registry`];
//! * [`compact`]: the Compact code; [`presets`]: Preset files (Style, Material, Profile);
//! * [`glyph`]: Zoomorph glyph files (`heads/*.json`);
//! * [`pack`]: Pattern packs (Templates, Presets, lesson flows, exercises, corpus entries, glyphs);
//! * [`fab`]: Material, Profile and Validation-report DTOs ([`MaterialDto`], [`ProfileDto`], [`ReportDto`]);
//! * [`dto`]: the file-shape types (the JSON contract).
#![cfg_attr(feature = "embed", doc = "* [`embed`]: SVG and PNG carriers.")]
#![cfg_attr(feature = "import", doc = "* [`import`] and [`export`]: other tools' formats.")]
#![cfg_attr(feature = "schemars", doc = "* [`schema`]: JSON Schema generation and validation.")]
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod compact;
mod convert;
mod document;
pub mod dto;
#[cfg(feature = "embed")]
pub mod embed;
mod error;
#[cfg(feature = "import")]
pub mod export;
pub mod fab;
pub mod glyph;
#[cfg(feature = "import")]
pub mod import;
mod json;
pub mod pack;
pub mod presets;
#[cfg(feature = "schemars")]
pub mod schema;
#[cfg(not(feature = "schemars"))]
pub(crate) mod schema {}
mod version;

use alloc::string::ToString;
use alloc::vec::Vec;

use semver::Version;
use serde_json::Value;

pub use convert::{mask_rects, rgba_hex};
pub use document::{
    Camera, Document, Editor, Ext, FabricationDto, InlinePreset, Meta, MigrationNote, PresetsInline, View, ViewKind,
};
pub use dto::DocumentDto;
pub use error::{Error, Notice, SchemaIssue};
pub use fab::{MaterialDto, ProfileDto, ReportDto, ToolDto};
pub use json::{Layout, format_f64, round_f64, write_value};
pub use version::{
    FORMAT_VERSION, FORMAT_VERSION_1_1, FORMAT_VERSION_1_2, FORMAT_VERSION_1_3, FORMAT_VERSION_1_4, FORMAT_VERSION_1_5,
    FORMAT_VERSION_SUPPORTED, Migrated, Migration, MigrationError, document_version, migrate, registry,
    required_version, style_version,
};

/// Hard limits enforced by [`parse`].
pub mod limits {
    use serde_json::Value;

    use crate::Error;

    /// Largest file accepted, in bytes (16 MiB).
    pub const MAX_FILE: usize = 16 * 1024 * 1024;
    /// Largest Grid side in cells.
    pub const MAX_GRID: u32 = 1024;
    /// Most mask rectangles.
    pub const MAX_MASK_RECTS: usize = 65_536;
    /// Most Free-graph vertices.
    pub const MAX_FREE_VERTICES: usize = 100_000;
    /// Most Free-graph edges.
    pub const MAX_FREE_EDGES: usize = 300_000;
    /// Longest string (keys included), in bytes (64 KiB).
    pub const MAX_STRING: usize = 64 * 1024;
    /// Deepest nesting of arrays/objects.
    pub const MAX_DEPTH: usize = 32;
    /// Most `presets_inline` entries.
    pub const MAX_PRESETS_INLINE: usize = 256;

    /// Checks nesting depth and string lengths of a parsed value.
    pub fn check_value(v: &Value) -> Result<(), Error> {
        fn walk(v: &Value, depth: usize) -> Result<(), Error> {
            match v {
                Value::String(s) if s.len() > MAX_STRING => {
                    Err(Error::Limit { what: "string length", max: MAX_STRING as u64 })
                }
                Value::Array(a) => {
                    if depth >= MAX_DEPTH {
                        return Err(Error::Limit { what: "nesting depth", max: MAX_DEPTH as u64 });
                    }
                    a.iter().try_for_each(|x| walk(x, depth + 1))
                }
                Value::Object(m) => {
                    if depth >= MAX_DEPTH {
                        return Err(Error::Limit { what: "nesting depth", max: MAX_DEPTH as u64 });
                    }
                    m.iter().try_for_each(|(k, x)| {
                        if k.len() > MAX_STRING {
                            return Err(Error::Limit { what: "string length", max: MAX_STRING as u64 });
                        }
                        walk(x, depth + 1)
                    })
                }
                _ => Ok(()),
            }
        }
        walk(v, 0)
    }
}

/// The result of [`parse`].
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    /// The Document.
    pub document: Document,
    /// Things the user should know (newer minor, migration, unknown kinds).
    pub notices: Vec<Notice>,
}

/// Parses `.knot` bytes: sniff → limits → migrate → DTO → Document.
pub fn parse(bytes: &[u8]) -> Result<Parsed, Error> {
    if bytes.len() > limits::MAX_FILE {
        return Err(Error::Limit { what: "file size", max: limits::MAX_FILE as u64 });
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let value: Value = serde_json::from_slice(bytes).map_err(|e| Error::Json(e.to_string()))?;
    parse_value(value)
}

/// Reads the `format` and `format_version` of a Document value.
fn sniff(value: &Value) -> Result<Version, Error> {
    if value.get("format").and_then(Value::as_str) != Some("knot") {
        return Err(Error::NotKnotDocument);
    }
    let v = value.get("format_version").and_then(Value::as_str).ok_or_else(|| Error::BadVersion("missing".into()))?;
    Version::parse(v).map_err(|_| Error::BadVersion(v.into()))
}

/// [`parse`] for an already-parsed JSON value.
pub fn parse_value(value: Value) -> Result<Parsed, Error> {
    let found = sniff(&value)?;
    limits::check_value(&value)?;
    let mut notices = Vec::new();
    let (value, version) = if version::line(&found) == version::line(&FORMAT_VERSION) {
        if found.minor > FORMAT_VERSION_SUPPORTED.minor {
            notices.push(Notice::NewerMinor { found: found.clone(), supported: FORMAT_VERSION_SUPPORTED });
        }
        (value, found)
    } else if found > FORMAT_VERSION {
        return Err(Error::UnsupportedMajor { found, supported: FORMAT_VERSION });
    } else {
        let m = migrate(value, &found, &FORMAT_VERSION)?;
        notices.push(Notice::Migrated { from: found, to: FORMAT_VERSION, notes: m.notes.len() });
        (m.json, FORMAT_VERSION)
    };
    let dto: DocumentDto = serde_json::from_value(value).map_err(|e| Error::invalid("", e.to_string()))?;
    let (document, more) = convert::document_from_dto(dto, version)?;
    notices.extend(more);
    Ok(Parsed { document, notices })
}

/// The Document as a JSON value in canonical key order (before number formatting).
pub fn to_value(doc: &Document) -> Result<Value, Error> {
    serde_json::to_value(DocumentDto::from(doc)).map_err(|e| Error::Write(e.to_string()))
}

/// Writes a Document deterministically. Errors only on non-finite or
/// out-of-range numbers.
pub fn write(doc: &Document, layout: Layout) -> Result<Vec<u8>, Error> {
    write_value(&to_value(doc)?, layout)
}

/// CRC-32 (ISO-HDLC) of `write(doc, Canonical)`.
pub fn canonical_crc32(doc: &Document) -> Result<u32, Error> {
    Ok(crc32fast::hash(&write(doc, Layout::Canonical)?))
}

/// Checks the semantic invariants of a JSON value as a Document without building
/// it: same as [`parse_value`] but returns only the error, if any.
pub fn check_value(value: &Value) -> Result<(), Error> {
    parse_value(value.clone()).map(|_| ())
}
