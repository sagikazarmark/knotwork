//! Painted-vs-True pixel parity at 300 dpi for a few designs;
//! writes the renders and a diff image (differing pixels red) to
//! `<temp>/knotwork/parity-*.png`. Also reports the parity with every round stroke
//! join made a mitre (miter limit 3), the join used at Pointed cusps.
//!
//! `cargo run -p knotwork-geom --example parity --release`
//! (`KNOTWORK_ZOOM=name,x,y,w,h,k` also writes nearest-neighbour zooms of a crop).

#[path = "../tests/common/parity.rs"]
mod parity;

use knotwork_core::{Break, Design, GridSource, Pivot};

fn breaks_5x7() -> Design {
    let mut d = Design::grid(GridSource::new(5, 7));
    for (x, y, b) in [
        (2, 1, Break::Vertical),
        (4, 3, Break::Horizontal),
        (5, 4, Break::Vertical),
        (7, 6, Break::Horizontal),
        (3, 8, Break::Vertical),
        (6, 11, Break::Horizontal),
        (8, 9, Break::Vertical),
    ] {
        d.set_break(Pivot::new(x, y), b).unwrap();
    }
    d
}

/// A 6 × 2 Grid open on the east with Point Terminations at two west cusps.
fn pointed_ends() -> Design {
    use knotwork_core::{Border, DartRef, EdgeEnd, EdgeRef, Hand, Side, SideSet, Termination, TerminationKind};
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    g.breaks.insert(Pivot::new(6, 1), Break::Vertical);
    let mut d = Design::grid(g);
    let at = |x: i32, y: i32, end: EdgeEnd, hand: Hand| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand };
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A, Hand::Left), kind: TerminationKind::Point });
    d.terminations.push(Termination { at: at(1, 2, EdgeEnd::B, Hand::Left), kind: TerminationKind::Point });
    d
}

fn main() {
    use knotwork_geom::{Style, Swell, Taper, VariableWidth};
    let out = std::env::var_os("KNOTWORK_PARITY_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    std::fs::create_dir_all(&out).unwrap();
    let dpi: f64 = std::env::var("KNOTWORK_DPI").ok().and_then(|v| v.parse().ok()).unwrap_or(300.0);
    let only = std::env::var("KNOTWORK_ONLY").ok();
    let plain = Style::default();
    let taper = Style {
        variable_width: VariableWidth { taper: Some(Taper::default()), ..VariableWidth::default() },
        ..Style::default()
    };
    let swell = Style {
        variable_width: VariableWidth {
            swell: Some(Swell {
                amount: std::env::var("KNOTWORK_SWELL").ok().and_then(|v| v.parse().ok()).unwrap_or(-0.3),
            }),
            ..VariableWidth::default()
        },
        ..Style::default()
    };
    for (name, design, style) in [
        ("plait-2x3", Design::grid(GridSource::new(2, 3)), &plain),
        ("breaks-5x7", breaks_5x7(), &plain),
        ("plait-20x20", Design::grid(GridSource::new(20, 20)), &plain),
        ("taper-points", pointed_ends(), &taper),
        ("pinch-5x7", breaks_5x7(), &swell),
    ] {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let mitred = parity::parity_with(&design, style, dpi, true);
        let p = parity::parity_with(&design, style, dpi, false);
        println!(
            "{name}: {:.3} % identical ({} of {} pixels differ) at {dpi} dpi; with mitred joins {:.3} %",
            p.percent, p.differing, p.total, mitred.percent
        );
        for (img, kind) in
            p.images.iter().zip(["painted", "true", "diff"]).chain(mitred.images[2..].iter().zip(["diff-mitred"]))
        {
            std::fs::write(out.join(format!("parity-{name}-{kind}.png")), parity::encode(img)).unwrap();
            if let Some(z) = std::env::var("KNOTWORK_ZOOM").ok().filter(|z| z.starts_with(name)) {
                let v: Vec<u32> = z.split(',').skip(1).map(|s| s.parse().unwrap()).collect();
                let zi = parity::zoom(img, v[0], v[1], v[2], v[3], v[4]);
                std::fs::write(out.join(format!("zoom-{name}-{kind}.png")), parity::encode(&zi)).unwrap();
            }
        }
    }
}
