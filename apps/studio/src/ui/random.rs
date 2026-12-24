//! The Random dialog: fields mapping onto
//! `RandomSpec`, the seed shown in full (copyable, re-enterable, Shuffle), and
//! Generate, which replaces the Design as one undo entry labelled with the
//! seed. The same seed and app version reproduce the same Design.

use dioxus::prelude::*;
use knotwork_core::{Cell, Filters};

use super::ctl::{Ctl, now_ms, use_ctl};
use super::lifecycle::{Dialog, Modal, copy_text, use_doc};
use crate::core::cursor::clamp_cursor;
use crate::core::ops::Op;
use crate::core::random_dialog::{MAX_SIDE, RandomForm, RandomSymmetry, generate, parse_seed};
use crate::i18n::{t, tf};

/// Commits a generated Design as one `ReplaceDesign` entry (Undo restores the previous Design).
fn commit(ctl: Ctl, form: &RandomForm, design: knotwork_core::Design, strands: usize) -> bool {
    let mut session = ctl.session;
    let ok = {
        let mut guard = session.write();
        let s = &mut *guard;
        let before = s.doc.design().clone();
        let op = Op::ReplaceDesign { before: Box::new(before), after: Box::new(design) };
        match s.history.dispatch(&mut s.doc, op, form.label(), None, now_ms()) {
            Ok(changed) => {
                s.editor.selection = Default::default();
                s.editor.what_if = None;
                s.editor.sym_ghost.clear();
                s.editor.hover_strand = None;
                s.editor.fitted = false;
                s.editor.navigated = false;
                if let Some(g) = s.doc.grid().cloned() {
                    s.editor.cursor = clamp_cursor(s.editor.cursor, &g);
                }
                let n = s.ui.announcement.0 + 1;
                s.ui.announcement = (
                    n,
                    tf(
                        "a11y-random",
                        &[
                            ("label", form.label().render().into()),
                            ("strands", crate::t!("status-strands", n = strands).into()),
                        ],
                    ),
                );
                changed
            }
            Err(e) => {
                s.ui.notice = Some(e.to_string());
                false
            }
        }
    };
    ctl.sync();
    ctl.fit_if_needed();
    ok
}

