//! Errors and notices.
//!
//! User-fixable or informational conditions (newer minor version, migration
//! applied, unknown `kind` values, embed conflicts) are [`Notice`]s, never errors.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use knotwork_core::StrandFingerprint;
use semver::Version;

use crate::compact::CompactError;
use crate::version::MigrationError;

/// One problem found by JSON Schema validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaIssue {
    /// JSON Pointer of the offending value in the instance.
    pub path: String,
    /// Human-readable message.
    pub message: String,
    /// JSON Pointer of the schema keyword that failed (what was expected).
    pub expected: String,
}

/// The single error type of this crate.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes are not valid JSON (message from the parser).
    Json(String),
    /// The JSON is not a Knotwork Document (`"format": "knot"` missing).
    NotKnotDocument,
    /// `format_version` is missing or not a semver string.
    BadVersion(String),
    /// The file was written by a newer major version.
    UnsupportedMajor {
        /// The file's version.
        found: Version,
        /// The newest version this build reads.
        supported: Version,
    },
    /// A migration step failed.
    Migration(MigrationError),
    /// JSON Schema validation failed.
    Schema(Vec<SchemaIssue>),
    /// A hard size limit was exceeded.
    Limit {
        /// What was too large.
        what: &'static str,
        /// The limit.
        max: u64,
    },
    /// A value is well-formed JSON but not a valid Document part.
    Invalid {
        /// JSON Pointer-like path of the value.
        path: String,
        /// What is wrong.
        message: String,
    },
    /// A value cannot be written (non-finite or out-of-range number).
    Write(String),
    /// The Design contains a `kind` this build does not know (or Capsules), so no
    /// Knot can be built from it; the Document still opens and saves losslessly.
    Unbuildable {
        /// Path of the unknown part, e.g. `/design/source`.
        path: String,
    },
    /// Compact code error.
    Compact(CompactError),
    /// Embedding error.
    #[cfg(feature = "embed")]
    Embed(crate::embed::EmbedError),
    /// Importer error.
    #[cfg(feature = "import")]
    Import(crate::import::ImportError),
    /// Pattern-pack error.
    Pack(crate::pack::PackError),
}

impl Error {
    pub(crate) fn invalid(path: impl Into<String>, message: impl Into<String>) -> Error {
        Error::Invalid { path: path.into(), message: message.into() }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Json(m) => write!(f, "invalid JSON: {m}"),
            Error::NotKnotDocument => f.write_str("not a Knotwork Document (missing \"format\": \"knot\")"),
            Error::BadVersion(v) => write!(f, "bad format_version {v:?}"),
            Error::UnsupportedMajor { found, supported } => write!(
                f,
                "format_version {found} is newer than this build supports ({supported}); \
                 open it with a version of Knotwork that reads {}.x",
                found.major
            ),
            Error::Migration(e) => write!(f, "migration failed: {e}"),
            Error::Schema(issues) => {
                write!(f, "schema validation failed with {} issue(s)", issues.len())?;
                if let Some(i) = issues.first() {
                    write!(f, "; first at {:?}: {}", i.path, i.message)?;
                }
                Ok(())
            }
            Error::Limit { what, max } => write!(f, "limit exceeded: {what} (max {max})"),
            Error::Invalid { path, message } => write!(f, "invalid value at {path:?}: {message}"),
            Error::Write(m) => write!(f, "cannot write: {m}"),
            Error::Unbuildable { path } => {
                write!(f, "the Design cannot be built: {path:?} uses a kind this version does not know")
            }
            Error::Compact(e) => write!(f, "compact code: {e}"),
            #[cfg(feature = "embed")]
            Error::Embed(e) => write!(f, "embedding: {e}"),
            #[cfg(feature = "import")]
            Error::Import(e) => write!(f, "import: {e}"),
            Error::Pack(e) => write!(f, "pattern pack: {e}"),
        }
    }
}

impl core::error::Error for Error {}

impl From<MigrationError> for Error {
    fn from(e: MigrationError) -> Error {
        Error::Migration(e)
    }
}

impl From<CompactError> for Error {
    fn from(e: CompactError) -> Error {
        Error::Compact(e)
    }
}

/// Something the user or caller should know about; never blocks opening.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Notice {
    /// The file was written by a newer minor version; unknown fields are preserved
    /// and the file is re-stamped with its own (newer) version on save.
    NewerMinor {
        /// The file's version.
        found: Version,
        /// This build's [`FORMAT_VERSION`](crate::FORMAT_VERSION).
        supported: Version,
    },
    /// The file was migrated from an older major version.
    Migrated {
        /// The file's original version.
        from: Version,
        /// The version it was migrated to.
        to: Version,
        /// Number of `_migration_notes` added by the migration.
        notes: usize,
    },
    /// A tagged-union member has a `kind` this build does not know; it is preserved
    /// verbatim and re-emitted on save.
    UnknownKind {
        /// Path of the member, e.g. `/style/curve_family`.
        path: String,
        /// The unknown kind (or `ref`) value.
        kind: String,
    },
    /// Per-strand overrides whose fingerprint matches no Strand (kept, not dropped).
    Orphaned {
        /// The unmatched fingerprints.
        fingerprints: Vec<StrandFingerprint>,
    },
    /// Both SVG carriers verified but carried different Documents; `<metadata>` won.
    EmbedConflict,
    /// The embedded payload exceeded the cap and was not written.
    EmbedSkipped {
        /// Payload size in bytes.
        size: usize,
        /// The cap.
        max: usize,
    },
    /// A Document's preset snapshot (`presets_inline`) and the installed
    /// preset of the same id differ — another `version`, or the same version
    /// with other values — so the snapshot is used and the render does not
    /// change silently.
    PresetVersionDiffers {
        /// The preset kind.
        kind: crate::presets::PresetKind,
        /// The preset id.
        id: String,
        /// The snapshot's version (used).
        snapshot: String,
        /// The installed preset's version (not used).
        installed: String,
    },
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Notice::NewerMinor { found, supported } => {
                write!(f, "written by format {found} (this build writes {supported}); unknown fields are kept")
            }
            Notice::Migrated { from, to, notes } => write!(f, "migrated from {from} to {to} ({notes} note(s))"),
            Notice::UnknownKind { path, kind } => write!(f, "unknown kind {kind:?} at {path:?} kept as-is"),
            Notice::Orphaned { fingerprints } => write!(f, "{} strand override(s) match no Strand", fingerprints.len()),
            Notice::EmbedConflict => f.write_str("embedded carriers disagree; <metadata> used"),
            Notice::EmbedSkipped { size, max } => write!(f, "embedded payload of {size} bytes exceeds {max}; skipped"),
            Notice::PresetVersionDiffers { kind, id, snapshot, installed } if snapshot == installed => write!(
                f,
                "the installed {} preset {id:?} {installed} differs from the Document's copy of the same version; the Document's copy is used",
                kind.as_str()
            ),
            Notice::PresetVersionDiffers { kind, id, snapshot, installed } => write!(
                f,
                "the Document uses {} preset {id:?} {snapshot}, installed is {installed}; the Document's copy is used",
                kind.as_str()
            ),
        }
    }
}
