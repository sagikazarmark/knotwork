//! Canvas/Artifact contracts: compare actual Region/glyph paths and paint,
//! including the View's geometry requirement before rendering.
use std::rc::Rc;

use knotwork_core::{BorderPath, BorderSource, Break, Design, GridSource, Pivot, TerminationKind};
use knotwork_format::{
    Document,
    pack::{Integrity, PackGlyph},
};
use knotwork_geom::{Colouring, FillPattern, GeometryMode, GlyphLibrary, Layer, Rgba, Role, Scene, Style};
use knotwork_studio::core::{
    derive::{DeriveJob, Derived, Phase, ViewChoice},
    doc::DocState,
    export, packs, print,
};

fn doc() -> Document {
    Document::new(Design::grid(GridSource::new(4, 4)), Style::default())
}

fn paths(scene: &Scene, role: Role) -> Vec<String> {
    scene.items.iter().filter(|i| i.role == role).map(|i| i.path.to_svg()).collect()
}

#[test]
fn region_colours_and_patterns_survive_canvas_screen_and_print_preparation() {
    for pattern in [false, true] {
        let mut doc = doc();
        if pattern {
            doc.style.effects.region_pattern = Some(FillPattern::default());
        } else {
            doc.style.colouring =
                Colouring::Region { a: Rgba(225, 34, 51, 255), b: Rgba(34, 51, 225, 255), strands: Rgba::BLACK };
        }
        let mut canvas = Derived::default();
        canvas.derive_sync(&DocState::new(doc.clone()), ViewChoice::Finished);
        let canvas_regions = paths(canvas.scene.as_ref().unwrap(), Role::RegionFill);
        assert!(!canvas_regions.is_empty());
        let (_, screen) = export::screen_scene(&doc, &doc.style).unwrap();
        let (_, printed, _) = print::print_scene(&doc, &print::PrintOptions::default(), None).unwrap();
        assert_eq!(paths(&screen, Role::RegionFill), canvas_regions);
        assert_eq!(paths(&printed, Role::RegionFill), canvas_regions);
        let artifact =
            export::export(&doc, &export::ExportOptions { embed: false, ..Default::default() }, None).unwrap();
        let svg = artifact.svg().unwrap();
        if pattern {
            assert!(svg.contains("url(#pattern-region)"));
            assert!(svg.contains("<pattern"));
        } else {
            assert!(svg.contains("#E12233") || svg.contains("#e12233"));
            let prep = print::prepare(&doc, &print::PrintOptions::default(), None).unwrap();
            assert!(
                prep.content
                    .items
                    .iter()
                    .any(|i| i.layer == Layer::Regions && i.paint.fill == Some(Rgba(225, 34, 51, 255)))
            );
        }
        let png = export::export(
            &doc,
            &export::ExportOptions { format: export::ExportFormat::Png, dpi: 96.0, embed: false, ..Default::default() },
            None,
        )
        .unwrap();
        let list = knotwork_render::display_list(
            &screen,
            &knotwork_render::View::finished(),
            &doc.style,
            &export::svg_options(),
        )
        .unwrap();
        let image = knotwork_render::list_to_image(
            &list,
            &export::svg_options(),
            &knotwork_render::RasterOptions { dpi: 96.0, background: doc.style.background, ..Default::default() },
        )
        .unwrap();
        assert_eq!(png.bytes, knotwork_render::encode_png(&image).unwrap());
    }
}

#[test]
fn construction_and_xray_use_trimmed_true_ribbons_in_every_scene() {
    let doc = doc();
    for view in [ViewChoice::Construction, ViewChoice::XRay] {
        let mut canvas = Derived::default();
        canvas.derive_sync(&DocState::new(doc.clone()), view);
        let (_, screen) = export::screen_scene_for_view(&doc, &doc.style, view).unwrap();
        let (_, printed, _) =
            print::print_scene(&doc, &print::PrintOptions { view, ..Default::default() }, None).unwrap();
        assert_eq!(screen.mode, GeometryMode::True);
        assert_eq!(printed.mode, GeometryMode::True);
        let ribbons = paths(canvas.scene.as_ref().unwrap(), Role::RibbonBody);
        assert!(!ribbons.is_empty());
        assert_eq!(paths(&screen, Role::RibbonBody), ribbons);
        assert_eq!(paths(&printed, Role::RibbonBody), ribbons);
    }
}

