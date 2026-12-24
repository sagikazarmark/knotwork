//! Pattern packs: plain folders of
//! Templates, Presets, lesson flows, exercises, corpus entries and their Fluent
//! messages, shared without tooling.
//!
//! This crate never touches a file system: the platform lists the folder and
//! hands every file to [`read`] as an [`Entry`] (path relative to the pack root,
//! `/`-separated); [`write()`] returns `(path, bytes)` pairs for the platform to
//! write.
//!
//! **Layout** (`pack.json` is the manifest):
//!
//! ```text
//! acme-pack/
//!   pack.json                     manifest (manifest.rs)
//!   README.md  LICENSE            kept verbatim
//!   templates/*.knot              Documents with meta.template = true
//!   presets/*.{style,material,profile,tool}.json
//!   lessons/*.lesson.json         lesson flows
//!   exercises/*.exercise.json     exercises with embedded Documents
//!   corpus/*.corpus.json          corpus entries + their corpus/*.knot designs
//!   i18n/<lang>/*.ftl             Fluent messages for every *_id
//!   heads/*.json                  Zoomorph glyphs (crate::glyph)
//!   thumbs/*.svg  heads/*.knot    kept verbatim
//! ```
//!
//! A list absent from `pack.json` is filled by scanning its conventional folder
//! (direct children, sorted by path). Unknown files are ignored and listed in
//! [`PatternPack::extras`].
//!
//! **Ids** are `vendor.name` or `vendor.collection.name`; every item of
//! one pack — Template, Preset, lesson flow, exercise, corpus entry — shares one
//! id space and must be unique ([`PackError::DuplicateId`]). Across packs
//! [`resolve`] lets a later-loaded pack shadow an earlier one: load the bundled
//! packs first and user packs in the order they were added, and resolution
//! searches user packs latest-first, then bundled.

#[cfg(feature = "archive")]
pub mod archive;
mod edu;
mod manifest;
mod seal;
pub mod sha256;
mod validate;

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use serde_json::Value;

pub use edu::{
    AnswerSource, AnswerValue, BreakName, Checkpoint, Citation, Confidence, CorpusEntry, CorpusRegion, ExerciseDto,
    ExerciseTemplate, FACT_KINDS, HiddenAnswer, HiddenAnswerDto, LessonFlow, LessonStep, LessonSymmetry, MsgId,
    ObjectKind, Prediction, RevealKind, TemplateRef, ValidityKind,
};
pub use manifest::{FileEntryDto, I18nEntryDto, MANIFEST, PACK_FORMAT, PackManifestDto, TemplateEntryDto};
pub use seal::{Integrity, content_hash, integrity, is_junk, seal};
pub use validate::{
    APP_VERSION, IssueSeverity, PackIssue, is_spdx_expression, message_ids, validate_pack, validate_pack_with,
};

use crate::presets::{AnyPreset, is_valid_id, is_valid_preset_id};
use crate::version::line;
use crate::{Document, Error, Layout, write_value};

/// The pack format version this build writes.
pub const PACK_FORMAT_VERSION: &str = "1.0.0";

/// One file of a pack folder, as listed by the platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    /// Path relative to the pack root, `/`-separated (a leading `./` is ignored).
    pub path: &'a str,
    /// The file's bytes; `None` for a directory or a file the platform did not read.
    pub bytes: Option<&'a [u8]>,
}

