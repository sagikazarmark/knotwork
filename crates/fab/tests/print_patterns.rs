use knotwork_core::{Design, GridSource};
use knotwork_fab::{PrintSpec, print_content};
use knotwork_geom::kurbo::Shape;
use knotwork_geom::{FillPattern, LayoutOptions, PatternKind, Purpose, Role, Style, layout, with_region_fills};

#[test]
fn print_patterns_are_clipped_ink_with_gaps_not_solid_region_fills() {
    let design = Design::grid(GridSource::new(4, 4));
    let knot = design.weave().unwrap();
    for kind in [PatternKind::Hatch, PatternKind::CrossHatch, PatternKind::Dots, PatternKind::Checker] {
        let mut style = Style::default();
        style.effects.region_pattern = Some(FillPattern { kind, ..Default::default() });
        let scene =
            with_region_fills(layout(&knot, &design, &style, Purpose::Print, &LayoutOptions::default()).unwrap());
        let regions: Vec<_> = scene.items.iter().filter(|i| i.role == Role::RegionFill).collect();
        let region_area: f64 = regions.iter().map(|i| i.path.area().abs()).sum();
        let content = print_content(&scene, &style, &PrintSpec::default()).unwrap();
        assert!(content.items.iter().all(|i| i.paint.pattern.is_none()), "no unresolved pattern references");
        let ink: Vec<_> = content.items.iter().filter(|i| i.layer == knotwork_geom::Layer::Regions).collect();
        let ink_area: f64 = ink.iter().map(|i| i.path.area().abs()).sum();
        assert!(ink_area > 0.0 && ink_area < region_area * 0.8, "{kind:?}: {ink_area}/{region_area}");
        for i in ink {
            assert!(
                regions.iter().any(|r| {
                    let b = r.path.bounding_box().inflate(0.01, 0.01);
                    b.contains(i.bbox.origin()) && b.contains((i.bbox.x1, i.bbox.y1))
                }),
                "ink stays inside its Region bounds"
            );
        }
    }
}

#[test]
fn dense_print_patterns_return_a_controlled_error() {
    let design = Design::grid(GridSource::new(4, 4));
    let knot = design.weave().unwrap();
    let mut style = Style::default();
    style.effects.region_pattern =
        Some(FillPattern { spacing: knotwork_geom::Quantity::mm(0.02), ..Default::default() });
    let scene = with_region_fills(layout(&knot, &design, &style, Purpose::Print, &LayoutOptions::default()).unwrap());
    assert!(matches!(
        print_content(&scene, &style, &PrintSpec::default()),
        Err(knotwork_fab::Error::InvalidSetting(_))
    ));
}
