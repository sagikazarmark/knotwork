//! S3: tool-aware constraint presets and check K01.

mod common;

use knotwork_fab::{
    CheckCode, ExportSettings, FixAction, Severity, ToolKind, min_inner_radius, shipped_tool, shipped_tools,
    tool_issues, validate,
};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Quantity, Scene, Style, layout};

fn scene_at(cell_mm: f64, purpose: Purpose) -> Scene {
    let d = common::breaks_5x7();
    let knot = d.weave().unwrap();
    let style = Style { cell: Quantity::mm(cell_mm), ..Style::default() };
    let mode = (purpose != Purpose::Print).then_some(GeometryMode::True);
    layout(&knot, &d, &style, purpose, &LayoutOptions { mode, ..LayoutOptions::default() }).unwrap()
}

#[test]
fn shipped_tools_are_graded() {
    let ids: Vec<&str> = shipped_tools().iter().map(|t| t.id.as_ref()).collect();
    assert_eq!(ids, ["swivel_knife", "beveller_3", "v_tool_60_6", "gouge_8", "gouge_6", "pyrography_pen"]);
    for t in shipped_tools() {
        assert!(
            t.min_width_mm.is_some() || t.min_gap_mm.is_some() || t.min_radius_mm.is_some(),
            "{} limits nothing",
            t.id
        );
        assert_eq!(ToolKind::parse(t.kind.as_str()), Some(t.kind));
    }
    assert_eq!(shipped_tool("swivel_knife").unwrap().kind, ToolKind::SwivelKnife);
}

/// A 10 mm cell (width 3 mm, gap 1.5 mm) is too fine for a swivel knife with
/// a 2 mm beveller: width, gap and inside radius all warn, with
/// "enlarge, don't thin" fixes.
#[test]
fn k01_swivel_knife_on_a_small_knot() {
    let s = scene_at(10.0, Purpose::TransferSheet);
    let t = shipped_tool("swivel_knife").unwrap();
    let issues = tool_issues(&s, t);
    let ids: Vec<&str> = issues.iter().map(|i| i.message_id.as_ref()).collect();
    assert_eq!(ids, ["fab-k01-width", "fab-k01-gap", "fab-k01-radius"], "{issues:#?}");
    for i in &issues {
        assert_eq!((i.code, i.severity), (CheckCode::K01, Severity::Warning));
        assert!(i.measured.is_some() && i.limit.is_some());
        assert!(!i.fixes.is_empty());
        // Never thins a ribbon or narrows a gap.
        for f in &i.fixes {
            match &f.action {
                FixAction::ScaleToLegal { s, .. } => assert!(*s > 1.0),
                FixAction::WidenGapAll { to_mm } => assert!(*to_mm > s.gap_mm),
                other => panic!("unexpected fix {other:?}"),
            }
        }
    }
    let width = &issues[0];
    let FixAction::ScaleToLegal { s: k, .. } = width.fixes[0].action else { panic!() };
    assert!((k - 6.0 / s.width_mm).abs() < 1e-3, "{k}");
    let radius = &issues[2];
    assert!(matches!(radius.location, knotwork_fab::Location::Point { .. }));
}

/// Scaling up clears the limits: the edge radius grows with the scale.
#[test]
fn k01_clears_at_a_larger_size() {
    let small = scene_at(10.0, Purpose::TransferSheet);
    let big = scene_at(35.0, Purpose::TransferSheet);
    let (r10, _) = min_inner_radius(&small).unwrap();
    let (r35, _) = min_inner_radius(&big).unwrap();
    assert!((r35 - 3.5 * r10).abs() < 1e-3 * r35.max(1.0), "{r10} → {r35}");
    let t = shipped_tool("swivel_knife").unwrap();
    assert!(tool_issues(&big, t).is_empty(), "{:#?}", tool_issues(&big, t));
}

/// K01 reaches the report of any Purpose and never blocks.
#[test]
fn k01_in_validate_for_any_purpose() {
    for (purpose, profile) in
        [(Purpose::Print, "print"), (Purpose::Laser, "lightburn"), (Purpose::TransferSheet, "transfer")]
    {
        let s = scene_at(8.0, purpose);
        let settings =
            ExportSettings { tool: Some(shipped_tool("v_tool_60_6").unwrap().clone()), ..Default::default() };
        let r = validate(&s, purpose, knotwork_fab::shipped_profile(profile).unwrap(), None, &settings);
        let k01: Vec<_> = r.with_code(CheckCode::K01).collect();
        assert!(!k01.is_empty(), "{purpose:?}");
        assert!(k01.iter().all(|i| i.severity == Severity::Warning));
        let plain =
            validate(&s, purpose, knotwork_fab::shipped_profile(profile).unwrap(), None, &ExportSettings::default());
        assert_eq!(plain.with_code(CheckCode::K01).count(), 0);
        assert_eq!(r.summary.errors, plain.summary.errors, "K01 adds no errors");
    }
}
