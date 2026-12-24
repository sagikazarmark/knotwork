//! Complete Design inspector body. Studio owns the landmark, navigation and
//! Document-load key; native disclosures retain their mounted controls.

use dioxus::prelude::*;
use knotwork_core::{Anchor, Border, Side, SymmetryOp};

use super::ctl::use_ctl;
use crate::components::button::{Button, ButtonColor, ButtonSize};
use crate::components::toggle::{Toggle, ToggleSize};
use crate::core::derive::Stage;
use crate::core::new_source::SizeRule;
use crate::core::state::Action;
use crate::i18n::{t, tf};

/// Mount once per Document load, retaining this body across category switches.
/// Source-specific children keep hook ordering stable when the Source changes.
#[component]
pub fn DesignContents() -> Element {
    let ctl = use_ctl();
    let source = use_memo(move || {
        let s = ctl.session.read();
        (
            s.doc.grid().is_some(),
            crate::core::sites::uses_sites(s.doc.design()),
            crate::core::borders::is_border(s.doc.design()),
        )
    });
    let (grid, sites, border) = source();
    rsx! {
        div { class: "flex flex-col gap-2 min-w-0 text-sm",
            if grid {
                GridContents {}
            } else if sites {
                SiteContents { border }
            } else {
                FreeContents {}
            }
        }
    }
}

#[component]
fn SiteContents(border: bool) -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let prefs = s.editor.prefs;
    let no_what_if = s.editor.edu.no_what_if();
    drop(s);
    rsx! {
        if border {
            super::border::BorderPanel {}
        } else {
            // SourcePanel owns its complete Source-specific Symmetry controls.
            div { id: "studio-symmetry-section", super::sources::SourcePanel {} }
        }
        super::layers::EditFieldset {}
        div { class: "flex flex-wrap items-center gap-2 my-1 text-sm",
            if !border && !no_what_if {
                label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.what_if, onchange: move |_| ctl.act(Action::ToggleWhatIf) } {t("ui-what-if")} }
            }
            label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.grid_overlay, onchange: move |_| ctl.act(Action::ToggleGridOverlay) } {t("source-show-pivots")} }
            label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.rulers, onchange: move |_| ctl.act(Action::ToggleRulers) } {t("ui-rulers")} }
        }
        Utilities { capsules: false }
    }
}

#[component]
fn FreeContents() -> Element {
    let ctl = use_ctl();
    let prefs = ctl.session.read().editor.prefs;
    rsx! {
        super::free::FreePanel {}
        div { class: "flex flex-wrap items-center gap-2 my-1 text-sm",
            label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.grid_overlay, onchange: move |_| ctl.act(Action::ToggleGridOverlay) } {t("free-show-graph")} }
            label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.rulers, onchange: move |_| ctl.act(Action::ToggleRulers) } {t("ui-rulers")} }
        }
        Utilities { capsules: false }
    }
}

/// Shared utilities stay mounted even when their disclosures are closed.
#[component]
fn Utilities(capsules: bool) -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let placing = s.editor.placing.is_some();
    let sandbox = s.editor.sandbox;
    drop(s);
    rsx! {
        if capsules {
            details { id: "studio-capsules-section", open: placing,
                summary { class: "cursor-pointer font-semibold py-2", {t("capsule-title")} }
                super::capsule::CapsulePanel {}
            }
        }
        details { id: "studio-sandbox-section", open: sandbox,
            summary { class: "cursor-pointer font-semibold py-2", {t("sandbox")} }
            super::free::SandboxFieldset {}
        }
        details { id: "studio-guides-section",
            summary { class: "cursor-pointer font-semibold py-2", {t("guides-title")} }
            super::guides::GuidesPanel {}
        }
        details { id: "studio-layers-section",
            summary { class: "cursor-pointer font-semibold py-2", {t("layers-title")} }
            super::layers::LayersPanel {}
        }
    }
}

#[component]
fn GridContents() -> Element {
    rsx! {
        GridSizeContents {}
        GridEditContents {}
    }
}

