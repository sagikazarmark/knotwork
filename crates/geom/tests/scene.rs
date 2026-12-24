//! Seam S2 invariants on the fixture designs.

mod common;

use std::collections::BTreeSet;

use common::*;
use knotwork_geom::{
    AlParams, BiarcParams, CurveFamily, Cusp, Error, GeometryMode, LayoutBuilder, LayoutOptions, PassKind, Purpose,
    Quantity, Role, Scene, StrokeStyle, Style, TbParams, Warning, flatten, layout, measure, mode_for, resolve_style,
    scene_fingerprint,
};

fn families() -> [CurveFamily; 3] {
    [
        CurveFamily::TangentBezier(TbParams::default()),
        CurveFamily::ArcLine(AlParams::default()),
        CurveFamily::Biarc(BiarcParams::default()),
    ]
}

#[test]
fn skeleton_checkpoint_precedes_detail_and_preserves_final_scene() {
    each_case(|name, design, style, mode| {
        let knot = knot(design);
        let options = LayoutOptions { mode: Some(mode), ..Default::default() };
        let expected = layout(&knot, design, style, Purpose::Screen, &options).unwrap();
        let mut builder =
            LayoutBuilder::new(&knot, design, style, Purpose::Screen, &options).unwrap().with_skeleton_checkpoint();
        assert!(builder.take_skeleton().is_none());
        while !builder.skeleton_ready() {
            assert!(!builder.step(2000).is_finished(), "{name}: checkpoint before completion");
        }
        let preview = builder.take_skeleton().unwrap();
        assert!(builder.take_skeleton().is_none(), "one checkpoint only");
        assert!(preview.crossings.is_empty() && preview.regions.is_empty());
        assert!(preview.items.iter().all(|i| i.role == Role::Centreline));
        let final_lines: Vec<_> = expected.items.iter().filter(|i| i.role == Role::Centreline).collect();
        assert_eq!(preview.items.iter().collect::<Vec<_>>(), final_lines, "{name}: exact centrelines");
        assert_eq!(preview.construction, expected.construction, "{name}: construction reuse");
        assert_eq!(builder.finish().unwrap(), expected, "{name}: checkpoint must not alter final geometry");
    });
}

fn scene(design: &knotwork_core::Design, style: &Style, mode: GeometryMode) -> Scene {
    let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
    layout(&knot(design), design, style, Purpose::Screen, &opts).unwrap()
}

fn each_case(mut f: impl FnMut(&str, &knotwork_core::Design, &Style, GeometryMode)) {
    for (name, design) in fixtures() {
        for family in families() {
            for cusp in [Cusp::Pointed, Cusp::Round { r: Quantity::cell(0.34) }, Cusp::Ogee, Cusp::Polygonal { n: 2 }] {
                for mode in [GeometryMode::Painted, GeometryMode::True] {
                    let style = Style { family: Some(family), cusp, ..Style::default() };
                    f(name, &design, &style, mode);
                }
            }
        }
    }
}

#[test]
fn crossings_have_one_over_segment_and_one_gap() {
    each_case(|name, design, style, mode| {
        let k = knot(design);
        let s = scene(design, style, mode);
        assert_eq!(s.crossings.len(), k.crossings().len(), "{name}");
        for c in k.crossings() {
            let over: Vec<_> = items(&s, Role::OverSegment).filter(|i| i.prov.crossing == Some(c.id.0)).collect();
            assert_eq!(over.len(), 1, "{name}: crossing {}", c.id.0);
            assert_eq!(over[0].prov.strand, Some(c.over.strand.0), "{name}");
            assert_eq!(over[0].prov.pass, Some(PassKind::Over));
            let hidden: Vec<_> = items(&s, Role::UnderHidden).filter(|i| i.prov.crossing == Some(c.id.0)).collect();
            assert_eq!(hidden.len(), 1, "{name}: crossing {}", c.id.0);
            assert_eq!(hidden[0].prov.strand, Some(c.under.strand.0), "{name}");
            let info = &s.crossings[c.id.0 as usize];
            assert_eq!(info.over, c.over.strand.0);
            assert_eq!(info.under, c.under.strand.0);
            assert!((info.over_tangent.hypot() - 1.0).abs() < 1e-9);
        }
    });
}

#[test]
fn one_centreline_per_strand_with_matching_closure() {
    each_case(|name, design, style, mode| {
        let k = knot(design);
        let s = scene(design, style, mode);
        let cls: Vec<_> = items(&s, Role::Centreline).collect();
        assert_eq!(cls.len(), k.strands().len(), "{name}");
        for (c, strand) in cls.iter().zip(k.strands()) {
            assert_eq!(c.prov.strand, Some(strand.id.0));
            let closed = matches!(c.path.elements().last(), Some(knotwork_geom::kurbo::PathEl::ClosePath));
            assert_eq!(closed, strand.closed, "{name}");
        }
        assert_eq!(s.strands.len(), k.strands().len());
        for (info, strand) in s.strands.iter().zip(k.strands()) {
            assert_eq!(info.closed, strand.closed);
            assert_eq!(info.crossings as usize, strand.passes.len());
            assert!(info.length_mm > 0.0);
        }
    });
}

