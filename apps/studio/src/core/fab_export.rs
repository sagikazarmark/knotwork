//! The Export dialog's fabrication side: the Purpose → Profile → Material → Tool choice
//! with its filters and gates, the per-Purpose settings, the validation run
//! (lay out with the Frame and Islands, validate, preview) as a stepped job
//! the UI drives in slices, Fix application (`apply_fix_for` outcomes), the
//! remembered choice (Prefs and the Document's Fabrication settings), and
//! the export itself. Pure: no Dioxus; the UI hands the bytes to
//! `DocumentStore::export`.

use std::rc::Rc;

use knotwork_core::Knot;
use knotwork_fab::{
    Confidence, Construct, DesignDelta, ExportSettings, Fix, FixAction, FixOutcome, Format, Issue, LaserPolicy,
    LaserSpec, Location, Material, Param, PlotterMode, PlotterSpec, Profile, Purpose, Severity, StencilSpec, TestedBy,
    Tool, ValidationReport,
};
use knotwork_format::Document;
use knotwork_geom::kurbo::{Rect, Shape};
use knotwork_geom::{LayoutBuilder, LayoutOptions, Scene, Style};
use knotwork_render::{SvgOptions, View};

use super::ops::Op;
use super::quantity::{NumLocale, format_num};
use crate::i18n::{Arg, Msg, t, tf};

// ───────────────────────────── Purpose ─────────────────────────────

/// The Purposes the dialog lists (CNC, Solid and Chart
/// are shown disabled).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PurposeChoice {
    /// SVG / PNG for screens.
    #[default]
    Screen,
    /// True-scale PDF (the Print dialog).
    Print,
    /// Transfer sheet PDF (the Print dialog).
    Transfer,
    /// Cut stencil.
    CutStencil,
    /// Laser.
    Laser,
    /// Cutting plotter / pen plotter.
    Plotter,
    /// CNC.
    Cnc,
    /// 3D solid.
    Solid,
    /// Textile chart.
    Chart,
}

impl PurposeChoice {
    /// Every Purpose, in menu order.
    pub const ALL: [PurposeChoice; 9] = [
        PurposeChoice::Screen,
        PurposeChoice::Print,
        PurposeChoice::Transfer,
        PurposeChoice::CutStencil,
        PurposeChoice::Laser,
        PurposeChoice::Plotter,
        PurposeChoice::Cnc,
        PurposeChoice::Solid,
        PurposeChoice::Chart,
    ];

    /// The `knotwork-fab` Purpose.
    pub const fn purpose(self) -> Purpose {
        match self {
            PurposeChoice::Screen => Purpose::Screen,
            PurposeChoice::Print => Purpose::Print,
            PurposeChoice::Transfer => Purpose::TransferSheet,
            PurposeChoice::CutStencil => Purpose::CutStencil,
            PurposeChoice::Laser => Purpose::Laser,
            PurposeChoice::Plotter => Purpose::Plotter,
            PurposeChoice::Cnc => Purpose::Cnc,
            PurposeChoice::Solid => Purpose::Solid,
            PurposeChoice::Chart => Purpose::Chart,
        }
    }

    /// The Document / report spelling (`cut_stencil`).
    pub const fn key(self) -> &'static str {
        match self {
            PurposeChoice::Screen => "screen",
            PurposeChoice::Print => "print",
            PurposeChoice::Transfer => "transfer_sheet",
            PurposeChoice::CutStencil => "cut_stencil",
            PurposeChoice::Laser => "laser",
            PurposeChoice::Plotter => "plotter",
            PurposeChoice::Cnc => "cnc",
            PurposeChoice::Solid => "solid",
            PurposeChoice::Chart => "chart",
        }
    }

    /// Inverse of [`Self::key`] (also accepts `stencil` and `transfer`).
    pub fn from_key(k: &str) -> Option<PurposeChoice> {
        match k {
            "stencil" => Some(PurposeChoice::CutStencil),
            "transfer" => Some(PurposeChoice::Transfer),
            _ => Self::ALL.into_iter().find(|p| p.key() == k),
        }
    }

    /// The label's message id.
    pub fn label_id(self) -> &'static str {
        match self {
            PurposeChoice::Screen => "purpose-screen",
            PurposeChoice::Print => "purpose-print",
            PurposeChoice::Transfer => "purpose-transfer",
            PurposeChoice::CutStencil => "purpose-cut-stencil",
            PurposeChoice::Laser => "purpose-laser",
            PurposeChoice::Plotter => "purpose-plotter",
            PurposeChoice::Cnc => "purpose-cnc",
            PurposeChoice::Solid => "purpose-solid",
            PurposeChoice::Chart => "purpose-chart",
        }
    }

    /// Offered in this build (CNC, Solid, Chart: "coming later").
    pub const fn available(self) -> bool {
        !matches!(self, PurposeChoice::Cnc | PurposeChoice::Solid | PurposeChoice::Chart)
    }

    /// Handled by the fabrication panel of the Export dialog.
    pub const fn is_fab(self) -> bool {
        matches!(self, PurposeChoice::CutStencil | PurposeChoice::Laser | PurposeChoice::Plotter)
    }

    /// Handled by the Print settings (shown inside the Export dialog).
    pub const fn is_print(self) -> bool {
        matches!(self, PurposeChoice::Print | PurposeChoice::Transfer)
    }
}

// ───────────────────────────── Profiles, Materials, Tools ─────────────────────────────

/// Effective installed Profiles serving a Purpose, in preset order.
pub fn profiles_for(p: PurposeChoice) -> Vec<Profile> {
    super::fab_presets::EffectivePresets::installed_shared(&[])
        .map(|presets| presets.profiles.iter().filter(|pr| pr.serves(p.purpose())).cloned().collect())
        .unwrap_or_default()
}

/// Why a Material cannot be used with a Profile (shown
/// disabled with the gate's reason; mirrors check S06).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gate {
    /// PVC and the like must never be lasered.
    NeverLaser,
    /// Board stock is cut by a laser only.
    LaserOnly,
    /// Thicker than the cutter takes.
    TooThick {
        /// Material thickness, mm.
        t: f64,
        /// The cutter's limit, mm.
        max: f64,
    },
}

impl Gate {
    /// The reason in the UI language.
    pub fn text(self, loc: NumLocale) -> String {
        match self {
            Gate::NeverLaser => t("export-gate-never-laser"),
            Gate::LaserOnly => t("export-gate-laser-only"),
            Gate::TooThick { t: th, max } => tf(
                "export-gate-thickness",
                &[("t", Arg::from(format_num(th, 2, loc))), ("max", Arg::from(format_num(max, 2, loc)))],
            ),
        }
    }
}

/// The gate a Material meets with a Profile for a Purpose, if any.
pub fn gate(purpose: PurposeChoice, profile: &Profile, m: &Material) -> Option<Gate> {
    if profile.is_laser() && m.laser == LaserPolicy::Never {
        return Some(Gate::NeverLaser);
    }
    let blade = profile.is_plotter()
        || (purpose == PurposeChoice::CutStencil && !profile.is_laser() && profile.cutter.is_some());
    if blade && m.laser == LaserPolicy::Only {
        return Some(Gate::LaserOnly);
    }
    if let (Some(c), Some(t)) = (profile.cutter, m.thickness()) {
        for l in [c.max_thickness_mm, c.clearance_mm, c.blade_exposure_mm].into_iter().flatten() {
            if t > l + 1e-9 {
                return Some(Gate::TooThick { t, max: l });
            }
        }
    }
    None
}

/// One row of the Material list.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialEntry {
    /// The Material.
    pub material: Material,
    /// A user copy (calibrated), not a shipped preset.
    pub user: bool,
    /// Why it cannot be chosen with this Profile.
    pub gate: Option<Gate>,
    /// The weakest grade of the values this Purpose reads.
    pub confidence: Option<Confidence>,
    /// Who tested one of those values, if anyone.
    pub tested_by: Option<TestedBy>,
}

/// The graded values a Purpose reads from a Material.
fn graded_fields(p: PurposeChoice, m: &Material) -> Vec<&knotwork_fab::GradedMm> {
    let all = match p {
        PurposeChoice::CutStencil => vec![&m.min_bridge_mm, &m.min_feature_mm, &m.pencil_offset_mm, &m.thickness_mm],
        PurposeChoice::Laser => vec![&m.kerf_mm, &m.min_feature_mm, &m.min_piece_mm, &m.thickness_mm],
        _ => vec![&m.thickness_mm, &m.min_feature_mm],
    };
    all.into_iter().flatten().collect()
}

/// The Materials offered for a Purpose and Profile: stencil,
/// laser and plotter stock (not Solid or Chart grounds), hidden ones only once
/// tested; user copies first; each with its gate, confidence and test record.
pub fn materials_for(p: PurposeChoice, profile: &Profile, user: &[Material]) -> Vec<MaterialEntry> {
    let fits = |m: &Material| m.printability.is_none() && m.fabric.is_none();
    let Ok(presets) = super::fab_presets::EffectivePresets::installed_shared(user) else { return Vec::new() };
    let mut entries: Vec<_> = presets
        .materials
        .iter()
        .filter(|m| fits(m) && (!m.hidden || user.iter().any(|u| u.id == m.id)))
        .map(|m| {
            let is_user = user.iter().any(|u| u.id == m.id);
            let fields = graded_fields(p, m);
            MaterialEntry {
                material: m.clone(),
                user: is_user,
                gate: gate(p, profile, m),
                confidence: fields.iter().map(|g| g.confidence).max(),
                tested_by: fields.iter().find_map(|g| g.tested_by.clone()),
            }
        })
        .collect();
    entries.sort_by_key(|e| !e.user);
    entries
}

/// The one-letter grade and its message id (`V` verified, …).
pub fn confidence_badge(c: Confidence) -> (char, &'static str) {
    let id = match c {
        Confidence::Verified => "confidence-verified",
        Confidence::Supported => "confidence-supported",
        Confidence::Convention => "confidence-convention",
        Confidence::Unverified => "confidence-unverified",
    };
    (c.letter(), id)
}

/// A Tool preset by id.
pub fn tool_by_id(id: &str) -> Option<Tool> {
    super::fab_presets::EffectivePresets::installed_shared(&[]).ok()?.tool(id).cloned()
}

/// Effective installed Tools offered by fabrication and the Style panel.
pub fn tools() -> Vec<Tool> {
    super::fab_presets::EffectivePresets::installed_shared(&[]).map(|p| p.tools.clone()).unwrap_or_default()
}

// ───────────────────────────── dialog state ─────────────────────────────

