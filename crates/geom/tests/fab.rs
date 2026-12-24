//! Fabrication geometry: polygon offsets, Bridges, the
//! Island graph, stencil Scene items and arc polylines.

mod common;

use common::*;
use knotwork_core::Design;
use knotwork_geom::kurbo::{BezPath, Circle, Point, Rect, Shape};
use knotwork_geom::{
    ArcPolyline, Booleans, Error, GeometryMode, IntOverlay, Layer, LayoutBuilder, LayoutOptions, OffsetKind, Polygon,
    Polys, Purpose, Quantity, Role, Scene, StrokeStyle, Style, Tolerances, apply_offset, apply_offset_with_gap,
    flatten, layout, material_map, scene_fingerprint, scene_with_items, stencil_scene, to_arc_polyline,
};

const MARGIN: f64 = 15.0;

fn stencil_opts() -> LayoutOptions {
    LayoutOptions { frame_margin_mm: Some(MARGIN), with_islands: true, ..LayoutOptions::default() }
}

fn stencil(design: &Design, style: &Style) -> Scene {
    layout(&knot(design), design, style, Purpose::CutStencil, &stencil_opts()).unwrap()
}

fn square(x: f64, y: f64, s: f64) -> Polys {
    Polys::from_rect(Rect::new(x, y, x + s, y + s))
}

fn size(p: &[Point]) -> (f64, f64) {
    let r = p.iter().fold(Rect::from_points(p[0], p[0]), |r, q| r.union_pt(*q));
    (r.width(), r.height())
}

/// Width `w`, Gap `g` (both mm), no outline.
fn bare(w: f64, g: f64) -> Style {
    Style {
        width: Quantity::mm(w),
        gap: Quantity::mm(g),
        stroke: StrokeStyle::Ribbon { outline: None },
        ..Style::default()
    }
}

// ── apply_offset ─────────────────────────────────────────────

#[test]
fn pencil_inset_of_a_40_mm_window_is_39_5() {
    let w = square(0.0, 0.0, 40.0);
    let r = apply_offset(&w, 0.25, OffsetKind::PencilInset).unwrap();
    assert_eq!(r.len(), 1);
    let (a, b) = size(&r.polygons[0].outer);
    assert!((a - 39.5).abs() < 1e-9 && (b - 39.5).abs() < 1e-9, "{a} × {b}");
    assert!((r.area() - 39.5 * 39.5).abs() < 1e-6);
}

#[test]
fn kerf_grows_parts_and_shrinks_holes() {
    // A 40 mm square part → 40.2 mm (round corners of radius kerf/2).
    let part = apply_offset(&square(0.0, 0.0, 40.0), 0.1, OffsetKind::KerfOuter).unwrap();
    let (a, b) = size(&part.polygons[0].outer);
    assert!((a - 40.2).abs() < 1e-9 && (b - 40.2).abs() < 1e-9, "{a} × {b}");
    // A sheet with a 40 mm hole (a stencil window) → the hole becomes 39.8 mm.
    let sheet = square(-20.0, -20.0, 80.0).difference(&square(0.0, 0.0, 40.0));
    let baked = apply_offset(&sheet, 0.1, OffsetKind::KerfOuter).unwrap();
    assert_eq!(baked.len(), 1);
    let g = &baked.polygons[0];
    assert_eq!(g.holes.len(), 1);
    let (ho, _) = size(&g.outer);
    let (hw, hh) = size(&g.holes[0]);
    assert!((ho - 80.2).abs() < 1e-9, "{ho}");
    assert!((hw - 39.8).abs() < 1e-9 && (hh - 39.8).abs() < 1e-9, "{hw} × {hh}");
    // The other direction: the pencil inset of the same 40 mm hole taken as a
    // window shrinks it too, while KerfOuter on the window as a part grows it.
    let as_window = apply_offset(&square(0.0, 0.0, 40.0), 0.1, OffsetKind::PencilInset).unwrap();
    assert!((size(&as_window.polygons[0].outer).0 - 39.8).abs() < 1e-9);
    // Zero is the identity.
    assert_eq!(apply_offset(&sheet, 0.0, OffsetKind::KerfOuter).unwrap(), sheet);
}

