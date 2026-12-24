//! Native renderer contracts: retained SVG nodes and the mutations sent to them.

use std::collections::BTreeMap;

use dioxus::core::{
    AttributeValue, DynamicNode, ElementId, Mutation, Mutations, TemplateAttribute, TemplateNode, VNode,
};
use knotwork_render::{FillRule, LineCap, PatternDef, ResolvedPaint, Rgba};

use super::*;

#[test]
#[ignore = "native adoption phase timings; run explicitly with --ignored --nocapture"]
fn adoption_phase_timings() {
    use crate::core::state::Session;
    use knotwork_core::{Design, GridSource};
    use knotwork_format::Document;
    use knotwork_geom::Style;
    fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
        let ctl = use_context_provider(|| Ctl::new(Session::default()));
        use_context_provider(knotwork_platform::Platform::memory);
        *out.borrow_mut() = Some(ctl);
        rsx! { Canvas {} }
    }
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, out.clone());
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let ctl = out.borrow().unwrap();
    for side in [20, 200, 20, 20] {
        let doc = Document::new(Design::grid(GridSource::new(side, side)), Style::default());
        let start = std::time::Instant::now();
        dom.runtime().in_scope(ScopeId::ROOT, || ctl.adopt_document(doc));
        let adopted = start.elapsed().as_secs_f64() * 1000.0;
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let cleared = start.elapsed().as_secs_f64() * 1000.0;
        assert!(!dioxus_ssr::render(&dom).contains("class=\"strands\""));
        let start = std::time::Instant::now();
        dom.runtime().in_scope(ScopeId::ROOT, || ctl.sync());
        let scheduled = start.elapsed().as_secs_f64() * 1000.0;
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        eprintln!(
            "adopt Grid{side}: boundary={adopted:.3} clear-render={:.3} schedule={scheduled:.3} drain={:.3} ms",
            cleared - adopted,
            start.elapsed().as_secs_f64() * 1000.0 - scheduled
        );
        dom.in_runtime(|| {
            assert!(ctl.derived.peek().is_current(&ctl.session.peek().doc, ctl.session.peek().editor.view))
        });
    }
}

#[test]
fn adoption_clears_previous_canvas_before_first_checkpoint() {
    use crate::core::derive::Stage;
    use crate::core::state::Session;
    use knotwork_core::{Design, GridSource};
    use knotwork_format::Document;
    use knotwork_geom::Style;

    fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
        let ctl = use_context_provider(|| {
            let mut s = Session::new(Document::new(Design::grid(GridSource::new(20, 20)), Style::default()));
            s.editor.viewport.size_px = P2::new(900.0, 700.0);
            Ctl::new(s)
        });
        use_context_provider(knotwork_platform::Platform::memory);
        *out.borrow_mut() = Some(ctl);
        rsx! { Canvas {} }
    }

    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, out.clone());
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let ctl = out.borrow().unwrap();
    assert!(dioxus_ssr::render(&dom).contains("class=\"strands\""));
    let old_scene = dom.in_runtime(|| Rc::downgrade(ctl.derived.peek().scene.as_ref().unwrap()));
    dom.runtime().in_scope(ScopeId::ROOT, || {
        ctl.adopt_document(Document::new(Design::grid(GridSource::new(30, 30)), Style::default()));
        assert!(old_scene.upgrade().is_some(), "retirement must defer destruction");
    });
    // Render the subscriber notification without driving the yielding job to a
    // checkpoint: this is the browser's first redraw under the new viewport.
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.in_runtime(|| assert_ne!(ctl.derived.peek().knot_for, ctl.session.peek().doc.design_rev));
    let html = dioxus_ssr::render(&dom);
    assert!(!html.contains("class=\"strands\""), "previous Document geometry survived adoption");
    assert!(html.contains("updating"));
    dom.in_runtime(|| {
        assert!(ctl.derived.peek().scene.is_none(), "output consumers must not see the previous Scene");
        assert!(ctl.current_knot().is_none());
        assert!(!ctl.session.peek().history.can_undo());
        assert!(!ctl.session.peek().is_dirty());
        ctl.sync();
        assert_ne!(ctl.derived.peek().stage, Stage::Idle);
    });
    // Supersede that scheduled job with the workflow's Grid20 fixture. It must
    // yield too, despite fitting the normal synchronous edit threshold.
    dom.runtime().in_scope(ScopeId::ROOT, || {
        ctl.adopt_document(Document::new(Design::grid(GridSource::new(20, 20)), Style::default()));
        ctl.sync();
        assert_ne!(ctl.derived.peek().stage, Stage::Idle);
        assert!(ctl.derived.peek().lists.is_none());
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.in_runtime(|| {
        let s = ctl.session.peek();
        let d = ctl.derived.peek();
        assert!(d.is_current(&s.doc, s.editor.view), "only the newest job may complete");
        assert_eq!(d.lists.as_ref().unwrap().frame.unwrap().cols, 20);
        assert!(s.editor.fitted);
        let mut exact = crate::core::derive::Derived::default();
        exact.derive_sync(&s.doc, s.editor.view);
        let geometry = |d: &crate::core::derive::Derived| {
            d.lists.as_ref().unwrap().main.list.to_display_list().items.iter().map(|i| i.d.clone()).collect::<Vec<_>>()
        };
        assert_eq!(geometry(&d), geometry(&exact), "cooperative adoption preserves final geometry");
    });
}

#[test]
fn zoom_navigation_defers_dense_pivot_dots_until_settled() {
    for cell_px in [17.9, 18.0, 40.0, 100.0] {
        for overlay in [false, true] {
            for construction in [false, true] {
                assert!(!pivot_dots_visible(true, overlay, construction, cell_px));
                assert_eq!(
                    pivot_dots_visible(false, overlay, construction, cell_px),
                    overlay && construction && cell_px >= 18.0
                );
            }
        }
    }
}

#[test]
fn zoom_train_does_not_mount_the_transient_six_thousand_path_scope() {
    let base = pattern_lists(ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt));
    let mut lists = (*base.0).clone();
    let mut list = large_test_list().list.to_display_list();
    for (i, item) in list.items.iter_mut().enumerate() {
        item.role = knotwork_geom::Role::OverSegment;
        let x = if i < 5996 { 0.0 } else { 10000.0 };
        item.bbox = knotwork_geom::kurbo::Rect::new(x, 0.0, x + 1.0, 1.0);
    }
    lists.main = ListRuns::new(list);
    let vp = Viewport::default();
    let settled = visible_for(&lists, &vp, false);
    assert_eq!(settled.lod, Lod::Full);
    assert_eq!(settled.indices.len(), 5996);
    let interactive = visible_during_navigation(&lists, &vp, false, true);
    assert_eq!(interactive.lod, Lod::Skeleton, "Reduced Painted paths still mount the entire transient scope");
    assert!(interactive.indices.len() < 500);
    assert!(visible_during_navigation(&lists, &vp, false, false) == settled, "idle restores exact normal detail");
    assert!(
        visible_during_navigation(&lists, &vp, true, false) == visible_for(&lists, &vp, true),
        "pointer drag policy unchanged"
    );
}

