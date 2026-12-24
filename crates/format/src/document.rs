//! The in-memory Document and the format-owned parts of it.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{Design, Knot, StrandFingerprint};
use knotwork_geom::Style;
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Error;
use crate::dto::{Map, StrMap, is_false};

/// The unit a user saves and opens: one Design plus its Style, View and
/// Fabrication settings (`CONTEXT.md`), serialised as `.knot` JSON.
///
/// # Unknown data
///
/// Everything this build does not understand is kept in [`Document::ext`] and
/// re-emitted on save:
///
/// * unknown keys of every object, keyed by the object's *semantic path*
///   ([`Ext::fields`]);
/// * members of tagged unions whose `kind` is unknown, verbatim
///   ([`Ext::unknown`]). While such a member is held, it is written *instead of*
///   the corresponding in-memory field, which holds a fallback (the Style default
///   for Style parts; an empty Free graph for an unknown Source). Editors that
///   replace such a part call [`Ext::clear_unknown`] for its path.
///
/// An unknown `kind` inside `design` (Source, weave mode, a Termination) or any
/// Capsule makes the Design *unbuildable*: [`Document::design`] returns
/// [`Error::Unbuildable`], but `meta` and `style` stay editable and saving
/// round-trips the original.
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    /// The format version the Document is labelled with. Parsing sets it to the
    /// file's (post-migration) version; writing stamps it when it is newer than
    /// [`crate::FORMAT_VERSION_SUPPORTED`], else the smallest version that holds
    /// the Document ([`crate::required_version`]).
    pub format_version: Version,
    /// Informational application version.
    pub app_version: Option<String>,
    /// Creation timestamp (written only when the user enabled dates).
    pub created: Option<String>,
    /// Modification timestamp (written only when the user enabled dates).
    pub modified: Option<String>,
    /// Title, author, licence, notes, tags.
    pub meta: Meta,
    /// The Design.
    pub design: Design,
    /// The Style.
    pub style: Style,
    /// Id of the Style preset the Style values were taken from (`style.preset`).
    pub style_preset: Option<String>,
    /// View state.
    pub view: View,
    /// Editor-only state.
    pub editor: Editor,
    /// Fabrication settings as data (`None` = Purpose Screen, Profile `screen`).
    pub fabrication: Option<FabricationDto>,
    /// Snapshots of referenced presets.
    pub presets_inline: PresetsInline,
    /// Notes left by migrations; never removed by this crate.
    pub migration_notes: Vec<MigrationNote>,
    /// Preserved unknown data.
    pub ext: Ext,
}

impl Document {
    /// A Document holding `design` and `style` with everything else at its default.
    pub fn new(design: Design, style: Style) -> Document {
        Document {
            format_version: crate::document_version(&design, &style),
            app_version: None,
            created: None,
            modified: None,
            meta: Meta::default(),
            design,
            style,
            style_preset: None,
            view: View::default(),
            editor: Editor::default(),
            fabrication: None,
            presets_inline: PresetsInline::default(),
            migration_notes: Vec::new(),
            ext: Ext::default(),
        }
    }

    /// The Design, or [`Error::Unbuildable`] when it contains a `kind` this
    /// build does not know (see the type docs).
    pub fn design(&self) -> Result<&Design, Error> {
        match self.unbuildable_path() {
            Some(path) => Err(Error::Unbuildable { path }),
            None => Ok(&self.design),
        }
    }

    /// The path of the first part that makes the Design unbuildable, if any.
    pub fn unbuildable_path(&self) -> Option<String> {
        self.ext
            .unknown
            .keys()
            .find(|k| {
                // The Design itself, a library Capsule's Design, or a Border's inline Unit.
                k.ends_with("/design/source")
                    || k.ends_with("/design/weave_mode")
                    || k.ends_with("/design/capsules")
                    || k.contains("/design/terminations#")
                    || k.contains("/design/source/unit")
                    || k.contains("/design/source/corner")
            })
            .cloned()
    }

    /// Strand overrides whose fingerprint matches no Strand of `knot`. They are kept
    /// in the Document; the caller reports them as [`crate::Notice::Orphaned`].
    pub fn orphaned_overrides(&self, knot: &Knot) -> Vec<StrandFingerprint> {
        self.design
            .strand_overrides
            .keys()
            .filter(|fp| !knot.strands().iter().any(|s| s.fingerprint == **fp))
            .copied()
            .collect()
    }
}

