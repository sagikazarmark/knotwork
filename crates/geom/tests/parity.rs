//! Painted-vs-True pixel parity at 300 dpi (the harness is in
//! `common/parity.rs`, `examples/parity.rs` writes the images). The target is
//! 99.5 % identical pixels. What is left is anti-aliasing conflation inherent to
//! Painted's halo-and-redraw drawing (soft ends of halo, redraw and pass-1
//! strokes within a pixel of each other), plus a few geometry cases (see the
//! floors below), so these guard against regressions on both sides.

mod common;
#[path = "common/parity.rs"]
mod parity;

use common::*;

fn breaks_5x7() -> knotwork_core::Design {
    fixtures().into_iter().find(|(n, _)| *n == "frame-5x7-breaks").unwrap().1
}

/// Floors a little under the current figures (identical pixels, %). Render
/// already mitres Pointed cusps, so the harness's mitred variant
/// (every round join made a mitre) only differs for other Cusps.
#[test]
fn painted_and_true_rasterise_alike() {
    for (name, design, floor, mitred_floor) in [
        ("plait-2x3", plait(2, 3), 99.6, 99.6),
        ("frame-5x7-breaks", breaks_5x7(), 99.5, 99.5),
        ("plait-20x20", plait(20, 20), 99.5, 99.5),
    ] {
        let p = parity::parity(&design, 300.0, false);
        let m = parity::parity(&design, 300.0, true);
        eprintln!("{name}: {:.3} % identical, {:.3} % with mitred joins", p.percent, m.percent);
        assert!(p.percent >= floor, "{name}: {:.3} % < {floor} %", p.percent);
        assert!(m.percent >= mitred_floor, "{name}: mitred {:.3} % < {mitred_floor} %", m.percent);
    }
}

/// Variable width: Painted draws variable-width Strands as filled
/// outlines from the same offsetter and sizes halos by the over Pass's local
/// Width, so it still agrees with True. Pinched Crossings (swell −0.3) reach
/// 99.52 %; a taper towards Point ends 99.28 % — the rest is the Point tip,
/// which True draws pointed and Painted butt (as at constant Width).
#[test]
fn variable_width_rasterises_alike() {
    use knotwork_geom::{Style, Swell, Taper, VariableWidth};
    let pinch = Style {
        variable_width: VariableWidth { swell: Some(Swell { amount: -0.3 }), ..VariableWidth::default() },
        ..Style::default()
    };
    let taper = Style {
        variable_width: VariableWidth { taper: Some(Taper::default()), ..VariableWidth::default() },
        ..Style::default()
    };
    for (name, design, style, floor) in
        [("pinch-5x7", breaks_5x7(), &pinch, 99.45), ("taper-points", pointed_ends(), &taper, 99.2)]
    {
        let p = parity::parity_with(&design, style, 300.0, false);
        eprintln!("{name}: {:.3} % identical", p.percent);
        assert!(p.percent >= floor, "{name}: {:.3} % < {floor} %", p.percent);
    }
}

/// A 6 × 2 Grid open on the east with Point Terminations at two west cusps.
fn pointed_ends() -> knotwork_core::Design {
    use knotwork_core::{Border, Break, DartRef, EdgeEnd, EdgeRef, GridSource, Hand, Pivot, Side, SideSet};
    use knotwork_core::{Termination, TerminationKind};
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    g.breaks.insert(Pivot::new(6, 1), Break::Vertical);
    let mut d = knotwork_core::Design::grid(g);
    let at = |x: i32, y: i32, end: EdgeEnd, hand: Hand| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand };
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A, Hand::Left), kind: TerminationKind::Point });
    d.terminations.push(Termination { at: at(1, 2, EdgeEnd::B, Hand::Left), kind: TerminationKind::Point });
    d
}
