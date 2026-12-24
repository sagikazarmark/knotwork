//! S4: the published JSON Schema.
#![cfg(feature = "schemars")]

use knotwork_core::{Design, GridSource};
use knotwork_format::schema::{DOCUMENT_SCHEMA_ID, report_schema, schema, validate_against, validate_against_schema};
use knotwork_format::{Document, to_value};
use knotwork_geom::Style;
use serde_json::{Value, json};

fn base() -> Value {
    to_value(&Document::new(Design::grid(GridSource::new(4, 4)), Style::default())).unwrap()
}

fn issues_for(f: impl FnOnce(&mut Value)) -> Vec<knotwork_format::SchemaIssue> {
    let mut v = base();
    f(&mut v);
    validate_against_schema(&v)
}

#[test]
fn schema_metadata() {
    let s = serde_json::to_value(schema()).unwrap();
    assert_eq!(s["$id"], json!(DOCUMENT_SCHEMA_ID));
    assert_eq!(s["$schema"], json!("https://json-schema.org/draft/2020-12/schema"));
    assert_eq!(s["required"], json!(["format", "format_version", "design", "style"]));
    assert_eq!(s["additionalProperties"], json!(true));
    assert!(validate_against_schema(&base()).is_empty());
}

#[test]
fn negative_corpus_fails_with_paths() {
    let paths = |issues: Vec<knotwork_format::SchemaIssue>| issues.into_iter().map(|i| i.path).collect::<Vec<_>>();
    let p = paths(issues_for(|v| v["design"]["source"]["cols"] = json!(2000)));
    assert!(p.iter().any(|p| p == "/design/source/cols"), "{p:?}");
    let p = paths(issues_for(|v| v["design"]["source"]["rows"] = json!(2.25)));
    assert!(p.iter().any(|p| p == "/design/source/rows"), "{p:?}");
    let p = paths(issues_for(|v| v["style"]["width"]["unit"] = json!("furlong")));
    assert!(p.iter().any(|p| p == "/style/width/unit"), "{p:?}");
    let p = paths(issues_for(|v| v["design"]["source"]["breaks"] = json!([[2, 1, "x"]])));
    assert!(p.iter().any(|p| p.starts_with("/design/source")), "{p:?}");
    let p = paths(issues_for(|v| v["format"] = json!("svg")));
    assert!(p.iter().any(|p| p == "/format"), "{p:?}");
    let p = paths(issues_for(|v| {
        v.as_object_mut().unwrap().shift_remove("style");
    }));
    assert!(p.iter().any(|p| p.is_empty()), "{p:?}");
    let p = paths(issues_for(|v| v["design"]["overrides"] = json!({ "strands": [{ "fingerprint": "7:xyz" }] })));
    assert!(!p.is_empty());
    // Odd parity is a semantic rule, checked by parse rather than the schema.
    assert!(issues_for(|v| v["design"]["source"]["breaks"] = json!([[2, 2, "h"]])).is_empty());
}