/// Why a pack cannot be read.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PackError {
    /// No `pack.json` at the root.
    NotAPack,
    /// `pack.json` is not a valid manifest.
    Manifest(String),
    /// A file named by the manifest (or a corpus entry) is not among the entries.
    Missing {
        /// The path.
        path: String,
    },
    /// A file failed to parse.
    File {
        /// The path.
        path: String,
        /// What went wrong.
        error: Box<Error>,
    },
    /// Two items of one pack share an id.
    DuplicateId {
        /// The id.
        id: String,
        /// The first file that defines it.
        first: String,
        /// The second file that defines it.
        second: String,
    },
    /// An item id is not `vendor.name` (lowercase `[a-z0-9_-]` segments).
    BadId {
        /// The file.
        path: String,
        /// The id.
        id: String,
    },
    /// A path in the manifest is absolute or leaves the pack (`..`).
    BadPath {
        /// The path.
        path: String,
    },
    /// A `.knotpack` archive could not be read or written.
    #[cfg(feature = "archive")]
    Archive(archive::ArchiveError),
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackError::NotAPack => write!(f, "not a Pattern pack: no {MANIFEST} at the root"),
            PackError::Manifest(m) => write!(f, "{MANIFEST}: {m}"),
            PackError::Missing { path } => write!(f, "{path}: listed but not found in the pack"),
            PackError::File { path, error } => write!(f, "{path}: {error}"),
            PackError::DuplicateId { id, first, second } => {
                write!(f, "duplicate id {id:?} in {first} and {second}")
            }
            PackError::BadId { path, id } => write!(f, "{path}: bad id {id:?} (want vendor.name)"),
            PackError::BadPath { path } => write!(f, "bad path {path:?}: must be relative and stay in the pack"),
            #[cfg(feature = "archive")]
            PackError::Archive(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for PackError {}

impl From<PackError> for Error {
    fn from(e: PackError) -> Error {
        Error::Pack(e)
    }
}

/// A Template of a pack.
#[derive(Clone, Debug, PartialEq)]
pub struct PackTemplate {
    /// The id (`entry.id`, or `<pack id>.<file stem>`).
    pub id: String,
    /// The manifest entry (synthesised `{ file }` when scanned).
    pub entry: TemplateEntryDto,
    /// The Document.
    pub document: Document,
}

/// A Preset of a pack.
#[derive(Clone, Debug, PartialEq)]
pub struct PackPreset {
    /// The preset's id.
    pub id: String,
    /// The file.
    pub file: String,
    /// The preset.
    pub preset: AnyPreset,
}

/// A lesson flow of a pack.
#[derive(Clone, Debug, PartialEq)]
pub struct PackLesson {
    /// The file.
    pub file: String,
    /// The flow.
    pub flow: LessonFlow,
}

/// An exercise of a pack.
#[derive(Clone, Debug, PartialEq)]
pub struct PackExercise {
    /// The file.
    pub file: String,
    /// The exercise.
    pub exercise: ExerciseTemplate,
}

/// A corpus entry of a pack with its Design.
#[derive(Clone, Debug, PartialEq)]
pub struct PackCorpus {
    /// The `.corpus.json` file.
    pub file: String,
    /// The entry (its `design` is the `.knot` path).
    pub entry: CorpusEntry,
    /// The Document at `entry.design`.
    pub document: Document,
}

/// A Zoomorph glyph of a pack (`heads/*.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct PackGlyph {
    /// The `.json` file.
    pub file: String,
    /// The file as read (written back verbatim in shape).
    pub dto: crate::glyph::GlyphDto,
    /// The validated glyph.
    pub glyph: knotwork_geom::Glyph,
}

/// One Fluent resource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageFile {
    /// Language tag.
    pub lang: String,
    /// The file.
    pub file: String,
    /// The Fluent source.
    pub source: String,
}

/// What an id names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemKind {
    /// A Template.
    Template,
    /// A Preset.
    Preset,
    /// A lesson flow.
    Lesson,
    /// An exercise.
    Exercise,
    /// A corpus entry.
    Corpus,
    /// A Zoomorph glyph (`heads/*.json`).
    Glyph,
}

impl ItemKind {
    /// Lowercase name (`template`, `preset`, `lesson`, `exercise`, `corpus`, `glyph`).
    pub const fn as_str(self) -> &'static str {
        match self {
            ItemKind::Template => "template",
            ItemKind::Preset => "preset",
            ItemKind::Lesson => "lesson",
            ItemKind::Exercise => "exercise",
            ItemKind::Corpus => "corpus",
            ItemKind::Glyph => "glyph",
        }
    }
}

