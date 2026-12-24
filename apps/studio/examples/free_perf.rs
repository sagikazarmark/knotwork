//! Native Free graph workflow probes, matching perf-workflows-model.ts.
//! cargo run --release -p knotwork-studio --no-default-features --example free_perf -- 40
use std::hint::black_box;
use std::time::Instant;

use knotwork_core::{Design, FreeSource, FreeVertexId};
use knotwork_format::Document;
use knotwork_geom::{GeometryMode, LayoutBuilder, LayoutOptions, Purpose, Style};
use knotwork_studio::core::{
    cursor::Dir,
    derive::{Derived, ViewChoice},
    free::{self, FreeHit},
    geometry::P2,
    lifecycle::load_document,
    state::{KeyName, Session},
};

fn measure<T>(name: &str, mut f: impl FnMut() -> T) {
    let mut times = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        let result = black_box(f());
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        drop(result);
    }
    times.sort_by(f64::total_cmp);
    println!("{name:24} median {:9.3} ms min {:9.3} max {:9.3}", times[3], times[0], times[6]);
}

// Original move guard retained for same-process before/after measurements.
fn original_move_conflict(g: &FreeSource, id: FreeVertexId, to: P2) -> Option<free::Refusal> {
    if !g.vertices.contains_key(&id) {
        return Some(free::Refusal::Missing);
    }
    for (k, v) in &g.vertices {
        if *k != id && to.dist(P2::new(v.pos[0], v.pos[1])) < free::MIN_VERTEX_GAP_MM {
            return Some(free::Refusal::TooClose);
        }
    }
    let mut moved = g.clone();
    moved.vertices.get_mut(&id).unwrap().pos = [to.x, to.y];
    for e in moved.edges.values() {
        if e.a != id
            && e.b != id
            && let Some(p) = free::edge_polyline(&moved, e)
            && free::dist_to_polyline(to, &p) < free::ON_EDGE_MM
        {
            return Some(free::Refusal::ThroughVertex);
        }
    }
    for (eid, e) in &moved.edges {
        if (e.a == id || e.b == id)
            && let Some(r) = free::edge_conflict(&moved, e.a, e.b, e.bend, Some(*eid))
        {
            return Some(r);
        }
    }
    None
}

fn main() {
    let side: u32 = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(40);
    let mut graph = FreeSource::new();
    for y in 0..side {
        for x in 0..side {
            graph.add_vertex([25.0 + f64::from(x) * 10.0, 25.0 + f64::from(y) * 10.0]);
        }
    }
    for y in 0..side {
        for x in 0..side {
            let a = FreeVertexId(y * side + x);
            if x + 1 < side {
                graph.add_edge(a, FreeVertexId(a.0 + 1));
            }
            if y + 1 < side {
                graph.add_edge(a, FreeVertexId(a.0 + side));
            }
        }
    }
    println!(
        "Free {side}×{side}: {} vertices, {} edges; default Style; no underlay",
        graph.vertices.len(),
        graph.edges.len()
    );
    let doc = Document::new(Design::free(graph), Style::default());
    let bytes = knotwork_format::write(&doc, knotwork_format::Layout::Canonical).unwrap();
    let graph = free::free(&doc.design).unwrap();
    measure("parse", || knotwork_format::parse(&bytes).unwrap());
    measure("Document clone", || doc.clone());
    measure("Session new (+clone)", || Session::new(doc.clone()));
    let mut session = Session::new(doc.clone());
    measure("Session clone", || session.clone());
    measure("load_document (+clone)", || load_document(&mut session, doc.clone()));
    measure("original move_conflict", || original_move_conflict(graph, FreeVertexId(0), P2::new(26.0, 25.0)));
    measure("move_conflict", || free::move_conflict(graph, FreeVertexId(0), P2::new(26.0, 25.0)));
    measure("original 200 guards", || {
        for i in 1..=200 {
            assert_eq!(original_move_conflict(graph, FreeVertexId(0), P2::new(25.0 - f64::from(i) * 0.5, 25.0)), None);
        }
    });
    measure("200 drag guards", || {
        let mut guard = free::MoveGuard::new(graph, FreeVertexId(0));
        for i in 1..=200 {
            assert_eq!(guard.check(P2::new(25.0 - f64::from(i) * 0.5, 25.0)), None);
        }
    });
    measure("layout_conflict", || free::layout_conflict(graph));
    measure("scaffold", || doc.design.scaffold().unwrap());
    measure("weave", || doc.design.weave().unwrap());
    session.editor.free_focus = Some(FreeHit::Vertex(FreeVertexId(0)));
    measure("keyboard move + undo", || {
        session.key(KeyName::Nav(Dir::Right), Default::default(), None, 0.0);
        session.act(knotwork_studio::core::state::Action::Undo, None, 1.0);
    });
    let mut derived = Derived::default();
    measure("derive fresh", || {
        let mut d = Derived::default();
        d.derive_sync(&session.doc, ViewChoice::Finished);
        d
    });
    derived.derive_sync(&session.doc, ViewChoice::Finished);
    measure("move + derive + undo", || {
        session.key(KeyName::Nav(Dir::Right), Default::default(), None, 0.0);
        derived.derive_sync(&session.doc, ViewChoice::Finished);
        session.act(knotwork_studio::core::state::Action::Undo, None, 1.0);
        derived.derive_sync(&session.doc, ViewChoice::Finished);
    });
    let knot = doc.design.weave().unwrap();
    let opts = LayoutOptions { mode: Some(GeometryMode::Painted), ..Default::default() };
    for budget in [1, knotwork_studio::core::derive::LAYOUT_BUDGET] {
        let mut layout = LayoutBuilder::new(&knot, &doc.design, &doc.style, Purpose::Screen, &opts).unwrap();
        let mut phases = std::collections::BTreeMap::<_, (f64, f64)>::new();
        loop {
            let phase = layout.phase_name();
            let start = Instant::now();
            let progress = layout.step(budget);
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            let entry = phases.entry(phase).or_default();
            entry.0 += ms;
            entry.1 = entry.1.max(ms);
            if progress.is_finished() {
                break;
            }
        }
        layout.finish().unwrap();
        println!("layout step({budget}) total/max ms by starting phase: {phases:?}");
    }
}
