//! The Worksheet dialog, route `/worksheet` over the Editor:
//! level or the three-level set, Bain steps, dot
//! pitch, paper, reviewed languages, answer key and the Dyslexia
//! preset (following the user's preference) → one PDF through knotwork-fab's
//! `worksheet_set`, with the text from the app's Fluent messages
//! ([`FluentText`](crate::core::worksheet::FluentText)). Opened from Print.
//! Small components: one per fieldset.

use dioxus::prelude::*;
use knotwork_fab::{Level, WorksheetText};
use knotwork_platform::ExportOutcome;

use super::ctl::use_ctl;
use super::lifecycle::{Modal, use_doc};
use crate::core::doc_io::platform_error;
use crate::core::worksheet::{WorksheetLangs, WorksheetOptions, worksheet_design, worksheet_filename};
use crate::i18n::{t, tf};

fn level_label(l: Level) -> &'static str {
    match l {
        Level::L1 => "worksheet-level-1",
        Level::L2 => "worksheet-level-2",
        Level::L3 => "worksheet-level-3",
    }
}

/// A settings `fieldset` of the dialog.
const FIELDSET: &str = "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm";
/// A row of controls.
const ROW: &str = "flex flex-wrap items-center gap-2 my-1";
/// A checkbox or radio with its text, one per line.
const CHECK: &str = "label flex cursor-pointer gap-2 my-1";
/// A secondary note.
const NOTE: &str = "text-sm text-knot-muted";