#[test]
fn everything_is_finite() {
    each_case(|name, design, style, mode| {
        let s = scene(design, style, mode);
        assert!(s.bounds.x0.is_finite() && s.bounds.x1.is_finite() && s.bounds.area() > 0.0, "{name}");
        for it in &s.items {
            for p in flatten(&it.path, 0.05) {
                assert!(p.x.is_finite() && p.y.is_finite(), "{name}");
                assert!(s.bounds.inflate(1e-6, 1e-6).contains(p), "{name}: {p:?} outside {:?}", s.bounds);
            }
        }
        for r in &s.regions {
            assert!(r.centroid.x.is_finite() && r.centroid.y.is_finite());
        }
    });
}

#[test]
fn true_mode_produces_bodies_and_painted_does_not() {
    for (name, design) in fixtures() {
        let t = scene(&design, &Style::default(), GeometryMode::True);
        let p = scene(&design, &Style::default(), GeometryMode::Painted);
        assert!(items(&t, Role::RibbonBody).count() > 0, "{name}");
        assert_eq!(items(&p, Role::RibbonBody).count(), 0, "{name}");
        assert!(items(&p, Role::RibbonEdge).count() > 0, "{name}");
        assert_eq!(t.mode, GeometryMode::True);
        assert_eq!(p.mode, GeometryMode::Painted);
        for b in items(&t, Role::RibbonBody) {
            assert!(b.prov.strand.is_some());
        }
    }
}

/// UnderHidden spans exactly `2·(w/2 + g + o)/|sin φ|` along the under centreline.
#[test]
fn gap_length_matches_formula() {
    for (name, design) in fixtures() {
        for family in families() {
            let style = Style { family: Some(family), ..Style::default() };
            let s = scene(&design, &style, GeometryMode::True);
            let o: f64 = s.outline_mm.iter().sum();
            let dil = s.width_mm / 2.0 + s.gap_mm + o;
            for c in &s.crossings {
                let pieces = items(&s, Role::UnderPiece)
                    .filter(|i| i.prov.crossing == Some(c.index) && i.prov.pass == Some(PassKind::Under))
                    .count();
                if pieces < 2 {
                    continue; // clamped at a piece boundary
                }
                let hidden = items(&s, Role::UnderHidden).find(|i| i.prov.crossing == Some(c.index)).unwrap();
                let sin = c.angle_deg.to_radians().sin().max(0.2);
                let expect = 2.0 * dil / sin;
                let got = measure(&hidden.path);
                assert!((got - expect).abs() < 0.02, "{name}: crossing {} gap {got} vs {expect}", c.index);
            }
        }
    }
}

/// True-mode under ribbons stop exactly `w/2 + g + o` from the over centreline
/// (or at the butt end of the over Pass's halo, as in Painted mode).
#[test]
fn true_trim_clears_the_over_ribbon_by_the_gap() {
    for (name, design) in fixtures() {
        for family in families() {
            let style = Style { family: Some(family), ..Style::default() };
            let s = scene(&design, &style, GeometryMode::True);
            let o: f64 = s.outline_mm.iter().sum();
            let dil = s.width_mm / 2.0 + s.gap_mm + o;
            for c in &s.crossings {
                let over_item = items(&s, Role::OverSegment).find(|i| i.prov.crossing == Some(c.index)).unwrap();
                let over = flatten(&over_item.path, 0.005);
                for e in items(&s, Role::RibbonEdge)
                    .filter(|i| i.prov.crossing == Some(c.index) && i.prov.pass == Some(PassKind::Under))
                {
                    let pts = flatten(&e.path, 0.01);
                    let (a, b) = (pts[0], pts[pts.len() - 1]);
                    let end = if (a - c.at).hypot() < (b - c.at).hypot() { a } else { b };
                    if (end - c.at).hypot() > 2.0 * dil {
                        continue; // the far end of the piece
                    }
                    // An edge that leaves the halo through a butt end is clear of it.
                    let fine = flatten(&over_item.path, 1e-5);
                    let (p0, p1, n) = (fine[0], fine[1], fine.len());
                    let (q0, q1) = (fine[n - 2], fine[n - 1]);
                    let u0 = (p1 - p0).normalize();
                    let u1 = (q1 - q0).normalize();
                    if (end - p0).dot(u0) < 0.05 || (end - q1).dot(u1) > -0.05 {
                        continue;
                    }
                    let dist = dist_to_poly_butt(end, &over);
                    assert!(dist > dil - 0.02, "{name}: crossing {} edge end {dist} < {dil}", c.index);
                }
            }
        }
    }
}

/// True mode: a Strand's bodies cover its whole centreline except the under-gaps
/// (regression: the last piece of a closed Strand lost its body before its gap).
#[test]
fn true_bodies_cover_the_centreline_outside_gaps() {
    each_case(|name, design, style, mode| {
        if mode != GeometryMode::True {
            return;
        }
        let s = scene(design, style, mode);
        let bad = uncovered_centreline(&s, 0.3);
        assert!(
            bad.is_empty(),
            "{name} {:?} {:?}: {} uncovered, first {:?}",
            style.family,
            style.cusp,
            bad.len(),
            bad[0]
        );
    });
}

