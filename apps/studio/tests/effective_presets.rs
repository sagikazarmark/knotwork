use knotwork_format::{
    pack::{Integrity, PackPreset},
    presets::AnyPreset,
};
use knotwork_studio::core::{
    fab_presets::EffectivePresets,
    packs::{self, PackSet, UserPack},
};
use std::rc::Rc;

fn pack(id: &str, label: &str) -> UserPack {
    let mut p = (*packs::default_pack()).clone();
    p.manifest.id = id.into();
    let mut material = knotwork_presets::material_to_preset(&knotwork_fab::shipped_materials()[0]);
    let mut profile = knotwork_presets::profile_to_preset(&knotwork_fab::shipped_profiles()[0]).unwrap();
    let mut tool = knotwork_presets::tool_to_preset(&knotwork_fab::shipped_tools()[0]);
    material.name = label.into();
    profile.name = label.into();
    tool.name = label.into();
    p.presets = vec![
        PackPreset {
            id: material.id.clone(),
            file: "presets/m.material.json".into(),
            preset: AnyPreset::Material(material),
        },
        PackPreset {
            id: profile.id.clone(),
            file: "presets/p.profile.json".into(),
            preset: AnyPreset::Profile(profile),
        },
        PackPreset { id: tool.id.clone(), file: "presets/t.tool.json".into(), preset: AnyPreset::Tool(tool) },
    ];
    UserPack {
        pack: Rc::new(p),
        zip: Rc::new(Vec::new()),
        enabled: true,
        integrity: Integrity::Unsealed { hash: String::new() },
    }
}

#[test]
fn effective_lookup_and_enumeration_follow_enabled_pack_and_calibration_precedence() {
    let set = PackSet::bundled().with_user(pack("acme.first", "First")).with_user(pack("acme.last", "Last"));
    let mid = knotwork_fab::shipped_materials()[0].id.as_ref();
    let pid = knotwork_fab::shipped_profiles()[0].id.as_ref();
    let tid = knotwork_fab::shipped_tools()[0].id.as_ref();
    for (set, label) in [
        (set.clone(), "Last"),
        (set.with_enabled("acme.last", false), "First"),
        (set.without_user("acme.last"), "First"),
    ] {
        let effective = EffectivePresets::resolve(&set, &[]).unwrap();
        assert_eq!(effective.material(mid).unwrap().label, label);
        assert_eq!(effective.profile(pid).unwrap().label, label);
        assert_eq!(effective.tool(tid).unwrap().label, label);
        assert_eq!(effective.materials.iter().filter(|m| m.id == mid).count(), 1);
        assert_eq!(effective.profiles.iter().filter(|p| p.id == pid).count(), 1);
        assert_eq!(effective.tools.iter().filter(|t| t.id == tid).count(), 1);
    }
    let mut calibrated = knotwork_fab::shipped_materials()[0].clone();
    calibrated.label = "Calibration".into();
    assert_eq!(EffectivePresets::resolve(&set, &[calibrated]).unwrap().material(mid).unwrap().label, "Calibration");
    let empty = set.without_user("acme.first").without_user("acme.last");
    assert_eq!(
        EffectivePresets::resolve(&empty, &[]).unwrap().material(mid).unwrap(),
        &knotwork_fab::shipped_materials()[0]
    );
}

#[test]
fn invalid_winner_is_reported_but_shadowed_invalid_preset_does_not_block() {
    let mut invalid = pack("acme.invalid", "Invalid");
    let p = Rc::make_mut(&mut invalid.pack);
    let AnyPreset::Material(m) = &mut p.presets[0].preset else { unreachable!() };
    m.values.bridge_k.0 = 3.0;
    let set = PackSet::bundled().with_user(invalid);
    assert!(EffectivePresets::resolve(&set, &[]).unwrap_err().contains("bridge_k"));
    let set = set.with_user(pack("acme.valid", "Valid"));
    assert!(EffectivePresets::resolve(&set, &[]).is_ok());
    let newest = knotwork_fab::shipped_materials()[0].clone();
    let mut obsolete = newest.clone();
    obsolete.bridge_k = 3.0;
    assert_eq!(
        EffectivePresets::resolve(&set, &[newest.clone(), obsolete]).unwrap().material(&newest.id),
        Some(&newest),
    );
}