/// Prefs keys of the remembered choice.
pub mod pref {
    /// Last Purpose.
    pub const PURPOSE: &str = "export.purpose";
    /// Last Profile.
    pub const PROFILE: &str = "export.profile";
    /// Last Material.
    pub const MATERIAL: &str = "export.material";
    /// The Tool the work is done with.
    pub const TOOL: &str = "export.tool";
    /// User Material copies (calibrated), a JSON array of preset files.
    pub const USER_MATERIALS: &str = "export.user_materials";
}

/// The fabrication dialog's state (kept while the dialog is closed).
#[derive(Clone, Debug, PartialEq)]
pub struct FabState {
    /// Independent output constraints, keyed by Purpose (including Print).
    pub sizes: std::collections::HashMap<PurposeChoice, super::export::JobSize>,
    /// Document-owned preset values, retained across missing/changed installations.
    pub presets_inline: knotwork_format::PresetsInline,
    /// Purpose.
    pub purpose: PurposeChoice,
    /// Profile id.
    pub profile: String,
    /// Material id.
    pub material: Option<String>,
    /// Tool id (K01; also drives the Style panel's warnings).
    pub tool: Option<String>,
    /// File type; `None` = the Profile's primary format.
    pub format: Option<Format>,
    /// Cut-stencil settings.
    pub stencil: StencilSpec,
    /// Laser settings.
    pub laser: LaserSpec,
    /// Plotter settings.
    pub plotter: PlotterSpec,
    /// The (Design, Style, glyph) revisions the stencil edits belong to.
    pub edits_for: Option<(u64, u64, u64)>,
    /// Calibrated user Materials.
    pub user_materials: Vec<Material>,
    /// A filename the user typed.
    pub filename: Option<String>,
}

impl Default for FabState {
    fn default() -> Self {
        let mut s = FabState {
            sizes: Default::default(),
            presets_inline: Default::default(),
            purpose: PurposeChoice::Screen,
            profile: "screen".into(),
            material: None,
            tool: None,
            format: None,
            stencil: StencilSpec::default(),
            laser: LaserSpec::default(),
            plotter: PlotterSpec::default(),
            edits_for: None,
            user_materials: Vec::new(),
            filename: None,
        };
        s.set_purpose(PurposeChoice::Screen);
        s
    }
}

/// The default Material of a Purpose (`pet_190`, the plotter default).
const DEFAULT_MATERIAL: &str = "pet_190";

/// Geometry identity of a stencil edit, including the installed Zoomorphs.
pub fn stencil_edit_identity(revs: (u64, u64)) -> (u64, u64, u64) {
    (revs.0, revs.1, super::packs::glyph_revision())
}

impl FabState {
    pub fn size_for(&self, purpose: PurposeChoice) -> super::export::JobSize {
        self.sizes.get(&purpose).copied().unwrap_or_default()
    }

    pub fn set_size(&mut self, purpose: PurposeChoice, size: super::export::JobSize) {
        if self.size_for(purpose) == size {
            return;
        }
        if purpose == PurposeChoice::CutStencil {
            self.stencil.edits.clear();
            self.edits_for = None;
        }
        if size == super::export::JobSize::AsDesigned {
            self.sizes.remove(&purpose);
        } else {
            self.sizes.insert(purpose, size);
        }
    }

    /// Display Profile (default while an invalid selection is being repaired).
    /// Validation and Artifact creation use `checked_profile` and report errors.
    pub fn profile(&self) -> Profile {
        if self.presets_inline.profiles.get(&self.profile).is_some() {
            return self
                .resolved_profile()
                .unwrap_or_else(|_| knotwork_fab::default_profile(self.purpose.purpose()).clone());
        }
        super::fab_presets::EffectivePresets::installed_shared(&self.user_materials)
            .ok()
            .and_then(|p| p.profile(&self.profile).filter(|p| p.serves(self.purpose.purpose())).cloned())
            .unwrap_or_else(|| knotwork_fab::default_profile(self.purpose.purpose()).clone())
    }

    /// Resolve the selected Profile and verify all selected installed Presets.
    pub fn checked_profile(&self) -> Result<Profile, String> {
        let profile = self.resolved_profile()?;
        if !profile.serves(self.purpose.purpose()) {
            return Err(format!("Profile {} is unavailable for this Purpose", self.profile));
        }
        if let Some(id) = &self.material {
            self.resolved_material(id)?;
        }
        if let Some(id) = &self.tool {
            self.tool().ok_or_else(|| format!("Tool {id} is unavailable"))?;
        }
        Ok(profile)
    }

    fn resolved_profile(&self) -> Result<Profile, String> {
        super::fab_presets::referenced_profile(&self.presets_inline, &self.user_materials, &self.profile)
    }

    fn resolved_material(&self, id: &str) -> Result<Material, String> {
        super::fab_presets::referenced_material(&self.presets_inline, &self.user_materials, id)
    }

    /// The Material in use (user copies first).
    pub fn material(&self) -> Option<Material> {
        let id = self.material.as_deref()?;
        if self.presets_inline.materials.get(id).is_some() {
            return self.resolved_material(id).ok();
        }
        super::fab_presets::EffectivePresets::installed_shared(&self.user_materials).ok()?.material(id).cloned()
    }

    /// The Tool, if one is chosen.
    pub fn tool(&self) -> Option<Tool> {
        let id = self.tool.as_deref()?;
        super::fab_presets::EffectivePresets::installed_shared(&self.user_materials).ok()?.tool(id).cloned()
    }

    /// The Materials offered now.
    pub fn materials(&self) -> Vec<MaterialEntry> {
        let profile = self.profile();
        let mut entries = materials_for(self.purpose, &profile, &self.user_materials);
        if let Some(id) = &self.material
            && self.presets_inline.materials.get(id).is_some()
            && let Ok(m) = self.resolved_material(id)
        {
            let fields = graded_fields(self.purpose, &m);
            let entry = MaterialEntry {
                material: m.clone(),
                user: false,
                gate: gate(self.purpose, &profile, &m),
                confidence: fields.iter().map(|g| g.confidence).max(),
                tested_by: fields.iter().find_map(|g| g.tested_by.clone()),
            };
            if let Some(old) = entries.iter_mut().find(|e| e.material.id == *id) {
                *old = entry;
            } else {
                entries.push(entry);
            }
        }
        entries
    }

    /// The file type the export writes.
    pub fn format(&self) -> Format {
        let p = self.profile();
        self.format.filter(|f| p.accepts(*f)).unwrap_or(p.format)
    }

    /// The formats the Profile accepts (primary first).
    pub fn formats(&self) -> Vec<Format> {
        let p = self.profile();
        let mut v = vec![p.format];
        v.extend(p.alt_formats.iter().copied().filter(|f| matches!(f, Format::Svg | Format::Dxf)));
        v
    }

    /// Chooses a Purpose: keeps the Profile when it serves it, else the first
    /// that does; keeps the Material when it passes the gates, else the
    /// default (`pet_190`) or the first that passes.
    pub fn set_purpose(&mut self, p: PurposeChoice) {
        self.purpose = p;
        let profiles = profiles_for(p);
        if !profiles.iter().any(|pr| pr.id == self.profile) {
            self.profile = profiles.first().map_or_else(|| "generic_svg".into(), |pr| pr.id.to_string());
        }
        self.fix_material();
        self.format = None;
    }

    /// Chooses a Profile (ignored when it does not serve the Purpose).
    pub fn set_profile(&mut self, id: &str) -> bool {
        if !profiles_for(self.purpose).iter().any(|p| p.id == id) {
            return false;
        }
        self.profile = id.to_string();
        if self.format.is_some_and(|f| !self.profile().accepts(f)) {
            self.format = None;
        }
        self.fix_material();
        true
    }

    /// Chooses a Material (ignored when gated or unknown).
    pub fn set_material(&mut self, id: &str) -> bool {
        let ok = self.materials().iter().any(|e| e.material.id == id && e.gate.is_none());
        if ok {
            self.material = Some(id.to_string());
        }
        ok
    }

    fn fix_material(&mut self) {
        if !self.purpose.is_fab() {
            return;
        }
        let entries = self.materials();
        let ok = |id: &str| entries.iter().any(|e| e.material.id == id && e.gate.is_none());
        if self.material.as_deref().is_some_and(ok) {
            return;
        }
        self.material = if ok(DEFAULT_MATERIAL) {
            Some(DEFAULT_MATERIAL.into())
        } else {
            entries.iter().find(|e| e.gate.is_none()).map(|e| e.material.id.to_string())
        };
    }

    /// Adds (or replaces) a user Material and selects it.
    pub fn add_user_material(&mut self, m: Material) {
        let id = m.id.to_string();
        self.presets_inline.materials.0.retain(|(key, _)| key != &id);
        self.user_materials.retain(|u| u.id != m.id);
        self.user_materials.insert(0, m);
        self.set_material(&id);
    }

    /// What a validation at `revs` actually uses: no filename, and the stencil
    /// edits only while they belong to `revs` (two states with the same
    /// effective form validate the same).
    pub fn effective(&self, revs: (u64, u64)) -> FabState {
        let mut s = self.clone();
        s.filename = None;
        if s.edits_for != Some(stencil_edit_identity(revs)) {
            s.stencil.edits.clear();
        }
        s.edits_for = None;
        s
    }

    /// True when the Purpose cuts material around a Frame.
    pub fn framed(&self) -> bool {
        self.purpose == PurposeChoice::CutStencil || (self.purpose == PurposeChoice::Laser && self.laser.stencil)
    }

    /// The layout options of the Purpose: the Frame
    /// and geom's stencil analysis when framed.
    pub fn layout_options(&self) -> LayoutOptions {
        let margin = self.framed().then_some(self.stencil.frame_margin_mm);
        super::scene_prep::layout_options(
            false,
            LayoutOptions { frame_margin_mm: margin, with_islands: margin.is_some(), ..LayoutOptions::default() },
        )
    }

    /// The export settings (stencil edits only while they belong to `revs`).
    pub fn settings(&self, style: &Style, revs: (u64, u64), force: bool) -> ExportSettings {
        let mut stencil = self.stencil.clone();
        if self.edits_for != Some(stencil_edit_identity(revs)) {
            stencil.edits.clear();
        }
        ExportSettings {
            style: style.clone(),
            format: Some(self.format()),
            stencil: Some(stencil),
            laser: Some(self.laser.clone()),
            plotter: Some(self.plotter.clone()),
            force,
            tool: self.tool(),
            ..ExportSettings::default()
        }
    }

    /// Takes the Purpose specs of new settings (a Settings fix outcome).
    fn absorb(&mut self, s: &ExportSettings) {
        if let Some(st) = &s.stencil {
            self.stencil = st.clone();
        }
        if let Some(l) = &s.laser {
            self.laser = l.clone();
        }
        if let Some(p) = &s.plotter {
            self.plotter = p.clone();
        }
    }

