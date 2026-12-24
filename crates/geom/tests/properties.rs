//! Property tests over random Grids (≤ 8×8, random Breaks and borders) and Styles.

mod common;

use common::*;
use knotwork_core::{Border, Break, Design, GridSource, Side, SideSet};
use knotwork_geom::{
    AlParams, BiarcParams, CurveFamily, Cusp, GeometryMode, LayoutBuilder, LayoutOptions, PassKind, Purpose, Quantity,
    Role, Style, TbParams, flatten, layout, scene_fingerprint,
};
use proptest::prelude::*;

fn design(cols: u32, rows: u32, open: u8, picks: &[(usize, u8)]) -> Design {
    let mut g = GridSource::new(cols, rows);
    if open & 15 != 0 && open & 16 != 0 {
        let sides: Vec<Side> = Side::ALL.into_iter().filter(|s| open & (1 << (*s as u8)) != 0).collect();
        g.border = Border::Open { sides: SideSet::of(&sides) };
    }
    let pivots: Vec<_> = g.user_pivots().collect();
    let mut d = Design::grid(g);
    if !pivots.is_empty() {
        for (i, b) in picks {
            let brk = match b % 3 {
                0 => Break::None,
                1 => Break::Horizontal,
                _ => Break::Vertical,
            };
            d.set_break(pivots[i % pivots.len()], brk).unwrap();
        }
    }
    d
}