#[test]
fn offsets_refuse_to_close_windows_and_holes() {
    let strip = Polys::from_rect(Rect::new(0.0, 0.0, 30.0, 1.0));
    match apply_offset(&strip, 0.5, OffsetKind::PencilInset) {
        Err(Error::OffsetTooLarge { delta_mm, max_mm }) => {
            assert_eq!(delta_mm, 0.5);
            assert!((0.497..0.5).contains(&max_mm), "{max_mm}");
        }
        r => panic!("{r:?}"),
    }
    assert!(apply_offset(&strip, 0.45, OffsetKind::PencilInset).is_ok());
    // A neck narrower than 2δ splits a dumbbell window: refused.
    let dumbbell = square(0.0, 0.0, 10.0)
        .union(&square(20.0, 0.0, 10.0))
        .union(&Polys::from_rect(Rect::new(10.0, 4.5, 20.0, 5.5)));
    assert_eq!(dumbbell.len(), 1);
    assert!(matches!(apply_offset(&dumbbell, 0.6, OffsetKind::PencilInset), Err(Error::OffsetTooLarge { .. })));
    assert!(apply_offset(&dumbbell, 0.4, OffsetKind::PencilInset).is_ok());
    // Kerf closes a 1 mm hole at δ = 0.5.
    let sheet = square(0.0, 0.0, 20.0).difference(&Polys::from_rect(Rect::new(5.0, 5.0, 15.0, 6.0)));
    assert!(matches!(apply_offset(&sheet, 0.5, OffsetKind::KerfOuter), Err(Error::OffsetTooLarge { .. })));
    assert!(apply_offset(&sheet, 0.3, OffsetKind::KerfOuter).is_ok());
    // ½ · gap.
    match apply_offset_with_gap(&square(0.0, 0.0, 40.0), 0.3, OffsetKind::PencilInset, 0.5) {
        Err(Error::OffsetTooLarge { max_mm, .. }) => assert!((max_mm - 0.249).abs() < 1e-9, "{max_mm}"),
        r => panic!("{r:?}"),
    }
    assert!(apply_offset_with_gap(&square(0.0, 0.0, 40.0), 0.2, OffsetKind::PencilInset, 0.5).is_ok());
    for bad in [-0.1, f64::NAN, f64::INFINITY] {
        assert!(matches!(apply_offset(&strip, bad, OffsetKind::PencilInset), Err(Error::InvalidOffset { .. })));
    }
}

#[test]
fn pencil_inset_on_stencil_windows() {
    let s = stencil(&plait(4, 4), &Style::default());
    let map = material_map(&s, s.frame.unwrap(), &Tolerances::default()).unwrap();
    let inset = apply_offset(&map.windows, 0.3, OffsetKind::PencilInset).unwrap();
    assert_eq!(inset.len(), map.windows.len());
    assert!(inset.area() < map.windows.area());
    // Half the 3 mm Width closes every window.
    match apply_offset(&map.windows, 1.6, OffsetKind::PencilInset) {
        Err(Error::OffsetTooLarge { max_mm, .. }) => assert!((1.3..=1.5).contains(&max_mm), "{max_mm}"),
        r => panic!("{r:?}"),
    }
    // Kerf on the material: the Frame grows, every window shrinks.
    let material = map.material();
    assert_eq!(material.len(), 1);
    assert_eq!(material.hole_count(), map.windows.len());
    let baked = apply_offset(&material, 0.1, OffsetKind::KerfOuter).unwrap();
    assert_eq!(baked.hole_count(), map.windows.len());
    let f = baked.bounds().unwrap();
    assert!((f.width() - (s.frame.unwrap().width() + 0.2)).abs() < 2e-3);
    assert!(baked.area() > material.area());
}

