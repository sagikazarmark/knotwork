//! S4 for the format 1.1 Source kinds: `polar` and
//! `lattice` round-trip field for field, keep unknown keys, stamp 1.1.0, and
//! reject malformed shapes with a JSON Pointer.

use knotwork_core::{
    Axis, Break, Cell, Design, EdgeRef, Half, LatticeExtent, LatticeKind, LatticeSource, Pivot, PolarKind, PolarSource,
    Wrap,
};
use knotwork_format::{Document, Error, Layout, Notice, parse, write};
use knotwork_geom::Style;
use serde_json::{Value, json};

fn round_trip(design: Design) -> (Value, Document) {
    let doc = Document::new(design, Style::default());
    let bytes = write(&doc, Layout::Pretty).unwrap();
    let parsed = parse(&bytes).unwrap();
    assert!(parsed.notices.is_empty(), "{:?}", parsed.notices);
    assert_eq!(parsed.document, doc);
    assert_eq!(write(&parsed.document, Layout::Pretty).unwrap(), bytes, "idempotent");
    (serde_json::from_slice(&bytes).unwrap(), parsed.document)
}

#[test]
fn polar_round_trips() {
    let mut p = PolarSource::annulus(12, Half(5));
    p.breaks.insert(Pivot::new(0, 1), Break::Horizontal);
    p.breaks.insert(Pivot::new(3, 2), Break::Vertical);
    p.masks.insert(Cell::new(4, 1));
    p.masks.insert(Cell::new(5, 1));
    let mut d = Design::polar(p);
    d.flips.insert(EdgeRef::Pivot(Pivot::new(2, 3)));
    let (v, _) = round_trip(d);
    assert_eq!(v["format_version"], json!("1.1.0"));
    let s = &v["design"]["source"];
    assert_eq!(s["kind"], json!("polar"));
    assert_eq!(s["rings"], json!(2.5));
    assert_eq!(s["shape"], json!({ "kind": "annulus" }));
    assert_eq!(s["breaks"], json!([[0, 1, "t"], [3, 2, "r"]]));
    assert_eq!(s["masks"], json!([[4, 1, 2, 1]]));
    for kind in [PolarKind::Disc, PolarKind::Rosette { k: 4 }] {
        let (v, doc) = round_trip(Design::polar(PolarSource { kind, ..PolarSource::annulus(8, Half::int(3)) }));
        assert_eq!(doc.design.as_polar().unwrap().kind, kind);
        if let PolarKind::Rosette { .. } = kind {
            assert_eq!(v["design"]["source"]["shape"], json!({ "kind": "rosette", "k": 4 }));
        }
    }
}

#[test]
fn lattice_round_trips() {
    let mut tri = LatticeSource::triangle(5);
    tri.breaks.insert(Pivot::new(1, 0), Break::Horizontal);
    tri.breaks.insert(Pivot::new(3, 1), Break::Vertical);
    tri.masks.insert(Cell::new(0, 4));
    let (v, _) = round_trip(Design::lattice(tri));
    let s = &v["design"]["source"];
    assert_eq!(s["lattice"], json!({ "kind": "tri" }));
    assert_eq!(s["extent"], json!({ "kind": "triangle", "side": 5 }));
    assert_eq!(s["breaks"], json!([[1, 0, "a"], [3, 1, "x"]]));
    assert_eq!(s["masks"], json!([[0, 4, 1, 1]]));

    let mut cyl = LatticeSource::wrapped(6, 2, Wrap::Cylinder { axis: Axis::Y });
    cyl.breaks.insert(Pivot::new(0, 3), Break::Vertical);
    let (v, _) = round_trip(Design::lattice(cyl));
    let s = &v["design"]["source"];
    assert_eq!(
        s["lattice"],
        json!({ "kind": "wrapped", "base": { "kind": "square" }, "wrap": { "kind": "cylinder", "axis": "y" } })
    );
    assert_eq!(s["extent"], json!({ "kind": "rect", "cols": 6, "rows": 2 }));
    assert_eq!(s["breaks"], json!([[0, 3, "v"]]));

    for (k, e) in [
        (LatticeKind::Hex, LatticeExtent::Hexagon { radius: 2 }),
        (LatticeKind::Hex, LatticeExtent::Parallelogram { a: 3, b: 2 }),
        (LatticeKind::Tri, LatticeExtent::Hexagon { radius: 1 }),
        (LatticeKind::Tilted, LatticeExtent::Rect { cols: 4, rows: 3 }),
        (LatticeKind::Square, LatticeExtent::Rect { cols: 2, rows: 2 }),
    ] {
        round_trip(Design::lattice(LatticeSource::new(k, e)));
    }
    round_trip(Design::lattice(LatticeSource::wrapped(3, 5, Wrap::Torus)));
}

