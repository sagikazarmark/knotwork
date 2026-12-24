//! S3: shipped Materials, Profiles and beds.

use knotwork_fab::{
    Confidence, Construct, DxfFlavour, FieldEdit, GradedField, KerfMode, LaserPolicy, MaterialPatch, Protocol, Purpose,
    RegOutput, TestedBy, UnitDecl, calibrate_pencil_offset, check_registry, merge_material, record_test, shipped_bed,
    shipped_beds, shipped_material, shipped_materials, shipped_profile, shipped_profiles,
};
use knotwork_geom::{Layer, Rgb};

#[test]
fn shipped_ids() {
    let p: Vec<&str> = shipped_profiles().iter().map(|p| p.id.as_ref()).collect();
    for id in [
        "lightburn",
        "glowforge",
        "xtool",
        "generic_laser",
        "cricut_12x12",
        "cricut_12x24",
        "cricut_knife",
        "silhouette_svg",
        "silhouette_dxf",
        "generic_plotter",
        "carbide_create",
        "vcarve",
        "easel",
        "generic_cnc",
        "generic_svg",
        "generic_dxf2000",
        "screen",
        "print",
        "transfer",
        "ponoko",
    ] {
        assert!(p.contains(&id), "{id}");
    }
    let m: Vec<&str> = shipped_materials().iter().map(|m| m.id.as_ref()).collect();
    for id in [
        "pet_100",
        "pet_190",
        "pet_250",
        "pet_360",
        "petg_laser",
        "pp_sheet",
        "ldpe_1000",
        "lldpe_1600",
        "lldpe_3200",
        "ply_3",
        "acrylic_3",
        "vinyl_adhesive",
        "card_diode",
        "silver_925",
        "brass_tin",
        "pa12_sls",
        "resin_sla",
        "aida_11",
        "aida_14",
        "aida_16",
        "aida_18",
    ] {
        assert!(m.contains(&id), "{id}");
    }
    let b: Vec<&str> = shipped_beds().iter().map(|b| b.id.as_ref()).collect();
    assert_eq!(
        b,
        [
            "glowforge_perf",
            "aura",
            "generic_12x20",
            "cricut_12x12",
            "cricut_12x24",
            "cricut_joy",
            "cameo_12x12",
            "cameo_12x24",
            "vcarve_desktop"
        ]
    );
    // Ids are unique.
    for (i, a) in p.iter().enumerate() {
        assert!(!p[..i].contains(a), "duplicate profile {a}");
    }
    for (i, a) in m.iter().enumerate() {
        assert!(!m[..i].contains(a), "duplicate material {a}");
    }
}

#[test]
fn reviewed_material_values() {
    // `pet_190` shows 0.19 mm, bridge 1.5 (C), feature 1.0 (C), empty "tested by".
    let pet = shipped_material("pet_190").unwrap();
    assert_eq!(pet.thickness(), Some(0.19));
    let b = pet.min_bridge_mm.as_ref().unwrap();
    assert_eq!((b.value, b.confidence), (1.5, Confidence::Convention));
    let f = pet.min_feature_mm.as_ref().unwrap();
    assert_eq!((f.value, f.confidence), (1.0, Confidence::Convention));
    assert_eq!(pet.bridge_k, 0.25);
    assert!(pet.max_bridge_length_mm.is_none(), "bridge length check is off by default");
    let row = |id: &str| {
        let m = shipped_material(id).unwrap();
        let g = |o: &Option<knotwork_fab::GradedMm>| o.as_ref().map(|g| (g.value, g.confidence.letter()));
        (m.thickness(), g(&m.min_bridge_mm), g(&m.min_feature_mm), g(&m.min_piece_mm), g(&m.kerf_mm), m.laser)
    };
    use LaserPolicy::*;
    assert_eq!(row("pet_100"), (Some(0.10), Some((1.5, 'C')), Some((1.0, 'C')), None, Some((0.1, 'U')), Allowed));
    assert_eq!(row("pet_250"), (Some(0.25), Some((1.2, 'C')), Some((1.0, 'C')), None, Some((0.15, 'U')), Allowed));
    assert_eq!(row("pet_360"), (Some(0.36), Some((1.0, 'C')), Some((1.0, 'S')), None, Some((0.15, 'U')), Allowed));
    assert_eq!(row("petg_laser"), (None, Some((1.0, 'V')), Some((1.0, 'V')), Some((6.0, 'V')), Some((0.2, 'V')), Only));
    assert_eq!(row("pp_sheet"), (Some(0.3), Some((2.0, 'U')), Some((1.5, 'U')), None, None, Allowed));
    assert_eq!(
        row("ldpe_1000"),
        (Some(1.0), Some((2.0, 'C')), Some((1.0, 'S')), Some((6.0, 'S')), Some((0.2, 'U')), Only)
    );
    assert_eq!(row("lldpe_3200").1, Some((3.0, 'C')));
    assert_eq!(row("ply_3"), (Some(3.0), Some((3.0, 'C')), Some((1.0, 'V')), Some((6.0, 'V')), Some((0.2, 'C')), Only));
    assert_eq!(row("acrylic_3").4, Some((0.2, 'V')));
    assert_eq!(row("vinyl_adhesive"), (Some(0.16), None, Some((0.5, 'U')), None, None, Never));
    assert_eq!(row("card_diode").4, Some((0.06, 'U')));
    assert!(shipped_material("pp_sheet").unwrap().hidden);
    assert!(shipped_materials().iter().filter(|m| m.id != "pp_sheet").all(|m| !m.hidden));
    let silver = shipped_material("silver_925").unwrap();
    let p = silver.printability.as_ref().unwrap();
    assert_eq!((p.min_wall_mm, p.min_wire_mm, p.detail_mm, p.clearance_mm), (0.8, 1.0, 0.3, 0.3));
    assert_eq!(silver.density_g_cm3.as_ref().unwrap().value, 10.4);
    assert!((shipped_material("aida_14").unwrap().fabric.as_ref().unwrap().pitch_mm() - 1.814).abs() < 1e-3);
    // Nothing shipped is "tested".
    for m in shipped_materials() {
        for f in GradedField::ALL {
            if let Some(g) = f.get(m) {
                assert!(g.tested_by.is_none(), "{} {f:?}", m.id);
            }
        }
    }
}