#[derive(Clone)]
struct NavigationSeed {
    lists: Rc<Lists>,
    out: Rc<RefCell<Option<(ZoomNavigation, Signal<Viewport>, Ctl)>>>,
}

fn navigation_root(seed: NavigationSeed) -> Element {
    use crate::core::state::Session;
    use knotwork_core::{Design, GridSource};
    let ctl = use_context_provider(|| {
        Ctl::new(Session::new(knotwork_format::Document::new(
            Design::grid(GridSource::new(2, 3)),
            knotwork_geom::Style::default(),
        )))
    });
    let navigation = use_zoom_navigation();
    let viewport = use_signal(Viewport::default);
    *seed.out.borrow_mut() = Some((navigation, viewport, ctl));
    let active = (navigation.active)();
    let visible = visible_during_navigation(&seed.lists, &viewport(), false, active);
    rsx! {
        div { class: if active { "updating" } else { "settled" }, aria_busy: "{active}",
            svg {
                StrandsLayer { lists: Shared(seed.lists), visible, ribbon_mm: 3.0 }
                EditOverlay { zooming: active }
            }
        }
    }
}

#[test]
fn zoom_quiet_timer_cancels_stale_completion_and_restores_latest_view_dom() {
    // Controlled completion avoids wall-clock sleeps: exercise the production
    // hook/task and VDOM, including a queued stale generation and a new view.
    let base = pattern_lists(ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt));
    let mut lists = (*base.0).clone();
    lists.main = large_test_list();
    let lists = Rc::new(lists);
    let out = Rc::new(RefCell::new(None));
    let mut dom =
        VirtualDom::new_with_props(navigation_root, NavigationSeed { lists: lists.clone(), out: out.clone() });
    dom.rebuild_in_place();
    let (navigation, mut viewport, mut ctl) = out.borrow().unwrap();
    let flush = |dom: &mut VirtualDom| {
        for _ in 0..3 {
            dom.process_events();
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    };
    flush(&mut dom);
    assert!(dioxus_ssr::render(&dom).contains("class=\"pivot-dot\""));
    let first = dom.runtime().in_scope(ScopeId::ROOT, || {
        navigation.start_with(std::future::pending());
        *navigation.generation.peek()
    });
    flush(&mut dom);
    assert!(dioxus_ssr::render(&dom).contains("class=\"updating\""));
    let gate = Rc::new(RefCell::new((false, None::<std::task::Waker>)));
    dom.runtime().in_scope(ScopeId::ROOT, || {
        let gate = gate.clone();
        navigation.start_with(std::future::poll_fn(move |cx| {
            let mut gate = gate.borrow_mut();
            if gate.0 {
                std::task::Poll::Ready(())
            } else {
                gate.1 = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }));
        viewport.set(Viewport { zoom: 4.0, centre: P2::new(55.0, 60.0), ..Viewport::default() });
        navigation.finish(first);
        assert!(*navigation.active.peek(), "stale timer cannot publish detail or readiness");
    });
    flush(&mut dom);
    let pending = dioxus_ssr::render(&dom);
    assert!(pending.contains("aria-busy=\"true\""));
    assert!(!pending.contains("class=\"pivot-dot\""));
    assert!(pending.matches("<path").count() < 500);
    let waker = {
        let mut gate = gate.borrow_mut();
        gate.0 = true;
        gate.1.take().unwrap()
    };
    waker.wake();
    flush(&mut dom);
    let settled = dioxus_ssr::render(&dom);
    assert!(settled.contains("class=\"settled\""));
    assert!(settled.contains("class=\"pivot-dot\""));
    let expected = dom.in_runtime(|| visible_for(&lists, &viewport(), false));
    assert_eq!(settled.matches("<path").count(), expected.indices.len());
    let final_view = dom.in_runtime(|| *viewport.peek());
    let fresh_out = Rc::new(RefCell::new(None));
    let mut fresh = VirtualDom::new_with_props(navigation_root, NavigationSeed { lists, out: fresh_out.clone() });
    fresh.rebuild_in_place();
    fresh.in_runtime(|| fresh_out.borrow().unwrap().1.set(final_view));
    flush(&mut fresh);
    assert_eq!(settled, dioxus_ssr::render(&fresh), "settled geometry/paint/order equal a fresh canvas at latest view");
    // The non-zoom wheel branch cancels before panning; stale completion cannot
    // latch the navigation state or clear a subsequent zoom's generation.
    dom.runtime().in_scope(ScopeId::ROOT, || {
        navigation.start_with(std::future::pending());
        let old = *navigation.generation.peek();
        navigation.cancel();
        navigation.finish(old);
        assert!(!*navigation.active.peek());
        assert!(navigation.timer.peek().is_none());
    });
    flush(&mut dom);
    assert_eq!(dioxus_ssr::render(&dom), settled);
    let old = dom.runtime().in_scope(ScopeId::ROOT, || {
        navigation.start_with(std::future::pending());
        *navigation.generation.peek()
    });
    flush(&mut dom);
    dom.in_runtime(|| ctl.session.write().loads += 1);
    flush(&mut dom);
    dom.in_runtime(|| {
        navigation.finish(old);
        assert!(!*navigation.active.peek(), "Document adoption cancels navigation through the production hook");
        assert!(*navigation.generation.peek() > old);
    });
    assert_eq!(dioxus_ssr::render(&dom), settled);
    struct Dropped(Rc<std::cell::Cell<bool>>);
    impl Drop for Dropped {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let dropped = Rc::new(std::cell::Cell::new(false));
    dom.runtime().in_scope(ScopeId::ROOT, || {
        let guard = Dropped(dropped.clone());
        navigation.start_with(async move {
            let _guard = guard;
            std::future::pending::<()>().await;
        });
    });
    flush(&mut dom);
    drop(dom);
    assert!(dropped.get(), "unmount drops the pending quiet timer");
}

/// Native transition probe: time the exact visibility and chunk assembly seams,
/// including the cold detail transition. Kept ignored so normal tests stay fast.
#[test]
#[ignore = "native transition timing; run explicitly with --ignored --nocapture"]
fn zoom_transition_native() {
    use crate::core::{derive::Derived, derive::ViewChoice, doc::DocState};
    use knotwork_core::{Design, GridSource};
    use std::time::Instant;
    let doc = DocState::new(knotwork_format::Document::new(
        Design::grid(GridSource::new(200, 200)),
        knotwork_geom::Style::default(),
    ));
    let mut derived = Derived::default();
    let start = Instant::now();
    derived.derive_sync(&doc, ViewChoice::Finished);
    eprintln!("transition derive_ms={:.3}", start.elapsed().as_secs_f64() * 1000.0);
    let lists = derived.lists.as_ref().unwrap();
    let start = Instant::now();
    let index = crate::core::chunks::CullIndex::new(&lists.main.list);
    eprintln!("transition index_ms={:.3}", start.elapsed().as_secs_f64() * 1000.0);
    std::hint::black_box(index);
    let mut cache = ChunkCache::default();
    let mut vp = Viewport {
        centre: P2::new(lists.main.list.header().size.width / 2.0, lists.main.list.header().size.height / 2.0),
        size_px: P2::new(1100.0, 700.0),
        zoom: 0.1,
    };
    for (name, zoom) in [
        ("skeleton", 0.1),
        ("budget", 0.15),
        ("detail-cold", 4.0),
        ("detail-warm", 4.0),
        ("detail-pan", 4.0),
        ("back-budget", 0.15),
        ("back", 0.1),
    ] {
        vp.zoom = zoom;
        if name == "detail-pan" {
            vp.pan_px(40.0, 20.0);
        }
        let start = Instant::now();
        let visible = visible_for(lists, &vp, false);
        let cull_ms = start.elapsed().as_secs_f64() * 1000.0;
        let lr = if visible.lod == Lod::Skeleton { lists.skeleton.as_ref().unwrap() } else { &lists.main };
        let start = Instant::now();
        let runs = draw_visible_runs(lr, &visible, &mut cache);
        let draw_ms = start.elapsed().as_secs_f64() * 1000.0;
        let paths: usize = runs.iter().flat_map(|(_, chunks)| chunks).map(|(_, _, m)| m.count_ones() as usize).sum();
        eprintln!(
            "transition {name} lod={:?} items={} paths={paths} visible_ms={cull_ms:.3} draw_ms={draw_ms:.3}",
            visible.lod,
            lr.list.len()
        );
    }
    assert!(!lists.main.has_chunks(), "detail transitions must never assemble whole-list chunks");
}

fn large_test_list() -> ListRuns {
    let lists = pattern_lists(ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt));
    let mut list = lists.0.main.list.to_display_list();
    let sample = list.items[0].clone();
    list.size.width = 100.0;
    list.size.height = 100.0;
    list.items = (0..6400)
        .map(|i| {
            let mut item = sample.clone();
            let x = (i % 80) as f64 * 2.0 - 30.0;
            let y = (i / 80) as f64 * 2.0 - 30.0;
            item.bbox = knotwork_geom::kurbo::Rect::new(x, y, x + (i % 13) as f64, y + (i % 7) as f64);
            item.d = format!("M{x} {y}h1");
            item.id = Some(format!("test-{i}"));
            // Distinct runs, duplicate geometry, degenerate/out-of-list bounds and
            // detail items exercise the index independently of Grid ordering.
            item.group = Some(format!("strand-{}", i / 800));
            if i % 11 == 0 {
                item.d = "M0 0h1".into();
            }
            if i % 3 == 0 {
                item.role = knotwork_geom::Role::Cusp;
            }
            item
        })
        .collect();
    ListRuns::new(list)
}

fn linear_cull(lr: &ListRuns, view: &RectMm) -> Vec<bool> {
    let v = view.padded(0.1);
    lr.list
        .to_display_list()
        .items
        .iter()
        .map(|it| v.intersects(&RectMm { x0: it.bbox.x0, y0: it.bbox.y0, x1: it.bbox.x1, y1: it.bbox.y1 }))
        .collect()
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(48))]
    #[test]
    fn indexed_visibility_and_scoped_draw_equal_linear_order(
        x in -100.0f64..200.0, y in -100.0f64..200.0,
        w in 0.0f64..300.0, h in 0.0f64..300.0, reduced in proptest::bool::ANY,
    ) {
        let lr = large_test_list();
        let view = RectMm { x0: x, y0: y, x1: x + w, y1: y + h };
        let expected = linear_cull(&lr, &view);
        assert_eq!(cull(&lr, &view), expected);
        let indices = expected.iter().enumerate().filter_map(|(i, b)| b.then_some(i)).collect();
        let visible = visible_indices(&lr, indices, if reduced { Lod::Reduced } else { Lod::Full });
        let mut cache = ChunkCache::default();
        let runs = draw_visible_runs(&lr, &visible, &mut cache);
        let actual: Vec<_> = runs.iter().flat_map(|(r, chunks)| chunks.iter().flat_map(move |(_, data, mask)| {
            data.items.iter().enumerate().filter_map(move |(j, item)| (mask >> j & 1 == 1).then_some((*r, item)))
        })).collect();
        let wanted: Vec<_> = expected.iter().enumerate().filter_map(|(i, b)| {
            (*b && (!reduced || !is_detail(&lr.list, i))).then_some(i)
        }).collect();
        assert_eq!(actual.len(), wanted.len());
        for ((r, item), i) in actual.iter().zip(wanted) {
            assert!(lr.runs[*r].start <= i && i < lr.runs[*r].end);
            assert_eq!(item.ordinal, Some(i));
            assert_eq!(item.d, lr.list.item(i).d);
            assert_eq!(item.id, lr.list.item(i).id);
            assert_eq!(item.paint, lr.list.item(i).paint);
        }
        assert!(!lr.has_chunks());
        let again = draw_visible_runs(&lr, &visible, &mut cache);
        for (old, new) in runs.iter().flat_map(|(_, c)| c).zip(again.iter().flat_map(|(_, c)| c)) {
            assert!(Rc::ptr_eq(&old.1, &new.1), "unchanged scope shares chunk data");
        }
        let empty = visible_indices(&lr, Vec::new(), Lod::Full);
        assert!(draw_visible_runs(&lr, &empty, &mut cache).is_empty());
        assert!(cache.is_empty(), "cache retains no offscreen history");
    }
}

