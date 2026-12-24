//! Preset files: `*.style.json`, `*.material.json`, `*.profile.json`,
//! `*.tool.json`.
//!
//! ```jsonc
//! { "format": "knot-preset", "format_version": "1.0.0", "kind": "style",
//!   "id": "knot.classic", "name": "Classic", "version": "1.0.0",
//!   "description"?, "author"?, "licence"?, "tested_by"?: [...],
//!   "values": { /* the Document "style" shape */ } }
//! ```
//!
//! Style presets are fully typed against `knotwork_geom::Style`; Material and Profile
//! values are typed DTOs ([`MaterialDto`], [`ProfileDto`]) defined by `knotwork-fab`.
//! Bundled Material and Profile ids are bare (`pet_190`, `lightburn`);
//! user ones are `vendor.name`.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::Style;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::convert::{Rx, style_from_dto, style_to_dto};
use crate::document::Ext;
use crate::dto::{Map, StyleDto};
use crate::fab::{MaterialDto, ProfileDto, ToolDto};
use crate::version::line;
use crate::{Error, FORMAT_VERSION, Layout, write_value};

/// The kind of a preset file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresetKind {
    /// A Style.
    Style,
    /// A Material.
    Material,
    /// A Profile.
    Profile,
    /// A Tool.
    Tool,
}

impl PresetKind {
    /// The `kind` string.
    pub const fn as_str(self) -> &'static str {
        match self {
            PresetKind::Style => "style",
            PresetKind::Material => "material",
            PresetKind::Profile => "profile",
            PresetKind::Tool => "tool",
        }
    }
}

/// The file shape of a preset (generic over the `values` DTO).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PresetFileDto<V> {
    /// Always `"knot-preset"`.
    #[cfg_attr(feature = "schemars", schemars(extend("const" = "knot-preset")))]
    pub format: String,
    /// Format version (`1.x.y`).
    pub format_version: String,
    /// `style`, `material` or `profile`.
    pub kind: String,
    /// `vendor.name` or `vendor.collection.name`, lowercase `[a-z0-9_-]` segments.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^[a-z0-9_-]+(\.[a-z0-9_-]+)+$")))]
    pub id: String,
    /// Display name.
    pub name: String,
    /// The preset's own semver.
    pub version: String,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Licence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Calibration records `{ who, date, method, notes }`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tested_by: Vec<Value>,
    /// Kind-specific values.
    pub values: V,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A parsed preset.
#[derive(Clone, Debug, PartialEq)]
pub struct Preset<T> {
    /// Id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// The preset's own version.
    pub version: String,
    /// Description.
    pub description: Option<String>,
    /// Author.
    pub author: Option<String>,
    /// Licence.
    pub licence: Option<String>,
    /// Calibration records, verbatim.
    pub tested_by: Vec<Value>,
    /// The values.
    pub values: T,
    /// Preserved unknown keys of the file object.
    pub ext: Map,
    /// Preserved unknown data inside `values` (paths rooted at `/style`).
    pub values_ext: Ext,
}

/// Any preset file.
#[allow(clippy::large_enum_variant)] // a one-shot parse result
#[derive(Clone, Debug, PartialEq)]
pub enum AnyPreset {
    /// A Style preset.
    Style(Preset<Style>),
    /// A Material preset.
    Material(Preset<MaterialDto>),
    /// A Profile preset.
    Profile(Preset<ProfileDto>),
    /// A Tool preset.
    Tool(Preset<ToolDto>),
    /// A preset of a kind this build does not know, verbatim.
    Unknown(Value),
}

/// True when `id` is a valid preset id (`vendor.name`, lowercase `[a-z0-9_-]`).
pub fn is_valid_id(id: &str) -> bool {
    let mut n = 0;
    for seg in id.split('.') {
        if seg.is_empty()
            || !seg.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        {
            return false;
        }
        n += 1;
    }
    n >= 2
}