#[test]
fn profile_conventions() {
    let lb = shipped_profile("lightburn").unwrap();
    assert_eq!(lb.implied_purpose(), Some(Purpose::Laser));
    let colour = |op| lb.layer(op).map(|l| (l.stroke, l.fill, l.output));
    assert_eq!(colour(Layer::Cut), Some((Some(Rgb(0xFF, 0, 0)), None, true)));
    assert_eq!(colour(Layer::Score), Some((Some(Rgb(0, 0, 0xFF)), None, true)));
    assert_eq!(colour(Layer::Engrave), Some((None, Some(Rgb(0, 0, 0)), true)));
    assert_eq!(colour(Layer::Registration), Some((Some(Rgb(0xF3, 0x69, 0x26)), None, false)));
    assert_eq!(lb.kerf_default, KerfMode::Cam);
    assert_eq!(lb.registration_output, RegOutput::ToolLayer);
    assert_eq!(shipped_profile("xtool").unwrap().layers, lb.layers, "xTool uses LightBurn's palette");
    let map = lb.layer_colours();
    assert_eq!(map.entries[&Layer::Frame], map.entries[&Layer::Cut], "the Frame is cut");

    let cricut = shipped_profile("cricut_12x12").unwrap();
    assert_eq!(cricut.budget.max_paths, Some(5000));
    let mat = cricut.bed.as_ref().unwrap();
    assert_eq!((mat.w_mm, mat.h_mm), (292.0, 292.0));
    assert_eq!(shipped_profile("cricut_12x24").unwrap().bed.as_ref().unwrap().h_mm, 595.0);
    for c in
        [Construct::Clip, Construct::Mask, Construct::Pattern, Construct::Text, Construct::Image, Construct::Gradient]
    {
        assert!(cricut.forbidden.contains(c), "{c:?}");
    }
    assert!(cricut.forbidden.contains(Construct::StrokeAsGeometry));
    assert_eq!(cricut.layer(Layer::Cut).unwrap().stroke, None, "Cricut cuts are fills, no strokes");
    let knife = shipped_profile("cricut_knife").unwrap().cutter.unwrap();
    assert_eq!((knife.max_thickness_mm, knife.max_width_mm, knife.min_piece_mm), (Some(2.4), Some(279.0), Some(19.0)));

    let sil = shipped_profile("silhouette_dxf").unwrap();
    assert_eq!(sil.dxf, Some(DxfFlavour::R13Flat));
    assert_eq!(sil.units, UnitDecl::DxfMm);
    assert!(sil.layers.iter().all(|l| l.dxf_name == "0"));
    assert_eq!(shipped_profile("silhouette_svg").unwrap().units, UnitDecl::SvgMm { note_72dpi: true });

    let gf = shipped_profile("glowforge").unwrap();
    assert_eq!(gf.bed.as_ref().map(|b| (b.w_mm, b.h_mm)), Some((279.0, 495.0)));
    assert!(gf.forbidden.contains(Construct::Text));
    assert_eq!(shipped_profile("ponoko").unwrap().budget.max_nodes, Some(3000));
    let dxf = shipped_profile("generic_dxf2000").unwrap();
    let names: Vec<(&str, u8)> = dxf.layers.iter().map(|l| (l.dxf_name.as_ref(), l.aci)).collect();
    assert_eq!(names, [("CUT", 1), ("SCORE", 5), ("ENGRAVE", 7), ("REG", 30)]);
    assert_eq!(shipped_profile("vcarve").unwrap().bed.as_ref().unwrap().w_mm, 609.6);
    assert_eq!(shipped_bed("cricut_joy").unwrap().confidence, Confidence::Unverified);

    // Every Profile's units suit its format, and every Profile serves ≥ 1 Purpose.
    for p in shipped_profiles() {
        assert!(p.units.suits(p.format), "{}", p.id);
        assert!(!p.purposes.is_empty(), "{}", p.id);
    }
}