#[test]
fn scoped_duplicate_paths_keep_identity_when_an_earlier_duplicate_leaves_view() {
    let lr = large_test_list();
    let mut cache = ChunkCache::default();
    let mut h = Harness::new(run_root, RunInput { chunks: Vec::new(), width: None });
    let mut update = |indices: Vec<usize>| {
        let visible = visible_indices(&lr, indices, Lod::Full);
        let chunks = draw_visible_runs(&lr, &visible, &mut cache)
            .into_iter()
            .flat_map(|(_, c)| c.into_iter().map(|(_, d, m)| (Shared(d), m)))
            .collect();
        h.update(|v| v.chunks = chunks);
        h.paths()
    };
    let before = update(vec![0, 11, 22, 33]);
    let after = update(vec![11, 22, 33]);
    assert_eq!(after, before[1..]);
    let after = update(vec![0, 11, 22, 33, 44]);
    assert_eq!(after[1..4], before[1..]);
    assert!(!lr.has_chunks());
}

#[test]
fn scoped_cache_verifies_paint_ids_and_list_replacement() {
    let mut lr = large_test_list();
    let mut cache = ChunkCache::default();
    let first = cache.scoped(&lr.list, &[11, 22]);
    cache.sweep();
    assert!(Rc::ptr_eq(&first, &cache.scoped(&lr.list, &[11, 22])));
    cache.sweep();
    // Pattern references are not in item_key; an exact comparison must still
    // reject the cache hit. IDs similarly patch without changing path content.
    let mut list = lr.list.to_display_list();
    list.items[11].paint.pattern = Some("changed-pattern".into());
    list.items[22].id = Some("renumbered".into());
    lr = ListRuns::new(list);
    let changed = cache.scoped(&lr.list, &[11, 22]);
    assert!(!Rc::ptr_eq(&first, &changed));
    assert_eq!(changed.items[0].paint, lr.list.item(11).paint);
    assert_eq!(changed.items[1].id, lr.list.item(22).id);
    cache.sweep();
    let other = cache.scoped(&lr.list, &[22, 33]);
    assert_eq!(other.items[0].ordinal, Some(22));
    assert_eq!(other.items[1].id, lr.list.item(33).id);
}