#[test]
fn translucent_design_override_controls_layout_even_without_colour_slots() {
    let mut doc = doc();
    doc.style.colouring = Colouring::PerStrand { overrides: Default::default() };
    let fp = doc.design.weave().unwrap().strands()[0].fingerprint;
    doc.design.strand_overrides.entry(fp).or_default().colour = Some([12, 34, 56, 128]);
    let (_, printed, style) = print::print_scene(&doc, &print::PrintOptions::default(), None).unwrap();
    assert_eq!(printed.mode, GeometryMode::True);
    let Colouring::PerStrand { overrides } = style.colouring else { panic!("Per Strand") };
    assert_eq!(overrides[&fp.to_string()], Rgba(12, 34, 56, 128));
    let (_, screen) = export::screen_scene(&doc, &doc.style).unwrap();
    assert_eq!(screen.mode, GeometryMode::True);
}

fn glyph_pack(shape: &str) -> packs::PackSet {
    let mut glyph = GlyphLibrary::builtin().get(shape).unwrap().clone();
    glyph.id = "acme.heads.test".into();
    let mut pack = (*packs::default_pack()).clone();
    pack.manifest.id = "acme.test".into();
    pack.glyphs =
        vec![PackGlyph { file: "heads/test.json".into(), dto: knotwork_format::glyph::glyph_to_dto(&glyph), glyph }];
    packs::PackSet::bundled().with_user(packs::UserPack {
        pack: Rc::new(pack),
        zip: Rc::new(Vec::new()),
        enabled: true,
        integrity: Integrity::Unsealed { hash: String::new() },
    })
}

#[test]
fn same_id_glyph_replacement_invalidates_and_matches_canvas_screen_print() {
    struct Restore(packs::PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    let mut unit = GridSource::new(3, 2);
    unit.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    let end = Some(TerminationKind::Zoomorph { glyph: "acme.heads.test".into() });
    let doc = Document::new(
        Design::border(BorderSource {
            terminations: (end.clone(), end),
            ..BorderSource::new(BorderPath::Straight { length_units: 18.0 }, unit)
        }),
        Style::default(),
    );
    let mut previous = None;
    let state = DocState::new(doc.clone());
    let mut retained = Derived::default();
    for shape in ["knot.heads.hound", "knot.heads.bird"] {
        let set = glyph_pack(shape);
        let mut stale = DeriveJob::new(&state, &retained, ViewChoice::Finished);
        stale.phase = Phase::Failed("stale failure".into());
        let before = packs::glyph_revision();
        packs::install_glyphs(&set);
        assert!(packs::glyph_revision() > before);
        let generation = retained.generation;
        assert!(!retained.accept_scene(stale, &state, ViewChoice::Finished));
        assert_eq!(retained.generation, generation, "stale results do not publish");
        if retained.scene.is_some() {
            let old_glyph = retained.glyph_for;
            let mut failed = DeriveJob::new(&state, &retained, ViewChoice::Finished);
            failed.phase = Phase::Failed("layout failed".into());
            assert!(!retained.accept_scene(failed, &state, ViewChoice::Finished));
            assert_eq!(retained.glyph_for, old_glyph, "failed jobs cannot relabel the retained Scene");
            assert!(retained.is_current(&state, ViewChoice::Finished), "failed attempt is recorded");
        }
        retained.derive_sync(&state, ViewChoice::Finished);
        let revision = packs::glyph_revision();
        packs::install_glyphs(&set);
        assert_eq!(packs::glyph_revision(), revision);
        let mut canvas = Derived::default();
        canvas.derive_sync(&DocState::new(doc.clone()), ViewChoice::Finished);
        let (_, screen) = export::screen_scene(&doc, &doc.style).unwrap();
        let (_, printed, _) = print::print_scene(&doc, &print::PrintOptions::default(), None).unwrap();
        let glyphs = paths(&screen, Role::Glyph);
        assert!(!glyphs.is_empty());
        assert_eq!(paths(canvas.scene.as_ref().unwrap(), Role::Glyph), glyphs);
        assert_eq!(paths(&printed, Role::Glyph), glyphs);
        let artifact =
            export::export(&doc, &export::ExportOptions { embed: false, ..Default::default() }, None).unwrap();
        if let Some((old_paths, old_svg)) = previous {
            assert_ne!(glyphs, old_paths);
            assert_ne!(artifact.bytes, old_svg);
        }
        previous = Some((glyphs, artifact.bytes));
    }
    let before = packs::glyph_revision();
    packs::install_glyphs(&glyph_pack("knot.heads.bird").with_enabled("acme.test", false));
    assert!(packs::glyph_revision() > before);
    assert!(packs::glyphs().is_none());
}