/// Ribbon edges keep the Width away from cusps and mitres.
#[test]
fn ribbon_width_is_constant() {
    for (name, design) in fixtures() {
        for family in families() {
            let style = Style { family: Some(family), ..Style::default() };
            let s = scene(&design, &style, GeometryMode::Painted);
            let h = s.width_mm / 2.0;
            let mut near = 0usize;
            let mut total = 0usize;
            for e in items(&s, Role::RibbonEdge) {
                let cl = piece_centre(&s, e.prov.strand, e.prov.piece);
                for p in flatten(&e.path, 0.01) {
                    let dist = dist_to_polys(p, &cl);
                    assert!(dist > h - 0.05, "{name}: edge point {dist} inside the ribbon (h = {h})");
                    assert!(dist < 3.0 * h + 0.05, "{name}: edge point {dist} beyond the mitre limit");
                    total += 1;
                    if (dist - h).abs() < 0.04 {
                        near += 1;
                    }
                }
            }
            assert!(near as f64 >= 0.9 * total as f64, "{name}: only {near}/{total} at the width");
        }
    }
}

#[test]
fn builder_equals_layout_and_is_deterministic() {
    for (name, design) in fixtures() {
        let k = knot(&design);
        let style = Style::default();
        let opts = LayoutOptions { mode: Some(GeometryMode::True), ..LayoutOptions::default() };
        let one = layout(&k, &design, &style, Purpose::Screen, &opts).unwrap();
        let mut b = LayoutBuilder::new(&k, &design, &style, Purpose::Screen, &opts).unwrap();
        let mut steps = 0;
        loop {
            let p = b.step(1);
            steps += 1;
            assert!(p.done <= p.total);
            if p.is_finished() {
                break;
            }
        }
        assert!(steps >= k.strands().len().min(1), "{name}");
        let inc = b.finish().unwrap();
        assert_eq!(one, inc, "{name}");
        let again = layout(&k, &design, &style, Purpose::Screen, &opts).unwrap();
        assert_eq!(scene_fingerprint(&one), scene_fingerprint(&again), "{name}");
        assert_eq!(scene_fingerprint(&one), scene_fingerprint(&inc), "{name}");
    }
}