#[test]
fn lod_early_exit_matches_full_counts_with_and_without_skeleton() {
    let base = pattern_lists(ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt));
    let mut lists = (*base.0).clone();
    lists.main = large_test_list();
    for skeleton in [true, false] {
        if !skeleton {
            lists.skeleton = None;
        }
        for complete in [true, false] {
            lists.complete = complete;
            for zoom in [0.1, 0.10001, 0.15, 0.24999, 0.25, 0.5, 4.0, 8.0] {
                for dragging in [false, true] {
                    let vp = Viewport { centre: P2::new(50.0, 50.0), zoom, ..Viewport::default() };
                    let main = linear_cull(&lists.main, &vp.view_box());
                    let full = main.iter().filter(|b| **b).count();
                    let reduced =
                        main.iter().enumerate().filter(|(i, b)| **b && !is_detail(&lists.main.list, *i)).count();
                    let mut lod = if complete { Lod::choose(zoom, full, reduced, dragging) } else { Lod::Skeleton };
                    let lr = if lod == Lod::Skeleton {
                        if let Some(s) = &lists.skeleton {
                            s
                        } else {
                            if complete {
                                lod = Lod::Reduced;
                            }
                            &lists.main
                        }
                    } else {
                        &lists.main
                    };
                    let actual = visible_for(&lists, &vp, dragging);
                    assert_eq!(actual.lod, lod);
                    assert_eq!(*actual.bits, linear_cull(lr, &vp.view_box()));
                }
            }
        }
    }
}

#[derive(Clone)]
struct Seed<T: Clone + 'static> {
    value: T,
    out: Rc<RefCell<Option<Signal<T>>>>,
}

struct Harness<T: Clone + 'static> {
    dom: VirtualDom,
    value: Signal<T>,
}

