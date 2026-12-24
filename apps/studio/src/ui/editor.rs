//! Shared editor inspector contents.

use dioxus::prelude::*;
use knotwork_core::SymmetryOp;

use super::ctl::use_ctl;
use crate::components::toggle::ToggleColor;
use crate::core::explain_text::{Focus, analysis_lines};
use crate::core::free::FreeHit;
use crate::core::free_tool::Hit;
use crate::core::sandbox::SandboxHit;
use crate::core::state::{Action, Hover, Locate};
use crate::i18n::t;

pub use super::studio::EditorShell;

/// daisyUI takes the active state from aria-pressed; editor modes also use primary.
pub(crate) fn mode_color(on: bool) -> ToggleColor {
    if on { ToggleColor::Primary } else { ToggleColor::Default }
}

/// The undo log: click an entry to jump there.
#[component]
pub fn HistoryPanel() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let idx = s.history.index();
    let labels: Vec<String> =
        s.history
            .entries()
            .iter()
            .map(|e| {
                if s.editor.edu.counts_hidden && e.label.id == "history-join" { t("ui-join") } else { e.label.render() }
            })
            .collect();
    drop(s);
    // `history` / `current` are the high-contrast stylesheet's hooks.
    rsx! {
        div {
            ol {
                class: "history menu w-full p-0 [--menu-active-bg:var(--knot-accent-bg)] [--menu-active-fg:var(--color-primary)]",
                "data-testid": "history", aria_label: t("panel-history"),
                li { class: if idx == 0 { "current" },
                    button {
                        r#type: "button", class: if idx == 0 { "menu-active font-semibold" },
                        aria_current: if idx == 0 { "step" },
                        onclick: move |_| ctl.act(Action::Jump(0)),
                        {t("history-start")}
                    }
                }
                for (i, label) in labels.into_iter().enumerate() {
                    li { key: "{i}", class: if i + 1 == idx { "current" } else if i + 1 > idx { "undone" },
                        button {
                            r#type: "button",
                            class: if i + 1 == idx { "menu-active font-semibold" } else if i + 1 > idx { "line-through text-knot-muted" },
                            aria_current: if i + 1 == idx { "step" },
                            onclick: move |_| ctl.act(Action::Jump(i + 1)),
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}

/// Explain facts for the Design and hovered/located elements. Keep the maths
/// choice mounted while inactive, but avoid computing the Fact catalogue.
#[component]
pub fn ExplainList(#[props(default = true)] active: bool) -> Element {
    let ctl = use_ctl();
    let mut maths = use_signal(|| false);
    if !active {
        return rsx! {};
    }
    let s = ctl.session.read();
    let d = ctl.derived.read();
    if s.editor.edu.counts_hidden {
        return rsx! { p { class: "text-sm text-knot-muted", {t("edu-counts-after-reveal")} } };
    }
    let Some(knot) = d.knot.clone().filter(|_| d.knot_for == s.doc.design_rev && !d.no_weave()) else {
        return rsx! {};
    };
    let sym: Vec<SymmetryOp> = s.editor.symmetry.iter().copied().collect();
    let pivot = match s.editor.hover {
        Hover::Pivot(p) => Some(p),
        _ if s.editor.cursor_visible && s.doc.grid().is_some() => Some(s.editor.cursor.pivot),
        _ => s.editor.last_break.map(|(p, _, _)| p),
    };
    let edge_crossing = |e: knotwork_core::FreeEdgeId| {
        crate::core::explain_text::crossing_of_edge(&knot, knotwork_core::EdgeRef::Free(e)).map(|c| c.0)
    };
    let crossing = match (s.editor.located, s.editor.hit_hover, s.editor.free_focus) {
        (Some(Locate::Crossing(c)), _, _) => Some(c),
        (_, Some(Hit::Sandbox(SandboxHit::Crossing(i))), _) => {
            s.editor.sandbox_hits.as_ref().and_then(|h| h.crossings.get(i)).map(|c| c.crossing)
        }
        (_, Some(Hit::Free(FreeHit::Edge(e))), _) | (_, _, Some(FreeHit::Edge(e))) => edge_crossing(e),
        _ => None,
    };
    let strand = s.editor.hover_strand.or_else(|| match s.editor.located {
        Some(Locate::Strand(n)) => Some(n),
        _ => None,
    });
    let focus = Focus { pivot, strand, crossing, placed: pivot.is_some_and(|p| s.history.placed_this_session(p)) };
    let lines = analysis_lines(s.doc.design(), &knot, &sym, focus, maths());
    let corpus = s.doc.document.meta.ext.get("corpus_id").and_then(|v| v.as_str()).map(str::to_owned);
    drop(s);
    drop(d);
    rsx! {
        h3 { class: "text-sm font-semibold mt-3", {t("panel-explain")} }
        if let Some(id) = corpus { super::corpus::CorpusCard { id, open: false } }
        label { class: "label cursor-pointer gap-2 text-sm my-1",
            input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: maths(), onchange: move |e| maths.set(e.checked()) }
            {t("explain-show-maths")}
        }
        ul { class: "list-disc ps-4 m-0 text-sm text-pretty",
            for (i, l) in lines.into_iter().enumerate() {
                li { key: "{i}-{l.id}", class: "mb-1 leading-snug", "data-fact": l.id,
                    "{l.text}"
                    if let Some(detail) = l.detail { br {} span { class: "text-knot-muted", "{detail}" } }
                }
            }
        }
    }
}
