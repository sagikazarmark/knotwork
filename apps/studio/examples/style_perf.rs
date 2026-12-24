//! Native retained Style controls after 20×20 Break edits, excluding derivation.
//! `cargo run --release -p knotwork-studio --no-default-features --example style_perf`
use std::{cell::RefCell, rc::Rc, time::Instant};

use dioxus::prelude::*;
use knotwork_studio::{
    core::state::{KeyName, Session},
    ui::{ctl::Ctl, style_panel::StyleContents},
};

fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
    use_context_provider(knotwork_platform::Platform::memory);
    let ctl = use_context_provider(|| {
        Ctl::new(Session::new(knotwork_format::Document::new(
            knotwork_core::Design::grid(knotwork_core::GridSource::new(20, 20)),
            knotwork_geom::Style::default(),
        )))
    });
    *out.borrow_mut() = Some(ctl);
    rsx! { StyleContents {} }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..4 {
        dom.process_events();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
}

fn main() {
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, out.clone());
    dom.rebuild_in_place();
    settle(&mut dom);
    let ctl = out.borrow().unwrap();
    let mut times = Vec::new();
    for i in 0..105 {
        dom.in_runtime(|| assert!(ctl.key(KeyName::Enter, Default::default())));
        let start = Instant::now();
        settle(&mut dom);
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        if i >= 15 {
            times.push(ms);
        }
        dom.in_runtime(|| ctl.derived.peek().trash.borrow_mut().collect(usize::MAX));
    }
    times.sort_by(f64::total_cmp);
    println!("20×20 retained Style, 90 edits: median {:.3} ms, p90 {:.3} ms", times[45], times[80]);
}
