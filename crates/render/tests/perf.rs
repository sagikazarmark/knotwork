//! Performance budget: `display_list` on a 20×20 plait < 16 ms native.

mod common;

use std::time::{Duration, Instant};

use common::*;
use knotwork_geom::Style;
use knotwork_render::{View, display_list, write_svg};

#[test]
#[cfg_attr(debug_assertions, ignore = "timing is meaningful in release builds only")]
fn display_list_20x20_within_frame_budget() {
    let scene = painted(&plait(20, 20));
    let style = Style::default();
    let o = opts();
    let mut times: Vec<Duration> = (0..15)
        .map(|_| {
            let t = Instant::now();
            let list = display_list(&scene, &View::finished(), &style, &o).unwrap();
            let e = t.elapsed();
            std::hint::black_box(list);
            e
        })
        .collect();
    times.sort();
    let median = times[times.len() / 2];
    let list = display_list(&scene, &View::finished(), &style, &o).unwrap();
    let t = Instant::now();
    let svg = write_svg(&list, &o);
    let write = t.elapsed();
    eprintln!("20x20 display_list median {median:?} (min {:?}); write_svg {write:?}; {} B", times[0], svg.len());
    assert!(median < Duration::from_millis(16), "display_list took {median:?}");
}
