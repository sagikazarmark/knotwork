//! Format 1.3: `style.variable_width` and `style.deformation`
//! round-trip, are absent at their defaults, stamp 1.3.0 and are validated.

use knotwork_core::{Design, GridSource};
use knotwork_format::{Document, Layout, parse, write};
use knotwork_geom::{Ease, Quantity, Style, Swell, Taper, VariableWidth, WidthProfile, WidthStop};
use serde_json::{Value, json};

fn doc(style: Style) -> Document {
    Document::new(Design::grid(GridSource::new(3, 2)), style)
}

fn json_of(d: &Document) -> Value {
    serde_json::from_slice(&write(d, Layout::Pretty).unwrap()).unwrap()
}

fn tapered() -> Style {
    let fp = Design::grid(GridSource::new(3, 2)).weave().unwrap().strands()[0].fingerprint.to_string();
    Style {
        variable_width: VariableWidth {
            taper: Some(Taper { length: Quantity::cell(1.5), tip: 0.3, ease: Ease::Linear, run_offs: true }),
            swell: Some(Swell { amount: -0.25 }),
            strands: [(
                fp,
                WidthProfile {
                    stops: vec![WidthStop { t: 0.0, factor: 0.5 }, WidthStop { t: 1.0, factor: 1.5 }],
                    ease: Ease::Smooth,
                },
            )]
            .into_iter()
            .collect(),
        },
        ..Style::default()
    }
}

#[test]
fn constant_width_writes_nothing_and_stays_1_0() {
    let v = json_of(&doc(Style::default()));
    assert_eq!(v["format_version"], "1.0.0");
    assert!(v["style"].get("variable_width").is_none());
}

#[test]
fn variable_width_round_trips_as_1_3() {
    let d = doc(tapered());
    let v = json_of(&d);
    assert_eq!(v["format_version"], "1.3.0");
    let vw = &v["style"]["variable_width"];
    assert_eq!(
        vw["taper"],
        json!({ "length": { "value": 1.5, "unit": "cell" }, "tip": 0.3, "ease": "linear", "run_offs": true })
    );
    assert_eq!(vw["swell"], json!({ "amount": -0.25 }));
    let (fp, prof) = vw["strands"].as_object().unwrap().iter().next().unwrap();
    assert!(fp.contains(':'));
    assert_eq!(prof, &json!({ "stops": [[0, 0.5], [1, 1.5]], "ease": "smooth" }));
    let back = parse(&write(&d, Layout::Pretty).unwrap()).unwrap().document;
    assert_eq!(back.style, d.style);
}

#[test]
fn variable_width_is_validated_and_keeps_unknown_keys() {
    let mut v = json_of(&doc(tapered()));
    v["style"]["variable_width"]["taper"]["future"] = json!(1);
    let p = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out["style"]["variable_width"]["taper"]["future"], 1);
    for (ptr, bad) in
        [("/style/variable_width/taper/tip", json!(0.0)), ("/style/variable_width/swell/amount", json!(0.9))]
    {
        let mut w = json_of(&doc(tapered()));
        *w.pointer_mut(ptr).unwrap() = bad;
        let e = parse(&serde_json::to_vec(&w).unwrap()).unwrap_err();
        assert!(e.to_string().contains(ptr.rsplit_once('/').unwrap().0), "{e}");
    }
    let mut w = json_of(&doc(tapered()));
    let strands = w["style"]["variable_width"]["strands"].as_object_mut().unwrap();
    let k = strands.keys().next().unwrap().clone();
    strands[&k]["stops"] = json!([[0.8, 1.0], [0.2, 1.0]]);
    assert!(parse(&serde_json::to_vec(&w).unwrap()).is_err());
}

