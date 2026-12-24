//! Zoomorph glyphs: the built-in library, the neck-port
//! convention, fitting at a Strand end (neck = Width ± 5 %, tangent
//! continuous), references with mirror/rotate, user libraries and missing glyphs.

mod common;

use std::sync::Arc;

use common::*;
use knotwork_core::{BorderPath, BorderSource, Break, Design, GridSource, Pivot, TerminationKind};
use knotwork_geom::kurbo::{BezPath, ParamCurve, ParamCurveDeriv, PathSeg, Point, Shape, Vec2};
use knotwork_geom::{
    EndKind, GeometryMode, Glyph, GlyphError, GlyphKind, GlyphLibrary, GlyphRef, LayoutOptions, NeckPort, Purpose,
    Role, Scene, Style, Warning, builtin_glyph_ids, fit_glyph, layout,
};

fn band(a: &str, b: &str) -> Design {
    let mut u = GridSource::new(3, 2);
    u.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    let z = |s: &str| Some(TerminationKind::Zoomorph { glyph: s.to_string() });
    Design::border(BorderSource {
        terminations: (z(a), z(b)),
        ..BorderSource::new(BorderPath::Straight { length_units: 18.0 }, u)
    })
}

fn scene(d: &Design, opts: LayoutOptions) -> Scene {
    layout(&knot(d), d, &Style::default(), Purpose::Screen, &opts).unwrap()
}

fn first_contour_ends(p: &BezPath) -> (Point, Vec2, Point, Vec2) {
    let mut segs: Vec<PathSeg> = Vec::new();
    for (i, el) in p.elements().iter().enumerate() {
        let next_contour = i > 0 && matches!(el, knotwork_geom::kurbo::PathEl::MoveTo(_));
        if next_contour || matches!(el, knotwork_geom::kurbo::PathEl::ClosePath) || i + 1 == p.elements().len() {
            let i = if next_contour || matches!(el, knotwork_geom::kurbo::PathEl::ClosePath) { i } else { i + 1 };
            segs = BezPath::from_vec(p.elements()[..i].to_vec()).segments().collect();
            break;
        }
    }
    let dir = |s: &PathSeg, t: f64| {
        let d = match s {
            PathSeg::Line(l) => l.p1 - l.p0,
            PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
            PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
        };
        d / d.hypot()
    };
    let (a, b) = (segs[0], segs[segs.len() - 1]);
    (a.start(), dir(&a, 0.0), b.end(), dir(&b, 1.0))
}

#[test]
fn builtin_library_is_valid() {
    let lib = GlyphLibrary::builtin();
    let ids: Vec<_> = builtin_glyph_ids().collect();
    assert_eq!(ids.len(), 5);
    assert_eq!(lib.glyphs.len(), 5);
    for (id, kind, _) in ids {
        let g = lib.get(id).unwrap();
        assert_eq!(g.kind, kind);
        g.validate().unwrap();
        assert!(id.starts_with(match kind {
            GlyphKind::Head => "knot.heads.",
            GlyphKind::Tail => "knot.tails.",
            GlyphKind::Foot => "knot.feet.",
        }));
        // The glyph lies ahead of its neck.
        assert!(g.bounds().x0 >= -1e-9 && g.bounds().width() > 1.5, "{id}");
    }
}