// ── Bridges ───────────────────────────────────────────────────

#[test]
fn solomon_bridges_are_two_per_crossing_of_width_g() {
    for (w, g) in [(3.0, 1.2), (2.5, 0.8), (3.0, 2.0)] {
        let s = stencil(&plait(2, 2), &bare(w, g));
        assert_eq!(s.crossings.len(), 4);
        assert_eq!(s.bridges.len(), 8, "w {w} g {g}");
        for (i, b) in s.bridges.iter().enumerate() {
            assert_eq!(b.crossing as usize, i / 2);
            assert!((b.min_width_mm - g).abs() < 0.01, "w {w} g {g}: {b:?}");
            assert!(b.length_mm > w - 0.01 && b.length_mm < w + 1.0, "w {w} g {g}: {b:?}");
            let it = &s.items[b.polygon_idx];
            assert_eq!((it.role, it.layer), (Role::Bridge, Layer::Preview));
            assert_eq!(it.prov.crossing, Some(b.crossing));
            assert_eq!(it.prov.pass, Some(knotwork_geom::PassKind::Under));
            assert_eq!(it.prov.strand, Some(s.crossings[i / 2].under));
        }
        // The two Bridges of a Crossing lie on either side of the over Ribbon.
        for c in 0..4 {
            let x = &s.crossings[c];
            let side = |k: usize| {
                let p = Polys::from_path(&s.items[s.bridges[2 * c + k].polygon_idx].path, &Tolerances::default());
                (p.polygons[0].centroid() - x.at).cross(x.over_tangent)
            };
            assert!(side(0) * side(1) < 0.0, "crossing {c}");
        }
    }
    // With an outline the Bridge is g + o wide.
    let s = stencil(&plait(2, 2), &Style::default());
    let o: f64 = s.outline_mm.iter().sum();
    assert!(s.bridges.iter().all(|b| (b.min_width_mm - (s.gap_mm + o)).abs() < 0.01), "{:?}", s.bridges);
}

#[test]
fn bridges_are_material_between_the_windows() {
    let s = stencil(&plait(3, 2), &Style::default());
    let tol = Tolerances::default();
    let map = material_map(&s, s.frame.unwrap(), &tol).unwrap();
    let b = IntOverlay::new(&tol);
    for br in &map.bridges {
        let p: Polys = br.polygon.clone().into();
        assert!(b.intersection(&p, &map.windows).area() < 1e-6);
        // Each Bridge touches a window on both cut sides.
        assert!(b.intersection(&b.buffer(&p, 0.01), &map.windows).area() > 0.01);
    }
    // Windows, Bridges and material pieces do not overlap (up to micrometre
    // slivers where the integer grid snaps very short edges) and tile the Frame.
    let bridges = Polys { polygons: map.bridges.iter().map(|b| b.polygon.clone()).collect() };
    assert!(b.intersection(&map.windows, &map.pieces).area() < 1e-4);
    assert!(b.intersection(&bridges, &map.pieces).area() < 1e-3);
    let all = b.union_all(&[map.windows.clone(), bridges.clone(), map.pieces.clone()]);
    let missing = s.frame.unwrap().area() - all.area();
    assert!(missing.abs() < 0.01, "{missing}");
}

#[test]
fn stencil_plait_4x4() {
    // `stencil-plait-4x4-pet190` at the default Cut-stencil Style:
    // 3 mm Width, 1.5 mm Gap, 0.45 mm outline.
    let s = stencil(&plait(4, 4), &Style::default());
    assert_eq!(s.crossings.len(), 24);
    assert_eq!(s.bridges.len(), 48);
    assert!(s.bridges.iter().all(|b| b.min_width_mm >= 1.5), "{:?}", s.bridges);
    let g = s.islands.as_ref().unwrap();
    assert_eq!(g.island_count(), 0);
    assert!(g.nodes.iter().all(|n| n.touches_frame));
    // 16 vertex Regions + 9 face Regions are enclosed, plus the outer material.
    assert_eq!(g.nodes.len(), 26);
    assert_eq!(g.unbridged_island_count(), 25);
    assert_eq!(g.edges.len(), 48, "every Bridge joins two pieces");
    assert!(!s.items.iter().any(|i| i.role == Role::Island));
    let frame_idx = s.items.iter().position(|i| i.role == Role::Frame).unwrap();
    assert!(g.nodes.iter().all(|n| n.polygon_idx == frame_idx));
    assert_eq!(s.frame.unwrap(), s.bounds.inflate(MARGIN, MARGIN));
}