#[test]
fn forward_compatible_shapes_validate() {
    // Border is a known kind since format 1.2: its shape is checked too.
    assert!(
        !issues_for(|v| v["design"]["source"] = json!({ "kind": "border", "path": { "kind": "straight" } })).is_empty()
    );
    assert!(
        issues_for(|v| v["design"]["source"] = json!({ "kind": "border",
            "path": { "kind": "rectangle", "w": 32, "h": 22 },
            "unit": { "inline": { "kind": "grid", "cols": 3, "rows": 2, "breaks": [[3, 2, "h"]] } },
            "corner": "plait", "fit": { "kind": "stretch", "tolerance": 0.05 }, "terminations": [null, null] }))
        .is_empty()
    );
    assert!(
        issues_for(|v| v["design"]["source"] = json!({ "kind": "border",
            "path": { "kind": "closed", "points": [[0, 0], [10, 0], [5, 8]] },
            "unit": { "ref": "knot.units.plait-2" }, "corner": { "ref": "knot.corners.knot" },
            "fit": { "kind": "exact" }, "repeats": 12, "terminations": ["point", { "kind": "zoomorph", "glyph": "g" }] }))
        .is_empty()
    );
    assert!(issues_for(|v| v["design"]["source"] = json!({ "kind": "x_polar", "rings": 2.5 })).is_empty());
    // Polar and lattice are known kinds since format 1.1: their shape is checked.
    assert!(!issues_for(|v| v["design"]["source"] = json!({ "kind": "polar", "rings": 2.5 })).is_empty());
    assert!(
        issues_for(|v| v["design"]["source"] =
            json!({ "kind": "polar", "sectors": 12, "rings": 2.5, "shape": { "kind": "disc" }, "breaks": [[1, 2, "r"]] }))
        .is_empty()
    );
    assert!(
        issues_for(|v| v["design"]["source"] = json!({ "kind": "lattice", "lattice": { "kind": "tri" },
            "extent": { "kind": "triangle", "side": 4 }, "breaks": [[1, 0, "a"]], "masks": [[0, 0, 1, 1]] }))
        .is_empty()
    );
    assert!(!issues_for(|v| v["design"]["source"]["breaks"] = json!([[1, 2, "t"]])).is_empty(), "grid letters");
    assert!(issues_for(|v| v["style"]["curve_family"] = json!({ "kind": "hobby" })).is_empty());
    assert!(issues_for(|v| v["x_tool"] = json!({ "any": [1, 2] })).is_empty());
    assert!(!issues_for(|v| v["style"]["curve_family"] = json!({ "kind": "tangent_bezier" })).is_empty());
}

#[test]
fn report_schema_is_usable() {
    let s = report_schema();
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v["$id"], json!("https://knotwork.cc/schema/knot-report-1.json"));
    let ok = json!({
        "format": "knot-report", "format_version": "1.0.0", "document": "lattice.knot", "ok": false,
        "purpose": "cut_stencil", "profile": "cricut_12x12", "material": "pet_190", "size_mm": [120.5, 80],
        "summary": { "errors": 1, "warnings": 0, "notes": 0, "pages": 0, "bed_fit": true, "pieces": 3, "islands": 1,
                     "min_bridge_mm": 1.2, "min_feature_mm": null, "paths": 12, "nodes": 300, "open_paths": 0,
                     "duplicate_segments": 0, "scale_to_legal": 1.25 },
        "issues": [{ "code": "C01", "severity": "error", "message_id": "fab-c01-island",
                     "params": { "area": { "value": 12.5, "unit": "mm2" } },
                     "location": { "kind": "island", "id": 1, "at": [10, 10] }, "measured": null, "limit": null,
                     "fixes": [{ "id": "add_bridge", "label_id": "fab-fix-add-bridge", "params": {}, "auto": false,
                                 "action": { "action": "add_bridge", "island": 1, "at": [11, 10], "width_mm": 1.5 } }] }],
        "notes": ["fab-note-weed-negatives"]
    });
    let issues = validate_against(&s, &ok);
    assert!(issues.is_empty(), "{issues:#?}");
    let dto: knotwork_format::ReportDto = serde_json::from_value(ok.clone()).unwrap();
    let again: knotwork_format::ReportDto = serde_json::from_value(serde_json::to_value(&dto).unwrap()).unwrap();
    assert_eq!(again, dto);
    assert_eq!(dto.issues[0].fixes[0].action.action, "add_bridge");
    let mut bad = ok.clone();
    bad["issues"][0]["code"] = json!("ISLAND");
    bad["issues"][0]["severity"] = json!("fatal");
    assert_eq!(validate_against(&s, &bad).len(), 2);
    let mut bad = ok;
    bad["format"] = json!("knot");
    assert!(!validate_against(&s, &bad).is_empty());
}
