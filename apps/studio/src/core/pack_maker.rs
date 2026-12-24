//! "Save my work as a pack" (docs/reference/packs.md): the
//! user's own content — the open Document as a Template (its Capsules travel
//! in its `capsule_library`), its Style as a Style preset, the calibrated
//! user Materials — written as a Pattern pack folder and built into one
//! sealed `.knotpack` with `knotwork_format::pack::archive::build`, the same
//! bytes `knotwork pack build` makes of that folder. Pure.

use super::style_edit::{preset_slug, user_preset};
use knotwork_format::pack::{self, archive};
use knotwork_format::presets::{is_valid_id, write_material, write_style};
use knotwork_format::{Document, Layout, write_value};

/// What goes into the pack, as the form asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackSpec {
    /// Pack id, `vendor.name`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// SPDX licence expression.
    pub licence: String,
    /// The open Document as a Template.
    pub design: bool,
    /// Its Style as a Style preset.
    pub style: bool,
    /// The calibrated user Materials.
    pub materials: bool,
}

impl Default for PackSpec {
    fn default() -> Self {
        PackSpec {
            id: "my.knots".into(),
            name: String::new(),
            licence: "CC0-1.0".into(),
            design: true,
            style: true,
            materials: true,
        }
    }
}

/// The user's content the pack is made from.
#[derive(Clone, Debug, Default)]
pub struct UserContent {
    /// The open Document.
    pub document: Option<Document>,
    /// Calibrated user Materials.
    pub materials: Vec<knotwork_fab::Material>,
}

/// Why no pack was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MakeError {
    /// The id is not `vendor.name`, or is in `knot.*`.
    Id,
    /// The licence is not an SPDX expression.
    Licence,
    /// Nothing chosen (or nothing to take).
    Empty,
    /// The pack did not build or validate (the first problem).
    Build(String),
}

impl MakeError {
    /// The message id.
    pub fn message_id(&self) -> &'static str {
        match self {
            MakeError::Id => "packs-make-bad-id",
            MakeError::Licence => "packs-make-bad-licence",
            MakeError::Empty => "packs-make-empty",
            MakeError::Build(_) => "packs-make-failed",
        }
    }

    /// The message.
    pub fn text(&self) -> String {
        match self {
            MakeError::Build(m) => crate::i18n::tf(self.message_id(), &[("msg", m.clone().into())]),
            _ => crate::i18n::t(self.message_id()),
        }
    }
}

/// True when `id` can name a user pack.
pub fn id_ok(id: &str) -> bool {
    is_valid_id(id) && !(id == "knot" || id.starts_with("knot."))
}

fn slug_or(s: &str, fallback: &str) -> String {
    let s = preset_slug(s);
    if s == "style" && fallback != "style" { fallback.into() } else { s }
}

/// The pack's files (a folder `knotwork pack build` would accept).
pub fn pack_files(spec: &PackSpec, content: &UserContent) -> Result<Vec<(String, Vec<u8>)>, MakeError> {
    let id = spec.id.trim();
    if !id_ok(id) {
        return Err(MakeError::Id);
    }
    let licence = spec.licence.trim();
    if !pack::is_spdx_expression(licence) {
        return Err(MakeError::Licence);
    }
    let w = |e: knotwork_format::Error| MakeError::Build(e.to_string());
    let name = if spec.name.trim().is_empty() { id.to_owned() } else { spec.name.trim().to_owned() };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut templates = Vec::new();
    let mut presets = Vec::new();
    let doc = content.document.as_ref();
    if spec.design
        && let Some(d) = doc
    {
        let title = d.meta.title.clone().unwrap_or_else(|| "design".into());
        let stem = slug_or(&title, "design");
        let mut t = d.clone();
        t.meta.template = true;
        t.meta.licence = Some(licence.to_owned());
        t.meta.ext.shift_remove("template_id");
        let file = format!("templates/{stem}.knot");
        files.push((file.clone(), knotwork_format::write(&t, Layout::Pretty).map_err(w)?));
        templates.push(serde_json::json!({ "file": file, "title": title }));
    }
    if spec.style
        && let Some(d) = doc
    {
        let style_name = d.meta.title.as_deref().map_or_else(|| "Style".to_owned(), |t| format!("{t} style"));
        let mut p = user_preset(&style_name, &d.style);
        p.id = format!("{id}.{}", slug_or(&style_name, "style"));
        p.licence = Some(licence.to_owned());
        let file = format!("presets/{}.style.json", slug_or(&style_name, "style"));
        files.push((file.clone(), write_style(&p).map_err(w)?));
        presets.push(serde_json::json!({ "file": file }));
    }
    if spec.materials {
        for m in &content.materials {
            let mut p = super::fab_presets::material_to_preset(m);
            p.licence = Some(licence.to_owned());
            let file = format!("presets/{}.material.json", p.id.replace('.', "-"));
            if files.iter().any(|(f, _)| *f == file) {
                continue;
            }
            files.push((file.clone(), write_material(&p).map_err(w)?));
            presets.push(serde_json::json!({ "file": file }));
        }
    }
    if files.is_empty() {
        return Err(MakeError::Empty);
    }
    let manifest = serde_json::json!({
        "format": pack::PACK_FORMAT,
        "format_version": pack::PACK_FORMAT_VERSION,
        "id": id,
        "name": name,
        "version": "1.0.0",
        "licence": licence,
        "description": "",
        "min_app_version": pack::APP_VERSION,
        "templates": templates,
        "presets": presets,
    });
    files.insert(0, (pack::MANIFEST.to_owned(), write_value(&manifest, Layout::Pretty).map_err(w)?));
    let readme = format!(
        "# {name} (`{id}`)\n\nA Knotwork Pattern pack saved from the app: plain files anyone can open.\nLicence: {licence}.\n"
    );
    files.push(("README.md".into(), readme.into_bytes()));
    Ok(files)
}

