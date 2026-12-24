//! The View switcher: one labelled canvas popover with
//! four Views (canvas keys 1–4), rendering status and options. View choice and
//! options are navigation (not undo entries); the Construction sheet's
//! settings belong to the Style and are undoable.

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_render::DrawMode;

use super::ctl::use_ctl;
use super::icons::icon_props;
use super::style_panel::use_num_locale;
use crate::core::appearance::AppearanceAction;
use crate::core::derive::{ViewKind, ViewOpts};
use crate::core::quantity::{format_num, parse_number};
use crate::core::state::Action;
use crate::core::style_edit::StyleEdit;
use crate::i18n::t;

/// The canvas header's View group. Native details owns the options disclosure;
/// the shared accessibility script dismisses it without discarding field state.
#[component]
pub fn ViewSwitcher() -> Element {
    let ctl = use_ctl();
    let view = ctl.session.read().editor.view;
    let mode = ctl.derived.read().lists.as_ref().map(|l| l.main.list.header().mode);
    let truly = mode == Some(DrawMode::True);
    rsx! {
        details { class: "studio-view studio-dropdown", "data-testid": "popover",
            summary { class: "btn btn-sm btn-ghost", aria_controls: "view-options", title: t("view-options"),
                span { class: "studio-view-icon", lucide::Eye { ..icon_props() } }
                span { span { class: "studio-view-prefix", {t("ui-view")} ": " } {t(view.label_id())} } lucide::ChevronDown { ..icon_props() }
            }
            div { id: "view-options", class: "studio-view-popover knot-popover bg-base-100 rounded-box shadow-lg", role: "group", aria_label: t("view-options"),
            div { class: "studio-view-heading",
                h2 { id: "view-label", class: "text-base font-semibold m-0", {t("ui-view")} }
                if truly {
                    span { class: "badge badge-sm badge-outline badge-info font-semibold", "data-testid": "view-render-status",
                        title: if view.kind.forces_true() { t("view-forces-true") } else { t("view-mode-true") },
                        aria_label: t("view-mode-true"), {t("view-true-badge")}
                    }
                }
            }
            select {
                id: "view-select", class: "select select-sm min-w-0", aria_labelledby: "view-label",
                title: t(if truly { "view-mode-true" } else { "view-mode-painted" }),
                value: view.kind.key(),
                onchange: move |e| {
                    if let Some(kind) = ViewKind::ALL.into_iter().find(|kind| kind.key() == e.value()) {
                        ctl.act(Action::Appearance(AppearanceAction::View(kind)));
                    }
                },
                for (i, kind) in ViewKind::ALL.into_iter().enumerate() {
                    option {
                        key: "{kind.key()}", value: kind.key(), selected: view.kind == kind,
                        title: "{t(view.with_kind(kind).label_id())} ({i + 1})",
                        {t(view.with_kind(kind).label_id())}
                    }
                }
            }
            ViewOptions {}
            section { class: "studio-view-aids",
                h3 { {t("studio-show-on-canvas")} }
                for (id, on, action) in [
                    ("ui-rulers", ctl.session.read().editor.prefs.rulers, Action::ToggleRulers),
                    (if ctl.session.read().is_free() { "free-show-graph" } else { "source-show-pivots" }, ctl.session.read().editor.prefs.grid_overlay, Action::ToggleGridOverlay),
                    ("guides-dimensions", ctl.session.read().editor.prefs.dimensions, Action::ToggleDimensions),
                ] {
                    label { class: "label flex cursor-pointer gap-2", input { class: "checkbox checkbox-sm", r#type: "checkbox", checked: on,
                        onchange: move |_| ctl.act(action.clone()),
                    } {t(id)} }
                }
            }
            p { class: "studio-view-shortcuts text-sm text-knot-muted", {t("view-keys")} }
            }
        }
    }
}