/// Level, set and steps.
#[component]
fn LevelFieldset(opts: Signal<WorksheetOptions>) -> Element {
    let o = opts.read().clone();
    let max = o.level.max_steps();
    rsx! {
        fieldset { class: FIELDSET,
            legend { class: "fieldset-legend", {t("worksheet-level-label")} }
            label { class: CHECK,
                input {
                    id: "worksheet-set",
                    r#type: "checkbox",
                    class: "checkbox checkbox-sm",
                    checked: o.set,
                    onchange: move |e| {
                        let mut w = opts.write();
                        w.set = e.checked();
                        if w.set {
                            w.answer_key = true;
                        }
                    },
                }
                {t("worksheet-set")}
            }
            for l in Level::ALL {
                label { key: "{l:?}", class: CHECK,
                    input {
                        r#type: "radio",
                        class: "radio radio-sm",
                        name: "worksheet-level",
                        disabled: o.set,
                        checked: o.level == l,
                        onchange: move |_| {
                            let mut w = opts.write();
                            w.level = l;
                            w.steps = l.default_steps();
                        },
                    }
                    {t(level_label(l))}
                }
            }
            if !o.set {
                div { class: ROW,
                    label { class: "label", r#for: "worksheet-steps", {t("worksheet-steps")} }
                    input {
                        id: "worksheet-steps",
                        r#type: "number",
                        class: "input input-sm w-16",
                        min: "1",
                        max: "{max}",
                        value: "{o.steps.clamp(1, max)}",
                        onchange: move |e| {
                            if let Ok(v) = e.value().trim().parse::<u8>() {
                                opts.write().steps = v;
                            }
                        },
                    }
                }
            }
        }
    }
}

/// Paper, pitch, languages, answer key, Dyslexia preset.
#[component]
fn PageFieldset(opts: Signal<WorksheetOptions>) -> Element {
    let o = opts.read().clone();
    let pitch = crate::i18n::num(o.pitch_mm, 1);
    rsx! {
        fieldset { class: FIELDSET,
            legend { class: "fieldset-legend", {t("worksheet-paper")} }
            div { class: ROW,
                select {
                    class: "select select-sm w-auto",
                    aria_label: t("worksheet-paper"),
                    onchange: move |e| opts.write().letter = e.value() == "letter",
                    option { value: "a4", selected: !o.letter, {t("worksheet-paper-a4")} }
                    option { value: "letter", selected: o.letter, {t("worksheet-paper-letter")} }
                }
                label { class: "label", r#for: "worksheet-pitch", {t("worksheet-pitch")} }
                input {
                    id: "worksheet-pitch",
                    r#type: "text",
                    class: "input input-sm w-16",
                    inputmode: "decimal",
                    size: "4",
                    value: "{pitch}",
                    onchange: move |e| {
                        if let Ok(v) = e.value().trim().replace(',', ".").parse::<f64>() {
                            opts.write().pitch_mm = v;
                        }
                    },
                }
                span { class: NOTE, {t("unit-mm")} }
            }
            div { class: ROW,
                label { class: "label", r#for: "worksheet-langs", {t("worksheet-langs")} }
                select {
                    id: "worksheet-langs",
                    class: "select select-sm w-auto",
                    onchange: move |e| {
                        if let Some(l) = WorksheetLangs::all().into_iter().find(|l| l.key() == e.value()) {
                            opts.write().langs = l;
                        }
                    },
                    for l in WorksheetLangs::all() {
                        option { key: "{l.key()}", value: l.key(), selected: o.langs == l, "{l.label()}" }
                    }
                }
            }
            label { class: CHECK,
                input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: o.answer_key, onchange: move |e| opts.write().answer_key = e.checked() }
                {t("worksheet-answer-key-label")}
            }
            label { class: CHECK,
                input { id: "worksheet-dyslexia", r#type: "checkbox", class: "checkbox checkbox-sm", checked: o.dyslexia, onchange: move |e| opts.write().dyslexia = e.checked() }
                {t("worksheet-dyslexia")}
            }
        }
    }
}

/// The grid the sheet draws: the current Grid, or a plait of a chosen size.
#[component]
fn GridFieldset(opts: Signal<WorksheetOptions>, grid: Option<(u32, u32)>) -> Element {
    let o = opts.read().clone();
    rsx! {
        match grid {
            Some((c, r)) => rsx! { p { class: NOTE, {tf("worksheet-design", &[("cols", c.into()), ("rows", r.into())])} } },
            None => rsx! {
                p { class: NOTE, {t("worksheet-plait")} }
                div { class: ROW,
                    label { class: "label", r#for: "worksheet-cols", {t("worksheet-cols")} }
                    input { id: "worksheet-cols", r#type: "number", class: "input input-sm w-16", min: "1", max: "60", value: "{o.cols}",
                        onchange: move |e| if let Ok(v) = e.value().parse::<u32>() { opts.write().cols = v.max(1) } }
                    label { class: "label", r#for: "worksheet-rows", {t("worksheet-rows")} }
                    input { id: "worksheet-rows", r#type: "number", class: "input input-sm w-16", min: "1", max: "60", value: "{o.rows}",
                        onchange: move |e| if let Ok(v) = e.value().parse::<u32>() { opts.write().rows = v.max(1) } }
                }
            },
        }
    }
}

/// The message of a refused worksheet.
fn refusal(e: knotwork_fab::Error) -> String {
    let knotwork_fab::Error::Blocked(report) = e else { return e.to_string() };
    let Some(i) = report.issues.iter().find(|i| i.severity == knotwork_fab::Severity::Error) else {
        return t("worksheet-unsupported");
    };
    match (i.message_id.as_ref(), i.params.get("max_cols"), i.params.get("max_rows")) {
        ("worksheet-grid-too-large", Some(knotwork_fab::Param::Int(c)), Some(knotwork_fab::Param::Int(r))) => {
            tf("worksheet-grid-too-large", &[("max_cols", (*c).into()), ("max_rows", (*r).into())])
        }
        ("worksheet-pitch-range", ..) => t("worksheet-pitch-range"),
        _ => t("worksheet-unsupported"),
    }
}

/// The dialog.
#[component]
pub fn WorksheetDialog() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let prefs = super::prefs::use_prefs();
    let design = use_hook(|| ctl.session.peek().doc.design().clone());
    let grid = worksheet_design(&design).and_then(|d| d.as_grid()).map(|g| (g.cols, g.rows.floor()));
    let opts = use_signal(|| {
        let (c, r) = grid.unwrap_or((5, 7));
        WorksheetOptions::new(prefs.lang(), prefs.prefs.peek().dyslexia, c, r)
    });
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut busy = use_signal(|| false);
    let close = move |_| {
        navigator().push(super::Route::Editor {});
    };
    let o = opts.read().clone();
    let pages = o.specs().len() * if o.answer_key { 2 } else { 1 };
    let build = {
        let design = design.clone();
        move || {
            let o = opts.peek().clone();
            let texts = o.langs.texts();
            let dyn_texts: Vec<&dyn WorksheetText> = texts.iter().map(|t| t as &dyn WorksheetText).collect();
            let name = worksheet_filename(o.cols, o.rows, o.set);
            knotwork_fab::worksheet_set(&o.specs(), worksheet_design(&design), &dyn_texts)
                .map(|a| (a, name))
                .map_err(refusal)
        }
    };
    let b2 = build.clone();
    let download = move |_| match build() {
        Ok((a, name)) => {
            error.set(None);
            busy.set(true);
            let p = doc.platform();
            doc.bg(async move {
                match p.store.export(&name, a.mime, &a.bytes).await {
                    Ok(ExportOutcome::Cancelled) => {}
                    Ok(_) => doc.toast(t("worksheet-saved"), false),
                    Err(e) => {
                        if let Some(m) = platform_error(&e) {
                            doc.toast(m, true);
                        }
                    }
                }
                busy.set(false);
            });
        }
        Err(m) => error.set(Some(m)),
    };
    let print = move |_| match b2() {
        Ok((a, _)) => {
            error.set(None);
            let p = doc.platform();
            let title = t("worksheet-dialog-title");
            doc.bg(async move {
                match p.printer.print_pdf(&a.bytes, &title).await {
                    Ok(_) => {}
                    Err(e) => {
                        if let Some(m) = platform_error(&e) {
                            doc.toast(m, true);
                        }
                    }
                }
            });
        }
        Err(m) => error.set(Some(m)),
    };
    rsx! {
        Modal { title: t("worksheet-dialog-title"), onclose: close,
            footer: rsx! {
                div { class: "modal-action flex flex-wrap items-center gap-2",
                    button { r#type: "button", id: "worksheet-print", class: "btn btn-sm me-auto", disabled: busy(), onclick: print, {t("worksheet-print")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(()), {t("ui-close")} }
                    button { r#type: "button", id: "worksheet-download", class: "btn btn-sm btn-primary", disabled: busy(), onclick: download, {t("worksheet-download")} }
                }
            },
            div {
                GridFieldset { opts, grid }
                LevelFieldset { opts }
                PageFieldset { opts }
                p { class: NOTE, {crate::t!("worksheet-pages", n = pages)} " · " {t("worksheet-true-size")} }
                if let Some(e) = error() { p { class: "text-sm text-error", role: "alert", "{e}" } }
            }
        }
    }
}