/// Changing only the Cusp changes only Cusp items and the pieces that contain them.
#[test]
fn cusp_changes_only_cusp_pieces() {
    for (name, design) in fixtures() {
        for family in families() {
            for mode in [GeometryMode::Painted, GeometryMode::True] {
                let base = Style { family: Some(family), ..Style::default() };
                let a = scene(&design, &base, mode);
                for cusp in [Cusp::Round { r: Quantity::cell(0.34) }, Cusp::Ogee, Cusp::Polygonal { n: 3 }] {
                    let b = scene(&design, &Style { cusp, ..base.clone() }, mode);
                    // Equal but for where OverSegments start along their Strands.
                    let xs = |s: &knotwork_geom::Scene| {
                        s.crossings
                            .iter()
                            .map(|c| knotwork_geom::CrossingInfo { over_s_mm: 0.0, ..c.clone() })
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(xs(&a), xs(&b), "{name}");
                    let cusp_pieces: BTreeSet<(Option<u32>, u32)> = items(&a, Role::Cusp)
                        .chain(items(&b, Role::Cusp))
                        .map(|i| (i.prov.strand, i.prov.piece))
                        .collect();
                    // Ribbon edges/bodies may also change in the pieces adjacent to a cusp
                    // (the join at the cusp's end is re-mitred).
                    let last: std::collections::BTreeMap<Option<u32>, u32> =
                        a.items.iter().fold(Default::default(), |mut m, i| {
                            let e = m.entry(i.prov.strand).or_insert(0);
                            *e = (*e).max(i.prov.piece);
                            m
                        });
                    let near_cusp = |strand: Option<u32>, piece: u32| {
                        let n = last.get(&strand).copied().unwrap_or(0) + 1;
                        [piece, (piece + 1) % n, (piece + n - 1) % n]
                            .iter()
                            .any(|p| cusp_pieces.contains(&(strand, *p)))
                    };
                    for role in
                        [Role::OverSegment, Role::UnderHidden, Role::UnderPiece, Role::RibbonEdge, Role::RibbonBody]
                    {
                        let ribbon = matches!(role, Role::RibbonEdge | Role::RibbonBody);
                        let set = |s: &Scene| -> BTreeSet<(Option<u32>, u32, String)> {
                            items(s, role)
                                .filter(|i| !cusp_pieces.contains(&(i.prov.strand, i.prov.piece)))
                                .filter(|i| !ribbon || !near_cusp(i.prov.strand, i.prov.piece))
                                .map(|i| (i.prov.strand, i.prov.piece, d(&i.path)))
                                .collect()
                        };
                        assert_eq!(set(&a), set(&b), "{name} {role:?} {cusp:?}");
                    }
                    // OverSegments never contain a cusp, so they are all identical.
                    let over = |s: &Scene| items(s, Role::OverSegment).map(|i| d(&i.path)).collect::<Vec<_>>();
                    assert_eq!(over(&a), over(&b), "{name} {cusp:?}");
                }
            }
        }
    }
}

#[test]
fn plait_counts_and_summary() {
    let design = plait(2, 3);
    let s = scene(&design, &Style::default(), GeometryMode::Painted);
    assert_eq!(s.summary.source_label, "2×3 grid");
    assert_eq!(s.summary.validity, "alternating");
    assert_eq!((s.summary.strands, s.summary.crossings), (1, 7));
    assert_eq!(s.strands.len(), 1);
    assert!(s.crossings.iter().all(|c| (c.angle_deg - 90.0).abs() < 1e-9));
    // crossing sites are the interior pivots
    let mut at: Vec<(i64, i64)> =
        s.crossings.iter().map(|c| ((c.at.x * 10.0).round() as i64, (c.at.y * 10.0).round() as i64)).collect();
    at.sort();
    assert_eq!(at, vec![(50, 100), (50, 200), (100, 50), (100, 150), (100, 250), (150, 100), (150, 200)]);
    let con = s.construction.as_ref().unwrap();
    assert_eq!(con.primary_dots.len(), 12);
    assert_eq!(con.secondary_dots.len(), 6);
    assert_eq!(con.pivots.len(), 7);
    assert_eq!(s.width_mm, 3.0);
    assert_eq!(s.gap_mm, 1.5);
    assert!((s.outline_mm[0] - 0.45).abs() < 1e-12);
    assert!(s.warnings.contains(&Warning::TouchingWidth { width_mm: 3.0, cell_mm: 10.0 }));
    // bounds: the panel (20 × 30) plus nothing beyond the ribbon and kerb
    assert!(s.bounds.x0 > -0.5 && s.bounds.y0 > -0.5 && s.bounds.x1 < 20.5 && s.bounds.y1 < 30.5, "{:?}", s.bounds);
    assert!(s.bounds.x0 < 1.0 && s.bounds.x1 > 19.0);
    assert_eq!(s.regions.len(), knot(&design).regions().len());
    assert!(s.regions.iter().filter(|r| r.outer).count() == 1);
}

#[test]
fn validity_text_and_labels() {
    let all = fixtures();
    let get = |n: &str| all.iter().find(|(m, _)| *m == n).unwrap().1.clone();
    let s = scene(&get("flip-one-crossing"), &Style::default(), GeometryMode::Painted);
    assert_eq!(s.summary.validity, "non-alternating");
    let s = scene(&get("open-border-4x4"), &Style::default(), GeometryMode::True);
    assert_eq!(s.summary.validity, "open");
    assert!(s.strands.iter().any(|st| !st.closed));
    let s = scene(&get("free-triangle-trefoil"), &Style::default(), GeometryMode::Painted);
    assert_eq!(s.summary.source_label, "free graph, 3 vertices");
    assert!(s.construction.is_none());
    assert_eq!((s.summary.strands, s.summary.crossings), (1, 3));
    let s = scene(&get("half-row-4x1.5"), &Style::default(), GeometryMode::Painted);
    assert_eq!(s.summary.source_label, "4×1.5 grid");
}

#[test]
fn crossing_angle_changes_port_directions() {
    let design = plait(3, 3);
    for deg in [30.0, 45.0, 60.0, 80.0] {
        let style = Style { crossing_angle_deg: deg, ..Style::default() };
        let s = scene(&design, &style, GeometryMode::Painted);
        let two = 2.0 * f64::clamp(deg, 30.0, 60.0);
        let expect = two.min(180.0 - two);
        for c in &s.crossings {
            assert!((c.angle_deg - expect).abs() < 1e-6, "{deg}: {}", c.angle_deg);
        }
    }
}

#[test]
fn resolve_style_units() {
    let r = resolve_style(&Style::default(), Purpose::Screen).unwrap();
    assert_eq!((r.cell_mm, r.width_mm, r.gap_mm), (10.0, 3.0, 1.5));
    assert!((r.outline_mm[0] - 0.45).abs() < 1e-12);
    assert!(matches!(r.family, CurveFamily::TangentBezier(_)));
    assert!((r.cusp_radius_mm - 3.4).abs() < 1e-12);
    let r = resolve_style(&Style::default(), Purpose::Laser).unwrap();
    assert!(matches!(r.family, CurveFamily::ArcLine(_)));
    assert_eq!(r.turn_radius_mm, 5.0);
    // WidthRatio kerbs clamp to 0.2–0.6 mm
    let thin = Style { width: Quantity::mm(1.0), ..Style::default() };
    assert_eq!(resolve_style(&thin, Purpose::Screen).unwrap().outline_mm, vec![0.2]);
    let wide = Style { width: Quantity::mm(8.0), ..Style::default() };
    assert_eq!(resolve_style(&wide, Purpose::Screen).unwrap().outline_mm, vec![0.6]);
    let line = Style { stroke: StrokeStyle::Centreline { width_mm: 0.35 }, ..Style::default() };
    assert!(resolve_style(&line, Purpose::Screen).unwrap().outline_mm.is_empty());
    let angle = Style { crossing_angle_deg: 75.0, ..Style::default() };
    assert_eq!(resolve_style(&angle, Purpose::Screen).unwrap().crossing_angle_deg, 60.0);
    let stitch = Style { width: Quantity::stitches(2.0), ..Style::default() };
    assert!(matches!(resolve_style(&stitch, Purpose::Chart), Err(Error::MissingContext(_))));
    let inch = Style { width: Quantity::inches(0.1), ..Style::default() };
    assert!((resolve_style(&inch, Purpose::Print).unwrap().width_mm - 2.54).abs() < 1e-12);
    let huge = Style { width: Quantity::mm(20.0), ..Style::default() };
    assert!(matches!(resolve_style(&huge, Purpose::Screen), Err(Error::WidthTooLarge { .. })));
    let round = Style { cusp: Cusp::Round { r: Quantity::mm(2.0) }, ..Style::default() };
    assert_eq!(resolve_style(&round, Purpose::Screen).unwrap().cusp_radius_mm, 2.0);
}

#[test]
fn mode_follows_purpose_and_is_forced() {
    let design = plait(2, 2);
    let k = knot(&design);
    let style = Style::default();
    assert_eq!(mode_for(Purpose::Screen, &style), GeometryMode::Painted);
    let s = layout(&k, &design, &style, Purpose::Laser, &LayoutOptions::default()).unwrap();
    assert_eq!(s.mode, GeometryMode::True);
    let opts =
        LayoutOptions { mode: Some(GeometryMode::Painted), frame_margin_mm: Some(5.0), ..LayoutOptions::default() };
    let s = layout(&k, &design, &style, Purpose::CutStencil, &opts).unwrap();
    assert_eq!(s.mode, GeometryMode::True);
    assert!(s.warnings.iter().any(|w| matches!(w, Warning::ModeForced { .. })));
    let f = s.frame.unwrap();
    assert!((f.x0 - (s.bounds.x0 - 5.0)).abs() < 1e-9);
}

#[test]
fn tight_turns_are_culled_and_reported() {
    // A narrow Wall-across bounce with a wide ribbon folds the inner offset.
    let mut design = plait(3, 3);
    design.set_break(knotwork_core::Pivot::new(2, 3), knotwork_core::Break::Vertical).unwrap();
    let style = Style {
        family: Some(CurveFamily::TangentBezier(TbParams {
            meta_offset: knotwork_geom::MetaOffset::Mm(4.5),
            ..TbParams::default()
        })),
        width: Quantity::cell(0.45),
        ..Style::default()
    };
    let s = scene(&design, &style, GeometryMode::True);
    assert!(s.warnings.iter().any(|w| matches!(w, Warning::TightTurn { .. })), "{:?}", s.warnings);
    // culled edges stay outside the ribbon
    let h = s.width_mm / 2.0;
    for e in items(&s, Role::RibbonEdge) {
        let cl = piece_centre(&s, e.prov.strand, e.prov.piece);
        for p in flatten(&e.path, 0.01) {
            assert!(dist_to_polys(p, &cl) > h - 0.06);
        }
    }
}

#[test]
fn items_are_in_canonical_order() {
    for (name, design) in fixtures() {
        let s = scene(&design, &Style::default(), GeometryMode::True);
        let keys: Vec<_> = s.items.iter().map(|i| (i.layer, i.prov.strand, i.prov.piece, i.role)).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "{name}");
    }
}