#[derive(Clone, Default)]
pub(super) struct ResizeDraft {
    cols: Option<String>,
    rows: Option<String>,
}

struct ResizeReview {
    cols: String,
    rows: String,
    current: (u32, u32),
    errors: [Option<String>; 2],
    proposed: Option<(u32, u32)>,
}

impl ResizeReview {
    fn new(ctl: super::ctl::Ctl) -> Option<Self> {
        let s = ctl.session.read();
        let g = s.doc.grid()?;
        let current = (g.cols, g.cell_rows());
        let draft = ctl.resize.read();
        let cols = draft.cols.clone().unwrap_or_else(|| current.0.to_string());
        let rows = draft.rows.clone().unwrap_or_else(|| current.1.to_string());
        let rule = SizeRule::whole(1, 200);
        let c = rule.parse(&cols, "ui-cols");
        let r = rule.parse(&rows, "ui-rows");
        // Existing Documents may exceed the interactive sizing limits. A
        // pristine form must never block output of an imported Design.
        let proposed = if draft.cols.is_none() && draft.rows.is_none() {
            Some(current)
        } else {
            c.as_ref().ok().zip(r.as_ref().ok()).map(|(c, r)| (c.ceil(), r.ceil()))
        };
        let errors = [c.err().map(|e| e.render()), r.err().map(|e| e.render())];
        Some(Self { cols, rows, current, errors, proposed })
    }

    fn pending(&self) -> bool {
        self.proposed != Some(self.current)
    }

    fn summary(&self) -> String {
        tf(
            "resize-pending",
            &[
                ("current", format!("{} × {}", self.current.0, self.current.1).into()),
                ("draft", format!("{} × {}", self.cols, self.rows).into()),
            ],
        )
    }
}

#[component]
pub(super) fn PendingSize() -> Element {
    let ctl = use_ctl();
    let loc = super::style_panel::use_num_locale();
    let Some(review) = ResizeReview::new(ctl).filter(ResizeReview::pending) else { return rsx! {} };
    let pitch = crate::core::wizards::cell_mm(&ctl.session.read().doc.document);
    rsx! {
        div { class: "resize-pending break-words",
            p { {review.summary()} }
            if let (Some((cols, rows)), Some(cell)) = (review.proposed, pitch) {
                p { {super::export::dimensions((f64::from(cols)*cell, f64::from(rows)*cell), loc)} }
            }
            Button { r#type: "button", size: ButtonSize::Sm, class: "btn-outline", "data-inspector-open": "design-panel",
                onclick: move |_| {
                    ctl.act(Action::OpenInspector(crate::core::state::InspectorCategory::Design));
                    super::studio::reveal_control("cols");
                },
                {t("job-review")} " · " {t("ui-grid")}
            }
        }
    }
}

fn apply_resize(mut ctl: super::ctl::Ctl) {
    if let Some(review) = ResizeReview::new(ctl)
        && let Some((c, r)) = review.proposed
    {
        if review.pending() {
            ctl.act(Action::Resize(c, r));
        }
        if ctl.session.peek().doc.grid().is_some_and(|g| (g.cols, g.cell_rows()) == (c, r)) {
            ctl.resize.set(ResizeDraft::default());
        }
    }
}

