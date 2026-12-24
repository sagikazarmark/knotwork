//! Native small-edit controller/VDOM split. No browser or geometry approximation.
//! `cargo run -p knotwork-studio --no-default-features --example canvas_perf`
//! Add `-- --controller-only` to exclude Canvas rendering. Mutation counts are
//! exact; native timing is diagnostic, not the browser latency gate.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use dioxus::core::{Mutation, Mutations, NoOpMutations};
use dioxus::prelude::*;
use knotwork_core::{Design, GridSource};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::state::{Action, KeyName, Session};
use knotwork_studio::ui::{canvas::Canvas, ctl::Ctl};

#[derive(Clone)]
struct Seed {
    out: Rc<RefCell<Option<Ctl>>>,
    canvas: bool,
}

fn root(seed: Seed) -> Element {
    let ctl = use_context_provider(|| {
        Ctl::new(Session::new(Document::new(Design::grid(GridSource::new(20, 20)), Style::default())))
    });
    use_context_provider(knotwork_platform::Platform::memory);
    *seed.out.borrow_mut() = Some(ctl);
    if seed.canvas {
        rsx! { Canvas {} }
    } else {
        rsx! {}
    }
}

fn main() {
    let canvas = !std::env::args().any(|a| a == "--controller-only");
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, Seed { out: out.clone(), canvas });
    dom.rebuild_in_place();
    let ctl = out.borrow().unwrap();
    dom.in_runtime(|| {
        ctl.act(Action::CanvasSize(1100.0, 700.0));
        ctl.act(Action::ZoomFit);
    });
    dom.process_events();
    dom.render_immediate(&mut NoOpMutations);
    println!("canvas={canvas}; sample,state,key_ms,derive_ms,render_ms,loads,attrs,attr_bytes");
    for i in 0..30 {
        let start = Instant::now();
        dom.in_runtime(|| assert!(ctl.key(KeyName::Enter, Default::default())));
        let key = start.elapsed().as_secs_f64() * 1000.0;
        let mut edits = Mutations::default();
        let start = Instant::now();
        dom.process_events();
        dom.render_immediate(&mut edits);
        let render = start.elapsed().as_secs_f64() * 1000.0;
        let derive = dom.in_runtime(|| ctl.derived.peek().timings.total());
        let loads = edits.edits.iter().filter(|e| matches!(e, Mutation::LoadTemplate { .. })).count();
        let attrs = edits.edits.iter().filter(|e| matches!(e, Mutation::SetAttribute { .. })).count();
        let bytes: usize = edits
            .edits
            .iter()
            .map(|e| match e {
                Mutation::SetAttribute { value: dioxus::core::AttributeValue::Text(v), .. } => v.len(),
                _ => 0,
            })
            .sum();
        println!("{i},{},{key:.3},{derive:.3},{render:.3},{loads},{attrs},{bytes}", ["H", "V", "N"][i % 3]);
        dom.in_runtime(|| ctl.derived.peek().trash.borrow_mut().collect(usize::MAX));
    }
}
