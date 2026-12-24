//! Paired eager/compact full-ready list timings; equality is outside timers.
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_render::{DisplayListBuilder, RenderReuse, View};
use knotwork_studio::core::{
    derive::{DeriveJob, Derived, ListRuns, ViewChoice, list_options},
    doc::DocState,
};
use std::time::Instant;

fn main() {
    for cols in [200, 199] {
        let mut doc = DocState::new(Document::new(Design::grid(GridSource::new(cols, 200)), Style::default()));
        let mut d = Derived::default();
        let caches = [RenderReuse::new(), RenderReuse::new()];
        let view = View::finished();
        let opts = list_options();
        let mut times = [Vec::new(), Vec::new()];
        for edit in 0..16 {
            if edit > 0 {
                doc.document.design.set_break(Pivot::new(4 + 2 * edit, 3), Break::Horizontal).unwrap();
                doc.design_rev += 1;
            }
            let mut job = DeriveJob::new(&doc, &d, ViewChoice::Finished);
            while !job.is_done() {
                job.step(usize::MAX);
            }
            assert!(d.accept_scene(job, &doc, ViewChoice::Finished));
            let (scene, style) = d.list_inputs(&doc).unwrap();
            let build = |compact: bool| {
                let t = Instant::now();
                let mut b = DisplayListBuilder::new(&scene, &view, &style, &opts)
                    .unwrap()
                    .with_reuse(caches[usize::from(compact)].clone());
                if compact {
                    b = b.for_editor();
                }
                while !b.step(1500).is_finished() {}
                let list = b.finish_editor().unwrap();
                let built = t.elapsed().as_secs_f64() * 1000.;
                let list = ListRuns::new(list);
                let elapsed = t.elapsed().as_secs_f64() * 1000.;
                (list, built, elapsed)
            };
            let (a, b) = if edit % 2 == 0 {
                let a = build(false);
                (a, build(true))
            } else {
                let b = build(true);
                (build(false), b)
            };
            assert!(b.0.list.is_compact());
            assert_eq!(a.0, b.0);
            println!(
                "{cols}x200 edit {edit}: eager {:.2} ({:.2} build) compact {:.2} ({:.2} build); logical {} base {}",
                a.2,
                a.1,
                b.2,
                b.1,
                b.0.list.len(),
                b.0.list.header().items.len()
            );
            if edit > 0 {
                times[0].push(a.2);
                times[1].push(b.2);
            }
            while !d.trash.borrow_mut().collect(usize::MAX) {}
        }
        for t in &mut times {
            t.sort_by(f64::total_cmp);
        }
        println!(
            "{cols}x200 medians: eager {:.2}, compact {:.2}, difference {:.2} ms",
            times[0][7],
            times[1][7],
            times[0][7] - times[1][7]
        );
    }
}