    /// Applies a Fix: Profile and Material switches are the
    /// dialog's own; everything else goes through `knotwork_fab::apply_fix_for`.
    /// Settings and stencil geometry edits land in this state (re-validate);
    /// a Design change comes back for the caller to commit as one undo entry.
    pub fn apply_fix(&mut self, fix: &Fix, scene: &Scene, style: &Style, revs: (u64, u64)) -> FixEffect {
        match &fix.action {
            FixAction::SwitchProfile { profile } => {
                return if self.set_profile(profile) {
                    FixEffect::Revalidate
                } else {
                    FixEffect::Message("fab-fix-not-applicable".into())
                };
            }
            FixAction::SwitchMaterial { material } => {
                return if self.set_material(material) {
                    FixEffect::Revalidate
                } else {
                    FixEffect::Message("fab-fix-not-applicable".into())
                };
            }
            _ => {}
        }
        let settings = self.settings(style, revs, false);
        let material = self.material();
        let profile = match self.checked_profile() {
            Ok(p) => p,
            Err(e) => return FixEffect::Message(e),
        };
        match knotwork_fab::apply_fix_for(fix, scene, &profile, material.as_ref(), &settings) {
            FixOutcome::Settings(s) => {
                self.absorb(&s);
                FixEffect::Revalidate
            }
            FixOutcome::Geometry(g) => {
                self.absorb(&g.settings);
                self.edits_for = Some(stencil_edit_identity(revs));
                FixEffect::Revalidate
            }
            FixOutcome::DesignEdit(d) => FixEffect::Design(d),
            FixOutcome::Unapplicable(id) => FixEffect::Message(id.to_string()),
        }
    }

    // ── remembered choice ──────────────────────────────────────────────

    /// Restores the choice: the Document's Fabrication settings first, then Prefs;
    /// the Tool and user Materials from Prefs.
    pub fn restore(get: impl Fn(&str) -> Option<String>, doc: Option<&Document>) -> FabState {
        let mut s = FabState {
            presets_inline: doc.map(|d| d.presets_inline.clone()).unwrap_or_default(),
            user_materials: get(pref::USER_MATERIALS).map(|j| parse_user_materials(&j)).unwrap_or_default(),
            ..FabState::default()
        };
        let fab = doc.and_then(|d| d.fabrication.as_ref());
        // A Document without settings means Screen/defaults, not the previous
        // Document's last choice. Legacy Prefs apply only without a Document.
        let pick =
            |doc_v: Option<&String>, key: &str| doc_v.cloned().or_else(|| doc.is_none().then(|| get(key)).flatten());
        let purpose =
            pick(fab.and_then(|f| f.purpose.as_ref()), pref::PURPOSE).and_then(|k| PurposeChoice::from_key(&k));
        if let Some(p) = purpose.filter(|p| p.available()) {
            s.set_purpose(p);
        }
        if let Some(pr) = pick(fab.and_then(|f| f.profile.as_ref()), pref::PROFILE) {
            s.profile = pr;
        }
        if let Some(m) = pick(fab.and_then(|f| f.material.as_ref()), pref::MATERIAL) {
            s.material = Some(m);
        }
        if let Some(f) = fab {
            s.material = f.material.clone();
        }
        s.tool = get(pref::TOOL);
        if let Some(f) = fab {
            s.restore_specs(f);
        }
        s
    }

    /// The Prefs entries to store (`None` removes the key).
    pub fn pref_entries(&self) -> Vec<(&'static str, Option<String>)> {
        vec![
            (pref::TOOL, self.tool.clone()),
            (
                pref::USER_MATERIALS,
                (!self.user_materials.is_empty()).then(|| write_user_materials(&self.user_materials)),
            ),
        ]
    }

    /// The Document's Fabrication settings for this choice (embedded in
    /// exports; `forced` records a Force export).
    pub fn fabrication_dto(&self, forced: bool) -> knotwork_format::FabricationDto {
        let mut dto = knotwork_format::FabricationDto::default();
        self.write_fabrication(&mut dto, forced);
        dto
    }

    /// Capture referenced Profile/Material values without overwriting preserved
    /// snapshots with a newer installation. Tools have no inline contract.
    pub fn write_snapshots(&self, document: &mut Document) -> Result<(), String> {
        use knotwork_format::presets::PresetKind;
        self.checked_profile()?;
        let profile = super::fab_presets::referenced(
            &self.presets_inline,
            &self.user_materials,
            PresetKind::Profile,
            &self.profile,
        )?;
        document.presets_inline.profiles.insert(
            self.profile.clone(),
            self.presets_inline
                .profiles
                .get(&self.profile)
                .cloned()
                .map(Ok)
                .unwrap_or_else(|| profile.snapshot().map_err(|e| e.to_string()))?,
        );
        if let Some(id) = &self.material {
            let material =
                super::fab_presets::referenced(&self.presets_inline, &self.user_materials, PresetKind::Material, id)?;
            document.presets_inline.materials.insert(
                id.clone(),
                self.presets_inline
                    .materials
                    .get(id)
                    .cloned()
                    .map(Ok)
                    .unwrap_or_else(|| material.snapshot().map_err(|e| e.to_string()))?,
            );
        }
        Ok(())
    }
}

// DTO conversion stays here: neither knotwork-format nor knotwork-fab depends on the other.
use serde_json::{Value, json};

impl super::state::Session {
    /// Persist output settings without invalidating Knot/Scene geometry. The Session's
    /// saved-Document comparison observes this change for Save, recovery and navigation.
    pub fn set_output_fabrication(&mut self, settings: knotwork_format::FabricationDto) {
        self.doc.document.fabrication = Some(settings);
    }
}

/// Merge owned fields while retaining future/other Purpose settings, including nested keys.
pub fn merge_output_value(into: &mut Value, value: Value) {
    if let (Some(dst), Some(src)) = (into.as_object_mut(), value.as_object()) {
        for (k, v) in src {
            merge_output_value(dst.entry(k.clone()).or_insert(Value::Null), v.clone());
        }
    } else {
        *into = value;
    }
}

/// Update one Purpose's spec without removing unknown keys.
pub fn merge_output_spec(dto: &mut knotwork_format::FabricationDto, key: &str, value: Value) {
    let mut previous = dto.specs.get(key).cloned().unwrap_or(Value::Null);
    merge_output_value(&mut previous, value);
    dto.specs.insert(key.into(), previous);
}

/// A physical quantity in the Document's unit-bearing spelling.
pub fn mm_value(mm: f64) -> Value {
    json!({"value": mm, "unit": "mm"})
}

/// Read a physical quantity, or a legacy explicitly-mm number. Non-finite values are rejected.
pub fn value_mm(v: &Value) -> Option<f64> {
    let n = if let Some(n) = v.as_f64() {
        n
    } else {
        v.get("value")?.as_f64()?
            * match v.get("unit")?.as_str()? {
                "mm" => 1.0,
                "in" => 25.4,
                _ => return None,
            }
    };
    n.is_finite().then_some(n)
}

fn opt_mm(v: Option<f64>) -> Value {
    v.map(mm_value).unwrap_or(Value::Null)
}
fn length(v: &Value, key: &str, legacy: &str) -> Option<f64> {
    value_mm(v.get(key).or_else(|| v.get(legacy))?)
}
fn number(v: &Value, key: &str, default: f64) -> f64 {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite()).unwrap_or(default)
}
fn boolean(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}
fn word<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn order_value(v: Option<knotwork_fab::CutOrder>) -> Value {
    v.map(|o| json!(o.as_str())).unwrap_or(Value::Null)
}
fn read_order(v: &Value) -> Option<knotwork_fab::CutOrder> {
    match word(v, "cut_order") {
        "inner_first" => Some(knotwork_fab::CutOrder::InnerFirst),
        "small_first" => Some(knotwork_fab::CutOrder::SmallFirst),
        "as_is" => Some(knotwork_fab::CutOrder::AsIs),
        _ => None,
    }
}
fn bed_value(v: Option<&knotwork_fab::Bed>) -> Value {
    v.map(|b| json!({"id": b.id, "label": b.label, "width": mm_value(b.w_mm), "height": mm_value(b.h_mm), "confidence": b.confidence.letter().to_string()})).unwrap_or(Value::Null)
}
fn read_bed(v: &Value) -> Option<knotwork_fab::Bed> {
    Some(knotwork_fab::Bed {
        id: word(v, "id").to_string().into(),
        label: word(v, "label").to_string().into(),
        w_mm: length(v, "width", "w_mm")?,
        h_mm: length(v, "height", "h_mm")?,
        confidence: match word(v, "confidence") {
            "V" => Confidence::Verified,
            "S" => Confidence::Supported,
            "C" => Confidence::Convention,
            _ => Confidence::Unverified,
        },
    })
}

