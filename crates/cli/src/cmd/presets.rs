//! `knotwork presets list|show`, and preset lookup for `render --style` and
//! `--profile`/`--material`.
//!
//! Resolution order: user presets from `--presets-dir` shadow the
//! bundled ones; a path to a `*.json` preset file is accepted too.

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_fab::{Material, Paper, Profile, Tool, shipped_papers};
use knotwork_format::fab::GradedDto;
use knotwork_format::presets::{
    AnyPreset, Preset, PresetKind, PresetSource, bundled_materials, bundled_profiles, bundled_styles, bundled_tools,
    parse_any, parse_material, parse_profile, parse_style, parse_tool, reconcile, write_material, write_profile,
    write_style, write_tool,
};
use knotwork_format::{MaterialDto, ProfileDto, ToolDto};
use knotwork_geom::Style;
use serde_json::{Value, json};

use crate::cli::{PresetKindArg, PresetsCmd};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::fabconv::{material_from_preset, profile_from_preset};
use crate::toolconv::tool_from_preset;
use crate::units::num;

/// Purposes as typed on the command line, with what this build does with them.
pub const PURPOSES: [(&str, &str, Option<&str>); 9] = [
    ("screen", "Screen", None),
    ("print", "Print", None),
    ("transfer", "Transfer sheet", None),
    ("stencil", "Cut stencil", Some("check, svg, dxf, preview")),
    ("laser", "Laser", None),
    ("plotter", "Plotter", None),
    ("cnc", "CNC", None),
    ("solid", "Solid", Some("3mf, stl, obj, blender")),
    ("chart", "Chart", Some("pdf, svg, png, txt")),
];

/// A preset file found in the user preset directory.
#[derive(Debug)]
pub struct UserPreset {
    /// File path.
    pub path: PathBuf,
    /// Parsed content.
    pub preset: AnyPreset,
}

/// Reads every `*.json` preset file of the user preset directory, sorted by
/// file name; unreadable files are reported and skipped.
pub fn loose_presets(ctx: &Ctx) -> Vec<UserPreset> {
    let Some(dir) = &ctx.presets_dir else { return Vec::new() };
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            ctx.warn(format!("presets directory {}: {e}", dir.display()));
            return Vec::new();
        }
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        match fs::read(&path).map_err(|e| e.to_string()).and_then(|b| parse_any(&b).map_err(|e| e.to_string())) {
            Ok(preset) => out.push(UserPreset { path, preset }),
            Err(e) => ctx.warn(format!("skipping preset {}: {e}", path.display())),
        }
    }
    out
}

/// The user presets in resolution order: loose files of
/// `--presets-dir` first, then the Presets of the packs installed under
/// `<presets-dir>/packs`, latest-installed first. The first match wins.
pub fn user_presets(ctx: &Ctx) -> Vec<UserPreset> {
    let mut out = loose_presets(ctx);
    for i in super::pack_store::installed_default(ctx).into_iter().rev() {
        for p in i.pack.presets {
            out.push(UserPreset { path: i.dir.join(&p.file), preset: p.preset });
        }
    }
    out
}

/// The installed preset `id` of `kind` (user presets, then bundled) as a
/// generic preset with its source — what the version policy compares a
/// Document's snapshot with.
pub fn installed_preset(ctx: &Ctx, kind: PresetKind, id: &str) -> Option<(AnyPreset, Source)> {
    for u in user_presets(ctx) {
        if u.preset.kind() == Some(kind) && u.preset.id() == id {
            return Some((u.preset, Source::User(u.path)));
        }
    }
    let bundled = match kind {
        PresetKind::Style => bundled_styles().into_iter().find(|p| p.id == id).map(AnyPreset::Style),
        PresetKind::Material => bundled_materials().into_iter().find(|p| p.id == id).map(AnyPreset::Material),
        PresetKind::Profile => bundled_profiles().into_iter().find(|p| p.id == id).map(AnyPreset::Profile),
        PresetKind::Tool => bundled_tools().into_iter().find(|p| p.id == id).map(AnyPreset::Tool),
    };
    bundled.map(|p| (p, Source::Bundled))
}

