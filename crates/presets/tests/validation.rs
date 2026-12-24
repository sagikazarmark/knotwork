use knotwork_format::dto::Num;
use knotwork_format::fab::{FabricDto, GradedDto, GradedUnitDto, LengthDto};
use knotwork_presets::{material_from_preset, profile_from_preset, tool_from_preset};

fn graded(unit: GradedUnitDto, value: f64) -> GradedDto {
    let mut g = knotwork_format::presets::bundled_materials().into_iter().find_map(|p| p.values.thickness).unwrap();
    g.unit = unit;
    g.value = Num(value);
    g
}

#[test]
fn dimensions_reject_density_units_and_density_rejects_lengths() {
    let mut material = knotwork_format::presets::bundled_materials().remove(0);
    material.values.min_bridge = Some(graded(GradedUnitDto::GramsPerCm3, 1.0));
    assert!(material_from_preset(&material).unwrap_err().contains("min_bridge: wrong unit"));
    material.values.min_bridge = None;
    material.values.density = Some(graded(GradedUnitDto::Mm, 1.0));
    assert!(material_from_preset(&material).unwrap_err().contains("density: wrong unit"));
    let mut tool = knotwork_format::presets::bundled_tools().remove(0);
    tool.values.min_radius = Some(graded(GradedUnitDto::GramsPerCm3, 1.0));
    assert!(tool_from_preset(&tool).unwrap_err().contains("min_radius: wrong unit"));
}

#[test]
fn invalid_ranges_are_rejected_instead_of_dropped_or_propagated() {
    for value in [-1.0, f64::NAN, f64::INFINITY] {
        let mut material = knotwork_format::presets::bundled_materials().remove(0);
        material.values.thickness = Some(graded(GradedUnitDto::Mm, value));
        assert!(material_from_preset(&material).is_err());
        material.values.thickness = None;
        material.values.fabric = Some(FabricDto { count_per_in: Num(value), ext: Default::default() });
        assert!(material_from_preset(&material).is_err());
        let mut profile = knotwork_format::presets::bundled_profiles().remove(0);
        profile.values.budget.simplify_start = LengthDto::mm(value);
        assert!(profile_from_preset(&profile).is_err());
        let mut tool = knotwork_format::presets::bundled_tools().remove(0);
        tool.values.width = Some(LengthDto::mm(value));
        assert!(tool_from_preset(&tool).is_err());
    }
    let mut material =
        knotwork_format::presets::bundled_materials().into_iter().find(|p| p.values.printability.is_some()).unwrap();
    for value in [-1.0, 100.0, f64::NAN, f64::INFINITY] {
        material.values.printability.as_mut().unwrap().shrink_pct = Some(Num(value));
        assert!(material_from_preset(&material).is_err());
    }
    material.values.printability.as_mut().unwrap().shrink_pct = Some(Num(2.5));
    assert_eq!(material_from_preset(&material).unwrap().printability.unwrap().shrink_pct, Some(2.5));
}

#[test]
fn inch_dimensions_convert_to_mm() {
    let mut material = knotwork_format::presets::bundled_materials().remove(0);
    material.values.thickness = Some(graded(GradedUnitDto::In, 0.1));
    assert!((material_from_preset(&material).unwrap().thickness_mm.unwrap().value - 2.54).abs() < 1e-10);
}