impl FabState {
    /// Writes every supported Fabrication spec, preserving the rest of the envelope.
    pub fn write_fabrication(&self, dto: &mut knotwork_format::FabricationDto, forced: bool) {
        use knotwork_fab::*;
        for purpose in PurposeChoice::ALL.into_iter().filter(|p| p.is_print() || p.is_fab()) {
            let size = self.size_for(purpose);
            if size != super::export::JobSize::AsDesigned
                || dto.specs.get(purpose.key()).is_some_and(|v| v.get("size_by").is_some())
            {
                let (basis, mm) = size.parts();
                merge_output_spec(dto, purpose.key(), json!({"size_by": basis, "longest_side": mm_value(mm)}));
            }
        }
        dto.purpose = Some(self.purpose.key().into());
        dto.profile = Some(self.profile.clone());
        dto.material = self.material.clone();
        if forced {
            dto.ext.insert("forced".into(), json!(true));
        } else {
            dto.ext.remove("forced");
        }
        dto.ext.insert("format".into(), self.format.map(|f| json!(f.ext())).unwrap_or(Value::Null));
        let s = &self.stencil;
        let registration = match s.registration {
            RegistrationKind::None => json!({"kind": "none"}),
            RegistrationKind::CrosshairSlots { arm_mm, slot_mm } => {
                json!({"kind": "crosshair", "arm": mm_value(arm_mm), "slot": opt_mm(slot_mm)})
            }
            RegistrationKind::PencilTick { dia_mm } => json!({"kind": "tick", "diameter": mm_value(dia_mm)}),
        };
        let edits: Vec<Value> = s
            .edits
            .iter()
            .map(|e| match e {
                StencilEdit::AddBridge { from, to, width_mm } => {
                    json!({"kind": "add_bridge", "from": from, "to": to, "width": mm_value(*width_mm)})
                }
                StencilEdit::MergeIsland { at } => json!({"kind": "merge_island", "at": at}),
            })
            .collect();
        let stencil = json!({
            "frame_margin": mm_value(s.frame_margin_mm), "pencil_offset": opt_mm(s.pencil_offset_mm),
            "tool": match s.tool { TracingTool::Pencil05 => "pencil05", TracingTool::Pencil07 => "pencil07", TracingTool::Fineliner04 => "fineliner04", TracingTool::Paint => "paint" },
            "bridge_k": s.bridge_k, "max_bridge_length": opt_mm(s.max_bridge_length_mm), "repeat": opt_mm(s.repeat_mm),
            "cut_order": order_value(s.cut_order), "simplify": opt_mm(s.simplify_mm), "registration": registration,
            "registration_pair": s.registration_pair, "asymmetry_notch": s.asymmetry_notch, "flip_set": s.flip_set,
            "two_layer": s.two_layer.map(|t| json!({"overlap": mm_value(t.overlap_mm), "shared_marks": t.shared_marks})),
            "mat_tiling": s.mat_tiling.as_ref().map(|t| json!({"mat": bed_value(t.mat.as_ref()), "tabs": t.tabs})), "edits": edits,
        });
        let l = &self.laser;
        let laser = json!({
            "bed": bed_value(l.bed.as_ref()), "kerf": l.kerf.map(|k| k.as_str()), "kerf_width": opt_mm(l.kerf_mm),
            "score_under_gaps": l.score_under_gaps, "engrave_regions": l.engrave_regions, "stencil": l.stencil,
            "score": match l.score { ScoreLines::Centrelines => "centrelines", ScoreLines::Edges => "edges", ScoreLines::None => "none" },
            "engrave_parity": match l.engrave_parity { RegionParity::A => "a", RegionParity::B => "b", RegionParity::Both => "both" },
            "engrave_ribbons": l.engrave_ribbons,
            "shading": l.shading.map(|s| json!({"pattern": if s.pattern == HatchPattern::CrossHatch { "cross_hatch" } else { "hatch" }, "spacing": mm_value(s.spacing_mm), "angle_deg": s.angle_deg, "inset": mm_value(s.inset_mm)})),
            "layers": {"cut": l.layers.cut, "score": l.layers.score, "engrave": l.layers.engrave, "registration": l.layers.registration}, "cut_order": order_value(l.cut_order),
        });
        let p = &self.plotter;
        let plotter = json!({
            "mat": bed_value(p.mat.as_ref()), "mode": if p.mode == PlotterMode::Draw { "draw" } else { "cut" },
            "order": match p.order { PathOrder::Strand => "strand", PathOrder::Layer => "layer", PathOrder::InnerFirst => "inner-first" }, "under_gap": match p.under_gap { PenGap::None => Value::Null, PenGap::Mm(v) => mm_value(v) }, "pen_width": mm_value(p.pen_width_mm),
        });
        for (key, v) in [("cut_stencil", stencil), ("laser", laser), ("plotter", plotter)] {
            merge_output_spec(dto, key, v);
        }
    }

    fn restore_specs(&mut self, dto: &knotwork_format::FabricationDto) {
        use knotwork_fab::*;
        for purpose in PurposeChoice::ALL.into_iter().filter(|p| p.is_print() || p.is_fab()) {
            if let Some(v) = dto.specs.get(purpose.key())
                && let Some(basis) = v.get("size_by").and_then(Value::as_str)
                && let Some(mm) = v.get("longest_side").and_then(value_mm).filter(|n| n.is_finite() && *n > 0.0)
            {
                self.set_size(purpose, super::export::JobSize::from_parts(basis, mm));
            }
        }
        self.format = dto
            .ext
            .get("format")
            .and_then(Value::as_str)
            .and_then(|f| self.formats().into_iter().find(|x| x.ext() == f));
        if let Some(v) = dto.specs.get("cut_stencil") {
            let s = &mut self.stencil;
            s.frame_margin_mm = length(v, "frame_margin", "frame_margin_mm").unwrap_or(s.frame_margin_mm);
            s.pencil_offset_mm = length(v, "pencil_offset", "pencil_offset_mm");
            s.tool = match word(v, "tool") {
                "pencil07" => TracingTool::Pencil07,
                "fineliner04" => TracingTool::Fineliner04,
                "paint" => TracingTool::Paint,
                _ => TracingTool::Pencil05,
            };
            s.bridge_k = v.get("bridge_k").and_then(Value::as_f64);
            s.max_bridge_length_mm = length(v, "max_bridge_length", "max_bridge_length_mm");
            s.repeat_mm = length(v, "repeat", "repeat_mm");
            s.cut_order = read_order(v);
            s.simplify_mm = length(v, "simplify", "simplify_mm");
            if let Some(r) = v.get("registration") {
                s.registration = match r.as_str().unwrap_or_else(|| word(r, "kind")) {
                    "none" => RegistrationKind::None,
                    "tick" => RegistrationKind::PencilTick { dia_mm: length(r, "diameter", "dia_mm").unwrap_or(2.0) },
                    _ => RegistrationKind::CrosshairSlots {
                        arm_mm: length(r, "arm", "arm_mm").unwrap_or(6.0),
                        slot_mm: length(r, "slot", "slot_mm"),
                    },
                };
            }
            s.registration_pair = boolean(v, "registration_pair", s.registration_pair);
            s.asymmetry_notch = boolean(v, "asymmetry_notch", s.asymmetry_notch);
            s.flip_set = boolean(v, "flip_set", s.flip_set);
            s.two_layer = v.get("two_layer").filter(|v| v.is_object() || **v == json!(true)).map(|t| TwoLayerSpec {
                overlap_mm: length(t, "overlap", "overlap_mm").unwrap_or(0.75),
                shared_marks: boolean(t, "shared_marks", true),
            });
            s.mat_tiling = v
                .get("mat_tiling")
                .filter(|v| v.is_object() || **v == json!(true))
                .map(|t| MatTiling { mat: t.get("mat").and_then(read_bed), tabs: boolean(t, "tabs", true) });
            let point = |v: &Value, k: &str| -> Option<[f64; 2]> {
                let a = v.get(k)?.as_array()?;
                Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
            };
            s.edits = v
                .get("edits")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|e| match word(e, "kind") {
                    "add_bridge" => Some(StencilEdit::AddBridge {
                        from: point(e, "from")?,
                        to: point(e, "to")?,
                        width_mm: length(e, "width", "width_mm")?,
                    }),
                    "merge_island" => Some(StencilEdit::MergeIsland { at: point(e, "at")? }),
                    _ => None,
                })
                .collect();
        }
        if let Some(v) = dto.specs.get("laser") {
            let l = &mut self.laser;
            l.bed = v.get("bed").and_then(read_bed);
            l.kerf = match word(v, "kerf") {
                "baked" => Some(KerfMode::Baked),
                "cam" => Some(KerfMode::Cam),
                "none" => Some(KerfMode::None),
                _ => None,
            };
            l.kerf_mm = length(v, "kerf_width", "kerf_mm");
            l.score_under_gaps = boolean(v, "score_under_gaps", l.score_under_gaps);
            l.engrave_regions = boolean(v, "engrave_regions", l.engrave_regions);
            l.stencil = boolean(v, "stencil", l.stencil);
            l.score = match word(v, "score") {
                "edges" => ScoreLines::Edges,
                "none" => ScoreLines::None,
                _ => ScoreLines::Centrelines,
            };
            l.engrave_parity = match word(v, "engrave_parity") {
                "a" => RegionParity::A,
                "b" => RegionParity::B,
                _ => RegionParity::Both,
            };
            l.engrave_ribbons = boolean(v, "engrave_ribbons", l.engrave_ribbons);
            l.shading = v.get("shading").filter(|s| s.is_object()).map(|s| Shading {
                pattern: if word(s, "pattern") == "cross_hatch" {
                    HatchPattern::CrossHatch
                } else {
                    HatchPattern::Hatch
                },
                spacing_mm: length(s, "spacing", "spacing_mm").unwrap_or(0.5),
                angle_deg: number(s, "angle_deg", 45.0),
                inset_mm: length(s, "inset", "inset_mm").unwrap_or(0.0),
            });
            if let Some(s) = v.get("layers") {
                l.layers = LayerSelection {
                    cut: boolean(s, "cut", true),
                    score: boolean(s, "score", true),
                    engrave: boolean(s, "engrave", true),
                    registration: boolean(s, "registration", true),
                };
            }
            l.cut_order = read_order(v);
        }
        if let Some(v) = dto.specs.get("plotter") {
            let p = &mut self.plotter;
            p.mat = v.get("mat").and_then(read_bed);
            p.mode = if word(v, "mode") == "draw" { PlotterMode::Draw } else { PlotterMode::Cut };
            p.order = PathOrder::parse(word(v, "order")).unwrap_or_default();
            p.under_gap = v.get("under_gap").and_then(value_mm).map_or(PenGap::None, PenGap::Mm);
            p.pen_width_mm = length(v, "pen_width", "pen_width_mm").unwrap_or(p.pen_width_mm);
        }
    }
}

/// What applying a Fix asks of the caller.
#[derive(Clone, Debug, PartialEq)]
pub enum FixEffect {
    /// The dialog settings changed: validate again.
    Revalidate,
    /// Commit this Design change (one undo entry) and validate again.
    Design(DesignDelta),
    /// Nothing changed; the Fluent id says why.
    Message(String),
}

/// The undoable Style change of a Design fix (scale to legal, widen Gap).
pub fn design_fix_op(doc: &Document, d: &DesignDelta) -> Option<Op> {
    let mut after = doc.style.clone();
    (d.apply_to_style(&mut after) && after != doc.style)
        .then(|| Op::SetStyle { before: Box::new(doc.style.clone()), after: Box::new(after) })
}

/// The history label of an applied Fix.
pub fn fix_history_label(fix: &Fix, loc: NumLocale) -> Msg {
    Msg::new("history-apply-fix").arg("fix", fix_label(fix, loc))
}

// ── user Materials as preset files ─────────────────────────────────────

/// A user Material as a `knot-preset-material` file.
pub fn material_preset_bytes(m: &Material) -> Result<Vec<u8>, String> {
    knotwork_format::presets::write_material(&super::fab_presets::material_to_preset(m)).map_err(|e| e.to_string())
}

/// Parses a `knot-preset-material` file.
pub fn material_from_bytes(bytes: &[u8]) -> Result<Material, String> {
    let p = knotwork_format::presets::parse_material(bytes).map_err(|e| e.to_string())?;
    super::fab_presets::material_from_preset(&p)
}