/// The Document's snapshot `(version, values)` of its `kind` preset `id`
/// when the version policy picks it over the installed preset;
/// `None` = use the installed one (or there is neither). A
/// [`knotwork_format::Notice::PresetVersionDiffers`] is printed as a warning.
fn snapshot_values(ctx: &Ctx, doc: &knotwork_format::Document, kind: PresetKind, id: &str) -> Option<(String, Value)> {
    let installed = installed_preset(ctx, kind, id);
    let values = installed.as_ref().and_then(|(p, _)| p.values_json().ok());
    let inst = installed.as_ref().zip(values.as_ref()).map(|((p, _), v)| (p.version(), v));
    let (source, notice) = reconcile(&doc.presets_inline, kind, id, inst);
    if let Some(n) = notice {
        ctx.warn(n.to_string());
    }
    let PresetSource::Snapshot(v) = source else { return None };
    let version = doc.presets_inline.get(kind, id).map(|s| s.version.clone()).unwrap_or_default();
    Some((version, v))
}

fn snapshot_preset<T>(id: &str, version: String, values: T) -> Preset<T> {
    Preset {
        id: id.to_string(),
        name: id.to_string(),
        version,
        description: None,
        author: None,
        licence: None,
        tested_by: Vec::new(),
        values,
        ext: Default::default(),
        values_ext: Default::default(),
    }
}

fn snapshot_error(kind: PresetKind, id: &str, e: serde_json::Error) -> CliError {
    CliError::io("invalid_preset", format!("the Document's copy of {} preset {id}: {e}", kind.as_str()))
}

/// The Document's snapshot of its Material `id` when the version policy
/// picks it over the installed one (`None` = use the installed Material).
pub fn snapshot_material(ctx: &Ctx, doc: &knotwork_format::Document, id: &str) -> CliResult<Option<Material>> {
    let Some((version, v)) = snapshot_values(ctx, doc, PresetKind::Material, id) else { return Ok(None) };
    let values: MaterialDto = serde_json::from_value(v).map_err(|e| snapshot_error(PresetKind::Material, id, e))?;
    let p = snapshot_preset(id, version, values);
    material_from_preset(&p).map(Some).map_err(|e| CliError::io("invalid_preset", format!("material {id}: {e}")))
}

/// The Document's snapshot of its Profile `id` when the version policy
/// picks it over the installed one (`None` = use the installed Profile).
pub fn snapshot_profile(ctx: &Ctx, doc: &knotwork_format::Document, id: &str) -> CliResult<Option<Profile>> {
    let Some((version, v)) = snapshot_values(ctx, doc, PresetKind::Profile, id) else { return Ok(None) };
    let values: ProfileDto = serde_json::from_value(v).map_err(|e| snapshot_error(PresetKind::Profile, id, e))?;
    let p = snapshot_preset(id, version, values);
    profile_from_preset(&p).map(Some).map_err(|e| CliError::io("invalid_preset", format!("profile {id}: {e}")))
}

fn looks_like_path(s: &str) -> bool {
    Path::new(s).exists() || s.ends_with(".json") || s.contains(['/', '\\'])
}

fn read_preset_file(s: &str, what: &str) -> CliResult<Vec<u8>> {
    fs::read(s).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::NotFound { "input_not_found" } else { "read_failed" };
        CliError::io(code, format!("cannot read {what} {s}: {e}"))
    })
}

/// Resolves `--style <preset-id|file.json>` to a Style and its preset id.
pub fn find_style(ctx: &Ctx, s: &str) -> CliResult<(Style, String)> {
    for u in user_presets(ctx) {
        if let AnyPreset::Style(p) = u.preset
            && p.id == s
        {
            return Ok((p.values, p.id));
        }
    }
    if let Some(p) = bundled_styles().into_iter().find(|p| p.id == s) {
        return Ok((p.values, p.id));
    }
    if looks_like_path(s) {
        let p = parse_style(&read_preset_file(s, "style")?)
            .map_err(|e| CliError::io("invalid_preset", format!("{s}: {e}")))?;
        return Ok((p.values, p.id));
    }
    Err(CliError::usage(
        "unknown_preset",
        format!("unknown Style preset {s:?} (see `knotwork presets list --kind style`)"),
    ))
}