#[test]
fn isolated_vertex_is_a_circle() {
    let mut g = knotwork_core::FreeSource::new();
    g.add_vertex([0.0, 0.0]);
    let design = knotwork_core::Design::free(g);
    let s = scene(&design, &Style::default(), GeometryMode::True);
    assert_eq!(s.strands.len(), 1);
    assert!((s.strands[0].length_mm - 2.0 * std::f64::consts::PI * 3.5).abs() < 0.01);
    assert_eq!(items(&s, Role::RibbonBody).count(), 1);
}

#[test]
fn twenty_by_twenty_layout_budget() {
    let design = plait(20, 20);
    let k = knot(&design);
    let t = std::time::Instant::now();
    let s = layout(&k, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    let ms = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!(s.strands.len(), 20);
    // generous in debug builds; the release figure is printed by the debug_svg example
    assert!(ms < 2000.0, "{ms} ms");
}

#[test]
fn free_graph_slide_and_bend() {
    use knotwork_core::{EdgeState, FreeSource};
    // A square with one diagonal; the second diagonal is a bent parallel route.
    let mut g = FreeSource::new();
    let v: Vec<_> = [[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [0.0, 30.0]].iter().map(|p| g.add_vertex(*p)).collect();
    for i in 0..4 {
        g.add_edge(v[i], v[(i + 1) % 4]);
    }
    let diag = g.add_edge(v[0], v[2]);
    let par = g.add_edge(v[0], v[1]);
    g.edges.get_mut(&par).unwrap().bend = 1;
    g.edges.get_mut(&diag).unwrap().state = EdgeState::WallAlong;
    let design = knotwork_core::Design::free(g);
    for slide in [0.5, 0.3] {
        let style = Style { slide, ..Style::default() };
        for family in families() {
            let style = Style { family: Some(family), ..style.clone() };
            let s = scene(&design, &style, GeometryMode::True);
            assert_eq!(s.crossings.len(), knot(&design).crossings().len());
            assert!(items(&s, Role::RibbonBody).count() > 0);
        }
    }
    // Loops are not laid out yet.
    let mut g = FreeSource::new();
    let a = g.add_vertex([0.0, 0.0]);
    g.add_edge(a, a);
    let design = knotwork_core::Design::free(g);
    let k = knot(&design);
    assert!(matches!(
        layout(&k, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()),
        Err(Error::Unsupported(_))
    ));
}

#[test]
fn terminations_end_in_points() {
    use knotwork_core::{DartRef, EdgeEnd, EdgeRef, Hand, Pivot, Termination, TerminationKind};
    let mut design = plait(4, 2);
    for (x, hand) in [(2, Hand::Left), (6, Hand::Left)] {
        design.terminations.push(Termination {
            at: DartRef { edge: EdgeRef::Pivot(Pivot::new(x, 1)), end: EdgeEnd::A, hand },
            kind: TerminationKind::Point,
        });
    }
    let k = knot(&design);
    assert!(k.strands().iter().any(|s| !s.closed));
    for family in families() {
        for mode in [GeometryMode::Painted, GeometryMode::True] {
            let s = scene(&design, &Style { family: Some(family), ..Style::default() }, mode);
            assert!(s.summary.validity.contains("open"), "{}", s.summary.validity);
            let open: Vec<_> = s.strands.iter().filter(|st| !st.closed).collect();
            assert!(!open.is_empty());
            for st in open {
                let c = items(&s, Role::Centreline).find(|i| i.prov.strand == Some(st.index)).unwrap();
                assert!(!matches!(c.path.elements().last(), Some(knotwork_geom::kurbo::PathEl::ClosePath)));
            }
        }
    }
}

/// The Biarc family: every Centreline piece is a line or a
/// circular arc (its cubics are arc approximations: constant distance from
/// one centre), a symmetric span is one arc, and a Pointed Cusp is an arch
/// whose two arcs meet at a corner — no straight mitre legs.
#[test]
fn biarc_family_draws_lines_and_arcs_only() {
    use knotwork_geom::kurbo::{CubicBez, ParamCurve, PathSeg, Point};
    let circle_of = |c: &CubicBez| -> Option<(Point, f64)> {
        // The circumcentre of p0, the midpoint and p3.
        let (a, m, b) = (c.p0, c.eval(0.5), c.p3);
        let d = 2.0 * (a.x * (m.y - b.y) + m.x * (b.y - a.y) + b.x * (a.y - m.y));
        if d.abs() < 1e-12 {
            return None;
        }
        let (a2, m2, b2) = (a.x * a.x + a.y * a.y, m.x * m.x + m.y * m.y, b.x * b.x + b.y * b.y);
        let centre = Point::new(
            (a2 * (m.y - b.y) + m2 * (b.y - a.y) + b2 * (a.y - m.y)) / d,
            (a2 * (b.x - m.x) + m2 * (a.x - b.x) + b2 * (m.x - a.x)) / d,
        );
        Some((centre, (a - centre).hypot()))
    };
    let is_arc_or_line = |seg: &PathSeg| match seg {
        PathSeg::Line(_) => true,
        PathSeg::Quad(_) => false,
        PathSeg::Cubic(c) => circle_of(c).is_some_and(|(centre, r)| {
            (1..8).all(|i| ((c.eval(f64::from(i) / 8.0) - centre).hypot() - r).abs() < 1e-3 * r.max(1.0))
        }),
    };
    for (name, design) in fixtures() {
        for cusp in [Cusp::Pointed, Cusp::Round { r: Quantity::cell(0.34) }] {
            let style = Style { family: Some(CurveFamily::Biarc(BiarcParams::default())), cusp, ..Style::default() };
            let s = scene(&design, &style, GeometryMode::Painted);
            for it in items(&s, Role::Centreline) {
                for seg in it.path.segments() {
                    assert!(is_arc_or_line(&seg), "{name} {cusp:?}: {seg:?} is neither a line nor an arc");
                }
            }
        }
    }
    // Solomon's knot, Pointed: each lobe is two arcs meeting at a corner, and
    // the corner is where the mitre would be (the two 45° legs meet there).
    let design = plait(2, 2);
    let style = Style { family: Some(CurveFamily::Biarc(BiarcParams::default())), ..Style::default() };
    let s = scene(&design, &style, GeometryMode::Painted);
    let cusps: Vec<_> = items(&s, Role::Cusp).collect();
    assert_eq!(cusps.len(), 4);
    for c in cusps {
        let segs: Vec<PathSeg> = c.path.segments().collect();
        assert!(segs.iter().all(|sg| matches!(sg, PathSeg::Cubic(_))), "arch arms are arcs, not mitre lines");
        // A tangent discontinuity somewhere inside: the apex.
        let turn = segs
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let ta = match a {
                    PathSeg::Cubic(c) => c.p3 - c.p2,
                    _ => unreachable!(),
                };
                let tb = match b {
                    PathSeg::Cubic(c) => c.p1 - c.p0,
                    _ => unreachable!(),
                };
                ta.normalize().cross(tb.normalize()).abs()
            })
            .fold(0.0f64, f64::max);
        assert!(turn > 0.5, "the arch has an apex (max tangent turn sin = {turn})");
    }
    // Trefoil (symmetric Free graph): the lobes are single arcs between
    // crossing anchors, so the Centreline has few pieces.
    let design = fixtures().into_iter().find(|f| f.0 == "free-triangle-trefoil").unwrap().1;
    let s = scene(&design, &style, GeometryMode::Painted);
    let cl = items(&s, Role::Centreline).next().unwrap();
    assert!(cl.path.segments().count() <= 24, "{} pieces", cl.path.segments().count());
}