/// A read Pattern pack.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternPack {
    /// `pack.json` as read (lists stay absent when they were absent).
    pub manifest: PackManifestDto,
    /// Templates, in manifest (or path) order.
    pub templates: Vec<PackTemplate>,
    /// Presets.
    pub presets: Vec<PackPreset>,
    /// Lesson flows.
    pub lessons: Vec<PackLesson>,
    /// Exercises.
    pub exercises: Vec<PackExercise>,
    /// Corpus entries.
    pub corpus: Vec<PackCorpus>,
    /// Zoomorph glyphs (`heads/*.json`).
    pub glyphs: Vec<PackGlyph>,
    /// Fluent resources.
    pub messages: Vec<MessageFile>,
    /// Files kept verbatim (README, LICENSE, thumbnails, heads), by path.
    pub files: Vec<(String, Vec<u8>)>,
    /// Unknown files, by path (ignored).
    pub extras: Vec<String>,
}

impl PatternPack {
    /// The pack id.
    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    /// The declared languages (`["en"]` when none are declared).
    pub fn languages(&self) -> Vec<String> {
        if self.manifest.languages.is_empty() { alloc::vec!["en".to_owned()] } else { self.manifest.languages.clone() }
    }

    /// Every item as `(id, kind, index in its list, file)`.
    pub fn items(&self) -> Vec<(&str, ItemKind, usize, &str)> {
        let mut out = Vec::new();
        for (i, t) in self.templates.iter().enumerate() {
            out.push((t.id.as_str(), ItemKind::Template, i, t.entry.file.as_str()));
        }
        for (i, p) in self.presets.iter().enumerate() {
            out.push((p.id.as_str(), ItemKind::Preset, i, p.file.as_str()));
        }
        for (i, l) in self.lessons.iter().enumerate() {
            out.push((l.flow.id.as_str(), ItemKind::Lesson, i, l.file.as_str()));
        }
        for (i, e) in self.exercises.iter().enumerate() {
            out.push((e.exercise.id.as_str(), ItemKind::Exercise, i, e.file.as_str()));
        }
        for (i, c) in self.corpus.iter().enumerate() {
            out.push((c.entry.id.as_str(), ItemKind::Corpus, i, c.file.as_str()));
        }
        for (i, g) in self.glyphs.iter().enumerate() {
            out.push((g.glyph.id.as_str(), ItemKind::Glyph, i, g.file.as_str()));
        }
        out
    }

    /// The Template with this id.
    pub fn template(&self, id: &str) -> Option<&PackTemplate> {
        self.templates.iter().find(|t| t.id == id)
    }

    /// The lesson flow with this id.
    pub fn lesson(&self, id: &str) -> Option<&LessonFlow> {
        self.lessons.iter().map(|l| &l.flow).find(|f| f.id == id)
    }

    /// The exercise with this id.
    pub fn exercise(&self, id: &str) -> Option<&ExerciseTemplate> {
        self.exercises.iter().map(|e| &e.exercise).find(|e| e.id == id)
    }

    /// The glyphs of this pack as a library.
    pub fn glyph_library(&self) -> knotwork_geom::GlyphLibrary {
        let mut lib = knotwork_geom::GlyphLibrary::new();
        for g in &self.glyphs {
            lib.insert(g.glyph.clone());
        }
        lib
    }

    /// The corpus entry with this id.
    pub fn corpus_entry(&self, id: &str) -> Option<&PackCorpus> {
        self.corpus.iter().find(|c| c.entry.id == id)
    }

    /// The Document a lesson step's `design_template` names, in this pack.
    pub fn design_for(&self, template: &str) -> Option<&Document> {
        match TemplateRef::parse(template) {
            TemplateRef::Template(id) => self.template(id).map(|t| &t.document),
            TemplateRef::Corpus(id) => self.corpus_entry(id).map(|c| &c.document),
        }
    }