/// Preserved unknown data (see [`Document`]).
///
/// Paths are JSON-Pointer-like and *semantic*: array members are addressed by
/// their identity rather than their index, so preserved keys stay attached to
/// the right object when the user edits:
///
/// | object | path |
/// |---|---|
/// | root | `""` |
/// | `meta`, `view`, … | carried on the format-owned types themselves |
/// | design / source / overrides | `/design`, `/design/source`, `/design/overrides` |
/// | Free vertex / edge | `/design/source/vertices/v3`, `/design/source/edges/e7` |
/// | edge override | `/design/overrides/edges/2,1` or `/design/overrides/edges/e7` |
/// | strand override | `/design/overrides/strands/<fingerprint>` |
/// | Termination | `/design/terminations/<edge>:<end>:<hand>` (+ `/at`, `/with`) |
/// | Style parts | `/style`, `/style/width`, `/style/stroke/outline/width`, … |
///
/// Unknown union members use the member's path (`/design/source`,
/// `/style/curve_family`, …); unknown Terminations use `/design/terminations#<id>`,
/// Capsules `/design/capsules`, per-vertex overrides `/design/overrides/vertices`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ext {
    /// Unknown keys by object path (never empty maps).
    pub fields: BTreeMap<String, Map>,
    /// Verbatim union members of unknown kind, by path.
    pub unknown: BTreeMap<String, Value>,
}

impl Ext {
    /// True when nothing is preserved.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.unknown.is_empty()
    }

    /// Removes the verbatim unknown members at `path` and below.
    pub fn clear_unknown(&mut self, path: &str) {
        self.unknown.retain(|k, _| !(k == path || k.starts_with(&(path.to_string() + "/"))));
    }

    /// The preserved keys of the object at `path`, sorted bytewise.
    pub(crate) fn fields_at(&self, path: &str) -> Map {
        let mut m = self.fields.get(path).cloned().unwrap_or_default();
        m.sort_keys();
        m
    }

    pub(crate) fn keep(&mut self, path: &str, m: Map) {
        if !m.is_empty() {
            self.fields.insert(path.to_string(), m);
        }
    }

    /// The entries at `from` and below, re-rooted at `to` (nested Designs and
    /// inline Units reuse the converters written for `/design` paths).
    pub(crate) fn rebased(&self, from: &str, to: &str) -> Ext {
        let map = |k: &String| -> Option<String> {
            let rest = k.strip_prefix(from)?;
            (rest.is_empty() || rest.starts_with('/') || rest.starts_with('#')).then(|| format!("{to}{rest}"))
        };
        Ext {
            fields: self.fields.iter().filter_map(|(k, v)| Some((map(k)?, v.clone()))).collect(),
            unknown: self.unknown.iter().filter_map(|(k, v)| Some((map(k)?, v.clone()))).collect(),
        }
    }

    /// Adds every entry of `other`.
    pub(crate) fn absorb(&mut self, other: Ext) {
        self.fields.extend(other.fields);
        self.unknown.extend(other.unknown);
    }
}

fn sorted(mut m: Map) -> Map {
    m.sort_keys();
    m
}

/// `meta`: all fields optional.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Meta {
    /// Title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Author (only if the user typed one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// SPDX id or free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Free notes (importers record their source here).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Source note for historical reconstructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citation: Option<String>,
    /// True when the file is offered as a Template.
    #[serde(default, skip_serializing_if = "is_false")]
    pub template: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Meta {
    /// True when nothing would be written.
    pub fn is_empty(&self) -> bool {
        *self == Meta::default()
    }
    pub(crate) fn normalised(&self) -> Meta {
        Meta { ext: sorted(self.ext.clone()), ..self.clone() }
    }
}

/// A View kind.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ViewKind {
    /// The finished knot.
    #[default]
    Finished,
    /// Centrelines only.
    Skeleton,
    /// Dots, Breaks and bands.
    Construction,
    /// Under passes visible.
    Xray,
    /// Stencil preview.
    StencilPreview,
    /// A kind this build does not know, kept verbatim.
    Unknown(String),
}

impl ViewKind {
    fn as_str(&self) -> &str {
        match self {
            ViewKind::Finished => "finished",
            ViewKind::Skeleton => "skeleton",
            ViewKind::Construction => "construction",
            ViewKind::Xray => "xray",
            ViewKind::StencilPreview => "stencil_preview",
            ViewKind::Unknown(s) => s,
        }
    }
}

impl Serialize for ViewKind {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ViewKind {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(match s.as_str() {
            "finished" => ViewKind::Finished,
            "skeleton" => ViewKind::Skeleton,
            "construction" => ViewKind::Construction,
            "xray" => ViewKind::Xray,
            "stencil_preview" => ViewKind::StencilPreview,
            _ => ViewKind::Unknown(s),
        })
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for ViewKind {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "ViewKind".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "finished | skeleton | construction | xray | stencil_preview (open set)"
        })
    }
}