/// The Biarc family's Auto meta offset, `(1 − 1/√2)·|e|`: a Grid turn-back
/// is one arc centred on the Dot beyond the Wall, so a Plait's Centreline has
/// far fewer pieces than with K&C's 0.25; and a pointed arch never dimples —
/// at every offset the Cusp's apex is a convex corner (or the mitre).
#[test]
fn biarc_auto_offset_makes_single_arc_turns_and_arches_are_convex() {
    use knotwork_geom::MetaOffset;
    use knotwork_geom::kurbo::{ParamCurve, ParamCurveDeriv, PathSeg};
    let d = plait(2, 3);
    let pieces = |mo: MetaOffset| {
        let style = Style { family: Some(CurveFamily::Biarc(BiarcParams { meta_offset: mo })), ..Style::default() };
        let s = scene(&d, &style, GeometryMode::Painted);
        items(&s, Role::Centreline).next().unwrap().path.segments().filter(|sg| !matches!(sg, PathSeg::Line(_))).count()
    };
    let auto = pieces(MetaOffset::Auto);
    assert_eq!(auto, pieces(MetaOffset::Mm(10.0 * (1.0 - core::f64::consts::FRAC_1_SQRT_2))));
    assert!(auto < pieces(MetaOffset::Mm(2.5)), "{auto} arcs at Auto vs {} at 0.25", pieces(MetaOffset::Mm(2.5)));
    // Convex apex at every offset: within a Cusp, the only tangent discontinuity
    // turns the same way as the Cusp as a whole.
    let tref = fixtures().into_iter().find(|f| f.0 == "free-triangle-trefoil").unwrap().1;
    for mo in [MetaOffset::Auto, MetaOffset::Mm(1.0), MetaOffset::Mm(2.5), MetaOffset::Mm(4.0), MetaOffset::Mm(8.0)] {
        for design in [&d, &tref] {
            let style = Style { family: Some(CurveFamily::Biarc(BiarcParams { meta_offset: mo })), ..Style::default() };
            let s = scene(design, &style, GeometryMode::Painted);
            for c in items(&s, Role::Cusp) {
                let segs: Vec<PathSeg> = c.path.segments().collect();
                let dir = |sg: &PathSeg, t: f64| match sg {
                    PathSeg::Line(l) => l.p1 - l.p0,
                    PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
                    PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
                };
                let whole = dir(&segs[0], 0.0).cross(dir(segs.last().unwrap(), 1.0));
                for w in segs.windows(2) {
                    let kink = dir(&w[0], 1.0).normalize().cross(dir(&w[1], 0.0).normalize());
                    assert!(
                        kink.abs() < 1e-6 || kink * whole > 0.0,
                        "{mo:?}: a re-entrant corner in a Cusp (kink {kink}, cusp turn {whole})"
                    );
                }
            }
        }
    }
}

