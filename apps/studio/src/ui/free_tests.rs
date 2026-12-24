//! Free overlay contracts, including the actual native VDOM update boundary.
use super::*;
use crate::core::state::Session;
use crate::ui::ctl::Ctl;
use dioxus::core::{DynamicNode, Mutation, Mutations, VNode};
use knotwork_core::{Design, FreeSource, FreeVertexId, Source};

fn fixture() -> Design {
    let mut g = FreeSource::new();
    for y in 0..40 {
        for x in 0..40 {
            g.add_vertex([25.0 + x as f64 * 10.0, 25.0 + y as f64 * 10.0]);
        }
    }
    for y in 0..40 {
        for x in 0..40 {
            let a = FreeVertexId(y * 40 + x);
            if x < 39 {
                g.add_edge(a, FreeVertexId(a.0 + 1));
            }
            if y < 39 {
                g.add_edge(a, FreeVertexId(a.0 + 40));
            }
        }
    }
    Design::free(g)
}

fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
    let ctl = use_context_provider(|| {
        let mut s = Session::new(knotwork_format::Document::new(fixture(), Default::default()));
        s.editor.viewport.centre = P2::new(220.0, 220.0);
        s.editor.viewport.zoom = 0.35;
        s.editor.viewport.size_px = P2::new(800.0, 600.0);
        // Isolate overlay work: Ctl::new would start the asynchronous Scene job
        // which also fits the viewport while this test is changing it.
        let mut ctl = Ctl::empty();
        ctl.adopt_document(s.doc.document.clone());
        *ctl.session.write() = s;
        ctl
    });
    *out.borrow_mut() = Some(ctl);
    rsx! { svg { FreeOverlay {} } }
}