impl<T: Clone + 'static> Harness<T> {
    fn new(root: fn(Seed<T>) -> Element, value: T) -> Self {
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Seed { value, out: out.clone() });
        dom.rebuild_in_place();
        let value = out.borrow().unwrap();
        Self { dom, value }
    }

    fn update(&mut self, f: impl FnOnce(&mut T)) -> Mutations {
        self.dom.in_runtime(|| f(&mut self.value.write()));
        let mut mutations = Mutations::default();
        self.dom.process_events();
        self.dom.render_immediate(&mut mutations);
        mutations
    }

    fn paths(&self) -> Vec<(ElementId, BTreeMap<String, String>)> {
        fn visit(dom: &VirtualDom, vnode: &VNode, out: &mut Vec<(ElementId, BTreeMap<String, String>)>) {
            for (root, node) in vnode.template.roots.iter().enumerate() {
                if matches!(node, TemplateNode::Element { tag: "path", .. }) {
                    let mut attrs = BTreeMap::new();
                    if let TemplateNode::Element { attrs: static_attrs, .. } = node {
                        for attr in *static_attrs {
                            if let TemplateAttribute::Static { name, value, .. } = attr {
                                attrs.insert(name.to_string(), value.to_string());
                            }
                        }
                    }
                    for (slot, path) in vnode.template.attr_paths.iter().enumerate() {
                        if *path == [root as u8] {
                            for attr in &vnode.dynamic_attrs[slot] {
                                if let AttributeValue::Text(value) = &attr.value {
                                    attrs.insert(attr.name.to_string(), value.clone());
                                }
                            }
                        }
                    }
                    out.push((vnode.mounted_root(root, dom).unwrap(), attrs));
                }
            }
            for (index, node) in vnode.dynamic_nodes.iter().enumerate() {
                match node {
                    DynamicNode::Component(c) => {
                        visit(dom, c.mounted_scope(index, vnode, dom).unwrap().root_node(), out);
                    }
                    DynamicNode::Fragment(nodes) => {
                        for node in nodes {
                            visit(dom, node, out);
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut paths = Vec::new();
        visit(&self.dom, self.dom.base_scope().root_node(), &mut paths);
        paths
    }
}

#[derive(Clone)]
struct ChunkInput {
    data: Shared<ChunkData>,
    mask: u64,
    width: Option<f64>,
}

fn chunk_root(seed: Seed<ChunkInput>) -> Element {
    let value = use_signal(|| seed.value);
    *seed.out.borrow_mut() = Some(value);
    let input = value.read();
    rsx! { svg { ChunkPaths { data: input.data.clone(), mask: input.mask, width: input.width } } }
}

#[derive(Clone)]
struct RunInput {
    chunks: Vec<(Shared<ChunkData>, u64)>,
    width: Option<f64>,
}

fn run_root(seed: Seed<RunInput>) -> Element {
    let value = use_signal(|| seed.value);
    *seed.out.borrow_mut() = Some(value);
    let input = value.read();
    rsx! { svg { RunPaths { chunks: input.chunks.clone(), width: input.width } } }
}

fn chunked_run_root(seed: Seed<RunInput>) -> Element {
    let value = use_signal(|| seed.value);
    *seed.out.borrow_mut() = Some(value);
    let input = value.read();
    rsx! { svg {
        for (data, mask) in &input.chunks {
            ChunkPaths { key: "{data.0.items.last().unwrap().key}", data: data.clone(), mask: *mask, width: input.width }
        }
    } }
}

#[test]
#[ignore = "native timing diagnostic; run explicitly with --ignored --nocapture"]
fn compare_chunked_and_run_vdom_replay() {
    use crate::core::{derive::Derived, derive::ViewChoice, doc::DocState};
    use knotwork_core::{Design, GridSource};
    let mut doc = DocState::new(knotwork_format::Document::new(
        Design::grid(GridSource::new(20, 20)),
        knotwork_geom::Style::default(),
    ));
    let mut d = Derived::default();
    let mut cache = ChunkCache::default();
    let mut inputs = Vec::new();
    // The largest group is the over-pass layer where chunk-boundary churn
    // previously remounted unchanged paths. Precompute to exclude derivation.
    for state in [Break::None, Break::Horizontal, Break::Vertical, Break::None] {
        doc.document.design.set_break(Pivot::new(2, 1), state).unwrap();
        doc.design_rev += 1;
        d.derive_sync(&doc, ViewChoice::Finished);
        let lr = &d.lists.as_ref().unwrap().main;
        let (_, chunks) = draw_runs(lr, None, false, &mut cache)
            .into_iter()
            .max_by_key(|(_, cs)| cs.iter().map(|(_, d, _)| d.items.len()).sum::<usize>())
            .unwrap();
        inputs.push(RunInput { chunks: chunks.into_iter().map(|(_, d, m)| (Shared(d), m)).collect(), width: None });
    }
    for (name, root) in [("chunked", chunked_run_root as fn(Seed<RunInput>) -> Element), ("run", run_root)] {
        let mut h = Harness::new(root, inputs[0].clone());
        let start = std::time::Instant::now();
        let mut loads = 0;
        let mut attrs = 0;
        for _ in 0..30 {
            for input in &inputs[1..] {
                let edits = h.update(|v| *v = input.clone());
                loads += edits.edits.iter().filter(|e| matches!(e, Mutation::LoadTemplate { .. })).count();
                attrs += edits.edits.iter().filter(|e| matches!(e, Mutation::SetAttribute { .. })).count();
            }
        }
        eprintln!(
            "{name}: 90 precomputed VDOM updates {:.2} ms, loads={loads}, attrs={attrs}",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}

#[test]
fn run_paths_retain_nodes_across_chunk_boundaries_and_patch_live_ids() {
    let mut h =
        Harness::new(run_root, RunInput { chunks: vec![(items(&[1, 2]), 3), (items(&[3, 4]), 3)], width: None });
    let before = h.paths();
    let edits = h.update(|v| {
        v.chunks = vec![(items(&[1]), 1), (items(&[4, 2, 3]), 7)];
        Rc::make_mut(&mut v.chunks[1].0.0).items[1].id = Some("crossing-renumbered".into());
    });
    let after = h.paths();
    assert_eq!(after.iter().map(|p| p.0).collect::<Vec<_>>(), [0, 3, 1, 2].map(|i| before[i].0));
    assert_eq!(after[2].1["id"], "crossing-renumbered");
    assert!(!edits.edits.iter().any(|e| matches!(e, Mutation::LoadTemplate { .. } | Mutation::Remove { .. })));
    let writes: Vec<_> = edits.edits.iter().filter(|e| matches!(e, Mutation::SetAttribute { .. })).collect();
    assert_eq!(writes.len(), 1);
    assert!(matches!(writes[0], Mutation::SetAttribute { name: "id", id, .. } if *id == before[1].0));
    h.update(|v| v.chunks[1].1 = 5);
    assert_eq!(h.paths().iter().map(|p| p.0).collect::<Vec<_>>(), [0, 3, 2].map(|i| before[i].0));
    let edits = h.update(|v| v.chunks[1].1 = 7);
    assert_eq!(h.paths()[2].1["id"], "crossing-renumbered");
    // A masked item is absent from the retained node cache, not kept forever.
    assert_eq!(edits.edits.iter().filter(|e| matches!(e, Mutation::LoadTemplate { .. })).count(), 1);
}

#[test]
fn run_paths_verify_colliding_keys_and_keep_duplicate_siblings() {
    let mut h = Harness::new(run_root, RunInput { chunks: vec![(items(&[1]), 1), (items(&[1]), 1)], width: None });
    let before = h.paths();
    assert_eq!(before.len(), 2);
    assert_ne!(before[0].0, before[1].0);
    h.update(|v| {
        let item = &mut Rc::make_mut(&mut v.chunks[1].0.0).items[0];
        item.d = "M9 0L9 1".into();
        item.paint.stroke = Some(Rgba(255, 0, 0, 255));
    });
    let after = h.paths();
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].1["d"], "M9 0L9 1");
    assert_eq!(after[1].1["stroke"], "#ff0000");
}

#[test]
fn run_paint_transitions_and_width_match_svg_writer() {
    let mut h = Harness::new(run_root, RunInput { chunks: vec![(items(&[1]), 1)], width: None });
    paint_transitions(&mut h, |v, paint| Rc::make_mut(&mut v.chunks[0].0.0).items[0].paint = paint);
    h.update(|v| {
        Rc::make_mut(&mut v.chunks[0].0.0).items[0].paint.linejoin = knotwork_render::LineJoin::Miter;
        v.width = Some(3.0);
    });
    let path = &h.paths()[0].1;
    let mut expected = BTreeMap::from([("id".into(), "item-1".into()), ("d".into(), "M1 0L1 1".into())]);
    let mut paint = ResolvedPaint::stroke(Rgba::BLACK, 3.0, LineCap::Butt);
    paint.linejoin = knotwork_render::LineJoin::Miter;
    expected.extend(paint_attrs(&paint, false).into_iter().map(|(k, v)| (k.into(), v)));
    assert_eq!(path, &expected, "static template paint equals the SVG writer, including miter limit");
    h.update(|v| v.width = None);
    assert_eq!(h.paths()[0].1["stroke-width"], "0.5");
}

#[test]
fn run_paths_match_fresh_geometry_attributes_and_raster_after_break_cycle() {
    use crate::core::{derive::Derived, derive::ViewChoice, doc::DocState};
    use knotwork_core::{Design, GridSource};
    let mut doc = DocState::new(knotwork_format::Document::new(
        Design::grid(GridSource::new(20, 20)),
        knotwork_geom::Style::default(),
    ));
    let mut derived = Derived::default();
    let mut h = Harness::new(run_root, RunInput { chunks: vec![], width: None });
    for state in [Break::None, Break::Horizontal, Break::Vertical, Break::None] {
        doc.document.design.set_break(Pivot::new(2, 1), state).unwrap();
        doc.design_rev += 1;
        derived.derive_sync(&doc, ViewChoice::Finished);
        let lists = derived.lists.as_ref().unwrap();
        let lr = &lists.main;
        let mut cache = ChunkCache::default();
        let chunks = draw_runs(lr, None, false, &mut cache)
            .into_iter()
            .flat_map(|(_, chunks)| chunks.into_iter().map(|(_, data, mask)| (Shared(data), mask)))
            .collect();
        h.update(|v| v.chunks = chunks);
        let paths = h.paths();
        assert_eq!(paths.len(), lr.list.len());
        let mut expected = String::new();
        let mut actual = String::new();
        for ((_, attrs), item) in paths.iter().zip(&lr.list.to_display_list().items) {
            let mut wanted: BTreeMap<String, String> =
                paint_attrs(&item.paint, false).into_iter().map(|(k, v)| (k.into(), v)).collect();
            wanted.insert("d".into(), item.d.clone());
            if let Some(id) = &item.id {
                wanted.insert("id".into(), id.clone());
            }
            assert_eq!(attrs, &wanted, "{state:?}: exact geometry, paint and current ID in list order");
            for (dst, attributes) in [(&mut actual, attrs), (&mut expected, &wanted)] {
                dst.push_str("<path");
                for (key, value) in attributes {
                    dst.push_str(&format!(" {key}=\"{value}\""));
                }
                dst.push_str("/>");
            }
        }
        // Independently derive fresh geometry and IDs. Palette colours are
        // history-dependent, so their exactness is checked against the current
        // DisplayList above, rather than a newly assigned palette.
        let mut fresh = Derived::default();
        fresh.derive_sync(&doc, ViewChoice::Finished);
        let fresh_items = &fresh.lists.as_ref().unwrap().main.list.to_display_list().items;
        assert_eq!(lr.list.len(), fresh_items.len());
        for (item, fresh) in lr.list.to_display_list().items.iter().zip(fresh_items) {
            assert_eq!(item.d, fresh.d, "fresh geometry");
            assert_eq!(item.id, fresh.id, "fresh IDs");
        }
        let svg = |paths: &str| {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"600\" viewBox=\"0 0 {} {}\">{paths}</svg>",
                lr.list.header().size.width,
                lr.list.header().size.height
            )
        };
        let options = knotwork_render::RasterOptions::default();
        let a = knotwork_render::svg_to_image(&svg(&actual), &options).unwrap();
        let b = knotwork_render::svg_to_image(&svg(&expected), &options).unwrap();
        assert_eq!(a.data, b.data, "{state:?}: exact raster");
    }
}

#[test]
fn run_cache_reuses_vnodes_without_reformatting_unchanged_paths() {
    let mut cache = RunNodes::default();
    let first = cache.render(&[(items(&[1, 2]), 3), (items(&[3]), 1)], None);
    let mut changed = items(&[1, 2, 3]);
    Rc::make_mut(&mut changed.0).items[1].id = Some("new-crossing-id".into());
    let second = cache.render(&[(changed, 7)], None);
    assert_eq!(first[0], second[0], "pointer-identical VNode skips Dioxus diff");
    assert_eq!(first[2], second[2], "unchanged path crossing chunk boundary skips Dioxus diff");
    assert_ne!(first[1], second[1], "live ID change must reach Dioxus");
    assert_eq!(cache.nodes.len(), 3);
    cache.render(&[(items(&[1]), 1)], None);
    assert_eq!(cache.nodes.len(), 1, "no historical path cache retention");
}

fn items(keys: &[u64]) -> Shared<ChunkData> {
    Shared(Rc::new(ChunkData {
        items: keys
            .iter()
            .map(|&key| ChunkItem {
                key,
                ordinal: None,
                id: Some(format!("item-{key}")),
                d: format!("M{key} 0L{key} 1"),
                paint: ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt),
            })
            .collect(),
    }))
}

fn runs_root(seed: Seed<Shared<ListRuns>>) -> Element {
    let value = use_signal(|| seed.value);
    *seed.out.borrow_mut() = Some(value);
    let cache = use_hook(|| Rc::new(RefCell::new(ChunkCache::default())));
    let lr = value();
    let runs = draw_runs(&lr.0, None, false, &mut cache.borrow_mut());
    rsx! {
        svg {
            for (r, chunks) in runs {
                g { key: "{lr.0.chunks().runs[r].key}",
                    for (key, data, mask) in chunks {
                        ChunkPaths { key: "{key}", data: Shared(data), mask, width: None }
                    }
                }
            }
        }
    }
}

#[test]
fn changed_chunk_start_retains_trailing_paths_and_patches_ids() {
    use crate::core::chunks::{CHUNK_TARGET, item_key};
    let lists = pattern_lists(ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt));
    let mut list = lists.0.main.list.to_display_list();
    let mut sample = list.items[0].clone();
    sample.group = Some("pass-test".into());
    // Choose content with two non-boundary starts and a common end anchor.
    let mut nonanchors = Vec::new();
    let mut anchor = None;
    for i in 0..1000 {
        sample.d = format!("M{i} 0L{i} 1");
        sample.id = Some(format!("path-{i}"));
        if item_key(&sample).is_multiple_of(CHUNK_TARGET) {
            anchor = Some(sample.clone());
        } else {
            nonanchors.push(sample.clone());
        }
        if nonanchors.len() >= 3 && anchor.is_some() {
            break;
        }
    }
    list.items = vec![nonanchors[0].clone(), nonanchors[1].clone(), anchor.unwrap()];
    let mut h = Harness::new(runs_root, Shared(Rc::new(ListRuns::new(list.clone()))));
    let before = h.paths();
    list.items[0] = nonanchors[2].clone();
    list.items[1].id = Some("crossing-renumbered".into());
    let edits = h.update(|v| *v = Shared(Rc::new(ListRuns::new(list.clone()))));
    let after = h.paths();
    assert_eq!(after[1].0, before[1].0, "unchanged middle path survives a changed chunk start");
    assert_eq!(after[2].0, before[2].0, "end anchor survives a changed chunk start");
    assert_eq!(after[1].1["id"], "crossing-renumbered");
    assert_eq!(after[0].1["d"], list.items[0].d);
    assert_eq!(edits.edits.iter().filter(|e| matches!(e, Mutation::LoadTemplate { .. })).count(), 1);
    let retained_writes: Vec<_> = edits
        .edits
        .iter()
        .filter(|e| matches!(e, Mutation::SetAttribute { id, .. } if *id == before[1].0 || *id == before[2].0))
        .collect();
    assert_eq!(
        retained_writes,
        vec![&Mutation::SetAttribute {
            name: "id",
            ns: None,
            value: AttributeValue::Text("crossing-renumbered".into()),
            id: before[1].0,
        }]
    );
    let edits = h.update(|v| {
        list.items.remove(0);
        *v = Shared(Rc::new(ListRuns::new(list.clone())));
    });
    assert_eq!(h.paths().iter().map(|p| p.0).collect::<Vec<_>>(), vec![before[1].0, before[2].0]);
    assert!(edits.edits.iter().all(|e| !matches!(e, Mutation::LoadTemplate { .. } | Mutation::SetAttribute { .. })));
}

#[test]
fn chunk_paths_retain_nodes_on_removal_reorder_mask_and_id_change() {
    let mut h = Harness::new(chunk_root, ChunkInput { data: items(&[1, 2, 3, 4]), mask: 15, width: None });
    let initial = h.paths();
    let ids: Vec<_> = initial.iter().map(|(id, _)| *id).collect();
    for (keys, mask, retained) in
        [(vec![1, 3, 4], 7, vec![0, 2, 3]), (vec![4, 1, 3], 7, vec![3, 0, 2]), (vec![4, 1, 3], 5, vec![3, 2])]
    {
        let edits = h.update(|v| {
            v.data = items(&keys);
            v.mask = mask;
        });
        let paths = h.paths();
        assert_eq!(
            paths.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            retained.iter().map(|i| ids[*i]).collect::<Vec<_>>(),
            "retained nodes for {keys:?}, mask {mask}"
        );
        for ((_, attrs), i) in paths.iter().zip(retained) {
            assert_eq!(attrs, &initial[i].1, "path order and content");
        }
        assert!(
            edits.edits.iter().all(|e| !matches!(e, Mutation::LoadTemplate { .. } | Mutation::SetAttribute { .. })),
            "unchanged paths need no creation or attribute writes: {:?}",
            edits.edits
        );
    }

    let edits = h.update(|v| {
        Rc::make_mut(&mut v.data.0).items[2].id = Some("crossing-renumbered".into());
    });
    assert_eq!(h.paths().iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![ids[3], ids[2]]);
    assert_eq!(
        edits.edits,
        vec![Mutation::SetAttribute {
            name: "id",
            ns: None,
            value: AttributeValue::Text("crossing-renumbered".into()),
            id: ids[2],
        }]
    );

    // Revealing a culled item may create that item, but must retain its visible siblings.
    let edits = h.update(|v| v.mask = 7);
    let paths = h.paths();
    assert_eq!(paths[0].0, ids[3]);
    assert_eq!(paths[2].0, ids[2]);
    assert_eq!(paths[1].1["id"], "item-1");
    assert!(
        edits.edits.iter().all(|e| !matches!(e, Mutation::SetAttribute { id, .. } if *id == ids[3] || *id == ids[2]))
    );
}

fn pattern_root(seed: Seed<Shared<Lists>>) -> Element {
    let value = use_signal(|| seed.value);
    *seed.out.borrow_mut() = Some(value);
    rsx! { svg { PatternDefs { lists: value() } } }
}

fn pattern_lists(paint: ResolvedPaint) -> Shared<Lists> {
    use crate::core::{derive::Derived, derive::ViewChoice, doc::DocState};
    use knotwork_core::{Design, GridSource};
    use knotwork_format::Document;
    let doc = DocState::new(Document::new(Design::grid(GridSource::new(2, 3)), knotwork_geom::Style::default()));
    let mut derived = Derived::default();
    derived.derive_sync(&doc, ViewChoice::Finished);
    let mut lists = derived.lists.unwrap();
    let mut main = lists.main.list.to_display_list();
    main.defs = vec![PatternDef { id: "pattern-test".into(), tile_mm: 2.0, shapes: vec![("M1 0L1 1".into(), paint)] }];
    Rc::make_mut(&mut lists).main = ListRuns::new(main);
    Shared(lists)
}

/// Apply actual renderer attribute mutations, rather than asking SSR to render
/// the new VDOM (which cannot detect a bad removal in the mutation stream).
fn check_paint_update<T: Clone + 'static>(h: &mut Harness<T>, update: impl FnOnce(&mut T), expected: &[(&str, &str)]) {
    let before = h.paths();
    assert_eq!(before.len(), 1);
    let (id, mut applied) = before[0].clone();
    let mut wanted = applied.clone();
    wanted.retain(|name, _| name == "id" || name == "d");
    wanted.extend(expected.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    let mut expected_writes = Vec::new();
    for (name, value) in &wanted {
        if applied.get(name) != Some(value) {
            expected_writes.push((name.clone(), Some(value.clone())));
        }
    }
    for name in applied.keys() {
        if !wanted.contains_key(name) {
            expected_writes.push((name.clone(), None));
        }
    }
    expected_writes.sort();
    let edits = h.update(update);
    let after = h.paths();
    assert_eq!(after[0].0, id, "paint updates retain the path");
    let mut writes = Vec::new();
    for edit in edits.edits {
        match edit {
            Mutation::SetAttribute { id: target, name, ns: None, value } => {
                assert_eq!(target, id);
                let value = match value {
                    AttributeValue::Text(value) => {
                        applied.insert(name.into(), value.clone());
                        Some(value)
                    }
                    AttributeValue::None => {
                        applied.remove(name);
                        None
                    }
                    other => panic!("unexpected SVG value {other:?}"),
                };
                writes.push((name.to_string(), value));
            }
            other => panic!("paint update must only patch attributes: {other:?}"),
        }
    }
    assert_eq!(applied, wanted, "applied SVG attributes equal the intended paint");
    assert_eq!(after[0].1, wanted, "VDOM agrees with applied attributes");
    writes.sort();
    assert_eq!(writes, expected_writes, "only changed attributes are written; no redundant paint/d/id writes");
}

fn paint_transitions<T: Clone + 'static>(h: &mut Harness<T>, set: impl Fn(&mut T, ResolvedPaint)) {
    let stroke = ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt);
    let plain = [
        ("fill", "none"),
        ("stroke", "#000000"),
        ("stroke-width", "0.5"),
        ("stroke-linecap", "butt"),
        ("stroke-linejoin", "round"),
    ];
    let dashed = ResolvedPaint { dash: Some(vec![1.0, 2.0]), opacity: 0.5, ..stroke.clone() };
    let mut expected = plain.to_vec();
    expected.extend([("stroke-dasharray", "1 2"), ("opacity", "0.5")]);
    check_paint_update(h, |v| set(v, dashed), &expected);
    let translucent = ResolvedPaint { opacity: 0.5, ..stroke.clone() };
    let mut expected = plain.to_vec();
    expected.push(("opacity", "0.5"));
    check_paint_update(h, |v| set(v, translucent), &expected);
    check_paint_update(h, |v| set(v, stroke.clone()), &plain);

    let fill = ResolvedPaint {
        fill: Some(Rgba(255, 0, 0, 128)),
        fill_rule: FillRule::EvenOdd,
        opacity: 1.0,
        ..ResolvedPaint::default()
    };
    check_paint_update(
        h,
        |v| set(v, fill.clone()),
        &[("fill", "#ff0000"), ("fill-opacity", "0.502"), ("fill-rule", "evenodd")],
    );
    let patterned = ResolvedPaint { pattern: Some("pattern-ribbon".into()), ..fill.clone() };
    check_paint_update(h, |v| set(v, patterned), &[("fill", "url(#pattern-ribbon)"), ("fill-rule", "evenodd")]);
    check_paint_update(
        h,
        |v| set(v, fill),
        &[("fill", "#ff0000"), ("fill-opacity", "0.502"), ("fill-rule", "evenodd")],
    );
    let patterned = ResolvedPaint { pattern: Some("pattern-ribbon".into()), ..stroke.clone() };
    let mut expected = plain.to_vec();
    expected[1] = ("stroke", "url(#pattern-ribbon)");
    check_paint_update(h, |v| set(v, patterned), &expected);
    check_paint_update(h, |v| set(v, stroke), &plain);
}

