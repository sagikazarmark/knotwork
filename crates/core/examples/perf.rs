//! Times `scaffold + weave` on a large Plait (target: 1000×1000 < 1 s native).
use std::time::Instant;

use knotwork_core::{Break, Design, GridSource, Pivot};

fn main() {
    let n: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
    let d = Design::grid(GridSource::new(n, n));
    let t = Instant::now();
    let k = d.weave().unwrap();
    println!(
        "{n}x{n}: {} strands, {} crossings, {} regions in {:?}",
        k.strands().len(),
        k.crossings().len(),
        k.regions().len(),
        t.elapsed()
    );
    let d = Design::grid(GridSource::new(20, 20));
    let k = d.weave().unwrap();
    let t = Instant::now();
    for _ in 0..1000 {
        d.toggle_break(&k, Pivot::new(10, 11), Break::Horizontal).unwrap();
    }
    println!("toggle_break 20x20: {:?} each", t.elapsed() / 1000);
}