/// `view`.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct View {
    /// The View.
    #[serde(default)]
    pub kind: ViewKind,
    /// Camera.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    /// Overlay toggles, sorted by name.
    #[serde(default, skip_serializing_if = "StrMap::is_empty")]
    pub show: StrMap<bool>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl View {
    /// True when equal to the default (then omitted from the file).
    pub fn is_default(&self) -> bool {
        *self == View::default()
    }
    pub(crate) fn normalised(&self) -> View {
        let mut v = self.clone();
        v.show.sort();
        v.ext = sorted(v.ext);
        if let Some(c) = &mut v.camera {
            c.ext = sorted(core::mem::take(&mut c.ext));
        }
        v
    }
}

/// `view.camera`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Camera {
    /// Centre in mm.
    pub centre: [crate::dto::Num; 2],
    /// Zoom factor.
    pub zoom: crate::dto::Num,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `editor`: editor-only state that never affects the Knot.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Editor {
    /// Symmetry lock, e.g. `"mirror_4"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symmetry: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Editor {
    /// True when nothing would be written.
    pub fn is_empty(&self) -> bool {
        *self == Editor::default()
    }
    pub(crate) fn normalised(&self) -> Editor {
        Editor { symmetry: self.symmetry.clone(), ext: sorted(self.ext.clone()) }
    }
}

/// `fabrication`: the envelope of fabrication settings, as data (ids, Quantities, string
/// enums). Conversion to `knotwork-fab` types lives in the CLI/app.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Fabrication"))]
pub struct FabricationDto {
    /// Purpose id (`screen`, `print`, `cut_stencil`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// Profile id (bundled ids are bare, e.g. `cricut_12x12`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Material id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    /// Paper settings (kept as data).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<Value>,
    /// Per-Purpose settings keyed by Purpose id, sorted.
    #[serde(default, skip_serializing_if = "StrMap::is_empty")]
    pub specs: StrMap<Value>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl FabricationDto {
    pub(crate) fn normalised(&self) -> FabricationDto {
        let mut f = self.clone();
        f.specs.sort();
        f.ext = sorted(f.ext);
        f
    }
}

/// One inline preset snapshot `{ "version", "values" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct InlinePreset {
    /// The preset's own version.
    pub version: String,
    /// The preset values (Style: the `style` shape; Material/Profile: defined by `knotwork-fab`).
    pub values: Value,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `presets_inline`: snapshots of every referenced preset, by id.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PresetsInline {
    /// Style presets.
    #[serde(default, skip_serializing_if = "StrMap::is_empty")]
    pub styles: StrMap<InlinePreset>,
    /// Material presets.
    #[serde(default, skip_serializing_if = "StrMap::is_empty")]
    pub materials: StrMap<InlinePreset>,
    /// Profile presets.
    #[serde(default, skip_serializing_if = "StrMap::is_empty")]
    pub profiles: StrMap<InlinePreset>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl PresetsInline {
    /// True when nothing would be written.
    pub fn is_empty(&self) -> bool {
        self.styles.is_empty() && self.materials.is_empty() && self.profiles.is_empty() && self.ext.is_empty()
    }
    /// Total number of snapshots.
    pub fn len(&self) -> usize {
        self.styles.len() + self.materials.len() + self.profiles.len()
    }
    /// The snapshot of the `kind` preset `id` (Tools have no snapshots).
    pub fn get(&self, kind: crate::presets::PresetKind, id: &str) -> Option<&InlinePreset> {
        use crate::presets::PresetKind;
        match kind {
            PresetKind::Style => self.styles.get(id),
            PresetKind::Material => self.materials.get(id),
            PresetKind::Profile => self.profiles.get(id),
            PresetKind::Tool => None,
        }
    }
    /// The Style snapshot `id`, parsed.
    pub fn style(&self, id: &str) -> Option<Result<Style, Error>> {
        let p = self.styles.get(id)?;
        Some(crate::convert::style_from_value(p.values.clone(), &alloc::format!("/presets_inline/styles/{id}/values")))
    }
    pub(crate) fn normalised(&self) -> PresetsInline {
        let mut p = self.clone();
        for m in [&mut p.styles, &mut p.materials, &mut p.profiles] {
            m.sort();
            for (_, v) in &mut m.0 {
                v.ext = sorted(core::mem::take(&mut v.ext));
            }
        }
        p.ext = sorted(p.ext);
        p
    }
}

/// One `_migration_notes` entry: data a migration step could not map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct MigrationNote {
    /// Version the step migrated from.
    pub from: String,
    /// Version the step migrated to.
    pub to: String,
    /// JSON Pointer of the unmapped value in the *old* Document.
    pub path: String,
    /// The value, verbatim.
    pub value: Value,
    /// Why it could not be mapped.
    pub note: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}
