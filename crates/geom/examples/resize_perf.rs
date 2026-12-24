//! Native resize events, including old Scene disposal, Scaffold/Knot creation,
//! layout construction, phase totals/maxima and finish. Not browser latency.
//! `cargo run --release -p knotwork-geom --example resize_perf -- 20 20 200`
//! Optional fourth argument: `open` or `warp`. Every stepped Scene is checked
//! against fresh layout outside the timed event. Budget defaults to 200.
use knotwork_core::{Border, Break, Design, GridSource, Pivot, Side, SideSet};
use knotwork_geom::{Deformation, LayoutBuilder, LayoutOptions, Purpose, SceneDisposal, Style, layout};
use std::{collections::BTreeMap, time::Instant};

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let cols: u32 = args.get(1).map_or(20, |v| v.parse().unwrap());
    let rows: u32 = args.get(2).map_or(cols, |v| v.parse().unwrap());
    let budget: usize = args.get(3).map_or(200, |v| v.parse().unwrap());
    let kind = args.get(4).map_or("closed", String::as_str);
    assert!(cols >= 4 && rows >= 4 && budget > 0);
    let style =
        Style { deformation: (kind == "warp").then_some(Deformation::Arc { bend_deg: 30.0 }), ..Default::default() };
    let opts = LayoutOptions::default();
    let mut previous = None;
    // Two-axis resize, then a smaller retained-grid edit and a return. Keep
    // non-default Breaks so these are edited Sources, not only new Plaits.
    for (cols, rows) in [(4, 4), (cols, 4), (cols, rows), (cols - 1, rows), (cols, rows)] {
        let event = Instant::now();
        let t = Instant::now();
        let mut disposal_max: f64 = 0.0;
        if let Some(old) = previous.take() {
            let mut disposal = SceneDisposal::new(old);
            loop {
                let t = Instant::now();
                let done = disposal.step(budget);
                disposal_max = disposal_max.max(ms(t));
                if done {
                    break;
                }
            }
        }
        let disposal = ms(t);
        let t = Instant::now();
        let mut grid = GridSource::new(cols, rows);
        if kind == "open" {
            grid.border = Border::Open { sides: SideSet::of(&[Side::E]) };
        }
        let mut design = Design::grid(grid);
        for (p, b) in [(Pivot::new(2, 1), Break::Horizontal), (Pivot::new(4, 3), Break::Vertical)] {
            design.set_break(p, b).unwrap();
        }
        let knot = design.weave().unwrap();
        let source = ms(t);
        let t = Instant::now();
        let mut b = LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
        let constructor = ms(t);
        let mut phases = BTreeMap::<_, (usize, f64, f64)>::new();
        loop {
            let phase = b.phase_name();
            let t = Instant::now();
            let p = b.step(budget);
            let dt = ms(t);
            let v = phases.entry(phase).or_default();
            v.0 += 1;
            v.1 += dt;
            v.2 = v.2.max(dt);
            if p.is_finished() {
                break;
            }
        }
        let t = Instant::now();
        let scene = b.finish().unwrap();
        let finish = ms(t);
        let elapsed = ms(event);
        println!(
            "{cols}x{rows} {kind}: event={elapsed:.3}ms source/weave={source:.3} constructor={constructor:.3} finish={finish:.3} old_scene_drop={disposal:.3} disposal_max={disposal_max:.3}"
        );
        println!("  phase (steps,total_ms,max_ms): {phases:?}");
        assert_eq!(scene, layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap());
        previous = Some(scene);
    }
}