#[test]
fn chunk_paint_transitions_patch_only_changed_attributes() {
    let mut h = Harness::new(chunk_root, ChunkInput { data: items(&[1]), mask: 1, width: None });
    // Keep the supplied render key fixed to exercise attribute diffing itself.
    // Production content/chunk identity is deliberately outside this seam.
    paint_transitions(&mut h, |v, paint| Rc::make_mut(&mut v.data.0).items[0].paint = paint);
    check_paint_update(
        &mut h,
        |v| v.width = Some(3.0),
        &[
            ("fill", "none"),
            ("stroke", "#000000"),
            ("stroke-width", "3"),
            ("stroke-linecap", "butt"),
            ("stroke-linejoin", "round"),
        ],
    );
    check_paint_update(
        &mut h,
        |v| v.width = None,
        &[
            ("fill", "none"),
            ("stroke", "#000000"),
            ("stroke-width", "0.5"),
            ("stroke-linecap", "butt"),
            ("stroke-linejoin", "round"),
        ],
    );
}

#[test]
fn pattern_paint_transitions_patch_only_changed_attributes() {
    let mut h = Harness::new(pattern_root, pattern_lists(ResolvedPaint::stroke(Rgba::BLACK, 0.5, LineCap::Butt)));
    paint_transitions(&mut h, |v, paint| {
        let mut list = v.0.main.list.to_display_list();
        list.defs[0].shapes[0].1 = paint;
        Rc::make_mut(&mut v.0).main = ListRuns::new(list);
    });
}
#[test]
fn batched_pivot_dots_preserve_every_circle_and_rounded_bounds() {
    use knotwork_geom::kurbo::{BezPath, Shape};
    let dots: Vec<_> = (0..137).map(|i| (i, 1, P2::new(i as f64 * 0.12345, -0.12345))).collect();
    let paths = pivot_dot_paths(&dots, 0.23456);
    assert_eq!(paths.len(), 3);
    assert_eq!(paths.iter().map(|d| d.matches('M').count()).sum::<usize>(), dots.len());
    for (chunk, d) in dots.chunks(64).zip(paths) {
        let bounds = BezPath::from_svg(&d).unwrap().bounding_box();
        let first = num(chunk.first().unwrap().2.x).parse::<f64>().unwrap();
        let last = num(chunk.last().unwrap().2.x).parse::<f64>().unwrap();
        assert!((bounds.x0 - (first - 0.235)).abs() < 1e-9);
        assert!((bounds.x1 - (last + 0.235)).abs() < 1e-9);
        // SVG arcs are converted to cubic Béziers by the independent parser.
        assert!((bounds.y0 - (-0.123 - 0.235)).abs() < 0.0001, "{bounds:?}");
        assert!((bounds.y1 - (-0.123 + 0.235)).abs() < 0.0001, "{bounds:?}");
    }
}