/// True when `id` is valid for a preset of `kind`: `vendor.name` for any kind;
/// Material and Profile ids may also be bare (`pet_190`), the spelling of the
/// bundled ones.
pub fn is_valid_preset_id(kind: &str, id: &str) -> bool {
    let bare =
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    is_valid_id(id) || (matches!(kind, "material" | "profile" | "tool") && bare)
}

fn read_file(bytes: &[u8]) -> Result<PresetFileDto<Value>, Error> {
    let value: Value = serde_json::from_slice(bytes).map_err(|e| Error::Json(e.to_string()))?;
    crate::limits::check_value(&value)?;
    if value.get("format").and_then(Value::as_str) != Some("knot-preset") {
        return Err(Error::invalid("/format", "not a Knotwork preset (want \"format\": \"knot-preset\")"));
    }
    let file: PresetFileDto<Value> = serde_json::from_value(value).map_err(|e| Error::invalid("", e.to_string()))?;
    let v = semver::Version::parse(&file.format_version).map_err(|_| Error::BadVersion(file.format_version.clone()))?;
    if line(&v) != line(&FORMAT_VERSION) {
        if v > FORMAT_VERSION {
            return Err(Error::UnsupportedMajor { found: v, supported: FORMAT_VERSION });
        }
        return Err(Error::BadVersion(file.format_version.clone()));
    }
    if !is_valid_preset_id(&file.kind, &file.id) {
        return Err(Error::invalid("/id", alloc::format!("bad preset id {:?}", file.id)));
    }
    Ok(file)
}

fn into_preset<T>(f: PresetFileDto<Value>, values: T, values_ext: Ext) -> Preset<T> {
    Preset {
        id: f.id,
        name: f.name,
        version: f.version,
        description: f.description,
        author: f.author,
        licence: f.licence,
        tested_by: f.tested_by,
        values,
        ext: f.ext,
        values_ext,
    }
}

fn style_preset(f: PresetFileDto<Value>) -> Result<Preset<Style>, Error> {
    let dto: StyleDto =
        serde_json::from_value(f.values.clone()).map_err(|e| Error::invalid("/values", e.to_string()))?;
    let mut rx = Rx::new();
    let style = style_from_dto(dto, &mut rx, "/style")?;
    Ok(into_preset(f, style, rx.ext))
}

/// Parses a Style preset file.
pub fn parse_style(bytes: &[u8]) -> Result<Preset<Style>, Error> {
    let f = read_file(bytes)?;
    if f.kind != "style" {
        return Err(Error::invalid("/kind", alloc::format!("expected a style preset, found {:?}", f.kind)));
    }
    style_preset(f)
}

/// Parses any preset file, dispatching on `kind`.
pub fn parse_any(bytes: &[u8]) -> Result<AnyPreset, Error> {
    let f = read_file(bytes)?;
    match f.kind.as_str() {
        "style" => style_preset(f).map(AnyPreset::Style),
        "material" => typed_preset(f).map(AnyPreset::Material),
        "profile" => typed_preset(f).map(AnyPreset::Profile),
        "tool" => typed_preset(f).map(AnyPreset::Tool),
        _ => Ok(AnyPreset::Unknown(serde_json::to_value(&f).map_err(|e| Error::Write(e.to_string()))?)),
    }
}

/// Writes a Style preset file (Pretty layout).
pub fn write_style(p: &Preset<Style>) -> Result<Vec<u8>, Error> {
    let mut ext = p.ext.clone();
    ext.sort_keys();
    let file = PresetFileDto {
        format: "knot-preset".into(),
        format_version: FORMAT_VERSION.to_string(),
        kind: "style".into(),
        id: p.id.clone(),
        name: p.name.clone(),
        version: p.version.clone(),
        description: p.description.clone(),
        author: p.author.clone(),
        licence: p.licence.clone(),
        tested_by: p.tested_by.clone(),
        values: style_to_dto(&p.values, &p.values_ext, "/style"),
        ext,
    };
    let v = serde_json::to_value(&file).map_err(|e| Error::Write(e.to_string()))?;
    write_value(&v, Layout::Pretty)
}

