//! The canvas after edits equals a fresh render of the same state:
//! memoised chunks, content keys and keyed diffs never leave stale or
//! misplaced DOM. Each step drives one `VirtualDom` incrementally (as the app
//! does) and compares its HTML with a new `VirtualDom` built from the same
//! Session and `Derived` (the colour slots are history-dependent, so the fresh
//! render takes them over rather than re-deriving).

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{Mutation, Mutations, NoOpMutations, WriteMutations};
use dioxus::prelude::*;
use knotwork_core::{Design, GridSource};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::cursor::Dir;
use knotwork_studio::core::derive::{Derived, Lod, Stage, ViewChoice};
use knotwork_studio::core::grid_tool::Mods;
use knotwork_studio::core::state::{Action, KeyName, Session};
use knotwork_studio::ui::canvas::Canvas;
use knotwork_studio::ui::ctl::Ctl;

#[derive(Clone)]
struct Seed {
    session: Session,
    derived: Option<Derived>,
    out: Rc<RefCell<Option<Ctl>>>,
}

fn root(seed: Seed) -> Element {
    let ctl = use_context_provider(|| {
        let c = Ctl::new(seed.session.clone());
        if let Some(d) = seed.derived.clone() {
            let mut sig = c.derived;
            sig.set(d);
        }
        c
    });
    use_context_provider(knotwork_platform::Platform::memory);
    *seed.out.borrow_mut() = Some(ctl);
    rsx! { Canvas {} }
}

struct Editor {
    dom: VirtualDom,
    ctl: Ctl,
}

impl Editor {
    fn new(cols: u32, rows: u32) -> Editor {
        let session = Session::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Seed { session, derived: None, out: out.clone() });
        dom.rebuild_in_place();
        let ctl = out.borrow().expect("ctl");
        let mut ed = Editor { dom, ctl };
        ed.act(|c| c.act(Action::CanvasSize(1100.0, 700.0)));
        ed.act(|c| c.act(Action::ZoomFit));
        ed
    }

    /// Runs `f` in the runtime, then lets tasks (slow path, trash) and
    /// renders run until the derivation is idle — including the full-detail
    /// list that follows Skeleton-first lists — and nothing is dirty.
    fn act(&mut self, f: impl FnOnce(Ctl)) {
        self.act_with(f, &mut NoOpMutations);
    }

    fn act_with(&mut self, f: impl FnOnce(Ctl), mutations: &mut impl WriteMutations) {
        let ctl = self.ctl;
        self.dom.in_runtime(|| f(ctl));
        let settled = move || {
            let d = ctl.derived.peek();
            d.stage == Stage::Idle && d.lists.as_ref().is_none_or(|l| l.complete)
        };
        for _ in 0..100_000 {
            self.dom.process_events();
            self.dom.render_immediate(mutations);
            if self.dom.in_runtime(settled) {
                break;
            }
            pollster::block_on(self.dom.wait_for_work());
        }
        assert!(self.dom.in_runtime(settled), "derivation settled");
    }

    fn key(&mut self, k: KeyName) {
        self.act(|c| {
            c.key(k, Mods::default());
        });
    }

    fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }

    /// A fresh render of the current state.
    fn fresh_html(&self) -> String {
        let (session, derived) =
            self.dom.in_runtime(|| (self.ctl.session.peek().clone(), self.ctl.derived.peek().clone()));
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Seed { session, derived: Some(derived), out });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    fn lod(&self) -> Lod {
        self.dom.in_runtime(|| *self.ctl.drawn_lod.peek())
    }

    #[track_caller]
    fn check(&self, what: &str) {
        let (a, b) = (self.html(), self.fresh_html());
        assert!(a.matches("<path").count() > 0, "{what}: paths drawn");
        if a != b {
            let i = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
            let lo = i.saturating_sub(200);
            panic!(
                "{what}: incremental and fresh renders differ at byte {i}\n incremental: …{}…\n fresh:       …{}…",
                &a[lo..(i + 200).min(a.len())],
                &b[lo..(i + 200).min(b.len())]
            );
        }
    }
}