fn write_user_materials(ms: &[Material]) -> String {
    let items: Vec<serde_json::Value> = ms
        .iter()
        .filter_map(|m| material_preset_bytes(m).ok())
        .filter_map(|b| serde_json::from_slice(&b).ok())
        .collect();
    serde_json::Value::Array(items).to_string()
}

/// The calibrated user Materials stored under [`pref::USER_MATERIALS`].
pub fn parse_user_materials(json: &str) -> Vec<Material> {
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    items.iter().filter_map(|v| material_from_bytes(v.to_string().as_bytes()).ok()).collect()
}

// ───────────────────────────── the validation run ─────────────────────────────

/// What a Scene was laid out for: re-validation with the same key reuses it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneKey {
    /// Output sizing changes geometry without changing the editable Design.
    pub size: super::export::JobSize,
    /// Design revision.
    pub design_rev: u64,
    /// Style revision.
    pub style_rev: u64,
    /// Installed Zoomorph geometry used to prepare this Scene.
    pub glyph_rev: u64,
    /// Purpose.
    pub purpose: Purpose,
    /// Frame margin when framed.
    pub frame_margin_mm: Option<f64>,
}

impl SceneKey {
    /// The key of a state at revisions `revs`.
    pub fn of(state: &FabState, revs: (u64, u64)) -> SceneKey {
        SceneKey {
            size: state.size_for(state.purpose),
            design_rev: revs.0,
            style_rev: revs.1,
            glyph_rev: super::packs::glyph_revision(),
            purpose: state.purpose.purpose(),
            frame_margin_mm: state.layout_options().frame_margin_mm,
        }
    }
}

/// The preview: an SVG in list mm and the Scene → list offset.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    /// SVG text.
    pub svg: String,
    /// Scene → list translation (`list = scene + offset`).
    pub offset: (f64, f64),
    /// List size, mm.
    pub size: (f64, f64),
}

impl Preview {
    /// A Scene point in preview (list) mm.
    pub fn to_list(&self, at: (f64, f64)) -> (f64, f64) {
        (at.0 + self.offset.0, at.1 + self.offset.1)
    }
}

/// The outcome of a validation run.
#[derive(Clone, Debug)]
pub struct FabResult {
    /// Pitch used for validation, preview and the embedded Document.
    pub cell: knotwork_geom::Quantity,
    /// Installed Presets used for validation and preview.
    pub presets_rev: u64,
    /// The laid-out Scene.
    pub scene: Rc<Scene>,
    /// What it was laid out for.
    pub key: SceneKey,
    /// The settings it was checked with.
    pub state: FabState,
    /// The report.
    pub report: ValidationReport,
    /// The preview, or why it could not be drawn.
    pub preview: Result<Preview, String>,
}

impl FabResult {
    /// There is no artifact to override a validation warning for.
    pub fn empty_output(&self) -> bool {
        self.report.issues.iter().any(|issue| issue.message_id == "fab-c10-empty")
    }

    /// S12 is shared with Print, but open ends in a stencil are cut geometry.
    pub fn finding_text(&self, issue: &Issue, loc: NumLocale) -> String {
        if self.state.framed() && issue.message_id == "fab-s12-validity" {
            let open = matches!(issue.params.get("validity"), Some(Param::Text(s)) if s.contains("open"));
            let id = if open { "fab-stencil-open" } else { "fab-stencil-validity" };
            return render(id, &issue.params, loc);
        }
        issue_text(issue, loc)
    }

    /// Validation, Fixes and Force approval apply only to these exact inputs.
    pub fn is_current(&self, state: &FabState, revs: (u64, u64)) -> bool {
        self.presets_rev == super::packs::installed_revision()
            && self.key == SceneKey::of(state, revs)
            && self.state.effective(revs) == state.effective(revs)
    }
}

enum Stage {
    Layout(Box<LayoutBuilder>),
    Check(Rc<Scene>),
    Preview(Rc<Scene>, Box<ValidationReport>),
    Done(Box<FabResult>),
    Failed(String),
}

/// Layout units per step of a slice (`LayoutBuilder::step`).
pub const RUN_BUDGET: usize = 2000;

/// A validation run in steps: lay the
/// Design out for the Purpose (with the Frame and Islands when framed), then
/// validate, then draw the preview. The UI calls [`FabRun::step`] in slices
/// and yields between them, so a big Design never freezes the dialog.
pub struct FabRun {
    presets_rev: u64,
    stage: Stage,
    state: FabState,
    style: Style,
    key: SceneKey,
}

impl FabRun {
    /// Starts a run; `cached` is reused when it was laid out for the same key.
    pub fn new(
        knot: &Knot,
        doc: &Document,
        state: &FabState,
        revs: (u64, u64),
        cached: Option<(Rc<Scene>, SceneKey)>,
    ) -> FabRun {
        let key = SceneKey::of(state, revs);
        let style = super::scene_prep::style(&doc.style, &doc.design);
        let stage = match state.checked_profile() {
            Err(e) => Stage::Failed(e),
            Ok(_) => match cached.filter(|(_, k)| *k == key) {
                Some((scene, _)) => Stage::Check(scene),
                None => {
                    match LayoutBuilder::new(
                        knot,
                        &doc.design,
                        &style,
                        state.purpose.purpose(),
                        &state.layout_options(),
                    ) {
                        Ok(b) => Stage::Layout(Box::new(b)),
                        Err(e) => Stage::Failed(super::export::geometry_error(e)),
                    }
                }
            },
        };
        let mut st = state.clone();
        if st.edits_for != Some(stencil_edit_identity(revs)) {
            st.stencil.edits.clear();
            st.edits_for = None;
        }
        FabRun { stage, state: st, style, key, presets_rev: super::packs::installed_revision() }
    }

    /// Advances about `budget` units; true when finished.
    pub fn step(&mut self, budget: usize) -> bool {
        if self.presets_rev != super::packs::installed_revision() {
            self.stage = Stage::Failed("Installed Presets changed; validate Fabrication again.".into());
            return true;
        }
        if self.key.glyph_rev != super::packs::glyph_revision() {
            self.stage = Stage::Failed("Installed Zoomorphs changed; validate Fabrication again.".into());
            return true;
        }
        let stage = std::mem::replace(&mut self.stage, Stage::Failed(String::new()));
        self.stage = match stage {
            Stage::Layout(mut b) => {
                if b.step(budget).is_finished() {
                    match b.finish() {
                        Ok(s) => Stage::Check(Rc::new(super::scene_prep::finish(s, &self.style))),
                        Err(e) => Stage::Failed(super::export::geometry_error(e)),
                    }
                } else {
                    Stage::Layout(b)
                }
            }
            Stage::Check(scene) => {
                // A fixed material margin must never silently reduce the
                // requested footprint, even if a layout has extra geometry.
                let constraint = match self.key.size {
                    super::export::JobSize::Artwork(target) => Some((scene.bounds, target)),
                    super::export::JobSize::Frame(target) => Some((scene.frame.unwrap_or_default(), target)),
                    _ => None,
                };
                if let Some((bounds, target)) = constraint
                    && (bounds.width().max(bounds.height()) - target).abs() > 0.001
                {
                    self.stage = Stage::Failed(t("size-unreachable"));
                    return true;
                }
                let profile = match self.state.checked_profile() {
                    Ok(profile) => profile,
                    Err(e) => {
                        self.stage = Stage::Failed(e);
                        return true;
                    }
                };
                let revs = (self.key.design_rev, self.key.style_rev);
                let settings = self.state.settings(&self.style, revs, false);
                let material = self.state.material();
                let r = knotwork_fab::validate(
                    &scene,
                    self.state.purpose.purpose(),
                    &profile,
                    material.as_ref(),
                    &settings,
                );
                Stage::Preview(scene, Box::new(r))
            }
            Stage::Preview(scene, report) => {
                let preview = preview(&scene, &self.state);
                Stage::Done(Box::new(FabResult {
                    cell: self.style.cell,
                    presets_rev: self.presets_rev,
                    scene,
                    key: self.key,
                    state: self.state.clone(),
                    report: *report,
                    preview,
                }))
            }
            done @ (Stage::Done(_) | Stage::Failed(_)) => done,
        };
        matches!(self.stage, Stage::Done(_) | Stage::Failed(_))
    }

    /// The stage for a progress label: 0 layout, 1 validate, 2 preview, 3 done.
    pub fn phase(&self) -> u8 {
        match self.stage {
            Stage::Layout(_) => 0,
            Stage::Check(_) => 1,
            Stage::Preview(..) => 2,
            _ => 3,
        }
    }

    /// Runs to the end.
    pub fn finish(mut self) -> Result<FabResult, String> {
        while !self.step(usize::MAX) {}
        match self.stage {
            Stage::Done(r) => Ok(*r),
            Stage::Failed(e) => Err(e),
            _ => Err("unfinished".into()),
        }
    }
}