struct Harness {
    dom: VirtualDom,
    ctl: Ctl,
}
impl Harness {
    fn new() -> Self {
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, out.clone());
        dom.rebuild_in_place();
        let ctl = out.borrow().unwrap();
        Self { dom, ctl }
    }
    fn update(&mut self, f: impl FnOnce(&mut Session)) -> Mutations {
        self.dom.in_runtime(|| f(&mut self.ctl.session.write()));
        let mut edits = Mutations::default();
        for _ in 0..4 {
            self.dom.process_events();
            self.dom.render_immediate(&mut edits);
        }
        edits
    }
    fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }
    // Element clones share VNode storage. Comparing the complete static VNode
    // catches rerender/attribute allocation even when the diff emits no edits.
    fn static_nodes(&self) -> Vec<VNode> {
        fn visit(dom: &VirtualDom, n: &VNode, out: &mut Vec<VNode>) {
            for (i, child) in n.dynamic_nodes.iter().enumerate() {
                match child {
                    DynamicNode::Component(c) => {
                        let node = c.mounted_scope(i, n, dom).unwrap().root_node();
                        if c.name.ends_with("EdgePaths") || c.name.ends_with("VertexPaths") {
                            out.push(node.clone());
                        } else {
                            visit(dom, node, out);
                        }
                    }
                    DynamicNode::Fragment(ns) => {
                        for n in ns {
                            visit(dom, n, out);
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        visit(&self.dom, self.dom.base_scope().root_node(), &mut out);
        out
    }
}

#[test]
fn focused_vertex_edit_retains_unaffected_geometry_and_nodes() {
    let mut design = fixture();
    let before = geometry(&design, &Geometry::default());
    let Source::Free(g) = &mut design.source else { unreachable!() };
    g.vertices.get_mut(&FreeVertexId(0)).unwrap().pos[0] += 1.0;
    let after = geometry(&design, &before);
    assert_ne!(before.edges[0].1.0[0].pts, after.edges[0].1.0[0].pts);
    assert!(before.edges.iter().zip(&after.edges).skip(1).all(|(a, b)| Rc::ptr_eq(&a.1.0, &b.1.0)));
    assert!(before.vertices.iter().zip(&after.vertices).skip(1).all(|(a, b)| Rc::ptr_eq(&a.1.0, &b.1.0)));

    let mut h = Harness::new();
    h.update(|s| s.editor.free_focus = Some(FreeHit::Vertex(FreeVertexId(0))));
    let before = h.static_nodes();
    assert_eq!(before.len(), 123, "49 edge batches, 49 glyph batches, 25 vertex batches");
    let edits = h.update(|s| {
        let Source::Free(g) = &mut s.doc.document.design.source else { unreachable!() };
        g.vertices.get_mut(&FreeVertexId(0)).unwrap().pos[0] += 1.0;
        s.doc.design_rev += 1;
    });
    let after = h.static_nodes();
    assert_eq!(before.iter().zip(&after).filter(|(a, b)| a != b).count(), 3);
    assert!(!edits.edits.iter().any(|e| matches!(e, Mutation::LoadTemplate { .. } | Mutation::Remove { .. })));
    assert!(h.html().contains("data-vertex=\"0\""));
    assert!(h.html().contains("cx=\"26\""));
}

#[test]
fn hover_focus_pointer_and_style_do_not_rebuild_static_paths() {
    let mut h = Harness::new();
    let before = h.static_nodes();
    h.update(|s| {
        s.editor.free_focus = Some(FreeHit::Vertex(FreeVertexId(0)));
        s.editor.hit_hover = Some(Hit::Free(FreeHit::Vertex(FreeVertexId(1))));
        s.editor.chain = Some(FreeVertexId(0));
        s.editor.pointer_mm = Some(P2::new(40.0, 40.0));
        s.doc.style_rev += 1;
    });
    assert!(before == h.static_nodes());
    let html = h.html();
    assert!(html.contains("free-focus") && html.contains("chain-band"));
    assert!(html.contains("data-vertex=\"0\"") && html.contains("data-vertex=\"1\""));
    let edits = h.update(|s| s.editor.pointer_mm = Some(P2::new(45.0, 40.0)));
    assert!(before == h.static_nodes());
    assert_eq!(edits.edits.iter().filter(|e| matches!(e, Mutation::SetAttribute { .. })).count(), 1);
}

#[test]
fn initial_mount_is_bounded_and_viewport_culls_without_losing_focus() {
    let mut h = Harness::new();
    let html = h.html();
    // Each batch has four edge elements or one vertex element, plus wrappers.
    assert!(html.matches('<').count() < 600);
    assert_eq!(html.matches("class=\"free-edges\"").count(), 49);
    assert_eq!(html.matches("class=\"free-vertices\"").count(), 25);
    h.update(|s| {
        s.editor.viewport.zoom = 4.0;
        s.editor.viewport.centre = P2::new(220.0, 220.0);
        s.editor.free_focus = Some(FreeHit::Vertex(FreeVertexId(0)));
    });
    let zoomed = h.html();
    assert!(zoomed.len() < html.len() / 4, "zoomed={}, fitted={}", zoomed.len(), html.len());
    assert!(zoomed.contains("data-vertex=\"0\"") && zoomed.contains("free-focus"));
    h.update(|s| s.editor.viewport.centre = P2::new(25.0, 25.0));
    assert!(h.html().contains("data-vertices=\"0 1"));
    h.update(|s| s.editor.list_offset = P2::new(1000.0, 1000.0));
    assert!(!h.html().contains("class=\"free-edges\""));
    h.update(|s| s.editor.viewport.centre = P2::new(1025.0, 1025.0));
    assert!(h.html().contains("data-vertices=\"0 1"));
}

#[test]
fn bent_parallel_edges_states_pins_and_source_replacement() {
    let mut h = Harness::new();
    h.update(|s| {
        let mut g = FreeSource::new();
        let a = g.add_vertex([200.0, 220.0]);
        let b = g.add_vertex([240.0, 220.0]);
        g.vertices.get_mut(&a).unwrap().pinned = true;
        for (i, state) in
            [EdgeState::Cross, EdgeState::Flip, EdgeState::WallAlong, EdgeState::WallAcross].into_iter().enumerate()
        {
            let id = g.add_edge(a, b);
            let e = g.edges.get_mut(&id).unwrap();
            e.state = state;
            e.bend = (i as i8 % 3) - 1;
        }
        s.doc.replace(knotwork_format::Document::new(Design::free(g), Default::default()));
        s.editor.free_focus = Some(FreeHit::Vertex(a));
    });
    let html = h.html();
    for state in ["cross", "flip", "wall-along", "wall-across"] {
        assert!(html.contains(&format!("data-state=\"{state}\"")));
    }
    assert!(html.contains("data-pinned=\"true\""));
    h.update(|s| {
        let op = free::set_pin(s.doc.design(), FreeVertexId(0), false).unwrap();
        s.doc.apply(&op).unwrap();
    });
    assert!(!h.html().contains("data-pinned=\"true\""));
    h.update(|s| {
        s.doc.replace(knotwork_format::Document::new(
            Design::grid(knotwork_core::GridSource::new(2, 2)),
            Default::default(),
        ))
    });
    assert!(!h.html().contains("free-overlay"));
}

#[test]
fn culling_includes_bent_middle_and_glyph_margin() {
    let e = EdgeDraw {
        id: 0,
        pts: free::polyline(P2::new(-100.0, 0.0), P2::new(100.0, 0.0), 1),
        mid: P2::new(0.0, 25.0),
        dir: P2::new(1.0, 0.0),
        state: EdgeState::Cross,
    };
    assert!(edge_visible(&e, RectMm { x0: -1.0, x1: 1.0, y0: 24.0, y1: 26.0 }));
    let padded = padded_view(RectMm { x0: 0.0, y0: 0.0, x1: 100.0, y1: 100.0 }, P2::new(10.0, 20.0), 1.0);
    assert!(padded.contains(P2::new(-20.0, -30.0)));
}

#[test]
fn hidden_overlay_keeps_artboard_and_restores_targets_immediately() {
    let mut h = Harness::new();
    h.update(|s| {
        s.editor.tool = Tool::Pan;
        s.editor.prefs.grid_overlay = false;
        s.editor.free_focus = Some(FreeHit::Vertex(FreeVertexId(0)));
    });
    let html = h.html();
    assert!(html.contains("class=\"artboard\""));
    assert!(!html.contains("data-vertices=") && !html.contains("data-vertex="));
    h.update(|s| s.editor.tool = Tool::MoveVertex);
    assert!(h.html().contains("data-vertex=\"0\""));
    assert!(h.html().contains("data-vertices=\"0 1"));
}

#[test]
fn delegated_touch_and_mouse_hits_survive_combining_and_culling() {
    use crate::core::grid_tool::{Button, Input, Mods, PointerKind};
    let mut h = Harness::new();
    for pointer in [PointerKind::Mouse, PointerKind::Touch] {
        h.update(|s| {
            s.editor.tool = Tool::Pin;
            // A nonzero list offset must be removed by the canvas hit path.
            s.editor.list_offset = P2::new(1000.0, 1000.0);
            s.editor.viewport.centre = P2::new(1025.0, 1025.0);
            s.editor.viewport.zoom = 4.0;
            let mm = P2::new(1025.0, 1025.0);
            let px = s.editor.viewport.mm_to_px(mm);
            s.pointer(
                Input::Down { px, mm, button: Button::Primary, mods: Mods::default(), pointer, t_ms: 0.0 },
                None,
                None,
                0.0,
            );
            s.pointer(Input::Up { px, mm, mods: Mods::default(), t_ms: 20.0 }, None, None, 20.0);
            assert_eq!(s.editor.free_focus, Some(FreeHit::Vertex(FreeVertexId(0))));
        });
        let pinned = pointer == PointerKind::Mouse;
        assert!(h.html().contains(&format!("data-vertex=\"0\" data-pinned=\"{pinned}\"")));
    }
}

#[test]
fn focused_edge_is_below_unhovered_endpoints_and_pins_with_one_glyph_background() {
    let mut h = Harness::new();
    for state in [EdgeState::Cross, EdgeState::Flip, EdgeState::WallAlong, EdgeState::WallAcross] {
        h.update(|s| {
            let mut g = FreeSource::new();
            let a = g.add_vertex([40.0, 100.0]);
            let b = g.add_vertex([160.0, 100.0]);
            g.vertices.get_mut(&b).unwrap().pinned = true;
            let e = g.add_edge(a, b);
            g.edges.get_mut(&e).unwrap().state = state;
            s.doc.replace(knotwork_format::Document::new(Design::free(g), Default::default()));
            s.editor.viewport.zoom = 25.4 / 96.0; // 1 SVG unit per CSS pixel
            s.editor.viewport.centre = P2::new(100.0, 100.0);
            s.editor.viewport.size_px = P2::new(200.0, 200.0);
            s.editor.list_offset = P2::default();
            s.editor.free_focus = None;
            s.editor.hit_hover = None;
            s.editor.pointer_mm = None;
        });
        let before = h.html();
        let nodes = h.static_nodes();
        h.update(|s| s.editor.free_focus = Some(FreeHit::Edge(knotwork_core::FreeEdgeId(0))));
        let after = h.html();
        assert!(nodes == h.static_nodes(), "focus must retain all static batches");
        assert!(!after.contains("data-vertex="), "neither endpoint is an interaction hit");
        let highlight = after.find("data-edge=\"0\"").unwrap();
        let vertex = after.find("data-vertices=\"0\"").unwrap();
        let pin = after.find("data-vertices=\"1\" data-pinned=\"true\"").unwrap();
        assert!(highlight < vertex && highlight < pin, "both markers paint over the highlighted edge");
        let backgrounds = usize::from(matches!(state, EdgeState::Cross | EdgeState::Flip));
        assert_eq!(after.matches("fill-opacity=\"0.85\"").count(), backgrounds);
        let glyph = highlight + after[highlight..].find("data-edges=\"0\"").unwrap();
        assert!(glyph > highlight && glyph < vertex, "the single static glyph paints over the highlight");

        // Native raster of the actual SSR canvas: exact before/after pixels in
        // the marker interiors, and in the translucent disc away from the × and
        // edge. The old interaction layer tinted the endpoints and doubled the
        // disc alpha; these checks need no browser or new raster dependency.
        let raster = |html: &str| {
            let svg = html.replacen(
                "<svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"200\" viewBox=\"0 0 200 200\"",
                1,
            );
            knotwork_render::svg_to_image(&svg, &knotwork_render::RasterOptions::default()).unwrap()
        };
        let a = raster(&before);
        let b = raster(&after);
        assert_eq!(a.width, 200);
        assert_ne!(a.data, b.data, "focusing really changes the rendered edge");
        for (x0, x1, y0, y1) in [(37, 43, 97, 103), (157, 163, 97, 103), (99, 101, 104, 105)] {
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * 200 + x) * 4;
                    assert_eq!(&a.data[i..i + 4], &b.data[i..i + 4], "{state:?} pixel ({x},{y})");
                }
            }
        }
        h.update(|s| s.editor.hit_hover = Some(Hit::Free(FreeHit::Vertex(FreeVertexId(0)))));
        let html = h.html();
        assert!(
            html.find("data-vertices=\"1\"").unwrap() < html.find("data-vertex=\"0\"").unwrap(),
            "vertex interaction paints after all static markers"
        );
    }
}