/// Where a preset came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Shipped with this build.
    Bundled,
    /// A file in `--presets-dir`, an installed pack, or given by path.
    User(PathBuf),
    /// The Document's own snapshot (`presets_inline`).
    Document,
}

impl Source {
    fn name(&self) -> &'static str {
        match self {
            Source::Bundled => "bundled",
            Source::User(_) => "user",
            Source::Document => "document",
        }
    }
}

/// Resolves `--material <id|file.json>`: user presets, then bundled, then a path.
pub fn find_material(ctx: &Ctx, s: &str) -> CliResult<(Material, Preset<MaterialDto>, Source)> {
    let convert = |p: Preset<MaterialDto>, src: Source| -> CliResult<(Material, Preset<MaterialDto>, Source)> {
        let m =
            material_from_preset(&p).map_err(|e| CliError::io("invalid_preset", format!("material {}: {e}", p.id)))?;
        Ok((m, p, src))
    };
    for u in user_presets(ctx) {
        if let AnyPreset::Material(p) = u.preset
            && p.id == s
        {
            return convert(p, Source::User(u.path));
        }
    }
    if let Some(p) = bundled_materials().into_iter().find(|p| p.id == s) {
        return convert(p, Source::Bundled);
    }
    if looks_like_path(s) {
        let p = parse_material(&read_preset_file(s, "material")?)
            .map_err(|e| CliError::io("invalid_preset", format!("{s}: {e}")))?;
        return convert(p, Source::User(PathBuf::from(s)));
    }
    Err(CliError::usage(
        "unknown_material",
        format!("unknown Material {s:?} (see `knotwork presets list --kind material`)"),
    ))
}

/// Resolves `--profile <id|file.json>`: user presets, then bundled, then a path.
pub fn find_profile(ctx: &Ctx, s: &str) -> CliResult<(Profile, Source)> {
    let convert = |p: Preset<ProfileDto>, src: Source| -> CliResult<(Profile, Source)> {
        let pr =
            profile_from_preset(&p).map_err(|e| CliError::io("invalid_preset", format!("profile {}: {e}", p.id)))?;
        Ok((pr, src))
    };
    for u in user_presets(ctx) {
        if let AnyPreset::Profile(p) = u.preset
            && p.id == s
        {
            return convert(p, Source::User(u.path));
        }
    }
    if let Some(p) = bundled_profiles().into_iter().find(|p| p.id == s) {
        return convert(p, Source::Bundled);
    }
    if looks_like_path(s) {
        let p = parse_profile(&read_preset_file(s, "profile")?)
            .map_err(|e| CliError::io("invalid_preset", format!("{s}: {e}")))?;
        return convert(p, Source::User(PathBuf::from(s)));
    }
    Err(CliError::usage(
        "unknown_profile",
        format!("unknown Profile {s:?} (see `knotwork presets list --kind profile`)"),
    ))
}

/// Resolves `--tool <id|file.json>`: user presets, then bundled, then a path.
pub fn find_tool(ctx: &Ctx, s: &str) -> CliResult<(Tool, Source)> {
    let convert = |p: Preset<ToolDto>, src: Source| -> CliResult<(Tool, Source)> {
        let t = tool_from_preset(&p).map_err(|e| CliError::io("invalid_preset", format!("tool {}: {e}", p.id)))?;
        Ok((t, src))
    };
    for u in user_presets(ctx) {
        if let AnyPreset::Tool(p) = u.preset
            && p.id == s
        {
            return convert(p, Source::User(u.path));
        }
    }
    if let Some(p) = bundled_tools().into_iter().find(|p| p.id == s) {
        return convert(p, Source::Bundled);
    }
    if looks_like_path(s) {
        let p = parse_tool(&read_preset_file(s, "tool")?)
            .map_err(|e| CliError::io("invalid_preset", format!("{s}: {e}")))?;
        return convert(p, Source::User(PathBuf::from(s)));
    }
    Err(CliError::usage("unknown_tool", format!("unknown Tool {s:?} (see `knotwork presets list --kind tool`)")))
}