/// The bundled Style preset files, by file name (`knot.*` ids).
pub const BUNDLED_STYLE_FILES: [(&str, &str); 4] = [
    ("knot.classic.style.json", include_str!("../presets/knot.classic.style.json")),
    ("knot.bold.style.json", include_str!("../presets/knot.bold.style.json")),
    ("knot.dense.style.json", include_str!("../presets/knot.dense.style.json")),
    ("knot.line_art.style.json", include_str!("../presets/knot.line_art.style.json")),
];

/// The bundled Style presets: `knot.classic` (the default Style), `knot.bold`
/// (wider ribbons, heavier outline), `knot.dense` (a close weave: 0.5-cell
/// ribbons, hairline gaps and outlines, turn offset 0.3) and `knot.line_art`
/// (centrelines only).
pub fn bundled_styles() -> Vec<Preset<Style>> {
    BUNDLED_STYLE_FILES
        .iter()
        .map(|(name, json)| parse_style(json.as_bytes()).unwrap_or_else(|e| panic!("bundled preset {name}: {e}")))
        .collect()
}

fn typed_preset<T: serde::de::DeserializeOwned>(f: PresetFileDto<Value>) -> Result<Preset<T>, Error> {
    let values: T = serde_json::from_value(f.values.clone()).map_err(|e| Error::invalid("/values", e.to_string()))?;
    Ok(into_preset(f, values, Ext::default()))
}

fn parse_kind<T: serde::de::DeserializeOwned>(bytes: &[u8], kind: &str) -> Result<Preset<T>, Error> {
    let f = read_file(bytes)?;
    if f.kind != kind {
        return Err(Error::invalid("/kind", alloc::format!("expected a {kind} preset, found {:?}", f.kind)));
    }
    typed_preset(f)
}

/// Parses a Material preset file.
pub fn parse_material(bytes: &[u8]) -> Result<Preset<MaterialDto>, Error> {
    parse_kind(bytes, "material")
}

/// Parses a Profile preset file.
pub fn parse_profile(bytes: &[u8]) -> Result<Preset<ProfileDto>, Error> {
    parse_kind(bytes, "profile")
}

fn write_typed<T: Serialize>(p: &Preset<T>, kind: &str) -> Result<Vec<u8>, Error> {
    let mut ext = p.ext.clone();
    ext.sort_keys();
    let file = PresetFileDto {
        format: "knot-preset".into(),
        format_version: FORMAT_VERSION.to_string(),
        kind: kind.into(),
        id: p.id.clone(),
        name: p.name.clone(),
        version: p.version.clone(),
        description: p.description.clone(),
        author: p.author.clone(),
        licence: p.licence.clone(),
        tested_by: p.tested_by.clone(),
        values: &p.values,
        ext,
    };
    let v = serde_json::to_value(&file).map_err(|e| Error::Write(e.to_string()))?;
    write_value(&v, Layout::Pretty)
}

/// Writes a Material preset file (Pretty layout).
pub fn write_material(p: &Preset<MaterialDto>) -> Result<Vec<u8>, Error> {
    write_typed(p, "material")
}

/// Writes a Profile preset file (Pretty layout).
pub fn write_profile(p: &Preset<ProfileDto>) -> Result<Vec<u8>, Error> {
    write_typed(p, "profile")
}