#[test]
fn glyphs_fit_the_neck_port() {
    let ids = ["knot.heads.hound", "knot.heads.bird", "knot.heads.serpent", "knot.tails.fish", "knot.feet.claw"];
    for (a, b) in [(ids[0], ids[1]), (ids[2], ids[3]), (ids[4], "knot.heads.hound;mirror;rotate=0")] {
        for mode in [GeometryMode::Painted, GeometryMode::True] {
            let s = scene(&band(a, b), LayoutOptions { mode: Some(mode), ..LayoutOptions::default() });
            assert!(!s.warnings.iter().any(|w| matches!(w, Warning::MissingGlyph { .. })));
            let lib = GlyphLibrary::builtin();
            let zs: Vec<_> = s.ends.iter().filter(|e| matches!(e.kind, EndKind::Zoomorph { .. })).collect();
            assert_eq!(zs.len(), 8);
            let glyph_items: Vec<_> = s.items.iter().filter(|i| i.role == Role::Glyph).collect();
            assert_eq!(glyph_items.len(), 8);
            assert_eq!(s.items.iter().filter(|i| i.role == Role::GlyphEdge).count(), 8);
            for e in zs {
                let EndKind::Zoomorph { glyph } = &e.kind else { unreachable!() };
                let r = GlyphRef::parse(glyph);
                let f = fit_glyph(lib.get(&r.id).unwrap(), e, &r);
                // Neck centre, direction and width (exact; tolerance ±5 %).
                assert!((f.neck.at - e.at).hypot() < 1e-9);
                assert!((f.neck.direction - e.tangent).hypot() < 1e-9);
                assert!((f.neck.width - s.width_mm).abs() < 0.05 * s.width_mm);
                // The fitted outline opens exactly across the neck, leaving along the tangent.
                let (p0, d0, p1, d1) = first_contour_ends(&f.edge);
                assert!(((p0 - p1).hypot() - s.width_mm).abs() <= 0.05 * s.width_mm);
                assert!((p0.midpoint(p1) - e.at).hypot() < 0.05 * s.width_mm);
                assert!(
                    d0.dot(e.tangent) > 15f64.to_radians().cos() && (-d1).dot(e.tangent) > 15f64.to_radians().cos()
                );
                // The Scene carries it on the Strand, at the end's z.
                let z = 3 + u32::from(e.at_end);
                let it = glyph_items.iter().find(|i| i.prov.strand == Some(e.strand) && i.z == z).unwrap();
                let bb = it.path.bounding_box();
                assert!(bb.contains(f.body.bounding_box().center()));
                assert!(s.bounds.contains(Point::new(bb.x0, bb.y0)) && s.bounds.contains(Point::new(bb.x1, bb.y1)));
            }
            // The Ribbon is tangent-continuous into the glyph: its Centreline ends along the end's tangent.
            for e in s.ends.iter().filter(|e| matches!(e.kind, EndKind::Zoomorph { .. })) {
                let cl =
                    s.items.iter().find(|i| i.role == Role::Centreline && i.prov.strand == Some(e.strand)).unwrap();
                let segs: Vec<PathSeg> = cl.path.segments().collect();
                let (seg, t, sign) = if e.at_end { (segs[segs.len() - 1], 1.0, 1.0) } else { (segs[0], 0.0, -1.0) };
                assert!((seg.eval(t) - e.at).hypot() < 1e-6);
                let d = match seg {
                    PathSeg::Line(l) => l.p1 - l.p0,
                    PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
                    PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
                };
                assert!((d / d.hypot() * sign - e.tangent).hypot() < 1e-6);
            }
        }
    }
}

#[test]
fn references_parse_and_mirror() {
    let r = GlyphRef::parse("knot.heads.hound;mirror;rotate=50");
    assert_eq!(r, GlyphRef { id: "knot.heads.hound".into(), mirror: true, rotate_deg: 30.0 });
    assert_eq!(r.to_string(), "knot.heads.hound;mirror;rotate=30");
    assert_eq!(GlyphRef::parse("knot.feet.claw").to_string(), "knot.feet.claw");
    let lib = GlyphLibrary::builtin();
    let g = lib.get("knot.heads.hound").unwrap();
    let end = knotwork_geom::StrandEnd {
        strand: 0,
        at_end: true,
        kind: EndKind::Zoomorph { glyph: "knot.heads.hound".into() },
        at: Point::new(10.0, 10.0),
        tangent: Vec2::new(1.0, 0.0),
        width_mm: 3.0,
    };
    let up = fit_glyph(g, &end, &GlyphRef::parse("knot.heads.hound"));
    let down = fit_glyph(g, &end, &GlyphRef::parse("knot.heads.hound;mirror"));
    // Upright by default (the ear above the neck), mirrored below.
    assert!(up.body.bounding_box().y0 < 10.0 - 4.0);
    assert!(down.body.bounding_box().y1 > 10.0 + 4.0);
    // Ending leftwards, the default stays upright.
    let left = knotwork_geom::StrandEnd { tangent: Vec2::new(-1.0, 0.0), ..end.clone() };
    let l = fit_glyph(g, &left, &GlyphRef::parse("knot.heads.hound"));
    assert!(l.body.bounding_box().y0 < 10.0 - 4.0);
    // A turn bends the neck by that much.
    let t = fit_glyph(g, &end, &GlyphRef::parse("knot.heads.hound;rotate=20"));
    assert!((t.neck.direction.y.atan2(t.neck.direction.x).to_degrees().abs() - 20.0).abs() < 1e-6);
}

