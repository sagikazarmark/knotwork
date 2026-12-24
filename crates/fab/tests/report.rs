//! The Validation report's JSON shape, as knotwork-format will write it.
#![cfg(feature = "serde")]

mod common;

use common::*;
use knotwork_fab::{PrintSpec, validate_print};

#[test]
fn c05_report_json_shape() {
    let s = print_scene(&plait(30, 22));
    let r = validate_print(&s, &Default::default(), &PrintSpec::default());
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["purpose"], "print");
    assert_eq!(v["profile"], "print");
    let i = &v["issues"][0];
    assert_eq!(i["code"], "C05");
    assert_eq!(i["severity"], "error");
    assert_eq!(i["message_id"], "fab-c05-page-fit");
    assert_eq!(i["location"]["kind"], "global");
    assert_eq!(i["measured"]["unit"], "mm");
    assert_eq!(i["params"]["paper"], "a4");
    assert_eq!(i["params"]["w"]["unit"], "mm");
    let fixes = i["fixes"].as_array().unwrap();
    assert!(fixes.iter().any(|f| f["id"] == "enable_tiling" && f["action"]["action"] == "enable_tiling"));
    assert!(fixes.iter().any(|f| f["action"]["paper"] == "tabloid" && f["action"]["orientation"] == "landscape"));
    // Round trip.
    let back: knotwork_fab::ValidationReport = serde_json::from_value(v).unwrap();
    assert_eq!(back, r);
}
