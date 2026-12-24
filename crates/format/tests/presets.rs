//! S4: preset files.

use knotwork_format::presets::{
    AnyPreset, BUNDLED_STYLE_FILES, bundled_styles, is_valid_id, parse_any, parse_style, write_style,
};
use knotwork_geom::{Colouring, Rgba, StrokeStyle, Style};
use serde_json::json;

#[test]
fn bundled_presets() {
    let presets = bundled_styles();
    let ids: Vec<&str> = presets.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["knot.classic", "knot.bold", "knot.dense", "knot.line_art"]);
    assert_eq!(presets[0].values, Style::default(), "knot.classic is the default Style");
    assert!(presets[1].values.width.value > Style::default().width.value);
    // Dense: 0.5-cell ribbons within the under-gap constraint (w/2 + g + o ≤ cell/(2√2))
    // and clear of each other at Walls (w + 2o ≤ 2·turn offset).
    let dense = &presets[2].values;
    assert_eq!(dense.width, knotwork_geom::Quantity::cell(0.5));
    let meta = match dense.family {
        Some(knotwork_geom::CurveFamily::TangentBezier(tb)) => tb.meta_offset,
        f => panic!("{f:?}"),
    };
    assert_eq!(meta, knotwork_geom::MetaOffset::Ratio(0.3));
    let (w, g, o) = (0.5, 0.5 * 0.1, 0.5 * 0.1);
    assert!(0.5 * w + g + o <= 1.0 / (2.0 * core::f64::consts::SQRT_2) + 1e-9);
    assert!(w + 2.0 * o <= 2.0 * 0.3 + 1e-9);
    assert_eq!(presets[3].values.stroke, StrokeStyle::Centreline { width_mm: 0.5 });
    assert_eq!(presets[3].values.colouring, Colouring::Single(Rgba::BLACK));
    // The shipped files are canonical: write(parse(f)) == f.
    for ((name, json), p) in BUNDLED_STYLE_FILES.iter().zip(&presets) {
        assert_eq!(String::from_utf8(write_style(p).unwrap()).unwrap(), *json, "{name}");
    }
}

#[test]
fn preset_files() {
    let file = |v: serde_json::Value| serde_json::to_vec(&v).unwrap();
    let style = json!({
        "format": "knot-preset", "format_version": "1.0.0", "kind": "style",
        "id": "acme.leather", "name": "Leather", "version": "1.2.0", "author": "", "x_vendor": 1,
        "tested_by": [{ "who": "Acme", "date": "2026-09-01", "method": "tear test", "notes": "" }],
        "values": { "width": { "value": 0.45, "unit": "cell" }, "cusp": "ogee", "x_inner": true }
    });
    let p = parse_style(&file(style.clone())).unwrap();
    assert_eq!(p.values.width.value, 0.45);
    assert_eq!(p.values.cusp, knotwork_geom::Cusp::Ogee);
    assert_eq!(p.version, "1.2.0");
    assert!(p.ext.contains_key("x_vendor"));
    let out: serde_json::Value = serde_json::from_slice(&write_style(&p).unwrap()).unwrap();
    assert_eq!(out["x_vendor"], json!(1));
    assert_eq!(out["values"]["x_inner"], json!(true));
    assert_eq!(out["tested_by"], style["tested_by"]);
    assert_eq!(parse_style(&write_style(&p).unwrap()).unwrap(), p);

    let material = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "material",
                           "id": "acme.pet_190_calibrated", "name": "PET", "version": "1.0.0",
                           "values": { "class": "film", "thickness": { "value": 0.19, "unit": "mm" } } });
    match parse_any(&file(material)).unwrap() {
        AnyPreset::Material(m) => {
            let t = m.values.thickness.as_ref().unwrap();
            assert_eq!(t.value.0, 0.19);
            assert_eq!(t.confidence, knotwork_format::fab::ConfidenceDto::Unverified, "ungraded values are U");
        }
        other => panic!("{other:?}"),
    }
    let future = json!({ "format": "knot-preset", "format_version": "1.3.0", "kind": "glyph",
                         "id": "acme.g", "name": "G", "version": "1.0.0", "values": {} });
    assert!(matches!(parse_any(&file(future)).unwrap(), AnyPreset::Unknown(_)));
    assert!(matches!(parse_any(&file(json!({ "format": "knot" }))), Err(knotwork_format::Error::Invalid { .. })));
    let bad_id = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "style",
                         "id": "Acme", "name": "x", "version": "1.0.0", "values": {} });
    assert!(parse_style(&file(bad_id)).is_err());
    let major = json!({ "format": "knot-preset", "format_version": "2.0.0", "kind": "style",
                        "id": "acme.x", "name": "x", "version": "1.0.0", "values": {} });
    assert!(matches!(parse_style(&file(major)), Err(knotwork_format::Error::UnsupportedMajor { .. })));
}