/// The two Style-fixable Grid warnings: `GapOverlap` when
/// `w/2 + g + o` passes half the distance between crossings, `WallOverlap`
/// when `w + 2o` passes the `2·meta_offset` between the Strands at a Wall —
/// and neither on the Dense preset's numbers.
#[test]
fn gap_and_wall_overlap_warnings_follow_their_limits() {
    use knotwork_geom::{Kerb, MetaOffset, Paint, TbParams, Warning};
    let with = |width: f64, gap_w: f64, outline_w: f64, meta: MetaOffset| Style {
        width: Quantity::cell(width),
        gap: Quantity::width(gap_w),
        stroke: StrokeStyle::Ribbon {
            outline: Some(Kerb {
                width: Quantity::width(outline_w),
                colour: Paint::Colour(knotwork_geom::Rgba::BLACK),
            }),
        },
        family: Some(CurveFamily::TangentBezier(TbParams { meta_offset: meta, ..TbParams::default() })),
        ..Style::default()
    };
    let gap = |s: &Scene| s.warnings.iter().any(|w| matches!(w, Warning::GapOverlap { .. }));
    let wall = |s: &Scene| s.warnings.iter().any(|w| matches!(w, Warning::WallOverlap { .. }));
    let breaks = fixtures().into_iter().find(|f| f.0 == "frame-5x7-breaks").unwrap().1;
    // The default Style: 1.5 + 1.5 + 0.45 = 3.45 < 3.536 mm; 3 + 0.9 < 5 mm.
    let s = scene(&breaks, &Style::default(), GeometryMode::Painted);
    assert!(!gap(&s) && !wall(&s), "{:?}", s.warnings);
    // Width 0.45 with the default ratios: 2.25 + 2.25 + 0.9 > 3.536 and 4.5 + 1.8 > 5.
    let s = scene(&breaks, &with(0.45, 0.5, 0.2, MetaOffset::Auto), GeometryMode::Painted);
    assert!(gap(&s) && wall(&s), "{:?}", s.warnings);
    if let Some(Warning::GapOverlap { limit_mm, .. }) =
        s.warnings.iter().find(|w| matches!(w, Warning::GapOverlap { .. }))
    {
        assert!((limit_mm - 10.0 / (2.0 * core::f64::consts::SQRT_2)).abs() < 1e-9);
    }
    if let Some(Warning::WallOverlap { spacing_mm, .. }) =
        s.warnings.iter().find(|w| matches!(w, Warning::WallOverlap { .. }))
    {
        assert!((spacing_mm - 5.0).abs() < 1e-9, "2 × 0.25 cell");
    }
    // The Dense preset's numbers clear both: 2.5 + 0.5 + 0.5 = 3.5 < 3.536; 5 + 1 ≤ 6.
    let s = scene(&breaks, &with(0.5, 0.1, 0.1, MetaOffset::Ratio(0.3)), GeometryMode::Painted);
    assert!(!gap(&s) && !wall(&s), "{:?}", s.warnings);
    // A Plait has no Walls: Width 0.55 overlaps nothing at a Wall, but its gaps reach.
    let s = scene(&plait(4, 4), &with(0.55, 0.5, 0.2, MetaOffset::Auto), GeometryMode::Painted);
    assert!(gap(&s) && !wall(&s), "{:?}", s.warnings);
}

