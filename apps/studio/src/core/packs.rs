//! Pattern packs in the app: the bundled
//! default pack `knot.default` (embedded file by file, [`default_pack_files`])
//! plus user packs imported as one `.knotpack` file — the pack folder zipped
//! (`knotwork_format::pack::archive`), with `pack.json` at the root or inside one
//! top-level folder. Later packs shadow earlier ones by id
//! ([`knotwork_format::pack::resolve`]'s rule): bundled first, then the enabled
//! user packs in the order they were imported, searched latest-first.
//!
//! **Storage.** User packs persist as base64 `.knotpack` bytes under the Prefs
//! key [`USER_PACKS_PREF`] (`[{ id, zip, enabled? }]`), at most
//! [`MAX_STORED_ZIP`] each — Prefs is `localStorage` on the web, whose quota
//! (about 5 MB per origin) the whole app shares, so larger packs work for the
//! session and are not kept. A disabled pack is kept but loads nothing.
//!
//! **Import** is two-step: [`preview_knotpack`] reads, checks the seal and
//! validates (against the packs already loaded) and lists what the pack would
//! shadow; the UI shows that report and installs only on request, and only
//! when there is no error. Pure.
//!
//! [`default_pack_files`]: super::default_pack_files

use std::rc::Rc;

use base64::Engine as _;
use knotwork_format::Document;
use knotwork_format::pack::archive;
use knotwork_format::pack::{
    self, CorpusEntry, Entry, ExerciseTemplate, Integrity, IssueSeverity, LessonFlow, PackCorpus, PackIssue,
    PackTemplate, PatternPack,
};

use crate::i18n::Lang;

/// Prefs key of the imported packs (JSON array of `{ id, zip, enabled? }`,
/// `zip` base64).
pub const USER_PACKS_PREF: &str = "packs.user";
/// The largest `.knotpack` kept across sessions (Prefs is `localStorage` on
/// the web: a few MB for the whole app).
pub const MAX_STORED_ZIP: usize = 1024 * 1024;
/// The bundled pack's id.
pub const DEFAULT_PACK_ID: &str = "knot.default";
/// The file extension of a zipped pack.
pub const KNOTPACK_EXT: &str = archive::EXTENSION;

thread_local! {
    static DEFAULT: Rc<PatternPack> = Rc::new(read_default());
}

fn default_files() -> Vec<(String, Vec<u8>)> {
    super::default_pack_files::FILES.iter().map(|(p, b)| ((*p).to_owned(), b.to_vec())).collect()
}

fn read_default() -> PatternPack {
    let entries: Vec<Entry<'_>> =
        super::default_pack_files::FILES.iter().map(|(path, bytes)| Entry { path, bytes: Some(bytes) }).collect();
    // The bundled pack is validated by the tests; a broken build still starts.
    pack::read(&entries).unwrap_or_else(|_| {
        let empty =
            br#"{"format":"knot-pack","format_version":"1.0.0","id":"knot.default","name":"Knotwork","version":"0",
            "templates":[],"lessons":[],"exercises":[],"corpus":[],"presets":[],"i18n":[]}"#;
        pack::read(&[Entry { path: pack::MANIFEST, bytes: Some(empty) }]).expect("an empty manifest reads")
    })
}

/// The bundled pack (parsed once per thread).
pub fn default_pack() -> Rc<PatternPack> {
    DEFAULT.with(Rc::clone)
}

/// A user pack: the parsed pack, the archive it came from (for storage and
/// export) and whether it is loaded.
#[derive(Clone, Debug, PartialEq)]
pub struct UserPack {
    /// The pack.
    pub pack: Rc<PatternPack>,
    /// The `.knotpack` bytes.
    pub zip: Rc<Vec<u8>>,
    /// False when the user switched it off: kept, but nothing of it loads.
    pub enabled: bool,
    /// The seal check of its files (`content_sha256`).
    pub integrity: Integrity,
}

/// The loaded packs in load order: the bundled pack, then user packs.
#[derive(Clone, Debug, PartialEq)]
pub struct PackSet {
    bundled: Vec<Rc<PatternPack>>,
    user: Vec<UserPack>,
}

