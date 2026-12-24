//! 2.5D lift: heights at Crossings, the Glassner blend between
//! them, self-crossings, the wrapped seam, and `Scene::lift` for Solid.

use knotwork_core::{Axis, Design, GridSource, Half, LatticeSource, PolarSource, Source, Wrap};
use knotwork_geom::{
    LayoutOptions, LiftProfile, LiftedPath, Purpose, Quantity, Scene, Style, Unit, layout, lift, lift_paths, with_lift,
};

fn scene(design: &Design, style: &Style, purpose: Purpose) -> Scene {
    let knot = design.weave().unwrap();
    layout(&knot, design, style, purpose, &LayoutOptions::default()).unwrap()
}

fn mm(v: f64) -> Quantity {
    Quantity { value: v, unit: Unit::Mm }
}

/// Every sample of `strand` within `eps` of `p`.
fn near(paths: &[LiftedPath], strand: u32, p: knotwork_geom::kurbo::Point, eps: f64) -> Vec<f64> {
    paths
        .iter()
        .filter(|l| l.strand == strand)
        .flat_map(|l| l.points.iter())
        .filter(|q| q.at.distance(p) < eps)
        .map(|q| q.z_mm)
        .collect()
}

#[test]
fn crossings_sit_at_plus_and_minus_half_the_weave_height() {
    let d = Design::grid(GridSource::new(4, 4));
    let s = scene(&d, &Style::default(), Purpose::Solid);
    let h = 2.0;
    let paths = lift_paths(&s, h, LiftProfile::default(), 0.25);
    assert_eq!(paths.len(), s.strands.len());
    for c in &s.crossings {
        let over = near(&paths, c.over, c.at, 1e-6);
        let under = near(&paths, c.under, c.at, 1e-6);
        assert!(!over.is_empty() && !under.is_empty(), "crossing {} sampled", c.index);
        assert!(over.iter().all(|z| (z - 1.0).abs() < 1e-12), "{over:?}");
        assert!(under.iter().all(|z| (z + 1.0).abs() < 1e-12), "{under:?}");
    }
    for l in &paths {
        for w in l.points.windows(2) {
            assert!(w[1].t_mm - w[0].t_mm <= 0.25 + 1e-9);
            assert!(w[1].t_mm >= w[0].t_mm);
        }
        assert!(l.points.iter().all(|q| q.z_mm.abs() <= 1.0 + 1e-12));
    }
}

#[test]
fn alternating_strands_cross_zero_halfway_with_the_glassner_profile() {
    let d = Design::grid(GridSource::new(3, 3));
    let s = scene(&d, &Style::default(), Purpose::Solid);
    let paths = lift_paths(&s, 2.0, LiftProfile::default(), 0.05);
    // On a plait every Strand alternates: between neighbouring Crossings the
    // height swings from +1 to −1 and passes 0 at the midpoint of the span.
    let l = &paths[0];
    let zs: Vec<f64> = l.points.iter().map(|q| q.z_mm).collect();
    let flips = zs.windows(2).filter(|w| w[0].signum() != w[1].signum() && w[0] != 0.0).count();
    assert!(flips >= 4, "{flips}");
    // Flat near the Crossings: a quarter of the way along, Glassner is within 1 % of the level.
    let profile = LiftProfile::default();
    assert!(profile.blend(0.25) < 0.01);
    assert!((LiftProfile::Linear.blend(0.25) - 0.25).abs() < 1e-15);
}

#[test]
fn self_crossings_get_one_over_and_one_under_pass() {
    // The annulus 1 × 3 is the trefoil: one Strand crossing itself three times.
    let d = Design::polar(PolarSource::annulus(3, Half::int(1)));
    let s = scene(&d, &Style::default(), Purpose::Solid);
    assert_eq!(s.strands.len(), 1);
    let paths = lift_paths(&s, 1.0, LiftProfile::default(), 0.25);
    for c in &s.crossings {
        assert_eq!(c.over, c.under);
        let mut zs = near(&paths, 0, c.at, 1e-6);
        zs.sort_by(f64::total_cmp);
        zs.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        assert_eq!(zs, vec![-0.5, 0.5], "crossing {}", c.index);
    }
}

#[test]
fn the_wrapped_seam_has_one_height_on_both_drawings() {
    let d = Design::new(Source::Lattice(LatticeSource::wrapped(20, 2, Wrap::Cylinder { axis: Axis::Y })));
    let style = Style { cell: mm(3.0), width: mm(1.0), gap: mm(0.5), ..Style::default() };
    let s = scene(&d, &style, Purpose::Solid);
    let w = 60.0;
    let paths = lift_paths(&s, 1.0, LiftProfile::default(), 0.25);
    let mut checked = 0;
    for c in s.crossings.iter().filter(|c| c.at.x.abs() < 1e-9) {
        let twin = s.crossings.iter().find(|t| t.index == c.index && (t.at.x - w).abs() < 1e-9).unwrap();
        assert_eq!((c.over, c.under), (twin.over, twin.under));
        for strand in [c.over, c.under] {
            let a = near(&paths, strand, c.at, 1e-6);
            let b = near(&paths, strand, twin.at, 1e-6);
            assert!(!a.is_empty() && !b.is_empty());
            assert_eq!(a[0], b[0]);
            checked += 1;
        }
    }
    assert_eq!(checked, 4);
}

#[test]
fn solid_scenes_carry_the_lift_and_other_purposes_do_not() {
    let d = Design::grid(GridSource::new(2, 3));
    let solid = scene(&d, &Style::default(), Purpose::Solid);
    let samples = solid.lift.as_ref().expect("Solid fills Scene::lift");
    assert!(!samples.is_empty());
    let h = solid.width_mm;
    assert!(samples.iter().all(|q| q.z_mm.abs() <= h / 2.0 + 1e-12));
    assert!(samples.iter().any(|q| (q.z_mm - h / 2.0).abs() < 1e-12));
    assert_eq!(samples, &lift(&solid, h, LiftProfile::default()));
    let screen = scene(&d, &Style::default(), Purpose::Screen);
    assert!(screen.lift.is_none());
    let lifted = with_lift(screen, 1.0, LiftProfile::Linear);
    assert!(lifted.lift.as_ref().is_some_and(|l| l.iter().all(|q| q.z_mm.abs() <= 0.5 + 1e-12)));
    // Deterministic.
    assert_eq!(lift(&solid, 1.3, LiftProfile::default()), lift(&solid, 1.3, LiftProfile::default()));
}
