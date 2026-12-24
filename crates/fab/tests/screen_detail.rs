//! Physical Scene entry points reject editor-only geometry before losing detail metadata.
use knotwork_core::{Design, GridSource};
use knotwork_fab::{Error, ExportSettings, PlotterMode, PlotterSpec, layered, shipped_profile};
use knotwork_geom::{LayoutOptions, Purpose, Scene, ScreenDetail, Style, layout};

fn reduced() -> Scene {
    let design = Design::grid(GridSource::new(3, 4));
    layout(
        &design.weave().unwrap(),
        &design,
        &Style::default(),
        Purpose::Screen,
        &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
    )
    .unwrap()
}

fn needs_full<T: core::fmt::Debug>(result: Result<T, Error>) {
    assert_eq!(result.unwrap_err(), Error::NeedsFullScene);
}

#[test]
fn layered_rejects_reduced_before_dxf_conversion_including_plotter_draw() {
    let scene = reduced();
    for mode in [PlotterMode::Draw, PlotterMode::Cut] {
        let settings = ExportSettings {
            force: true,
            plotter: Some(PlotterSpec { mode, ..Default::default() }),
            ..Default::default()
        };
        for purpose in [
            Purpose::Screen,
            Purpose::Print,
            Purpose::TransferSheet,
            Purpose::CutStencil,
            Purpose::Laser,
            Purpose::Plotter,
            Purpose::Cnc,
            Purpose::Solid,
            Purpose::Chart,
        ] {
            needs_full(layered(&scene, purpose, &settings));
        }
        let spec = settings.plotter.as_ref().unwrap();
        let profile = shipped_profile("generic_plotter").unwrap();
        needs_full(knotwork_fab::plotter_layers(&scene, spec, profile, None));
        needs_full(knotwork_fab::plotter_svg(&scene, spec, profile, None));
        needs_full(knotwork_fab::export(&scene, Purpose::Plotter, profile, None, &settings));
    }
}

#[test]
fn physical_scene_entry_points_keep_the_full_detail_guard() {
    let scene = reduced();
    let style = Style::default();
    let laser = shipped_profile("lightburn").unwrap();
    let stencil = shipped_profile("cricut_12x12").unwrap();
    let material = knotwork_fab::shipped_material("pet_190").unwrap();
    needs_full(knotwork_fab::laser_layers(&scene, &Default::default(), laser, None));
    needs_full(knotwork_fab::laser_svg(&scene, laser, &Default::default()));
    needs_full(knotwork_fab::layered_svg(&scene, &Default::default(), laser, None));
    needs_full(knotwork_fab::cnc_layers(&scene, &Default::default()));
    needs_full(knotwork_fab::cnc_inlay(&scene, &Default::default()));
    needs_full(knotwork_fab::heightmap(&scene, &Default::default()));
    needs_full(knotwork_fab::solid(&scene, &Default::default()));
    needs_full(knotwork_fab::solid_mesh(&scene, &Default::default()));
    needs_full(knotwork_fab::solid_curves(&scene, &Default::default()));
    needs_full(knotwork_fab::stencil(&scene, &Default::default(), material, stencil));
    needs_full(knotwork_fab::two_layer(&scene, &Default::default(), material, stencil));
    needs_full(knotwork_fab::print_content(&scene, &style, &Default::default()));
    let list =
        knotwork_render::display_list(&scene, &knotwork_render::View::finished(), &style, &Default::default()).unwrap();
    needs_full(knotwork_fab::print_content_from_list(&scene, &list, &Default::default()));
    needs_full(knotwork_fab::transfer_content(&scene, &Default::default()));
    #[cfg(feature = "dxf")]
    needs_full(knotwork_fab::cnc_dxf(&scene, &Default::default()));
    #[cfg(feature = "pdf")]
    {
        needs_full(knotwork_fab::print_pdf(&scene, &style, &Default::default(), &Default::default()));
        needs_full(knotwork_fab::transfer_pdf(&scene, &style, &Default::default(), &Default::default()));
    }
}

#[cfg(feature = "dxf")]
#[test]
fn full_layered_paths_and_dxf_bytes_match_existing_laser_preparation() {
    let design = Design::grid(GridSource::new(3, 4));
    let scene = layout(&design.weave().unwrap(), &design, &Style::default(), Purpose::Laser, &LayoutOptions::default())
        .unwrap();
    let profile = shipped_profile("lightburn").unwrap();
    // Generic layered preserves Scene order; Laser normally reorders cuts.
    let spec = knotwork_fab::LaserSpec {
        kerf: Some(knotwork_fab::KerfMode::None),
        cut_order: Some(knotwork_fab::CutOrder::AsIs),
        score_under_gaps: false,
        ..Default::default()
    };
    let settings = ExportSettings { laser: Some(spec.clone()), ..Default::default() };
    let actual = layered(&scene, Purpose::Laser, &settings).unwrap();
    let expected = knotwork_fab::laser_layers(&scene, &spec, profile, None).unwrap();
    assert!(!actual.cut.is_empty());
    for layer in [
        knotwork_geom::Layer::Cut,
        knotwork_geom::Layer::Score,
        knotwork_geom::Layer::Engrave,
        knotwork_geom::Layer::Registration,
    ] {
        assert_eq!(actual.layer(layer), expected.layer(layer));
    }
    assert_eq!(
        knotwork_fab::profile_dxf(&actual, profile, 0.02).unwrap(),
        knotwork_fab::profile_dxf(&expected, profile, 0.02).unwrap()
    );
    assert_eq!(
        knotwork_fab::laser_dxf(&actual, knotwork_fab::DxfFlavour::R13Flat, 0.02).unwrap(),
        knotwork_fab::laser_dxf(&expected, knotwork_fab::DxfFlavour::R13Flat, 0.02).unwrap()
    );
}