/// The bundled Material preset files, by file name (bare ids).
/// Their values equal `knotwork_fab::shipped_materials()` (checked in `knotwork-cli`).
pub const BUNDLED_MATERIAL_FILES: &[(&str, &str)] = &[
    ("pet_100.material.json", include_str!("../presets/pet_100.material.json")),
    ("pet_190.material.json", include_str!("../presets/pet_190.material.json")),
    ("pet_250.material.json", include_str!("../presets/pet_250.material.json")),
    ("pet_360.material.json", include_str!("../presets/pet_360.material.json")),
    ("petg_laser.material.json", include_str!("../presets/petg_laser.material.json")),
    ("pp_sheet.material.json", include_str!("../presets/pp_sheet.material.json")),
    ("ldpe_1000.material.json", include_str!("../presets/ldpe_1000.material.json")),
    ("lldpe_1600.material.json", include_str!("../presets/lldpe_1600.material.json")),
    ("lldpe_3200.material.json", include_str!("../presets/lldpe_3200.material.json")),
    ("ply_3.material.json", include_str!("../presets/ply_3.material.json")),
    ("acrylic_3.material.json", include_str!("../presets/acrylic_3.material.json")),
    ("vinyl_adhesive.material.json", include_str!("../presets/vinyl_adhesive.material.json")),
    ("card_diode.material.json", include_str!("../presets/card_diode.material.json")),
    ("silver_925.material.json", include_str!("../presets/silver_925.material.json")),
    ("brass_tin.material.json", include_str!("../presets/brass_tin.material.json")),
    ("pa12_sls.material.json", include_str!("../presets/pa12_sls.material.json")),
    ("resin_sla.material.json", include_str!("../presets/resin_sla.material.json")),
    ("aida_11.material.json", include_str!("../presets/aida_11.material.json")),
    ("aida_14.material.json", include_str!("../presets/aida_14.material.json")),
    ("aida_16.material.json", include_str!("../presets/aida_16.material.json")),
    ("aida_18.material.json", include_str!("../presets/aida_18.material.json")),
];

/// The bundled Profile preset files, by file name (bare ids). Their
/// values equal `knotwork_fab::shipped_profiles()` (checked in `knotwork-cli`).
pub const BUNDLED_PROFILE_FILES: &[(&str, &str)] = &[
    ("screen.profile.json", include_str!("../presets/screen.profile.json")),
    ("print.profile.json", include_str!("../presets/print.profile.json")),
    ("transfer.profile.json", include_str!("../presets/transfer.profile.json")),
    ("thermal_transfer.profile.json", include_str!("../presets/thermal_transfer.profile.json")),
    ("generic_svg.profile.json", include_str!("../presets/generic_svg.profile.json")),
    ("generic_dxf2000.profile.json", include_str!("../presets/generic_dxf2000.profile.json")),
    ("lightburn.profile.json", include_str!("../presets/lightburn.profile.json")),
    ("xtool.profile.json", include_str!("../presets/xtool.profile.json")),
    ("glowforge.profile.json", include_str!("../presets/glowforge.profile.json")),
    ("generic_laser.profile.json", include_str!("../presets/generic_laser.profile.json")),
    ("ponoko.profile.json", include_str!("../presets/ponoko.profile.json")),
    ("cricut_12x12.profile.json", include_str!("../presets/cricut_12x12.profile.json")),
    ("cricut_12x24.profile.json", include_str!("../presets/cricut_12x24.profile.json")),
    ("cricut_knife.profile.json", include_str!("../presets/cricut_knife.profile.json")),
    ("silhouette_svg.profile.json", include_str!("../presets/silhouette_svg.profile.json")),
    ("silhouette_dxf.profile.json", include_str!("../presets/silhouette_dxf.profile.json")),
    ("generic_plotter.profile.json", include_str!("../presets/generic_plotter.profile.json")),
    ("carbide_create.profile.json", include_str!("../presets/carbide_create.profile.json")),
    ("vcarve.profile.json", include_str!("../presets/vcarve.profile.json")),
    ("easel.profile.json", include_str!("../presets/easel.profile.json")),
    ("generic_cnc.profile.json", include_str!("../presets/generic_cnc.profile.json")),
    ("mesh_3mf.profile.json", include_str!("../presets/mesh_3mf.profile.json")),
    ("mesh_stl.profile.json", include_str!("../presets/mesh_stl.profile.json")),
    ("mesh_obj.profile.json", include_str!("../presets/mesh_obj.profile.json")),
    ("chart_pdf.profile.json", include_str!("../presets/chart_pdf.profile.json")),
];