#[test]
fn preset_ids() {
    for ok in ["knot.classic", "acme.corners.knotted-corner", "a.b_1"] {
        assert!(is_valid_id(ok), "{ok}");
    }
    for bad in ["knot", "Knot.classic", "acme..x", ".x", "acme.x y", ""] {
        assert!(!is_valid_id(bad), "{bad}");
    }
}

#[cfg(feature = "schemars")]
#[test]
fn preset_schemas_validate_bundled_files() {
    use knotwork_format::presets::PresetKind;
    use knotwork_format::schema::{preset_schema, validate_against};
    let s = preset_schema(PresetKind::Style);
    for (name, json) in BUNDLED_STYLE_FILES {
        let v: serde_json::Value = serde_json::from_str(json).unwrap();
        let issues = validate_against(&s, &v);
        assert!(issues.is_empty(), "{name}: {issues:#?}");
    }
    let bad = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "style", "id": "x",
                      "name": "x", "version": "1", "values": {} });
    assert!(!validate_against(&s, &bad).is_empty());
}

#[test]
fn bundled_materials_and_profiles() {
    use knotwork_format::presets::{
        BUNDLED_MATERIAL_FILES, BUNDLED_PROFILE_FILES, bundled_materials, bundled_profiles, write_material,
        write_profile,
    };
    let m = bundled_materials();
    assert_eq!(m.len(), BUNDLED_MATERIAL_FILES.len());
    let ids: Vec<&str> = m.iter().map(|p| p.id.as_str()).collect();
    assert!(ids.starts_with(&["pet_100", "pet_190", "pet_250", "pet_360", "petg_laser", "pp_sheet"]), "{ids:?}");
    // Canonical files: write(parse(f)) == f.
    for ((name, json), p) in BUNDLED_MATERIAL_FILES.iter().zip(&m) {
        assert_eq!(String::from_utf8(write_material(p).unwrap()).unwrap(), *json, "{name}");
        assert_eq!(*name, format!("{}.material.json", p.id));
    }
    let pet = &m[1].values;
    assert_eq!(pet.min_bridge.as_ref().unwrap().value.0, 1.5);
    assert_eq!(pet.min_bridge.as_ref().unwrap().confidence, knotwork_format::fab::ConfidenceDto::Convention);
    assert!(m.iter().find(|p| p.id == "pp_sheet").unwrap().values.hidden);
    let p = bundled_profiles();
    assert_eq!(p.len(), BUNDLED_PROFILE_FILES.len());
    for ((name, json), pr) in BUNDLED_PROFILE_FILES.iter().zip(&p) {
        assert_eq!(String::from_utf8(write_profile(pr).unwrap()).unwrap(), *json, "{name}");
    }
    let lb = p.iter().find(|p| p.id == "lightburn").unwrap();
    assert_eq!(lb.values.layers[0].stroke.as_deref(), Some("#FF0000"));
    let cricut = p.iter().find(|p| p.id == "cricut_12x12").unwrap();
    assert_eq!(cricut.values.budget.max_paths, Some(5000));
}