/// The ▾ popover: options of the current View.
#[component]
fn ViewOptions() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let s = ctl.session.read();
    let view = s.editor.view;
    let construction = s.doc.document.style.construction;
    drop(s);
    let o = view.opts;
    let set_opts = move |o: ViewOpts| ctl.act(Action::Appearance(AppearanceAction::ViewOpts(o)));
    let set_cons = move |c: knotwork_geom::ConstructionStyle| {
        ctl.act(Action::Appearance(AppearanceAction::Style(StyleEdit::Construction(c), loc)));
    };
    rsx! {
        // Current View settings are grouped within the canvas-header popover.
        div {
            class: "studio-current-view-options grid gap-3 my-4 text-sm font-normal",
            role: "group", aria_label: t("view-options"),
            if view.kind != ViewKind::Finished { h3 { {t("view-options")} } }
            if view.kind.forces_true() {
                p { class: "text-sm text-knot-muted", {t("view-forces-true")} }
            }
            match view.kind {
                ViewKind::Finished => rsx! {},
                ViewKind::Skeleton => rsx! {
                    label { class: "label flex cursor-pointer gap-2",
                        input {
                            r#type: "checkbox",
                            class: "checkbox checkbox-sm",
                            checked: o.skeleton_break,
                            onchange: move |e| set_opts(ViewOpts { skeleton_break: e.checked(), ..o }),
                        }
                        {t("skeleton-break")}
                    }
                    label { class: "label flex flex-wrap gap-3",
                        {t("skeleton-width")}
                        input {
                            r#type: "text",
                            class: "input input-sm w-20",
                            inputmode: "decimal",
                            size: "5",
                            value: format_num(f64::from(o.skeleton_width_um) / 1000.0, 3, loc),
                            onchange: move |e| {
                                if let Some(v) = parse_number(&e.value(), loc).filter(|v| *v > 0.0 && *v <= 10.0) {
                                    set_opts(ViewOpts { skeleton_width_um: (v * 1000.0).round() as u16, ..o });
                                }
                            },
                        }
                    }
                },
                ViewKind::XRay => rsx! {
                    fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
                        legend { class: "fieldset-legend", {t("xray-hidden")} }
                        // Dashed lines and the translucent Ribbon combine; at
                        // least one is on (unticking the last switches to the other).
                        label { class: "label cursor-pointer gap-2",
                            input {
                                r#type: "checkbox",
                                class: "checkbox checkbox-sm",
                                id: "xray-dashed",
                                checked: o.xray_dashed,
                                onchange: move |e| {
                                    let on = e.checked();
                                    let pct = if !on && o.xray_translucent_pct.is_none() { Some(35) } else { o.xray_translucent_pct };
                                    set_opts(ViewOpts { xray_dashed: on, xray_translucent_pct: pct, ..o });
                                },
                            }
                            {t("xray-dashed")}
                        }
                        label { class: "label cursor-pointer gap-2",
                            input {
                                r#type: "checkbox",
                                class: "checkbox checkbox-sm",
                                id: "xray-translucent",
                                checked: o.xray_translucent_pct.is_some(),
                                onchange: move |e| {
                                    let pct = if e.checked() { Some(35) } else { None };
                                    let dashed = o.xray_dashed || pct.is_none();
                                    set_opts(ViewOpts { xray_dashed: dashed, xray_translucent_pct: pct, ..o });
                                },
                            }
                            {t("xray-translucent")}
                        }
                        if let Some(p) = o.xray_translucent_pct {
                            label { class: "flex flex-wrap items-center gap-2",
                                span { {t("xray-opacity")} }
                                span { class: "ms-auto text-knot-muted", "{p} %" }
                                input {
                                    r#type: "range",
                                    class: "range range-sm range-primary w-full",
                                    min: "5",
                                    max: "95",
                                    step: "5",
                                    value: "{p}",
                                    oninput: move |e| {
                                        if let Ok(v) = e.value().parse::<u8>() {
                                            set_opts(ViewOpts { xray_translucent_pct: Some(v), ..o });
                                        }
                                    },
                                }
                            }
                        }
                    }
                },
                ViewKind::Construction => rsx! {
                    fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
                        legend { class: "fieldset-legend", {t("ui-view-construction-sheet")} }
                        for (id, on, f) in [
                            ("construction-dots", construction.dots, 0u8),
                            ("construction-breaks", construction.breaks, 1),
                            ("construction-bands", construction.bands, 2),
                            ("construction-cell-lines", construction.cell_lines, 3),
                        ] {
                            label { class: "label cursor-pointer gap-2", key: "{id}",
                                input {
                                    r#type: "checkbox",
                                    class: "checkbox checkbox-sm",
                                    checked: on,
                                    onchange: move |e| {
                                        let mut c = construction;
                                        let v = e.checked();
                                        match f {
                                            0 => c.dots = v,
                                            1 => c.breaks = v,
                                            2 => c.bands = v,
                                            _ => c.cell_lines = v,
                                        }
                                        set_cons(c);
                                    },
                                }
                                {t(id)}
                            }
                        }
                        label { class: "flex flex-wrap items-center gap-2",
                            span { {t("construction-grey")} }
                            span { class: "ms-auto text-knot-muted", "{construction.grey_k} %" }
                            input {
                                r#type: "range",
                                class: "range range-sm range-primary w-full",
                                min: "5",
                                max: "60",
                                step: "5",
                                value: "{construction.grey_k}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<u8>() {
                                        set_cons(knotwork_geom::ConstructionStyle { grey_k: v, ..construction });
                                    }
                                },
                            }
                        }
                        p { class: "text-sm text-knot-muted", {t("construction-note")} }
                    }
                },
            }
        }
    }
}