fn tool_summary(p: &Preset<ToolDto>) -> String {
    let v = &p.values;
    let kind = serde_json::to_value(v.kind).ok().and_then(|c| c.as_str().map(str::to_string)).unwrap_or_default();
    let mut parts = vec![kind];
    for (name, g) in [("width", &v.min_width), ("gap", &v.min_gap), ("radius", &v.min_radius)] {
        if let Some(g) = g {
            parts.push(format!("{name} ≥ {}", graded(g)));
        }
    }
    parts.join(", ")
}

fn tool_text(p: &Preset<ToolDto>, src: &Source) -> String {
    let v = &p.values;
    let mut s = format!("tool {} ({}), {}\n  {}\n", p.id, p.name, src.name(), tool_summary(p));
    if let Some(w) = &v.width {
        s.push_str(&format!("  width            {} mm\n", num(w.to_mm())));
    }
    if let Some(a) = v.angle_deg {
        s.push_str(&format!("  angle            {}°\n", num(a.0)));
    }
    for (name, g) in [("min width", &v.min_width), ("min gap", &v.min_gap), ("min radius", &v.min_radius)] {
        if let Some(g) = g {
            s.push_str(&format!("  {name:<16} {:<18} {}\n", graded(g), tested(g)));
        }
    }
    s.push_str("  check K01 warns when the design is finer than these (`knotwork check --tool`)\n");
    s
}

fn paper_name(p: &Paper) -> String {
    match p.id.as_ref() {
        "letter" => "Letter".into(),
        "legal" => "Legal".into(),
        "tabloid" => "Tabloid".into(),
        id => id.to_ascii_uppercase(),
    }
}

fn entry<T>(kind: &str, p: &Preset<T>, source: &Source) -> Value {
    let mut v = json!({
        "kind": kind,
        "id": p.id,
        "name": p.name,
        "version": p.version,
        "source": source.name(),
        "description": p.description,
        "tested_by": p.tested_by,
    });
    if let Source::User(path) = source {
        v["path"] = json!(path.display().to_string());
    }
    v
}

/// `0.19 mm (S)`; the tested-by record when present.
fn graded(g: &GradedDto) -> String {
    let unit = match g.unit {
        knotwork_format::fab::GradedUnitDto::Mm => "mm",
        knotwork_format::fab::GradedUnitDto::In => "in",
        knotwork_format::fab::GradedUnitDto::GramsPerCm3 => "g/cm³",
    };
    let grade =
        serde_json::to_value(g.confidence).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let letter = grade.chars().next().map(|c| c.to_ascii_uppercase()).unwrap_or('U');
    format!("{} {unit} ({letter})", num(g.value.0))
}

fn tested(g: &GradedDto) -> String {
    match &g.tested_by {
        Some(t) => format!(
            "{} on {} ({}{})",
            t.who,
            t.date,
            t.method,
            if t.tool.is_empty() { String::new() } else { format!(", {}", t.tool) }
        ),
        None => "—".into(),
    }
}

fn material_summary(p: &Preset<MaterialDto>) -> String {
    let v = &p.values;
    let mut parts = Vec::new();
    if let Some(t) = &v.thickness {
        parts.push(format!("{} thick", graded(t)));
    }
    if let Some(b) = &v.min_bridge {
        parts.push(format!("bridge ≥ {}", graded(b)));
    }
    if let Some(f) = &v.min_feature {
        parts.push(format!("feature ≥ {}", graded(f)));
    }
    let laser = match v.laser {
        knotwork_format::fab::LaserPolicyDto::Allowed => None,
        knotwork_format::fab::LaserPolicyDto::Only => Some("laser only"),
        knotwork_format::fab::LaserPolicyDto::Never => Some("never laser"),
    };
    parts.extend(laser.map(str::to_string));
    if v.hidden {
        parts.push("hidden until tested".into());
    }
    parts.join(", ")
}

