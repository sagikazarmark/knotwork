//! Derivation timings: a Break toggle on an N×N Plait → new Knot,
//! Scene and DisplayList, with stage timings, fast/slow path and LOD numbers.
//!
//! The slow-path section runs `run_slow` (what the app's task runs) and reports
//! the longest synchronous slice between two yields.
//!
//! `cargo run --release -p knotwork-studio --example studio_perf`
//! `--large --renderer` limits the run to 200×200 and one-Strand 199×200,
//! with shared-index setup and per-work-unit renderer traces (native only).
//! `--renderer-only` derives each Scene once, then samples all three lists
//! three times, including full completion, index slices and SVG byte hashes.
//! `--scheduler` cycles one Break three times after opening each large Grid;
//! reports stage work, host pauses and potential signal notifications.
//! `--renderer-reuse` pairs uncached/cached complete Finished lists including
//! index construction; `--derive-render-reuse` pairs the full synchronous app
//! chain. Both include cold opening and three edits, checking exact parity.
//! Add `--distinct` to `--renderer-reuse` for six additional distinct Breaks.

use std::cell::RefCell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

use knotwork_core::{Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::derive::{
    DeriveJob, Derived, DerivedCell, FAST_PATH_PIVOTS, SLICE_MS, Stage, TRASH_SLICE_MS, ViewChoice, pivot_count,
    run_slow,
};
use knotwork_studio::core::doc::DocState;
use knotwork_studio::core::grid_tool::cycle;
use knotwork_studio::core::state::{Action, KeyName, Session};
use web_time::Instant;

fn main() {
    if std::env::args().any(|a| a == "--derive-render-reuse") {
        for (cols, rows) in [(20, 20), (200, 200), (199, 200)] {
            let mut s = Session::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
            let mut cold = Derived::default();
            cold.render_reuse = knotwork_render::RenderReuse::disabled();
            let mut warm = Derived::default();
            let mut times = [Vec::new(), Vec::new()];
            for edit in 0..4 {
                if edit > 0 {
                    s.editor.cursor.pivot = Pivot::new((cols / 2 * 2) as i32, (rows / 2 * 2 - 1) as i32);
                    s.key(KeyName::Enter, Default::default(), None, 0.0);
                }
                let run = |d: &mut Derived| {
                    let t = Instant::now();
                    d.derive_sync(&s.doc, ViewChoice::Finished);
                    t.elapsed().as_secs_f64() * 1e3
                };
                let (c, w) = if edit % 2 == 0 {
                    let c = run(&mut cold);
                    (c, run(&mut warm))
                } else {
                    let w = run(&mut warm);
                    (run(&mut cold), w)
                };
                assert_eq!(cold.scene, warm.scene);
                assert_eq!(cold.lists, warm.lists);
                println!(
                    "{cols}×{rows} full edit {edit}: uncached {c:.2} (list {:.2}), reuse {w:.2} (list {:.2}); {:?}",
                    cold.timings.list,
                    warm.timings.list,
                    warm.render_reuse.stats()
                );
                if edit > 0 {
                    times[0].push(c);
                    times[1].push(w);
                }
                while !cold.trash.borrow_mut().collect(usize::MAX) {}
                while !warm.trash.borrow_mut().collect(usize::MAX) {}
            }
            for t in &mut times {
                t.sort_by(f64::total_cmp);
            }
            println!("{cols}×{rows} full edit median: uncached {:.2}, reuse {:.2} ms", times[0][1], times[1][1]);
        }
        return;
    }
    if std::env::args().any(|a| a == "--renderer-reuse") {
        use knotwork_render::{DisplayListBuilder, RenderReuse, View};
        for (cols, rows) in [(20, 20), (200, 200), (199, 200)] {
            let mut s = Session::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
            let mut d = Derived::default();
            let reuse = RenderReuse::default();
            let view = View::finished();
            let opts = knotwork_studio::core::derive::list_options();
            let mut cold_times = Vec::new();
            let mut warm_times = Vec::new();
            let edits = if std::env::args().any(|a| a == "--distinct") { 10 } else { 4 };
            for edit in 0..edits {
                if edit > 0 {
                    let shift = if edit > 3 { 2 * (edit - 3) } else { 0 };
                    s.editor.cursor.pivot =
                        Pivot::new(((cols / 2 * 2 + shift) % (2 * cols - 2)) as i32, (rows / 2 * 2 - 1) as i32);
                    s.key(KeyName::Enter, Default::default(), None, 0.0);
                }
                let mut job = DeriveJob::new(&s.doc, &d, ViewChoice::Finished);
                while !job.is_done() {
                    job.step(usize::MAX);
                }
                assert!(d.accept_scene(job, &s.doc, ViewChoice::Finished));
                let (scene, style) = d.list_inputs(&s.doc).unwrap();
                let before = reuse.stats();
                let build = |cached: bool| {
                    let start = Instant::now();
                    let mut b = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap();
                    if cached {
                        b = b.with_reuse(reuse.clone());
                    }
                    let mut longest = 0.0f64;
                    loop {
                        let t = Instant::now();
                        let done = b.step(1500).is_finished();
                        longest = longest.max(t.elapsed().as_secs_f64() * 1e3);
                        if done {
                            break;
                        }
                    }
                    let list = b.finish().unwrap();
                    (list, start.elapsed().as_secs_f64() * 1e3, longest)
                };
                let (cold, warm) = if edit % 2 == 0 {
                    let cold = build(false);
                    (cold, build(true))
                } else {
                    let warm = build(true);
                    (build(false), warm)
                };
                assert_eq!(cold.0, warm.0, "{cols}×{rows} edit {edit}");
                assert_eq!(knotwork_render::write_svg(&cold.0, &opts), knotwork_render::write_svg(&warm.0, &opts));
                let after = reuse.stats();
                println!(
                    "{cols}×{rows} edit {edit}: uncached {:.2} ms (max {:.2}), reuse {:.2} ms (max {:.2}); hits {}, misses {}, retained {} ({:.2} MiB)",
                    cold.1,
                    cold.2,
                    warm.1,
                    warm.2,
                    after.hits - before.hits,
                    after.misses - before.misses,
                    after.entries,
                    after.retained_bytes as f64 / 1048576.0
                );
                if edit > 0 {
                    cold_times.push(cold.1);
                    warm_times.push(warm.1);
                }
                d.trash.borrow_mut().collect(usize::MAX);
            }
            cold_times.sort_by(f64::total_cmp);
            warm_times.sort_by(f64::total_cmp);
            let mid = cold_times.len() / 2;
            println!("{cols}×{rows} edit median: uncached {:.2}, reuse {:.2} ms", cold_times[mid], warm_times[mid]);
        }
        return;
    }
    if std::env::args().any(|a| a == "--trash-batches") {
        let doc = DocState::new(Document::new(Design::grid(GridSource::new(200, 200)), Style::default()));
        let small = DocState::new(Document::new(Design::grid(GridSource::new(2, 3)), Style::default()));
        let mut original = Derived::default();
        original.derive_sync(&doc, ViewChoice::Finished);
        for budget in [10_000, 1000, 10_000, 1000] {
            let mut lists = original.lists.as_deref().unwrap().clone();
            if let Some((overlay, _)) = &mut lists.overlay {
                *overlay = std::rc::Rc::new((**overlay).clone());
            }
            let mut d = Derived::default();
            d.scene = original.scene.as_deref().cloned().map(std::rc::Rc::new);
            d.lists = Some(std::rc::Rc::new(lists));
            d.derive_sync(&small, ViewChoice::Finished);
            let mut trash = d.trash.borrow_mut();
            let mut calls = 0;
            while !trash.collect(budget) {
                calls += 1;
                assert!(calls < 10000);
            }
            println!("disposal budget {budget}: {}", trash.diagnostics().json());
        }
        return;
    }
    if std::env::args().any(|a| a == "--scheduler") {
        for (cols, rows) in [(200, 200), (199, 200)] {
            let mut s = Session::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
            let d = RefCell::new(Derived::default());
            slow(&d, &s.doc, ViewChoice::Finished, false, true);
            s.editor.cursor.pivot = Pivot::new(100, 99);
            for edit in 0..3 {
                s.key(KeyName::Enter, Default::default(), None, 0.0);
                let r = slow(&d, &s.doc, ViewChoice::Finished, false, true);
                let t = d.borrow().timings;
                assert!(d.borrow().lists.as_ref().unwrap().complete);
                println!(
                    "{cols}×{rows} edit {edit}: full {:.2} ms, polls {} ({} Trash), max {:.2} ms ({}); writes idle/weave/layout/list {:?}; unchanged {}",
                    r.total, r.slices, r.trash_slices, r.longest, r.longest_at, r.writes, r.unchanged
                );
                println!(
                    "  compute Scaffold {:.2}, weave {:.2}, layout {:.2}, list {:.2}; max step {:?}",
                    t.scaffold, t.weave, t.layout, t.list, t.longest_step
                );
                println!("  {}", t.diagnostic_json());
            }
        }
        return;
    }
    if std::env::args().any(|a| a == "--renderer-only") {
        for (cols, rows) in [(200, 200), (199, 200)] {
            let doc = DocState::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
            let mut d = Derived::default();
            let mut job = DeriveJob::new(&doc, &d, ViewChoice::Finished);
            while !job.is_done() {
                job.step(usize::MAX);
            }
            assert!(d.accept_scene(job, &doc, ViewChoice::Finished));
            let (scene, style) = d.list_inputs(&doc).unwrap();
            println!("{cols}×{rows}");
            for _ in 0..3 {
                trace_renderer(&scene, &style);
            }
        }
        return;
    }
    if std::env::args().any(|a| a == "--large") {
        for (cols, rows) in [(200, 200), (199, 200)] {
            let doc = DocState::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
            let derived = RefCell::new(Derived::default());
            let r = slow(&derived, &doc, ViewChoice::Finished, false, true);
            let d = derived.borrow();
            let t = d.timings;
            println!(
                "{cols}×{rows}: visible {:.1} ms; total {:.1} ms; longest {:.1} ms ({}); scaffold {:.1}, weave {:.1}, layout {:.1}, lists {:.1}",
                r.drawn, r.total, r.longest, r.longest_at, t.scaffold, t.weave, t.layout, t.list
            );
            println!(
                "  layout prepare {:.2} ms; longest Scaffold/Knot/layout step {:?} ms",
                t.layout_prepare, t.longest_step
            );
            if std::env::args().any(|a| a == "--renderer") {
                trace_renderer(d.scene.as_ref().unwrap(), &doc.document.style);
            }
        }
        return;
    }
    if std::env::args().any(|a| a == "--checkpoint") {
        for (cols, rows) in [(200, 200), (199, 200)] {
            let doc = DocState::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
            for early in [false, true] {
                let derived = RefCell::new(Derived::default());
                let r = slow(&derived, &doc, ViewChoice::Finished, false, early);
                println!(
                    "{cols}×{rows} checkpoint={early}: visible {:.1} ms; total {:.1} ms; longest {:.1} ms ({})",
                    r.drawn, r.total, r.longest, r.longest_at
                );
            }
        }
        return;
    }
    if std::env::args().any(|a| a == "--presets") {
        use knotwork_studio::core::{fab_presets::EffectivePresets, packs};
        let set = packs::installed();
        let time = |name: &str, mut f: Box<dyn FnMut()>| {
            let start = Instant::now();
            for _ in 0..10_000 {
                f();
            }
            println!("{name}: {:.3} µs/lookup", start.elapsed().as_secs_f64() * 100.0);
        };
        time(
            "resolve collection",
            Box::new(|| {
                std::hint::black_box(EffectivePresets::resolve(&set, &[]).unwrap());
            }),
        );
        time(
            "shared installed collection",
            Box::new(|| {
                std::hint::black_box(EffectivePresets::installed_shared(&[]).unwrap());
            }),
        );
        return;
    }
    println!(
        "{:>8} {:>7} {:>6} {:>9} {:>9} {:>9} {:>9} {:>9} {:>8} {:>9}",
        "grid", "pivots", "path", "scaffold", "weave", "layout", "list", "total", "items", "toggle"
    );
    for n in [5u32, 20, 30, 60, 100, 200] {
        let mut s = Session::new(Document::new(Design::grid(GridSource::new(n, n)), Style::default()));
        let mut d = Derived::default();
        d.derive_sync(&s.doc, ViewChoice::Finished);
        // Toggle a central Pivot through the keyboard path (same command as a tap).
        let c = n as i32;
        s.editor.cursor.pivot = if c % 2 == 0 { Pivot::new(c, c - 1) } else { Pivot::new(c - 1, c) };
        let runs = if n <= 30 {
            10
        } else if n <= 100 {
            3
        } else {
            1
        };
        let mut best = f64::INFINITY;
        let mut t = Default::default();
        for _ in 0..runs {
            let t0 = Instant::now();
            s.key(KeyName::Enter, Default::default(), None, 0.0);
            d.derive_sync(&s.doc, ViewChoice::Finished);
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            d.trash.borrow_mut().collect(usize::MAX);
            if ms < best {
                best = ms;
                t = d.timings;
            }
            s.act(Action::Undo, None, 0.0);
            d.derive_sync(&s.doc, ViewChoice::Finished);
            d.trash.borrow_mut().collect(usize::MAX);
        }
        let pivots = pivot_count(&s.doc);
        let items = d.lists.as_ref().map_or(0, |l| l.main.list.len());
        let path = if pivots <= FAST_PATH_PIVOTS { "fast" } else { "slow" };
        println!(
            "{:>8} {:>7} {:>6} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>8} {:>9.2}",
            format!("{n}×{n}"),
            pivots,
            path,
            t.scaffold,
            t.weave,
            t.layout,
            t.list,
            t.total(),
            items,
            best
        );
    }
    // The slow path exactly as the app runs it (`run_slow`), timing every
    // synchronous slice between two yields (no main-thread task > 100 ms).
    for (n, m) in [(60u32, 60u32), (200, 200), (199, 200)] {
        for (mode, style) in [("Painted", Style::default()), ("True", Style { background: None, ..Style::default() })] {
            let mut s = Session::new(Document::new(Design::grid(GridSource::new(n, m)), style));
            let d = RefCell::new(Derived::default());
            // Open: the whole chain.
            let open = slow(&d, &s.doc, ViewChoice::Finished, false, false);
            let items = d.borrow().lists.as_ref().map_or(0, |l| l.main.list.len());
            // Toggle a central Pivot: Scaffold → Knot → Scene → lists.
            let c = n as i32;
            s.editor.cursor.pivot = if c % 2 == 0 { Pivot::new(c, c - 1) } else { Pivot::new(c - 1, c) };
            s.key(KeyName::Enter, Default::default(), None, 0.0);
            let toggle = slow(&d, &s.doc, ViewChoice::Finished, false, false);
            // The same at the Skeleton LOD (the 200×200 fit view): Skeleton-first lists.
            s.key(KeyName::Enter, Default::default(), None, 0.0);
            let toggle_sk = slow(&d, &s.doc, ViewChoice::Finished, false, true);
            // View change: lists only.
            let xray = slow(&d, &s.doc, ViewChoice::XRay, false, false);
            let cons = slow(&d, &s.doc, ViewChoice::Construction, true, false);
            let strands = d.borrow().strand_count();
            println!("{n}×{m} {mode} ({strands} Strands, {items} items), slow path, slices of {SLICE_MS} ms:");
            let rows = [
                ("open", open),
                ("toggle", toggle),
                ("toggle, Skeleton LOD", toggle_sk),
                ("view → X-ray", xray),
                ("view → Construction", cons),
            ];
            for (what, r) in rows {
                println!(
                    "  {what:<20} {:>4} slices, longest {:>6.2} ms ({}), drawn after {:>7.1} ms, total {:>7.1} ms",
                    r.slices, r.longest, r.longest_at, r.drawn, r.total
                );
            }
        }
    }
    for vertices in [200, 2000] {
        let mut design = Design::grid(GridSource::new(1, 1));
        design.source = knotwork_core::Source::Free(knotwork_core::FreeSource::polygon(vertices, 100.0));
        let doc = DocState::new(Document::new(design.clone(), Style::default()));
        let derived = RefCell::new(Derived::default());
        let slices = slow(&derived, &doc, ViewChoice::Finished, false, false);
        let d = derived.borrow();
        assert!(d.error.is_none(), "{:?}", d.error);
        let lists = d.lists.as_ref().expect("Free graph lists");
        let path_bytes: usize = (0..lists.main.list.len()).map(|i| lists.main.list.item(i).d.len()).sum();
        let retained =
            knotwork_studio::core::ops::Op::ReplaceDesign { before: Box::new(design.clone()), after: Box::new(design) }
                .approx_bytes();
        println!(
            "Free graph {vertices} vertices: {:.1} ms, longest {:.1} ms ({}); {} DisplayList path bytes; {} estimated undo bytes",
            slices.total, slices.longest, slices.longest_at, path_bytes, retained
        );
    }
    // What-if (toggle_break) on 20×20.
    let s = Session::new(Document::new(Design::grid(GridSource::new(20, 20)), Style::default()));
    let k = s.doc.design().weave().unwrap();
    let p = Pivot::new(20, 19);
    let t0 = Instant::now();
    for _ in 0..100 {
        let e = s.doc.design().toggle_break(&k, p, cycle(knotwork_core::Break::None, false));
        assert!(e.is_ok());
    }
    println!("what-if toggle_break 20×20: {:.1} µs", t0.elapsed().as_secs_f64() * 1e6 / 100.0);
}

fn trace_renderer(scene: &knotwork_geom::Scene, style: &Style) {
    use knotwork_render::{DisplayListBuilder, UnderGap, View};
    let opts = knotwork_studio::core::derive::list_options();
    let start = Instant::now();
    let mut preparation = knotwork_render::SceneIndexBuilder::new(scene);
    let mut longest_index = 0.0f64;
    loop {
        let step = Instant::now();
        let done = preparation.step(1500);
        longest_index = longest_index.max(step.elapsed().as_secs_f64() * 1e3);
        if done {
            break;
        }
    }
    let index = preparation.finish();
    println!("  shared renderer index: {:.2} ms, max step {longest_index:.2} ms", start.elapsed().as_secs_f64() * 1e3);
    for view in [
        View::skeleton(UnderGap::None),
        View::Construction { dots: false, breaks: true, bands: false, cell_lines: true, grey_k: 15 },
        View::finished(),
    ] {
        let start = Instant::now();
        let mut b = DisplayListBuilder::with_index(index.clone(), &view, style, &opts).unwrap();
        let setup = start.elapsed().as_secs_f64() * 1e3;
        let mut stages = std::collections::BTreeMap::<&str, (usize, f64, f64)>::new();
        loop {
            let stage = b.work_label();
            let start = Instant::now();
            let done = b.step(1500).is_finished();
            let ms = start.elapsed().as_secs_f64() * 1e3;
            let entry = stages.entry(stage).or_default();
            entry.0 += 1;
            entry.1 += ms;
            entry.2 = entry.2.max(ms);
            if done {
                break;
            }
        }
        let start = Instant::now();
        let list = b.finish().unwrap();
        let finish = start.elapsed().as_secs_f64() * 1e3;
        let total = setup + finish + stages.values().map(|(_, ms, _)| ms).sum::<f64>();
        println!(
            "  renderer {}: total {total:.2} ms, setup {setup:.2} ms, finish {finish:.2} ms, {} items",
            view.name(),
            list.items.len()
        );
        // A byte oracle independent of timings; compare baseline and candidate.
        let svg = knotwork_render::write_svg(&list, &opts);
        let hash = svg.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
        println!("    SVG {} bytes, fnv1a {hash:016x}", svg.len());
        for (stage, (steps, total, longest)) in stages {
            println!("    {stage:<22} {steps:>5} steps {total:>8.2} ms, max {longest:>7.2} ms");
        }
        let start = Instant::now();
        drop(list);
        println!("    synchronous list disposal {:.2} ms (app uses sliced Trash)", start.elapsed().as_secs_f64() * 1e3);
    }
}

struct Slices {
    slices: usize,
    longest: f64,
    longest_at: String,
    /// Work done when the canvas could draw the result (Skeleton-first lists
    /// published, or the end).
    drawn: f64,
    total: f64,
    writes: [usize; 4],
    unchanged: usize,
    trash_slices: usize,
}

/// Counts signal-write boundaries, not browser renders (which may coalesce).
struct CountCell<'a> {
    derived: &'a RefCell<Derived>,
    writes: &'a std::cell::Cell<[usize; 4]>,
    unchanged: &'a std::cell::Cell<usize>,
}