#[test]
fn corner_toggle_mutations_20_by_20() {
    let mut ed = Editor::new(20, 20);
    assert_eq!(ed.lod(), Lod::Full);
    assert_eq!(ed.dom.in_runtime(|| ed.ctl.session.peek().editor.cursor.pivot), knotwork_core::Pivot::new(2, 1));
    for (state, max_loads, max_attrs) in [("Horizontal", 55, 960), ("Vertical", 125, 500), ("None", 130, 1270)] {
        let before = ed.dom.in_runtime(|| ed.ctl.derived.peek().lists.clone().unwrap());
        let mut mutations = Mutations::default();
        ed.act_with(
            |c| {
                c.key(KeyName::Enter, Mods::default());
            },
            &mut mutations,
        );
        let mut attrs = std::collections::BTreeMap::new();
        let mut loads = 0;
        let mut removes = 0;
        let mut replaces = 0;
        for edit in &mutations.edits {
            match edit {
                Mutation::SetAttribute { name, .. } => *attrs.entry(*name).or_insert(0) += 1,
                Mutation::LoadTemplate { .. } => loads += 1,
                Mutation::Remove { .. } => removes += 1,
                Mutation::ReplaceWith { .. } => replaces += 1,
                _ => {}
            }
        }
        // Whole Canvas VDOM counts, including initialization and removals (None),
        // not browser API calls or .strands-only observer records.
        eprintln!("20×20 {state}: loads={loads} removes={removes} replaces={replaces} attributes={attrs:?}");
        // Run-wide keyed paths survive chunk-boundary changes. Before that,
        // the end-anchor chunks needed 100/268/295 template loads and
        // 1463/2137/3028 explicit attribute writes for the same cycle.
        assert!(loads <= max_loads, "{state}: {loads} template loads exceeds {max_loads}");
        assert!(attrs.values().sum::<usize>() <= max_attrs, "{state}: attribute budget {max_attrs}: {attrs:?}");
        let after = ed.dom.in_runtime(|| ed.ctl.derived.peek().lists.clone().unwrap());
        let (old, new) = (before.main.chunks(), after.main.chunks());
        let mut memo_chunks = 0;
        let mut diff_items = 0;
        let mut new_content = 0;
        let mut lost_run = 0;
        let mut lost_span = 0;
        let old_keys: std::collections::HashSet<_> = old.keys.iter().copied().collect();
        for run in &new.runs {
            let prev = old.runs.iter().find(|r| r.key == run.key);
            for span in &new.spans[run.spans.clone()] {
                for key in &new.keys[span.range()] {
                    if !old_keys.contains(key) {
                        new_content += 1;
                    } else if let Some(prev) = prev {
                        if !old.spans[prev.spans.clone()]
                            .iter()
                            .any(|s| s.key == span.key && old.keys[s.range()].contains(key))
                        {
                            lost_span += 1;
                        }
                    } else {
                        lost_run += 1;
                    }
                }
                let memo = prev.is_some_and(|r| {
                    old.spans[r.spans.clone()].iter().any(|s| s.key == span.key && s.hash == span.hash)
                });
                if memo {
                    memo_chunks += 1;
                } else {
                    diff_items += span.end - span.start;
                }
            }
        }
        eprintln!("20×20 {state}: chunks={} memo_chunks={memo_chunks} diff_items={diff_items}", new.spans.len());
        eprintln!("20×20 {state}: new_content={new_content} lost_run={lost_run} lost_span={lost_span}");
        ed.check(state);
    }
}

