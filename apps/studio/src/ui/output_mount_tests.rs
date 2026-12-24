//! Native mount/event profiling. Geometry and the editor host are prepared before
//! timing route entry; SSR serialization and subsequent effect turns are separate.
use super::*;
use std::{cell::RefCell, rc::Rc, time::Instant};

thread_local! {
    static SNAPSHOTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
pub(super) fn record_snapshot() {
    SNAPSHOTS.with(|n| n.set(n.get() + 1));
}
fn take_snapshots() -> usize {
    SNAPSHOTS.with(|n| n.replace(0))
}

#[derive(Clone, Routable, PartialEq)]
enum TestRoute {
    #[route("/")]
    MountPage {},
}

#[derive(Clone)]
struct Seed {
    doc: knotwork_format::Document,
    knot: Rc<knotwork_core::Knot>,
    route: Rc<RefCell<Option<Signal<u8>>>>,
    output: Rc<RefCell<Option<OutputCtl>>>,
}

fn root(seed: Seed) -> Element {
    use_context_provider(|| seed.clone());
    use_context_provider(knotwork_platform::Platform::memory);
    let ctl = use_context_provider(|| {
        let mut ctl = super::super::ctl::Ctl::empty();
        ctl.adopt_document(seed.doc.clone());
        ctl.derived.write().knot = Some(seed.knot.clone());
        ctl
    });
    let out = use_output();
    *seed.output.borrow_mut() = Some(out);
    use_output_document(out, ctl, use_host());
    rsx! { Router::<TestRoute> {} }
}

#[component]
fn MountPage() -> Element {
    let seed = use_context::<Seed>();
    let route = use_signal(|| 0u8);
    *seed.route.borrow_mut() = Some(route);
    rsx! {
        match route() {
            1 => rsx! { ExportDialog {} },
            2 => rsx! { super::super::print::PrintDialog {} },
            _ => rsx! { p { "Editor already mounted" } },
        }
    }
}

#[test]
#[ignore = "native timing diagnostic; run with --ignored --nocapture --test-threads=1"]
fn output_route_mount_phases() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    let _guard = runtime.enter();
    // The production editor has already rendered localized controls before a
    // route opens. Report that cold startup separately, not as output mounting.
    let start = Instant::now();
    std::hint::black_box(t("route-export"));
    eprintln!("cold localization={:.3}ms", start.elapsed().as_secs_f64() * 1000.0);
    for size in [20, 200] {
        let doc = knotwork_format::Document::new(
            knotwork_core::Design::grid(knotwork_core::GridSource::new(size, size)),
            knotwork_geom::Style::default(),
        );
        let knot = Rc::new(doc.design.weave().unwrap());
        let route = Rc::new(RefCell::new(None));
        let mut dom =
            VirtualDom::new_with_props(root, Seed { doc, knot, route: route.clone(), output: Default::default() });
        dom.rebuild_in_place();
        for _ in 0..3 {
            dom.process_events();
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let mut route = route.borrow().unwrap();
        for (value, name) in [(1, "Export"), (2, "Print"), (1, "Export reopened"), (2, "Print reopened")] {
            crate::core::work_counts::take();
            take_snapshots();
            let start = Instant::now();
            dom.in_runtime(|| route.set(value));
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            let mount = start.elapsed().as_secs_f64() * 1000.0;
            let start = Instant::now();
            let html = dioxus_ssr::render(&dom);
            let ssr = start.elapsed().as_secs_f64() * 1000.0;
            let counts = crate::core::work_counts::take();
            let mut turns = Vec::new();
            for _ in 0..3 {
                let start = Instant::now();
                dom.process_events();
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
                turns.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            eprintln!(
                "{size}x{size} {name}: mount={mount:.3}ms SSR={ssr:.3}ms bytes={} turns={turns:.3?} mount_counts={counts:?} effect_counts={:?} snapshots={}",
                html.len(),
                crate::core::work_counts::take(),
                take_snapshots()
            );
            assert!(html.contains("knot-output-footer"));
            dom.in_runtime(|| route.set(0));
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
}

#[test]
fn mounted_output_routes_share_host_binding_without_snapshot_or_serialization_work() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    let _guard = runtime.enter();
    let doc = crate::core::state::Session::default().doc.document;
    let knot = Rc::new(doc.design.weave().unwrap());
    let route = Rc::new(RefCell::new(None));
    let output = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, Seed { doc, knot, route: route.clone(), output: output.clone() });
    dom.rebuild_in_place();
    for _ in 0..3 {
        dom.process_events();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
    let mut route = route.borrow().unwrap();
    let mut out = output.borrow().unwrap();
    for value in [1, 2, 0, 1, 0, 2] {
        take_snapshots();
        crate::core::work_counts::take();
        dom.in_runtime(|| route.set(value));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        for _ in 0..3 {
            dom.process_events();
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        assert_eq!(take_snapshots(), 0, "route mounts must inherit the host binding");
        let counts = crate::core::work_counts::take();
        assert_eq!(counts.output_settings, 0);
        assert_eq!(counts.referenced + counts.profile + counts.material, 0);
    }
    // Sharing the binding must not stop settings propagation when child controls
    // change: the host remains subscribed after several route close/reopen cycles.
    dom.in_runtime(|| out.print.write().margin_mm = 21.25);
    for _ in 0..3 {
        dom.process_events();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
    dom.in_runtime(|| {
        let stored = out.document.peek();
        assert_eq!(super::super::print::restore_print(stored.as_ref().unwrap().stored.as_ref()).margin_mm, 21.25);
    });
    assert_eq!(crate::core::work_counts::take().output_settings, 1);
}

#[test]
#[ignore = "native timing diagnostic; run with --ignored --nocapture --test-threads=1"]
fn output_preview_poll_phases() {
    use std::{
        future::Future,
        pin::pin,
        task::{Context, Poll, Waker},
    };
    fn profile<T>(name: &str, future: impl Future<Output = T>) -> T {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());
        let mut times = Vec::new();
        loop {
            let start = Instant::now();
            let result = future.as_mut().poll(&mut context);
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            if let Poll::Ready(value) = result {
                let total: f64 = times.iter().sum();
                let first = times[0];
                let last = *times.last().unwrap();
                times.sort_by(|a, b| b.total_cmp(a));
                eprintln!(
                    "{name}: polls={} compute={total:.3}ms before-first-yield={first:.3}ms final={last:.3}ms longest={:.3?}",
                    times.len(),
                    &times[..times.len().min(5)]
                );
                return value;
            }
        }
    }
    let doc = knotwork_format::Document::new(
        knotwork_core::Design::grid(knotwork_core::GridSource::new(20, 20)),
        knotwork_geom::Style::default(),
    );
    std::hint::black_box(t("route-export"));
    let pause = || async {
        super::super::ctl::yield_now().await;
        true
    };
    let mut screen = crate::core::export::ScreenPreviewCache::default();
    profile("Screen 20x20", screen.prepare(&doc, &Default::default(), None, pause)).unwrap().unwrap();
    let mut print = crate::core::print::PrintPreviewCache::default();
    profile("Print 20x20", print.prepare(&doc, &Default::default(), None, pause)).unwrap().unwrap();
}