impl Default for PackSet {
    fn default() -> Self {
        PackSet::bundled()
    }
}

/// How a Template is grouped in the New Document chooser.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PackCategory {
    /// Plaits (the lesson grids).
    Plait,
    /// Allen's elementary knots.
    Allen,
    /// Border strips.
    Border,
    /// Anything else.
    Other,
}

impl PackCategory {
    /// Display order.
    pub const ALL: [PackCategory; 4] =
        [PackCategory::Plait, PackCategory::Allen, PackCategory::Border, PackCategory::Other];

    /// The category of a pack Template (`tags: ["allen"]` wins over `category`).
    pub fn of(t: &PackTemplate) -> PackCategory {
        if t.entry.tags.iter().any(|g| g == "allen") {
            return PackCategory::Allen;
        }
        match t.entry.category.as_deref() {
            Some("plait") => PackCategory::Plait,
            Some("border") => PackCategory::Border,
            _ => PackCategory::Other,
        }
    }

    /// Message id of the heading.
    pub const fn label_id(self) -> &'static str {
        match self {
            PackCategory::Plait => "template-kind-plait",
            PackCategory::Allen => "templates-cat-allen",
            PackCategory::Border => "templates-cat-border",
            PackCategory::Other => "templates-cat-other",
        }
    }
}

/// Keeps the last item per id, at the position of its first appearance.
fn latest_by_id<'a, T>(items: impl Iterator<Item = (&'a str, T)>) -> Vec<T> {
    let mut out: Vec<(&'a str, T)> = Vec::new();
    for (id, item) in items {
        match out.iter_mut().find(|(i, _)| *i == id) {
            Some(slot) => slot.1 = item,
            None => out.push((id, item)),
        }
    }
    out.into_iter().map(|(_, t)| t).collect()
}

/// One item of a pack that hides an item of the same id loaded before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shadow {
    /// The id.
    pub id: String,
    /// What it names (`template`, `preset`, …).
    pub kind: &'static str,
    /// What it hides: `bundled` for a bundled Preset, else pack ids.
    pub hides: Vec<String>,
}

/// The ids of the bundled Presets (Styles, Materials, Profiles, Tools).
fn bundled_preset_ids() -> Vec<String> {
    use knotwork_format::presets::{bundled_materials, bundled_profiles, bundled_styles, bundled_tools};
    let mut v: Vec<String> = bundled_styles().into_iter().map(|p| p.id).collect();
    v.extend(bundled_materials().into_iter().map(|p| p.id));
    v.extend(bundled_profiles().into_iter().map(|p| p.id));
    v.extend(bundled_tools().into_iter().map(|p| p.id));
    v
}

/// What the items of `p` hide among `earlier` (load order) and the bundled
/// Presets (the UI shows the shadowing pack).
pub fn shadows_of<'a>(p: &PatternPack, earlier: impl Iterator<Item = &'a PatternPack> + Clone) -> Vec<Shadow> {
    let presets = bundled_preset_ids();
    let mut out = Vec::new();
    for (id, kind, _, _) in p.items() {
        let mut hides: Vec<String> = Vec::new();
        if kind == pack::ItemKind::Preset && presets.iter().any(|b| b == id) {
            hides.push("bundled".to_owned());
        }
        for e in earlier.clone() {
            if e.items().iter().any(|(i, ..)| *i == id) && !hides.iter().any(|h| h == e.id()) {
                hides.push(e.id().to_owned());
            }
        }
        if !hides.is_empty() {
            out.push(Shadow { id: id.to_owned(), kind: kind.as_str(), hides });
        }
    }
    out
}

impl PackSet {
    /// The bundled pack only.
    pub fn bundled() -> PackSet {
        PackSet { bundled: vec![default_pack()], user: Vec::new() }
    }

    /// Every loaded pack (bundled, then enabled user packs), in load order.
    pub fn packs(&self) -> impl DoubleEndedIterator<Item = &PatternPack> + Clone {
        self.bundled.iter().map(|p| p.as_ref()).chain(self.user.iter().filter(|u| u.enabled).map(|u| u.pack.as_ref()))
    }