/// The preview of a Purpose: the Stencil preview View for a Cut
/// stencil (material, windows with the design edge, Bridges, Islands); the
/// operation layers in the Profile's colours for Laser and Plotter, with
/// hairlines thickened so they show at preview size.
pub fn preview(scene: &Scene, state: &FabState) -> Result<Preview, String> {
    let profile = state.checked_profile()?;
    let material = state.material();
    let style = Style::default();
    let (pscene, view, opts) = match state.purpose {
        PurposeChoice::CutStencil => {
            let m = material.clone().ok_or("no Material")?;
            let spec = state.stencil.clone();
            let g = match knotwork_fab::stencil(scene, &spec, &m, &profile) {
                Ok(g) => g,
                Err(knotwork_fab::Error::InvalidGeometry(_)) => {
                    let no = StencilSpec { pencil_offset_mm: Some(0.0), ..spec };
                    knotwork_fab::stencil(scene, &no, &m, &profile).map_err(|e| e.to_string())?
                }
                Err(e) => return Err(e.to_string()),
            };
            let min = m.min_bridge_mm.as_ref().map(|g| g.value);
            let View::StencilPreview { material, paper, highlight_islands, highlight_bridges, .. } =
                View::stencil_preview()
            else {
                return Err("view".into());
            };
            let view =
                View::StencilPreview { material, paper, highlight_islands, highlight_bridges, min_bridge_mm: min };
            (knotwork_fab::stencil_preview_scene(scene, &g), view, SvgOptions::default())
        }
        PurposeChoice::Laser | PurposeChoice::Plotter => {
            let layered = if state.purpose == PurposeChoice::Laser {
                knotwork_fab::laser_layers(scene, &state.laser, &profile, material.as_ref())
            } else {
                knotwork_fab::plotter_layers(scene, &state.plotter, &profile, material.as_ref())
            }
            .map_err(|e| e.to_string())?;
            let fab = knotwork_fab::layered_scene(scene, &layered, &profile);
            let mut opts = knotwork_fab::svg_options(&profile);
            opts.xml_decl = false;
            if state.purpose == PurposeChoice::Plotter
                && state.plotter.mode == PlotterMode::Draw
                && let Some(map) = opts.layer_colours.as_mut()
                && let Some(p) = map.entries.get_mut(&knotwork_geom::Layer::Score)
            {
                p.stroke_width_mm = state.plotter.pen_width_mm.max(0.1);
            }
            (fab, View::finished(), opts)
        }
        _ => return Err("not a fabrication Purpose".into()),
    };
    let mut list = knotwork_render::display_list(&pscene, &view, &style, &opts).map_err(|e| e.to_string())?;
    if state.purpose != PurposeChoice::CutStencil {
        // Fabrication hairlines (0.1 mm) vanish at preview size; fills are even-odd.
        let min_w = 0.3_f64.max(list.size.width.max(list.size.height) / 400.0);
        for it in &mut list.items {
            if it.paint.stroke.is_some() {
                it.paint.stroke_width = it.paint.stroke_width.max(min_w);
            }
            if it.paint.fill.is_some() {
                it.paint.fill_rule = knotwork_render::FillRule::EvenOdd;
            }
        }
        let w = knotwork_geom::format_number(min_w, 3);
        for g in &mut list.groups {
            for (k, v) in g.attrs.iter_mut().chain(g.inherited.iter_mut()) {
                if *k == "stroke-width" && v.parse::<f64>().is_ok_and(|x| x < min_w) {
                    *v = w.clone();
                }
                if *k == "fill-rule" {
                    *v = "evenodd".into();
                }
            }
        }
    }
    let svg = knotwork_render::write_svg(&list, &opts);
    Ok(Preview { svg, offset: (list.offset.x, list.offset.y), size: (list.size.width, list.size.height) })
}

// ───────────────────────────── locating issues ─────────────────────────────

/// Where an issue is, as a Scene-mm rectangle to zoom to (point, Crossing, Strand,
/// Island, Bridge); `None` for global issues.
pub fn issue_focus(issue: &Issue, scene: &Scene) -> Option<Rect> {
    let around = |x: f64, y: f64| Some(Rect::new(x - 6.0, y - 6.0, x + 6.0, y + 6.0));
    match &issue.location {
        Location::Bridge { at, .. } => {
            // At small scales a fixed 12 mm ring contains dozens of Crossings.
            let radius = issue
                .measured
                .as_ref()
                .filter(|m| m.unit == "mm")
                .map_or(0.5, |m| m.value.abs() * 1.5)
                .clamp(0.15, 6.0);
            Some(Rect::new(at[0] - radius, at[1] - radius, at[0] + radius, at[1] + radius))
        }
        Location::Point { at } | Location::Island { at, .. } => around(at[0], at[1]),
        Location::Crossing { id } => {
            scene.crossings.iter().find(|c| c.index == *id).and_then(|c| around(c.at.x, c.at.y))
        }
        Location::Strand { id } => scene
            .items
            .iter()
            .filter(|i| i.prov.strand == Some(*id))
            .map(|i| i.path.bounding_box())
            .reduce(|a, b| a.union(b))
            .map(|r| r.inflate(2.0, 2.0)),
        _ => None,
    }
}

// ───────────────────────────── text ─────────────────────────────

fn fmt_mm(v: f64, loc: NumLocale, comparison: bool) -> String {
    // The validation report resolves 0.001 mm. Keep the same precision
    // on both sides of a comparison, including after conversion to inches.
    let (value, places, unit) = match crate::i18n::length_unit() {
        crate::i18n::LengthUnit::Mm => (v, 3, "unit-mm"),
        crate::i18n::LengthUnit::In => (v / 25.4, 5, "unit-in"),
    };
    let mut number = format_num(value, places, loc);
    if comparison {
        let digits = number.split_once(loc.decimal()).map(|(_, fraction)| fraction.len());
        if digits.is_none() {
            number.push(loc.decimal());
        }
        number.extend(std::iter::repeat_n('0', usize::from(places) - digits.unwrap_or_default()));
    }
    format!("{number}\u{a0}{}", t(unit))
}

/// The word for a feature or operation layer named in a report (`window`, `cut`).
fn fab_word_id(s: &str) -> Option<&'static str> {
    Some(match s {
        "window" => "fab-word-window",
        "gap" => "fab-word-gap",
        "cut" => "fab-word-cut",
        "score" => "fab-word-score",
        "engrave" => "fab-word-engrave",
        "registration" => "fab-word-registration",
        _ => return None,
    })
}

fn text_param(key: &str, s: &str) -> String {
    match key {
        "material" | "profile" | "tool" => super::fab_presets::EffectivePresets::installed(&[])
            .ok()
            .and_then(|p| match key {
                "material" => p.material(s).map(|m| m.label.to_string()),
                "profile" => p.profile(s).map(|p| p.label.to_string()),
                _ => p.tool(s).map(|t| t.label.to_string()),
            })
            .unwrap_or_else(|| s.to_string()),
        "bed" => knotwork_fab::shipped_bed(s).map_or_else(|| s.to_string(), |b| b.label.to_string()),
        "paper" => t(super::print::paper_label_id(s)),
        "feature" | "layer" => fab_word_id(s).map_or_else(|| s.to_string(), t),
        "validity" => {
            let id = match s {
                "non-alternating" => "validity-non-alternating",
                "open" => "validity-open",
                "non-alternating, open" => "validity-non-alternating-open",
                _ => "validity-alternating",
            };
            t(id).to_lowercase()
        }
        _ => s.to_string(),
    }
}

fn param_arg(key: &str, p: &Param, loc: NumLocale, comparison: bool) -> Arg {
    match p {
        Param::Int(i) => Arg::Num(*i),
        Param::Number(v) => Arg::Str(format_num(*v, 2, loc)),
        Param::Quantity(m) if m.unit == "mm" => Arg::Str(fmt_mm(m.value, loc, comparison)),
        Param::Quantity(m) if m.unit == "mm2" => Arg::Str(format!("{}\u{a0}mm²", format_num(m.value, 1, loc))),
        Param::Quantity(m) => Arg::Str(format!("{} {}", format_num(m.value, 1, loc), m.unit)),
        Param::Text(s) => Arg::Str(text_param(key, s)),
    }
}

fn render(id: &str, params: &knotwork_fab::Params, loc: NumLocale) -> String {
    let comparison = matches!(id, "fab-c02-bridge" | "fab-c03-feature");
    let args: Vec<(&str, Arg)> = params.iter().map(|(k, v)| (k.as_ref(), param_arg(k, v, loc, comparison))).collect();
    tf(id, &args)
}

/// An issue's sentence in the UI language. Export notes (`fab-s12-note`)
/// render the note they carry.
pub fn issue_text(i: &Issue, loc: NumLocale) -> String {
    // Checks compare unrounded geometry. Do not assert e.g. 1.5 < 1.5
    // when the report itself cannot represent the shortfall.
    if matches!(i.message_id.as_ref(), "fab-c02-bridge" | "fab-c03-feature")
        && i.measured.is_some()
        && i.measured == i.limit
    {
        return render(
            if i.message_id == "fab-c02-bridge" { "fab-bridge-below" } else { "fab-feature-below" },
            &i.params,
            loc,
        );
    }
    if i.message_id == "fab-s12-note"
        && let Some(Param::Text(note)) = i.params.get("note")
    {
        let mut p = i.params.clone();
        p.remove("note");
        return render(note, &p, loc);
    }
    render(&i.message_id, &i.params, loc)
}

/// A Fix button's label.
pub fn fix_label(f: &Fix, loc: NumLocale) -> String {
    render(&f.label_id, &f.params, loc)
}

/// "measured 0,9 mm · limit 1,5 mm" (when the check measures something).
pub fn measured_text(i: &Issue, loc: NumLocale) -> Option<String> {
    let comparison = matches!(i.message_id.as_ref(), "fab-c02-bridge" | "fab-c03-feature");
    let q = |m: &knotwork_fab::Measure| {
        if m.unit == "mm" {
            fmt_mm(m.value, loc, comparison)
        } else {
            format!("{} {}", format_num(m.value, 0, loc), m.unit)
        }
    };
    match (&i.measured, &i.limit) {
        (Some(m), Some(l)) if m == l && comparison => None,
        (Some(m), Some(l)) => Some(tf("export-measured-limit", &[("measured", q(m).into()), ("limit", q(l).into())])),
        (Some(m), None) => Some(tf("export-measured", &[("measured", q(m).into())])),
        _ => None,
    }
}

/// Where an issue is, in words ("Island at 142,3 × 31,0 mm").
pub fn location_text(i: &Issue, loc: NumLocale) -> Option<String> {
    let xy = |at: &[f64; 2]| (format_num(at[0], 1, loc), format_num(at[1], 1, loc));
    Some(match &i.location {
        Location::Point { at } => {
            let (x, y) = xy(at);
            tf("export-loc-point", &[("x", x.into()), ("y", y.into())])
        }
        Location::Island { id, at } => {
            let (x, y) = xy(at);
            tf("export-loc-island", &[("id", Arg::from(*id)), ("x", x.into()), ("y", y.into())])
        }
        Location::Bridge { crossing, at } => {
            let (x, y) = xy(at);
            tf("export-loc-bridge", &[("id", Arg::from(*crossing)), ("x", x.into()), ("y", y.into())])
        }
        Location::Crossing { id } => tf("export-loc-crossing", &[("id", Arg::from(*id))]),
        Location::Strand { id } => tf("export-loc-strand", &[("id", Arg::from(*id))]),
        Location::Path { layer, index } => {
            tf("export-loc-path", &[("layer", text_param("layer", layer).into()), ("id", Arg::from(*index))])
        }
        Location::Layer { layer } => tf("export-loc-layer", &[("layer", text_param("layer", layer).into())]),
        Location::Page { page } => tf("export-loc-page", &[("page", Arg::from(*page))]),
        _ => return None,
    })
}

/// The report's issue indices grouped by severity (errors, warnings, notes).
pub fn grouped(r: &ValidationReport) -> Vec<(Severity, Vec<usize>)> {
    [Severity::Error, Severity::Warning, Severity::Note]
        .into_iter()
        .map(|s| (s, r.issues.iter().enumerate().filter(|(_, i)| i.severity == s).map(|(k, _)| k).collect()))
        .filter(|(_, v): &(Severity, Vec<usize>)| !v.is_empty())
        .collect()
}