#[test]
fn missing_glyphs_warn_and_end_as_points() {
    let s = scene(&band("acme.heads.nobody", "knot.heads.bird"), LayoutOptions::default());
    let missing: Vec<_> = s.warnings.iter().filter(|w| matches!(w, Warning::MissingGlyph { .. })).collect();
    assert_eq!(missing, vec![&Warning::MissingGlyph { glyph: "acme.heads.nobody".into() }]);
    assert_eq!(s.items.iter().filter(|i| i.role == Role::Glyph).count(), 4);
}

fn square_glyph(id: &str) -> Result<Glyph, GlyphError> {
    let neck = NeckPort { at: Point::new(5.0, 5.0), direction: Vec2::new(0.0, -1.0), width: 2.0 };
    // Neck at (5, 5) pointing up (−y): left corner is (4, 5), right (6, 5).
    Glyph::from_svg(id, GlyphKind::Tail, "Box", neck, &["M 4 5 L 4 1 L 6 1 L 6 5 Z"])
}

#[test]
fn user_glyphs_plug_in_and_are_validated() {
    let g = square_glyph("acme.tails.box").unwrap();
    let mut lib = GlyphLibrary::new();
    lib.insert(g);
    let opts = LayoutOptions { glyphs: Some(Arc::new(lib)), ..LayoutOptions::default() };
    let s = scene(&band("acme.tails.box", "acme.tails.box;mirror"), opts);
    assert!(s.warnings.iter().all(|w| !matches!(w, Warning::MissingGlyph { .. })));
    let w = s.width_mm;
    for it in s.items.iter().filter(|i| i.role == Role::Glyph) {
        // A 2 × 4 box with a 2-unit neck fitted to the Width: w × 2w, plus the neck overlap.
        let a = it.path.area().abs();
        assert!((a - 2.0 * w * w - 0.15 * w * w).abs() < 1e-6, "{a}");
    }
    // Validation.
    let neck = NeckPort { at: Point::ZERO, direction: Vec2::new(1.0, 0.0), width: 1.0 };
    let bad = |p: &str| Glyph::from_svg("x.y", GlyphKind::Head, "", neck, &[p]).unwrap_err();
    assert!(matches!(bad("M 0 -0.6 L 2 -0.6 L 2 0.6 L 0 0.6 Z"), GlyphError::NeckMismatch { .. }));
    assert!(matches!(bad("M 0 -0.5 L 1 -1.5 L 2 0 L 0 0.5 Z"), GlyphError::NeckKink { .. }));
    assert!(matches!(bad("M 0 -0.5 L 2 -0.5 L 2 0.5 L 0 0.5"), GlyphError::NotClosed));
    assert!(matches!(bad("M 0 -0.5 Q"), GlyphError::BadPath { .. }));
}

/// A Cut stencil cuts the heads with the Ribbons: glyphs are windows.
#[test]
fn glyphs_are_stencil_windows() {
    let opts = |m| LayoutOptions { frame_margin_mm: Some(m), with_islands: true, ..LayoutOptions::default() };
    let d = band("knot.heads.serpent", "knot.tails.fish");
    let with = layout(&knot(&d), &d, &Style::default(), Purpose::CutStencil, &opts(10.0)).unwrap();
    let plain = band("acme.none", "acme.none");
    let without = layout(&knot(&plain), &plain, &Style::default(), Purpose::CutStencil, &opts(10.0)).unwrap();
    let area = |s: &Scene| s.items.iter().filter(|i| i.role == Role::Window).map(|i| i.path.area().abs()).sum::<f64>();
    assert!(area(&with) > area(&without) + 50.0, "{} vs {}", area(&with), area(&without));
}
