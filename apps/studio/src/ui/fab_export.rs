//! The Export dialog's fabrication panel: Profile → Material (confidence badges, "tested
//! by", gates shown disabled with their reason) → Tool, the per-Purpose
//! settings, the preview (Stencil preview View for a Cut stencil, the
//! operation layers for Laser and Plotter), the validation panel grouped by
//! severity with clickable locations and Fix buttons, Force with a
//! confirmation, and Export through `DocumentStore::export` with the
//! `{design}_{profile}_{size}.{ext}` filename.
//!
//! Validation runs in a spawned task that lays the Design out in slices and
//! yields between them ([`FabRun`]), 150 ms after the last change.

use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_fab::{
    Format, KerfMode, LayerSelection, MatTiling, PathOrder, PenGap, PlotterMode, RegionParity, RegistrationKind,
    ScoreLines, Severity, TracingTool, TwoLayerSpec,
};
use knotwork_platform::ExportOutcome;

use super::Route;
use super::canvas::Shared;
use super::ctl::{now_ms, use_ctl, yield_now};
use super::export::{ACTIONS, BODY, FIELDSET, JobSizing, ROW, SCROLL, SizeProof, reveal, use_output};
#[cfg(any(target_arch = "wasm32", feature = "desktop"))]
use super::lifecycle::sleep_ms;
use super::style_panel::{use_host, use_num_locale};
use crate::core::export::JobSize;
use crate::core::export::svg_data_uri;
use crate::core::fab_export::{
    FabResult, FabRun, FabState, FixEffect, Preview, PurposeChoice, RUN_BUDGET, build_artifact, confidence_badge,
    design_fix_op, fab_filename, fix_history_label, fix_label, grouped, header, issue_focus, issue_text, location_text,
    measured_text, part_name, pref, profiles_for,
};
use crate::core::ops::Op;
use crate::core::print::severity_icon;
use crate::core::quantity::{NumLocale, format_num};
use crate::i18n::{t, tf};

/// A secondary note.
const NOTE: &str = "text-sm text-knot-muted";
/// A Fix button beside an issue.
const FIX: &str = "btn btn-xs btn-outline btn-primary";
/// A checkbox with its text.
const CHECK: &str = "label cursor-pointer gap-2";

/// Active invalid Fabrication drafts; even Force cannot submit an invalid draft.
#[derive(Clone, Copy)]
pub struct FabFields(pub Signal<std::collections::BTreeSet<&'static str>>);

/// Keep both engine diagnostics but present a shared cause and correction once.
fn margin_pair(report: &knotwork_fab::ValidationReport) -> Option<(usize, usize)> {
    let find = |name| report.issues.iter().position(|i| i.message_id == name);
    let a = find("fab-s07-margin-setting")?;
    let b = find("fab-s07-margin")?;
    (report.issues[a].fixes == report.issues[b].fixes).then_some((a, b))
}

/// Keep every measurement and local remedy, but present a shared cause once.
struct Finding {
    indices: Vec<usize>,
    common: Vec<knotwork_fab::Fix>,
}

// S09 repeats the engine's uniform-enlargement suggestion as a guarantee.
// Output margins stay physical, so only a new proof can make that claim.
fn diagnostic_groups(report: &knotwork_fab::ValidationReport) -> Vec<(Severity, Vec<usize>)> {
    let mut groups = grouped(report);
    if report
        .issues
        .iter()
        .any(|issue| issue.severity != Severity::Note && issue.fixes.iter().any(|f| f.id == "scale_to_legal"))
    {
        for (_, indices) in &mut groups {
            indices.retain(|&i| report.issues[i].message_id != "fab-s09-scale-to-legal");
        }
    }
    groups.retain(|(_, indices)| !indices.is_empty());
    groups
}

fn findings(report: &knotwork_fab::ValidationReport, indices: &[usize], skip: Option<usize>) -> Vec<Finding> {
    let mut groups: Vec<Finding> = Vec::new();
    for &i in indices {
        if Some(i) == skip {
            continue;
        }
        let issue = &report.issues[i];
        if let Some(group) = groups.iter_mut().find(|g| {
            let first = &report.issues[g.indices[0]];
            first.message_id == issue.message_id && first.code == issue.code && first.limit == issue.limit
        }) {
            group.common.retain(|fix| issue.fixes.contains(fix));
            group.indices.push(i);
        } else {
            groups.push(Finding { indices: vec![i], common: issue.fixes.clone() });
        }
    }
    for g in &mut groups {
        if report.issues[g.indices[0]].message_id == "fab-c02-bridge" {
            let width = |i: usize| report.issues[i].measured.as_ref().map_or(f64::INFINITY, |m| m.value);
            let worst = g.indices.iter().enumerate().min_by(|a, b| width(*a.1).total_cmp(&width(*b.1))).unwrap().0;
            g.indices.swap(0, worst);
        }
    }
    groups
}

/// A tool's scale suggestion describes a uniform enlargement of all geometry.
/// Only change the output boundary here; physical Frame margins stay fixed.
fn larger_output(res: &FabResult, factor: f64) -> JobSize {
    let bounds = res.scene.bounds;
    let artwork = bounds.width().max(bounds.height());
    let up = |v: f64| (v * 100.0).ceil() / 100.0;
    match res.state.size_for(res.state.purpose) {
        JobSize::Grid(mm) => JobSize::Grid(up(mm * factor)),
        JobSize::Frame(mm) => JobSize::Frame(up(mm + artwork * (factor - 1.0))),
        JobSize::Artwork(mm) => JobSize::Artwork(up(mm * factor)),
        JobSize::AsDesigned => JobSize::Artwork(up(artwork * factor)),
    }
}

enum Correction {
    Output,
    Style(Box<Op>),
}

struct Review {
    fix: knotwork_fab::Fix,
    change: Correction,
    checked: Result<Rc<FabResult>, String>,
}

impl Review {
    fn can_apply(&self, errors: u32) -> bool {
        // A new physical size must pass. An explicit Style edit can still
        // resolve a subset of findings while the maker keeps a fixed size.
        self.checked.as_ref().is_ok_and(|proof| {
            proof.preview.is_ok()
                && (proof.report.ok()
                    || (matches!(self.change, Correction::Style(_)) && proof.report.summary.errors < errors))
        })
    }
}

pub(super) fn path_label(purpose: PurposeChoice) -> &'static str {
    if purpose == PurposeChoice::CutStencil { "size-cut" } else { "size-tool" }
}

fn footprint(result: &FabResult, loc: NumLocale) -> String {
    footprint_text(result.state.purpose, result.scene.bounds, result.scene.frame, loc)
}

fn footprint_text(
    purpose: PurposeChoice,
    bounds: knotwork_geom::kurbo::Rect,
    frame: Option<knotwork_geom::kurbo::Rect>,
    loc: NumLocale,
) -> String {
    let dimensions = |r: knotwork_geom::kurbo::Rect| {
        format!("{} × {} {}", format_num(r.width(), 2, loc), format_num(r.height(), 2, loc), t("unit-mm"))
    };
    let mut label = format!("{} {}", t(path_label(purpose)), dimensions(bounds));
    if let Some(frame) = frame {
        label.push_str(&format!(" · {} {}", t("size-frame"), dimensions(frame)));
    }
    label
}

fn remedy_label(fix: &knotwork_fab::Fix, loc: NumLocale) -> String {
    match fix.action {
        knotwork_fab::FixAction::SetFrameMargin { mm: margin } => {
            crate::t!("proof-try-margin", margin = mm(margin, loc))
        }
        knotwork_fab::FixAction::ScaleToLegal { s, .. } => crate::t!("proof-try-scale", factor = format_num(s, 3, loc)),
        knotwork_fab::FixAction::WidenGapAll { to_mm } | knotwork_fab::FixAction::WidenGap { to_mm, .. } => {
            crate::t!("proof-try-gap", gap = mm(to_mm, loc))
        }
        _ => fix_label(fix, loc),
    }
}

/// Both the live proof and a proposed correction run the same sliced checks.
async fn check_job(
    knot: &knotwork_core::Knot,
    mut doc: knotwork_format::Document,
    st: &FabState,
    revs: (u64, u64),
    cached: Option<Rc<FabResult>>,
    mut phase: Signal<Option<u8>>,
    current: impl Fn() -> bool,
) -> Result<Option<Rc<FabResult>>, String> {
    let mut cache = crate::core::export::OutputSceneCache::default();
    let size = st.size_for(st.purpose);
    let margin = st.layout_options().frame_margin_mm;
    if !size
        .apply(&mut doc, st.purpose.purpose(), margin, &mut cache, || async {
            yield_now().await;
            current()
        })
        .await?
    {
        return Ok(None);
    }
    let mut job = FabRun::new(knot, &doc, st, revs, cached.map(|r| (r.scene.clone(), r.key)));
    loop {
        let start = now_ms();
        while now_ms() - start < 8.0 {
            if job.step(RUN_BUDGET) {
                return job.finish().map(Rc::new).map(Some);
            }
        }
        phase.set(Some(job.phase()));
        yield_now().await;
        if !current() {
            return Ok(None);
        }
    }
}

