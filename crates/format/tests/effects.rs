//! Format 1.4: `style.effects` — pattern fills, bevel and the 3D
//! look — round-trip, are absent at their defaults, stamp 1.4.0, keep
//! unknown pattern kinds and are validated.

use knotwork_core::{Design, GridSource};
use knotwork_format::{Document, Layout, parse, write};
use knotwork_geom::{Bevel, Depth, Effects, FillPattern, PatternKind, Quantity, Rgba, Style};
use serde_json::{Value, json};

fn doc(style: Style) -> Document {
    Document::new(Design::grid(GridSource::new(3, 2)), style)
}

fn json_of(d: &Document) -> Value {
    serde_json::from_slice(&write(d, Layout::Pretty).unwrap()).unwrap()
}

fn effects() -> Style {
    Style {
        effects: Effects {
            ribbon_pattern: Some(FillPattern {
                kind: PatternKind::CrossHatch,
                angle_deg: 45.0,
                spacing: Quantity::mm(0.8),
                weight: Quantity::width(0.05),
                ink: Rgba(0x20, 0x10, 0x00, 0xc0),
            }),
            region_pattern: Some(FillPattern { kind: PatternKind::Dots, ..FillPattern::default() }),
            bevel: Some(Bevel { depth: 0.4, steps: 5 }),
            depth: Some(Depth { shadow: 0.5, highlight: 0.2, levels: 3 }),
        },
        ..Style::default()
    }
}

#[test]
fn no_effects_write_nothing_and_stay_1_0() {
    let v = json_of(&doc(Style::default()));
    assert_eq!(v["format_version"], "1.0.0");
    assert!(v["style"].get("effects").is_none());
}

#[test]
fn effects_round_trip_as_1_4() {
    let d = doc(effects());
    let v = json_of(&d);
    assert_eq!(v["format_version"], "1.4.0");
    let e = &v["style"]["effects"];
    assert_eq!(
        e["ribbon_pattern"],
        json!({
            "kind": "cross_hatch",
            "angle_deg": 45,
            "spacing": { "value": 0.8, "unit": "mm" },
            "weight": { "value": 0.05, "unit": "width" },
            "ink": "#201000c0"
        })
    );
    assert_eq!(e["region_pattern"]["kind"], "dots");
    assert_eq!(e["bevel"], json!({ "depth": 0.4, "steps": 5 }));
    assert_eq!(e["depth"], json!({ "shadow": 0.5, "highlight": 0.2, "levels": 3 }));
    let back = parse(&write(&d, Layout::Pretty).unwrap()).unwrap().document;
    assert_eq!(back.style, d.style);
    assert!(
        knotwork_format::schema::validate_against_schema(&v).is_empty(),
        "{:?}",
        knotwork_format::schema::validate_against_schema(&v)
    );
}

#[test]
fn bevel_alone_stamps_1_4() {
    let s = Style { effects: Effects { bevel: Some(Bevel::default()), ..Effects::default() }, ..Style::default() };
    assert_eq!(knotwork_format::style_version(&s), knotwork_format::FORMAT_VERSION_1_4);
    assert_eq!(json_of(&doc(s))["format_version"], "1.4.0");
}

#[test]
fn unknown_pattern_kinds_and_keys_are_kept() {
    let d = doc(effects());
    let mut v = json_of(&d);
    v["style"]["effects"]["ribbon_pattern"] = json!({ "kind": "celtic_spiral", "turns": 3 });
    v["style"]["effects"]["future"] = json!(true);
    let p = parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(p.document.style.effects.ribbon_pattern.is_none());
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Pretty).unwrap()).unwrap();
    assert_eq!(out["style"]["effects"]["ribbon_pattern"], json!({ "kind": "celtic_spiral", "turns": 3 }));
    assert_eq!(out["style"]["effects"]["future"], json!(true));
}

#[test]
fn out_of_range_values_are_rejected() {
    let d = doc(effects());
    for (path, bad) in [
        ("bevel/depth", json!(1.5)),
        ("bevel/steps", json!(0)),
        ("depth/levels", json!(9)),
        ("depth/shadow", json!(-0.1)),
    ] {
        let mut v = json_of(&d);
        let (a, b) = path.split_once('/').unwrap();
        v["style"]["effects"][a][b] = bad;
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err(), "{path}");
    }
    let mut v = json_of(&d);
    v["style"]["effects"]["ribbon_pattern"]["spacing"] = json!({ "value": 0, "unit": "mm" });
    assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
}