    /// The bundled packs.
    pub fn bundled_packs(&self) -> Vec<PatternPack> {
        self.bundled.iter().map(|p| (**p).clone()).collect()
    }

    /// The user packs, in import order (disabled ones too).
    pub fn user(&self) -> &[UserPack] {
        &self.user
    }

    /// Adds (or replaces, by pack id) a user pack; it loads last.
    pub fn with_user(&self, u: UserPack) -> PackSet {
        let mut next = self.clone();
        next.user.retain(|x| x.pack.id() != u.pack.id());
        next.user.push(u);
        next
    }

    /// Removes a user pack.
    pub fn without_user(&self, id: &str) -> PackSet {
        let mut next = self.clone();
        next.user.retain(|x| x.pack.id() != id);
        next
    }

    /// Switches a user pack on or off (it keeps its place in the load order).
    pub fn with_enabled(&self, id: &str, enabled: bool) -> PackSet {
        let mut next = self.clone();
        for u in next.user.iter_mut().filter(|u| u.pack.id() == id) {
            u.enabled = enabled;
        }
        next
    }

    /// What the enabled user pack `id` hides among the packs loaded before it.
    pub fn shadows(&self, id: &str) -> Vec<Shadow> {
        let packs: Vec<&PatternPack> = self.packs().collect();
        let Some(at) = packs.iter().position(|p| p.id() == id) else { return Vec::new() };
        if at < self.bundled.len() {
            return Vec::new();
        }
        shadows_of(packs[at], packs[..at].iter().copied())
    }

    /// The `.knotpack` of a pack — a user pack's own archive, or the bundled
    /// pack built (sealed, deterministic) — with its file name.
    pub fn export(&self, id: &str) -> Option<(String, Vec<u8>)> {
        if let Some(u) = self.user.iter().find(|u| u.pack.id() == id) {
            return Some((archive::file_name(id, &u.pack.manifest.version), u.zip.as_ref().clone()));
        }
        if id == DEFAULT_PACK_ID {
            let built = archive::build(&default_files()).ok()?;
            return Some((archive::file_name(id, &built.pack.manifest.version), built.bytes));
        }
        None
    }