/// Empty means inherit; all other text must be a valid physical length.
pub fn parse_optional_mm(text: &str, min: f64, loc: NumLocale) -> Result<Option<f64>, String> {
    if text.trim().is_empty() { Ok(None) } else { super::print::parse_mm_draft(text, min, loc).map(Some) }
}

/// The confidence badge's classes: daisyUI `badge` tinted by confidence; the
/// `conf-X` token stays as a hook (tests/ssr_fab.rs). Complete literals.
fn confidence_class(c: knotwork_fab::Confidence) -> &'static str {
    match c {
        knotwork_fab::Confidence::Verified => "badge badge-sm badge-outline badge-success conf-V",
        knotwork_fab::Confidence::Supported => "badge badge-sm badge-outline badge-success conf-S",
        knotwork_fab::Confidence::Convention => "badge badge-sm badge-outline badge-info conf-C",
        knotwork_fab::Confidence::Unverified => "badge badge-sm badge-outline badge-warning conf-U",
    }
}

/// The colour of a severity heading or icon.
fn severity_class(sev: Severity) -> &'static str {
    match sev {
        Severity::Error => "text-error",
        Severity::Warning => "text-warning",
        Severity::Note => "text-info",
    }
}

/// An optional millimetre field: empty = `None` (the placeholder shows the
/// value used instead).
#[component]
pub fn OptMm(
    id: &'static str,
    label_id: &'static str,
    value: Option<f64>,
    placeholder: String,
    min: f64,
    decimals: u8,
    on_change: EventHandler<Option<f64>>,
) -> Element {
    let loc = use_num_locale();
    let mut draft = use_signal(|| value.map(|v| format_num(v, decimals, loc)).unwrap_or_default());
    let mut committed = use_signal(|| value);
    let fields = try_consume_context::<FabFields>();
    use_effect(use_reactive!(|(value, loc)| {
        if *committed.peek() != value {
            committed.set(value);
            draft.set(value.map(|v| format_num(v, decimals, loc)).unwrap_or_default());
        }
    }));
    use_effect(use_reactive!(|(min, loc)| {
        let invalid = parse_optional_mm(&draft(), min, loc).is_err();
        if let Some(FabFields(mut fields)) = fields {
            if invalid {
                fields.write().insert(id);
            } else {
                fields.write().remove(id);
            }
        }
    }));
    use_drop(move || {
        if let Some(FabFields(mut fields)) = fields
            && let Ok(mut fields) = fields.try_write()
        {
            fields.remove(id);
        }
    });
    let err = parse_optional_mm(&draft(), min, loc)
        .err()
        .map(|message| if id == "st-margin" { t("export-frame-margin-note") } else { message });
    rsx! {
        div { class: ROW,
            label { class: "label min-w-28", r#for: "{id}", {t(label_id)} }
            input {
                id: "{id}",
                r#type: "text",
                class: if err.is_some() { "input input-sm w-20 input-error" } else { "input input-sm w-20" },
                inputmode: "decimal",
                size: "6",
                placeholder: "{placeholder}",
                value: "{draft}",
                aria_invalid: if err.is_some() { "true" } else { "false" },
                aria_describedby: err.as_ref().map(|_| format!("{id}-error")),
                oninput: move |e| {
                    let text = e.value();
                    let parsed = parse_optional_mm(&text, min, loc);
                    draft.set(text);
                    if let Some(FabFields(mut fields)) = fields {
                        if parsed.is_err() { fields.write().insert(id); } else { fields.write().remove(id); }
                    }
                    if let Ok(v) = parsed {
                        committed.set(v);
                        on_change.call(v);
                    }
                },
            }
            span { class: NOTE, {t("unit-mm")} }
            if let Some(message) = err.as_ref() { span { id: "{id}-error", class: "text-sm text-error", role: "alert", "{message}" } }
        }
    }
}

fn mm(v: f64, loc: NumLocale) -> String {
    format!("{} {}", format_num(v, 3, loc), t("unit-mm"))
}

/// Where the preview is zoomed (list mm) and which issue it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Focus {
    issue: usize,
    rect: (f64, f64, f64, f64),
    /// Bumped on every click so the flash restarts.
    flash: u64,
}

/// Validation and approval both depend on these inputs, never the filename.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidationInputs {
    state: FabState,
    revs: (u64, u64),
    glyph_rev: u64,
    presets_rev: u64,
}

/// Approval is local to the dialog; the retained summary cannot authorise export.
pub type ForceApproval = ValidationInputs;

impl ValidationInputs {
    /// Captures the reviewed settings and Document revisions.
    pub fn new(mut state: FabState, revs: (u64, u64)) -> Self {
        state.filename = None;
        Self {
            state,
            revs,
            glyph_rev: crate::core::packs::glyph_revision(),
            presets_rev: crate::core::packs::installed_revision(),
        }
    }

    /// Whether these are still the reviewed validation inputs.
    pub fn matches(&self, state: &FabState, revs: (u64, u64)) -> bool {
        self == &Self::new(state.clone(), revs)
    }
}

/// Store measurements and the verdict without retaining a Scene or its SVG.
#[derive(Clone, PartialEq)]
pub(super) struct JobSummary {
    inputs: ValidationInputs,
    bounds: knotwork_geom::kurbo::Rect,
    frame: Option<knotwork_geom::kurbo::Rect>,
    verdict: Verdict,
}

#[derive(Clone, Copy, PartialEq)]
struct Verdict {
    errors: u32,
    warnings: u32,
}

impl Verdict {
    fn of(report: &knotwork_fab::ValidationReport) -> Self {
        Self {
            errors: report.summary.errors.saturating_sub(u32::from(margin_pair(report).is_some())),
            warnings: report.summary.warnings,
        }
    }

    fn text(self) -> String {
        if self.errors == 0 && self.warnings == 0 {
            t("print-no-issues")
        } else {
            crate::t!("print-summary-errors", errors = self.errors, warnings = self.warnings)
        }
    }
}

#[component]
pub(super) fn LastJob() -> Element {
    let ctl = use_ctl();
    let out = use_output();
    let loc = use_num_locale();
    let _glyph = super::ctl::use_glyph_revision()();
    let _installed = super::ctl::use_installed_revision()();
    let job = out.last_job.read();
    let state = out.fab.read();
    let Some(job) = job.as_ref().filter(|j| j.inputs.state.purpose == state.purpose) else { return rsx! {} };
    let s = ctl.session.read();
    let current = job.inputs.matches(&state, (s.doc.design_rev, s.doc.style_rev));
    rsx! {
        section { class: "studio-last-job text-sm",
            strong { {t(state.purpose.label_id())} }
            if current {
                p { {footprint_text(state.purpose, job.bounds, job.frame, loc)} }
                p { class: if job.verdict.errors > 0 { "text-error font-semibold" }, {job.verdict.text()} }
            } else {
                p { {t("job-recheck")} }
            }
            Link { class: "link link-primary", to: Route::Export {}, {t("job-review")} }
        }
    }
}

