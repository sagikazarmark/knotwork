//! Paired native complete layout + all editor lists; independent Full projection oracle.
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{LayoutOptions, Purpose, Role, ScreenDetail, Style, layout};
use knotwork_studio::core::derive::{DeriveJob, Derived, Phase, ViewChoice, build_lists, pin_bounds};
use knotwork_studio::core::doc::DocState;
use std::time::Instant;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let cols: u32 = args.get(1).map_or(199, |x| x.parse().unwrap());
    let rows: u32 = args.get(2).map_or(200, |x| x.parse().unwrap());
    let reps: usize = args.get(3).map_or(9, |x| x.parse().unwrap());
    let mut grid = GridSource::new(cols, rows);
    let mut times = [Vec::new(), Vec::new()];
    let app = args.get(4).is_some_and(|s| s == "app");
    let cycle = args.get(5).is_some_and(|s| s == "cycle");
    let mut derived = [Derived::default(), Derived::default()];
    for edit in 0..=reps {
        if edit > 0 {
            if cycle {
                grid.breaks.insert(Pivot::new(2, 1), [Break::None, Break::Horizontal, Break::Vertical][edit % 3]);
            } else {
                grid.breaks.insert(Pivot::new(4 + 2 * edit as i32, 3), Break::Horizontal);
            }
        }
        let d = Design::grid(grid.clone());
        let k = d.weave().unwrap();
        let style = Style::default();
        if app {
            let mut doc = DocState::new(knotwork_format::Document::new(d.clone(), style.clone()));
            doc.design_rev = edit as u64 + 1;
            let run = |der: &mut Derived, full: bool| {
                let start = Instant::now();
                let mut job = DeriveJob::new(&doc, der, ViewChoice::Finished);
                if full {
                    job.detail = ScreenDetail::Full;
                }
                while !job.is_done() {
                    job.step(usize::MAX);
                }
                // Benchmark the exact same acceptance/list path. Re-label only
                // the request after Full computation; the Scene stays Full.
                // Production rejects a Full job for an edge-free request.
                if full {
                    job.detail = ScreenDetail::Painted;
                }
                assert!(matches!(job.phase, Phase::Done { .. }));
                der.accept(job, &doc, ViewChoice::Finished);
                assert!(der.lists.as_ref().unwrap().complete);
                start.elapsed().as_secs_f64() * 1000.0
            };
            let mut ms = [0.0; 2];
            for i in if edit % 2 == 0 { [0, 1] } else { [1, 0] } {
                ms[i] = run(&mut derived[i], i == 0);
            }
            let mut projected = (**derived[0].scene.as_ref().unwrap()).clone();
            projected.items.retain(|i| i.role != Role::RibbonEdge);
            projected.detail = ScreenDetail::Painted;
            assert_eq!(projected, **derived[1].scene.as_ref().unwrap());
            assert_eq!(derived[0].lists, derived[1].lists);
            println!("app {edit}: full={:.3} reduced={:.3}", ms[0], ms[1]);
            if edit > 0 {
                for i in 0..2 {
                    times[i].push(ms[i]);
                }
            }
            for der in &derived {
                der.trash.borrow_mut().collect(usize::MAX);
            }
            continue;
        }
        let run = |detail| {
            let start = Instant::now();
            let mut s =
                layout(&k, &d, &style, Purpose::Screen, &LayoutOptions { detail, ..Default::default() }).unwrap();
            pin_bounds(&mut s);
            let layout_ms = start.elapsed().as_secs_f64() * 1000.0;
            let lists = build_lists(&s, &style, ViewChoice::Finished).unwrap();
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            (s, lists, ms, layout_ms)
        };
        let (mut full, reduced) = if edit % 2 == 0 {
            let f = run(ScreenDetail::Full);
            (f, run(ScreenDetail::Painted))
        } else {
            let r = run(ScreenDetail::Painted);
            (run(ScreenDetail::Full), r)
        };
        let bytes = |s: &knotwork_geom::Scene| {
            s.items.capacity() * std::mem::size_of::<knotwork_geom::SceneItem>()
                + s.items.iter().map(|i| std::mem::size_of_val(i.path.elements())).sum::<usize>()
        };
        println!(
            "{edit}: full={:.3} reduced={:.3} layout={:.3}/{:.3} items={}/{} item_bytes={}/{} display={}",
            full.2,
            reduced.2,
            full.3,
            reduced.3,
            full.0.items.len(),
            reduced.0.items.len(),
            bytes(&full.0),
            bytes(&reduced.0),
            reduced.1.main.list.len()
        );
        full.0.items.retain(|i| i.role != Role::RibbonEdge);
        full.0.detail = ScreenDetail::Painted;
        assert_eq!(full.0, reduced.0);
        assert_eq!(full.1, reduced.1);
        if edit > 0 {
            times[0].push(full.2);
            times[1].push(reduced.2);
        }
    }
    for t in &mut times {
        t.sort_by(f64::total_cmp);
    }
    println!("{cols}x{rows} full/reduced medians {:.3}/{:.3}", times[0][reps / 2], times[1][reps / 2]);
}