/// Guard the output route itself so menu, shortcut and browser history agree.
#[component]
pub(super) fn ResolveResize(children: Element, onclose: EventHandler<()>) -> Element {
    let mut ctl = use_ctl();
    let Some(review) = ResizeReview::new(ctl).filter(ResizeReview::pending) else { return children };
    let anchor = ctl.session.read().editor.resize_anchor;
    rsx! {
        super::lifecycle::Modal { title: t("resize-review"), onclose,
            p { class: "break-words", {review.summary()} }
            p { {t("ui-anchor")} ": " {t(anchor_msg(anchor))} }
            for error in review.errors.into_iter().flatten() {
                p { class: "text-error", "{error}" }
            }
            div { class: "flex flex-wrap gap-2 mt-4",
                Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| onclose.call(()), {t("export-cancel")} }
                Button { r#type: "button", size: ButtonSize::Sm, class: "btn-outline", onclick: move |_| ctl.resize.set(ResizeDraft::default()), {t("resize-discard")} }
                Button { r#type: "button", size: ButtonSize::Sm, color: ButtonColor::Primary, disabled: review.proposed.is_none(), onclick: move |_| apply_resize(ctl), {t("resize-apply")} }
            }
        }
    }
}

#[component]
fn GridSizeContents() -> Element {
    let mut ctl = use_ctl();
    use_effect(move || {
        let _draft = ctl.resize.read();
        let _ = document::eval(
            r#"
          requestAnimationFrame(() => {
            const field = document.activeElement;
            if (!field?.matches('#cols[aria-invalid=true], #rows[aria-invalid=true]')) return;
            const panel = field.closest('.studio-inspector-body');
            const error = document.getElementById(`resize-${field.id}-error`);
            if (!panel || !error) return;
            const view = panel.getBoundingClientRect();
            const dy = error.getBoundingClientRect().bottom - view.bottom + 5;
            if (dy > 0) panel.scrollTop += Math.min(dy, field.getBoundingClientRect().top - view.top - 5);
          });
          return true;
        "#,
        );
    });
    // Isolated SSR controls have no shell; interactive Fit is shell-owned.
    let fit = try_use_context::<super::wizards::FitCtl>();
    let s = ctl.session.read();
    let Some(g) = s.doc.grid().cloned() else { return rsx! {} };
    let anchor = s.editor.resize_anchor;
    drop(s);
    let Some(review) = ResizeReview::new(ctl) else { return rsx! {} };
    let summary = review.pending().then(|| review.summary());
    // On blur, clear a retyped original value so it can't become a latent
    // draft after Undo or Fit. Keep partial input such as "2." while typing.
    let unchanged = !review.pending();
    let finish_field = move |_| {
        if unchanged {
            ctl.resize.set(ResizeDraft::default());
        }
    };
    let ResizeReview { cols: cols_val, rows: rows_val, errors: [cols_error, rows_error], .. } = review;
    // Tabbing to Anchor must not resize the Grid under the old anchor.
    // Only an explicit commit changes the Document, in one Undo step.
    let commit_resize = move || apply_resize(ctl);
    let size_key = move |e: KeyboardEvent| {
        if e.key() == Key::Escape && !unchanged {
            e.stop_propagation();
            e.prevent_default();
            ctl.resize.set(ResizeDraft::default());
            return;
        }
        // Keep native text editing (including Undo), but let output shortcuts
        // reach the same pending-resize guard as the menu.
        if (e.modifiers().ctrl() || e.modifiers().meta())
            && matches!(super::canvas::key_name(&e.key()), Some(crate::core::state::KeyName::Char('e' | 'p')))
        {
            return;
        }
        e.stop_propagation();
        if e.key() == Key::Enter {
            commit_resize();
        }
    };
    let big = g.cols > 60 || g.cell_rows() > 60;
    let open = g.border.open_sides();
    let closed = g.border == Border::Closed;
    rsx! {
        details { id: "studio-source-section", class: "studio-form-section", open: true,
            summary { class: "cursor-pointer font-semibold py-2", {t("ui-grid")} }
            div { class: "studio-field-grid",
                label { class: "label", r#for: "cols", {t("ui-cols")} }
                input {
                    id: "cols", class: "input input-sm w-20", class: if cols_error.is_some() { "input-error" }, r#type: "text", inputmode: "numeric", value: "{cols_val}",
                    aria_invalid: if cols_error.is_some() { "true" } else { "false" }, aria_describedby: "resize-hint resize-cols-error",
                    oninput: move |e| ctl.resize.write().cols = Some(e.value()),
                    onblur: finish_field,
                    onkeydown: size_key,
                }
                p { id: "resize-cols-error", class: "studio-size-error text-sm text-error", aria_live: "polite", {cols_error.clone().unwrap_or_default()} }
                label { class: "label", r#for: "rows", {t("ui-rows")} }
                input {
                    id: "rows", class: "input input-sm w-20", class: if rows_error.is_some() { "input-error" }, r#type: "text", inputmode: "numeric", value: "{rows_val}",
                    aria_invalid: if rows_error.is_some() { "true" } else { "false" }, aria_describedby: "resize-hint resize-rows-error",
                    oninput: move |e| ctl.resize.write().rows = Some(e.value()),
                    onblur: finish_field,
                    onkeydown: size_key,
                }
                p { id: "resize-rows-error", class: "studio-size-error text-sm text-error", aria_live: "polite", {rows_error.clone().unwrap_or_default()} }
                label { class: "label", r#for: "anchor", {t("ui-anchor")} }
                select {
                    id: "anchor", class: "select select-sm w-full",
                    onchange: move |e| {
                        let a = Anchor::ALL.into_iter().find(|a| anchor_key(*a) == e.value().as_str()).unwrap_or(Anchor::TopLeft);
                        ctl.act(Action::SetAnchor(a));
                    },
                    for a in Anchor::ALL {
                        option { value: anchor_key(a), selected: anchor == a, {t(anchor_msg(a))} }
                    }
                }
            }
            p { id: "resize-hint", class: "text-sm text-knot-muted", {tf("creation-whole-hint", &[("min", 1.into()), ("max", 200.into())])} }
            if big { p { class: "text-sm text-knot-muted", {t("ui-resize-note")} } }
            if let Some(text) = &summary {
                strong { class: "resize-pending", role: "status", "{text}" }
            }
            div { class: "studio-form-actions",
                Button { r#type: "button", id: "resize-grid", size: ButtonSize::Sm,
                    disabled: cols_error.is_some() || rows_error.is_some(),
                    onclick: move |_| commit_resize(), {t("ui-resize")}
                }
                if summary.is_some() {
                    Button { r#type: "button", size: ButtonSize::Sm, class: "btn-outline", onclick: move |_| ctl.resize.set(ResizeDraft::default()), {t("resize-discard")} }
                }
                Button { r#type: "button", size: ButtonSize::Sm, id: "open-fit-field",
                    onclick: move |_| fit.expect("Fit commands require the Studio shell").open(ctl.session.peek().loads, super::wizards::Wizard::FitField),
                    {t("fit-field-open")}
                }
            }
            fieldset { class: "fieldset text-sm",
                legend { class: "fieldset-legend", {t("ui-border")} }
                div { class: "studio-form-actions", role: "radiogroup", aria_label: t("ui-border"),
                    label { class: "label cursor-pointer gap-2",
                        input { r#type: "radio", class: "radio radio-sm", name: "border", checked: closed, onchange: move |_| ctl.act(Action::BorderClosed) }
                        {t("ui-border-closed")}
                    }
                    label { class: "label cursor-pointer gap-2",
                        input { r#type: "radio", class: "radio radio-sm", name: "border", checked: !closed, onchange: move |_| ctl.act(Action::BorderOpen) }
                        {t("ui-border-open")}
                    }
                }
                if !closed {
                    div { class: "flex flex-wrap items-center gap-2",
                        for (side, id) in [(Side::N, "side-n"), (Side::E, "side-e"), (Side::S, "side-s"), (Side::W, "side-w")] {
                            label { key: "{id}", class: "label cursor-pointer gap-2",
                                input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: open.contains(side), onchange: move |_| ctl.act(Action::ToggleBorderSide(side)) }
                                {t(id)}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn GridEditContents() -> Element {
    let ctl = use_ctl();
    let knot_ready = use_memo(move || ctl.derived.read().stage == Stage::Idle);
    let inputs = use_memo(move || {
        let s = ctl.session.read();
        (
            s.editor.edu.no_what_if(),
            s.editor.symmetry.clone(),
            s.editor.join_symmetric,
            s.editor.prefs,
            s.is_square(),
            s.doc.design().global_flip,
        )
    });
    let (no_what_if, sym, join_sym, prefs, square, flip) = inputs();
    rsx! {
        details { id: "studio-symmetry-section", class: "studio-form-section",
            summary { class: "cursor-pointer font-semibold py-2", {t("ui-symmetry")} }
            p { id: "symmetry-edit-note", class: "text-sm text-knot-muted", {t("creation-symmetry-note")} }
            for (op, id) in [(SymmetryOp::MirrorH, "creation-mirror-lr"), (SymmetryOp::MirrorV, "creation-mirror-tb"), (SymmetryOp::Rot2, "creation-half-turn"), (SymmetryOp::Rot4, "creation-quarter-turn")] {
                div { class: "flex flex-wrap items-center gap-2", key: "{id}",
                    label { class: "label cursor-pointer gap-2",
                        input { r#type: "checkbox", class: "checkbox checkbox-sm", disabled: op == SymmetryOp::Rot4 && !square, checked: sym.contains(&op),
                            aria_describedby: if op == SymmetryOp::Rot4 && !square { "symmetry-edit-note symmetry-square-note" } else { "symmetry-edit-note" },
                            onchange: move |_| ctl.act(Action::ToggleSymmetry(op)) }
                        {t(id)}
                    }
                }
            }
            if !square { p { id: "symmetry-square-note", class: "text-sm text-knot-muted", {t("creation-quarter-square")} } }
            p { class: "text-sm text-knot-muted", {t("creation-mirror-weave")} }
            Toggle { size: ToggleSize::Sm, pressed: Some(flip), title: t("ui-global-flip.tooltip"),
                on_pressed_change: move |_| ctl.act(Action::GlobalFlip), {t("ui-global-flip")}
            }
        }
        details { id: "studio-join-section", class: "studio-form-section",
            summary { class: "cursor-pointer font-semibold py-2", {t("ui-join")} }
            div { class: "studio-choice-action",
                select {
                    class: "select select-sm min-w-0 w-full", aria_label: t("ui-join"),
                    onchange: move |e| ctl.act(Action::SetJoinSymmetric(e.value() == "symmetric")),
                    option { value: "minimal", selected: !join_sym, {t("join-minimal")} }
                    option { value: "symmetric", selected: join_sym, {t("join-symmetric")} }
                }
                Button { r#type: "button", size: ButtonSize::Sm, title: t("ui-join.tooltip"), disabled: !knot_ready(), onclick: move |_| ctl.act(Action::Join), {t("ui-join")} }
            }
            div { class: "studio-form-actions",
                Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| ctl.act(Action::ClearBreaks), {t("ui-clear-breaks")} }
                Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| ctl.act(Action::ClearMasks), {t("ui-clear-masks")} }
            }
        }
        div { class: "studio-form-actions my-2 text-sm",
            if !no_what_if {
                label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.what_if, onchange: move |_| ctl.act(Action::ToggleWhatIf) } {t("ui-what-if")} }
            }
            label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.rulers, onchange: move |_| ctl.act(Action::ToggleRulers) } {t("ui-rulers")} }
        }
        super::layers::EditFieldset {}
        super::studio::DesignDimensions { analysis: false }
        Utilities { capsules: true }
    }
}

fn anchor_key(a: Anchor) -> &'static str {
    match a {
        Anchor::TopLeft => "top-left",
        Anchor::Top => "top",
        Anchor::TopRight => "top-right",
        Anchor::Left => "left",
        Anchor::Centre => "centre",
        Anchor::Right => "right",
        Anchor::BottomLeft => "bottom-left",
        Anchor::Bottom => "bottom",
        Anchor::BottomRight => "bottom-right",
    }
}

pub(super) fn anchor_msg(a: Anchor) -> &'static str {
    match a {
        Anchor::TopLeft => "anchor-top-left",
        Anchor::Top => "anchor-top",
        Anchor::TopRight => "anchor-top-right",
        Anchor::Left => "anchor-left",
        Anchor::Centre => "anchor-centre",
        Anchor::Right => "anchor-right",
        Anchor::BottomLeft => "anchor-bottom-left",
        Anchor::Bottom => "anchor-bottom",
        Anchor::BottomRight => "anchor-bottom-right",
    }
}
