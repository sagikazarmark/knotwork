//! App integration for validated Presets. Calibrated Materials are user-authored;
//! conversion and validation are shared with the CLI through `knotwork-presets`.

pub use knotwork_presets::{material_from_preset, profile_from_preset, tool_from_preset};

#[derive(Clone, PartialEq)]
struct ReferenceKey {
    revision: u64,
    id: String,
    snapshot: Option<knotwork_format::InlinePreset>,
    user: Option<knotwork_fab::Material>,
}

type References<T> = std::cell::RefCell<Vec<(ReferenceKey, Result<T, String>)>>;
thread_local! {
    static PROFILES: References<knotwork_fab::Profile> = const { std::cell::RefCell::new(Vec::new()) };
    static MATERIALS: References<knotwork_fab::Material> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Bounded, value-keyed reference cache. Only the selected snapshot and newest
/// matching calibration matter; direct edits and pack replacement invalidate it.
/// Cache failures too, without falling back to a shadowed installed Preset.
fn cached_reference<T: Clone + 'static>(
    cache: &'static std::thread::LocalKey<References<T>>,
    inline: &knotwork_format::PresetsInline,
    user: &[knotwork_fab::Material],
    kind: knotwork_format::presets::PresetKind,
    id: &str,
    convert: impl FnOnce(knotwork_format::presets::AnyPreset) -> Result<T, String>,
) -> Result<T, String> {
    let revision = super::packs::installed_revision();
    let snapshot = inline.get(kind, id);
    let calibration =
        (kind == knotwork_format::presets::PresetKind::Material).then(|| user.iter().find(|m| m.id == id)).flatten();
    cache.with(|cache| {
        if let Some((_, value)) = cache.borrow().iter().find(|(key, _)| {
            key.revision == revision
                && key.id == id
                && key.snapshot.as_ref() == snapshot
                && key.user.as_ref() == calibration
        }) {
            return value.clone();
        }
        let result = referenced(inline, user, kind, id).and_then(convert);
        let mut entries = cache.borrow_mut();
        entries.retain(|(key, _)| key.revision == revision);
        if entries.len() == 8 {
            let _ = entries.remove(0);
        }
        entries.push((
            ReferenceKey { revision, id: id.into(), snapshot: snapshot.cloned(), user: calibration.cloned() },
            result.clone(),
        ));
        result
    })
}

pub(super) fn referenced_profile(
    inline: &knotwork_format::PresetsInline,
    user: &[knotwork_fab::Material],
    id: &str,
) -> Result<knotwork_fab::Profile, String> {
    use knotwork_format::presets::{AnyPreset, PresetKind};
    cached_reference(&PROFILES, inline, user, PresetKind::Profile, id, |preset| {
        let AnyPreset::Profile(p) = preset else { unreachable!() };
        #[cfg(test)]
        super::work_counts::record(|c| c.profile += 1);
        profile_from_preset(&p)
    })
}

pub(super) fn referenced_material(
    inline: &knotwork_format::PresetsInline,
    user: &[knotwork_fab::Material],
    id: &str,
) -> Result<knotwork_fab::Material, String> {
    use knotwork_format::presets::{AnyPreset, PresetKind};
    cached_reference(&MATERIALS, inline, user, PresetKind::Material, id, |preset| {
        let AnyPreset::Material(p) = preset else { unreachable!() };
        #[cfg(test)]
        super::work_counts::record(|c| c.material += 1);
        material_from_preset(&p)
    })
}

