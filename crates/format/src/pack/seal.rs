//! The content hash of a Pattern pack and its seal in `pack.json`
//! (`content_sha256`).
//!
//! **Canonical file list.** Every file of the pack except `pack.json` and
//! junk ([`is_junk`]: dot files and folders, `__MACOSX/`, `Thumbs.db`,
//! `desktop.ini`), sorted by `/`-separated path (bytewise), one line per file
//! in `sha256sum`'s format — `<64 hex digits><two spaces><path>\n`. The
//! content hash is the SHA-256 of that text, as 64 lowercase hex digits.
//! `pack.json` is left out because it carries the hash; its own fields are
//! covered by being read and validated.
//!
//! [`seal`] writes the hash into `pack.json`; [`integrity`] checks it. A pack
//! without `content_sha256` is *unsealed* (a working folder), not damaged.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::sha256::{Sha256, hex, sha256};
use super::{MANIFEST, PackError, PackManifestDto};
use crate::{Layout, write_value};

/// True for files that are never part of a pack: dot files and anything in
/// a dot folder, macOS resource forks (`__MACOSX/`), `Thumbs.db`, `desktop.ini`.
pub fn is_junk(path: &str) -> bool {
    path.starts_with("__MACOSX/")
        || path.split('/').any(|s| s.starts_with('.') && s != "." && s != "..")
        || path.rsplit('/').next().is_some_and(|f| f.eq_ignore_ascii_case("thumbs.db") || f == "desktop.ini")
}

/// The content hash of a pack's files (see the module docs).
pub fn content_hash<P: AsRef<str>, B: AsRef<[u8]>>(files: &[(P, B)]) -> String {
    let mut list: Vec<(&str, &[u8])> =
        files.iter().map(|(p, b)| (p.as_ref(), b.as_ref())).filter(|(p, _)| *p != MANIFEST && !is_junk(p)).collect();
    list.sort_by(|a, b| a.0.cmp(b.0));
    let mut h = Sha256::new();
    for (p, b) in list {
        h.update(hex(&sha256(b)).as_bytes());
        h.update(b"  ");
        h.update(p.as_bytes());
        h.update(b"\n");
    }
    hex(&h.finish())
}

/// What [`integrity`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Integrity {
    /// `content_sha256` matches the files.
    Verified {
        /// The hash.
        hash: String,
    },
    /// No `content_sha256` in `pack.json` (a working folder, or an archive
    /// zipped by hand).
    Unsealed {
        /// The hash of the files as they are.
        hash: String,
    },
    /// The files changed after the pack was sealed (damaged, or edited by
    /// hand without `knotwork pack build`).
    Mismatch {
        /// The hash in `pack.json`.
        expected: String,
        /// The hash of the files.
        found: String,
    },
}

impl Integrity {
    /// The hash of the files.
    pub fn hash(&self) -> &str {
        match self {
            Integrity::Verified { hash } | Integrity::Unsealed { hash } => hash,
            Integrity::Mismatch { found, .. } => found,
        }
    }

    /// `verified`, `unsealed` or `mismatch`.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Integrity::Verified { .. } => "verified",
            Integrity::Unsealed { .. } => "unsealed",
            Integrity::Mismatch { .. } => "mismatch",
        }
    }
}

fn manifest_of<P: AsRef<str>, B: AsRef<[u8]>>(files: &[(P, B)]) -> Result<PackManifestDto, PackError> {
    let bytes = files.iter().find(|(p, _)| p.as_ref() == MANIFEST).ok_or(PackError::NotAPack)?.1.as_ref();
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    serde_json::from_slice(bytes).map_err(|e| PackError::Manifest(format!("{e}")))
}

/// Checks `content_sha256` of `pack.json` against the files.
pub fn integrity<P: AsRef<str>, B: AsRef<[u8]>>(files: &[(P, B)]) -> Result<Integrity, PackError> {
    let m = manifest_of(files)?;
    let found = content_hash(files);
    Ok(match m.content_sha256 {
        None => Integrity::Unsealed { hash: found },
        Some(expected) if expected.eq_ignore_ascii_case(&found) => Integrity::Verified { hash: found },
        Some(expected) => Integrity::Mismatch { expected, found },
    })
}

/// Writes the content hash into `pack.json` (rewritten in the canonical
/// Pretty layout, unknown keys kept and sorted) and returns it. Junk files are
/// dropped from `files`.
pub fn seal(files: &mut Vec<(String, Vec<u8>)>) -> Result<String, PackError> {
    files.retain(|(p, _)| !is_junk(p));
    let mut m = manifest_of(files)?;
    let hash = content_hash(files);
    m.content_sha256 = Some(hash.clone());
    m.ext.sort_keys();
    let v = serde_json::to_value(&m).map_err(|e| PackError::Manifest(format!("{e}")))?;
    let bytes = write_value(&v, Layout::Pretty).map_err(|e| PackError::Manifest(format!("{e}")))?;
    for (p, b) in files.iter_mut() {
        if p == MANIFEST {
            *b = bytes.clone();
        }
    }
    Ok(hash)
}