// ── Islands ───────────────────────────────────────────────────────

#[test]
fn every_enclosed_region_is_an_island_before_bridging() {
    // solomon-2x2: the four cell-centre lenses and the central diamond.
    let s = stencil(&plait(2, 2), &Style::default());
    let g = s.islands.as_ref().unwrap();
    assert_eq!(g.unbridged_island_count(), 5);
    assert_eq!(g.island_count(), 0);
    for (name, design) in [("plait-2x3", plait(2, 3)), ("solomon-2x2", plait(2, 2)), ("plait-4x4", plait(4, 4))] {
        let k = knot(&design);
        let enclosed = k.regions().iter().filter(|r| !r.outer).count();
        let s = stencil(&design, &Style::default());
        assert_eq!(s.islands.as_ref().unwrap().unbridged_island_count(), enclosed, "{name}");
        // Gap 0 and no outline: no Bridges, every enclosed Region is an Island.
        let s = stencil(&design, &bare(3.0, 0.0));
        let g = s.islands.as_ref().unwrap();
        assert!(s.bridges.is_empty(), "{name}");
        assert_eq!(g.island_count(), enclosed, "{name}");
        let islands: Vec<usize> =
            s.items.iter().enumerate().filter(|(_, i)| i.role == Role::Island).map(|(j, _)| j).collect();
        assert_eq!(islands.len(), enclosed, "{name}");
        let tol = Tolerances::default();
        let outer = g.nodes.iter().find(|n| n.touches_frame).unwrap();
        let frame_idx = s.items.iter().position(|i| i.role == Role::Frame).unwrap();
        assert_eq!(outer.polygon_idx, frame_idx);
        let map = material_map(&s, s.frame.unwrap(), &tol).unwrap();
        let outer_poly = &map.pieces.polygons[map.graph.nodes.iter().position(|n| n.touches_frame).unwrap()];
        for n in g.nodes.iter().filter(|n| !n.touches_frame) {
            assert!(islands.contains(&n.polygon_idx));
            let island = Polys::from_path(&s.items[n.polygon_idx].path, &tol);
            assert!(island.contains(n.centroid), "{name}");
            assert!((island.area() - n.area_mm2).abs() < 1e-3, "{name}");
            // nearest_material lies on the outer material's boundary.
            let d = outer_poly
                .contours()
                .map(|c| dist_to_poly(n.nearest_material, &closed(c)))
                .fold(f64::INFINITY, f64::min);
            assert!(d < 1e-6, "{name}: {d}");
        }
    }
}

fn closed(c: &[Point]) -> Vec<Point> {
    let mut v = c.to_vec();
    v.push(c[0]);
    v
}

#[test]
fn islands_join_across_bridges_into_one_piece() {
    // A Gap only on some Crossings is not expressible in a Style; instead
    // check the graph's structure: components follow the edges.
    let s = stencil(&plait(3, 3), &Style::default());
    let g = s.islands.as_ref().unwrap();
    for &(a, b, bi) in &g.edges {
        assert!(a < b);
        assert_eq!(g.nodes[a].component, g.nodes[b].component);
        assert!(bi < s.bridges.len());
    }
    let comps: std::collections::BTreeSet<usize> = g.nodes.iter().map(|n| n.component).collect();
    assert_eq!(comps.len(), 1);
}