impl DerivedCell for CountCell<'_> {
    fn read<R>(&mut self, f: impl FnOnce(&Derived) -> R) -> R {
        f(&self.derived.borrow())
    }
    fn update<R>(&mut self, f: impl FnOnce(&mut Derived) -> R) -> R {
        let mut d = self.derived.borrow_mut();
        let before = (d.stage, d.generation);
        let result = f(&mut d);
        let index = match d.stage {
            Stage::Idle => 0,
            Stage::Weaving { .. } => 1,
            Stage::LayingOut { .. } => 2,
            Stage::Listing { .. } => 3,
        };
        let mut writes = self.writes.get();
        writes[index] += 1;
        self.writes.set(writes);
        if before == (d.stage, d.generation) {
            self.unchanged.set(self.unchanged.get() + 1);
        }
        result
    }
}

/// Runs the slow path for `doc` (the synchronous `DeriveJob::new` of `sync`
/// counts as the first slice) and times every slice; `early`: as at the
/// Skeleton LOD.
fn slow(d: &RefCell<Derived>, doc: &DocState, view: ViewChoice, list_only: bool, early: bool) -> Slices {
    let t0 = Instant::now();
    let job = (!list_only).then(|| DeriveJob::new(doc, &d.borrow(), view));
    let first = t0.elapsed().as_secs_f64() * 1e3;
    let mut r = Slices {
        slices: 1,
        longest: first,
        longest_at: "DeriveJob::new".to_string(),
        drawn: 0.0,
        total: first,
        writes: [0; 4],
        unchanged: 0,
        trash_slices: 0,
    };
    let writes = std::cell::Cell::new([0; 4]);
    let unchanged = std::cell::Cell::new(0);
    let published = std::cell::Cell::new(false);
    let on_early = early.then_some(|| published.set(true));
    let cell = CountCell { derived: d, writes: &writes, unchanged: &unchanged };
    {
        // Drop the completed future before collecting Trash, as the host task does.
        let mut f = pin!(run_slow(cell, job, doc, view, || YieldOnce(false), on_early));
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            let before = format!("{:?}", d.borrow().stage);
            let t = Instant::now();
            let ready = f.as_mut().poll(&mut cx);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            r.slices += 1;
            r.total += ms;
            if ms > r.longest {
                r.longest = ms;
                r.longest_at = format!("slice from {before}");
            }
            if published.get() && r.drawn == 0.0 {
                r.drawn = r.total;
            }
            if let Poll::Ready(done) = ready {
                assert!(done);
                if r.drawn == 0.0 {
                    r.drawn = r.total;
                }
                break;
            }
        }
    }
    r.writes = writes.get();
    r.unchanged = unchanged.get();
    // The trash task (one slice per frame).
    let trash = d.borrow().trash.clone();
    trash.borrow_mut().reset_diagnostics();
    loop {
        let t = Instant::now();
        let empty = trash.borrow_mut().collect_for(TRASH_SLICE_MS);
        r.trash_slices += 1;
        let ms = t.elapsed().as_secs_f64() * 1e3;
        r.slices += 1;
        r.total += ms;
        if ms > r.longest {
            r.longest = ms;
            r.longest_at = "trash".to_string();
        }
        if empty {
            if std::env::args().any(|a| a == "--scheduler") {
                println!("  Trash (outside full task): {}", trash.borrow().diagnostics().json());
            }
            return r;
        }
    }
}

/// One yield: pending once, then ready.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = bool;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        if self.0 {
            Poll::Ready(true)
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}
