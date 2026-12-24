//! Installed Zoomorph replacement invalidates the Screen/Print preview caches.
use std::rc::Rc;

use knotwork_core::{BorderPath, BorderSource, Design, GridSource, TerminationKind};
use knotwork_format::{
    Document,
    pack::{Integrity, PackGlyph},
};
use knotwork_geom::{GlyphLibrary, Style};
use knotwork_studio::core::{
    export::{ExportOptions, ScreenPreviewCache},
    packs,
    print::{PrintOptions, PrintPreviewCache, SheetKind},
};

fn glyph_pack(shape: &str) -> packs::PackSet {
    let mut glyph = GlyphLibrary::builtin().get(shape).unwrap().clone();
    glyph.id = "acme.preview.head".into();
    let mut pack = (*packs::default_pack()).clone();
    pack.manifest.id = "acme.preview-test".into();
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
fn glyph_replacement_rebuilds_both_output_purposes_without_document_edits() {
    struct Restore(packs::PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    let end = Some(TerminationKind::Zoomorph { glyph: "acme.preview.head".into() });
    let doc = Document::new(
        Design::border(BorderSource {
            terminations: (end.clone(), end),
            ..BorderSource::new(BorderPath::Straight { length_units: 12.0 }, GridSource::new(3, 2))
        }),
        Style::default(),
    );
    let mut screen = ScreenPreviewCache::default();
    let mut print = PrintPreviewCache::default();
    let options = PrintOptions { sheet: SheetKind::Transfer, ..Default::default() };
    let ready = || std::future::ready(true);
    packs::install_glyphs(&glyph_pack("knot.heads.hound"));
    let old_screen = pollster::block_on(screen.prepare(&doc, &ExportOptions::default(), None, ready)).unwrap().unwrap();
    let old_print = pollster::block_on(print.prepare(&doc, &options, None, ready)).unwrap().unwrap();
    packs::install_glyphs(&glyph_pack("knot.heads.bird"));
    let next_screen =
        pollster::block_on(screen.prepare(&doc, &ExportOptions::default(), None, ready)).unwrap().unwrap();
    let next_print = pollster::block_on(print.prepare(&doc, &options, None, ready)).unwrap().unwrap();
    assert_ne!(old_screen.data_uri, next_screen.data_uri);
    assert_ne!(old_print.prep.content, next_print.prep.content);
    assert_eq!(next_print.prep, knotwork_studio::core::print::prepare(&doc, &options, None).unwrap());
}