#[test]
fn installed_overrides_drive_fab_state_validation_and_artifact() {
    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Style;
    use knotwork_studio::core::fab_export::{self, FabRun, FabState, PurposeChoice};
    struct Restore(PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    let mut user = pack("acme.production", "Installed");
    let p = Rc::make_mut(&mut user.pack);
    let mut material = knotwork_presets::material_to_preset(knotwork_fab::shipped_material("pet_190").unwrap());
    material.name = "Installed Material".into();
    material.values.min_feature.as_mut().unwrap().value = knotwork_format::dto::Num(25.0);
    let mut profile = knotwork_presets::profile_to_preset(knotwork_fab::shipped_profile("lightburn").unwrap()).unwrap();
    profile.name = "Installed Profile".into();
    for layer in &mut profile.values.layers {
        layer.stroke = Some("#123456".into());
    }
    p.presets[0].preset = AnyPreset::Material(material);
    p.presets[1].preset = AnyPreset::Profile(profile);
    let set = PackSet::bundled().with_user(user.clone());
    packs::install_glyphs(&set);
    let cached = EffectivePresets::installed_shared(&[]).unwrap();
    assert!(Rc::ptr_eq(&cached, &EffectivePresets::installed_shared(&[]).unwrap()));
    let mut state = FabState::default();
    state.set_purpose(PurposeChoice::Laser);
    assert!(state.set_profile("lightburn"));
    assert!(state.set_material("pet_190"));
    let tool_id = knotwork_fab::shipped_tools()[0].id.to_string();
    state.tool = Some(tool_id.clone());
    assert_eq!(state.profile().label, "Installed Profile");
    assert_eq!(state.material().unwrap().label, "Installed Material");
    assert_eq!(state.tool().unwrap().label, "Installed");
    assert_eq!(state.materials().iter().filter(|e| e.material.id == "pet_190").count(), 1);
    assert_eq!(
        fab_export::profiles_for(PurposeChoice::Laser).into_iter().find(|p| p.id == "lightburn").unwrap(),
        state.profile()
    );
    assert_eq!(fab_export::tools().into_iter().find(|t| t.id == tool_id), state.tool());
    let doc = knotwork_format::Document::new(Design::grid(GridSource::new(3, 4)), Style::default());
    let knot = doc.design.weave().unwrap();
    let result = FabRun::new(&knot, &doc, &state, (1, 1), None).finish().unwrap();
    assert!(result.is_current(&state, (1, 1)));
    let approval = knotwork_studio::ui::fab_export::ForceApproval::new(state.clone(), (1, 1));
    assert!(approval.matches(&state, (1, 1)));
    let expected = knotwork_fab::validate(
        &result.scene,
        knotwork_fab::Purpose::Laser,
        &state.profile(),
        state.material().as_ref(),
        &state.settings(&doc.style, (1, 1), false),
    );
    assert_eq!(result.report, expected);
    let shipped = knotwork_fab::validate(
        &result.scene,
        knotwork_fab::Purpose::Laser,
        knotwork_fab::shipped_profile("lightburn").unwrap(),
        knotwork_fab::shipped_material("pet_190"),
        &state.settings(&doc.style, (1, 1), false),
    );
    assert_ne!(result.report, shipped, "installed limits affect actual validation");
    let artifact = fab_export::build_artifact(&result.scene, &doc, &state, (1, 1), true).unwrap();
    assert!(String::from_utf8(artifact.bytes).unwrap().to_lowercase().contains("#123456"));
    let mut calibrated = state.material().unwrap();
    calibrated.label = "Calibrated winner".into();
    let mut calibrated_state = state.clone();
    calibrated_state.add_user_material(calibrated.clone());
    assert_eq!(calibrated_state.material(), Some(calibrated));
    assert!(
        Rc::ptr_eq(&cached, &EffectivePresets::installed_shared(&[]).unwrap()),
        "user lookup retains installed-only cache"
    );
    assert_eq!(calibrated_state.materials().iter().filter(|e| e.material.id == "pet_190").count(), 1);
    let pending = FabRun::new(&knot, &doc, &state, (1, 1), None);
    let glyph = packs::glyph_revision();
    let mut replacement = user.clone();
    let AnyPreset::Tool(tool) = &mut Rc::make_mut(&mut replacement.pack).presets[2].preset else { unreachable!() };
    tool.name = "Replacement Tool".into();
    packs::install_glyphs(&set.with_user(replacement));
    assert!(!Rc::ptr_eq(&cached, &EffectivePresets::installed_shared(&[]).unwrap()));
    assert_eq!(state.tool().unwrap().label, "Replacement Tool");
    assert!(!result.is_current(&state, (1, 1)));
    assert!(!approval.matches(&state, (1, 1)));
    packs::install_glyphs(&set.with_enabled("acme.production", false));
    assert_eq!(packs::glyph_revision(), glyph);
    assert!(!result.is_current(&state, (1, 1)), "preset-only changes invalidate validation");
    assert!(pending.finish().unwrap_err().contains("Installed Presets changed"));
    assert_eq!(state.profile(), *knotwork_fab::shipped_profile("lightburn").unwrap());

    // Invalid installed winners must block Artifact creation even with Force.
    let p = Rc::make_mut(&mut user.pack);
    let AnyPreset::Material(m) = &mut p.presets[0].preset else { unreachable!() };
    m.values.bridge_k.0 = 3.0;
    packs::install_glyphs(&PackSet::bundled().with_user(user));
    assert!(state.checked_profile().unwrap_err().contains("bridge_k"));
    assert!(FabRun::new(&knot, &doc, &state, (1, 1), None).finish().is_err());
    assert!(fab_export::build_artifact(&result.scene, &doc, &state, (1, 1), true).unwrap_err().contains("bridge_k"));
}

#[test]
fn document_snapshots_survive_missing_and_changed_installations() {
    use knotwork_studio::core::fab_export::{FabRun, FabState, PurposeChoice, build_artifact};
    struct Restore(PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    let mut user = pack("acme.portable", "Portable");
    let mut profile = knotwork_presets::profile_to_preset(knotwork_fab::shipped_profile("lightburn").unwrap()).unwrap();
    profile.id = "acme.portable.profile".into();
    profile.version = "2.3.4".into();
    let mut material = knotwork_presets::material_to_preset(knotwork_fab::shipped_material("pet_190").unwrap());
    material.id = "acme.portable.material".into();
    material.version = "3.4.5".into();
    let p = Rc::make_mut(&mut user.pack);
    p.presets[0].preset = AnyPreset::Material(material.clone());
    p.presets[1].preset = AnyPreset::Profile(profile.clone());
    packs::install_glyphs(&PackSet::bundled().with_user(user.clone()));
    let mut state = FabState::default();
    state.set_purpose(PurposeChoice::Laser);
    assert!(state.set_profile(&profile.id));
    assert!(state.set_material(&material.id));
    let mut doc = knotwork_format::Document::new(
        knotwork_core::Design::grid(knotwork_core::GridSource::new(3, 4)),
        knotwork_geom::Style::default(),
    );
    doc.fabrication = Some(state.fabrication_dto(false));
    state.write_snapshots(&mut doc).unwrap();
    assert_eq!(doc.presets_inline.profiles.get(&profile.id).unwrap().version, "2.3.4");
    assert_eq!(doc.presets_inline.materials.get(&material.id).unwrap().version, "3.4.5");
    let expected_profile = state.checked_profile().unwrap();
    let expected_material = state.material().unwrap();
    packs::install_glyphs(&PackSet::bundled());
    let restored = FabState::restore(|_| None, Some(&doc));
    assert_eq!(restored.profile, profile.id);
    assert_eq!(restored.material.as_deref(), Some(material.id.as_str()));
    // Snapshots have no label field: compare the actual fabrication values.
    assert_eq!(
        knotwork_presets::profile_to_preset(&restored.checked_profile().unwrap()).unwrap().values,
        knotwork_presets::profile_to_preset(&expected_profile).unwrap().values
    );
    assert_eq!(
        knotwork_presets::material_to_preset(&restored.material().unwrap()).values,
        knotwork_presets::material_to_preset(&expected_material).values
    );
    let knot = doc.design.weave().unwrap();
    let result = FabRun::new(&knot, &doc, &restored, (1, 1), None).finish().unwrap();
    assert!(build_artifact(&result.scene, &doc, &restored, (1, 1), true).is_ok());
    let before = doc.presets_inline.clone();
    restored.write_snapshots(&mut doc).unwrap();
    assert_eq!(doc.presets_inline, before);
    // Same id and version but changed values still choose the Document copy.
    let p = Rc::make_mut(&mut user.pack);
    let AnyPreset::Profile(p) = &mut p.presets[1].preset else { unreachable!() };
    p.values.budget.max_paths = Some(1);
    packs::install_glyphs(&PackSet::bundled().with_user(user));
    assert_eq!(FabState::restore(|_| None, Some(&doc)).checked_profile().unwrap().budget, expected_profile.budget);
    packs::install_glyphs(&PackSet::bundled());
    doc.presets_inline = Default::default();
    let missing = FabState::restore(|_| None, Some(&doc));
    assert_eq!(missing.profile, profile.id, "missing references are never silently defaulted");
    assert_eq!(missing.material, Some(material.id));
    assert!(missing.checked_profile().unwrap_err().contains("no Document snapshot"));
    assert!(build_artifact(&result.scene, &doc, &missing, (1, 1), true).is_err());
    doc.presets_inline = before;
    doc.presets_inline.profiles.0.iter_mut().find(|(id, _)| id == &profile.id).unwrap().1.values =
        serde_json::Value::Null;
    let invalid = FabState::restore(|_| None, Some(&doc));
    assert!(invalid.checked_profile().unwrap_err().contains("Invalid Document snapshot"));
    assert!(build_artifact(&result.scene, &doc, &invalid, (1, 1), true).is_err());
}