/// The Random dialog.
#[component]
pub fn RandomDialog() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let mut fields = use_signal(|| {
        let s = ctl.session.peek();
        RandomForm::new(s.doc.grid(), &s.editor.symmetry, doc.entropy())
    });
    let mut seed_text = use_signal(|| fields.peek().seed.to_string());
    let mut result: Signal<Option<Result<String, String>>> = use_signal(|| None);
    let close = move || {
        let mut ui = doc.ui;
        if ui.peek().dialog == Some(Dialog::Random) {
            ui.write().dialog = None;
        }
    };
    let mut run = move || {
        let Some(seed) = parse_seed(&seed_text.peek()) else {
            result.set(Some(Err(t("random-seed-invalid"))));
            return;
        };
        fields.write().seed = seed;
        let f = fields.peek().clone();
        let masks: std::collections::BTreeSet<Cell> =
            ctl.session.peek().doc.grid().map(|g| g.masks.clone()).unwrap_or_default();
        match generate(&f, &masks) {
            Ok(g) => {
                let mut text = tf(
                    "random-result",
                    &[
                        ("label", f.label().render().into()),
                        ("strands", crate::t!("status-strands", n = g.strands).into()),
                    ],
                );
                if g.single_failed {
                    text.push(' ');
                    text.push_str(&t("random-single-failed"));
                }
                commit(ctl, &f, g.design, g.strands);
                result.set(Some(Ok(text)));
            }
            Err(e) => result.set(Some(Err(e))),
        }
    };
    let mut shuffle = move || {
        let seed = doc.entropy();
        seed_text.set(seed.to_string());
        fields.write().seed = seed;
    };
    let f = fields();
    let square = f.cols == f.rows;
    let has_masks = ctl.session.read().doc.grid().is_some_and(|g| !g.masks.is_empty());
    let num = |v: String, lo: u32, hi: u32| v.trim().parse::<u32>().ok().map(|n| n.clamp(lo, hi));
    let filter_box = move |id: &'static str, get: fn(&Filters) -> bool, set: fn(&mut Filters, bool)| {
        let on = get(&fields.read().filters);
        rsx! {
            label { key: "{id}", class: "label cursor-pointer gap-2",
                input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: on, onchange: move |e| set(&mut fields.write().filters, e.checked()) }
                {t(id)}
            }
        }
    };
    const ROW: &str = "flex flex-wrap items-center gap-2 my-2";
    rsx! {
        Modal { title: t("random-title"), onclose: move |_| close(),
            footer: rsx! {
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("ui-close")} }
                    button { r#type: "submit", form: "random-form", class: "btn btn-sm btn-primary", autofocus: true, {t("random-generate")} }
                }
            },
            form {
                id: "random-form",
                class: "text-sm",
                onsubmit: move |e| { e.prevent_default(); run(); },
                div { class: ROW,
                    label { class: "label", r#for: "rnd-cols", {t("ui-cols")} }
                    input {
                        id: "rnd-cols", class: "input input-sm w-16", r#type: "number", min: "1", max: "{MAX_SIDE}", value: "{f.cols}",
                        onchange: move |e| if let Some(n) = num(e.value(), 1, MAX_SIDE) { fields.write().cols = n },
                    }
                    label { class: "label", r#for: "rnd-rows", {t("ui-rows")} }
                    input {
                        id: "rnd-rows", class: "input input-sm w-16", r#type: "number", min: "1", max: "{MAX_SIDE}", value: "{f.rows}",
                        onchange: move |e| if let Some(n) = num(e.value(), 1, MAX_SIDE) { fields.write().rows = n },
                    }
                }
                div { class: ROW,
                    label { class: "label", r#for: "rnd-density", {t("random-density")} }
                    input {
                        id: "rnd-density", class: "range range-sm range-primary w-40", r#type: "range", min: "0", max: "100", step: "5", value: "{f.density_pct}",
                        oninput: move |e| if let Some(n) = num(e.value(), 0, 100) { fields.write().density_pct = n },
                    }
                    span { "{f.density_pct} %" }
                }
                div { class: ROW,
                    label { class: "label", r#for: "rnd-wmin", {t("random-wall")} }
                    input {
                        id: "rnd-wmin", class: "input input-sm w-16", r#type: "number", min: "1", max: "3", value: "{f.wall_min}",
                        aria_label: t("random-wall-min"),
                        onchange: move |e| if let Some(n) = num(e.value(), 1, 3) { fields.write().wall_min = n as u8 },
                    }
                    "–"
                    input {
                        class: "input input-sm w-16", r#type: "number", min: "1", max: "3", value: "{f.wall_max}",
                        aria_label: t("random-wall-max"),
                        onchange: move |e| if let Some(n) = num(e.value(), 1, 3) { fields.write().wall_max = n as u8 },
                    }
                }
                div { class: ROW,
                    label { class: "label", r#for: "rnd-sym", {t("ui-symmetry")} }
                    select {
                        id: "rnd-sym",
                        class: "select select-sm w-auto",
                        onchange: move |e| fields.write().symmetry = RandomSymmetry::from_key(&e.value()),
                        for s in RandomSymmetry::ALL {
                            option {
                                value: s.key(),
                                selected: s == f.symmetry,
                                disabled: s == RandomSymmetry::Rot4 && !square,
                                {t(s.label_id())}
                            }
                        }
                    }
                }
                details { class: "collapse collapse-arrow border border-knot-border rounded-box my-2",
                    summary { class: "collapse-title min-h-0 py-2 px-3 font-semibold", {t("random-filters")} }
                    div { class: "collapse-content flex flex-wrap items-center gap-3",
                        {filter_box("random-filter-tails", |f| f.tails, |f, v| f.tails = v)}
                        {filter_box("random-filter-donuts", |f| f.donuts, |f, v| f.donuts = v)}
                        {filter_box("random-filter-twists", |f| f.twists, |f, v| f.twists = v)}
                        {filter_box("random-filter-sinks", |f| f.sinks, |f, v| f.sinks = v)}
                        {filter_box("random-filter-ladders", |f| f.ladders, |f, v| f.ladders = v)}
                    }
                }
                div { class: "flex flex-wrap items-center gap-3 my-2",
                    label { class: "label cursor-pointer gap-2",
                        input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: f.single_strand, onchange: move |e| fields.write().single_strand = e.checked() }
                        {t("random-single")}
                    }
                    label { class: "label cursor-pointer gap-2", title: if has_masks { String::new() } else { t("random-masks-none") },
                        input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: f.use_masks, disabled: !has_masks, onchange: move |e| fields.write().use_masks = e.checked() }
                        {t("random-masks")}
                    }
                    label { class: "label cursor-pointer gap-2",
                        input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: f.border_open, onchange: move |e| fields.write().border_open = e.checked() }
                        {t("random-border-open")}
                    }
                }
                div { class: ROW,
                    label { class: "label", r#for: "rnd-seed", {t("random-seed")} }
                    input {
                        id: "rnd-seed", class: "input input-sm w-56 font-mono", r#type: "text", inputmode: "numeric", value: "{seed_text}",
                        oninput: move |e| seed_text.set(e.value()),
                    }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| copy_text(doc, seed_text.peek().trim().to_owned(), "random-seed-copied"), {t("random-copy-seed")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| shuffle(), {t("random-shuffle")} }
                }
                p { class: "text-sm text-knot-muted", {t("random-determinism")} }
                if let Some(r) = result() {
                    match r {
                        Ok(text) => rsx! { p { class: "text-sm text-success", role: "status", "{text}" } },
                        Err(e) => rsx! { p { class: "text-sm text-error", role: "alert", "{e}" } },
                    }
                }
            }
        }
    }
}
