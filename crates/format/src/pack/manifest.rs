//! `pack.json`, the Pattern-pack manifest.
//!
//! ```jsonc
//! { "format": "knot-pack", "format_version": "1.0.0", "id": "acme.corners", "name": "…",
//!   "version": "1.0.0", "author"?: "", "licence"?: "CC0-1.0", "description"?: "…",
//!   "homepage"?: "https://…", "min_app_version"?: "0.1.0", "content_sha256"?: "<64 hex>",
//!   "languages"?: ["en", "hu"],
//!   "templates"?: [ { "file": "templates/knotted-corner.knot", "id"?: "acme.corners.knotted",
//!                     "title"?: "…", "title_id"?: "…", "description_id"?: "…", "category"?: "corner",
//!                     "tags"?: [], "thumbnail"?: "thumbs/knotted-corner.svg", "repeat"?: 3, "notes"?: "…" } ],
//!   "presets"?:   [ { "file": "presets/leather.style.json" } ],
//!   "lessons"?:   [ { "file": "lessons/default-six-step.lesson.json" } ],
//!   "exercises"?: [ { "file": "exercises/strings-12x9.exercise.json" } ],
//!   "corpus"?:    [ { "file": "corpus/nigg-cross-slab.corpus.json" } ],
//!   "i18n"?:      [ { "lang": "en", "file": "i18n/en/lesson.ftl" } ] }
//! ```
//!
//! A list that is absent (not merely empty) is filled by scanning its
//! conventional folder (see [`crate::pack`]).

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::dto::{Map, is_false};

/// The manifest's `format` value.
pub const PACK_FORMAT: &str = "knot-pack";

/// The manifest file name at the pack root.
pub const MANIFEST: &str = "pack.json";

/// The `pack.json` file shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PackManifest"))]
pub struct PackManifestDto {
    /// Always `"knot-pack"`.
    #[cfg_attr(feature = "schemars", schemars(extend("const" = "knot-pack")))]
    pub format: String,
    /// Pack format version (`1.x.y`).
    pub format_version: String,
    /// `vendor.name` or `vendor.collection.name`, lowercase `[a-z0-9_-]` segments.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^[a-z0-9_-]+(\.[a-z0-9_-]+)+$")))]
    pub id: String,
    /// Display name.
    pub name: String,
    /// The pack's own semver.
    pub version: String,
    /// Author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Licence as an SPDX expression (`CC0-1.0`, `CC-BY-4.0`); needed to share
    /// the pack. `license` is read as a synonym.
    #[serde(default, alias = "license", skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The author's page for the pack (informational; Knotwork never fetches it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    /// The oldest Knotwork version the pack is meant for (semver); older builds
    /// still read it and warn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_app_version: Option<String>,
    /// SHA-256 of the canonical file list (64 lowercase hex digits), written
    /// by `knotwork pack build` (`pack::content_hash`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^[0-9a-f]{64}$")))]
    pub content_sha256: Option<String>,
    /// Languages every message id must resolve in; empty = `["en"]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    /// Template Documents; absent = scan `templates/*.knot`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub templates: Option<Vec<TemplateEntryDto>>,
    /// Preset files; absent = scan `presets/*.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presets: Option<Vec<FileEntryDto>>,
    /// Lesson flows; absent = scan `lessons/*.lesson.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lessons: Option<Vec<FileEntryDto>>,
    /// Exercises; absent = scan `exercises/*.exercise.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercises: Option<Vec<FileEntryDto>>,
    /// Corpus entries; absent = scan `corpus/*.corpus.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpus: Option<Vec<FileEntryDto>>,
    /// Zoomorph glyph files; absent = scan `heads/*.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heads: Option<Vec<FileEntryDto>>,
    /// Fluent message files; absent = scan `i18n/<lang>/*.ftl`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n: Option<Vec<I18nEntryDto>>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// One `templates` entry.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PackTemplateEntry"))]
pub struct TemplateEntryDto {
    /// Path of the `.knot` file, relative to the pack root.
    pub file: String,
    /// Template id; absent = `<pack id>.<file stem>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Display title (plain text).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Display title as a Fluent message id (wins over `title` when the UI has it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_id: Option<String>,
    /// Description as a Fluent message id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_id: Option<String>,
    /// Templates-page filter (`plait`, `border`, `corner`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Thumbnail path (regenerated by `knotwork pack thumbs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Repeat length in cells, for strips that can serve as a Border Unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<u32>,
    /// True when the recipe is unverified against its source (shown on the card).
    #[serde(default, skip_serializing_if = "is_false")]
    pub unverified: bool,
    /// Free notes (recipe, provenance).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A `presets`, `lessons`, `exercises` or `corpus` entry.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PackFileEntry"))]
pub struct FileEntryDto {
    /// Path relative to the pack root.
    pub file: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// An `i18n` entry: one Fluent resource of one language.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PackI18nEntry"))]
pub struct I18nEntryDto {
    /// BCP 47 language tag (`en`, `hu`, `cy`).
    pub lang: String,
    /// Path of the `.ftl` file relative to the pack root.
    pub file: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}