/// Resolve one Document reference using the persisted version/value policy.
/// Work on DTO winners so an unavailable or invalid installation cannot hide
/// a valid Document snapshot.
pub fn referenced(
    inline: &knotwork_format::PresetsInline,
    user: &[knotwork_fab::Material],
    kind: knotwork_format::presets::PresetKind,
    id: &str,
) -> Result<knotwork_format::presets::AnyPreset, String> {
    #[cfg(test)]
    super::work_counts::record(|c| c.referenced += 1);
    use knotwork_format::presets::{AnyPreset, Preset, PresetKind, PresetSource, reconcile};
    let installed = super::packs::installed();
    let mut preset = installed
        .packs()
        .flat_map(|p| &p.presets)
        .rfind(|p| p.preset.kind() == Some(kind) && p.preset.id() == id)
        .map(|p| p.preset.clone());
    if preset.is_none() {
        preset = match kind {
            PresetKind::Material => {
                knotwork_format::presets::bundled_materials().into_iter().find(|p| p.id == id).map(AnyPreset::Material)
            }
            PresetKind::Profile => {
                knotwork_format::presets::bundled_profiles().into_iter().find(|p| p.id == id).map(AnyPreset::Profile)
            }
            PresetKind::Tool => {
                knotwork_format::presets::bundled_tools().into_iter().find(|p| p.id == id).map(AnyPreset::Tool)
            }
            PresetKind::Style => None,
        };
    }
    if kind == PresetKind::Material
        && let Some(m) = user.iter().find(|m| m.id == id)
    {
        preset = Some(AnyPreset::Material(material_to_preset(m)));
    }
    let values = preset.as_ref().map(AnyPreset::values_json).transpose().map_err(|e| e.to_string())?;
    let (source, _) = reconcile(inline, kind, id, preset.as_ref().zip(values.as_ref()).map(|(p, v)| (p.version(), v)));
    match source {
        PresetSource::Installed => preset.ok_or_else(|| format!("Preset {id} is unavailable")),
        PresetSource::Missing => Err(format!("{} {id} is unavailable and has no Document snapshot", kind.as_str())),
        PresetSource::Snapshot(values) => {
            let version = inline.get(kind, id).unwrap().version.clone();
            macro_rules! snapshot {
                ($variant:ident) => {
                    Ok(AnyPreset::$variant(Preset {
                        id: id.into(),
                        name: id.into(),
                        version,
                        values: serde_json::from_value(values)
                            .map_err(|e| format!("Invalid Document snapshot {id}: {e}"))?,
                        description: None,
                        author: None,
                        licence: None,
                        tested_by: Vec::new(),
                        ext: Default::default(),
                        values_ext: Default::default(),
                    }))
                };
            }
            match kind {
                PresetKind::Material => snapshot!(Material),
                PresetKind::Profile => snapshot!(Profile),
                _ => Err(format!("Unsupported Document snapshot {id}")),
            }
        }
    }
}

/// Version stamped on a user Material preset.
pub const USER_PRESET_VERSION: &str = knotwork_presets::BUNDLED_PRESET_VERSION;

/// A calibrated Material as a user Preset, without claiming a bundled licence.
pub fn material_to_preset(
    m: &knotwork_fab::Material,
) -> knotwork_format::presets::Preset<knotwork_format::MaterialDto> {
    let mut preset = knotwork_presets::material_to_preset(m);
    preset.licence = None;
    preset
}

/// Effective installed Presets. Each category is resolved independently, in
/// order: shipped → enabled packs in import order → calibrated user Materials.
/// Invalid winning Presets report an error rather than revealing a shadowed
/// shipped value. Enumeration and lookup therefore use the same values.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectivePresets {
    /// Materials available to fabrication, including hidden Materials.
    pub materials: Vec<knotwork_fab::Material>,
    /// Profiles available to fabrication.
    pub profiles: Vec<knotwork_fab::Profile>,
    /// Tools available to fabrication.
    pub tools: Vec<knotwork_fab::Tool>,
}

type CachedPresets = (u64, Vec<knotwork_fab::Material>, Result<std::rc::Rc<EffectivePresets>, String>);
thread_local! {
    // Separate bounded slots for installed-only pickers and the active user
    // calibrations, so alternating between them does not evict every lookup.
    static EFFECTIVE: std::cell::RefCell<[Option<CachedPresets>; 2]> = const { std::cell::RefCell::new([None, None]) };
}

impl EffectivePresets {
    /// Resolve an explicit pack snapshot and user calibration list.
    pub fn resolve(packs: &super::packs::PackSet, user: &[knotwork_fab::Material]) -> Result<Self, String> {
        use knotwork_format::presets::AnyPreset;
        use std::collections::BTreeMap;
        // Resolve DTO winners before converting: an invalid shadowed version
        // cannot block the valid replacement that will actually be used.
        let mut materials = BTreeMap::new();
        let mut profiles = BTreeMap::new();
        let mut tools = BTreeMap::new();
        for pack in packs.packs() {
            for entry in &pack.presets {
                match &entry.preset {
                    AnyPreset::Material(p) => {
                        materials.insert(p.id.as_str(), p);
                    }
                    AnyPreset::Profile(p) => {
                        profiles.insert(p.id.as_str(), p);
                    }
                    AnyPreset::Tool(p) => {
                        tools.insert(p.id.as_str(), p);
                    }
                    AnyPreset::Style(_) | AnyPreset::Unknown(_) => {}
                }
            }
        }
        let mut effective = Self {
            materials: knotwork_fab::shipped_materials().to_vec(),
            profiles: knotwork_fab::shipped_profiles().to_vec(),
            tools: knotwork_fab::shipped_tools().to_vec(),
        };
        for (id, p) in materials {
            if user.iter().any(|m| m.id == id) {
                continue;
            }
            let m = material_from_preset(p).map_err(|e| format!("Material {id}: {e}"))?;
            replace(&mut effective.materials, m, |m| &m.id);
        }
        for (id, p) in profiles {
            let p = profile_from_preset(p).map_err(|e| format!("Profile {id}: {e}"))?;
            replace(&mut effective.profiles, p, |p| &p.id);
        }
        for (id, p) in tools {
            let t = tool_from_preset(p).map_err(|e| format!("Tool {id}: {e}"))?;
            replace(&mut effective.tools, t, |t| &t.id);
        }
        // The app keeps the newest calibration first. Validate only winners,
        // just as with pack DTOs: an obsolete invalid calibration is shadowed.
        let mut seen = std::collections::BTreeSet::new();
        let winners: Vec<_> = user.iter().filter(|m| seen.insert(m.id.as_ref())).collect();
        for m in winners.into_iter().rev() {
            let m = material_from_preset(&material_to_preset(m)).map_err(|e| format!("Material {}: {e}", m.id))?;
            replace(&mut effective.materials, m, |m| &m.id);
        }
        Ok(effective)
    }

