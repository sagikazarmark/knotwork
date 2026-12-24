//! S4: the Knotter `.knot` importer. Inputs follow Knotter's own writers:
//! `xml_exporter.cpp` (format 4, Knotter 0.9.5–0.9.6), the 0.9.0–0.9.4 files shipped
//! in `data/plugins/text/fonts/Knotter/` (format 3) and `lib/xml_saver.cpp` of 0.8.0
//! (format 2). The graphs are hand-made.
#![cfg(feature = "import")]

use knotwork_core::{Design, EdgeState, FreeSource};
use knotwork_format::import::{ImportError, KNOTTER_MM_PER_PX, Loss, knotter};
use knotwork_geom::{Cusp, LayoutOptions, Purpose, Quantity, Style, layout};
use proptest::prelude::*;
use serde_json::json;

fn free(d: &Design) -> &FreeSource {
    match &d.source {
        knotwork_core::Source::Free(g) => g,
        _ => panic!("not a free graph"),
    }
}

fn states(d: &Design) -> Vec<EdgeState> {
    free(d).edges.values().map(|e| e.state).collect()
}

/// Format 4, as `XML_Exporter` writes it (pretty, 4-space indent).
const V4: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<knot version="4" generator="Knotter 0.9.6">
    <style>
        <colors>
            <color alpha="255">#000000</color>
            <color alpha="255">#aa0000</color>
        </colors>
        <borders>
            <border width="2" alpha="255">#ffffff</border>
        </borders>
        <cusp>
            <shape>ogee</shape>
            <angle>225</angle>
            <distance>32</distance>
            <curve>24</curve>
        </cusp>
        <crossing>
            <gap>10</gap>
            <slide>0.4</slide>
            <curve>24</curve>
        </crossing>
        <stroke>
            <width>5</width>
            <style>SolidPattern</style>
            <join>RoundJoin</join>
        </stroke>
    </style>
    <graph>
        <nodes>
            <node id="node_0" x="0" y="0"/>
            <node id="node_1" x="96" y="0">
                <style>
                    <shape>round</shape>
                    <distance>20</distance>
                </style>
            </node>
            <node id="node_2" x="96" y="96"/>
            <node id="node_3" x="0" y="96"/>
        </nodes>
        <edges>
            <edge type="regular" v1="node_0" v2="node_1"/>
            <edge type="inverted" v1="node_1" v2="node_2">
                <style>
                    <gap>12</gap>
                </style>
            </edge>
            <edge type="wall" v1="node_2" v2="node_3"/>
            <edge type="hole" v1="node_3" v2="node_0"/>
            <edge type="regular" v1="node_0" v2="node_2"/>
        </edges>
    </graph>
</knot>
"##;

/// Format 3, laid out like the font glyphs Knotter 0.9.4 shipped.
const V3: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<knot version="3" generator="Knotter 0.9.4_devel">
    <style>
        <colors>
            <color alpha="255">#000000</color>
        </colors>
        <borders/>
        <cusp>
            <shape>pointed</shape>
            <min-angle>226</min-angle>
            <distance>19</distance>
            <gap>10</gap>
            <handle-length>22</handle-length>
        </cusp>
        <stroke>
            <width>5</width>
            <style>SolidPattern</style>
            <join>RoundJoin</join>
        </stroke>
    </style>
    <graph>
        <nodes>
            <node id="node_1" x="0" y="-32"/>
            <node id="node_2" x="32" y="-32.001"/>
            <node id="node_3" x="32" y="-0.0001"/>
        </nodes>
        <edges>
            <edge style="regular" v1="node_1" v2="node_2"/>
            <edge style="hole" v1="node_2" v2="node_3"/>
            <edge style="regular" v1="node_3" v2="node_1"/>
        </edges>
    </graph>
</knot>
"#;