/// The bundled Material presets, in shipping order.
pub fn bundled_materials() -> Vec<Preset<MaterialDto>> {
    BUNDLED_MATERIAL_FILES
        .iter()
        .map(|(name, json)| parse_material(json.as_bytes()).unwrap_or_else(|e| panic!("bundled preset {name}: {e}")))
        .collect()
}

/// The bundled Profile presets, in shipping order.
pub fn bundled_profiles() -> Vec<Preset<ProfileDto>> {
    BUNDLED_PROFILE_FILES
        .iter()
        .map(|(name, json)| parse_profile(json.as_bytes()).unwrap_or_else(|e| panic!("bundled preset {name}: {e}")))
        .collect()
}

/// Parses a Tool preset file.
pub fn parse_tool(bytes: &[u8]) -> Result<Preset<ToolDto>, Error> {
    parse_kind(bytes, "tool")
}

/// Writes a Tool preset file (Pretty layout).
pub fn write_tool(p: &Preset<ToolDto>) -> Result<Vec<u8>, Error> {
    write_typed(p, "tool")
}

/// The bundled Tool preset files, by file name (bare ids). Their values equal
/// `knotwork_fab::shipped_tools()` (checked in `knotwork-cli`).
pub const BUNDLED_TOOL_FILES: &[(&str, &str)] = &[
    ("swivel_knife.tool.json", include_str!("../presets/swivel_knife.tool.json")),
    ("beveller_3.tool.json", include_str!("../presets/beveller_3.tool.json")),
    ("v_tool_60_6.tool.json", include_str!("../presets/v_tool_60_6.tool.json")),
    ("gouge_8.tool.json", include_str!("../presets/gouge_8.tool.json")),
    ("gouge_6.tool.json", include_str!("../presets/gouge_6.tool.json")),
    ("pyrography_pen.tool.json", include_str!("../presets/pyrography_pen.tool.json")),
];

/// The bundled Tool presets, in shipping order.
pub fn bundled_tools() -> Vec<Preset<ToolDto>> {
    BUNDLED_TOOL_FILES
        .iter()
        .map(|(name, json)| parse_tool(json.as_bytes()).unwrap_or_else(|e| panic!("bundled preset {name}: {e}")))
        .collect()
}

// ── the preset version policy ──────────────────────────────────

/// Where the values of a preset a Document refers to come from
/// ([`reconcile`]).
#[derive(Clone, Debug, PartialEq)]
pub enum PresetSource {
    /// The installed preset: there is no snapshot, or the snapshot has the
    /// same version and the same values.
    Installed,
    /// The Document's snapshot (`presets_inline`): its `values`, verbatim.
    Snapshot(Value),
    /// Neither a snapshot nor an installed preset.
    Missing,
}

impl AnyPreset {
    /// The kind (`None` for an unknown kind).
    pub fn kind(&self) -> Option<PresetKind> {
        match self {
            AnyPreset::Style(_) => Some(PresetKind::Style),
            AnyPreset::Material(_) => Some(PresetKind::Material),
            AnyPreset::Profile(_) => Some(PresetKind::Profile),
            AnyPreset::Tool(_) => Some(PresetKind::Tool),
            AnyPreset::Unknown(_) => None,
        }
    }

    /// The id.
    pub fn id(&self) -> &str {
        match self {
            AnyPreset::Style(p) => &p.id,
            AnyPreset::Material(p) => &p.id,
            AnyPreset::Profile(p) => &p.id,
            AnyPreset::Tool(p) => &p.id,
            AnyPreset::Unknown(v) => v.get("id").and_then(Value::as_str).unwrap_or_default(),
        }
    }