/// The validation header (`✓ No issues`, `● 2 errors · 1 warning`).
pub fn header(r: &ValidationReport) -> String {
    super::print::report_header(r)
}

// ───────────────────────────── export ─────────────────────────────

/// A finished fabrication export.
#[derive(Clone, Debug, PartialEq)]
pub struct FabArtifact {
    /// The file.
    pub bytes: Vec<u8>,
    /// MIME type.
    pub mime: &'static str,
    /// Extension.
    pub ext: &'static str,
    /// Extra files (two-layer halves, mat sections): name suffix and bytes.
    pub parts: Vec<(String, Vec<u8>)>,
    /// Forced despite errors.
    pub forced: bool,
    /// The Document was embedded.
    pub embedded: bool,
    /// Export notes (Fluent ids).
    pub notes: Vec<String>,
}

/// The suggested filename (`{design}_{profile}_{size}.{ext}`, size
/// as `{w}x{h}mm`), expanded by `knotwork_fab::batch::FilenameTemplate` like the
/// CLI's.
pub fn fab_filename(doc: &Document, profile: &str, size_mm: [f64; 2], ext: &str) -> String {
    use knotwork_fab::batch::{FilenameTemplate, NameContext};
    let design = doc.meta.title.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| "knot".into());
    let size = format!("{}x{}mm", size_mm[0].round() as i64, size_mm[1].round() as i64);
    let ctx = NameContext {
        design: design.trim().to_string(),
        profile: Some(profile.to_string()),
        ext: Some(ext.to_string()),
        size: Some(size),
        ..NameContext::default()
    };
    match FilenameTemplate::parse("{design}_{profile}_{size}.{ext}") {
        Ok(t) => t.expand(&ctx),
        Err(_) => super::export::sanitise(&format!("{design}_{profile}.{ext}")),
    }
}

/// Exports: `knotwork_fab::export` (gated unless `force`),
/// the Document embedded where the Profile tolerates metadata (with the
/// Fabrication settings and `forced`), and the stencil's extra parts.
pub fn build_artifact(
    scene: &Scene,
    doc: &Document,
    state: &FabState,
    revs: (u64, u64),
    force: bool,
) -> Result<FabArtifact, String> {
    let style = super::scene_prep::style(&doc.style, &doc.design);
    let settings = state.settings(&style, revs, force);
    let profile = state.checked_profile()?;
    let material = state.material();
    let purpose = state.purpose.purpose();
    let art = match knotwork_fab::export(scene, purpose, &profile, material.as_ref(), &settings) {
        Ok(a) => a,
        Err(knotwork_fab::Error::Blocked(r)) => {
            return Err(tf("export-blocked", &[("errors", Arg::from(r.summary.errors))]));
        }
        Err(e) => return Err(e.to_string()),
    };
    let forced = art.report.has_errors();
    let mut embedded = false;
    let bytes = if art.format == Format::Svg && !profile.forbidden.contains(Construct::Metadata) {
        let mut d = doc.clone();
        super::underlay::strip(&mut d);
        state.effective(revs).write_fabrication(d.fabrication.get_or_insert_default(), forced);
        state.write_snapshots(&mut d)?;
        let svg = String::from_utf8(art.bytes.clone()).map_err(|e| e.to_string())?;
        match knotwork_format::embed::svg_payload(
            &d,
            Some(scene),
            &svg,
            &knotwork_format::embed::EmbedOptions::default(),
        ) {
            Ok(p) if !p.is_empty() => {
                embedded = true;
                knotwork_format::embed::inject_svg(&svg, &p).into_bytes()
            }
            _ => art.bytes.clone(),
        }
    } else {
        art.bytes.clone()
    };
    let parts = if purpose == Purpose::CutStencil {
        knotwork_fab::stencil_parts(scene, &profile, material.as_ref(), &settings)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|p| (p.name_suffix, p.bytes))
            .collect()
    } else {
        Vec::new()
    };
    Ok(FabArtifact {
        bytes,
        mime: art.mime,
        ext: art.ext,
        parts,
        forced,
        embedded,
        notes: art.notes.iter().map(|n| n.to_string()).collect(),
    })
}