/// Format 2, as Knotter 0.8's `xml_saver` writes it: edges nested in both end nodes.
const V2: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<knot version="2">
    <style>
        <stroke width="6" color="#000000" alpha="255" style="solid" point="round"/>
        <outline width="1" color="#ff0000" alpha="255" style="solid"/>
        <cusp>
            <style>polygonal</style>
            <min-angle>225</min-angle>
            <gap>14</gap>
        </cusp>
    </style>
    <graph>
        <node id="node_0" x="0" y="0">
            <edge type="regular" target="node_1"/>
            <edge type="wall" target="node_2"/>
        </node>
        <node id="node_1" x="64" y="0">
            <custom-style><style>ogee</style></custom-style>
            <edge type="regular" target="node_0"/>
            <edge type="inverted" target="node_2"/>
        </node>
        <node id="node_2" x="32" y="55">
            <edge type="wall" target="node_0"/>
            <edge type="inverted" target="node_1"/>
            <edge type="regular" target="node_9"/>
        </node>
    </graph>
</knot>
"##;

#[test]
fn format_4() {
    let imp = knotter(V4.as_bytes()).unwrap();
    let d = &imp.document.design;
    let g = free(d);
    assert_eq!(g.vertices.len(), 4);
    let s = KNOTTER_MM_PER_PX;
    assert_eq!(
        g.vertices.values().map(|v| v.pos).collect::<Vec<_>>(),
        vec![[0.0, 0.0], [25.4, 0.0], [25.4, 25.4], [0.0, 25.4]]
    );
    assert_eq!(
        states(d),
        vec![EdgeState::Cross, EdgeState::Flip, EdgeState::WallAlong, EdgeState::WallAcross, EdgeState::Cross]
    );
    assert!(!d.global_flip);
    let st = &imp.document.style;
    assert_eq!(st.width, Quantity::mm(knotwork_format::round_f64(5.0 * s)));
    assert_eq!(st.gap, Quantity::mm(knotwork_format::round_f64(2.5 * s)));
    assert_eq!(st.slide, 0.4);
    assert_eq!(st.cusp, Cusp::Ogee);
    assert_eq!(imp.document.ext.unknown["/design/overrides/vertices"], json!([{ "at": "v1", "cusp": "round" }]));
    for l in [
        "2 strand colour(s)",
        "1 outline border(s)",
        "crossing handle length",
        "cusp angle, distance and handle length",
        "cusp angle, distance or handle length on 1 node(s)",
        "gap, slide or handle length on 1 edge(s)",
    ] {
        assert!(imp.report.losses.contains(&Loss::Style(l.into())), "{l}: {:?}", imp.report.losses);
    }
    assert_eq!(imp.report.losses.len(), 6, "{:?}", imp.report.losses);
    assert_eq!(imp.report.source, "knotter");
    assert!(imp.report.assumptions.iter().any(|a| a.contains("version 4")));
    assert_eq!(imp.document.meta.notes.as_deref(), Some("Imported from a Knotter file (Knotter 0.9.6)"));
    // The Document is valid, writes and reads back unchanged (vertex cusp overrides included).
    let bytes = knotwork_format::write(&imp.document, knotwork_format::Layout::Pretty).unwrap();
    let back = knotwork_format::parse(&bytes).unwrap().document;
    assert_eq!(back, imp.document);
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v["design"]["overrides"]["vertices"][0]["cusp"], "round");
    #[cfg(feature = "schemars")]
    assert!(knotwork_format::schema::validate_against_schema(&v).is_empty());
    d.weave().unwrap();
}

#[test]
fn format_3() {
    let imp = knotter(V3.as_bytes()).unwrap();
    let d = &imp.document.design;
    assert_eq!(states(d), vec![EdgeState::Cross, EdgeState::WallAcross, EdgeState::Cross]);
    // The gap lived in <cusp> in format 3.
    assert_eq!(imp.document.style.gap, Quantity::mm(knotwork_format::round_f64(2.5 * KNOTTER_MM_PER_PX)));
    assert_eq!(imp.document.style.cusp, Cusp::Pointed);
    assert_eq!(
        imp.report.losses,
        vec![Loss::Style("1 strand colour(s)".into()), Loss::Style("cusp angle, distance and handle length".into())]
    );
    assert!(imp.report.assumptions.iter().any(|a| a.contains("version 3")));
    let k = d.weave().unwrap();
    assert_eq!(k.crossings().len(), 2);
}