fn style(family: u8, cusp: u8, width: f64, angle: f64) -> Style {
    let family = match family % 3 {
        0 => CurveFamily::TangentBezier(TbParams::default()),
        1 => CurveFamily::ArcLine(AlParams::default()),
        _ => CurveFamily::Biarc(BiarcParams::default()),
    };
    let cusp = match cusp % 4 {
        0 => Cusp::Pointed,
        1 => Cusp::Round { r: Quantity::cell(0.34) },
        2 => Cusp::Ogee,
        _ => Cusp::Polygonal { n: 2 },
    };
    Style { family: Some(family), cusp, width: Quantity::cell(width), crossing_angle_deg: angle, ..Style::default() }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..ProptestConfig::default() })]

    #[test]
    fn random_grids(
        cols in 1u32..=8,
        rows in 1u32..=8,
        open in 0u8..32,
        picks in proptest::collection::vec((0usize..200, 0u8..3), 0..24),
        family in 0u8..2,
        cusp in 0u8..4,
        width in 0.15f64..0.35,
        angle in 30.0f64..60.0,
        true_mode in any::<bool>(),
    ) {
        let d = design(cols, rows, open, &picks);
        let k = d.weave().unwrap();
        let st = style(family, cusp, width, angle);
        let mode = if true_mode { GeometryMode::True } else { GeometryMode::Painted };
        let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
        let s = layout(&k, &d, &st, Purpose::Screen, &opts).unwrap();

        // one OverSegment per Crossing, owned by the Knot's over strand
        for c in k.crossings() {
            let over: Vec<_> = items(&s, Role::OverSegment).filter(|i| i.prov.crossing == Some(c.id.0)).collect();
            prop_assert_eq!(over.len(), 1);
            prop_assert_eq!(over[0].prov.strand, Some(c.over.strand.0));
            prop_assert_eq!(over[0].prov.pass, Some(PassKind::Over));
            prop_assert_eq!(items(&s, Role::UnderHidden).filter(|i| i.prov.crossing == Some(c.id.0)).count(), 1);
        }
        // centrelines match strands
        let cls: Vec<_> = items(&s, Role::Centreline).collect();
        prop_assert_eq!(cls.len(), k.strands().len());
        for (c, strand) in cls.iter().zip(k.strands()) {
            let closed = matches!(c.path.elements().last(), Some(knotwork_geom::kurbo::PathEl::ClosePath));
            prop_assert_eq!(closed, strand.closed);
        }
        // finite
        prop_assert!(s.bounds.x0.is_finite() && s.bounds.y1.is_finite());
        for it in &s.items {
            for p in flatten(&it.path, 0.1) {
                prop_assert!(p.x.is_finite() && p.y.is_finite());
            }
        }
        // gap length where not clamped
        let o: f64 = s.outline_mm.iter().sum();
        let dil = s.width_mm / 2.0 + s.gap_mm + o;
        for c in &s.crossings {
            let n = items(&s, Role::UnderPiece)
                .filter(|i| i.prov.crossing == Some(c.index) && i.prov.pass == Some(PassKind::Under))
                .count();
            if n == 2 {
                let h = items(&s, Role::UnderHidden).find(|i| i.prov.crossing == Some(c.index)).unwrap();
                let expect = 2.0 * dil / c.angle_deg.to_radians().sin().max(0.2);
                prop_assert!((knotwork_geom::measure(&h.path) - expect).abs() < 0.02);
            }
        }
        // True-mode bodies cover the centreline outside the under-gaps
        if true_mode {
            let bad = uncovered_centreline(&s, 0.3);
            prop_assert!(bad.is_empty(), "{} uncovered, first {:?}", bad.len(), bad.first());
        }
        // builder == layout; determinism
        let mut b = LayoutBuilder::new(&k, &d, &st, Purpose::Screen, &opts).unwrap();
        while !b.step(2).is_finished() {}
        let inc = b.finish().unwrap();
        prop_assert_eq!(scene_fingerprint(&s), scene_fingerprint(&inc));
        prop_assert!(s == inc);
    }

    #[test]
    fn cusp_only_changes_cusp_pieces(
        cols in 1u32..=6,
        rows in 1u32..=6,
        picks in proptest::collection::vec((0usize..200, 0u8..3), 0..12),
        family in 0u8..2,
        cusp in 1u8..4,
    ) {
        let d = design(cols, rows, 0, &picks);
        let k = d.weave().unwrap();
        let a = style(family, 0, 0.3, 45.0);
        let b = style(family, cusp, 0.3, 45.0);
        let opts = LayoutOptions::default();
        let sa = layout(&k, &d, &a, Purpose::Screen, &opts).unwrap();
        let sb = layout(&k, &d, &b, Purpose::Screen, &opts).unwrap();
        // Equal but for where each OverSegment starts along its Strand (the arc
        // length before it depends on the Cusps), and but for the OverSegments
        // of crossings whose over or under piece carries a Cusp: the reach of a
        // halo follows the under Ribbon's edges, which a Cusp inside the halo
        // reshapes.
        let xs = |s: &knotwork_geom::Scene| {
            s.crossings.iter().map(|c| knotwork_geom::CrossingInfo { over_s_mm: 0.0, ..c.clone() }).collect::<Vec<_>>()
        };
        prop_assert_eq!(xs(&sa), xs(&sb));
        let cusped = |s: &knotwork_geom::Scene| {
            items(s, Role::Cusp).map(|i| (i.prov.strand, i.prov.piece)).collect::<std::collections::BTreeSet<_>>()
        };
        let cusp_pieces: std::collections::BTreeSet<_> = cusped(&sa).union(&cusped(&sb)).copied().collect();
        let cusp_crossings: std::collections::BTreeSet<u32> = sa
            .items
            .iter()
            .filter(|i| matches!(i.role, Role::OverSegment | Role::UnderHidden))
            .filter(|i| cusp_pieces.contains(&(i.prov.strand, i.prov.piece)))
            .filter_map(|i| i.prov.crossing)
            .collect();
        let over = |s: &knotwork_geom::Scene| {
            items(s, Role::OverSegment)
                .filter(|i| !i.prov.crossing.is_some_and(|c| cusp_crossings.contains(&c)))
                .map(|i| (i.prov, d_of(i)))
                .collect::<Vec<_>>()
        };
        prop_assert_eq!(over(&sa), over(&sb));
        let hidden = |s: &knotwork_geom::Scene| items(s, Role::UnderHidden).map(|i| (i.prov, d_of(i))).collect::<Vec<_>>();
        prop_assert_eq!(hidden(&sa), hidden(&sb));
    }
}

fn d_of(i: &knotwork_geom::SceneItem) -> String {
    d(&i.path)
}
