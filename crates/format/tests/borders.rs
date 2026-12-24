//! Format 1.2: `border` Sources, `capsule_library` and
//! `capsules` placements, and the Terminations library.

use knotwork_core::{
    Border, BorderPath, BorderSource, Break, Capsule, CapsulePlacement, CornerStyle, DartRef, Design, EdgeEnd, EdgeRef,
    FitPolicy, GridSource, Hand, Pivot, PortJoin, Side, SideSet, Source, Termination, TerminationKind, UnitRef,
};
use knotwork_format::{Document, Error, Layout, Notice, parse, required_version, write};
use knotwork_geom::Style;
use serde_json::{Value, json};

fn unit() -> GridSource {
    let mut g = GridSource::new(3, 2);
    g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    g
}

fn round_trip(d: &Design) -> (Document, Value) {
    let doc = Document::new(d.clone(), Style::default());
    let bytes = write(&doc, Layout::Pretty).unwrap();
    let parsed = parse(&bytes).unwrap();
    assert!(parsed.notices.is_empty(), "{:?}", parsed.notices);
    assert_eq!(parsed.document.design, *d);
    assert_eq!(write(&parsed.document, Layout::Pretty).unwrap(), bytes, "idempotent");
    (parsed.document, serde_json::from_slice(&bytes).unwrap())
}

fn borders() -> Vec<BorderSource> {
    let mut corner = GridSource::new(2, 2);
    corner.breaks.insert(Pivot::new(2, 1), Break::Vertical);
    vec![
        BorderSource::straight(unit(), 12),
        BorderSource::new(BorderPath::Rectangle { w: 32.0, h: 22.0 }, unit()),
        BorderSource {
            corner: CornerStyle::Unit(UnitRef::Grid(corner)),
            fit: FitPolicy::Exact,
            ..BorderSource::new(BorderPath::Rectangle { w: 32.0, h: 22.0 }, unit())
        },
        BorderSource {
            corner: CornerStyle::Mitre,
            fit: FitPolicy::Spacer,
            terminations: (
                Some(TerminationKind::Loop),
                Some(TerminationKind::Zoomorph { glyph: "knot.heads.hound".into() }),
            ),
            ..BorderSource::new(BorderPath::Polyline(vec![[0.0, 0.0], [20.5, 0.0], [20.5, 14.25]]), unit())
        },
        BorderSource {
            corner: CornerStyle::Bend,
            fit: FitPolicy::Stretch { tolerance: 0.1 },
            ..BorderSource::new(BorderPath::Closed(vec![[0.0, 0.0], [10.0, 0.0], [5.0, 8.0]]), unit())
        },
    ]
}

#[test]
fn border_sources_round_trip_at_1_2() {
    for b in borders() {
        let d = Design::border(b);
        assert_eq!(required_version(&d).to_string(), "1.2.0");
        let (_, v) = round_trip(&d);
        assert_eq!(v["format_version"], json!("1.2.0"));
        assert_eq!(v["design"]["source"]["kind"], json!("border"));
        assert_eq!(v["design"]["source"]["unit"]["inline"]["kind"], json!("grid"));
    }
    let (_, v) = round_trip(&Design::border(BorderSource::straight(unit(), 12)));
    let src = &v["design"]["source"];
    assert_eq!(src["path"], json!({ "kind": "straight", "length": 36 }));
    assert_eq!(src["corner"], json!("plait"));
    assert_eq!(src["fit"], json!({ "kind": "stretch", "tolerance": 0.05 }));
    assert_eq!(src["repeats"], json!(12));
    assert_eq!(src["terminations"], json!([null, null]));
}

/// Every field of `BorderSource` has a DTO field:
/// destructured exhaustively so a new field breaks the build here.
#[test]
fn every_border_field_has_a_dto_field() {
    let b = &borders()[3];
    let BorderSource { path, unit, corner, fit, repeats, terminations } = b;
    let (_, v) = round_trip(&Design::border(b.clone()));
    let s = &v["design"]["source"];
    assert_eq!(s["path"]["kind"], json!(path.kind_name()));
    assert!(matches!(unit, UnitRef::Grid(_)) && s["unit"]["inline"].is_object());
    assert_eq!((corner, &s["corner"]), (&CornerStyle::Mitre, &json!("mitre")));
    assert_eq!((fit, &s["fit"]["kind"]), (&FitPolicy::Spacer, &json!("spacer")));
    assert!(repeats.is_none() && s.get("repeats").is_none());
    assert!(terminations.0.is_some());
    assert_eq!(s["terminations"], json!(["loop", { "kind": "zoomorph", "glyph": "knot.heads.hound" }]));
}