    /// Resolve the installed pack snapshot (updated with `install_glyphs`).
    pub fn installed(user: &[knotwork_fab::Material]) -> Result<Self, String> {
        Self::installed_shared(user).map(|p| (*p).clone())
    }

    /// Shared effective values for production lookup without reconversion or
    /// cloning every Profile/Material/Tool on each UI read.
    pub fn installed_shared(user: &[knotwork_fab::Material]) -> Result<std::rc::Rc<Self>, String> {
        let revision = super::packs::installed_revision();
        EFFECTIVE.with(|cache| {
            let slot = usize::from(!user.is_empty());
            if let Some((r, u, result)) = &cache.borrow()[slot]
                && *r == revision
                && u == user
            {
                return result.clone();
            }
            let result = Self::resolve(&super::packs::installed(), user).map(std::rc::Rc::new);
            cache.borrow_mut()[slot] = Some((revision, user.to_vec(), result.clone()));
            result
        })
    }

    /// Effective Material by id.
    pub fn material(&self, id: &str) -> Option<&knotwork_fab::Material> {
        self.materials.iter().find(|m| m.id == id)
    }

    /// Effective Profile by id.
    pub fn profile(&self, id: &str) -> Option<&knotwork_fab::Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Effective Tool by id.
    pub fn tool(&self, id: &str) -> Option<&knotwork_fab::Tool> {
        self.tools.iter().find(|t| t.id == id)
    }
}

fn replace<T>(values: &mut Vec<T>, value: T, id: impl Fn(&T) -> &str) {
    if let Some(old) = values.iter_mut().find(|old| id(old) == id(&value)) {
        *old = value;
    } else {
        values.push(value);
    }
}

#[cfg(test)]
mod reference_tests {
    use super::*;
    use knotwork_format::presets::PresetKind;

    #[test]
    fn repeated_material_references_convert_once_and_direct_values_invalidate() {
        let mut inline = knotwork_format::PresetsInline::default();
        let material = knotwork_fab::shipped_material("pet_190").unwrap().clone();
        let preset = material_to_preset(&material);
        inline.materials.0.push((
            preset.id.clone(),
            knotwork_format::InlinePreset {
                version: preset.version.clone(),
                values: serde_json::to_value(&preset.values).unwrap(),
                ext: Default::default(),
            },
        ));
        MATERIALS.with(|cache| cache.borrow_mut().clear());
        super::super::work_counts::take();
        for _ in 0..10 {
            assert!(referenced_material(&inline, &[], &preset.id).is_ok());
        }
        let counts = super::super::work_counts::take();
        eprintln!("10 snapshot-backed Material lookups: {counts:?}");
        assert_eq!(counts.referenced, 1);
        assert_eq!(counts.material, 1);
        let original = inline.clone();
        inline.materials.0[0].1.values = serde_json::Value::Null;
        assert!(referenced_material(&inline, &[], &preset.id).unwrap_err().contains("Invalid Document snapshot"));
        assert!(referenced_material(&original, &[], &preset.id).is_ok());
        // Calibration changes at the same id cannot reuse the old result.
        let mut calibrated = material;
        calibrated.label = "New calibration".into();
        let plain = knotwork_format::PresetsInline::default();
        let result = referenced_material(&plain, &[calibrated.clone()], &preset.id).unwrap();
        assert_eq!(result.label, calibrated.label);
        calibrated.label = "Revised calibration".into();
        let result = referenced_material(&plain, &[calibrated.clone()], &preset.id).unwrap();
        assert_eq!(result.label, calibrated.label);
        // Errors are cacheable but repaired references must be re-evaluated.
        let missing = "missing.work-count-material";
        assert!(referenced_material(&plain, &[], missing).is_err());
        calibrated.id = missing.into();
        assert!(referenced_material(&plain, &[calibrated], missing).is_ok());
        assert!(original.get(PresetKind::Material, &preset.id).is_some());
    }
}