    /// A verbatim file by path.
    pub fn file(&self, path: &str) -> Option<&[u8]> {
        self.files.iter().find(|(p, _)| p == path).map(|(_, b)| b.as_slice())
    }
}

/// Where [`resolve`] found an id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// Index of the pack in the slice given to [`resolve`].
    pub pack: usize,
    /// What the id names.
    pub kind: ItemKind,
    /// Index in that pack's list for `kind`.
    pub index: usize,
    /// Earlier packs that also define the id and are shadowed (latest first).
    pub shadows: Vec<usize>,
}

/// Resolves `id` across packs in load order (bundled first, then user packs in
/// the order they were loaded): the **last** pack defining it wins, the others
/// are listed as shadowed.
pub fn resolve(packs: &[PatternPack], id: &str) -> Option<Resolved> {
    let mut found: Option<Resolved> = None;
    for (pi, pack) in packs.iter().enumerate().rev() {
        let Some((_, kind, index, _)) = pack.items().into_iter().find(|(i, ..)| *i == id) else {
            continue;
        };
        match &mut found {
            None => found = Some(Resolved { pack: pi, kind, index, shadows: Vec::new() }),
            Some(r) => r.shadows.push(pi),
        }
    }
    found
}

// ───────────────────────────── reading ─────────────────────────────

fn normalise(path: &str) -> String {
    let p = path.replace('\\', "/");
    let mut p = p.as_str();
    while let Some(rest) = p.strip_prefix("./") {
        p = rest;
    }
    p.to_owned()
}

fn check_path(path: &str) -> Result<String, PackError> {
    let p = normalise(path);
    if p.is_empty() || p.starts_with('/') || p.contains(':') || p.split('/').any(|s| s == ".." || s.is_empty()) {
        return Err(PackError::BadPath { path: path.to_owned() });
    }
    Ok(p)
}

struct Files<'a> {
    map: Vec<(String, &'a [u8])>,
    used: BTreeSet<String>,
}

impl<'a> Files<'a> {
    fn new(entries: &[Entry<'a>]) -> Files<'a> {
        let mut map: Vec<(String, &[u8])> =
            entries.iter().filter_map(|e| Some((normalise(e.path), e.bytes?))).collect();
        map.sort_by(|a, b| a.0.cmp(&b.0));
        map.dedup_by(|a, b| a.0 == b.0);
        Files { map, used: BTreeSet::new() }
    }

    fn get(&mut self, path: &str) -> Result<&'a [u8], PackError> {
        let p = check_path(path)?;
        let bytes = self.map.iter().find(|(q, _)| *q == p).map(|(_, b)| *b);
        let bytes = bytes.ok_or(PackError::Missing { path: p.clone() })?;
        self.used.insert(p);
        Ok(bytes)
    }

    /// Direct children of `dir` whose name ends with `suffix`, sorted.
    fn scan(&self, dir: &str, suffix: &str) -> Vec<String> {
        self.map
            .iter()
            .filter_map(|(p, _)| {
                let name = p.strip_prefix(dir)?.strip_prefix('/')?;
                (!name.contains('/') && name.ends_with(suffix) && name.len() > suffix.len()).then(|| p.clone())
            })
            .collect()
    }
}

fn file_error(path: &str, error: Error) -> PackError {
    PackError::File { path: path.to_owned(), error: Box::new(error) }
}

fn json(path: &str, bytes: &[u8]) -> Result<Value, PackError> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let v: Value = serde_json::from_slice(bytes).map_err(|e| file_error(path, Error::Json(e.to_string())))?;
    crate::limits::check_value(&v).map_err(|e| file_error(path, e))?;
    Ok(v)
}

fn stem<'p>(path: &'p str, suffix: &str) -> &'p str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(suffix).unwrap_or(name)
}