fn profile_summary(p: &Preset<ProfileDto>) -> String {
    let v = &p.values;
    let purposes: Vec<String> =
        v.purposes.iter().filter_map(|p| serde_json::to_value(p).ok()?.as_str().map(str::to_string)).collect();
    let fmt = serde_json::to_value(v.format).ok().and_then(|f| f.as_str().map(str::to_string)).unwrap_or_default();
    let mut s = format!("{} → {fmt}", purposes.join(", "));
    if let Some(b) = &v.bed {
        s.push_str(&format!(", bed {} × {} mm", num(b.width.to_mm()), num(b.height.to_mm())));
    }
    if let Some(n) = v.budget.max_paths {
        s.push_str(&format!(", ≤ {n} paths"));
    }
    s
}

fn paper_entry(p: &Paper) -> Value {
    json!({
        "kind": "paper",
        "id": p.id,
        "name": paper_name(p),
        "source": "bundled",
        "w_mm": p.w_mm,
        "h_mm": p.h_mm,
        "margin_mm": p.margin_mm,
    })
}

fn purpose_entry(id: &str, name: &str, status: Option<&str>) -> Value {
    json!({
        "kind": "purpose",
        "id": id,
        "name": name,
        "source": "bundled",
        "available": status.is_none_or(|s| s.starts_with("check")),
        "status": status.unwrap_or("available"),
    })
}

/// Every preset entry with its one-line summary, in kind order (style, paper,
/// purpose, material, profile).
fn entries(ctx: &Ctx, kind: Option<PresetKindArg>) -> Vec<(Value, String)> {
    let want = |k: PresetKindArg| kind.is_none_or(|x| x == k);
    let user = user_presets(ctx);
    let mut out = Vec::new();
    if want(PresetKindArg::Style) {
        for p in bundled_styles() {
            out.push((entry("style", &p, &Source::Bundled), String::new()));
        }
        for u in &user {
            if let AnyPreset::Style(p) = &u.preset {
                out.push((entry("style", p, &Source::User(u.path.clone())), u.path.display().to_string()));
            }
        }
    }
    if want(PresetKindArg::Paper) {
        for p in shipped_papers() {
            out.push((paper_entry(p), format!("{} × {} mm", num(p.w_mm), num(p.h_mm))));
        }
    }
    if want(PresetKindArg::Purpose) {
        for (id, name, status) in PURPOSES {
            out.push((purpose_entry(id, name, status), status.unwrap_or("available").to_string()));
        }
    }
    if want(PresetKindArg::Material) {
        for u in &user {
            if let AnyPreset::Material(p) = &u.preset {
                out.push((entry("material", p, &Source::User(u.path.clone())), material_summary(p)));
            }
        }
        for p in bundled_materials() {
            let mut e = entry("material", &p, &Source::Bundled);
            e["hidden"] = json!(p.values.hidden);
            out.push((e, material_summary(&p)));
        }
    }
    if want(PresetKindArg::Profile) {
        for u in &user {
            if let AnyPreset::Profile(p) = &u.preset {
                out.push((entry("profile", p, &Source::User(u.path.clone())), profile_summary(p)));
            }
        }
        for p in bundled_profiles() {
            out.push((entry("profile", &p, &Source::Bundled), profile_summary(&p)));
        }
    }
    if want(PresetKindArg::Tool) {
        for u in &user {
            if let AnyPreset::Tool(p) = &u.preset {
                out.push((entry("tool", p, &Source::User(u.path.clone())), tool_summary(p)));
            }
        }
        for p in bundled_tools() {
            out.push((entry("tool", &p, &Source::Bundled), tool_summary(&p)));
        }
    }
    out
}

/// Runs `knotwork presets …`.
pub fn run(ctx: &Ctx, cmd: &PresetsCmd) -> CliResult<Outcome> {
    match cmd {
        PresetsCmd::List(a) => {
            let list = entries(ctx, a.kind);
            if !ctx.json {
                let mut s = String::new();
                for (e, extra) in &list {
                    s.push_str(&format!(
                        "{:<9} {:<18} {:<40} {:<8} {}\n",
                        e["kind"].as_str().unwrap_or(""),
                        e["id"].as_str().unwrap_or(""),
                        e["name"].as_str().unwrap_or(""),
                        e["source"].as_str().unwrap_or(""),
                        extra
                    ));
                }
                print_stdout(&s);
                if list.is_empty() {
                    ctx.note("no presets of that kind");
                }
            }
            let list: Vec<Value> = list.into_iter().map(|(e, _)| e).collect();
            Ok(Outcome::new("knot.presets.list/1", json!({ "presets": list })))
        }
        PresetsCmd::Show(a) => show(ctx, &a.id),
    }
}

