use knotwork_core::{Design, GridSource};
use knotwork_format::Document;
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Role, ScreenDetail, Style, layout};
use knotwork_render::{DrawMode, SvgOptions, UnderGap, View, display_list};
use knotwork_studio::core::{
    derive::{Derived, ViewChoice, pin_bounds, render_style, scene_key, visible_centreline_d},
    doc::DocState,
    export,
};

fn doc() -> DocState {
    DocState::new(Document::new(Design::grid(GridSource::new(9, 10)), Style::default()))
}

#[test]
fn editor_display_hits_tools_and_exports_match_full_oracle() {
    let doc = doc();
    let mut der = Derived::default();
    der.derive_sync(&doc, ViewChoice::Finished);
    let small = der.scene.as_ref().unwrap();
    assert_eq!(small.detail, ScreenDetail::Painted);
    assert!(!small.items.iter().any(|i| i.role == Role::RibbonEdge));
    let (_, mut full) = export::screen_scene(&doc.document, &doc.document.style).unwrap();
    assert_eq!(full.detail, ScreenDetail::Full);
    assert!(full.items.iter().any(|i| i.role == Role::RibbonEdge));
    pin_bounds(&mut full);
    let style = render_style(&doc.document.style, der.knot.as_ref().unwrap(), &der.slots);
    for view in [
        View::finished(),
        View::skeleton(UnderGap::None),
        View::skeleton(UnderGap::Break),
        View::Construction { dots: true, breaks: true, bands: false, cell_lines: true, grey_k: 15 },
    ] {
        let opts = SvgOptions::default();
        assert_eq!(
            display_list(small, &view, &style, &opts).unwrap(),
            display_list(&full, &view, &style, &opts).unwrap()
        );
    }
    for tool in knotwork_fab::shipped_tools() {
        assert_eq!(knotwork_fab::tool_issues(small, tool), knotwork_fab::tool_issues(&full, tool));
    }
    for strand in 0..small.strands.len() as u32 {
        assert_eq!(
            visible_centreline_d(small, strand, Default::default()),
            visible_centreline_d(&full, strand, Default::default())
        );
    }
    full.items.retain(|i| i.role != Role::RibbonEdge);
    full.detail = ScreenDetail::Painted;
    assert_eq!(**small, full);
}

#[test]
fn incompatible_consumers_reject_instead_of_silently_rendering_or_exporting() {
    let doc = doc();
    let k = doc.design().weave().unwrap();
    let s = layout(
        &k,
        doc.design(),
        &doc.document.style,
        Purpose::Screen,
        &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
    )
    .unwrap();
    for view in [
        View::Finished { mode: DrawMode::True },
        View::XRay { hidden: knotwork_render::Hidden::Dashed },
        View::Construction { dots: false, breaks: false, bands: true, cell_lines: false, grey_k: 15 },
    ] {
        assert_eq!(
            display_list(&s, &view, &Style::default(), &SvgOptions::default()).unwrap_err(),
            knotwork_render::Error::NeedsFullScene
        );
    }
    let mut forged = s.clone();
    forged.purpose = Purpose::Print;
    assert_eq!(
        display_list(&forged, &View::finished(), &Style::default(), &SvgOptions::default()).unwrap_err(),
        knotwork_render::Error::NeedsFullScene
    );
    let transparent = Style { background: None, ..Default::default() };
    assert_eq!(
        display_list(&s, &View::finished(), &transparent, &SvgOptions::default()).unwrap_err(),
        knotwork_render::Error::NeedsFullScene
    );
    assert!(matches!(
        knotwork_fab::print_content(&s, &Style::default(), &Default::default()),
        Err(knotwork_fab::Error::NeedsFullScene)
    ));
    assert!(matches!(
        knotwork_fab::transfer_content(&s, &Default::default()),
        Err(knotwork_fab::Error::NeedsFullScene)
    ));
    assert!(matches!(knotwork_fab::solid_mesh(&s, &Default::default()), Err(knotwork_fab::Error::NeedsFullScene)));
    assert!(knotwork_fab::validate_print(&s, &Style::default(), &Default::default()).has_errors());
    for (purpose, id) in
        [(Purpose::Print, "print"), (Purpose::TransferSheet, "transfer"), (Purpose::Laser, "lightburn")]
    {
        let profile = knotwork_fab::shipped_profile(id).unwrap();
        let settings = knotwork_fab::ExportSettings { force: true, ..Default::default() };
        assert!(knotwork_fab::validate(&s, purpose, profile, None, &settings).has_errors());
        assert!(matches!(
            knotwork_fab::export(&s, purpose, profile, None, &settings),
            Err(knotwork_fab::Error::NeedsFullScene)
        ));
    }
    assert!(matches!(knotwork_fab::cnc_layers(&s, &Default::default()), Err(knotwork_fab::Error::NeedsFullScene)));
    assert!(matches!(
        knotwork_fab::laser_svg(&s, knotwork_fab::shipped_profile("lightburn").unwrap(), &SvgOptions::default()),
        Err(knotwork_fab::Error::NeedsFullScene)
    ));
}

