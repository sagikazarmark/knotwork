//! Native FreeOverlay mount/update probe. Only this overlay is mounted;
//! Ctl's scheduled startup work can advance during update processing, so timings
//! include that work (keep the same harness for before/after comparisons).
//! Run with --no-default-features. Optional argument: hover, move, clone, vnode-clone.
//! Valgrind --tool=memcheck --leak-check=no reports actual allocator traffic.
use std::{cell::RefCell, hint::black_box, rc::Rc, time::Instant};

use dioxus::core::{DynamicNode, Mutation, Mutations, TemplateNode, VNode};
use dioxus::prelude::*;
use knotwork_core::{Design, FreeSource, FreeVertexId};
use knotwork_studio::core::{free::FreeHit, free_tool::Hit, geometry::P2, state::Session};
use knotwork_studio::ui::{ctl::Ctl, free::FreeOverlay};

fn fixture() -> Session {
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
    let mut s = Session::new(knotwork_format::Document::new(Design::free(g), Default::default()));
    s.editor.viewport.centre = P2::new(220.0, 220.0);
    s.editor.viewport.zoom = 0.35;
    s.editor.viewport.size_px = P2::new(800.0, 600.0);
    s
}

fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
    let ctl = use_context_provider(|| Ctl::new(fixture()));
    *out.borrow_mut() = Some(ctl);
    rsx! { svg { FreeOverlay {} } }
}

fn elements(dom: &VirtualDom, node: &VNode) -> usize {
    fn static_count(n: &TemplateNode) -> usize {
        match n {
            TemplateNode::Element { children, .. } => 1 + children.iter().map(static_count).sum::<usize>(),
            _ => 0,
        }
    }
    node.template.roots.iter().map(static_count).sum::<usize>()
        + node
            .dynamic_nodes
            .iter()
            .enumerate()
            .map(|(i, n)| match n {
                DynamicNode::Component(c) => elements(dom, c.mounted_scope(i, node, dom).unwrap().root_node()),
                DynamicNode::Fragment(ns) => ns.iter().map(|n| elements(dom, n)).sum(),
                _ => 0,
            })
            .sum::<usize>()
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let samples: u32 = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(100);
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, out.clone());
    let start = Instant::now();
    dom.rebuild_in_place();
    println!(
        "mount {:.3} ms; elements {}",
        start.elapsed().as_secs_f64() * 1000.0,
        elements(&dom, dom.base_scope().root_node())
    );
    let mut ctl = out.borrow().unwrap();
    let start = Instant::now();
    let mut loads = 0;
    let mut attrs = 0;
    for i in 0..samples {
        if mode == "clone" {
            dom.in_runtime(|| drop(black_box(ctl.session.peek().clone())));
        } else if mode == "vnode-clone" {
            drop(black_box(dom.base_scope().root_node().clone()));
        } else if mode == "hover" || mode == "move" {
            dom.in_runtime(|| {
                let mut s = ctl.session.write();
                s.editor.free_focus = Some(FreeHit::Vertex(FreeVertexId(0)));
                if mode == "move" {
                    let knotwork_core::Source::Free(g) = &mut s.doc.document.design.source else { unreachable!() };
                    g.vertices.get_mut(&FreeVertexId(0)).unwrap().pos[0] = 25.0 + (i % 2) as f64;
                    s.doc.design_rev += 1;
                } else {
                    s.editor.hit_hover = Some(Hit::Free(FreeHit::Vertex(FreeVertexId(i % 2))));
                }
            });
            let mut edits = Mutations::default();
            dom.process_events();
            dom.render_immediate(&mut edits);
            loads += edits.edits.iter().filter(|e| matches!(e, Mutation::LoadTemplate { .. })).count();
            attrs += edits.edits.iter().filter(|e| matches!(e, Mutation::SetAttribute { .. })).count();
        }
    }
    println!("{samples} {mode}: {:.3} ms; loads {loads}; attrs {attrs}", start.elapsed().as_secs_f64() * 1000.0);
}
