//! Native output baseline/reuse probe: CARGO_PROFILE_DEV_DEBUG=1 cargo run -p knotwork-studio --no-default-features --example output_perf
use knotwork_core::{Design, GridSource};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::{explain_text::counts_caption, export, print};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, mut work: impl FnMut()) {
    let start = Instant::now();
    for _ in 0..5 {
        work();
    }
    println!("{name}: {:.2} ms/op (5 samples)", start.elapsed().as_secs_f64() * 200.0);
}

fn main() {
    let doc = Document::new(Design::grid(GridSource::new(20, 20)), Style::default());
    let knot = doc.design.weave().unwrap();
    measure("20x20 caption", || {
        black_box(counts_caption(&doc.design, &knot));
    });
    let mut options = print::PrintOptions::default();
    measure("20x20 paper edit + preview", || {
        options.margin_mm += 0.1;
        let prep = print::prepare(&doc, &options, None).unwrap();
        black_box(print::page_svg(&prep, 0).map(|s| export::svg_data_uri(&s)));
    });
    let prep = print::prepare(&doc, &options, None).unwrap();
    measure("20x20 unchanged print render serialization", || {
        black_box(print::page_svg(&prep, 0).map(|s| export::svg_data_uri(&s)));
    });
    measure("20x20 Screen preview", || {
        let a = export::export(&doc, &export::ExportOptions { embed: false, ..Default::default() }, None).unwrap();
        black_box(a.svg().map(export::svg_data_uri));
    });
    let mut cache = print::PrintPreviewCache::default();
    let ready = || std::future::ready(true);
    let retained = pollster::block_on(cache.prepare(&doc, &options, None, ready)).unwrap().unwrap();
    measure("20x20 cached paper edit + preview", || {
        options.margin_mm += 0.1;
        black_box(pollster::block_on(cache.prepare(&doc, &options, None, ready)).unwrap().unwrap());
    });
    measure("20x20 unchanged cached print render", || {
        black_box(retained.clone());
        black_box(retained.data_uri.as_deref());
    });
    measure("20x20 stepped cold Print preview", || {
        let mut cache = print::PrintPreviewCache::default();
        black_box(pollster::block_on(cache.prepare(&doc, &options, None, ready)).unwrap().unwrap());
    });
    measure("20x20 stepped cold Screen preview", || {
        let mut cache = export::ScreenPreviewCache::default();
        black_box(
            pollster::block_on(cache.prepare(&doc, &export::ExportOptions::default(), None, ready)).unwrap().unwrap(),
        );
    });
}
