//! Paired native full derivation: cold versus retained reach inputs.
//! `cargo run --release -p knotwork-studio --no-default-features --example layout_reuse_perf -- 20 20 12`
//! Both sides use the real app chain; cold clears only the reach snapshot.
//! Append `browser-walk` for distinct Horizontal Breaks at (6 + 2i, 3).
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::{
    derive::{Derived, ViewChoice},
    doc::DocState,
    ops::Op,
};
use std::time::Instant;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let cols = args.get(1).map_or(20, |v| v.parse().unwrap());
    let rows = args.get(2).map_or(cols, |v| v.parse().unwrap());
    let reps: usize = args.get(3).map_or(12, |v| v.parse().unwrap());
    let browser_walk = args.get(4).is_some_and(|s| s == "browser-walk");
    assert!(cols >= 2 && rows >= 1 && reps > 0);
    assert!(!browser_walk || (rows >= 2 && reps as u32 + 2 < cols));
    let mut doc = DocState::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
    let (mut cold, mut warm) = (Derived::default(), Derived::default());
    let (mut cold_ms, mut warm_ms) = (Vec::new(), Vec::new());
    for i in 0..=reps {
        let b = if browser_walk && i > 0 {
            Break::Horizontal
        } else {
            [Break::None, Break::Horizontal, Break::Vertical][i % 3]
        };
        let pivot = if browser_walk { Pivot::new(4 + 2 * i as i32, 3) } else { Pivot::new(2, 1) };
        let op = Op::set_breaks(doc.design(), [(pivot, b)]).unwrap();
        doc.apply(&op).unwrap();
        cold.layout_reuse = None;
        let derive = |d: &mut Derived| {
            let started = Instant::now();
            d.derive_sync(&doc, ViewChoice::Finished);
            started.elapsed().as_secs_f64() * 1000.0
        };
        let (c, w) = if i % 2 == 0 {
            let c = derive(&mut cold);
            (c, derive(&mut warm))
        } else {
            let w = derive(&mut warm);
            (derive(&mut cold), w)
        };
        assert_eq!(cold.scene, warm.scene);
        assert_eq!(cold.lists, warm.lists);
        println!("{i}: cold={c:.3} warm={w:.3} {:?}", warm.layout_reuse_stats);
        if i > 0 {
            cold_ms.push(c);
            warm_ms.push(w);
        }
        cold.trash.borrow_mut().collect(usize::MAX);
        warm.trash.borrow_mut().collect(usize::MAX);
    }
    cold_ms.sort_by(f64::total_cmp);
    warm_ms.sort_by(f64::total_cmp);
    println!("{cols}x{rows}: cold median={:.3} warm median={:.3}", cold_ms[reps / 2], warm_ms[reps / 2]);
}
