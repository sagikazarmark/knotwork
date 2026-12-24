//! The Validity explanation: the badge, its reason Facts,
//! a chip per violating Crossing or open Strand (activating a chip selects
//! it on the canvas and shows the Explain facts for it), the fixes — Remove
//! Flip (per Crossing or all), Move Termination by one Pass, Make weave
//! Plain — and the "why not Global flip?" disclosure.

use dioxus::prelude::*;

use super::ctl::use_ctl;
use crate::core::sandbox::validity_report;
use crate::core::state::{Action, Fix, Locate};
use crate::i18n::{t, tf};

fn has_masks(design: &knotwork_core::Design) -> bool {
    crate::core::ops::source_masks(design).is_some_and(|m| !m.is_empty())
}

pub(super) fn empty_message(design: &knotwork_core::Design) -> String {
    t(if has_masks(design) { "studio-masked" } else { "canvas-empty" })
}

/// The Validity panel (side tab and Explain popover).
#[component]
pub fn ValidityPanel(#[props(default = true)] active: bool, dimensions: Option<Element>) -> Element {
    let ctl = use_ctl();
    // Keep the last DOM (including the native disclosure) while its inspector
    // is inactive, without rebuilding the expensive report on every edit.
    let retained = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(rsx! {})));
    let s = ctl.session.read();
    if s.editor.edu.counts_hidden {
        *retained.borrow_mut() = rsx! {};
        return rsx! {};
    }
    if !active {
        return retained.borrow().clone();
    }
    let d = ctl.derived.read();
    let current = d.knot_for == s.doc.design_rev;
    let empty = current && d.no_weave();
    let Some(knot) = d.knot.clone().filter(|_| current && !empty) else {
        let message = if empty { empty_message(s.doc.design()) } else { t("canvas-updating") };
        let undo = empty && s.history.can_undo();
        let masked = empty && has_masks(s.doc.design());
        drop(d);
        drop(s);
        let contents = rsx! {
            section { aria_labelledby: "validity-heading",
                h3 { id: "validity-heading", tabindex: "-1", class: "text-sm font-semibold my-2", {t("validity-heading")} }
                p { class: "text-sm text-knot-muted", "{message}" }
                div { class: "studio-form-actions",
                    if undo {
                        button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::Undo), {t("ui-undo")} }
                    }
                    if masked {
                        button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::ClearMasks), {t("ui-clear-masks")} }
                    }
                }
            }
        };
        *retained.borrow_mut() = contents.clone();
        return contents;
    };
    let report = validity_report(s.doc.design(), &knot);
    let counts = knot.counts();
    let last = s.editor.last_break.map(|(pivot, brk, before)| {
        let (row, col) = crate::core::cursor::pivot_row_col(pivot);
        let at = crate::t!("status-pivot-break", row = row, col = col, brk = t(crate::core::explain::break_id(brk)));
        format!("{} · {at} · {before} → {}", t("last-break"), crate::t!("status-strands", n = counts.strands))
    });
    let located = s.editor.located;
    drop(d);
    drop(s);
    let (class, icon) = match report.key {
        "alternating" => ("badge badge-sm badge-outline badge-success font-semibold", "✓"),
        "open" => ("badge badge-sm badge-outline badge-info font-semibold", "○"),
        _ => ("badge badge-sm badge-outline badge-warning font-semibold", "⚠"),
    };
    let chip_class = |on: bool| if on { "btn btn-xs btn-primary btn-active" } else { "btn btn-xs" };
    let label = t(report.label_id);
    let contents = rsx! {
        section { class: "text-sm", aria_labelledby: "validity-heading", "data-validity": report.key,
            h3 { id: "validity-heading", tabindex: "-1", class: "text-sm font-semibold my-2", {t("validity-heading")} }
            p { class: "my-2",
                span { class: "{class} text-sm", "data-testid": "badge", role: "img", aria_label: tf("validity-aria-label", &[("validity", label.clone().into())]), "{icon} {label}" }
            }
            ul { class: "list-disc ps-4 mb-2",
                for (i, l) in report.reasons.iter().enumerate() {
                    li { key: "{i}", class: "mb-1 leading-snug", "data-fact": l.id, "{l.text}" }
                }
            }
            p { class: "text-balance tabular-nums",
                {crate::t!("status-strands", n = counts.strands).replace(' ', "\u{a0}")}
                " · "
                {crate::t!("status-crossings-regions", c = counts.crossings, r = counts.regions).replace(' ', "\u{a0}").replace("\u{a0}·\u{a0}", " · ")}
            }
            if let Some(last) = last { p { class: "mt-1 font-semibold", "{last}" } }
            {dimensions}
            if !report.crossings.is_empty() {
                h4 { class: "text-sm font-semibold text-knot-muted mt-2 mb-1", {t("validity-crossings")} }
                ul { class: "list-none m-0 p-0 flex flex-col gap-1", role: "list",
                    for c in report.crossings.iter().copied() {
                        li { key: "c{c.crossing}", class: "flex flex-wrap items-center gap-1",
                            button {
                                r#type: "button", class: chip_class(located == Some(Locate::Crossing(c.crossing))), "data-testid": "chip",
                                "data-crossing": "{c.crossing}",
                                aria_pressed: located == Some(Locate::Crossing(c.crossing)),
                                onclick: move |_| ctl.act(Action::Locate(Some(Locate::Crossing(c.crossing)))),
                                {tf("validity-chip-crossing", &[("n", (c.crossing + 1).into())])}
                            }
                            if c.flipped {
                                button {
                                    r#type: "button", class: "btn btn-xs btn-outline btn-primary", "data-testid": "fix",
                                    onclick: move |_| ctl.act(Action::Fix(Fix::RemoveFlip(c.crossing))),
                                    {t("fix-remove-flip")}
                                }
                            }
                        }
                    }
                }
            }
            if !report.strands.is_empty() {
                details { key: "strands-{report.strands.len()}", open: report.strands.len() <= 4,
                    summary { class: "cursor-pointer text-sm font-semibold mt-2 mb-1", {t("validity-strands")} " ({report.strands.len()})" }
                    ul { class: "list-none m-0 p-0 flex flex-wrap gap-1", role: "list",
                        for c in report.strands.iter().copied() {
                            li { key: "s{c.strand}", class: "flex flex-wrap items-center gap-1",
                                button {
                                    r#type: "button", class: chip_class(located == Some(Locate::Strand(c.strand))), "data-testid": "chip",
                                    "data-strand": "{c.strand}",
                                    aria_pressed: located == Some(Locate::Strand(c.strand)),
                                    onclick: move |_| ctl.act(Action::Locate(Some(Locate::Strand(c.strand)))),
                                    {tf("validity-chip-strand", &[("n", (c.strand + 1).into())])}
                                    if let Some(p) = c.odd { " · " {tf("validity-chip-odd", &[("passes", p.into())])} }
                                }
                                if c.movable {
                                    button {
                                        r#type: "button", class: "btn btn-xs btn-outline btn-primary", "data-testid": "fix",
                                        onclick: move |_| ctl.act(Action::Fix(Fix::MoveTermination(c.strand))),
                                        {t("fix-move-termination")}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if report.flipped > 0 || report.can_make_plain {
                div { class: "flex flex-wrap items-center gap-2 my-2", role: "group", aria_label: t("validity-fixes"),
                    if report.flipped > 0 {
                        button {
                            r#type: "button", class: "btn btn-xs btn-outline btn-primary", "data-testid": "fix",
                            onclick: move |_| ctl.act(Action::Fix(Fix::RemoveAllFlips)),
                            {tf("fix-remove-all-flips", &[("n", report.flipped.into())])}
                        }
                    }
                    if report.can_make_plain {
                        button {
                            r#type: "button", class: "btn btn-xs btn-outline btn-primary", "data-testid": "fix",
                            onclick: move |_| ctl.act(Action::Fix(Fix::MakePlain)),
                            {t("fix-make-plain")}
                        }
                    }
                }
            }
            if report.key != "alternating" {
                details { class: "mt-2", "data-testid": "why-not",
                    summary { class: "cursor-pointer link link-primary", {t("validity-why-not-global-flip.summary")} }
                    p { class: "my-1", {t("validity-why-not-global-flip")} }
                }
            }
        }
    };
    *retained.borrow_mut() = contents.clone();
    contents
}