#[test]
fn view_and_style_transitions_rederive_the_required_detail() {
    let mut doc = doc();
    let mut der = Derived::default();
    for view in
        [ViewChoice::Finished, ViewChoice::XRay, ViewChoice::Construction, ViewChoice::Skeleton, ViewChoice::Finished]
    {
        der.derive_sync(&doc, view);
        assert_eq!(der.scene_for, scene_key(&doc, view));
        let s = der.scene.as_ref().unwrap();
        assert_eq!(s.detail, if view.kind.forces_true() { ScreenDetail::Full } else { ScreenDetail::Painted });
        if view.kind.forces_true() {
            assert_eq!(s.mode, GeometryMode::True);
            assert!(s.items.iter().any(|i| i.role == Role::RibbonBody));
        }
    }
    doc.document.style.effects.depth = Some(Default::default());
    doc.style_rev += 1;
    der.derive_sync(&doc, ViewChoice::Finished);
    assert_eq!(der.scene.as_ref().unwrap().detail, ScreenDetail::Full);
}

#[test]
fn detail_identity_rejects_stale_jobs_and_extended_inputs_use_full() {
    use knotwork_studio::core::derive::DeriveJob;
    let mut doc = doc();
    let mut der = Derived::default();
    der.derive_sync(&doc, ViewChoice::Finished);
    let previous = der.scene.clone();
    let mut job = DeriveJob::new(&doc, &der, ViewChoice::Finished);
    while !job.is_done() {
        job.step(17);
    }
    assert!(!der.accept_scene(job, &doc, ViewChoice::XRay));
    assert_eq!(der.scene, previous);
    let mut styles = Vec::new();
    styles.push(Style { background: None, ..Default::default() });
    let mut s = Style::default();
    s.effects.region_pattern = Some(Default::default());
    styles.push(s);
    let mut s = Style::default();
    if let knotwork_geom::StrokeStyle::Ribbon { outline: Some(ref mut k) } = s.stroke {
        k.colour = knotwork_geom::Paint::Colour(knotwork_geom::Rgba(0, 0, 0, 128));
    }
    styles.push(s);
    styles.push(Style {
        colouring: knotwork_geom::Colouring::Single(knotwork_geom::Rgba(1, 2, 3, 128)),
        ..Default::default()
    });
    for style in styles {
        doc.document.style = style;
        doc.style_rev += 1;
        assert_eq!(scene_key(&doc, ViewChoice::Finished).3, ScreenDetail::Full);
        der.derive_sync(&doc, ViewChoice::Finished);
        assert_eq!(der.scene.as_ref().unwrap().detail, ScreenDetail::Full);
        assert!(der.error.is_none());
    }
}