    fn find<'a, T: ?Sized>(&'a self, f: impl Fn(&'a PatternPack) -> Option<&'a T>) -> Option<&'a T> {
        self.packs().rev().find_map(f)
    }

    /// The lesson flow with this id.
    pub fn lesson(&self, id: &str) -> Option<&LessonFlow> {
        self.find(|p| p.lesson(id))
    }

    /// The exercise with this id.
    pub fn exercise(&self, id: &str) -> Option<&ExerciseTemplate> {
        self.find(|p| p.exercise(id))
    }

    /// The corpus entry with this id.
    pub fn corpus(&self, id: &str) -> Option<&PackCorpus> {
        self.find(|p| p.corpus_entry(id))
    }

    /// The Template with this id.
    pub fn template(&self, id: &str) -> Option<&PackTemplate> {
        self.find(|p| p.template(id))
    }

    /// The Document a lesson step's `design_template` names (a Template id or
    /// `corpus:<id>`).
    pub fn design_for(&self, reference: &str) -> Option<&Document> {
        self.find(|p| p.design_for(reference))
    }

    /// Every lesson flow (latest pack wins per id).
    pub fn lessons(&self) -> Vec<&LessonFlow> {
        latest_by_id(self.packs().flat_map(|p| p.lessons.iter().map(|l| (l.flow.id.as_str(), &l.flow))))
    }

    /// Every exercise.
    pub fn exercises(&self) -> Vec<&ExerciseTemplate> {
        latest_by_id(self.packs().flat_map(|p| p.exercises.iter().map(|e| (e.exercise.id.as_str(), &e.exercise))))
    }

    /// Every corpus entry.
    pub fn corpus_entries(&self) -> Vec<&PackCorpus> {
        latest_by_id(self.packs().flat_map(|p| p.corpus.iter().map(|c| (c.entry.id.as_str(), c))))
    }

    /// Every Template with its pack (latest pack wins per id).
    pub fn templates(&self) -> Vec<(&PatternPack, &PackTemplate)> {
        latest_by_id(self.packs().flat_map(|p| p.templates.iter().map(move |t| (t.id.as_str(), (p, t)))))
    }

    /// Every Style preset of the loaded packs (latest pack wins per id).
    pub fn style_presets(&self) -> Vec<&knotwork_format::presets::Preset<knotwork_geom::Style>> {
        use knotwork_format::presets::AnyPreset;
        latest_by_id(self.packs().flat_map(|p| {
            p.presets.iter().filter_map(|x| match &x.preset {
                AnyPreset::Style(s) => Some((x.id.as_str(), s)),
                _ => None,
            })
        }))
    }

    /// The Fluent sources per UI language, in load order (later packs
    /// override earlier ones message by message).
    pub fn message_sources(&self) -> Vec<(Lang, String)> {
        self.packs()
            .flat_map(|p| p.messages.iter())
            .filter_map(|m| Lang::from_tag(&m.lang).map(|l| (l, m.source.clone())))
            .collect()
    }

    /// The `packs.user` Prefs value (packs over [`MAX_STORED_ZIP`] are not kept).
    pub fn stored_value(&self) -> String {
        let list: Vec<serde_json::Value> = self
            .user
            .iter()
            .filter(|u| u.zip.len() <= MAX_STORED_ZIP)
            .map(|u| {
                let mut v = serde_json::json!({
                    "id": u.pack.id(),
                    "zip": base64::engine::general_purpose::STANDARD.encode(u.zip.as_slice()),
                });
                if !u.enabled {
                    v["enabled"] = false.into();
                }
                v
            })
            .collect();
        serde_json::Value::Array(list).to_string()
    }

    /// The bundled packs plus the user packs stored in `value`; packs that
    /// no longer read are skipped and reported.
    pub fn from_stored(value: Option<&str>) -> (PackSet, Vec<String>) {
        let mut set = PackSet::bundled();
        let mut errors = Vec::new();
        let Some(list) = value.and_then(|v| serde_json::from_str::<Vec<serde_json::Value>>(v).ok()) else {
            return (set, errors);
        };
        for item in list {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("?").to_owned();
            let enabled = item.get("enabled").and_then(serde_json::Value::as_bool).unwrap_or(true);
            let Some(zip) = item
                .get("zip")
                .and_then(|v| v.as_str())
                .and_then(|z| base64::engine::general_purpose::STANDARD.decode(z).ok())
            else {
                errors.push(id);
                continue;
            };
            // Validated when imported; at start-up they are only read (fast, and
            // the validator stays out of the start-up code).
            match read_knotpack(&zip) {
                Ok(u) => set = set.with_user(UserPack { enabled, ..u }),
                Err(e) => errors.push(format!("{id}: {e}")),
            }
        }
        (set, errors)
    }
}

/// Why a `.knotpack` was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum PackImportError {
    /// The archive could not be read (damaged, hostile, not a ZIP) or the pack
    /// in it could not (a file failed to parse, a bad id, …).
    Read(String),
    /// No `pack.json` at the root or in one top-level folder.
    NoManifest,
    /// The files do not match the pack's `content_sha256`.
    Damaged,
    /// `validate_pack` reported errors (the first few, as text).
    Invalid(Vec<String>),
}

impl std::fmt::Display for PackImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackImportError::Read(e) => f.write_str(e),
            PackImportError::NoManifest => write!(f, "no {} in the archive", pack::MANIFEST),
            PackImportError::Damaged => f.write_str("the files changed after the pack was built (or are damaged)"),
            PackImportError::Invalid(v) => f.write_str(&v.join("; ")),
        }
    }
}

fn read_error(e: pack::PackError) -> PackImportError {
    match e {
        pack::PackError::NotAPack => PackImportError::NoManifest,
        e => PackImportError::Read(e.to_string()),
    }
}