#[test]
fn toggles_views_and_zoom_render_like_a_fresh_canvas() {
    let mut ed = Editor::new(9, 7);
    ed.check("start");
    assert_eq!(ed.lod(), Lod::Full);
    // The cursor starts at the top-left Pivot: a Break there moves Cusps near
    // the border. Cycle it (None → H → V → None), then walk inwards and toggle.
    for i in 0..3 {
        ed.key(KeyName::Enter);
        ed.check(&format!("border toggle {i}"));
    }
    for (dir, n) in [(Dir::Right, 3), (Dir::Down, 4), (Dir::Right, 5), (Dir::Down, 2)] {
        for _ in 0..n {
            ed.key(KeyName::Nav(dir));
        }
        ed.key(KeyName::Enter);
        ed.check(&format!("toggle after {dir:?}×{n}"));
        ed.key(KeyName::Enter);
        ed.check(&format!("second toggle after {dir:?}×{n}"));
    }
    for view in [ViewChoice::XRay, ViewChoice::Skeleton, ViewChoice::Construction, ViewChoice::Finished] {
        ed.act(|c| c.act(Action::SetView(view)));
        ed.check(&format!("{view:?}"));
        ed.key(KeyName::Enter);
        ed.check(&format!("toggle in {view:?}"));
    }
    // Zoomed out to the Skeleton LOD and back.
    ed.act(|c| c.act(Action::ZoomAbout(knotwork_studio::core::geometry::P2::new(550.0, 350.0), 0.08)));
    assert_eq!(ed.lod(), Lod::Skeleton);
    ed.check("Skeleton LOD");
    ed.key(KeyName::Enter);
    ed.check("toggle at the Skeleton LOD");
    ed.act(|c| c.act(Action::ZoomFit));
    ed.check("fit again");
    // Panned so that culling drops items, then undo a few steps.
    ed.act(|c| c.act(Action::Zoom100));
    ed.act(|c| c.act(Action::PanBy(-300.0, -200.0)));
    ed.check("panned");
    for i in 0..4 {
        ed.act(|c| c.act(Action::Undo));
        ed.check(&format!("undo {i}"));
    }
}

#[test]
fn slow_path_skeleton_first_renders_like_a_fresh_canvas() {
    // 31×31: past the fast path (1 860 Pivots), so toggles run the yielding
    // slow path; zoomed out to the Skeleton LOD they publish Skeleton-first
    // lists, then the full-detail ones.
    let mut ed = Editor::new(31, 31);
    ed.check("start");
    ed.act(|c| c.act(Action::ZoomAbout(knotwork_studio::core::geometry::P2::new(550.0, 350.0), 0.05)));
    assert_eq!(ed.lod(), Lod::Skeleton);
    ed.check("Skeleton LOD");
    for _ in 0..12 {
        ed.key(KeyName::Nav(Dir::Right));
    }
    for i in 0..3 {
        ed.key(KeyName::Enter);
        let complete = ed.dom.in_runtime(|| ed.ctl.derived.peek().lists.as_ref().is_some_and(|l| l.complete));
        assert!(complete, "the full-detail list follows");
        ed.check(&format!("slow toggle {i}"));
    }
    ed.act(|c| c.act(Action::ZoomFit));
    ed.check("fit");
    ed.key(KeyName::Enter);
    ed.check("slow toggle at fit");
}

#[test]
fn indexed_scopes_pan_zoom_and_layer_invalidation_match_fresh_canvas() {
    use knotwork_studio::core::geometry::P2;
    use knotwork_studio::core::layers::LayerId;
    use knotwork_studio::core::state::LayerAction;
    let mut ed = Editor::new(40, 40);
    for (zoom, dx, dy) in
        [(0.1, 0.0, 0.0), (4.0, 0.0, 0.0), (4.0, 300.0, -200.0), (0.15, 0.0, 0.0), (8.0, -600.0, 400.0)]
    {
        ed.act(|c| c.act(Action::ZoomAbout(P2::new(550.0, 350.0), zoom)));
        ed.act(|c| c.act(Action::PanBy(dx, dy)));
        ed.check("indexed pan/zoom");
    }
    for layer in [LayerId::Knot, LayerId::Construction] {
        ed.act(|c| c.act(Action::Layer(LayerAction::Visible(layer, false))));
        ed.act(|c| c.act(Action::PanBy(125.0, -75.0)));
        ed.act(|c| c.act(Action::Layer(LayerAction::Visible(layer, true))));
        ed.check("layer restored after pan");
    }
    ed.key(KeyName::Enter);
    ed.check("indexed list replaced after edit");
    ed.act(|c| c.act(Action::Undo));
    ed.check("indexed list restored after undo");
}