fn read_manifest(files: &mut Files<'_>) -> Result<PackManifestDto, PackError> {
    let bytes = files.get(MANIFEST).map_err(|_| PackError::NotAPack)?;
    let v = json(MANIFEST, bytes).map_err(|e| match e {
        PackError::File { error, .. } => PackError::Manifest(error.to_string()),
        e => e,
    })?;
    if v.get("format").and_then(Value::as_str) != Some(PACK_FORMAT) {
        return Err(PackError::Manifest(format!("not a Pattern pack manifest (want \"format\": \"{PACK_FORMAT}\")")));
    }
    let m: PackManifestDto = serde_json::from_value(v).map_err(|e| PackError::Manifest(e.to_string()))?;
    let found = semver::Version::parse(&m.format_version)
        .map_err(|_| PackError::Manifest(format!("bad format_version {:?}", m.format_version)))?;
    let ours = semver::Version::parse(PACK_FORMAT_VERSION).expect("valid version");
    if line(&found) != line(&ours) {
        return Err(PackError::Manifest(format!(
            "format_version {found} is not readable by this build (reads {}.x)",
            ours.major
        )));
    }
    if !is_valid_id(&m.id) {
        return Err(PackError::BadId { path: MANIFEST.to_owned(), id: m.id.clone() });
    }
    Ok(m)
}

fn typed<T: serde::de::DeserializeOwned>(files: &mut Files<'_>, file: &str) -> Result<T, PackError> {
    let bytes = files.get(file)?;
    let value = json(file, bytes)?;
    serde_json::from_value(value).map_err(|e| file_error(file, Error::invalid("", e.to_string())))
}

fn list_or_scan(list: &Option<Vec<FileEntryDto>>, files: &Files<'_>, dir: &str, suffix: &str) -> Vec<String> {
    match list {
        Some(l) => l.iter().map(|e| e.file.clone()).collect(),
        None => files.scan(dir, suffix),
    }
}

/// Every glyph of `packs` (in load order: later packs shadow earlier ones).
pub fn glyph_library(packs: &[PatternPack]) -> knotwork_geom::GlyphLibrary {
    let mut lib = knotwork_geom::GlyphLibrary::new();
    for p in packs {
        for g in &p.glyphs {
            lib.insert(g.glyph.clone());
        }
    }
    lib
}