/// Reads a `.knotpack` without validating it (a pack stored after its
/// import), with its seal check.
fn open_knotpack(bytes: &[u8]) -> Result<(UserPack, Integrity), PackImportError> {
    let opened = archive::open(bytes).map_err(read_error)?;
    let pack = opened.read().map_err(read_error)?;
    let integrity = opened.integrity;
    Ok((
        UserPack { pack: Rc::new(pack), zip: Rc::new(bytes.to_vec()), enabled: true, integrity: integrity.clone() },
        integrity,
    ))
}

/// Reads a `.knotpack` without validating it (a pack stored after its import).
pub fn read_knotpack(bytes: &[u8]) -> Result<UserPack, PackImportError> {
    open_knotpack(bytes).map(|(u, _)| u)
}

/// What importing a `.knotpack` would do, for the user to confirm.
#[derive(Clone, Debug, PartialEq)]
pub struct PackPreview {
    /// The pack, ready to add.
    pub user: UserPack,
    /// The seal check.
    pub integrity: Integrity,
    /// `validate_pack_with` against the loaded packs.
    pub issues: Vec<PackIssue>,
    /// What its items would hide.
    pub shadows: Vec<Shadow>,
    /// The version of an installed pack with the same id it replaces.
    pub replaces: Option<String>,
}

impl PackPreview {
    /// The number of errors.
    pub fn errors(&self) -> usize {
        self.issues.iter().filter(|i| i.severity == IssueSeverity::Error).count()
    }

    /// The number of warnings.
    pub fn warnings(&self) -> usize {
        self.issues.len() - self.errors()
    }

    /// True when the pack may be installed: no errors, and the files match
    /// the seal (or there is none).
    pub fn installable(&self) -> bool {
        self.errors() == 0 && !matches!(self.integrity, Integrity::Mismatch { .. })
    }
}

/// Reads, seal-checks and validates a `.knotpack` against the packs already
/// loaded (references may resolve in them; a pack it replaces is left out),
/// and lists what it would shadow.
pub fn preview_knotpack(bytes: &[u8], loaded: &PackSet) -> Result<PackPreview, PackImportError> {
    let (user, integrity) = open_knotpack(bytes)?;
    let id = user.pack.id().to_owned();
    let others: Vec<PatternPack> = loaded.packs().filter(|p| p.id() != id).cloned().collect();
    let issues = pack::validate_pack_with(&user.pack, &others);
    let shadows = shadows_of(&user.pack, others.iter());
    let replaces = loaded.user().iter().find(|u| u.pack.id() == id).map(|u| u.pack.manifest.version.clone());
    Ok(PackPreview { user, integrity, issues, shadows, replaces })
}

/// [`preview_knotpack`], refusing a pack that is not installable.
pub fn import_knotpack(bytes: &[u8], loaded: &PackSet) -> Result<UserPack, PackImportError> {
    let p = preview_knotpack(bytes, loaded)?;
    if matches!(p.integrity, Integrity::Mismatch { .. }) {
        return Err(PackImportError::Damaged);
    }
    if p.errors() > 0 {
        let errors = p
            .issues
            .iter()
            .filter(|i| i.severity == IssueSeverity::Error)
            .take(5)
            .map(|i| format!("{} ({}): {}", i.file, i.code, i.message))
            .collect();
        return Err(PackImportError::Invalid(errors));
    }
    Ok(p.user)
}