#[test]
fn deformations_round_trip_as_1_3() {
    use knotwork_geom::{Deformation, Envelope, FlowField};
    for def in [
        Deformation::Envelope(Envelope::bulge(0.2)),
        Deformation::Arc { bend_deg: 90.0 },
        Deformation::Flow(FlowField::wave(4.0, 1.5)),
    ] {
        let d = doc(Style { deformation: Some(def.clone()), ..Style::default() });
        let v = json_of(&d);
        assert_eq!(v["format_version"], "1.3.0");
        let kind = v["style"]["deformation"]["kind"].as_str().unwrap().to_string();
        assert!(["envelope", "arc", "flow"].contains(&kind.as_str()));
        let back = parse(&write(&d, Layout::Pretty).unwrap()).unwrap().document;
        // Equal within the 6 decimals a file keeps.
        assert_eq!(format!("{:.5?}", back.style.deformation), format!("{:.5?}", Some(def)));
    }
    let v = json_of(&doc(Style { deformation: Some(Deformation::Arc { bend_deg: 45.0 }), ..Style::default() }));
    assert_eq!(v["style"]["deformation"], json!({ "kind": "arc", "bend_deg": 45 }));
    // An unknown kind is kept verbatim and leaves the Style undeformed.
    let mut w = v.clone();
    w["style"]["deformation"] = json!({ "kind": "spiral", "turns": 2 });
    let p = parse(&serde_json::to_vec(&w).unwrap()).unwrap();
    assert!(p.document.style.deformation.is_none());
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out["style"]["deformation"], json!({ "kind": "spiral", "turns": 2 }));
    // Validation.
    let mut w = v;
    w["style"]["deformation"]["bend_deg"] = json!(400);
    assert!(parse(&serde_json::to_vec(&w).unwrap()).is_err());
}

