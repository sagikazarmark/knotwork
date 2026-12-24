//! Fabrication shares Scene preparation and invalidates all retained work when
//! an installed Zoomorph changes without changing the Document.
use std::rc::Rc;

use knotwork_core::{BorderPath, BorderSource, Break, Design, GridSource, Pivot, TerminationKind};
use knotwork_format::{
    Document,
    pack::{Integrity, PackGlyph},
};
use knotwork_geom::{Colouring, FillPattern, GeometryMode, GlyphLibrary, Rgba, Role, Scene, Style};
use knotwork_studio::core::{
    fab_export::{FabRun, FabState, PurposeChoice},
    packs,
};
use knotwork_studio::ui::fab_export::ForceApproval;

fn paths(scene: &Scene, role: Role) -> Vec<String> {
    scene.items.iter().filter(|i| i.role == role).map(|i| i.path.to_svg()).collect()
}

fn glyph_pack(shape: &str) -> packs::PackSet {
    let mut glyph = GlyphLibrary::builtin().get(shape).unwrap().clone();
    glyph.id = "acme.heads.test".into();
    let mut pack = (*packs::default_pack()).clone();
    pack.manifest.id = "acme.output-test".into();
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
fn replaced_glyph_rejects_cached_scene_cooperative_job_result_and_force_approval() {
    struct Restore(packs::PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    packs::install_glyphs(&glyph_pack("knot.heads.hound"));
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
    let knot = doc.design.weave().unwrap();
    let mut state = FabState::default();
    state.set_purpose(PurposeChoice::Plotter);
    state.plotter.mode = knotwork_fab::PlotterMode::Draw;
    let revs = (1, 1);
    let old = FabRun::new(&knot, &doc, &state, revs, None).finish().unwrap();
    let approval = ForceApproval::new(state.clone(), revs);
    let stale = FabRun::new(&knot, &doc, &state, revs, None);
    assert!(old.is_current(&state, revs));
    assert!(approval.matches(&state, revs));
    let old_paths = paths(&old.scene, Role::Glyph);
    assert!(!old_paths.is_empty());
    packs::install_glyphs(&glyph_pack("knot.heads.bird"));
    assert!(!old.is_current(&state, revs));
    assert!(!approval.matches(&state, revs));
    assert!(stale.finish().is_err());
    let next = FabRun::new(&knot, &doc, &state, revs, Some((old.scene.clone(), old.key)));
    assert_eq!(next.phase(), 0, "old glyph Scene must be laid out again");
    let next = next.finish().unwrap();
    assert!(next.is_current(&state, revs));
    assert_ne!(paths(&next.scene, Role::Glyph), old_paths);
    assert!(next.preview.is_ok());
    let cached = FabRun::new(&knot, &doc, &state, revs, Some((next.scene.clone(), next.key)));
    assert_eq!(cached.phase(), 1, "unchanged glyphs still reuse the Scene");
}

#[test]
fn fabrication_preparation_keeps_regions_and_translucent_strand_overrides() {
    let mut state = FabState::default();
    state.set_purpose(PurposeChoice::Plotter);
    state.plotter.mode = knotwork_fab::PlotterMode::Draw;
    for pattern in [false, true] {
        let mut doc = Document::new(Design::grid(GridSource::new(4, 4)), Style::default());
        if pattern {
            doc.style.effects.region_pattern = Some(FillPattern::default());
        } else {
            doc.style.colouring = Colouring::Region { a: Rgba::WHITE, b: Rgba::BLACK, strands: Rgba::BLACK };
        }
        let knot = doc.design.weave().unwrap();
        let result = FabRun::new(&knot, &doc, &state, (1, 1), None).finish().unwrap();
        assert!(!paths(&result.scene, Role::RegionFill).is_empty());
    }
    let mut doc = Document::new(Design::grid(GridSource::new(4, 4)), Style::default());
    doc.style.colouring = Colouring::PerStrand { overrides: Default::default() };
    let knot = doc.design.weave().unwrap();
    let fingerprint = knot.strands()[0].fingerprint;
    doc.design.strand_overrides.entry(fingerprint).or_default().colour = Some([12, 34, 56, 128]);
    let result = FabRun::new(&knot, &doc, &state, (1, 1), None).finish().unwrap();
    assert_eq!(result.scene.mode, GeometryMode::True);
}

#[test]
fn glyph_replacement_clears_stencil_edits_from_controls_settings_and_document() {
    use dioxus::prelude::*;
    use knotwork_studio::core::{fab_export::stencil_edit_identity, state::Session};
    use knotwork_studio::ui::export::use_output;

    fn root() -> Element {
        let mut out = use_output();
        use_hook(move || {
            struct Restore(packs::PackSet);
            impl Drop for Restore {
                fn drop(&mut self) {
                    packs::install_glyphs(&self.0);
                }
            }
            let _restore = Restore(packs::installed());
            packs::install_glyphs(&glyph_pack("knot.heads.hound"));
            let platform = knotwork_platform::Platform::memory();
            let mut session = Session::default();
            let revs = (session.doc.design_rev, session.doc.style_rev);
            out.sync_document(&platform, &mut session);
            {
                let mut state = out.fab.write();
                state.stencil.edits.push(knotwork_fab::StencilEdit::AddBridge {
                    from: [1.0, 2.0],
                    to: [3.0, 4.0],
                    width_mm: 1.5,
                });
                state.edits_for = Some(stencil_edit_identity(revs));
            }
            out.sync_document(&platform, &mut session);
            session.mark_saved_snapshot(session.document_snapshot());
            let snapshot = session.document_snapshot();
            assert_eq!(
                snapshot.fabrication.as_ref().unwrap().specs.get("cut_stencil").unwrap()["edits"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            assert!(!out.fab.peek().settings(&snapshot.style, revs, false).stencil.unwrap().edits.is_empty());
            packs::install_glyphs(&glyph_pack("knot.heads.bird"));
            assert_eq!(revs, (session.doc.design_rev, session.doc.style_rev));
            // Even before reactive synchronization, validation and export cannot
            // use Bridge coordinates from the old installed geometry.
            assert!(out.fab.peek().settings(&snapshot.style, revs, true).stencil.unwrap().edits.is_empty());
            assert!(out.fab.peek().effective(revs).stencil.edits.is_empty());
            out.sync_document(&platform, &mut session);
            assert!(session.is_dirty());
            assert!(out.fab.peek().stencil.edits.is_empty());
            assert_eq!(out.fab.peek().edits_for, None);
            let bytes = knotwork_studio::core::doc_io::to_bytes(&session.document_snapshot()).unwrap();
            let restored = knotwork_format::parse(&bytes).unwrap().document;
            assert_eq!(
                restored.fabrication.as_ref().unwrap().specs.get("cut_stencil").unwrap()["edits"],
                serde_json::json!([])
            );
            out.adopt_document(&platform, &restored, 2, (7, 8));
            assert!(out.fab.peek().stencil.edits.is_empty());
        });
        rsx! {}
    }
    VirtualDom::new(root).rebuild_in_place();
}