/// A corpus entry's date range for display (`c. 700`, `700–750`).
pub fn date_text(e: &CorpusEntry) -> String {
    let [a, b] = e.date_range;
    if a == b { crate::t!("corpus-date-circa", year = a) } else { crate::t!("corpus-date-range", from = a, to = b) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_format::pack::archive::Method;

    fn zip(files: &[(String, Vec<u8>)], method: Method) -> Vec<u8> {
        archive::write(files, method).unwrap()
    }

    #[test]
    fn embedded_list_matches_the_folder() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/knotwork-default");
        let mut on_disk = Vec::new();
        fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                if p.is_dir() {
                    walk(root, &p, out);
                } else {
                    out.push(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
        walk(&root, &root, &mut on_disk);
        on_disk.sort();
        let embedded: Vec<String> =
            super::super::default_pack_files::FILES.iter().map(|(p, _)| (*p).to_owned()).collect();
        assert_eq!(embedded, on_disk, "run `cargo run -p knotwork-studio --example gen_pack_embed`");
        for (p, bytes) in super::super::default_pack_files::FILES {
            assert_eq!(std::fs::read(root.join(p)).unwrap(), *bytes, "{p}");
        }
    }

    #[test]
    fn the_bundled_pack_reads_and_validates() {
        let p = default_pack();
        assert_eq!(p.id(), DEFAULT_PACK_ID);
        let issues: Vec<_> =
            pack::validate_pack(&p).into_iter().filter(|i| i.severity == IssueSeverity::Error).collect();
        assert!(issues.is_empty(), "{issues:?}");
        let set = PackSet::bundled();
        assert!(set.lesson("knot.default-six-step").is_some());
        assert_eq!(set.exercises().len(), 7);
        assert_eq!(set.corpus_entries().len(), 5);
        let allen: Vec<_> =
            set.templates().into_iter().filter(|(_, t)| PackCategory::of(t) == PackCategory::Allen).collect();
        assert_eq!(allen.len(), 8);
        assert_eq!(allen.iter().filter(|(_, t)| t.entry.unverified).count(), 6);
        assert!(set.design_for("knot.plait.5x7").is_some());
        assert!(set.design_for("corpus:knot.corpus.lindisfarne-f26v-panel-1").is_some());
        let langs: Vec<Lang> = set.message_sources().into_iter().map(|(l, _)| l).collect();
        assert!(langs.contains(&Lang::En) && langs.contains(&Lang::Hu));
    }

    pub(crate) fn user_pack_files(id: &str, title: &str) -> Vec<(String, Vec<u8>)> {
        let doc = default_pack().template("knot.plait.5x7").unwrap().document.clone();
        let knot = knotwork_format::write(&doc, knotwork_format::Layout::Pretty).unwrap();
        let manifest = serde_json::json!({
            "format": "knot-pack", "format_version": "1.0.0", "id": id, "name": "Test", "version": "1.0.0",
            "licence": "CC0-1.0", "languages": ["en"],
            "templates": [{ "file": "templates/t.knot", "id": format!("{id}.t"), "title_id": "test-t", "category": "plait" }],
        });
        vec![
            ("pack.json".into(), manifest.to_string().into_bytes()),
            ("templates/t.knot".into(), knot),
            ("i18n/en/t.ftl".into(), format!("test-t = {title}\n").into_bytes()),
        ]
    }

    #[test]
    fn a_zipped_pack_imports_shadows_and_round_trips_through_prefs() {
        let set = PackSet::bundled();
        let built = archive::build(&user_pack_files("acme.pack", "Acme")).unwrap();
        let u = import_knotpack(&built.bytes, &set).unwrap();
        assert_eq!(u.pack.id(), "acme.pack");
        let set = set.with_user(u);
        assert!(set.template("acme.pack.t").is_some());
        assert!(set.message_sources().iter().any(|(_, s)| s.contains("test-t = Acme")));
        // Inside one top-level folder, stored, unsealed.
        let nested: Vec<_> =
            user_pack_files("acme.pack", "Acme 2").into_iter().map(|(p, b)| (format!("acme/{p}"), b)).collect();
        let set = set.with_user(import_knotpack(&zip(&nested, Method::Stored), &set).unwrap());
        assert_eq!(set.user().len(), 1, "same id replaces");
        let (back, errors) = PackSet::from_stored(Some(&set.stored_value()));
        assert!(errors.is_empty());
        assert_eq!(back.user().len(), 1);
        assert!(back.message_sources().iter().any(|(_, s)| s.contains("Acme 2")));
        assert_eq!(back.without_user("acme.pack").user().len(), 0);
    }

    #[test]
    fn disabled_packs_are_kept_but_load_nothing() {
        let built = archive::build(&user_pack_files("acme.pack", "Acme")).unwrap();
        let set = PackSet::bundled().with_user(import_knotpack(&built.bytes, &PackSet::bundled()).unwrap());
        let off = set.with_enabled("acme.pack", false);
        assert!(off.template("acme.pack.t").is_none());
        assert_eq!(off.packs().count(), 1);
        assert_eq!(off.user().len(), 1);
        let (back, _) = PackSet::from_stored(Some(&off.stored_value()));
        assert!(!back.user()[0].enabled, "the switch is stored");
        assert!(back.with_enabled("acme.pack", true).template("acme.pack.t").is_some());
    }

    #[test]
    fn the_preview_reports_seal_issues_and_shadows() {
        let set = PackSet::bundled();
        // A pack whose Template takes a bundled id and whose Style takes a bundled preset id.
        let mut files = user_pack_files("acme.pack", "Acme");
        let m = serde_json::json!({
            "format": "knot-pack", "format_version": "1.0.0", "id": "acme.pack", "name": "Test", "version": "2.0.0",
            "languages": ["en"],
            "templates": [{ "file": "templates/t.knot", "id": "knot.plait.5x7", "title_id": "test-t" }],
        });
        files[0].1 = m.to_string().into_bytes();
        let classic = knotwork_format::presets::BUNDLED_STYLE_FILES[0].1.as_bytes().to_vec();
        files.push(("presets/classic.style.json".into(), classic));
        let built = archive::build(&files).unwrap();
        let p = preview_knotpack(&built.bytes, &set).unwrap();
        assert!(matches!(p.integrity, Integrity::Verified { .. }));
        assert!(p.installable(), "{:?}", p.issues);
        let codes: Vec<&str> = p.issues.iter().map(|i| i.code).collect();
        assert!(codes.contains(&"licence-missing") && codes.contains(&"id-reserved"), "{codes:?}");
        assert!(p.shadows.contains(&Shadow {
            id: "knot.plait.5x7".into(),
            kind: "template",
            hides: vec![DEFAULT_PACK_ID.into()]
        }));
        assert!(p.shadows.iter().any(|s| s.id == "knot.classic" && s.hides == ["bundled"]));
        assert_eq!(p.replaces, None);
        let set = set.with_user(p.user.clone());
        assert_eq!(set.shadows("acme.pack").len(), 2);
        assert_eq!(preview_knotpack(&built.bytes, &set).unwrap().replaces.as_deref(), Some("2.0.0"));
        // Edited after the build: shown, not installable.
        let mut opened = archive::open(&built.bytes).unwrap().files;
        opened.iter_mut().find(|(p, _)| p == "templates/t.knot").unwrap().1.push(b'\n');
        let edited = zip(&opened, Method::Deflate);
        let p = preview_knotpack(&edited, &PackSet::bundled()).unwrap();
        assert!(matches!(p.integrity, Integrity::Mismatch { .. }) && !p.installable());
        assert_eq!(import_knotpack(&edited, &PackSet::bundled()), Err(PackImportError::Damaged));
    }

    #[test]
    fn export_gives_the_users_archive_or_builds_the_bundled_pack() {
        let set = PackSet::bundled();
        let (name, bytes) = set.export(DEFAULT_PACK_ID).unwrap();
        assert_eq!(name, "knot.default-1.0.0.knotpack");
        let back = preview_knotpack(&bytes, &PackSet { bundled: vec![], user: vec![] }).unwrap();
        assert!(matches!(back.integrity, Integrity::Verified { .. }));
        assert_eq!(back.user.pack.templates.len(), default_pack().templates.len());
        let built = archive::build(&user_pack_files("acme.pack", "Acme")).unwrap();
        let set = set.with_user(import_knotpack(&built.bytes, &set).unwrap());
        assert_eq!(set.export("acme.pack").unwrap(), ("acme.pack-1.0.0.knotpack".into(), built.bytes));
        assert!(set.export("no.such").is_none());
    }

    #[test]
    fn broken_packs_are_refused_with_reasons() {
        let set = PackSet::bundled();
        assert!(matches!(import_knotpack(b"junk", &set), Err(PackImportError::Read(_))));
        let no_manifest = zip(&[("a/b/pack.json".into(), b"{}".to_vec())], Method::Stored);
        assert_eq!(import_knotpack(&no_manifest, &set), Err(PackImportError::NoManifest));
        // A message missing in a declared language is a validation error.
        let mut files = user_pack_files("acme.pack", "Acme");
        files.retain(|(p, _)| !p.ends_with(".ftl"));
        let err = import_knotpack(&zip(&files, Method::Stored), &set).unwrap_err();
        assert!(matches!(err, PackImportError::Invalid(_)), "{err:?}");
        let (s, errors) = PackSet::from_stored(Some(r#"[{"id":"x.y","zip":"!!"}]"#));
        assert_eq!((s.user().len(), errors.len()), (0, 1));
    }
}

// ───────────────────────────── Zoomorph glyphs ─────────────────────────────

thread_local! {
    /// The loaded packs' glyphs, for every layout of the app.
    static GLYPHS: std::cell::RefCell<Option<std::sync::Arc<knotwork_geom::GlyphLibrary>>> =
        const { std::cell::RefCell::new(None) };
    static GLYPH_REVISION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static INSTALLED_REVISION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static INSTALLED: std::cell::RefCell<PackSet> = std::cell::RefCell::new(PackSet::bundled());
}

/// Installs the glyphs (`heads/*.json`) of `set` for [`glyphs`]; later packs
/// shadow earlier ones. Call whenever the loaded packs change.
pub fn install_glyphs(set: &PackSet) {
    INSTALLED.with(|installed| {
        if *installed.borrow() != *set {
            *installed.borrow_mut() = set.clone();
            INSTALLED_REVISION.with(|r| r.set(r.get().checked_add(1).expect("installed revision exhausted")));
        }
    });
    let mut lib = knotwork_geom::GlyphLibrary::new();
    for p in set.packs() {
        for g in &p.glyphs {
            lib.insert(g.glyph.clone());
        }
    }
    let lib = (!lib.glyphs.is_empty()).then(|| std::sync::Arc::new(lib));
    GLYPHS.with(|g| {
        if *g.borrow() != lib {
            *g.borrow_mut() = lib;
            GLYPH_REVISION.with(|r| r.set(r.get().checked_add(1).expect("glyph revision exhausted")));
        }
    });
}

/// Revision of the effective installed glyph geometry and metadata. Changes on
/// replacement, enable/disable or removal, even if glyph ids are unchanged.
/// Include it in Scene cache keys and reject cooperative results started at an
/// older revision. Reinstalling an identical library preserves the revision.
pub fn glyph_revision() -> u64 {
    GLYPH_REVISION.with(std::cell::Cell::get)
}

/// Installed pack snapshot for effective Material/Profile/Tool resolution.
/// Updated by `install_glyphs` at the existing pack installation boundary.
pub fn installed() -> PackSet {
    INSTALLED.with(|set| set.borrow().clone())
}

/// Revision of installed content, including same-id Material/Profile/Tool replacements.
pub fn installed_revision() -> u64 {
    INSTALLED_REVISION.with(std::cell::Cell::get)
}

/// The installed pack glyphs, for `LayoutOptions::glyphs` (`None` when no
/// pack has any; geom's built-in library is behind them either way).
pub fn glyphs() -> Option<std::sync::Arc<knotwork_geom::GlyphLibrary>> {
    GLYPHS.with(|g| g.borrow().clone())
}

/// The glyphs a Zoomorph Termination can name, `(id, title)` sorted by id:
/// the built-in set and the installed packs'.
pub fn glyph_choices() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> =
        knotwork_geom::builtin_glyph_ids().map(|(id, _, title)| (id.to_owned(), title.to_owned())).collect();
    if let Some(lib) = glyphs() {
        for g in lib.glyphs.values() {
            if !v.iter().any(|(id, _)| *id == g.id) {
                v.push((g.id.clone(), g.title.clone()));
            }
        }
    }
    v.sort();
    v
}

/// The glyph a Zoomorph cut makes by default.
pub const DEFAULT_GLYPH: &str = "knot.heads.hound";
