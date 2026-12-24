//! Writes the bundled Templates (`apps/studio/templates/*.knot`, CC0) from
//! `knotwork_studio::core::templates::build`, and prints each one's Strand count.
//!
//! ```text
//! cargo run -p knotwork-studio --example gen_templates
//! ```

use std::path::Path;

use knotwork_format::{Layout, write};
use knotwork_studio::core::templates::{TEMPLATES, build};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    std::fs::create_dir_all(&dir).expect("templates dir");
    for t in TEMPLATES {
        let doc = build(t.id).expect("every Template has a builder");
        let strands = doc.design.weave().map(|k| k.strands().len()).unwrap_or(0);
        let bytes = write(&doc, Layout::Pretty).expect("serialise");
        std::fs::write(dir.join(format!("{}.knot", t.id)), bytes).expect("write");
        println!("{:<12} {:?} strands={strands} (declared {})", t.id, t.kind, t.strands);
    }
}
