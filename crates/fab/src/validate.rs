//! Validation for Print and Transfer sheet.

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::string::ToString;
use alloc::vec::Vec;

use knotwork_geom::kurbo::Rect;
use knotwork_geom::{Purpose, Scene, Style};
use knotwork_render::display_list;

use crate::boxwrap::fit_rect;
use crate::content::{Content, list_options, list_rect, print_view, transfer_content};
use crate::paper::{Paper, shipped_papers};
use crate::plan::{PAGE_LIMIT, PAGE_WARNING, fits, page_count, tile_area_ok};
use crate::report::{
    CheckCode, Fix, FixAction, Issue, Location, Measure, Param, Params, Severity, ValidationReport, round3,
};
use crate::spec::{LineWeight, PrintSpec, TransferSheetSpec};
use crate::tile::single_area;

/// A reduced editor Scene cannot establish physical validation. Reuse C08's
/// stroke-as-geometry finding; exporters reject this contract even with force.
pub(crate) fn detail_report(scene: &Scene, purpose: Purpose, profile: &str) -> Option<ValidationReport> {
    if crate::require_full_scene(scene).is_ok() {
        return None;
    }
    let mut r = ValidationReport::new(purpose, "", [scene.bounds.width(), scene.bounds.height()]);
    r.profile = Cow::Owned(profile.to_string());
    r.issues.push(issue(CheckCode::C08, Severity::Error, "fab-c08-stroke-as-geometry", Params::new()));
    r.finish();
    Some(r)
}

