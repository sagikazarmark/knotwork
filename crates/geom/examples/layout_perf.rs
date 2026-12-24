//! Layout and display-list timings on large Plaits: one-shot
//! `layout` / `display_list`, and the longest single `step` of the incremental
//! builders (each checked identical to the one-shot result), in Painted and
//! True mode.
//!
//! `cargo run --release -p knotwork-geom --example layout_perf [-- COLSxROWS [budget] [reps]]`
//! (default `200 2000 3`; `200x199` is a single Strand). `KNOTWORK_VIEW=construction|
//! overlay|xray|skeleton` picks the View (default Finished). For a sampling
//! profiler, `KNOTWORK_PERF_LOOP=secs` repeats one-shot `layout` (`KNOTWORK_PERF_MODE=true`:
//! True mode; `KNOTWORK_PERF_LIST=1`: plus `display_list`; `KNOTWORK_PERF_LIST_ONLY=1`:
//! only `display_list`) for that long.

use std::time::Instant;

use knotwork_core::{Design, GridSource};
use knotwork_geom::{GeometryMode, LayoutBuilder, LayoutOptions, Purpose, Style, layout};
use knotwork_render::{DisplayListBuilder, SvgOptions, View, display_list};

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dims = args.get(1).cloned().unwrap_or_else(|| "200".to_string());
    let free = dims.strip_prefix("free:").map(|v| v.parse::<u32>().expect("free:VERTICES"));
    let (n, m): (u32, u32) = match (free, dims.split_once('x')) {
        (Some(_), _) => (1, 1),
        (_, Some((a, b))) => (a.parse().unwrap(), b.parse().unwrap()),
        _ => (dims.parse().unwrap(), dims.parse().unwrap()),
    };
    let budget: usize = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(2000);
    let reps: usize = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(3);
    assert!(reps > 0 && budget > 0);
    let mut design = Design::grid(GridSource::new(n, m));
    if let Some(n) = free {
        design.source = knotwork_core::Source::Free(knotwork_core::FreeSource::polygon(n, 100.0));
    }
    let t = Instant::now();
    let knot = design.weave().unwrap();
    println!("{dims}: weave {:.1} ms, {} strands, {} crossings", ms(t), knot.strands().len(), knot.crossings().len());
    let style = Style::default();
    if let Some(secs) = std::env::var("KNOTWORK_PERF_LOOP").ok().and_then(|v| v.parse::<f64>().ok()) {
        let mode = std::env::var("KNOTWORK_PERF_MODE")
            .map_or(GeometryMode::Painted, |m| if m == "true" { GeometryMode::True } else { GeometryMode::Painted });
        let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
        if std::env::var("KNOTWORK_PERF_LIST_ONLY").is_ok() {
            let s = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
            let o = SvgOptions::default();
            let t = Instant::now();
            let mut k = 0;
            while t.elapsed().as_secs_f64() < secs {
                let _ = display_list(&s, &View::finished(), &style, &o).unwrap();
                k += 1;
            }
            println!("{k} lists");
            return;
        }
        let t = Instant::now();
        let mut k = 0;
        while t.elapsed().as_secs_f64() < secs {
            let s = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
            if std::env::var("KNOTWORK_PERF_LIST").is_ok() {
                let o = SvgOptions::default();
                let _ = display_list(&s, &View::finished(), &style, &o).unwrap();
            }
            k += 1;
        }
        println!("{k} layouts");
        return;
    }
    for mode in [GeometryMode::Painted, GeometryMode::True] {
        let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
        let mut one = f64::INFINITY;
        let mut scene = None;
        for _ in 0..reps {
            let t = Instant::now();
            let s = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
            one = one.min(ms(t));
            scene = Some(s);
        }
        let scene = scene.unwrap();
        // Stepped.
        let t = Instant::now();
        let mut b = LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
        let mut longest = ms(t);
        let mut longest_phase = "constructor";
        println!("  LayoutBuilder::new {longest:.2} ms");
        let mut steps = 1;
        let mut phases = std::collections::BTreeMap::<&str, f64>::new();
        let mut maxima = std::collections::BTreeMap::<&str, f64>::new();
        loop {
            let phase = b.phase_name();
            let t = Instant::now();
            let p = b.step(budget);
            let elapsed = ms(t);
            if elapsed > 10.0 {
                println!("    slow layout step {elapsed:.2} ms in {phase} -> {} at {p:?}", b.phase_name());
            }
            *phases.entry(phase).or_default() += elapsed;
            let max = maxima.entry(phase).or_default();
            *max = max.max(elapsed);
            if elapsed > longest {
                longest = elapsed;
                longest_phase = phase;
            }
            steps += 1;
            if p.is_finished() {
                break;
            }
        }
        let t = Instant::now();
        let inc = b.finish().unwrap();
        let fin = ms(t);
        if fin > longest {
            longest = fin;
            longest_phase = "finish";
        }
        assert!(inc == scene, "stepped layout differs");
        println!("  phase ms (step start): {phases:?}; longest: {longest_phase}");
        println!("  phase max ms (step start): {maxima:?}");
        drop(inc); // Do not retain two huge Scenes during DisplayList measurement.
        println!(
            "{mode:?}: layout one-shot {one:.1} ms; stepped (budget {budget}) {steps} steps, longest {longest:.2} ms, finish {fin:.2} ms; {} items",
            scene.items.len()
        );
        // Display list.
        let view = match std::env::var("KNOTWORK_VIEW").as_deref() {
            Ok("construction") => View::construction(),
            Ok("overlay") => {
                View::Construction { dots: false, breaks: true, bands: false, cell_lines: true, grey_k: 15 }
            }
            Ok("xray") => View::xray(),
            Ok("skeleton") => View::skeleton(knotwork_render::UnderGap::None),
            _ => View::finished(),
        };
        let o = SvgOptions::default();
        let mut one = f64::INFINITY;
        let mut list = None;
        for _ in 0..reps {
            let t = Instant::now();
            let l = display_list(&scene, &view, &style, &o).unwrap();
            one = one.min(ms(t));
            list = Some(l);
        }
        let list = list.unwrap();
        println!(
            "  output: {} Scene path elements, {} DisplayList path bytes",
            scene.items.iter().map(|i| i.path.elements().len()).sum::<usize>(),
            list.items.iter().map(|i| i.d.len()).sum::<usize>()
        );
        let t = Instant::now();
        let mut b = DisplayListBuilder::new(&scene, &view, &style, &o).unwrap();
        let mut longest = ms(t);
        println!("  DisplayListBuilder::new {longest:.2} ms");
        let mut steps = 1;
        loop {
            let t = Instant::now();
            let p = b.step(budget);
            if ms(t) > 10.0 {
                println!("    slow display-list step {:.2} ms at {p:?}", ms(t));
            }
            longest = longest.max(ms(t));
            steps += 1;
            if p.is_finished() {
                break;
            }
        }
        let t = Instant::now();
        let inc = b.finish().unwrap();
        let fin = ms(t);
        longest = longest.max(fin);
        assert!(inc == list, "stepped display list differs");
        println!(
            "{mode:?}: display_list one-shot {one:.1} ms; stepped {steps} steps, longest {longest:.2} ms, finish {fin:.2} ms; {} items",
            list.items.len()
        );
    }
}