    /// The preset's own version.
    pub fn version(&self) -> &str {
        match self {
            AnyPreset::Style(p) => &p.version,
            AnyPreset::Material(p) => &p.version,
            AnyPreset::Profile(p) => &p.version,
            AnyPreset::Tool(p) => &p.version,
            AnyPreset::Unknown(v) => v.get("version").and_then(Value::as_str).unwrap_or_default(),
        }
    }

    /// The display name.
    pub fn name(&self) -> &str {
        match self {
            AnyPreset::Style(p) => &p.name,
            AnyPreset::Material(p) => &p.name,
            AnyPreset::Profile(p) => &p.name,
            AnyPreset::Tool(p) => &p.name,
            AnyPreset::Unknown(v) => v.get("name").and_then(Value::as_str).unwrap_or_default(),
        }
    }

    /// The `values` object as written in a preset file.
    pub fn values_json(&self) -> Result<Value, Error> {
        let w = |e: serde_json::Error| Error::Write(e.to_string());
        match self {
            AnyPreset::Style(p) => serde_json::to_value(style_to_dto(&p.values, &p.values_ext, "/style")).map_err(w),
            AnyPreset::Material(p) => serde_json::to_value(&p.values).map_err(w),
            AnyPreset::Profile(p) => serde_json::to_value(&p.values).map_err(w),
            AnyPreset::Tool(p) => serde_json::to_value(&p.values).map_err(w),
            AnyPreset::Unknown(v) => Ok(v.get("values").cloned().unwrap_or(Value::Null)),
        }
    }

    /// The `presets_inline` snapshot of this preset (`{ version, values }`).
    pub fn snapshot(&self) -> Result<crate::InlinePreset, Error> {
        Ok(crate::InlinePreset { version: self.version().into(), values: self.values_json()?, ext: Map::new() })
    }
}

/// True when two `values` objects of `kind` mean the same preset (compared
/// as typed values, so `1` and `1.0` or key order do not matter).
fn same_values(kind: PresetKind, a: &Value, b: &Value) -> bool {
    fn typed<T: serde::de::DeserializeOwned + PartialEq>(a: &Value, b: &Value) -> Option<bool> {
        Some(serde_json::from_value::<T>(a.clone()).ok()? == serde_json::from_value::<T>(b.clone()).ok()?)
    }
    let r = match kind {
        PresetKind::Style => {
            match (crate::convert::style_from_value(a.clone(), "/a"), crate::convert::style_from_value(b.clone(), "/b"))
            {
                (Ok(x), Ok(y)) => Some(x == y),
                _ => None,
            }
        }
        PresetKind::Material => typed::<MaterialDto>(a, b),
        PresetKind::Profile => typed::<ProfileDto>(a, b),
        PresetKind::Tool => typed::<ToolDto>(a, b),
    };
    r.unwrap_or(a == b)
}

/// Decides which values a Document uses for the preset `id` of `kind` it
/// refers to: the installed preset only when the Document's
/// snapshot has the same `version` and the same values; otherwise the
/// snapshot, with [`crate::Notice::PresetVersionDiffers`] when an installed
/// preset was passed over. `installed` is `(version, values)` of the preset
/// the caller resolved (user packs latest first, then bundled).
pub fn reconcile(
    inline: &crate::PresetsInline,
    kind: PresetKind,
    id: &str,
    installed: Option<(&str, &Value)>,
) -> (PresetSource, Option<crate::Notice>) {
    let Some(snap) = inline.get(kind, id) else {
        return (if installed.is_some() { PresetSource::Installed } else { PresetSource::Missing }, None);
    };
    match installed {
        None => (PresetSource::Snapshot(snap.values.clone()), None),
        Some((version, values)) if version == snap.version && same_values(kind, values, &snap.values) => {
            (PresetSource::Installed, None)
        }
        Some((version, _)) => (
            PresetSource::Snapshot(snap.values.clone()),
            Some(crate::Notice::PresetVersionDiffers {
                kind,
                id: id.into(),
                snapshot: snap.version.clone(),
                installed: version.into(),
            }),
        ),
    }
}