#[test]
fn every_registry_has_c10() {
    for p in shipped_profiles() {
        for &purpose in p.purposes.iter() {
            for m in shipped_materials().iter().map(Some).chain([None]) {
                let r = check_registry(purpose, p, m);
                assert!(!r.is_empty() && r.contains(&knotwork_fab::CheckCode::C10), "{} {purpose:?}", p.id);
            }
        }
    }
    let stencil =
        check_registry(Purpose::CutStencil, shipped_profile("cricut_12x12").unwrap(), shipped_material("pet_190"));
    use knotwork_fab::CheckCode::*;
    for c in [C01, C02, S03, C03, S06, S07, C05, C06, C07, C08, C09, C10, C12, S09, S12] {
        assert!(stencil.contains(&c), "{c:?} in {stencil:?}");
    }
    assert!(!stencil.contains(&S05), "S05 is for knife blades");
    assert!(check_registry(Purpose::CutStencil, shipped_profile("cricut_knife").unwrap(), None).contains(&S05));
    let pos = |c| stencil.iter().position(|x| *x == c).unwrap();
    assert!(pos(C01) < pos(C02) && pos(C02) < pos(C05) && pos(C05) < pos(C10) && pos(C10) < pos(S12));
}

fn tester() -> TestedBy {
    TestedBy {
        who: "Bronwen".into(),
        date: "2026-10-26".into(),
        tool: "Cameo 4".into(),
        method: Protocol::TearTest,
        notes: String::new(),
    }
}

#[test]
fn user_overrides() {
    let pet = shipped_material("pet_190").unwrap();
    // A numeric override without tested_by drops to U.
    let patch = MaterialPatch {
        id: Some("acme.pet_190_mine".into()),
        fields: vec![FieldEdit { field: GradedField::MinBridge, value: Some(2.0), tested_by: None }],
        bridge_k: Some(0.9),
        ..MaterialPatch::default()
    };
    let m = merge_material(pet, &patch);
    assert_eq!(m.id, "acme.pet_190_mine");
    let b = m.min_bridge_mm.as_ref().unwrap();
    assert_eq!((b.value, b.confidence), (2.0, Confidence::Unverified));
    assert_eq!(m.bridge_k, 0.5, "k clamped to 0..0.5");
    assert_eq!(m.min_feature_mm, pet.min_feature_mm, "untouched fields keep their grade");
    // With a test record → S and the record; a hidden Material is shown.
    let pp = shipped_material("pp_sheet").unwrap();
    let tested = MaterialPatch {
        fields: vec![FieldEdit { field: GradedField::MinBridge, value: Some(1.9), tested_by: Some(tester()) }],
        ..MaterialPatch::default()
    };
    let m = merge_material(pp, &tested);
    let b = m.min_bridge_mm.as_ref().unwrap();
    assert_eq!((b.value, b.confidence), (1.9, Confidence::Supported));
    assert_eq!(b.tested_by.as_ref().unwrap().who, "Bronwen");
    assert!(!m.hidden);
    // Clearing a limit.
    let cleared = merge_material(
        pet,
        &MaterialPatch {
            fields: vec![FieldEdit { field: GradedField::Kerf, value: None, tested_by: None }],
            ..MaterialPatch::default()
        },
    );
    assert!(cleared.kerf_mm.is_none());
    // record_test (pencil calibration).
    let mut mine = pet.clone();
    let offset = calibrate_pencil_offset(&[20.58, 20.62, 20.60], 20.0).unwrap();
    assert!((offset - 0.30).abs() < 1e-9);
    record_test(&mut mine, GradedField::PencilOffset, offset, TestedBy { method: Protocol::PencilTrace, ..tester() });
    assert_eq!(mine.pencil_offset_mm.as_ref().unwrap().confidence, Confidence::Supported);
    assert_eq!(calibrate_pencil_offset(&[20.5, 20.6], 20.0), None, "needs three readings");
    assert_eq!(calibrate_pencil_offset(&[20.3, 20.6, 20.6], 20.0), None, "spread > 0.2 mm");
}

#[cfg(feature = "serde")]
#[test]
fn presets_serde_round_trip() {
    for p in shipped_profiles() {
        let v = serde_json::to_value(p).unwrap();
        let back: knotwork_fab::Profile = serde_json::from_value(v).unwrap();
        assert_eq!(&back, p, "{}", p.id);
    }
    for m in shipped_materials() {
        let back: knotwork_fab::Material = serde_json::from_value(serde_json::to_value(m).unwrap()).unwrap();
        assert_eq!(&back, m, "{}", m.id);
    }
}