/// The fabrication panel of the Export dialog.
#[component]
pub fn FabExport(
    /// A validation result to start from (tests; normally the panel validates itself).
    #[props(default)]
    initial: Option<Shared<FabResult>>,
) -> Element {
    let ctl = use_ctl();
    let glyph_revision = super::ctl::use_glyph_revision();
    let host = use_host();
    let out = use_output();
    let loc = use_num_locale();
    let mut fab = out.fab;
    let mut result: Signal<Option<Rc<FabResult>>> = use_signal(move || initial.map(|s| s.0));
    let mut failure: Signal<Option<String>> = use_signal(|| None);
    let mut phase: Signal<Option<u8>> = use_signal(|| None);
    let mut trial_phase = use_signal(|| None::<u8>);
    let mut review_trigger = use_signal(|| (0usize, 0usize));
    let mut review = use_signal(|| None::<Rc<Review>>);
    let mut undo_style = use_signal(|| None::<(u64, u64)>);
    let mut undo_output = use_signal(|| None::<(FabState, ForceApproval)>);
    let mut expanded = use_signal(|| None::<usize>);
    let mut generation = use_signal(|| 0u64);
    let mut focus: Signal<Option<Focus>> = use_signal(|| None);
    let mut approval: Signal<Option<ForceApproval>> = use_signal(|| None);
    let mut confirm_force: Signal<Option<ForceApproval>> = use_signal(|| None);
    let mut busy = use_signal(|| false);
    let mut validation_request = use_signal(|| None::<(FabState, (u64, u64), u64)>);
    let installed_revision = super::ctl::use_installed_revision();
    let fields = use_context_provider(|| FabFields(Signal::new(Default::default()))).0;
    use_context_provider(|| super::print::PrintFields(fields));
    use_effect(move || {
        if !fields.read().is_empty() {
            approval.set(None);
            confirm_force.set(None);
            review.set(None);
        }
    });
    let mut wizard: Signal<Option<super::wizards::Wizard>> = use_signal(|| None);
    let revs = use_memo(move || {
        let s = ctl.session.read();
        (s.doc.design_rev, s.doc.style_rev)
    });
    // Everything validation depends on (the filename does not).
    let inputs = use_memo(move || {
        let mut st = fab.read().clone();
        st.filename = None;
        st
    });
    // Validate 150 ms after the last change, in slices.
    use_effect(move || {
        let st = inputs();
        let _ = installed_revision();
        let r = revs();
        let glyph = glyph_revision();
        let explicit = validation_request()
            .as_ref()
            .is_some_and(|(state, revs, revision)| state == &st && *revs == r && *revision == glyph);
        approval.set(None);
        confirm_force.set(None);
        let g = *generation.peek() + 1;
        generation.set(g);
        focus.set(None);
        expanded.set(None);
        review.set(None);
        trial_phase.set(None);
        failure.set(None);
        spawn(async move {
            #[cfg(any(target_arch = "wasm32", feature = "desktop"))]
            sleep_ms(150).await;
            #[cfg(all(not(target_arch = "wasm32"), not(feature = "desktop")))]
            yield_now().await;
            if *generation.peek() != g || crate::core::packs::glyph_revision() != glyph {
                return;
            }
            phase.set(Some(0));
            // Validation/Boolean and SVG stages are monolithic even though layout yields.
            if !explicit && !super::export::automatic_output_allowed(&ctl.session.peek().doc) {
                failure.set(Some("Automatic Fabrication validation is paused for this large Design.".into()));
                phase.set(None);
                return;
            }
            let Some(knot) = ctl.knot_now() else {
                failure.set(Some(t("export-no-knot")));
                phase.set(None);
                return;
            };
            let doc = ctl.session.peek().doc.document.clone();
            let cached = result.peek().clone();
            match check_job(&knot, doc, &st, r, cached, phase, || {
                *generation.peek() == g && crate::core::packs::glyph_revision() == glyph
            })
            .await
            {
                Ok(Some(res)) => {
                    if res.is_current(&fab.peek(), r) {
                        let mut last_job = out.last_job;
                        last_job.set(Some(JobSummary {
                            inputs: ValidationInputs::new(st, r),
                            bounds: res.scene.bounds,
                            frame: res.scene.frame,
                            verdict: Verdict::of(&res.report),
                        }));
                    }
                    result.set(Some(res));
                }
                Ok(None) => return,
                Err(e) => failure.set(Some(e)),
            }
            phase.set(None);
        });
    });

    let st = fab.read().clone();
    let purpose = st.purpose;
    let profile = st.profile();
    let materials = st.materials();
    let current = result.read().clone();
    // The result belongs to these settings and this Design (else it is stale).
    let _ = glyph_revision();
    let _ = installed_revision();
    let invalid = !fields.read().is_empty();
    let fresh = !invalid
        && failure().is_none()
        && current.as_ref().is_some_and(|r| r.is_current(&st, revs()))
        && phase().is_none();
    let pair = current.as_ref().and_then(|r| margin_pair(&r.report));
    let status = if invalid {
        t("proof-invalid")
    } else if let Some(p) = phase() {
        t(match p {
            0 => "export-validating-layout",
            1 => "export-validating-checks",
            _ => "export-validating-preview",
        })
    } else if failure().is_some() {
        t("proof-failed")
    } else if let Some(r) = current.as_ref().filter(|_| fresh) {
        Verdict::of(&r.report).text()
    } else {
        t("export-validating-layout")
    };
    let errors = current.as_ref().map_or(0, |r| r.report.summary.errors);
    let document = ctl.session.read().doc.document.clone();
    let ext = st.format().ext();
    let suggested = current
        .as_ref()
        .map(|r| fab_filename(&document, &st.profile, r.report.size_mm, ext))
        .unwrap_or_else(|| fab_filename(&document, &st.profile, [0.0, 0.0], ext));
    let filename = st.filename.clone().unwrap_or(suggested);
    let forced = approval.read().as_ref().is_some_and(|a| a.matches(&st, revs()));
    let reviewing = review.read().is_some() || trial_phase().is_some();
    let empty_output = current.as_ref().is_some_and(|r| r.empty_output());
    let can_export = fresh && !reviewing && !busy() && !empty_output && (errors == 0 || forced);
    let save = move || out.remember_fab(host);

    let do_export = {
        let filename = filename.clone();
        move |_| {
            let mut session = ctl.session;
            // Production dialogs adopt before mounting; standalone panels may
            // supply a checked initial state without Document-backed controls.
            if try_consume_context::<super::lifecycle::DocCtl>().is_some() {
                out.sync_document(&host.platform(), &mut session.write());
            }
            let Some(res) = result.peek().clone() else { return };
            let st = fab.peek().clone();
            let session = ctl.session.peek();
            let revs = (session.doc.design_rev, session.doc.style_rev);
            let mut doc = session.doc.document.clone();
            doc.style.cell = res.cell;
            drop(session);
            let forced = approval.peek().as_ref().is_some_and(|a| a.matches(&st, revs));
            if *busy.peek()
                || review.peek().is_some()
                || trial_phase.peek().is_some()
                || !fields.peek().is_empty()
                || phase.peek().is_some()
                || failure.peek().is_some()
                || !res.is_current(&st, revs)
                || res.empty_output()
                || (res.report.summary.errors > 0 && !forced)
            {
                return;
            }
            let name = filename.clone();
            busy.set(true);
            let platform = host.platform();
            spawn(async move {
                yield_now().await;
                if !res.is_current(&st, revs) {
                    busy.set(false);
                    return;
                }
                // Export the snapshot checked above, even if inputs change while yielding.
                match build_artifact(&res.scene, &doc, &st, revs, forced) {
                    Ok(a) => {
                        let mut parts = vec![(name.clone(), a.mime, a.bytes.clone())];
                        for (suffix, bytes) in &a.parts {
                            parts.push((part_name(&name, suffix), a.mime, bytes.clone()));
                        }
                        let mut last = None;
                        for (n, mime, bytes) in parts {
                            match platform.store.export(&n, mime, &bytes).await {
                                Ok(ExportOutcome::Saved(h)) => last = Some(h.name().to_owned()),
                                Ok(ExportOutcome::Downloaded { name }) => last = Some(name),
                                Ok(ExportOutcome::Cancelled) | Err(knotwork_platform::Error::Cancelled) => {
                                    last = None;
                                    break;
                                }
                                Err(e) => {
                                    host.toast(tf("export-failed", &[("msg", e.to_string().into())]), true);
                                    last = None;
                                    break;
                                }
                            }
                        }
                        if let Some(n) = last {
                            let id = if a.forced { "export-saved-forced" } else { "export-downloaded" };
                            host.toast(tf(id, &[("name", n.into())]), false);
                            out.remember_fab(host);
                            navigator().replace(Route::Editor {});
                        }
                    }
                    Err(m) => host.toast(tf("export-failed", &[("msg", m.into())]), true),
                }
                busy.set(false);
            });
        }
    };

    let mut cancel_review = move || {
        if trial_phase.take().is_some() {
            // Invalidate the in-flight trial, not the current, checked proof.
            generation += 1;
        }
        review.set(None);
        let (i, j) = *review_trigger.peek();
        reveal(&format!("#fix-{i}-{j}"));
    };
    let mut apply = move |fix: knotwork_fab::Fix, trigger: (usize, usize)| {
        let Some(res) = result.peek().clone() else { return };
        let r = *revs.peek();
        if !res.is_current(&fab.peek(), r)
            || phase.peek().is_some()
            || !fields.peek().is_empty()
            || trial_phase.peek().is_some()
            || *busy.peek()
        {
            return;
        }
        let mut document = ctl.session.peek().doc.document.clone();
        let mut style = crate::core::scene_prep::style(&document.style, &document.design);
        style.cell = res.cell;
        let mut candidate = fab.peek().clone();
        let eff = candidate.apply_fix(&fix, &res.scene, &style, r);
        review.set(None);
        approval.set(None);
        confirm_force.set(None);
        let change = match eff {
            FixEffect::Revalidate if matches!(fix.action, knotwork_fab::FixAction::SetFrameMargin { .. }) => {
                if matches!(candidate.size_for(candidate.purpose), JobSize::Frame(_)) {
                    // The artwork will change scale under existing stencil edits.
                    candidate.stencil.edits.clear();
                    candidate.edits_for = None;
                }
                Correction::Output
            }
            FixEffect::Revalidate => {
                fab.set(candidate);
                save();
                reveal("#validation-title");
                return;
            }
            FixEffect::Design(d) => {
                if let knotwork_fab::DesignDelta::Scale { s } = d {
                    let size = larger_output(&res, s);
                    candidate.set_size(candidate.purpose, size);
                    Correction::Output
                } else {
                    let Some(op) = design_fix_op(&document, &d) else {
                        host.toast(t("fab-fix-not-applicable"), true);
                        return;
                    };
                    d.apply_to_style(&mut document.style);
                    candidate.stencil.edits.clear();
                    candidate.edits_for = None;
                    Correction::Style(Box::new(op))
                }
            }
            FixEffect::Message(id) => return host.toast(t(&id), true),
        };
        let Some(knot) = ctl.knot_now() else { return };
        let g = *generation.peek();
        review_trigger.set(trigger);
        trial_phase.set(Some(0));
        spawn(async move {
            let active = || *generation.peek() == g && res.is_current(&fab.peek(), *revs.peek());
            let checked = check_job(&knot, document, &candidate, r, None, trial_phase, active).await;
            if *generation.peek() == g {
                trial_phase.set(None);
                if active() && fields.peek().is_empty() {
                    let checked = match checked {
                        Ok(Some(proof)) => Ok(proof),
                        Ok(None) => return,
                        Err(e) => Err(e),
                    };
                    review.set(Some(Rc::new(Review { fix, change, checked })));
                    reveal("#fix-review");
                }
            }
        });
    };

    let tool_id = st.tool.clone();
    let mut shown_scales = Vec::new();
    let material_entry = materials.iter().find(|e| Some(e.material.id.as_ref()) == st.material.as_deref()).cloned();
    rsx! {
        div { class: SCROLL,
        // `fab-body`: knot-dialogs.css sizes the preview's SVG under it.
        div { class: "fab-body {BODY}",
            div {
                div { class: ROW,
                    label { class: "label min-w-28", r#for: "export-profile", {t("export-profile")} }
                    select {
                        id: "export-profile",
                        class: "select select-sm flex-1 min-w-0",
                        onchange: move |e| {
                            fab.write().set_profile(&e.value());
                            save();
                        },
                        for p in profiles_for(purpose) {
                            option { key: "{p.id}", value: "{p.id}", selected: p.id == profile.id, "{p.label}" }
                        }
                        if !profiles_for(purpose).iter().any(|p| p.id == st.profile) {
                            option { value: "{st.profile}", selected: true, "{st.profile}" }
                        }
                    }
                    if profile.id == st.profile {
                        span { class: "proof-full-choice", aria_hidden: "true", "{profile.label}" }
                    }
                }
                div { class: ROW,
                    label { class: "label min-w-28", r#for: "export-material", {t("export-material")} }
                    select {
                        id: "export-material",
                        class: "select select-sm flex-1 min-w-0",
                        onchange: move |e| {
                            fab.write().set_material(&e.value());
                            save();
                        },
                        for e in materials.iter() {
                            option {
                                key: "{e.material.id}",
                                value: "{e.material.id}",
                                selected: Some(e.material.id.as_ref()) == st.material.as_deref(),
                                disabled: e.gate.is_some(),
                                {
                                    let badge = e.confidence.map(|c| format!(" [{}]", confidence_badge(c).0)).unwrap_or_default();
                                    match e.gate {
                                        Some(g) => format!("{}{badge} — {}", e.material.label, g.text(loc)),
                                        None => format!("{}{badge}", e.material.label),
                                    }
                                }
                            }
                        }
                    }
                    if let Some(e) = material_entry.as_ref() {
                        span { class: "proof-full-choice", aria_hidden: "true", "{e.material.label}" }
                    }
                }
                if let Some(e) = material_entry.clone() {
                    p { class: NOTE,
                        if let Some(c) = e.confidence {
                            span { class: confidence_class(c), "data-testid": "badge", title: t(confidence_badge(c).1), "{confidence_badge(c).0}" }
                            " " {t(confidence_badge(c).1)}
                        }
                        if let Some(tb) = e.tested_by.clone() {
                            " · " {tf("export-tested-by", &[("who", tb.who.into()), ("date", tb.date.into())])}
                        } else {
                            " · " {t("export-untested")}
                        }
                        if let Some(b) = e.material.min_bridge_mm.as_ref() {
                            " · " {tf("export-min-bridge", &[("mm", mm(b.value, loc).into())])}
                        }
                    }
                    for n in e.material.notes.iter() {
                        p { key: "{n}", class: NOTE, {t(n)} }
                    }
                }
                div { class: ROW,
                    label { class: "label min-w-28", r#for: "export-tool", {t("export-tool")} }
                    select {
                        id: "export-tool",
                        class: "select select-sm flex-1 min-w-0",
                        onchange: move |e| {
                            let v = e.value();
                            fab.write().tool = (!v.is_empty()).then_some(v);
                            save();
                        },
                        option { value: "", selected: tool_id.is_none(), {t("export-tool-none")} }
                        for tl in crate::core::fab_export::tools() {
                            option { key: "{tl.id}", value: "{tl.id}", selected: tool_id.as_deref() == Some(tl.id.as_ref()), "{tl.label}" }
                        }
                    }
                }
                if st.formats().len() > 1 {
                    fieldset { class: FIELDSET,
                        legend { class: "fieldset-legend", {t("export-format")} }
                        div { class: "flex flex-wrap items-center gap-3", role: "radiogroup", aria_label: t("export-format"),
                            for f in st.formats() {
                                label { key: "{f.ext()}", class: CHECK,
                                    input {
                                        r#type: "radio",
                                        class: "radio radio-sm",
                                        name: "fab-format",
                                        checked: st.format() == f,
                                        onchange: move |_| fab.write().format = Some(f),
                                    }
                                    {t(if f == Format::Dxf { "format-dxf" } else { "format-svg" })}
                                }
                            }
                        }
                    }
                }
                JobSizing { key: "{purpose.key()}", purpose, framed: st.framed(), construction: false }
                match purpose {
                    PurposeChoice::CutStencil => rsx! { StencilSettings { on_wizard: move |w| wizard.set(Some(w)) } },
                    PurposeChoice::Laser => rsx! { LaserSettings {} },
                    _ => rsx! { PlotterSettings {} },
                }
            }
            div { class: "fab-proof",
                id: "fab-proof", tabindex: "-1",
                h3 { class: "text-base font-semibold mt-0 mb-2",
                    if purpose == PurposeChoice::CutStencil { {t("export-preview-stencil")} } else { {t("export-preview-layers")} }
                }
                if !fresh && current.is_some() {
                    p { class: NOTE, {t(if invalid { "proof-last-valid" } else { "proof-previous" })} }
                }
                PreviewPane { result: current.clone().map(Shared), focus: focus(), stale: !fresh }
                if let Some(selected) = focus()
                    && let Some(issue) = current.as_ref().and_then(|r| r.report.issues.get(selected.issue)) {
                    p { class: "text-sm font-semibold", role: "status",
                        "{issue.code.as_str()} · "
                        if let Some(at) = location_text(issue, loc) { "{at}" }
                        if let Some(measure) = measured_text(issue, loc) { " · {measure}" }
                    }
                    button { r#type: "button", class: "btn btn-xs btn-ghost mt-1", onclick: move |_| {
                        if let Some(f) = focus() {
                            let _ = document::eval(&format!("document.querySelector('#finding-{}')?.focus(); return true;", f.issue));
                        }
                        focus.set(None);
                    }, {t("proof-return")} }
                }
                if let Some(r) = current.as_ref().filter(|_| fresh) {
                    {
                        let b = r.scene.bounds;
                        let grid = document.design.as_grid().and_then(|g| {
                            let pitch = knotwork_geom::resolve(r.cell, &knotwork_geom::UnitContext::default()).ok()?;
                            Some((f64::from(g.cols)*pitch, g.rows.to_f64()*pitch))
                        });
                        rsx! { SizeProof { grid, artwork: Some((b.width(), b.height())), footprint: r.scene.frame.map(|f| (f.width(), f.height())), basis: st.size_for(purpose).parts().0, artwork_label: path_label(purpose) } }
                    }
                    p { class: NOTE, {t("proof-fab-boundary")} }
                    p { class: NOTE,
                        {crate::t!("export-paths", n = r.report.summary.paths)}
                        if purpose == PurposeChoice::CutStencil {
                            " · " {crate::t!("export-islands", n = r.report.summary.islands)}
                            if let Some(b) = r.report.summary.min_bridge_mm {
                                " · " {tf("export-narrowest-bridge", &[("mm", mm(b, loc).into())])}
                            }
                        }
                    }
                }
            }
        }
        section {
            class: "fab-report text-sm",
            aria_labelledby: "validation-title",
            div { class: "flex flex-wrap items-center gap-2",
                h3 { id: "validation-title", tabindex: "-1", class: "text-base font-semibold m-0", {t("export-validation")} }
                if !reviewing { span {
                    class: if !fresh { "ms-auto font-semibold" } else if errors > 0 { "ms-auto font-semibold text-error" } else { "ms-auto font-semibold text-success" },
                    role: "status", "{status}"
                } }
            }
            if let Some(f) = failure() {
                p { class: "text-sm text-error", role: "alert", {tf("export-failed", &[("msg", f.into())])} }
                if st.size_for(purpose) != JobSize::AsDesigned {
                    button { class: FIX, onclick: move |_| {
                        fab.write().set_size(purpose, JobSize::AsDesigned);
                        reveal("#validation-title");
                    }, {t("proof-reset-size")} }
                }
            }
            if !reviewing && fresh && let Some((before, after)) = undo_output.read().as_ref()
                && after.matches(&st, revs()) {
                button { class: FIX, id: "undo-output", onclick: move |_| {
                    if let Some((before, after)) = undo_output.take()
                        && after.matches(&fab.peek(), *revs.peek()) {
                        {
                            let mut state = fab.write();
                            state.set_size(purpose, before.size_for(purpose));
                            state.stencil.frame_margin_mm = before.stencil.frame_margin_mm;
                            state.stencil.edits = before.stencil.edits;
                            state.edits_for = before.edits_for;
                        }
                        save();
                        reveal("#validation-title");
                    }
                }, {t("ui-undo")} " · " {t(if before.stencil.frame_margin_mm != st.stencil.frame_margin_mm { "export-frame-margin" } else { "export-size" })} }
            }
            if !reviewing && undo_style() == Some(revs()) {
                div { class: ROW,
                    span { {t("proof-style-changed")} }
                    button { class: FIX, id: "undo-style", onclick: move |_| {
                        if undo_style() == Some(*revs.peek()) {
                            ctl.act(crate::core::state::Action::Undo);
                            undo_style.set(None);
                            reveal("#validation-title");
                        }
                    }, {t("ui-undo")} }
                }
            }
            if reviewing {
                section { class: "fab-review", id: "fix-review", tabindex: "-1", aria_live: "polite", "data-output-review": "true",
                    onkeydown: move |e| {
                        if e.key() == Key::Escape {
                            e.stop_propagation();
                            cancel_review();
                        }
                    },
                    if let Some(proposal) = review.read().clone() {
                        h4 { class: "font-semibold", {remedy_label(&proposal.fix, loc)} }
                        p { {t(if matches!(proposal.fix.action, knotwork_fab::FixAction::SetFrameMargin { .. }) {
                            if matches!(st.size_for(purpose), JobSize::Frame(_)) { "proof-margin-frame" } else { "proof-margin-art" }
                        } else if matches!(proposal.change, Correction::Output) { "proof-job-only" } else { "proof-edit-style" })} }
                        if let Ok(proof) = &proposal.checked {
                            div { class: "fab-preview-change flex flex-wrap gap-4 items-center tabular-nums",
                                PreviewPane { result: Some(Shared(proof.clone())), focus: None, stale: false }
                                div {
                                    if let Some(original) = &current && matches!(proposal.change, Correction::Output) {
                                        p { class: NOTE, {footprint(original, loc)} " ↓" }
                                    }
                                    strong { {footprint(proof, loc)} }
                                    p { class: if proof.report.ok() { "text-success" } else { "text-error" }, {header(&proof.report)} }
                                    if let Some(bridge) = proof.report.summary.min_bridge_mm {
                                        p { {crate::t!("export-narrowest-bridge", mm = mm(bridge, loc))} }
                                    }
                                }
                            }
                            if proof.preview.is_err() {
                                p { class: "text-error", {t("proof-trial-failed")} }
                            } else if proof.report.summary.errors > 0 && proof.report.summary.errors >= errors {
                                p { class: "text-error", {t("proof-no-improvement")} }
                            } else if !proposal.can_apply(errors) {
                                p { class: "text-error", {t("proof-trial-failed")} }
                            }
                        } else {
                            p { class: "text-error", {t("proof-trial-failed")} }
                        }
                        div { class: ROW,
                            button { class: "btn btn-sm", onclick: move |_| cancel_review(), {t("export-cancel")} }
                            if proposal.can_apply(errors) {
                                button { id: "apply-correction", class: "btn btn-sm btn-primary",
                                    onclick: move |_| {
                                        let Some(change) = review.peek().clone() else { return };
                                        let r = *revs.peek();
                                        let Some(original) = result.peek().clone() else { return };
                                        if !change.can_apply(original.report.summary.errors) || !fields.peek().is_empty() || !original.is_current(&fab.peek(), r) { return; }
                                        match &change.change {
                                            Correction::Output => {
                                                let Ok(proof) = &change.checked else { return };
                                                // Apply exactly the checked settings, retaining a filename
                                                // typed while reviewing. Undo also restores stencil edits.
                                                let mut next = proof.state.clone();
                                                next.filename = fab.peek().filename.clone();
                                                fab.set(next);
                                                undo_output.set(Some((original.state.clone(), ForceApproval::new(fab.peek().clone(), r))));
                                                save();
                                            }
                                            Correction::Style(op) => {
                                                if ctl.commit(*op.clone(), fix_history_label(&change.fix, loc)) {
                                                    let session = ctl.session.peek();
                                                    undo_style.set(Some((session.doc.design_rev, session.doc.style_rev)));
                                                }
                                            }
                                        }
                                        review.set(None);
                                        reveal("#validation-title");
                                    },
                                    {t(if matches!(proposal.fix.action, knotwork_fab::FixAction::SetFrameMargin { .. }) { "proof-apply-margin" }
                                        else if matches!(proposal.change, Correction::Output) { "proof-apply-output" } else { "proof-apply-style" })}
                                }
                            }
                        }
                    } else { {t("export-validating-checks")} }
                }
            }
            if !super::export::automatic_output_allowed(&ctl.session.peek().doc) {
                button { r#type: "button", class: "btn btn-sm", disabled: busy() || phase().is_some(),
                    onclick: move |_| validation_request.set(Some((inputs(), revs(), glyph_revision()))),
                    "Validate Fabrication"
                }
            }
            if let Some(r) = current.clone().filter(|_| fresh && !reviewing) {
                for (sev, idxs) in diagnostic_groups(&r.report) {
                    div { key: "{sev:?}", class: "mt-2",
                        h4 { class: "text-sm font-semibold m-0 {severity_class(sev)}",
                            {t(match sev { Severity::Error => "export-errors", Severity::Warning => "export-warnings", Severity::Note => "export-notes" })}
                            {format!(" ({})", idxs.iter().filter(|&&i| pair.is_none_or(|(_,b)| i != b)).count())}
                        }
                        ul { class: "list-none m-0 p-0",
                            for group in findings(&r.report, &idxs, pair.map(|p| p.1)) {
                                li { class: "fab-finding", key: "{group.indices[0]}",
                                if group.indices.len() > 1 {
                                    strong {
                                        if r.report.issues[group.indices[0]].message_id == "fab-c02-bridge" {
                                            {crate::t!("proof-narrow-bridges", n = group.indices.len() as u32)}
                                        } else {
                                            {crate::t!("proof-occurrences", n = group.indices.len() as u32)}
                                        }
                                    }
                                }
                                for &i in group.indices.iter().take(if expanded() == Some(group.indices[0]) { group.indices.len() } else { 1 }) {
                                {
                                    let issue = &r.report.issues[i];
                                    let at = issue_focus(issue, &r.scene).zip(r.preview.as_ref().ok()).map(|(rect, p)| {
                                        let (x0, y0) = p.to_list((rect.x0, rect.y0));
                                        let (x1, y1) = p.to_list((rect.x1, rect.y1));
                                        (x0, y0, x1, y1)
                                    });
                                    let selected = focus().is_some_and(|f| f.issue == i);
                                    let fixes = issue.fixes.iter().filter(|fix| {
                                        if i != group.indices[0] && group.common.contains(fix) { return false; }
                                        if let knotwork_fab::FixAction::ScaleToLegal { s, .. } = fix.action {
                                            if shown_scales.contains(&s) { return false; }
                                            shown_scales.push(s);
                                        }
                                        true
                                    }).cloned().collect::<Vec<_>>();
                                    rsx! {
                                        div {
                                            key: "{i}",
                                            class: if selected {
                                                "flex flex-wrap gap-2 items-start py-1 px-1 border-b border-knot-border bg-knot-accent-bg rounded-box"
                                            } else {
                                                "flex flex-wrap gap-2 items-start py-1 px-1 border-b border-knot-border"
                                            },
                                            button {
                                                r#type: "button",
                                                class: "flex-1 basis-96 text-start bg-transparent border-0 p-0 m-0 font-normal text-base-content cursor-pointer link link-hover disabled:cursor-default disabled:no-underline disabled:opacity-100",
                                                "data-code": issue.code.as_str(),
                                                id: "finding-{i}",
                                                disabled: at.is_none(),
                                                title: if at.is_some() { t("export-show-location") } else { String::new() },
                                                onclick: move |_| {
                                                    if let Some(rect) = at {
                                                        let flash = focus.peek().map_or(1, |f| f.flash + 1);
                                                        focus.set(Some(Focus { issue: i, rect, flash }));
                                                        reveal("#fab-proof");
                                                    }
                                                },
                                                span { class: severity_class(issue.severity), "{severity_icon(issue.severity)} " }
                                                strong { "{issue.code.as_str()} " }
                                                if issue.message_id == "fab-c02-bridge" && group.indices.len() > 1 && i == group.indices[0]
                                                    && let Some(measurement) = measured_text(issue, loc) {
                                                    {crate::t!("export-narrowest-bridge", mm = measurement)}
                                                } else {
                                                    {r.finding_text(issue, loc)}
                                                }
                                                if let Some(l) = location_text(issue, loc) {
                                                    span { class: NOTE, " — {l}" }
                                                }
                                                if !matches!(issue.message_id.as_ref(), "fab-c02-bridge" | "fab-c03-feature")
                                                    && let Some(m) = measured_text(issue, loc) {
                                                    span { class: NOTE, " ({m})" }
                                                }
                                                if at.is_some() { span { class: "text-primary underline ms-2", {t("proof-locate")} } }
                                            }
                                            if let Some((a,b)) = pair && a == i {
                                                details { class: "basis-full",
                                                    summary { class: "cursor-pointer", {t("export-frame-margin")} }
                                                    {issue_text(&r.report.issues[b], loc)}
                                                    if let Some(m) = measured_text(&r.report.issues[b], loc) { " ({m})" }
                                                }
                                            }
                                            span { class: "flex flex-wrap gap-1",
                                                for (j, f) in fixes.into_iter().enumerate() {
                                                    button {
                                                        key: "{j}", id: "fix-{i}-{j}",
                                                        r#type: "button",
                                                        class: FIX,
                                                        "data-fix": "{f.id}",
                                                        disabled: reviewing || busy(),
                                                        onclick: move |_| apply(f.clone(), (i, j)),
                                                        {remedy_label(&f, loc)}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if i == group.indices[0] && group.indices.len() > 1 {
                                    {
                                        let first = group.indices[0];
                                        let open = expanded() == Some(first);
                                        rsx! {
                                            button { class: "btn btn-sm btn-ghost", aria_expanded: open,
                                                onclick: move |_| { expanded.set((!open).then_some(first)); focus.set(None); },
                                                {t(if open { "proof-hide-locations" } else { "proof-all-locations" })}
                                            }
                                        }
                                    }
                                }
                                }
                                }
                            }
                        }
                    }
                }
            }
            if errors > 0 && fresh && !reviewing && !empty_output {
                button {
                    r#type: "button", id: "force-export", class: "btn btn-sm btn-outline mt-3",
                    aria_pressed: forced, disabled: busy(),
                    onclick: move |_| {
                        if !forced {
                            if !fields.peek().is_empty() || *busy.peek() || phase.peek().is_some() { return; }
                            if !result.peek().as_ref().is_some_and(|r| r.is_current(&fab.peek(), *revs.peek())) { return; }
                            confirm_force.set(Some(ForceApproval::new(fab.peek().clone(), *revs.peek())));
                        } else {
                            approval.set(None);
                            confirm_force.set(None);
                        }
                    },
                    if forced { "✓ " }
                    {t("export-force")}
                }
            }
        }
        if confirm_force.read().as_ref().is_some_and(|a| a.matches(&st, revs())) && fresh {
            div { class: "alert alert-error alert-soft block", role: "alertdialog", aria_labelledby: "force-title", "data-output-review": "true",
                tabindex: "-1", onmounted: move |_| reveal("[role=alertdialog]"),
                onkeydown: move |e| {
                    if e.key() == Key::Escape {
                        e.stop_propagation();
                        confirm_force.set(None);
                        reveal("#force-export");
                    }
                },
                h3 { id: "force-title", class: "text-base font-semibold mt-0 mb-1", {t("export-force-title")} }
                ul { class: "list-disc ps-6 my-1",
                    if let Some(r) = current.as_ref() {
                        for (_, indices) in grouped(&r.report).into_iter().filter(|(sev,_)| *sev == Severity::Error) {
                            for group in findings(&r.report, &indices, pair.map(|p| p.1)) {
                                li { key: "{group.indices[0]}", "{group.indices.len()} × " {issue_text(&r.report.issues[group.indices[0]], loc)} }
                            }
                        }
                    }
                }
                p { class: "my-2", {t("export-force-note")} }
                div { class: "flex flex-wrap items-center justify-end gap-2 mt-2",
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| { confirm_force.set(None); approval.set(None); reveal("#force-export"); }, {t("export-cancel")} }
                    button { r#type: "button", id: "force-confirm", class: "btn btn-sm btn-error", disabled: !fields.read().is_empty(), onclick: move |_| {
                        if !fields.peek().is_empty() { return; }
                        let reviewed = confirm_force.peek().clone();
                        let s = ctl.session.peek();
                        let revs = (s.doc.design_rev, s.doc.style_rev);
                        if let Some(a) = reviewed
                            && a.matches(&fab.peek(), revs)
                            && result.peek().as_ref().is_some_and(|r| r.is_current(&fab.peek(), revs))
                            && phase.peek().is_none()
                        {
                            approval.set(Some(a));
                        }
                        confirm_force.set(None);
                        reveal("#fab-export");
                    }, {t("export-force-confirm")} }
                }
            }
        }
        if let Some(w) = wizard() {
            super::wizards::CalibrationDialog { which: w, on_close: move |_| wizard.set(None) }
        }
        div { class: ROW,
            label { class: "label", r#for: "fab-filename", {t("export-filename")} }
            input {
                id: "fab-filename",
                class: "input input-sm flex-1 min-w-0",
                r#type: "text",
                size: "34",
                value: "{filename}",
                oninput: move |e| fab.write().filename = Some(e.value()),
            }
        }
        }
        super::lifecycle::ToastMessage {}
        div { class: ACTIONS,
            if let Some(r) = current.as_ref().filter(|_| fresh && !reviewing) {
                button { class: "link fab-footprint", onclick: move |_| reveal("#fab-proof"), {footprint(r, loc)} }
            }
            button { r#type: "button", class: if fresh && !reviewing && errors > 0 && !forced { "btn btn-sm btn-primary proof-status" } else { "link proof-status" }, aria_live: "polite",
                onclick: move |_| reveal(if invalid { "[aria-invalid=true]" } else if reviewing { "#fix-review" } else { "#validation-title" }),
                if reviewing { {t("export-preview")} }
                else if fresh && errors > 0 && !forced { {t("job-review")} " · {status}" }
                else { "{status}" }
            }
            span { class: "ms-auto" }
            button { r#type: "button", class: "btn btn-sm", onclick: move |_| { navigator().replace(Route::Editor {}); }, {t("ui-close")} }
            button {
                r#type: "button",
                class: "btn btn-sm btn-primary",
                id: "fab-export",
                disabled: !can_export,
                onclick: do_export,
                if busy() { {t("export-busy")} } else if errors > 0 && forced { {t("export-do-forced")} } else { {t("export-do")} }
            }
        }
    }
}

/// The preview with click-to-locate: the SVG is placed in an outer `<svg>`
/// whose `viewBox` zooms to the focused issue, where a ring flashes.
/// `preview`: knot-dialogs.css sizes the SVG and animates the ring.
#[component]
fn PreviewPane(result: Option<Shared<FabResult>>, focus: Option<Focus>, stale: bool) -> Element {
    const PANE: &str = "preview card card-border border-knot-border bg-knot-canvas p-2 grid place-items-center";
    let Some(Shared(r)) = result else {
        return rsx! { div { class: PANE, p { class: NOTE, {t("export-validating-layout")} } } };
    };
    if r.empty_output() {
        return rsx! { div { class: PANE, p { class: NOTE, role: "status", {t("fab-empty-recovery")} } } };
    }
    let p: Preview = match &r.preview {
        Ok(p) => p.clone(),
        Err(e) => {
            return rsx! { div { class: PANE, p { class: "text-sm text-error", {tf("export-failed", &[("msg", e.clone().into())])} } } };
        }
    };
    let uri = svg_data_uri(&p.svg);
    let (w, h) = p.size;
    let vb = match focus {
        Some(f) => {
            let (x0, y0, x1, y1) = f.rect;
            let pad = ((x1 - x0).max(y1 - y0)) * 1.5;
            format!("{} {} {} {}", x0 - pad, y0 - pad, x1 - x0 + 2.0 * pad, y1 - y0 + 2.0 * pad)
        }
        None => format!("0 0 {w} {h}"),
    };
    rsx! {
        div { class: if stale { "{PANE} opacity-55" } else { "{PANE}" },
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{vb}",
                role: "img",
                "aria-label": t("export-preview"),
                preserve_aspect_ratio: "xMidYMid meet",
                image { href: "{uri}", x: "0", y: "0", width: "{w}", height: "{h}", opacity: if focus.is_some() { "0.35" } else { "1" } }
                if let Some(f) = focus {
                    {
                        let (x0, y0, x1, y1) = f.rect;
                        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                        let radius = ((x1 - x0).max(y1 - y0)) / 2.0;
                        rsx! {
                            g { key: "{f.flash}",
                                defs { clipPath { id: "located-feature", circle { cx: "{cx}", cy: "{cy}", r: "{radius}" } } }
                                image { href: "{uri}", x: "0", y: "0", width: "{w}", height: "{h}", clip_path: "url(#located-feature)" }
                                circle { class: "flash", cx: "{cx}", cy: "{cy}", r: "{radius}", fill: "none", stroke: "var(--color-primary)", stroke_width: "3", vector_effect: "non-scaling-stroke" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Cut-stencil settings.
#[component]
fn StencilSettings(on_wizard: EventHandler<super::wizards::Wizard>) -> Element {
    let out = use_output();
    let fields = use_context::<FabFields>();
    let loc = use_num_locale();
    let mut fab = out.fab;
    let st = fab.read().clone();
    let s = st.stencil.clone();
    let mat_offset = st.material().and_then(|m| m.pencil_offset_mm.map(|g| g.value));
    let offset_placeholder = format_num(mat_offset.unwrap_or(s.tool.offset_mm()), 2, loc);
    let reg_key = match s.registration {
        RegistrationKind::None => "none",
        RegistrationKind::CrosshairSlots { .. } => "crosshair",
        RegistrationKind::PencilTick { .. } => "tick",
    };
    let tool_key = |t: TracingTool| match t {
        TracingTool::Pencil05 => "pencil05",
        TracingTool::Pencil07 => "pencil07",
        TracingTool::Fineliner04 => "fineliner04",
        TracingTool::Paint => "paint",
    };
    rsx! {
        fieldset { class: FIELDSET,
            legend { class: "fieldset-legend", {t("purpose-cut-stencil")} }
            OptMm {
                id: "st-margin",
                label_id: "export-frame-margin",
                value: Some(s.frame_margin_mm),
                placeholder: "15".to_string(),
                min: 0.0,
                decimals: 1,
                on_change: move |v: Option<f64>| fab.write().stencil.frame_margin_mm = v.unwrap_or(15.0),
            }
            if !fields.0.read().contains("st-margin") {
                p { class: NOTE, {t("export-frame-margin-note")} }
            }
            div { class: ROW,
                label { class: "label min-w-28", r#for: "st-tracing", {t("export-tracing-tool")} }
                select {
                    id: "st-tracing",
                    class: "select select-sm w-auto",
                    onchange: move |e| {
                        let v = match e.value().as_str() {
                            "pencil07" => TracingTool::Pencil07,
                            "fineliner04" => TracingTool::Fineliner04,
                            "paint" => TracingTool::Paint,
                            _ => TracingTool::Pencil05,
                        };
                        fab.write().stencil.tool = v;
                    },
                    for (tt, id) in [(TracingTool::Pencil05, "tracing-pencil05"), (TracingTool::Pencil07, "tracing-pencil07"), (TracingTool::Fineliner04, "tracing-fineliner04"), (TracingTool::Paint, "tracing-paint")] {
                        option { key: "{id}", value: tool_key(tt), selected: s.tool == tt, {t(id)} }
                    }
                }
            }
            div { class: ROW,
                OptMm {
                    id: "st-pencil",
                    label_id: "export-pencil-offset",
                    value: s.pencil_offset_mm,
                    placeholder: offset_placeholder,
                    min: 0.0,
                    decimals: 2,
                    on_change: move |v| fab.write().stencil.pencil_offset_mm = v,
                }
                button { r#type: "button", id: "calibrate-pencil", class: "btn btn-sm", onclick: move |_| on_wizard.call(super::wizards::Wizard::Pencil), {t("export-calibrate")} }
                button { r#type: "button", id: "calibrate-tear", class: "btn btn-sm", onclick: move |_| on_wizard.call(super::wizards::Wizard::Tear), {t("export-tear-test")} }
            }
            div { class: ROW,
                label { class: "label min-w-28", r#for: "st-reg", {t("export-registration")} }
                select {
                    id: "st-reg",
                    class: "select select-sm w-auto",
                    onchange: move |e| {
                        let mut w = fab.write();
                        w.stencil.registration = match e.value().as_str() {
                            "none" => RegistrationKind::None,
                            "tick" => RegistrationKind::PencilTick { dia_mm: 2.0 },
                            _ => RegistrationKind::default(),
                        };
                    },
                    option { value: "crosshair", selected: reg_key == "crosshair", {t("registration-crosshair")} }
                    option { value: "tick", selected: reg_key == "tick", {t("registration-tick")} }
                    option { value: "none", selected: reg_key == "none", {t("registration-none")} }
                }
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: s.registration_pair, onchange: move |e| fab.write().stencil.registration_pair = e.checked() }
                    {t("export-registration-pair")}
                }
            }
            OptMm {
                id: "st-repeat",
                label_id: "export-repeat",
                value: s.repeat_mm,
                placeholder: String::new(),
                min: 1.0,
                decimals: 1,
                on_change: move |v| fab.write().stencil.repeat_mm = v,
            }
            div { class: "flex flex-wrap items-center gap-3 my-1",
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: s.flip_set, onchange: move |e| fab.write().stencil.flip_set = e.checked() }
                    {t("export-flip-set")}
                }
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: s.two_layer.is_some(), onchange: move |e| fab.write().stencil.two_layer = e.checked().then(TwoLayerSpec::default) }
                    {t("export-two-layer")}
                }
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: s.mat_tiling.is_some(), onchange: move |e| fab.write().stencil.mat_tiling = e.checked().then(MatTiling::default) }
                    {t("export-mat-tiling")}
                }
            }
            if !s.edits.is_empty() {
                p { class: NOTE,
                    {crate::t!("export-stencil-edits", n = s.edits.len())}
                    " "
                    button { r#type: "button", class: "btn btn-xs btn-ghost", onclick: move |_| { let mut w = fab.write(); w.stencil.edits.clear(); w.edits_for = None; }, {t("export-stencil-edits-clear")} }
                }
            }
        }
    }
}

/// Laser settings: kerf and its mode shown from the
/// Profile and Material, layers, score and engrave options.
#[component]
fn LaserSettings() -> Element {
    let out = use_output();
    let loc = use_num_locale();
    let mut fab = out.fab;
    let st = fab.read().clone();
    let l = st.laser.clone();
    let profile = st.profile();
    let (mode, kerf) = knotwork_fab::kerf_for(&l, &profile, st.material().as_ref());
    let kerf_key = |m: KerfMode| m.as_str();
    let layers = l.layers;
    rsx! {
        fieldset { class: FIELDSET,
            legend { class: "fieldset-legend", {t("purpose-laser")} }
            div { class: ROW,
                label { class: "label min-w-28", r#for: "ls-kerf-mode", {t("export-kerf-mode")} }
                select {
                    id: "ls-kerf-mode",
                    class: "select select-sm w-auto",
                    onchange: move |e| {
                        fab.write().laser.kerf = match e.value().as_str() {
                            "baked" => Some(KerfMode::Baked),
                            "cam" => Some(KerfMode::Cam),
                            "none" => Some(KerfMode::None),
                            _ => None,
                        };
                    },
                    option { value: "", selected: l.kerf.is_none(), {tf("kerf-profile-default", &[("mode", t(kerf_mode_id(profile.kerf_default)).into())])} }
                    for m in [KerfMode::Baked, KerfMode::Cam, KerfMode::None] {
                        option { key: "{kerf_key(m)}", value: kerf_key(m), selected: l.kerf == Some(m), {t(kerf_mode_id(m))} }
                    }
                }
            }
            OptMm {
                id: "ls-kerf",
                label_id: "export-kerf",
                value: l.kerf_mm,
                placeholder: format_num(kerf, 2, loc),
                min: 0.0,
                decimals: 2,
                on_change: move |v| fab.write().laser.kerf_mm = v,
            }
            p { class: NOTE, {tf("export-kerf-effective", &[("mode", t(kerf_mode_id(mode)).into()), ("mm", mm(kerf, loc).into())])} }
            div { class: "flex flex-wrap items-center gap-3 my-1", role: "group", aria_label: t("export-layers"),
                span { class: "label min-w-28", {t("export-layers")} }
                for (key, on, id) in [("cut", layers.cut, "fab-word-cut"), ("score", layers.score, "fab-word-score"), ("engrave", layers.engrave, "fab-word-engrave"), ("registration", layers.registration, "fab-word-registration")] {
                    label { key: "{key}", class: CHECK,
                        input {
                            r#type: "checkbox",
                            class: "checkbox checkbox-sm",
                            checked: on,
                            onchange: move |e| {
                                let mut w = fab.write();
                                let mut sel: LayerSelection = w.laser.layers;
                                match key {
                                    "cut" => sel.cut = e.checked(),
                                    "score" => sel.score = e.checked(),
                                    "engrave" => sel.engrave = e.checked(),
                                    _ => sel.registration = e.checked(),
                                }
                                if sel != LayerSelection::NONE {
                                    w.laser.layers = sel;
                                }
                            },
                        }
                        {t(id)}
                    }
                }
            }
            div { class: ROW,
                label { class: "label min-w-28", r#for: "ls-score", {t("export-score")} }
                select {
                    id: "ls-score",
                    class: "select select-sm w-auto",
                    onchange: move |e| {
                        fab.write().laser.score = match e.value().as_str() {
                            "edges" => ScoreLines::Edges,
                            "none" => ScoreLines::None,
                            _ => ScoreLines::Centrelines,
                        };
                    },
                    option { value: "centrelines", selected: l.score == ScoreLines::Centrelines, {t("score-centrelines")} }
                    option { value: "edges", selected: l.score == ScoreLines::Edges, {t("score-edges")} }
                    option { value: "none", selected: l.score == ScoreLines::None, {t("score-none")} }
                }
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: l.score_under_gaps, onchange: move |e| fab.write().laser.score_under_gaps = e.checked() }
                    {t("export-score-under-gaps")}
                }
            }
            div { class: "flex flex-wrap items-center gap-3 my-1",
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: l.engrave_regions, onchange: move |e| fab.write().laser.engrave_regions = e.checked() }
                    {t("export-engrave-regions")}
                }
                select {
                    class: "select select-sm w-auto",
                    aria_label: t("export-engrave-parity"),
                    disabled: !l.engrave_regions,
                    onchange: move |e| {
                        fab.write().laser.engrave_parity = match e.value().as_str() {
                            "a" => RegionParity::A,
                            "b" => RegionParity::B,
                            _ => RegionParity::Both,
                        };
                    },
                    option { value: "both", selected: l.engrave_parity == RegionParity::Both, {t("parity-both")} }
                    option { value: "a", selected: l.engrave_parity == RegionParity::A, {t("parity-a")} }
                    option { value: "b", selected: l.engrave_parity == RegionParity::B, {t("parity-b")} }
                }
                label { class: CHECK,
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: l.engrave_ribbons, onchange: move |e| fab.write().laser.engrave_ribbons = e.checked() }
                    {t("export-engrave-ribbons")}
                }
            }
            label { class: "label flex cursor-pointer gap-2 my-1",
                input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: l.stencil, onchange: move |e| fab.write().laser.stencil = e.checked() }
                {t("export-laser-stencil")}
            }
        }
    }
}

fn kerf_mode_id(m: KerfMode) -> &'static str {
    match m {
        KerfMode::Baked => "kerf-baked",
        KerfMode::Cam => "kerf-cam",
        KerfMode::None => "kerf-none",
    }
}

/// Plotter settings: knife or pen, path order, under
/// gap and pen width.
#[component]
fn PlotterSettings() -> Element {
    let out = use_output();
    let loc = use_num_locale();
    let mut fab = out.fab;
    let p = fab.read().plotter.clone();
    let gap = match p.under_gap {
        PenGap::None => None,
        PenGap::Mm(v) => Some(v),
    };
    rsx! {
        fieldset { class: FIELDSET,
            legend { class: "fieldset-legend", {t("purpose-plotter")} }
            div { class: "flex flex-wrap items-center gap-3 my-1", role: "radiogroup", aria_label: t("export-plotter-mode"),
                label { class: CHECK,
                    input { r#type: "radio", class: "radio radio-sm", name: "pl-mode", checked: p.mode == PlotterMode::Cut, onchange: move |_| fab.write().plotter.mode = PlotterMode::Cut }
                    {t("plotter-cut")}
                }
                label { class: CHECK,
                    input { r#type: "radio", class: "radio radio-sm", name: "pl-mode", checked: p.mode == PlotterMode::Draw, onchange: move |_| fab.write().plotter.mode = PlotterMode::Draw }
                    {t("plotter-draw")}
                }
            }
            if p.mode == PlotterMode::Draw {
                div { class: ROW,
                    label { class: "label min-w-28", r#for: "pl-order", {t("export-order")} }
                    select {
                        id: "pl-order",
                        class: "select select-sm w-auto",
                        onchange: move |e| fab.write().plotter.order = PathOrder::parse(&e.value()).unwrap_or_default(),
                        option { value: "strand", selected: p.order == PathOrder::Strand, {t("order-strand")} }
                        option { value: "layer", selected: p.order == PathOrder::Layer, {t("order-layer")} }
                        option { value: "inner-first", selected: p.order == PathOrder::InnerFirst, {t("order-inner-first")} }
                    }
                }
                OptMm {
                    id: "pl-gap",
                    label_id: "export-under-gap",
                    value: gap,
                    placeholder: t("export-under-gap-none"),
                    min: 0.0,
                    decimals: 2,
                    on_change: move |v: Option<f64>| fab.write().plotter.under_gap = v.filter(|x| *x > 0.0).map_or(PenGap::None, PenGap::Mm),
                }
                OptMm {
                    id: "pl-pen",
                    label_id: "export-pen-width",
                    value: Some(p.pen_width_mm),
                    placeholder: format_num(0.35, 2, loc),
                    min: 0.05,
                    decimals: 2,
                    on_change: move |v: Option<f64>| fab.write().plotter.pen_width_mm = v.unwrap_or(0.35),
                }
            }
        }
    }
}

/// The Tool picker and K01 warnings of the Style panel ("tool-aware
/// warnings"): the derived Scene against the Tool's limits, with the
/// "enlarge, don't thin" fixes as undoable Design changes.
#[component]
pub fn ToolWarnings() -> Element {
    let ctl = use_ctl();
    let installed_revision = super::ctl::use_installed_revision();
    let _ = installed_revision();
    let host = use_host();
    let out = use_output();
    let loc = use_num_locale();
    // Only the Tool pref here: the full restore (user Materials) stays in the Export chunk.
    use_hook(move || out.restore_tool(&host.platform()));
    let mut fab = out.fab;
    let tool = use_memo(move || {
        let _ = installed_revision();
        fab.read().tool()
    });
    let issues = use_memo(move || {
        let tool = tool()?;
        let d = ctl.derived.read();
        let s = ctl.session.read();
        if !tool_scene_current(&d, &s.doc) {
            return None;
        }
        let scene = d.scene.clone()?;
        Some(knotwork_fab::tool_issues(&scene, &tool))
    });
    let tool_id = fab.read().tool.clone();
    let reviewed = (ctl.derived.read().generation, installed_revision(), tool());
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
            legend { class: "fieldset-legend", {t("export-tool")} }
            select {
                id: "style-tool",
                class: "select select-sm w-full",
                aria_label: t("export-tool"),
                onchange: move |e| {
                    let v = e.value();
                    let p = host.platform();
                    let _ = if v.is_empty() { p.prefs.remove(pref::TOOL) } else { p.prefs.set(pref::TOOL, &v) };
                    fab.write().tool = (!v.is_empty()).then_some(v);
                },
                option { value: "", selected: tool_id.is_none(), {t("export-tool-none")} }
                for tl in crate::core::fab_export::tools() {
                    option { key: "{tl.id}", value: "{tl.id}", selected: tool_id.as_deref() == Some(tl.id.as_ref()), "{tl.label}" }
                }
            }
            if let Some(list) = issues() {
                if list.is_empty() {
                    p { class: "text-sm text-success my-1", {t("tool-ok")} }
                }
                ul { class: "list-none m-0 p-0",
                    for (k, i) in list.into_iter().enumerate() {
                        li { key: "{k}", class: "text-sm text-warning my-1 flex flex-wrap items-center gap-1", "data-code": i.code.as_str(),
                            "⚠ " {issue_text(&i, loc)}
                            for (j, f) in i.fixes.iter().cloned().enumerate() {
                                button {
                                    key: "{j}",
                                    r#type: "button",
                                    class: FIX,
                                    onclick: {
                                        let reviewed = reviewed.clone();
                                        move |_| {
                                        let s = ctl.session.peek();
                                        if !tool_scene_current(&ctl.derived.peek(), &s.doc) { return; }
                                        if reviewed != (ctl.derived.peek().generation, crate::core::packs::installed_revision(), fab.peek().tool()) { return; }
                                        drop(s);
                                        let delta = match f.action {
                                            knotwork_fab::FixAction::ScaleToLegal { s, .. } => knotwork_fab::DesignDelta::Scale { s },
                                            knotwork_fab::FixAction::WidenGapAll { to_mm } => knotwork_fab::DesignDelta::Gap { crossing: None, to_mm },
                                            _ => return,
                                        };
                                        let doc = ctl.session.peek().doc.document.clone();
                                        if let Some(op) = design_fix_op(&doc, &delta) {
                                            ctl.commit(op, fix_history_label(&f, loc));
                                        }
                                        }
                                    },
                                    {fix_label(&f, loc)}
                                }
                            }
                        }
                    }
                }
            } else if tool_id.is_some() {
                p { class: "text-sm text-knot-muted my-1", role: "status", {t("export-validating-layout")} }
            }
            for n in tool().map(|t| t.notes.to_vec()).unwrap_or_default() {
                p { key: "{n}", class: NOTE, {t(&n)} }
            }
        }
    }
}

/// Tool validation needs the current complete geometry, never a provisional
/// centreline Scene or geometry retained from a failed/older derivation.
pub fn tool_scene_current(d: &crate::core::derive::Derived, doc: &crate::core::doc::DocState) -> bool {
    d.scene_complete
        && d.scene.is_some()
        && d.scene_for.0 == doc.design_rev
        && d.scene_for.1 == doc.style_rev
        && d.glyph_for == crate::core::packs::glyph_revision()
}