#[test]
fn material_and_profile_ids() {
    use knotwork_format::presets::{is_valid_preset_id, parse_material, parse_profile};
    // Bare ids are the bundled spelling of Materials and Profiles only.
    assert!(is_valid_preset_id("material", "pet_190"));
    assert!(is_valid_preset_id("profile", "lightburn"));
    assert!(!is_valid_preset_id("style", "classic"));
    assert!(!is_valid_preset_id("material", "PET"));
    let bytes = |v: serde_json::Value| serde_json::to_vec(&v).unwrap();
    // A user copy with an unknown key keeps it; a wrong kind is refused.
    let mine = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "material",
                       "id": "acme.pet_190", "name": "Mine", "version": "1.1.0",
                       "values": { "class": "film", "laser": "allowed", "x_shop": "A3",
                                   "min_bridge": { "value": 0.07, "unit": "in", "confidence": "supported",
                                                   "tested_by": { "who": "Acme", "date": "2026-09-01", "method": "tear_test" } } } });
    let p = parse_material(&bytes(mine)).unwrap();
    assert!(p.values.ext.contains_key("x_shop"));
    let b = p.values.min_bridge.as_ref().unwrap();
    assert!((b.to_base() - 1.778).abs() < 1e-9);
    assert_eq!(b.tested_by.as_ref().unwrap().who, "Acme");
    let out: serde_json::Value =
        serde_json::from_slice(&knotwork_format::presets::write_material(&p).unwrap()).unwrap();
    assert_eq!(out["values"]["x_shop"], json!("A3"));
    assert!(parse_profile(&knotwork_format::presets::write_material(&p).unwrap()).is_err());
    // A material without a class is invalid.
    let bad = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "material",
                      "id": "acme.x", "name": "x", "version": "1.0.0", "values": {} });
    assert!(parse_material(&bytes(bad)).is_err());
}

#[cfg(feature = "schemars")]
#[test]
fn material_and_profile_schemas_validate_bundled_files() {
    use knotwork_format::presets::{BUNDLED_MATERIAL_FILES, BUNDLED_PROFILE_FILES, PresetKind};
    use knotwork_format::schema::{preset_schema, validate_against};
    for (kind, files) in [(PresetKind::Material, BUNDLED_MATERIAL_FILES), (PresetKind::Profile, BUNDLED_PROFILE_FILES)]
    {
        let s = preset_schema(kind);
        for (name, json) in files {
            let v: serde_json::Value = serde_json::from_str(json).unwrap();
            let issues = validate_against(&s, &v);
            assert!(issues.is_empty(), "{name}: {issues:#?}");
        }
    }
    let s = preset_schema(PresetKind::Material);
    let bad = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "material", "id": "pet_190",
                      "name": "x", "version": "1", "values": { "class": "wood" } });
    assert!(!validate_against(&s, &bad).is_empty(), "unknown class");
    let s = preset_schema(PresetKind::Profile);
    let bad = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "profile", "id": "Bad Id",
                      "name": "x", "version": "1", "values": {} });
    assert!(validate_against(&s, &bad).len() >= 2, "bad id and missing fields");
}

/// The bundled Tool presets parse, round-trip and validate against
/// their schema; a Tool without a kind is invalid.
#[cfg(feature = "schemars")]
#[test]
fn tool_presets_parse_and_validate() {
    use knotwork_format::presets::{BUNDLED_TOOL_FILES, PresetKind, bundled_tools, parse_any, parse_tool, write_tool};
    use knotwork_format::schema::{preset_schema, validate_against};
    let tools = bundled_tools();
    assert_eq!(tools.len(), BUNDLED_TOOL_FILES.len());
    assert!(tools.iter().any(|t| t.id == "swivel_knife"));
    let s = preset_schema(PresetKind::Tool);
    for (name, json) in BUNDLED_TOOL_FILES {
        let v: serde_json::Value = serde_json::from_str(json).unwrap();
        let issues = validate_against(&s, &v);
        assert!(issues.is_empty(), "{name}: {issues:#?}");
        let p = parse_tool(json.as_bytes()).unwrap();
        assert_eq!(String::from_utf8(write_tool(&p).unwrap()).unwrap(), *json, "{name} round-trips byte for byte");
        assert!(matches!(parse_any(json.as_bytes()).unwrap(), knotwork_format::presets::AnyPreset::Tool(_)));
    }
    let bad = json!({ "format": "knot-preset", "format_version": "1.0.0", "kind": "tool", "id": "acme.knife",
                      "name": "x", "version": "1.0.0", "values": {} });
    assert!(parse_tool(&serde_json::to_vec(&bad).unwrap()).is_err());
    assert!(!validate_against(&s, &bad).is_empty());
}