/// Reads a pack from its files.
pub fn read(entries: &[Entry<'_>]) -> Result<PatternPack, PackError> {
    let mut files = Files::new(entries);
    let manifest = read_manifest(&mut files)?;

    // Templates.
    let template_entries: Vec<TemplateEntryDto> = match &manifest.templates {
        Some(l) => l.clone(),
        None => files
            .scan("templates", ".knot")
            .into_iter()
            .map(|file| TemplateEntryDto { file, ..TemplateEntryDto::default() })
            .collect(),
    };
    let mut templates = Vec::new();
    for entry in template_entries {
        let bytes = files.get(&entry.file)?;
        let document = crate::parse(bytes).map_err(|e| file_error(&entry.file, e))?.document;
        let id = entry.id.clone().unwrap_or_else(|| format!("{}.{}", manifest.id, stem(&entry.file, ".knot")));
        if !is_valid_id(&id) {
            return Err(PackError::BadId { path: entry.file.clone(), id });
        }
        let entry = TemplateEntryDto { file: normalise(&entry.file), ..entry };
        if let Some(t) = &entry.thumbnail {
            check_path(t)?;
        }
        templates.push(PackTemplate { id, entry, document });
    }

    // Presets.
    let mut presets = Vec::new();
    for file in list_or_scan(&manifest.presets, &files, "presets", ".json") {
        let bytes = files.get(&file)?;
        let preset = crate::presets::parse_any(bytes).map_err(|e| file_error(&file, e))?;
        let (kind, id) = match &preset {
            AnyPreset::Style(p) => ("style", p.id.clone()),
            AnyPreset::Material(p) => ("material", p.id.clone()),
            AnyPreset::Profile(p) => ("profile", p.id.clone()),
            AnyPreset::Tool(p) => ("tool", p.id.clone()),
            AnyPreset::Unknown(v) => ("", v.get("id").and_then(Value::as_str).unwrap_or_default().to_owned()),
        };
        if !is_valid_preset_id(kind, &id) {
            return Err(PackError::BadId { path: file, id });
        }
        presets.push(PackPreset { id, file: normalise(&file), preset });
    }

    // Lesson flows, exercises, corpus entries.
    let mut lessons = Vec::new();
    for file in list_or_scan(&manifest.lessons, &files, "lessons", ".lesson.json") {
        let flow: LessonFlow = typed(&mut files, &file)?;
        lessons.push(PackLesson { file: normalise(&file), flow });
    }
    let mut exercises = Vec::new();
    for file in list_or_scan(&manifest.exercises, &files, "exercises", ".exercise.json") {
        let dto: ExerciseDto = typed(&mut files, &file)?;
        let exercise = dto.into_exercise().map_err(|e| file_error(&file, e))?;
        exercises.push(PackExercise { file: normalise(&file), exercise });
    }
    let mut corpus = Vec::new();
    for file in list_or_scan(&manifest.corpus, &files, "corpus", ".corpus.json") {
        let mut entry: CorpusEntry = typed(&mut files, &file)?;
        entry.design = check_path(&entry.design)?;
        let bytes = files.get(&entry.design)?;
        let document = crate::parse(bytes).map_err(|e| file_error(&entry.design, e))?.document;
        corpus.push(PackCorpus { file: normalise(&file), entry, document });
    }
    for (id, kind, _, file) in lessons.iter().map(|l| (&l.flow.id, "lesson", (), &l.file)).chain(
        exercises
            .iter()
            .map(|e| (&e.exercise.id, "exercise", (), &e.file))
            .chain(corpus.iter().map(|c| (&c.entry.id, "corpus", (), &c.file))),
    ) {
        if !is_valid_id(id) {
            return Err(PackError::BadId { path: format!("{file} ({kind})"), id: id.clone() });
        }
    }

    // Zoomorph glyphs.
    let mut glyphs = Vec::new();
    for file in list_or_scan(&manifest.heads, &files, "heads", ".json") {
        let bytes = files.get(&file)?;
        let v = json(&file, bytes)?;
        let dto: crate::glyph::GlyphDto =
            serde_json::from_value(v).map_err(|e| file_error(&file, Error::invalid("", e.to_string())))?;
        let glyph = crate::glyph::glyph_from_dto(&dto).map_err(|e| file_error(&file, e))?;
        glyphs.push(PackGlyph { file: normalise(&file), dto, glyph });
    }

    // Messages.
    let i18n: Vec<(String, String)> = match &manifest.i18n {
        Some(l) => l.iter().map(|e| (e.lang.clone(), e.file.clone())).collect(),
        None => {
            let mut out = Vec::new();
            for (p, _) in &files.map {
                if let Some(rest) = p.strip_prefix("i18n/")
                    && let Some((lang, name)) = rest.split_once('/')
                    && !name.contains('/')
                    && name.ends_with(".ftl")
                {
                    out.push((lang.to_owned(), p.clone()));
                }
            }
            out
        }
    };
    let mut messages = Vec::new();
    for (lang, file) in i18n {
        let bytes = files.get(&file)?;
        let source = core::str::from_utf8(bytes)
            .map_err(|_| file_error(&file, Error::invalid("", "a Fluent file must be UTF-8")))?
            .to_owned();
        messages.push(MessageFile { lang, file: normalise(&file), source });
    }

    // Verbatim files (README, LICENSE, thumbnails, heads) and extras.
    let keep: BTreeSet<String> = templates.iter().filter_map(|t| t.entry.thumbnail.as_deref().map(normalise)).collect();
    let mut kept = Vec::new();
    let mut extras = Vec::new();
    for (p, bytes) in &files.map {
        if is_verbatim(p) || keep.contains(p) {
            kept.push((p.clone(), bytes.to_vec()));
        } else if !files.used.contains(p) {
            extras.push(p.clone());
        }
    }

    let pack =
        PatternPack { manifest, templates, presets, lessons, exercises, corpus, glyphs, messages, files: kept, extras };
    check_unique(&pack)?;
    Ok(pack)
}

/// Files kept verbatim: README, LICENSE, thumbnails, zoomorph heads.
fn is_verbatim(p: &str) -> bool {
    let top = !p.contains('/');
    let upper = p.to_ascii_uppercase();
    (top && (upper.starts_with("README") || upper.starts_with("LICENSE") || upper.starts_with("LICENCE")))
        || (p.starts_with("thumbs/") && p.ends_with(".svg"))
        || (p.starts_with("heads/") && p.ends_with(".knot"))
}

fn check_unique(pack: &PatternPack) -> Result<(), PackError> {
    let items = pack.items();
    for (i, (id, _, _, file)) in items.iter().enumerate() {
        if let Some((_, _, _, first)) = items[..i].iter().find(|(other, ..)| other == id) {
            return Err(PackError::DuplicateId {
                id: (*id).to_owned(),
                first: (*first).to_owned(),
                second: (*file).to_owned(),
            });
        }
    }
    Ok(())
}

// ───────────────────────────── writing ─────────────────────────────

fn pretty(v: &Value) -> Result<Vec<u8>, Error> {
    write_value(v, Layout::Pretty)
}

fn to_json<T: serde::Serialize>(x: &T) -> Result<Value, Error> {
    serde_json::to_value(x).map_err(|e| Error::Write(e.to_string()))
}

/// Writes a pack: `(relative path, bytes)` in a deterministic order (`pack.json`
/// first). Documents, presets and JSON items use the canonical Pretty layout;
/// messages and verbatim files are written as read; extras are not
/// written. Errors only on unwritable numbers.
pub fn write(pack: &PatternPack) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let mut out = Vec::new();
    let mut m = pack.manifest.clone();
    m.ext.sort_keys();
    let mv = serde_json::to_value(&m).map_err(|e| Error::Write(e.to_string()))?;
    out.push((MANIFEST.to_owned(), pretty(&mv)?));
    for t in &pack.templates {
        out.push((t.entry.file.clone(), crate::write(&t.document, Layout::Pretty)?));
    }
    for p in &pack.presets {
        let bytes = match &p.preset {
            AnyPreset::Style(x) => crate::presets::write_style(x)?,
            AnyPreset::Material(x) => crate::presets::write_material(x)?,
            AnyPreset::Profile(x) => crate::presets::write_profile(x)?,
            AnyPreset::Tool(x) => crate::presets::write_tool(x)?,
            AnyPreset::Unknown(v) => pretty(v)?,
        };
        out.push((p.file.clone(), bytes));
    }
    for l in &pack.lessons {
        out.push((l.file.clone(), pretty(&to_json(&l.flow)?)?));
    }
    for e in &pack.exercises {
        out.push((e.file.clone(), pretty(&to_json(&ExerciseDto::from_exercise(&e.exercise)?)?)?));
    }
    for c in &pack.corpus {
        out.push((c.file.clone(), pretty(&to_json(&c.entry)?)?));
        out.push((c.entry.design.clone(), crate::write(&c.document, Layout::Pretty)?));
    }
    for g in &pack.glyphs {
        let mut d = g.dto.clone();
        d.ext.sort_keys();
        out.push((g.file.clone(), crate::glyph::write_dto(&d)?));
    }
    for f in &pack.messages {
        out.push((f.file.clone(), f.source.as_bytes().to_vec()));
    }
    for (p, b) in &pack.files {
        if !out.iter().any(|(q, _)| q == p) {
            out.push((p.clone(), b.clone()));
        }
    }
    Ok(out)
}