#[test]
fn grid_documents_stay_1_0() {
    let (v, _) = round_trip(Design::grid(knotwork_core::GridSource::new(2, 3)));
    assert_eq!(v["format_version"], json!("1.0.0"));
}

#[test]
fn unknown_keys_survive_inside_the_new_kinds() {
    let mut v: Value = serde_json::from_slice(
        &write(
            &Document::new(Design::lattice(LatticeSource::wrapped(4, 4, Wrap::Torus)), Style::default()),
            Layout::Pretty,
        )
        .unwrap(),
    )
    .unwrap();
    v["design"]["source"]["x_src"] = json!(1);
    v["design"]["source"]["lattice"]["x_lattice"] = json!(2);
    v["design"]["source"]["lattice"]["wrap"]["x_wrap"] = json!(3);
    v["design"]["source"]["lattice"]["base"]["x_base"] = json!(4);
    v["design"]["source"]["extent"]["x_extent"] = json!(5);
    let p = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out, v);
}

#[test]
fn malformed_shapes_are_rejected_with_a_path() {
    let base = || -> Value {
        serde_json::from_slice(
            &write(
                &Document::new(Design::polar(PolarSource::annulus(6, Half::int(2))), Style::default()),
                Layout::Pretty,
            )
            .unwrap(),
        )
        .unwrap()
    };
    let path_of = |v: Value| match parse(&serde_json::to_vec(&v).unwrap()) {
        Err(Error::Invalid { path, .. }) => path,
        r => panic!("expected Invalid, got {r:?}"),
    };
    let mut v = base();
    v["design"]["source"]["sectors"] = json!(2);
    assert_eq!(path_of(v), "/design/source/sectors");
    let mut v = base();
    v["design"]["source"]["shape"] = json!({ "kind": "rosette" });
    assert_eq!(path_of(v), "/design/source/shape/k");
    let mut v = base();
    v["design"]["source"]["breaks"] = json!([[1, 0, "r"]]);
    assert_eq!(path_of(v), "/design/source/breaks/0");
    let mut v = base();
    v["design"]["source"]["masks"] = json!([[0, 5, 1, 1]]);
    assert_eq!(path_of(v), "/design/source/masks/0");

    let tri = || -> Value {
        serde_json::from_slice(
            &write(&Document::new(Design::lattice(LatticeSource::triangle(3)), Style::default()), Layout::Pretty)
                .unwrap(),
        )
        .unwrap()
    };
    let mut v = tri();
    v["design"]["source"]["breaks"] = json!([[1, 0, "h"]]);
    assert_eq!(path_of(v), "/design/source/breaks/0");
    let mut v = tri();
    v["design"]["source"]["extent"] = json!({ "kind": "rect", "cols": 3, "rows": 3 });
    assert_eq!(path_of(v), "/design/source");
    let mut v = tri();
    v["design"]["source"]["lattice"] = json!({ "kind": "kagome" });
    assert_eq!(path_of(v), "/design/source/lattice");
    let mut v = tri();
    v["design"]["source"]["lattice"] =
        json!({ "kind": "wrapped", "base": { "kind": "square" }, "wrap": { "kind": "cylinder" } });
    assert_eq!(path_of(v), "/design/source/lattice/wrap");
}

#[test]
fn a_1_0_reader_view_of_1_1_is_not_newer() {
    // A 1.1.0 Document parses without a NewerMinor notice; 1.7.0 would get one.
    let doc = Document::new(Design::polar(PolarSource::annulus(3, Half::int(1))), Style::default());
    let mut v: Value = serde_json::from_slice(&write(&doc, Layout::Pretty).unwrap()).unwrap();
    assert!(parse(&serde_json::to_vec(&v).unwrap()).unwrap().notices.is_empty());
    v["format_version"] = json!("1.7.0");
    let p = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(matches!(&p.notices[..], [Notice::NewerMinor { .. }]));
}