/// `coaster_cricut_120x120mm.svg` + `_overs` → `coaster_cricut_120x120mm_overs.svg`.
pub fn part_name(name: &str, suffix: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}{suffix}.{ext}"),
        None => format!("{name}{suffix}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::doc::DocState;
    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Quantity;

    fn doc(cols: u32, rows: u32) -> Document {
        let mut d = Document::new(Design::grid(GridSource::new(cols, rows)), Style::default());
        d.meta.title = Some("plait".into());
        d
    }

    fn stencil_state() -> FabState {
        let mut s = FabState::default();
        s.set_purpose(PurposeChoice::CutStencil);
        assert!(s.set_profile("cricut_12x12"));
        assert!(s.set_material("pet_190"));
        s
    }

    fn run(d: &Document, s: &FabState, revs: (u64, u64)) -> FabResult {
        let knot = d.design.weave().unwrap();
        FabRun::new(&knot, d, s, revs, None).finish().unwrap()
    }

    #[test]
    fn purposes_profiles_and_materials_filter() {
        assert!(!PurposeChoice::Cnc.available() && !PurposeChoice::Solid.available());
        assert!(PurposeChoice::CutStencil.available() && PurposeChoice::CutStencil.is_fab());
        for p in PurposeChoice::ALL {
            assert_eq!(PurposeChoice::from_key(p.key()), Some(p));
            if p.available() && p.is_fab() {
                let profiles = profiles_for(p);
                assert!(!profiles.is_empty(), "{p:?}");
                assert!(profiles.iter().all(|pr| pr.serves(p.purpose())));
            }
        }
        assert!(profiles_for(PurposeChoice::Laser).iter().any(|p| p.id == "lightburn"));
        assert!(!profiles_for(PurposeChoice::Laser).iter().any(|p| p.id == "cricut_12x12"));
        // Plotter: vinyl ok, plywood gated laser-only; no solid or chart grounds; pp_sheet hidden.
        let cricut = knotwork_fab::shipped_profile("cricut_12x12").unwrap();
        let ms = materials_for(PurposeChoice::CutStencil, cricut, &[]);
        let find = |id: &str| ms.iter().find(|e| e.material.id == id);
        assert_eq!(find("ply_3").unwrap().gate, Some(Gate::LaserOnly));
        assert_eq!(find("pet_190").unwrap().gate, None);
        assert!(find("silver_925").is_none() && find("aida_14").is_none() && find("pp_sheet").is_none());
        assert!(find("pet_190").unwrap().confidence.is_some());
        let lb = knotwork_fab::shipped_profile("lightburn").unwrap();
        let ms = materials_for(PurposeChoice::Laser, lb, &[]);
        assert_eq!(ms.iter().find(|e| e.material.id == "vinyl_adhesive").unwrap().gate, Some(Gate::NeverLaser));
        // A gated Material cannot be chosen; switching Profile drops a gated choice.
        let mut s = FabState::default();
        s.set_purpose(PurposeChoice::Laser);
        assert!(s.set_profile("lightburn"));
        assert!(s.set_material("ply_3"));
        assert!(!s.set_material("vinyl_adhesive"));
        s.set_purpose(PurposeChoice::Plotter);
        assert!(s.set_profile("cricut_12x12"));
        assert_ne!(s.material.as_deref(), Some("ply_3"), "laser-only board is dropped for a blade");
        assert!(s.profile().serves(Purpose::Plotter));
        assert!(!s.set_profile("lightburn"), "a laser Profile does not serve the Plotter Purpose");
    }

    #[test]
    fn physical_settings_replace_unit_values_and_legacy_aliases_on_roundtrip() {
        let mut document = doc(4, 4);
        let mut dto = knotwork_format::FabricationDto::default();
        merge_output_spec(
            &mut dto,
            "cut_stencil",
            json!({
                "repeat": {"value": 2.0, "unit": "in"}, "repeat_mm": 99.0,
                "simplify": {"value": 0.1, "unit": "mm"}, "future": true,
            }),
        );
        merge_output_spec(&mut dto, "laser", json!({"kerf_width": {"value": 0.01, "unit": "in"}}));
        document.fabrication = Some(dto.clone());
        let mut state = FabState::restore(|_| None, Some(&document));
        assert_eq!(state.stencil.repeat_mm, Some(50.8));
        assert_eq!(state.laser.kerf_mm, Some(0.254));
        state.stencil.repeat_mm = None;
        state.stencil.simplify_mm = Some(0.25);
        state.laser.kerf_mm = Some(0.2);
        state.write_fabrication(&mut dto, false);
        assert_eq!(dto.specs.get("cut_stencil").unwrap()["future"], json!(true));
        document.fabrication = Some(dto);
        let parsed = knotwork_format::parse(&super::super::doc_io::to_bytes(&document).unwrap()).unwrap().document;
        let restored = FabState::restore(|_| None, Some(&parsed));
        assert_eq!(restored.stencil.repeat_mm, None, "null must override the legacy alias");
        assert_eq!(restored.stencil.simplify_mm, Some(0.25));
        assert_eq!(restored.laser.kerf_mm, Some(0.2));
    }

    #[test]
    fn prefs_and_document_restore() {
        let mut s = stencil_state();
        s.tool = Some("swivel_knife".into());
        let mut entries: std::collections::BTreeMap<&str, Option<String>> = s.pref_entries().into_iter().collect();
        // Legacy preferences remain readable; new output settings are Document-backed.
        assert!(!entries.contains_key(pref::PURPOSE));
        entries.insert(pref::PURPOSE, Some(s.purpose.key().into()));
        entries.insert(pref::PROFILE, Some(s.profile.clone()));
        entries.insert(pref::MATERIAL, s.material.clone());
        let get = |k: &str| entries.get(k).cloned().flatten();
        let r = FabState::restore(get, None);
        assert_eq!(
            (r.purpose, r.profile.as_str(), r.material.as_deref()),
            (PurposeChoice::CutStencil, "cricut_12x12", Some("pet_190"))
        );
        assert_eq!(r.tool.as_deref(), Some("swivel_knife"));
        // The Document's Fabrication settings win over Prefs.
        let mut d = doc(4, 4);
        d.fabrication = Some(knotwork_format::FabricationDto {
            purpose: Some("laser".into()),
            profile: Some("lightburn".into()),
            material: Some("acrylic_3".into()),
            ..Default::default()
        });
        let r = FabState::restore(get, Some(&d));
        assert_eq!(
            (r.purpose, r.profile.as_str(), r.material.as_deref()),
            (PurposeChoice::Laser, "lightburn", Some("acrylic_3"))
        );
        // Unknown or unavailable values fall back.
        let r = FabState::restore(|k| (k == pref::PURPOSE).then(|| "cnc".to_string()), None);
        assert_eq!(r.purpose, PurposeChoice::Screen);
    }

    #[test]
    fn frame_target_includes_both_margins_and_survives_document_roundtrip() {
        use super::super::export::{JobSize, OutputSceneCache};
        let mut d = doc(4, 4);
        let mut s = stencil_state();
        s.set_size(PurposeChoice::CutStencil, JobSize::Frame(100.0));
        s.set_size(PurposeChoice::Print, JobSize::Grid(80.0));
        d.fabrication = Some(s.fabrication_dto(false));
        let restored = FabState::restore(|_| None, Some(&d));
        assert_eq!(restored.sizes, s.sizes);
        let apply = |d: &mut Document, size: JobSize| {
            pollster::block_on(size.apply(d, Purpose::CutStencil, Some(15.0), &mut OutputSceneCache::default(), || {
                std::future::ready(true)
            }))
        };
        assert!(apply(&mut d, JobSize::Frame(28.0)).is_err());
        assert!(apply(&mut d, restored.size_for(PurposeChoice::CutStencil)).unwrap());
        let r = run(&d, &s, (1, 1));
        assert!((r.report.size_mm[0] - 100.0).abs() < 0.001, "{:?}", r.report.size_mm);
        assert!((r.scene.bounds.width() - 70.0).abs() < 0.001);
        let a = build_artifact(&r.scene, &d, &s, (1, 1), false).unwrap();
        assert!(!a.forced);
        s.set_size(PurposeChoice::CutStencil, JobSize::Artwork(100.0));
        assert!(!r.is_current(&s, (1, 1)));
    }

    #[test]
    fn plait_4x4_stencil_validates_clean_and_previews() {
        let d = doc(4, 4);
        let s = stencil_state();
        let r = run(&d, &s, (1, 1));
        assert_eq!(r.report.summary.errors, 0, "{:#?}", r.report.issues);
        let p = r.preview.as_ref().expect("preview");
        assert!(p.svg.starts_with("<svg") || p.svg.contains("<svg"));
        assert!(r.scene.frame.is_some());
        // Export goes through, with the Document embedded where allowed.
        let a = build_artifact(&r.scene, &d, &s, (1, 1), false).unwrap();
        assert_eq!(a.ext, "svg");
        assert!(!a.forced);
        let name = fab_filename(&d, &s.profile, r.report.size_mm, a.ext);
        assert!(name.starts_with("plait_cricut_12x12_") && name.ends_with("mm.svg"), "{name}");
    }

    #[test]
    fn bridge_report_and_force_preserve_the_failing_difference() {
        use knotwork_fab::Measure;
        let mut d = doc(4, 4);
        d.style.gap = Quantity::mm(0.3);
        let result = run(&d, &stencil_state(), (1, 1));
        let mut issue = result.report.with_code(knotwork_fab::CheckCode::C02).next().unwrap().clone();
        let mut width = |v| {
            let m = Measure::mm(v);
            issue.params.insert("width".into(), Param::Quantity(m.clone()));
            issue.measured = Some(m);
            issue.clone()
        };
        let bridge = width(1.496);
        for text in [issue_text(&bridge, NumLocale::Point), measured_text(&bridge, NumLocale::Point).unwrap()] {
            assert!(text.contains("1.496") && text.contains("1.500"), "{text}");
        }
        let rounded = width(1.4999);
        assert!(issue_text(&rounded, NumLocale::Point).contains("before rounding"));
        assert!(measured_text(&rounded, NumLocale::Point).is_none());
    }

    #[test]
    fn tiny_gap_gives_c02_and_scale_to_legal_clears_it_as_one_undo_entry() {
        let mut ds = DocState::new(doc(4, 4));
        ds.document.style.gap = Quantity::mm(0.3);
        let s = stencil_state();
        let r = run(&ds.document, &s, (1, 1));
        let c02: Vec<&Issue> = r.report.issues.iter().filter(|i| i.code == knotwork_fab::CheckCode::C02).collect();
        assert!(!c02.is_empty(), "{:#?}", r.report.issues);
        let first = c02[0];
        assert!(issue_focus(first, &r.scene).is_some(), "a Bridge has a location");
        assert!(location_text(first, NumLocale::Point).is_some());
        assert!(measured_text(first, NumLocale::Point).is_some());
        let scale = first.fixes.iter().find(|f| matches!(f.action, FixAction::ScaleToLegal { .. })).unwrap();
        let mut st = s.clone();
        let eff = st.apply_fix(scale, &r.scene, &ds.document.style, (1, 1));
        let FixEffect::Design(delta) = eff else { panic!("{eff:?}") };
        let op = design_fix_op(&ds.document, &delta).unwrap();
        let mut h = crate::core::history::History::default();
        assert!(h.dispatch(&mut ds, op, fix_history_label(scale, NumLocale::Point), None, 0.0).unwrap());
        assert_eq!(h.entries().len(), 1);
        let r2 = run(&ds.document, &st, (ds.design_rev, ds.style_rev));
        assert!(r2.report.with_code(knotwork_fab::CheckCode::C02).next().is_none(), "{:#?}", r2.report.issues);
        h.undo(&mut ds).unwrap();
        assert_eq!(ds.document.style.gap, Quantity::mm(0.3));
    }

    #[test]
    fn settings_fixes_stay_in_the_dialog() {
        let d = doc(4, 4);
        let mut s = stencil_state();
        s.stencil.frame_margin_mm = 5.0;
        let r = run(&d, &s, (1, 1));
        let s07 = r.report.with_code(knotwork_fab::CheckCode::S07).next().expect("S07");
        let fix = s07.fixes[0].clone();
        let mut st = s.clone();
        assert_eq!(st.apply_fix(&fix, &r.scene, &d.style, (1, 1)), FixEffect::Revalidate);
        assert_eq!(st.stencil.frame_margin_mm, 15.0);
        // Switch fixes are the dialog's.
        let sw = Fix {
            id: "switch_material".into(),
            label_id: "fab-fix-switch-material".into(),
            params: Default::default(),
            auto: true,
            action: FixAction::SwitchMaterial { material: "pet_250".into() },
        };
        assert_eq!(st.apply_fix(&sw, &r.scene, &d.style, (1, 1)), FixEffect::Revalidate);
        assert_eq!(st.material.as_deref(), Some("pet_250"));
        let rot = Fix { action: FixAction::RotateToFit { orientation: knotwork_fab::Orientation::Landscape }, ..sw };
        assert!(matches!(st.apply_fix(&rot, &r.scene, &d.style, (1, 1)), FixEffect::Message(_)));
    }

    #[test]
    fn laser_and_plotter_preview_and_export() {
        let d = doc(3, 3);
        for (p, profile) in [(PurposeChoice::Laser, "lightburn"), (PurposeChoice::Plotter, "silhouette_svg")] {
            let mut s = FabState::default();
            s.set_purpose(p);
            assert!(s.set_profile(profile));
            let r = run(&d, &s, (1, 1));
            assert!(r.preview.is_ok(), "{p:?}: {:?}", r.preview);
            let a = build_artifact(&r.scene, &d, &s, (1, 1), true).unwrap();
            assert!(!a.bytes.is_empty());
        }
        let mut s = FabState::default();
        s.set_purpose(PurposeChoice::Plotter);
        s.plotter.mode = PlotterMode::Draw;
        let r = run(&d, &s, (1, 1));
        assert!(r.preview.is_ok());
        // A cached Scene is reused for the same key.
        let knot = d.design.weave().unwrap();
        let again = FabRun::new(&knot, &d, &s, (1, 1), Some((r.scene.clone(), r.key)));
        assert_eq!(again.phase(), 1);
    }

    #[test]
    fn user_materials_round_trip_through_prefs() {
        let base = knotwork_fab::shipped_material("pet_190").unwrap();
        let mut m = knotwork_fab::merge_material(
            base,
            &knotwork_fab::MaterialPatch {
                id: Some("user.pet_190_cal".into()),
                label: Some("PET 190 (calibrated)".into()),
                ..Default::default()
            },
        );
        knotwork_fab::record_test(
            &mut m,
            knotwork_fab::GradedField::PencilOffset,
            0.28,
            TestedBy {
                who: "me".into(),
                date: "2026-10-26".into(),
                tool: "0.5 mm".into(),
                method: knotwork_fab::Protocol::PencilTrace,
                notes: String::new(),
            },
        );
        let mut s = stencil_state();
        s.add_user_material(m.clone());
        assert_eq!(s.material.as_deref(), Some("user.pet_190_cal"));
        let entries: std::collections::BTreeMap<&str, Option<String>> = s.pref_entries().into_iter().collect();
        let get = |k: &str| entries.get(k).cloned().flatten();
        let prefs_only = FabState::restore(get, None);
        assert_eq!(prefs_only.user_materials, vec![m.clone()], "all calibrated values and provenance survive Prefs");
        assert_eq!(prefs_only.purpose, PurposeChoice::Screen);
        assert_eq!(prefs_only.material, None, "selection belongs to the Document");
        let mut document = doc(4, 4);
        document.fabrication = Some(s.fabrication_dto(false));
        let document = knotwork_format::parse(&super::super::doc_io::to_bytes(&document).unwrap()).unwrap().document;
        let r = FabState::restore(get, Some(&document));
        assert_eq!(r.user_materials, vec![m.clone()]);
        assert_eq!(r.purpose, PurposeChoice::CutStencil);
        let entries = r.materials();
        let e = entries.iter().find(|e| e.material.id == m.id).unwrap();
        assert!(e.user && e.tested_by.is_some());
        assert_eq!(e.tested_by, m.pencil_offset_mm.as_ref().unwrap().tested_by);
        assert_eq!(r.material.as_deref(), Some("user.pet_190_cal"));
    }

    #[test]
    fn issue_text_renders_every_fab_message_without_placeholders() {
        let d = doc(4, 4);
        let mut s = stencil_state();
        s.stencil.frame_margin_mm = 5.0;
        let mut dd = d.clone();
        dd.style.gap = Quantity::mm(0.2);
        let r = run(&dd, &s, (1, 1));
        crate::i18n::with_lang(crate::i18n::Lang::En, || {
            for i in &r.report.issues {
                let text = issue_text(i, NumLocale::Point);
                assert!(!text.starts_with("fab-") && !text.contains("{ $"), "{text}");
                for f in &i.fixes {
                    let l = fix_label(f, NumLocale::Point);
                    assert!(!l.starts_with("fab-"), "{l}");
                }
            }
        });
    }
}