// ── Scene integration ───────────────────────────────────────────────────────

#[test]
fn stencil_items_layers_and_order() {
    for (name, design) in fixtures() {
        let s = stencil(&design, &Style::default());
        assert_eq!(s.mode, GeometryMode::True);
        let windows = items(&s, Role::Window).count();
        assert!(windows > 0, "{name}");
        assert!(items(&s, Role::Window).all(|i| i.layer == Layer::Cut), "{name}");
        assert_eq!(items(&s, Role::Frame).count(), 1, "{name}");
        assert!(items(&s, Role::Frame).all(|i| i.layer == Layer::Frame), "{name}");
        assert!(items(&s, Role::Bridge).chain(items(&s, Role::Island)).all(|i| i.layer == Layer::Preview));
        assert_eq!(items(&s, Role::Bridge).count(), s.bridges.len(), "{name}");
        let keys: Vec<_> = s.items.iter().map(|i| (i.layer, i.prov.strand, i.prov.piece, i.role)).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "{name}");
        for it in &s.items {
            for p in flatten(&it.path, 0.05) {
                assert!(p.x.is_finite() && p.y.is_finite(), "{name}");
            }
        }
        for b in &s.bridges {
            assert!(b.min_width_mm.is_finite() && b.length_mm.is_finite() && b.min_width_mm > 0.0, "{name}");
        }
        let g = s.islands.as_ref().unwrap();
        for n in &g.nodes {
            assert!(n.area_mm2 > 0.0 && n.centroid.x.is_finite() && n.nearest_material.y.is_finite());
            assert!(n.polygon_idx < s.items.len());
        }
        // The fixtures are all bridged at the default Gap.
        assert_eq!(g.island_count(), 0, "{name}");
    }
}