/// The Grid crossing slide: `Style.slide` moves every Grid crossing
/// along its cell edge to that fraction of the way from the even-parity
/// corner Dot to the odd one — on a 2×2 all four towards or away from the
/// centre — and the lobes follow; ½ is the Pivot and changes nothing;
/// run-offs stay put; the `GapOverlap` limit shrinks with the crossings'
/// distance; the Free graph's slide is untouched.
#[test]
fn grid_crossing_slide_moves_crossings_along_their_cell_edges() {
    let solomon = plait(2, 2);
    let with = |slide: f64| Style { slide, ..Style::default() };
    let at = |s: &Scene| {
        let mut v: Vec<(i64, i64)> =
            s.crossings.iter().map(|c| ((c.at.x * 1e3).round() as i64, (c.at.y * 1e3).round() as i64)).collect();
        v.sort_unstable();
        v
    };
    let default = scene(&solomon, &Style::default(), GeometryMode::Painted);
    assert_eq!(at(&default), vec![(5_000, 10_000), (10_000, 5_000), (10_000, 15_000), (15_000, 10_000)]);
    let half = scene(&solomon, &with(0.5), GeometryMode::Painted);
    assert_eq!(scene_fingerprint(&half), scene_fingerprint(&default), "½ is the Pivot");
    // 0.3: three tenths of the edge from the centre Dot (1, 1), the only even
    // one inside; 0.7: seven tenths from it, i.e. three from the outer Dots.
    let near = scene(&solomon, &with(0.3), GeometryMode::Painted);
    assert_eq!(at(&near), vec![(7_000, 10_000), (10_000, 7_000), (10_000, 13_000), (13_000, 10_000)]);
    let far = scene(&solomon, &with(0.7), GeometryMode::Painted);
    assert_eq!(at(&far), vec![(3_000, 10_000), (10_000, 3_000), (10_000, 17_000), (17_000, 10_000)]);
    // The lobes follow: nearer crossings make bigger holes inside the lobes,
    // so the figure as a whole (bounded by the lobes) shrinks a little, and
    // the reverse; the strands stay smooth closed curves with four crossings.
    assert!(near.bounds.width() < default.bounds.width() && default.bounds.width() < far.bounds.width());
    for s in [&near, &far] {
        assert_eq!(s.strands.len(), 2);
        assert!(s.strands.iter().all(|st| st.closed && st.crossings == 4));
        assert!(!s.warnings.iter().any(|w| matches!(w, Warning::TightTurn { .. })), "{:?}", s.warnings);
    }
    // Nothing below GRID_SLIDE_MIN: 0.1 draws as 0.2.
    assert_eq!(
        scene_fingerprint(&scene(&solomon, &with(0.1), GeometryMode::Painted)),
        scene_fingerprint(&scene(&solomon, &with(knotwork_geom::GRID_SLIDE_MIN), GeometryMode::Painted))
    );
    // The GapOverlap limit is half the shortest distance between crossings:
    // 2·min(t, 1 − t) of the unslid cell/(2√2).
    let dense = Style { width: Quantity::cell(0.45), slide: 0.3, ..Style::default() };
    let s = scene(&plait(4, 4), &dense, GeometryMode::Painted);
    let limit = s.warnings.iter().find_map(|w| match w {
        Warning::GapOverlap { limit_mm, .. } => Some(*limit_mm),
        _ => None,
    });
    let expect = 0.6 * 10.0 / (2.0 * core::f64::consts::SQRT_2);
    assert!(limit.is_some_and(|l| (l - expect).abs() < 1e-9), "{:?}", s.warnings);
    // An open border's run-offs keep their perimeter Pivots.
    let open = fixtures().into_iter().find(|f| f.0 == "open-border-4x4").unwrap().1;
    let s = scene(&open, &with(0.3), GeometryMode::Painted);
    let k = knot(&open);
    let stubs = k.scaffold().edges().filter(|e| k.scaffold().is_stub(*e)).count();
    assert!(stubs > 0);
    let on_pivot =
        s.crossings.iter().filter(|c| (c.at.x - 40.0).abs() < 1e-9 && (c.at.y % 10.0 - 5.0).abs() < 1e-9).count();
    assert_eq!(on_pivot, stubs, "every run-off on its perimeter Pivot");
    // Free graphs slide along their edges as before.
    let tref = fixtures().into_iter().find(|f| f.0 == "free-triangle-trefoil").unwrap().1;
    let a = scene(&tref, &with(0.5), GeometryMode::Painted);
    let b = scene(&tref, &with(0.3), GeometryMode::Painted);
    assert_ne!(at(&a), at(&b));
    assert_eq!(a.crossings.len(), b.crossings.len());
}