#[test]
fn border_unknown_keys_survive_and_bad_shapes_are_pointed_at() {
    let d = Design::border(BorderSource::new(BorderPath::Rectangle { w: 32.0, h: 22.0 }, unit()));
    let mut v = knotwork_format::to_value(&Document::new(d.clone(), Style::default())).unwrap();
    v["design"]["source"]["x_b"] = json!(1);
    v["design"]["source"]["path"]["x_p"] = json!(2);
    v["design"]["source"]["unit"]["inline"]["x_u"] = json!(3);
    v["design"]["source"]["fit"]["x_f"] = json!(4);
    let parsed = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert_eq!(parsed.document.design, d);
    let out: Value = serde_json::from_slice(&write(&parsed.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out, norm(&v));
    let bad = |edit: &dyn Fn(&mut Value)| {
        let mut w = v.clone();
        edit(&mut w);
        match parse(&serde_json::to_vec(&w).unwrap()) {
            Err(Error::Invalid { path, .. }) => path,
            r => panic!("{r:?}"),
        }
    };
    assert_eq!(bad(&|w| w["design"]["source"]["path"] = json!({ "kind": "spiral" })), "/design/source/path/kind");
    assert_eq!(
        bad(&|w| w["design"]["source"]["path"] = json!({ "kind": "rectangle", "w": 3 })),
        "/design/source/path/h"
    );
    assert_eq!(bad(&|w| w["design"]["source"]["corner"] = json!("round")), "/design/source/corner");
    assert_eq!(bad(&|w| w["design"]["source"]["unit"]["inline"]["cols"] = json!(0)), "/design/source/unit/inline/cols");
    assert_eq!(
        bad(&|w| w["design"]["source"]["unit"] = json!({ "inline": { "kind": "polar", "sectors": 4, "rings": 1 } })),
        "/design/source/unit/inline"
    );
    assert_eq!(
        bad(&|w| w["design"]["source"]["terminations"] = json!(["merge", null])),
        "/design/source/terminations/0"
    );
}

fn capsule_design() -> Design {
    let mut host = GridSource::new(4, 2);
    host.border = Border::Open { sides: SideSet::of(&[Side::E, Side::W]) };
    let mut cg = GridSource::new(2, 2);
    cg.border = Border::Open { sides: SideSet::of(&[Side::W]) };
    cg.breaks.insert(Pivot::new(2, 1), Break::Vertical);
    let mut cd = Design::grid(cg);
    cd.flips.insert(EdgeRef::Pivot(Pivot::new(1, 2)));
    let mut d = Design::grid(host);
    d.capsule_library.push(
        Capsule::new("knot.capsules.end", cd).with_port("w0", Pivot::new(0, 1)).with_port("w1", Pivot::new(0, 3)),
    );
    d.capsules.push(
        CapsulePlacement::new("knot.capsules.end", Pivot::new(8, 0))
            .link("w0", Pivot::new(8, 1))
            .link("w1", Pivot::new(8, 3)),
    );
    let mut left = CapsulePlacement::new("knot.capsules.end", Pivot::new(-4, 0))
        .link("w0", Pivot::new(0, 1))
        .link("w1", Pivot::new(0, 3));
    left.at.mirror = true;
    left.at.rotate = 0;
    left.port_map.get_mut("w0").unwrap().join = PortJoin::Sealed;
    d.capsules.push(left);
    d
}

#[test]
fn capsules_round_trip_at_1_2() {
    let d = capsule_design();
    assert!(d.scaffold().is_ok());
    assert_eq!(required_version(&d).to_string(), "1.2.0");
    let (doc, v) = round_trip(&d);
    assert!(doc.design().is_ok());
    let caps = v["design"]["capsules"].as_array().unwrap();
    assert_eq!(caps.len(), 2);
    assert_eq!(caps[0]["id"], json!("c1"));
    assert_eq!(caps[0]["ref"], json!("knot.capsules.end"));
    assert_eq!(caps[0]["place"], json!({ "at": [8, 0], "rotate": 0, "mirror": false }));
    assert_eq!(caps[1]["ports"][0]["join"], json!("sealed"));
    let lib = &v["design"]["capsule_library"][0];
    assert_eq!(lib["id"], json!("knot.capsules.end"));
    assert_eq!(lib["design"]["source"]["border"], json!({ "open": ["w"] }));
    assert_eq!(lib["ports"][1]["name"], json!("w1"));
    // Rotations other than 0 are written in degrees.
    let mut r = d.clone();
    r.capsules[0].at.rotate = 3;
    let doc = Document::new(r, Style::default());
    let v: Value = serde_json::from_slice(&write(&doc, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(v["design"]["capsules"][0]["place"]["rotate"], json!(270));
}

#[test]
fn nested_capsule_designs_keep_their_unknown_keys() {
    let d = capsule_design();
    let mut v = knotwork_format::to_value(&Document::new(d.clone(), Style::default())).unwrap();
    v["design"]["capsule_library"][0]["x_c"] = json!("cap");
    v["design"]["capsule_library"][0]["design"]["source"]["x_s"] = json!("src");
    v["design"]["capsule_library"][0]["ports"][0]["x_port"] = json!(1);
    v["design"]["capsules"][0]["place"]["x_place"] = json!(2);
    let parsed = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(parsed.notices.is_empty(), "{:?}", parsed.notices);
    assert_eq!(parsed.document.design, d);
    let out: Value = serde_json::from_slice(&write(&parsed.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out, norm(&v));
    // An unknown Source kind inside a library Capsule makes the Design unbuildable.
    let mut u = v.clone();
    u["design"]["capsule_library"][0]["design"]["source"] = json!({ "kind": "x_weird" });
    let p = parse(&serde_json::to_vec(&u).unwrap()).unwrap();
    assert!(
        matches!(&p.notices[..], [Notice::UnknownKind { path, .. }] if path == "/design/capsule_library/knot.capsules.end/design/source")
    );
    assert!(matches!(p.document.design(), Err(Error::Unbuildable { .. })));
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out["design"]["capsule_library"][0]["design"]["source"], json!({ "kind": "x_weird" }));
}

#[test]
fn placements_naming_missing_capsules_are_kept_verbatim() {
    let mut v = knotwork_format::to_value(&Document::new(capsule_design(), Style::default())).unwrap();
    v["design"]["capsules"][1]["ref"] = json!("acme.elsewhere");
    let p = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(matches!(&p.notices[..], [Notice::UnknownKind { path, .. }] if path == "/design/capsules"));
    assert!(p.document.design.capsules.is_empty());
    assert!(matches!(p.document.design(), Err(Error::Unbuildable { .. })));
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out["design"]["capsules"], v["design"]["capsules"]);
}

#[test]
fn terminations_library_round_trips_at_1_0() {
    // Loop, Merge and Zoomorph existed in 1.0: no version bump.
    let at = |x: i32, y: i32, end: EdgeEnd| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand: Hand::Left };
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let mut d = Design::grid(g);
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A), kind: TerminationKind::Loop });
    d.terminations
        .push(Termination { at: at(12, 1, EdgeEnd::B), kind: TerminationKind::Merge { with: at(12, 3, EdgeEnd::B) } });
    d.terminations
        .push(Termination { at: at(1, 2, EdgeEnd::B), kind: TerminationKind::Zoomorph { glyph: "g".into() } });
    assert_eq!(required_version(&d).to_string(), "1.0.0");
    let (doc, _) = round_trip(&d);
    let k = doc.design().unwrap().weave().unwrap();
    assert_eq!(k.scaffold().merges().count(), 1);
    assert!(matches!(doc.design.source, Source::Grid(_)));
}

#[cfg(feature = "schemars")]
#[test]
fn written_documents_validate_against_the_schema() {
    for d in borders().into_iter().map(Design::border).chain([capsule_design()]) {
        let v = knotwork_format::to_value(&Document::new(d, Style::default())).unwrap();
        let issues = knotwork_format::schema::validate_against_schema(&v);
        assert!(issues.is_empty(), "{issues:?}");
    }
}

/// `v` as the canonical writer prints it (integers without `.0`).
fn norm(v: &Value) -> Value {
    serde_json::from_slice(&knotwork_format::write_value(v, Layout::Pretty).unwrap()).unwrap()
}