fn to_value(bytes: Vec<u8>) -> CliResult<(String, Value)> {
    let text = String::from_utf8(bytes).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    Ok((text, v))
}

/// The human view of a Material: every graded field with its grade and "tested by".
fn material_text(p: &Preset<MaterialDto>, src: &Source) -> String {
    let v = &p.values;
    let mut s = format!("material {} ({}), {}\n", p.id, p.name, src.name());
    let class = serde_json::to_value(v.class).ok().and_then(|c| c.as_str().map(str::to_string)).unwrap_or_default();
    s.push_str(&format!("  class            {class}\n"));
    let rows: [(&str, &Option<GradedDto>); 9] = [
        ("thickness", &v.thickness),
        ("min bridge", &v.min_bridge),
        ("min feature", &v.min_feature),
        ("min piece", &v.min_piece),
        ("max bridge len", &v.max_bridge_length),
        ("kerf", &v.kerf),
        ("pencil offset", &v.pencil_offset),
        ("density", &v.density),
        ("", &None),
    ];
    s.push_str(&format!("  {:<16} {:<18} {}\n", "field", "value (grade)", "tested by"));
    for (name, g) in rows.iter().filter(|(n, _)| !n.is_empty()) {
        if let Some(g) = g {
            s.push_str(&format!("  {name:<16} {:<18} {}\n", graded(g), tested(g)));
        }
    }
    s.push_str(&format!("  bridge k         {}\n", num(v.bridge_k.0)));
    let laser = serde_json::to_value(v.laser).ok().and_then(|c| c.as_str().map(str::to_string)).unwrap_or_default();
    s.push_str(&format!("  laser            {laser}\n"));
    if !v.cutters.is_empty() {
        s.push_str(&format!("  cutters          {}\n", v.cutters.join(", ")));
    }
    if v.hidden {
        s.push_str("  hidden           yes (shown once a tear test is recorded)\n");
    }
    s.push_str("  grades: V verified, S supported, C convention, U unverified\n");
    s
}

fn profile_text(p: &Preset<ProfileDto>, src: &Source) -> String {
    let v = &p.values;
    let mut s = format!("profile {} ({}), {}\n  {}\n", p.id, p.name, src.name(), profile_summary(p));
    for l in &v.layers {
        let op = serde_json::to_value(l.layer).ok().and_then(|c| c.as_str().map(str::to_string)).unwrap_or_default();
        s.push_str(&format!(
            "  layer {op:<13} label {:<12} stroke {:<8} fill {:<8} dxf {} (ACI {}){}\n",
            l.label,
            l.stroke.as_deref().unwrap_or("none"),
            l.fill.as_deref().unwrap_or("none"),
            l.dxf_name,
            l.aci,
            if l.output { "" } else { ", no output" }
        ));
    }
    if !v.forbidden.is_empty() {
        let f: Vec<String> =
            v.forbidden.iter().filter_map(|c| serde_json::to_value(c).ok()?.as_str().map(str::to_string)).collect();
        s.push_str(&format!("  forbidden        {}\n", f.join(", ")));
    }
    let kerf = serde_json::to_value(v.kerf).ok().and_then(|c| c.as_str().map(str::to_string)).unwrap_or_default();
    s.push_str(&format!("  kerf             {kerf}\n"));
    if let Some(d) = v.dxf {
        let d = serde_json::to_value(d).ok().and_then(|c| c.as_str().map(str::to_string)).unwrap_or_default();
        s.push_str(&format!("  dxf              {d}\n"));
    }
    s
}

