//! Regenerate the landing page's 80 mm tutorial PDF with this build's creator metadata.
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::{
    export::{SizeChoice, sized_document},
    print::{PrintOptions, build_pdf},
};

fn main() {
    let mut design = Design::grid(GridSource::new(4, 4));
    design.set_break(Pivot::new(5, 4), Break::Horizontal).unwrap();
    let doc = Document::new(design, Style::default());
    let doc = sized_document(&doc, SizeChoice::Artwork(80.0)).unwrap();
    let pdf = build_pdf(&doc, &PrintOptions::default(), None, false).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::write(root.join("site/first-knot.pdf"), pdf.bytes).unwrap();
}