#[test]
fn builder_equals_layout_and_stencil_scene_with_islands() {
    for (name, design) in fixtures() {
        let k = knot(&design);
        let style = Style::default();
        let opts = stencil_opts();
        let one = layout(&k, &design, &style, Purpose::CutStencil, &opts).unwrap();
        let mut b = LayoutBuilder::new(&k, &design, &style, Purpose::CutStencil, &opts).unwrap();
        loop {
            let p = b.step(1);
            assert!(p.done <= p.total);
            if p.is_finished() {
                break;
            }
        }
        let inc = b.finish().unwrap();
        assert_eq!(one, inc, "{name}");
        let again = layout(&k, &design, &style, Purpose::CutStencil, &opts).unwrap();
        assert_eq!(scene_fingerprint(&one), scene_fingerprint(&again), "{name}");
        assert_eq!(one, again, "{name}");
        // The same as adding the stencil to a Scene laid out without it.
        let plain = LayoutOptions { frame_margin_mm: Some(MARGIN), ..LayoutOptions::default() };
        let base = layout(&k, &design, &style, Purpose::CutStencil, &plain).unwrap();
        assert!(base.islands.is_none() && base.bridges.is_empty());
        let added = stencil_scene(&base, MARGIN, &Tolerances::default()).unwrap();
        assert_eq!(one, added, "{name}");
    }
    // Only Cut stencil / Laser with a margin get islands.
    let d = plait(2, 2);
    let s = layout(&knot(&d), &d, &Style::default(), Purpose::Plotter, &stencil_opts()).unwrap();
    assert!(s.islands.is_none() && s.frame.is_none());
    let s = layout(&knot(&d), &d, &Style::default(), Purpose::Laser, &stencil_opts()).unwrap();
    assert!(s.islands.is_some() && s.bridges.len() == 8);
    let no_margin = LayoutOptions { with_islands: true, ..LayoutOptions::default() };
    let s = layout(&knot(&d), &d, &Style::default(), Purpose::CutStencil, &no_margin).unwrap();
    assert!(s.islands.is_none());
    // Painted Scenes have no stencil.
    let p = layout(&knot(&d), &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    assert_eq!(stencil_scene(&p, 10.0, &Tolerances::default()).unwrap_err(), Error::NeedsTrueGeometry);
}

#[test]
fn scene_with_items_keeps_and_remaps_indices() {
    let s = stencil(&plait(2, 2), &Style::default());
    // Extension: indices unchanged.
    let mut ext = s.items.clone();
    ext.push(knotwork_geom::SceneItem {
        path: Rect::new(0.0, 0.0, 1.0, 1.0).to_path(0.1),
        role: Role::Mark,
        layer: Layer::Marks,
        prov: Default::default(),
        z: 0,
    });
    let bounds = s.bounds.inflate(20.0, 20.0);
    let e = scene_with_items(&s, ext.clone(), bounds);
    assert_eq!(e.bounds, bounds);
    assert_eq!(e.bridges, s.bridges);
    assert_eq!(e.items, ext);
    // Replacement without the Strands layer: Bridge indices follow their items.
    let kept: Vec<_> = s.items.iter().filter(|i| i.layer != Layer::Strands).cloned().collect();
    let r = scene_with_items(&s, kept, s.bounds);
    for (a, b) in s.bridges.iter().zip(&r.bridges) {
        assert_eq!(r.items[b.polygon_idx], s.items[a.polygon_idx]);
    }
    for n in &r.islands.as_ref().unwrap().nodes {
        assert_eq!(r.items[n.polygon_idx].role, Role::Frame);
    }
    // Dropped items are flagged.
    let r = scene_with_items(&s, Vec::new(), s.bounds);
    assert!(r.bridges.iter().all(|b| b.polygon_idx == usize::MAX));
}

#[test]
fn stencil_preview_renders() {
    use knotwork_render::{SvgOptions, View, display_list};
    let style = Style::default();
    let s = stencil(&plait(3, 3), &style);
    let list = display_list(&s, &View::stencil_preview(), &style, &SvgOptions::default()).unwrap();
    assert!(list.size.width > s.bounds.width());
    // The Finished view of the same Scene still renders.
    display_list(&s, &View::finished(), &style, &SvgOptions::default()).unwrap();
}

#[test]
fn twenty_by_twenty_stencil_budget() {
    let design = plait(20, 20);
    let t = std::time::Instant::now();
    let s = stencil(&design, &Style::default());
    let ms = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!(s.bridges.len(), 2 * 760);
    assert_eq!(s.islands.as_ref().unwrap().island_count(), 0);
    // generous in debug builds; release figures come from the stencil_preview example
    assert!(ms < 20000.0, "{ms} ms");
}

// ── Polys ───────────────────────────────────────────────────────────────────

#[test]
fn polys_round_trip_through_paths() {
    let tol = Tolerances::default();
    let ring = square(0.0, 0.0, 10.0).difference(&square(3.0, 3.0, 4.0));
    let back = Polys::from_path(&ring.to_bezpath(), &tol);
    assert_eq!(back, ring);
    let disc = Polys::from_path(&Circle::new((0.0, 0.0), 5.0).to_path(0.1), &tol);
    assert!((disc.area() - std::f64::consts::PI * 25.0).abs() < 0.5, "{} {:?}", disc.area(), disc.len());
    let p = Polygon::from_rect(Rect::new(1.0, 2.0, 3.0, 5.0));
    assert_eq!(p.area(), 6.0);
    assert_eq!(p.centroid(), Point::new(2.0, 3.5));
}

// ── Arc polylines ────────────────────────────────────────────────

/// Largest distance between two paths, sampled both ways.
fn hausdorff(a: &BezPath, b: &BezPath) -> f64 {
    let (pa, pb) = (flatten(a, 0.0005), flatten(b, 0.0005));
    let one = |p: &[Point], q: &[Point]| p.iter().map(|x| dist_to_poly(*x, q)).fold(0.0, f64::max);
    one(&pa, &pb).max(one(&pb, &pa))
}

#[test]
fn circles_become_exact_arcs() {
    let c = Circle::new((3.0, -2.0), 7.5).to_path(1e-9);
    let polys = to_arc_polyline(&c, 0.02);
    assert_eq!(polys.len(), 1);
    let p = &polys[0];
    assert!(p.closed);
    assert_eq!(p.arc_count(), p.segment_count());
    assert_eq!(p.segment_count(), 2, "{p:?}");
    for (v, b) in &p.vertices {
        assert!(((*v - Point::new(3.0, -2.0)).hypot() - 7.5).abs() < 1e-9);
        assert!((b.abs() - 1.0).abs() < 1e-9, "{b}");
    }
    for q in flatten(&p.to_bezpath(), 1e-4) {
        let r = (q - Point::new(3.0, -2.0)).hypot();
        assert!(r <= 7.5 + 1e-5 && r > 7.5 - 2e-4, "{r}");
    }
    let f = p.flip_y(0.0);
    assert!(f.vertices.iter().zip(&p.vertices).all(|(a, b)| a.1 == -b.1 && a.0.y == -b.0.y));
    // Lines stay lines.
    let sq = to_arc_polyline(&Rect::new(0.0, 0.0, 2.0, 3.0).to_path(0.1), 0.02);
    assert_eq!(sq[0].vertices.len(), 4);
    assert!(sq[0].closed && sq[0].arc_count() == 0);
}

#[test]
fn arc_line_paths_map_to_exact_arcs() {
    // Arc-line centrelines and ribbon bodies are lines and circular arcs.
    let s = stencil(&plait(3, 2), &Style::default());
    for it in s.items.iter().filter(|i| matches!(i.role, Role::Centreline | Role::RibbonBody)) {
        let polys = to_arc_polyline(&it.path, 0.02);
        let back: BezPath = polys.iter().flat_map(|p| p.to_bezpath()).collect();
        let d = hausdorff(&back, &it.path);
        assert!(d < 2e-3, "{:?}: {d}", it.role);
        let arcs: usize = polys.iter().map(ArcPolyline::arc_count).sum();
        let cubics =
            it.path.elements().iter().filter(|e| matches!(e, knotwork_geom::kurbo::PathEl::CurveTo(..))).count();
        // One arc per circular piece at most (merged up to 180°), never a biarc pair.
        assert!(arcs <= cubics, "{:?}: {arcs} arcs for {cubics} cubics", it.role);
    }
}

#[test]
fn bezier_paths_fit_within_tolerance() {
    // Tangent Bézier centrelines and bodies (Screen, True) are general cubics.
    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..LayoutOptions::default() };
    for design in [plait(3, 2), plait(2, 2)] {
        let s = layout(&knot(&design), &design, &Style::default(), Purpose::Screen, &opts).unwrap();
        for tol in [0.02, 0.005] {
            for it in s.items.iter().filter(|i| matches!(i.role, Role::Centreline | Role::RibbonBody)) {
                let polys = to_arc_polyline(&it.path, tol);
                let back: BezPath = polys.iter().flat_map(|p| p.to_bezpath()).collect();
                let d = hausdorff(&back, &it.path);
                assert!(d <= tol + 1e-3, "{:?} tol {tol}: {d}", it.role);
                assert!(polys.iter().all(|p| p.vertices.iter().all(|v| v.0.x.is_finite() && v.1.is_finite())));
            }
        }
    }
}

#[test]
fn booleans_trait_is_object_safe_and_default_backend_is_deterministic() {
    let b: &dyn Booleans = &IntOverlay::default();
    let a = square(0.0, 0.0, 10.0);
    let c = Polys::from_path(&Circle::new((10.0, 10.0), 4.0).to_path(0.01), &Tolerances::default());
    let u1 = b.union(&a, &c);
    let u2 = b.union(&a, &c);
    assert_eq!(u1, u2);
    assert!((u1.area() - (100.0 + std::f64::consts::PI * 16.0 * 0.75)).abs() < 0.3, "{}", u1.area());
}
