//! Golden Scene summaries: per fixture × {Tangent Bézier, Arc-line} ×
//! {Painted, True} × {Pointed, Round}, item counts per role, the
//! `scene_fingerprint`, and the path data of a few items. Review changes with
//! `cargo insta review` (or `INSTA_UPDATE=always`) and state the reason.

mod common;

use std::collections::BTreeMap;

use common::*;
use knotwork_geom::{
    AlParams, BiarcParams, CurveFamily, Cusp, GeometryMode, LayoutOptions, Purpose, Quantity, Style, TbParams, layout,
    scene_fingerprint,
};
use serde_json::{Value, json};

fn combos(design: &knotwork_core::Design) -> Value {
    let k = knot(design);
    let mut out = Vec::new();
    for (fname, family) in [
        ("tangent-bezier", CurveFamily::TangentBezier(TbParams::default())),
        ("arc-line", CurveFamily::ArcLine(AlParams::default())),
        ("biarc", CurveFamily::Biarc(BiarcParams::default())),
    ] {
        for mode in [GeometryMode::Painted, GeometryMode::True] {
            for (cname, cusp) in [("pointed", Cusp::Pointed), ("round", Cusp::Round { r: Quantity::cell(0.34) })] {
                let style = Style { family: Some(family), cusp, ..Style::default() };
                let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
                let s = layout(&k, design, &style, Purpose::Screen, &opts).unwrap();
                let mut roles: BTreeMap<String, usize> = BTreeMap::new();
                for it in &s.items {
                    *roles.entry(format!("{:?}", it.role)).or_default() += 1;
                }
                let first: Vec<String> = s.items.iter().take(2).map(|i| d(&i.path)).collect();
                let bounds =
                    [s.bounds.x0, s.bounds.y0, s.bounds.x1, s.bounds.y1].map(|v| (v * 1000.0).round() / 1000.0);
                let over = s.items.iter().find(|i| i.role == knotwork_geom::Role::OverSegment).map(|i| d(&i.path));
                out.push(json!({
                    "family": fname,
                    "mode": format!("{mode:?}"),
                    "cusp": cname,
                    "fingerprint": format!("{:016x}", scene_fingerprint(&s)),
                    "bounds": bounds,
                    "roles": roles,
                    "lengths_mm": s.strands.iter().map(|st| (st.length_mm * 1000.0).round() / 1000.0).collect::<Vec<_>>(),
                    "first_items": first,
                    "first_over_segment": over,
                    "warnings": s.warnings.len(),
                }));
            }
        }
    }
    let s = layout(&k, design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    json!({
        "summary": {
            "source": s.summary.source_label,
            "validity": s.summary.validity,
            "strands": s.summary.strands,
            "crossings": s.summary.crossings,
            "regions": s.summary.regions,
        },
        "crossing_0": s.crossings.first().map(|c| json!({
            "at": [c.at.x, c.at.y],
            "over": c.over,
            "under": c.under,
            "angle_deg": (c.angle_deg * 1000.0).round() / 1000.0,
        })),
        "combos": out,
    })
}

macro_rules! golden {
    ($test:ident, $name:literal) => {
        #[test]
        fn $test() {
            let design = fixtures().into_iter().find(|(n, _)| *n == $name).unwrap().1;
            insta::assert_json_snapshot!($name, combos(&design));
        }
    };
}

golden!(plait_2x3, "plait-2x3");
golden!(solomon_2x2, "solomon-2x2");
golden!(frame_8x8_n2, "frame-8x8-n2");
golden!(free_triangle_trefoil, "free-triangle-trefoil");
golden!(masked_l_6x6, "masked-L-6x6");
golden!(open_border_4x4, "open-border-4x4");

#[cfg(feature = "serde")]
#[test]
fn scene_serialises_with_svg_path_data() {
    let design = plait(2, 2);
    let s = layout(&knot(&design), &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    let text = serde_json::to_string(&s).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    let first = &v["items"][0];
    assert_eq!(first["role"], "Centreline");
    assert!(first["d"].as_str().unwrap().starts_with("M "));
    assert_eq!(v["summary"]["crossings"], 4);
}