// ── the preset version policy ──

#[test]
fn version_policy_prefers_the_snapshot_when_the_installed_preset_differs() {
    use knotwork_format::presets::{PresetKind, PresetSource, bundled_materials, reconcile};
    use knotwork_format::{Notice, PresetsInline};

    let installed = AnyPreset::Material(bundled_materials().remove(1));
    let id = installed.id().to_owned();
    let values = installed.values_json().unwrap();
    let mut inline = PresetsInline::default();

    // No snapshot: the installed preset, or nothing.
    assert_eq!(
        reconcile(&inline, PresetKind::Material, &id, Some(("1.0.0", &values))),
        (PresetSource::Installed, None)
    );
    assert_eq!(reconcile(&inline, PresetKind::Material, &id, None), (PresetSource::Missing, None));

    // Same version, same values (even written differently): installed, no notice.
    let snap = installed.snapshot().unwrap();
    let version = snap.version.clone();
    inline.materials.insert(id.clone(), snap.clone());
    let reformatted: serde_json::Value = serde_json::from_str(&values.to_string().replace(".0,", ".00,")).unwrap();
    assert_eq!(
        reconcile(&inline, PresetKind::Material, &id, Some((&version, &reformatted))),
        (PresetSource::Installed, None)
    );

    // Not installed (the pack was removed): the snapshot, silently.
    assert_eq!(
        reconcile(&inline, PresetKind::Material, &id, None),
        (PresetSource::Snapshot(snap.values.clone()), None)
    );

    // Another version installed: the snapshot, with the notice.
    let (src, notice) = reconcile(&inline, PresetKind::Material, &id, Some(("2.0.0", &values)));
    assert_eq!(src, PresetSource::Snapshot(snap.values.clone()));
    let notice = notice.unwrap();
    assert_eq!(
        notice,
        Notice::PresetVersionDiffers {
            kind: PresetKind::Material,
            id: id.clone(),
            snapshot: version.clone(),
            installed: "2.0.0".into()
        }
    );
    assert!(notice.to_string().contains("2.0.0"), "{notice}");

    // Same version, other values (edited without a version bump): the snapshot, with the notice.
    let mut edited = values.clone();
    edited["bridge_k"] = json!(9.5);
    let (src, notice) = reconcile(&inline, PresetKind::Material, &id, Some((&version, &edited)));
    assert!(matches!(src, PresetSource::Snapshot(_)));
    assert!(notice.unwrap().to_string().contains("same version"));

    // Styles compare as Styles.
    let classic = AnyPreset::Style(bundled_styles().remove(0));
    inline.styles.insert("knot.classic".into(), classic.snapshot().unwrap());
    let v = classic.values_json().unwrap();
    assert_eq!(reconcile(&inline, PresetKind::Style, "knot.classic", Some(("1.0.0", &v))).0, PresetSource::Installed);
    let bold = AnyPreset::Style(bundled_styles().remove(1)).values_json().unwrap();
    assert!(reconcile(&inline, PresetKind::Style, "knot.classic", Some(("1.0.0", &bold))).1.is_some());
    // Tools have no snapshots.
    assert_eq!(reconcile(&inline, PresetKind::Tool, "gouge_8", Some(("1.0.0", &v))).0, PresetSource::Installed);
}