/// The sealed `.knotpack` and its file name. Validation errors refuse it.
pub fn make_pack(spec: &PackSpec, content: &UserContent) -> Result<(String, Vec<u8>), MakeError> {
    let files = pack_files(spec, content)?;
    let built = archive::build(&files).map_err(|e| MakeError::Build(e.to_string()))?;
    if let Some(i) = pack::validate_pack(&built.pack).into_iter().find(|i| i.severity == pack::IssueSeverity::Error) {
        return Err(MakeError::Build(format!("{} ({}): {}", i.file, i.code, i.message)));
    }
    Ok((archive::file_name(built.pack.id(), &built.pack.manifest.version), built.bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::packs::{PackSet, preview_knotpack};

    fn content() -> UserContent {
        let mut doc = crate::core::packs::default_pack().template("knot.plait.5x7").unwrap().document.clone();
        doc.meta.title = Some("My plait".into());
        doc.meta.template = false;
        let mut m = knotwork_fab::shipped_material("pet_190").unwrap().clone();
        m.id = "user.pet-190-calibrated".into();
        UserContent { document: Some(doc), materials: vec![m] }
    }

    #[test]
    fn my_work_becomes_a_sealed_pack_that_imports_cleanly() {
        let spec = PackSpec { id: "ingrid.knots".into(), name: "Ingrid's knots".into(), ..PackSpec::default() };
        let (name, bytes) = make_pack(&spec, &content()).unwrap();
        assert_eq!(name, "ingrid.knots-1.0.0.knotpack");
        let p = preview_knotpack(&bytes, &PackSet::bundled()).unwrap();
        assert!(p.installable(), "{:?}", p.issues);
        let pack = &p.user.pack;
        assert_eq!(pack.manifest.licence.as_deref(), Some("CC0-1.0"));
        assert_eq!(pack.templates.len(), 1);
        assert_eq!(pack.templates[0].id, "ingrid.knots.my-plait");
        assert!(pack.templates[0].document.meta.template);
        let ids: Vec<&str> = pack.presets.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["ingrid.knots.my-plait-style", "user.pet-190-calibrated"]);
        // The Material keeps its id (Documents refer to it): a namespace warning only.
        let codes: Vec<&str> = p.issues.iter().map(|i| i.code).collect();
        assert_eq!(codes, ["id-namespace"]);
        // Deterministic.
        assert_eq!(make_pack(&spec, &content()).unwrap().1, bytes);
    }

    #[test]
    fn refusals() {
        let c = content();
        let bad = |s: PackSpec| make_pack(&s, &c).unwrap_err();
        assert_eq!(bad(PackSpec { id: "knot.mine".into(), ..PackSpec::default() }), MakeError::Id);
        assert_eq!(bad(PackSpec { id: "Mine".into(), ..PackSpec::default() }), MakeError::Id);
        assert_eq!(bad(PackSpec { licence: "free for all".into(), ..PackSpec::default() }), MakeError::Licence);
        assert_eq!(
            bad(PackSpec { design: false, style: false, materials: false, ..PackSpec::default() }),
            MakeError::Empty
        );
        assert_eq!(make_pack(&PackSpec::default(), &UserContent::default()).unwrap_err(), MakeError::Empty);
        // Only the Materials.
        let only = PackSpec { design: false, style: false, ..PackSpec::default() };
        let (_, bytes) = make_pack(&only, &c).unwrap();
        assert_eq!(preview_knotpack(&bytes, &PackSet::bundled()).unwrap().user.pack.presets.len(), 1);
    }
}
