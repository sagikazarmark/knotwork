//! Versioning and the migration registry.
//!
//! Steps operate on `serde_json::Value`, never on DTOs, so a step written today
//! still compiles when the DTOs change. Steps never drop data: anything they cannot
//! map is moved to `_migration_notes`, and no step ever removes a note.

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use semver::{BuildMetadata, Prerelease, Version};
use serde_json::Value;

use crate::document::MigrationNote;
use crate::dto::Map;

/// The baseline format version this build writes: every Document that uses only
/// 1.0 features (Grid and Free Sources) is stamped with it.
pub const FORMAT_VERSION: Version =
    Version { major: 1, minor: 0, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// Format 1.1: the `polar` and `lattice` Source kinds.
pub const FORMAT_VERSION_1_1: Version =
    Version { major: 1, minor: 1, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// Format 1.2: the `border` Source kind, `design.capsules` placements and
/// `design.capsule_library`.
pub const FORMAT_VERSION_1_2: Version =
    Version { major: 1, minor: 2, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// Format 1.3: `style.variable_width` and `style.deformation`.
pub const FORMAT_VERSION_1_3: Version =
    Version { major: 1, minor: 3, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// Format 1.4: `style.effects`.
pub const FORMAT_VERSION_1_4: Version =
    Version { major: 1, minor: 4, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// Format 1.5: the `biarc` Curve family and `meta_offset` as a ratio; a Grid whose
/// crossings are slid off their Pivots.
pub const FORMAT_VERSION_1_5: Version =
    Version { major: 1, minor: 5, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// The newest format version this build reads and writes in full: 1.1 adds the
/// `polar` and `lattice` Source kinds, 1.2 the `border` Source kind,
/// `design.capsules` placements and `design.capsule_library`, 1.3
/// `style.variable_width` and `style.deformation`, 1.4
/// `style.effects`, 1.5 the `biarc` Curve family, 1.6
/// `style.ornament`. A Document is stamped with the smallest version
/// that can hold it ([`required_version`], [`document_version`]), so Grid and
/// Free Documents stay byte-identical to 1.0.
pub const FORMAT_VERSION_SUPPORTED: Version =
    Version { major: 1, minor: 6, patch: 0, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY };

/// The smallest format version that can hold `design`: 1.2.0 for a Border Source
/// or any Capsule (placed or in the library), 1.1.0 for Polar and lattice
/// Sources (also inside library Capsules), else [`FORMAT_VERSION`].
pub fn required_version(design: &knotwork_core::Design) -> Version {
    if matches!(design.source, knotwork_core::Source::Border(_))
        || !design.capsules.is_empty()
        || !design.capsule_library.is_empty()
    {
        return FORMAT_VERSION_1_2;
    }
    match design.source {
        knotwork_core::Source::Polar(_) | knotwork_core::Source::Lattice(_) => FORMAT_VERSION_1_1,
        _ => FORMAT_VERSION,
    }
}

/// The smallest format version that can hold a Style: 1.6.0 with an Ornament,
/// 1.5.0 with the Biarc Curve family or a meta-point offset given
/// as a ratio, 1.4.0 with effects, 1.3.0 with
/// variable width or a deformation, else [`FORMAT_VERSION`].
pub fn style_version(style: &knotwork_geom::Style) -> Version {
    use knotwork_geom::{CurveFamily, MetaOffset};
    let ratio_offset = matches!(
        style.family,
        Some(CurveFamily::TangentBezier(knotwork_geom::TbParams { meta_offset: MetaOffset::Ratio(_), .. }))
    );
    if style.ornament.is_some() {
        FORMAT_VERSION_SUPPORTED
    } else if matches!(style.family, Some(CurveFamily::Biarc(_))) || ratio_offset {
        FORMAT_VERSION_1_5
    } else if !style.effects.is_none() {
        FORMAT_VERSION_1_4
    } else if style.variable_width != knotwork_geom::VariableWidth::default() || style.deformation.is_some() {
        FORMAT_VERSION_1_3
    } else {
        FORMAT_VERSION
    }
}

/// The smallest format version that can hold a Design and its Style: the
/// larger of [`required_version`] and [`style_version`], or 1.5.0 for a Grid
/// whose crossings are slid off their Pivots (`crossing_slide ≠ ½`)
/// — the field is older, but a reader before 1.5 draws such a Grid at ½, so
/// it should say `NewerMinor` rather than show a different picture.
pub fn document_version(design: &knotwork_core::Design, style: &knotwork_geom::Style) -> Version {
    let slid_grid = matches!(design.source, knotwork_core::Source::Grid(_)) && (style.slide - 0.5).abs() > 1e-9;
    let v = required_version(design).max(style_version(style));
    if slid_grid { v.max(FORMAT_VERSION_1_5) } else { v }
}

/// The version a Document is written with: its own when newer than this build
/// supports (kept), else the smallest that can hold it.
pub(crate) fn written_version(doc: &crate::Document) -> Version {
    if doc.format_version > FORMAT_VERSION_SUPPORTED {
        doc.format_version.clone()
    } else {
        document_version(&doc.design, &doc.style)
    }
}

/// The result of migrating a Document's JSON.
#[derive(Clone, Debug, PartialEq)]
pub struct Migrated {
    /// The migrated JSON (with `format_version` updated and notes appended).
    pub json: Value,
    /// Notes added by the step(s).
    pub notes: Vec<MigrationNote>,
}

/// A migration failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MigrationError {
    /// No chain of steps leads from `from` to `to`.
    NoPath {
        /// Start version.
        from: String,
        /// Target version.
        to: String,
    },
    /// A step met JSON it cannot interpret.
    Malformed {
        /// JSON Pointer of the problem.
        path: String,
        /// What is wrong.
        message: String,
    },
}

impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MigrationError::NoPath { from, to } => write!(f, "no migration from {from} to {to}"),
            MigrationError::Malformed { path, message } => write!(f, "{path}: {message}"),
        }
    }
}

impl core::error::Error for MigrationError {}

/// One registered step. `from` names the release line the step reads: for major
/// ≥ 1 every `from.major.x.y`; for `0.y` every `0.y.z` (pre-1.0 minors are majors).
#[derive(Clone, Debug)]
pub struct Migration {
    /// The release line the step reads.
    pub from: Version,
    /// The version the step produces.
    pub to: Version,
    /// The pure transformation.
    pub apply: fn(Value) -> Result<Migrated, MigrationError>,
}

const fn v(major: u64, minor: u64, patch: u64) -> Version {
    Version { major, minor, patch, pre: Prerelease::EMPTY, build: BuildMetadata::EMPTY }
}

static REGISTRY: [Migration; 1] = [Migration { from: v(0, 9, 0), to: v(1, 0, 0), apply: step_0_9_to_1_0 }];

/// The ordered, linear list of migration steps.
pub fn registry() -> &'static [Migration] {
    &REGISTRY
}

/// The compatibility line of a version: `(major, 0)` for ≥ 1, `(0, minor)` before.
pub(crate) fn line(v: &Version) -> (u64, u64) {
    if v.major == 0 { (0, v.minor) } else { (v.major, 0) }
}

/// Applies registered steps from `from` until the version is on `to`'s line.
/// A Document already on that line is returned unchanged (no-op).
pub fn migrate(json: Value, from: &Version, to: &Version) -> Result<Migrated, MigrationError> {
    let mut json = json;
    let mut notes = Vec::new();
    let mut cur = from.clone();
    while line(&cur) != line(to) {
        let step = REGISTRY
            .iter()
            .find(|m| line(&m.from) == line(&cur))
            .ok_or_else(|| MigrationError::NoPath { from: from.to_string(), to: to.to_string() })?;
        let m = (step.apply)(json)?;
        json = m.json;
        if let Value::Object(obj) = &mut json {
            obj.insert("format_version".to_owned(), Value::String(step.to.to_string()));
            if !m.notes.is_empty() {
                let list = obj.entry("_migration_notes").or_insert_with(|| Value::Array(Vec::new()));
                let Value::Array(list) = list else {
                    return Err(MigrationError::Malformed {
                        path: "/_migration_notes".into(),
                        message: "not an array".into(),
                    });
                };
                for n in &m.notes {
                    list.push(serde_json::to_value(n).map_err(|e| MigrationError::Malformed {
                        path: "/_migration_notes".into(),
                        message: e.to_string(),
                    })?);
                }
            }
        }
        notes.extend(m.notes);
        cur = step.to.clone();
    }
    Ok(Migrated { json, notes })
}

fn obj_mut<'a>(v: &'a mut Value, key: &str) -> Option<&'a mut Map> {
    v.get_mut(key).and_then(Value::as_object_mut)
}