#[cfg(feature = "import")]
#[test]
fn outlines_for_shape_fill() {
    use knotwork_format::import::{ImportError, outline_from_json, outline_from_svg};
    let tri =
        outline_from_svg(r#"<svg xmlns="http://www.w3.org/2000/svg"><g><polygon points="0,0 10,0 5,8"/></g></svg>"#)
            .unwrap();
    assert_eq!(tri, vec![[0.0, 0.0], [10.0, 0.0], [5.0, 8.0]]);
    // 200 user units across 100 mm: half a millimetre each.
    let r = outline_from_svg(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" viewBox="0 0 200 100"><defs><path d="M 0 0 L 1 1 Z"/></defs><rect x="20" y="20" width="40" height="20"/></svg>"#,
    )
    .unwrap();
    assert_eq!(r, vec![[10.0, 10.0], [30.0, 10.0], [30.0, 20.0], [10.0, 20.0]]);
    let c =
        outline_from_svg(r#"<svg xmlns="http://www.w3.org/2000/svg"><circle cx="0" cy="0" r="20"/></svg>"#).unwrap();
    assert!(c.len() > 16 && c.iter().all(|p| ((p[0].hypot(p[1])) - 20.0).abs() < 0.2));
    assert!(outline_from_svg("<svg xmlns=\"http://www.w3.org/2000/svg\"/>").is_err());
    // Transforms apply: the shape's own and the groups' above it, outer first;
    // a width in picas and a percentage width.
    let t = outline_from_svg(r#"<svg><path transform="scale(2)" d="M0 0 L1 0 L0 1 Z"/></svg>"#).unwrap();
    assert_eq!(t, vec![[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]);
    let g = outline_from_svg(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="6pc" viewBox="0 0 24 24">
             <g transform="translate(10, 0)"><g transform="rotate(90)"><rect width="4" height="2"/></g></g></svg>"#,
    )
    .unwrap();
    // 6 pc = 1 in = 25.4 mm over 24 units; rotate(90) then translate(10, 0):
    // (x, y) → (10 − y, x).
    let mm = 25.4 / 24.0;
    let want = [[10.0, 0.0], [10.0, 4.0], [8.0, 4.0], [8.0, 0.0]];
    for (p, w) in g.iter().zip(want) {
        assert!((p[0] - w[0] * mm).abs() < 1e-9 && (p[1] - w[1] * mm).abs() < 1e-9, "{g:?}");
    }
    let pct = outline_from_svg(r#"<svg width="100%" viewBox="0 0 10 10"><rect width="1" height="1"/></svg>"#).unwrap();
    assert_eq!(pct[2], [1.0, 1.0], "a percentage width leaves user units as mm");
    assert!(matches!(
        outline_from_svg(r#"<svg><path transform="wobble(2)" d="M0 0 L1 0 L0 1 Z"/></svg>"#),
        Err(ImportError::Invalid(_))
    ));
    assert_eq!(outline_from_json("[[0,0],[1,0],[0,1]]").unwrap().len(), 3);
    assert_eq!(outline_from_json(r#"{ "points": [[0,0],[1,0],[0,1],[1,1]] }"#).unwrap().len(), 4);
    assert!(outline_from_json("[[0,0],[1]]").is_err());
}

#[cfg(feature = "schemars")]
#[test]
fn schema_accepts_1_3_styles() {
    use knotwork_format::schema::validate_against_schema;
    use knotwork_geom::{Deformation, Envelope, FlowField};
    for def in [
        Deformation::Envelope(Envelope::bulge(0.2)),
        Deformation::Arc { bend_deg: 90.0 },
        Deformation::Flow(FlowField::wave(4.0, 1.5)),
    ] {
        let v = json_of(&doc(Style { deformation: Some(def), ..tapered() }));
        let issues = validate_against_schema(&v);
        assert!(issues.is_empty(), "{issues:?}");
    }
}

/// Format 1.6: `style.ornament` — a ring round-trips, stamps
/// 1.6.0, is absent at the default, keeps unknown kinds and is validated.
#[test]
fn an_ornament_ring_round_trips_as_1_6() {
    use knotwork_geom::{Ornament, Rgba, Ring};
    let v = json_of(&doc(Style::default()));
    assert!(v["style"].get("ornament").is_none());

    let d = doc(Style { ornament: Some(Ornament::Ring(Ring::default())), ..Style::default() });
    let v = json_of(&d);
    assert_eq!(v["format_version"], "1.6.0");
    assert_eq!(v["style"]["ornament"], json!({ "kind": "ring", "width": { "value": 1, "unit": "width" } }));
    let back = parse(&write(&d, Layout::Pretty).unwrap()).unwrap().document;
    assert_eq!(back.style, d.style);

    let full =
        Ring { radius: Some(Quantity::cell(4.5)), width: Quantity::mm(2.0), colour: Some(Rgba(10, 20, 30, 255)) };
    let d = doc(Style { ornament: Some(Ornament::Ring(full)), ..Style::default() });
    let v = json_of(&d);
    assert_eq!(
        v["style"]["ornament"],
        json!({ "kind": "ring", "radius": { "value": 4.5, "unit": "cell" }, "width": { "value": 2, "unit": "mm" }, "colour": "#0a141e" })
    );
    let back = parse(&write(&d, Layout::Pretty).unwrap()).unwrap().document;
    assert_eq!(back.style, d.style);

    // An unknown kind is kept verbatim and leaves the Style without an ornament.
    let mut w = v.clone();
    w["style"]["ornament"] = json!({ "kind": "lozenge", "sides": 4 });
    let p = parse(&serde_json::to_vec(&w).unwrap()).unwrap();
    assert!(p.document.style.ornament.is_none());
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out["style"]["ornament"], json!({ "kind": "lozenge", "sides": 4 }));
    // A bare ring is the default one.
    let mut w = v.clone();
    w["style"]["ornament"] = json!({ "kind": "ring" });
    let p = parse(&serde_json::to_vec(&w).unwrap()).unwrap();
    assert_eq!(p.document.style.ornament, Some(Ornament::Ring(Ring::default())));
    // Validation.
    let mut w = v.clone();
    w["style"]["ornament"]["width"]["value"] = json!(0);
    assert!(parse(&serde_json::to_vec(&w).unwrap()).is_err());
    let mut w = v;
    w["style"]["ornament"]["radius"]["value"] = json!(-1);
    assert!(parse(&serde_json::to_vec(&w).unwrap()).is_err());
}

#[cfg(feature = "schemars")]
#[test]
fn schema_accepts_1_6_styles() {
    use knotwork_format::schema::validate_against_schema;
    use knotwork_geom::{Ornament, Ring};
    let v = json_of(&doc(Style {
        ornament: Some(Ornament::Ring(Ring { radius: Some(Quantity::cell(4.0)), ..Ring::default() })),
        ..Style::default()
    }));
    let issues = validate_against_schema(&v);
    assert!(issues.is_empty(), "{issues:?}");
    // A bare ring and an unknown kind pass; a wrong unit fails.
    let mut w = v.clone();
    w["style"]["ornament"] = json!({ "kind": "ring" });
    assert!(validate_against_schema(&w).is_empty());
    let mut w = v.clone();
    w["style"]["ornament"]["width"]["unit"] = json!("furlong");
    assert!(!validate_against_schema(&w).is_empty());
    let mut w = v;
    w["style"]["ornament"] = json!({ "kind": "lozenge" });
    assert!(validate_against_schema(&w).is_empty());
}