#[test]
fn format_2() {
    let imp = knotter(V2.as_bytes()).unwrap();
    let d = &imp.document.design;
    // Each edge is listed at both ends; the dangling one is dropped and reported.
    assert_eq!(states(d), vec![EdgeState::Cross, EdgeState::WallAlong, EdgeState::Flip]);
    assert_eq!(imp.document.style.width, Quantity::mm(knotwork_format::round_f64(6.0 * KNOTTER_MM_PER_PX)));
    assert_eq!(imp.document.style.gap, Quantity::mm(knotwork_format::round_f64(4.0 * KNOTTER_MM_PER_PX)));
    assert_eq!(imp.document.style.cusp, Cusp::Polygonal { n: 2 });
    assert_eq!(imp.document.ext.unknown["/design/overrides/vertices"], json!([{ "at": "v1", "cusp": "ogee" }]));
    assert!(imp.report.losses.contains(&Loss::Ignored("1 edge(s) to unknown nodes".into())));
    assert!(imp.report.losses.contains(&Loss::Style("outline".into())));
    assert!(imp.report.assumptions.iter().any(|a| a.contains("version 2")));
}

/// Over diagonal per crossing as drawn, `dx·dy` of the over tangent in screen
/// coordinates (y down): `+1` is `\`.
fn over_diagonals(d: &Design) -> Vec<((i64, i64), i64)> {
    let knot = d.weave().unwrap();
    let scene = layout(&knot, d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    let mut v: Vec<_> = scene
        .crossings
        .iter()
        .map(|c| {
            let at = ((c.at.x * 10.0).round() as i64, (c.at.y * 10.0).round() as i64);
            (at, if c.over_tangent.x * c.over_tangent.y > 0.0 { 1 } else { -1 })
        })
        .collect();
    v.sort();
    v
}

#[test]
fn chirality_matches_knotter() {
    // Knotter's Edge_Normal draws the TL–BR handle pair straight through the crossing:
    // on a rightward edge (screen y down) that is the `\` diagonal.
    let one = r#"<knot version="4"><graph><nodes><node id="a" x="0" y="0"/><node id="b" x="64" y="0"/></nodes>
        <edges><edge type="regular" v1="a" v2="b"/></edges></graph></knot>"#;
    let d = knotter(one.as_bytes()).unwrap().document.design;
    assert_eq!(over_diagonals(&d).iter().map(|x| x.1).collect::<Vec<_>>(), vec![1]);
    // Reversing the edge does not change it; `inverted` does.
    let rev = one.replace("v1=\"a\" v2=\"b\"", "v1=\"b\" v2=\"a\"");
    assert_eq!(over_diagonals(&knotter(rev.as_bytes()).unwrap().document.design)[0].1, 1);
    let inv = one.replace("regular", "inverted");
    assert_eq!(over_diagonals(&knotter(inv.as_bytes()).unwrap().document.design)[0].1, -1);
    // A Knotter graph laid out on a 3×2 Grid's cell centres draws like the Grid.
    let (cell_px, cols, rows) = (10.0 / KNOTTER_MM_PER_PX, 3u32, 2u32);
    let mut nodes = String::new();
    let mut edges = String::new();
    for r in 0..rows {
        for c in 0..cols {
            let (x, y) = ((c as f64 + 0.5) * cell_px, (r as f64 + 0.5) * cell_px);
            nodes += &format!("<node id=\"n{c}_{r}\" x=\"{x}\" y=\"{y}\"/>");
            if c + 1 < cols {
                edges += &format!("<edge type=\"regular\" v1=\"n{c}_{r}\" v2=\"n{}_{r}\"/>", c + 1);
            }
            if r + 1 < rows {
                edges += &format!("<edge type=\"regular\" v1=\"n{c}_{r}\" v2=\"n{c}_{}\"/>", r + 1);
            }
        }
    }
    let xml = format!("<knot version=\"4\"><graph><nodes>{nodes}</nodes><edges>{edges}</edges></graph></knot>");
    let free_design = knotter(xml.as_bytes()).unwrap().document.design;
    let grid_design = Design::grid(knotwork_core::GridSource::new(cols, rows));
    assert_eq!(over_diagonals(&free_design), over_diagonals(&grid_design));
}

#[test]
fn tolerance_and_errors() {
    // Unknown types and shapes fall back as Knotter does; bad numbers read as 0;
    // duplicate ids, dangling edges, parallel edges and loops are reported.
    let xml = r#"<knot version="7"><graph><nodes>
        <node id="a" x="0" y="zero"/><node id="b" x="10" y="0"><style><shape>star</shape></style></node>
        <node id="a" x="5" y="5"/><node x="1" y="1"/>
        </nodes><edges>
        <edge type="magic" v1="a" v2="b"/><edge type="regular" v1="b" v2="a"/><edge type="regular" v1="a" v2="b"/>
        <edge type="regular" v1="a" v2="b"/><edge type="regular" v1="a" v2="a"/><edge v1="a" v2="zz"/>
        </edges></graph></knot>"#;
    let imp = knotter(xml.as_bytes()).unwrap();
    let g = free(&imp.document.design);
    assert_eq!(g.vertices.len(), 2);
    assert_eq!(g.edges.values().map(|e| e.bend).collect::<Vec<_>>(), vec![0, -1, -1, 0]);
    let losses = &imp.report.losses;
    for want in [
        Loss::Unsupported("1 edge(s) of unknown type \"magic\" imported as Cross".into()),
        Loss::Unsupported("per-node cusp shape(s) \"star\" (plugins?)".into()),
        Loss::Ignored("2 node(s) with a missing or duplicate id".into()),
        Loss::Ignored("1 edge(s) to unknown nodes".into()),
        Loss::Ignored("1 edge(s) beyond three parallel ones".into()),
        Loss::Approximate("1 self-loop edge(s); Knotter does not define them".into()),
        Loss::Approximate("1 unreadable number(s) read as 0, as Knotter does".into()),
    ] {
        assert!(losses.contains(&want), "{want:?} not in {losses:?}");
    }
    assert!(imp.report.assumptions.iter().any(|a| a.contains("newer than 4")));
    // BOM and no XML declaration are fine.
    assert!(knotter(b"\xEF\xBB\xBF<knot><graph><node id=\"a\" x=\"1\" y=\"2\"/></graph></knot>").is_ok());

    assert!(matches!(knotter(b"not xml"), Err(ImportError::Syntax { .. })));
    assert!(matches!(knotter(b"\xff\xfe"), Err(ImportError::Syntax { .. })));
    assert!(matches!(knotter(b"<svg/>"), Err(ImportError::Invalid(_))));
    assert_eq!(knotter(b"<knot version=\"4\"/>").unwrap_err(), ImportError::Missing("<graph>"));
    assert!(matches!(knotter(b"<knot><graph><nodes/></graph></knot>"), Err(ImportError::Invalid(_))));
    assert!(matches!(knotter(b"<knot><graph><nodes></graph></knot>"), Err(ImportError::Syntax { line: 1, .. })));
    // Our own .knot JSON is not a Knotter file.
    assert!(knotter(br#"{"format":"knot"}"#).is_err());
}

proptest! {
    #[test]
    fn garbage_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
        let _ = knotter(&bytes);
    }

    #[test]
    fn xml_soup_never_panics(
        parts in proptest::collection::vec(prop_oneof![
            Just("<knot version=\"4\">"), Just("</knot>"), Just("<graph>"), Just("</graph>"), Just("<nodes>"),
            Just("</nodes>"), Just("<edges>"), Just("</edges>"), Just("<node id=\"a\" x=\"1\" y=\"2\"/>"),
            Just("<node id=\"b\" x=\"-3e2\" y=\"NaN\"/>"), Just("<edge type=\"wall\" v1=\"a\" v2=\"b\"/>"),
            Just("<edge style=\"hole\" v1=\"b\" v2=\"b\"/>"), Just("<node id=\"c\"><edge target=\"a\"/></node>"),
            Just("<style><stroke><width>-1</width></stroke><crossing><gap>1e308</gap></crossing></style>"),
            Just("<!-- x -->"), Just("<![CDATA[<]]>"), Just("&amp;"), Just("&#xFFFFFF;"), Just("<"), Just(">"),
            Just("\""), Just("="), Just("text"), Just("<?xml version=\"1.0\"?>"), Just("<!DOCTYPE knot [<!x>]>"),
        ], 0..60)
    ) {
        if let Ok(imp) = knotter(parts.concat().as_bytes()) {
            let bytes = knotwork_format::write(&imp.document, knotwork_format::Layout::Canonical).unwrap();
            knotwork_format::parse(&bytes).unwrap();
        }
    }
}