/// The synthetic `0.9 → 1.0` step (exercises the machinery; 0.9 was never released):
///
/// * `design.source.size: [cols, rows]` → `cols`, `rows`;
/// * `design.flip_all` → `design.global_flip`;
/// * `style.legacy_glow` has no 1.0 equivalent → `_migration_notes`.
fn step_0_9_to_1_0(mut json: Value) -> Result<Migrated, MigrationError> {
    let note = |path: &str, value: Value, why: &str| MigrationNote {
        from: "0.9.0".into(),
        to: "1.0.0".into(),
        path: path.into(),
        value,
        note: why.into(),
        ext: Map::new(),
    };
    let mut notes = Vec::new();
    if let Some(design) = obj_mut(&mut json, "design") {
        match design.shift_remove("flip_all") {
            Some(flip) if !design.contains_key("global_flip") => {
                design.insert("global_flip".into(), flip);
            }
            Some(flip) => notes.push(note("/design/flip_all", flip, "both flip_all and global_flip were present")),
            None => {}
        }
        if let Some(source) = obj_mut_in(design, "source")
            && let Some(size) = source.shift_remove("size")
        {
            let pair = size.as_array().filter(|a| a.len() == 2).ok_or_else(|| MigrationError::Malformed {
                path: "/design/source/size".into(),
                message: "expected [cols, rows]".into(),
            })?;
            let (c, r) = (pair[0].clone(), pair[1].clone());
            // Keep the 1.0 key order: kind, cols, rows, then the rest.
            let mut out = Map::new();
            if let Some(k) = source.shift_remove("kind") {
                out.insert("kind".into(), k);
            }
            out.insert("cols".into(), c);
            out.insert("rows".into(), r);
            for (k, v) in core::mem::take(source) {
                out.insert(k, v);
            }
            *source = out;
        }
    }
    if let Some(style) = obj_mut(&mut json, "style")
        && let Some(glow) = style.shift_remove("legacy_glow")
    {
        notes.push(note("/style/legacy_glow", glow, "glow effects were removed in 1.0; no Style field replaces them"));
    }
    Ok(Migrated { json, notes })
}

fn obj_mut_in<'a>(m: &'a mut Map, key: &str) -> Option<&'a mut Map> {
    m.get_mut(key).and_then(Value::as_object_mut)
}
