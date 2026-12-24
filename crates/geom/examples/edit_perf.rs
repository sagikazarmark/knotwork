//! Native repeated Break edits: release layout timings and optional diagnostics.
//! `cargo run --release -p knotwork-geom --example edit_perf -- 199 200 18`
//! Add `--features layout-profile` for offset/flatten costs (perturbs timings).
//! Append `paired` for fresh/reused equality and timings; `paired walk` edits
//! distinct interior Pivots instead of revisiting the three corner states.
//! `paired browser-walk` matches the browser's Horizontal Breaks at (6 + 2i, 3).
//! Append `painted` to select the editor's Painted ScreenDetail.
use std::time::Instant;

use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{LayoutBuilder, LayoutOptions, Purpose, Style, layout};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let cols: u32 = args.get(1).map_or(20, |v| v.parse().unwrap());
    let rows: u32 = args.get(2).map_or(cols, |v| v.parse().unwrap());
    let reps: usize = args.get(3).map_or(18, |v| v.parse().unwrap());
    assert!(cols >= 2 && rows >= 1 && reps > 0);
    let mut design = Design::grid(GridSource::new(cols, rows));
    let style = Style::default();
    let opts = LayoutOptions {
        detail: if args.iter().any(|s| s == "painted") {
            knotwork_geom::ScreenDetail::Painted
        } else {
            knotwork_geom::ScreenDetail::Full
        },
        ..LayoutOptions::default()
    };
    let mut times = Vec::new();
    let paired = args.get(4).is_some_and(|s| s == "paired");
    let walk = args.get(5).is_some_and(|s| s == "walk");
    let browser_walk = args.get(5).is_some_and(|s| s == "browser-walk");
    assert!(!browser_walk || (rows >= 2 && reps as u32 + 2 < cols));
    let mut reuse = None;
    let mut cached_times = Vec::new();
    for i in 0..=reps {
        let brk = if browser_walk && i > 0 {
            Break::Horizontal
        } else if walk && i > 0 {
            [Break::Horizontal, Break::Vertical][i % 2]
        } else {
            [Break::None, Break::Horizontal, Break::Vertical][i % 3]
        };
        let pivot = if browser_walk {
            Pivot::new(4 + 2 * i as i32, 3)
        } else if walk {
            Pivot::new(2 * (1 + i as u32 % (cols - 1)) as i32, 2 * (rows / 2) as i32 + 1)
        } else {
            Pivot::new(2, 1)
        };
        design.set_break(pivot, brk).unwrap();
        let knot = design.weave().unwrap();
        if paired {
            let fresh = || {
                let t = Instant::now();
                let scene = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
                (scene, t.elapsed().as_secs_f64() * 1000.0)
            };
            let cached = |reuse| {
                #[cfg(feature = "layout-profile")]
                knotwork_geom::profile::take();
                let t = Instant::now();
                let result = LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &opts)
                    .unwrap()
                    .with_reuse(reuse)
                    .finish_with_reuse()
                    .unwrap();
                let ms = t.elapsed().as_secs_f64() * 1000.0;
                #[cfg(feature = "layout-profile")]
                println!(
                    "  cached profile: {:?}; disposal_ms={:.3}",
                    knotwork_geom::profile::take(),
                    knotwork_geom::LayoutReuse::take_disposal_ms()
                );
                (result, ms)
            };
            let ((reference, fresh_ms), ((scene, next, stats), cached_ms)) = if i % 2 == 0 {
                let f = fresh();
                (f, cached(reuse.take()))
            } else {
                let c = cached(reuse.take());
                (fresh(), c)
            };
            assert_eq!(scene, reference);
            reuse = next;
            if i > 0 {
                times.push(fresh_ms);
                cached_times.push(cached_ms);
            }
            println!(
                "{i}: pivot={pivot:?} {brk:?} strands={} fresh={fresh_ms:.3} cached={cached_ms:.3} {stats:?}",
                knot.strands().len()
            );
            continue;
        }
        #[cfg(feature = "layout-profile")]
        knotwork_geom::profile::take();
        let t = Instant::now();
        let scene = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if i > 0 {
            times.push(ms);
        }
        println!("{i}: {brk:?} strands={} items={} layout={ms:.3}ms", knot.strands().len(), scene.items.len());
        #[cfg(feature = "layout-profile")]
        println!("  {:?}", knotwork_geom::profile::take());
    }
    times.sort_by(f64::total_cmp);
    println!(
        "{cols}x{rows}: median={:.3}ms min={:.3}ms max={:.3}ms",
        times[times.len() / 2],
        times[0],
        times[times.len() - 1]
    );
    if paired {
        cached_times.sort_by(f64::total_cmp);
        println!(
            "cached median={:.3}ms min={:.3}ms max={:.3}ms",
            cached_times[cached_times.len() / 2],
            cached_times[0],
            cached_times[cached_times.len() - 1]
        );
    }
}