fn show(ctx: &Ctx, id: &str) -> CliResult<Outcome> {
    let style_json =
        |p: &Preset<Style>| to_value(write_style(p).map_err(|e| CliError::internal("write_failed", e.to_string()))?);
    let user = user_presets(ctx);
    let mut found: Option<(String, Value)> = None;
    // User presets shadow bundled ones.
    for u in &user {
        let src = Source::User(u.path.clone());
        let hit = match &u.preset {
            AnyPreset::Style(p) if p.id == id => {
                let (text, v) = style_json(p)?;
                let mut e = entry("style", p, &src);
                e["preset"] = v;
                Some((text, e))
            }
            AnyPreset::Material(p) if p.id == id => {
                let (_, v) =
                    to_value(write_material(p).map_err(|e| CliError::internal("write_failed", e.to_string()))?)?;
                let mut e = entry("material", p, &src);
                e["preset"] = v;
                Some((material_text(p, &src), e))
            }
            AnyPreset::Profile(p) if p.id == id => {
                let (_, v) =
                    to_value(write_profile(p).map_err(|e| CliError::internal("write_failed", e.to_string()))?)?;
                let mut e = entry("profile", p, &src);
                e["preset"] = v;
                Some((profile_text(p, &src), e))
            }
            AnyPreset::Tool(p) if p.id == id => {
                let (_, v) = to_value(write_tool(p).map_err(|e| CliError::internal("write_failed", e.to_string()))?)?;
                let mut e = entry("tool", p, &src);
                e["preset"] = v;
                Some((tool_text(p, &src), e))
            }
            _ => None,
        };
        if hit.is_some() {
            found = hit;
            break;
        }
    }
    if found.is_none()
        && let Some(p) = bundled_styles().into_iter().find(|p| p.id == id)
    {
        let (text, v) = style_json(&p)?;
        let mut e = entry("style", &p, &Source::Bundled);
        e["preset"] = v;
        found = Some((text, e));
    }
    if found.is_none()
        && let Some(p) = bundled_materials().into_iter().find(|p| p.id == id)
    {
        let (_, v) = to_value(write_material(&p).map_err(|e| CliError::internal("write_failed", e.to_string()))?)?;
        let mut e = entry("material", &p, &Source::Bundled);
        e["preset"] = v;
        found = Some((material_text(&p, &Source::Bundled), e));
    }
    if found.is_none()
        && let Some(p) = bundled_profiles().into_iter().find(|p| p.id == id)
    {
        let (_, v) = to_value(write_profile(&p).map_err(|e| CliError::internal("write_failed", e.to_string()))?)?;
        let mut e = entry("profile", &p, &Source::Bundled);
        e["preset"] = v;
        found = Some((profile_text(&p, &Source::Bundled), e));
    }
    if found.is_none()
        && let Some(p) = bundled_tools().into_iter().find(|p| p.id == id)
    {
        let (_, v) = to_value(write_tool(&p).map_err(|e| CliError::internal("write_failed", e.to_string()))?)?;
        let mut e = entry("tool", &p, &Source::Bundled);
        e["preset"] = v;
        found = Some((tool_text(&p, &Source::Bundled), e));
    }
    if found.is_none()
        && let Some(p) = shipped_papers().iter().find(|p| p.id.eq_ignore_ascii_case(id))
    {
        let e = paper_entry(p);
        let text = format!(
            "paper {} ({}): {} × {} mm portrait, margin {} mm\n",
            p.id,
            paper_name(p),
            num(p.w_mm),
            num(p.h_mm),
            num(p.margin_mm)
        );
        found = Some((text, e));
    }
    if found.is_none()
        && let Some((pid, name, status)) = PURPOSES.iter().find(|(p, _, _)| *p == id)
    {
        let text = match status {
            None => format!("purpose {pid} ({name}): available\n"),
            Some(s) => format!("purpose {pid} ({name}): {s}\n"),
        };
        found = Some((text, purpose_entry(pid, name, *status)));
    }
    let Some((text, body)) = found else {
        return Err(CliError::usage(
            "unknown_preset",
            format!("no preset with id {id:?} (see `knotwork presets list`)"),
        ));
    };
    if !ctx.json {
        print_stdout(&text);
    }
    Ok(Outcome::new("knot.presets.show/1", body))
}