pub(crate) fn params(list: &[(&'static str, Param)]) -> Params {
    list.iter().map(|(k, v)| (Cow::Borrowed(*k), v.clone())).collect()
}

pub(crate) fn mm(v: f64) -> Param {
    Param::Quantity(Measure::mm(v))
}

pub(crate) fn fix(id: &'static str, label: &'static str, p: Params, action: FixAction) -> Fix {
    Fix { id: Cow::Borrowed(id), label_id: Cow::Borrowed(label), params: p, auto: true, action }
}

pub(crate) fn issue(code: CheckCode, severity: Severity, id: &'static str, p: Params) -> Issue {
    Issue {
        code,
        severity,
        message_id: Cow::Borrowed(id),
        params: p,
        location: Location::Global,
        measured: None,
        limit: None,
        fixes: Vec::new(),
    }
}

fn single_fits(drawn: Rect, spec: &PrintSpec, paper: &Paper) -> bool {
    fits(drawn.size(), single_area(paper, spec.scale_bar || spec.instruction).size())
}

/// The smallest shipped paper (by area, portrait before landscape) other
/// than the current one whose single page holds the design.
fn larger_paper(drawn: Rect, spec: &PrintSpec) -> Option<Paper> {
    let mut papers: Vec<&Paper> = shipped_papers().iter().filter(|p| p.id != spec.paper.id).collect();
    papers.sort_by(|a, b| (a.w_mm * a.h_mm).total_cmp(&(b.w_mm * b.h_mm)));
    for p in papers {
        for o in [crate::Orientation::Portrait, crate::Orientation::Landscape] {
            let cand = p.clone().with_orientation(o).with_margin(spec.paper.margin_mm);
            if single_fits(drawn, spec, &cand) {
                return Some(cand);
            }
        }
    }
    None
}

/// The page checks shared by Print and Transfer sheet, over the drawn
/// rectangle (Scene mm).
pub(crate) fn check_pages(
    drawn: Rect,
    purpose: Purpose,
    profile: &'static str,
    spec: &PrintSpec,
    validity: &str,
) -> ValidationReport {
    if let Some(wrap) = &spec.box_wrap {
        let mut r = crate::boxwrap::box_report(drawn, purpose, profile, spec, wrap);
        validity_and_notes(&mut r, spec, validity, false);
        r.finish();
        return r;
    }
    let mut r = ValidationReport::new(purpose, profile, [drawn.width(), drawn.height()]);
    let (fits_single, pages) = page_count(drawn, spec);
    r.summary.pages = pages;
    r.summary.bed_fit = fits_single || spec.tiling.enabled;
    let area = single_area(&spec.paper, spec.scale_bar || spec.instruction);
    let paper_fix = |r: &mut Issue| {
        if let Some(p) = larger_paper(drawn, spec) {
            r.fixes.push(fix(
                "choose_paper",
                "fab-fix-choose-paper",
                params(&[("paper", Param::Text(p.id.to_string()))]),
                FixAction::ChoosePaper { paper: p.id.clone(), orientation: p.orientation },
            ));
        }
    };
    if !fits_single && !spec.tiling.enabled {
        let mut i = issue(
            CheckCode::C05,
            Severity::Error,
            "fab-c05-page-fit",
            params(&[
                ("w", mm(drawn.width())),
                ("h", mm(drawn.height())),
                ("avail_w", mm(area.width())),
                ("avail_h", mm(area.height())),
                ("paper", Param::Text(spec.paper.id.to_string())),
            ]),
        );
        // Report the dimension that overflows most.
        let (m, l) = if drawn.width() / area.width().max(1e-9) >= drawn.height() / area.height().max(1e-9) {
            (drawn.width(), area.width())
        } else {
            (drawn.height(), area.height())
        };
        i.measured = Some(Measure::mm(m));
        i.limit = Some(Measure::mm(l));
        let rotated = spec.paper.clone().with_orientation(spec.paper.orientation.flipped());
        if single_fits(drawn, spec, &rotated) {
            i.fixes.push(fix(
                "rotate_to_fit",
                "fab-fix-rotate-to-fit",
                Params::new(),
                FixAction::RotateToFit { orientation: rotated.orientation },
            ));
        }
        i.fixes.push(fix("enable_tiling", "fab-fix-enable-tiling", Params::new(), FixAction::EnableTiling));
        paper_fix(&mut i);
        r.issues.push(i);
    } else if !fits_single && !tile_area_ok(spec, &spec.tiling) {
        let mut i = issue(CheckCode::C05, Severity::Error, "fab-c05-paper-too-small", Params::new());
        paper_fix(&mut i);
        r.issues.push(i);
    } else if pages > PAGE_LIMIT {
        let mut i = issue(CheckCode::C05, Severity::Error, "fab-c05-too-many-pages", Params::new());
        i.measured = Some(Measure::count(pages, "pages"));
        i.limit = Some(Measure::count(PAGE_LIMIT, "pages"));
        paper_fix(&mut i);
        r.issues.push(i);
    } else if pages > PAGE_WARNING {
        let mut i = issue(CheckCode::C05, Severity::Warning, "fab-c05-many-pages", Params::new());
        i.measured = Some(Measure::count(pages, "pages"));
        i.limit = Some(Measure::count(PAGE_WARNING, "pages"));
        paper_fix(&mut i);
        r.issues.push(i);
    }
    validity_and_notes(&mut r, spec, validity, !fits_single && spec.tiling.enabled);
    r.finish();
    r
}

/// The S12 Validity note and the mirror/tiling notes.
fn validity_and_notes(r: &mut ValidationReport, spec: &PrintSpec, validity: &str, tiled: bool) {
    // Validity is reported, never enforced.
    if validity != "alternating" && !validity.is_empty() {
        r.issues.push(issue(
            CheckCode::S12,
            Severity::Note,
            "fab-s12-validity",
            params(&[("validity", Param::Text(validity.to_string()))]),
        ));
    }
    if spec.mirror {
        r.notes.push(Cow::Borrowed("fab-note-mirrored"));
    }
    if tiled {
        r.notes.push(Cow::Borrowed("fab-note-tiled"));
    }
}

/// The drawn rectangle of a Print (the DisplayList's extent), or the Scene
/// bounds when the Scene cannot be drawn.
fn print_drawn(scene: &Scene, style: &Style, spec: &PrintSpec) -> Rect {
    if spec.depth_annotations.is_some()
        && let Ok(c) = crate::content::print_content(scene, style, spec)
    {
        return c.drawn;
    }
    match display_list(scene, &print_view(spec), style, &list_options()) {
        Ok(l) => list_rect(l.size, l.offset),
        Err(_) => scene.bounds,
    }
}

/// Validates a Print (for `Purpose::Print`): C05 page fit
/// (Error with fixes RotateToFit / EnableTiling / ChoosePaper when it does
/// not fit and tiling is off; Warning above 100 pages) and an S12 Note for
/// Open or Non-alternating Knots. Never panics, never fails.
pub fn validate_print(scene: &Scene, style: &Style, spec: &PrintSpec) -> ValidationReport {
    if let Some(r) = detail_report(scene, Purpose::Print, "print") {
        return r;
    }
    check_pages(
        fit_rect(scene, print_drawn(scene, style, spec), spec),
        Purpose::Print,
        "print",
        spec,
        &scene.summary.validity,
    )
}

/// Print checks over the exact prepared content, without rendering a second list.
pub fn validate_print_content(scene: &Scene, content: &Content, spec: &PrintSpec) -> ValidationReport {
    if let Some(r) = detail_report(scene, Purpose::Print, "print") {
        return r;
    }
    check_pages(fit_rect(scene, content.drawn, spec), Purpose::Print, "print", spec, &scene.summary.validity)
}

/// Transfer checks over the exact prepared content, without regenerating lines.
pub fn validate_transfer_content(scene: &Scene, content: &Content, spec: &TransferSheetSpec) -> ValidationReport {
    if let Some(r) = detail_report(scene, Purpose::TransferSheet, "transfer") {
        return r;
    }
    let mut report = check_pages(
        fit_rect(scene, content.drawn, &spec.print),
        Purpose::TransferSheet,
        "transfer",
        &spec.print,
        &scene.summary.validity,
    );
    check_t01(&mut report, content);
    report
}

/// T01: no fills and line weights in {0.25, 0.35, 0.5} mm.
pub(crate) fn check_t01(r: &mut ValidationReport, content: &Content) {
    let fills = content.items.iter().filter(|i| i.paint.fill.is_some()).count();
    let bad_width = content.items.iter().find(|i| {
        i.paint.stroke.is_some() && !LineWeight::ALL.iter().any(|w| (w.mm() - i.paint.stroke_width).abs() < 1e-9)
    });
    if fills > 0 {
        let mut i =
            issue(CheckCode::T01, Severity::Error, "fab-t01-fill", params(&[("count", Param::Int(fills as i64))]));
        i.measured = Some(Measure::count(fills as u32, "paths"));
        i.limit = Some(Measure::count(0, "paths"));
        r.issues.push(i);
    }
    if let Some(b) = bad_width {
        let mut i = issue(CheckCode::T01, Severity::Error, "fab-t01-line-weight", BTreeMap::new());
        i.measured = Some(Measure::mm(round3(b.paint.stroke_width)));
        r.issues.push(i);
    }
    r.finish();
}

/// Validates a Transfer sheet: the Print checks over the transfer lines plus
/// T01. Never panics, never fails.
pub fn validate_transfer(scene: &Scene, spec: &TransferSheetSpec) -> ValidationReport {
    if let Some(r) = detail_report(scene, Purpose::TransferSheet, "transfer") {
        return r;
    }
    match transfer_content(scene, spec) {
        Ok(c) => {
            let mut r = check_pages(
                fit_rect(scene, c.drawn, &spec.print),
                Purpose::TransferSheet,
                "transfer",
                &spec.print,
                &scene.summary.validity,
            );
            check_t01(&mut r, &c);
            r
        }
        Err(_) => check_pages(scene.bounds, Purpose::TransferSheet, "transfer", &spec.print, &scene.summary.validity),
    }
}
