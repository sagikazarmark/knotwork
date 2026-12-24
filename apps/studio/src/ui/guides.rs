//! Guides, dimensions and the measure tool on the canvas:
//! guide lines dragged out of the rulers (snapping to the construction's
//! half-cell lines), the overall-size dimension lines, the measured segment
//! with its length and angle, and the Design panel's Guides fieldset (the
//! keyboard path: add by position, remove, clear).

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_geom::format_number;

use super::ctl::use_ctl;
use super::style_panel::use_num_locale;
use crate::core::geometry::P2;
use crate::core::guides::{Guide, GuideAxis, dimensions, guide_list_mm, length_text, measure_label, origin};
use crate::core::state::{Action, GuideAction};
use crate::i18n::{length_unit, t, tf};

fn num(v: f64) -> String {
    format_number(v, 3)
}

const GUIDE: &str = "var(--knot-editor-guide)";
const DIM: &str = "#555555";

pub(super) fn annotation_scale() -> f64 {
    try_use_context::<super::prefs::PrefsCtl>().map_or(1.0, |p| f64::from(p.prefs.read().scale) / 100.0)
}

/// Guides, the dragged guide, dimensions and the measure segment, in list mm
/// (strokes non-scaling; text sized in px through the zoom).
#[component]
pub fn GuidesLayer() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let s = ctl.session.read();
    let ed = &s.editor;
    let frame = ed.frame;
    let vb = ed.viewport.view_box();
    let k = 1.0 / ed.viewport.scale(); // mm per px
    let unit = length_unit();
    let guides: Vec<(usize, Guide, f64)> = ed
        .guides
        .iter()
        .enumerate()
        .filter(|(i, _)| ed.guide_drag.is_none_or(|d| d.index != Some(*i)))
        .map(|(i, g)| (i, *g, guide_list_mm(g, frame.as_ref())))
        .collect();
    let drag = ed.guide_drag.and_then(|d| {
        let at = d.at?;
        let o = origin(frame.as_ref());
        let list = match d.axis {
            GuideAxis::X => o.x + at,
            GuideAxis::Y => o.y + at,
        };
        Some((d.axis, list, length_text(at, unit, loc), d.snap))
    });
    let dims = frame.filter(|_| ed.prefs.dimensions).map(|f| {
        let r = f.rect();
        let (w, h) = dimensions(&f);
        let width = length_text(w, unit, loc);
        let label = if s.doc.grid().is_some() { format!("{} · {width}", t("new-grid")) } else { width };
        (r, ed.bounds.unwrap_or(r), label, length_text(h, unit, loc))
    });
    let measure = ed.measure.map(|m| (m, measure_label(&m, unit, loc)));
    drop(s);
    let fs = 12.0 * annotation_scale() * k;
    let line = |axis: GuideAxis, at: f64| match axis {
        GuideAxis::X => (P2::new(at, vb.y0), P2::new(at, vb.y1)),
        GuideAxis::Y => (P2::new(vb.x0, at), P2::new(vb.x1, at)),
    };
    rsx! {
        g { class: "guides",
            for (i, g, at) in guides {
                {
                    let (a, b) = line(g.axis, at);
                    let label = length_text(g.mm, unit, loc);
                    rsx! {
                        g { key: "guide-{i}", class: "guide", "data-guide": "{i}",
                            line { x1: num(a.x), y1: num(a.y), x2: num(b.x), y2: num(b.y), stroke: GUIDE, stroke_width: "1", vector_effect: "non-scaling-stroke", pointer_events: "none" }
                            line {
                                class: "guide-hit",
                                x1: num(a.x), y1: num(a.y), x2: num(b.x), y2: num(b.y),
                                stroke: "transparent",
                                stroke_width: "9",
                                vector_effect: "non-scaling-stroke",
                                pointer_events: "stroke",
                                onpointerdown: move |e| {
                                    e.stop_propagation();
                                    e.prevent_default();
                                    ctl.act(Action::Guide(GuideAction::Start { axis: g.axis, index: Some(i) }));
                                },
                                ondoubleclick: move |e| {
                                    e.stop_propagation();
                                    ctl.act(Action::Guide(GuideAction::Remove(i)));
                                },
                                title { {tf("guide-tooltip", &[("pos", label.into())])} }
                            }
                        }
                    }
                }
            }
            if let Some((axis, at, label, snap)) = drag {
                {
                    let (a, b) = line(axis, at);
                    let text = match snap {
                        Some(k) => format!("{label} · {}", t(k.label_id())),
                        None => label,
                    };
                    let (tx, ty) = match axis {
                        GuideAxis::X => (at + 4.0 * k, vb.y0 + 16.0 * k),
                        GuideAxis::Y => (vb.x0 + 4.0 * k, at - 4.0 * k),
                    };
                    rsx! {
                        g { class: "guide dragging", pointer_events: "none",
                            line { x1: num(a.x), y1: num(a.y), x2: num(b.x), y2: num(b.y), stroke: GUIDE, stroke_width: "1.5", stroke_dasharray: "5 3", vector_effect: "non-scaling-stroke" }
                            text { x: num(tx), y: num(ty), font_size: num(fs), fill: GUIDE, "{text}" }
                        }
                    }
                }
            }
            if let Some((r, outer, w, h)) = dims {
                {
                    let off = 14.0 * k;
                    let tick = 4.0 * k;
                    // Open ends may extend past the Grid. Move the rules out
                    // beyond the drawing but keep their ticks on the Grid.
                    let y = (r.y0.min(outer.y0) - off).max(vb.y0 + fs + 4.0 * k);
                    let x = (r.x0.min(outer.x0) - off).max(vb.x0 + fs + 4.0 * k);
                    rsx! {
                        g { class: "dimensions", pointer_events: "none", "aria-hidden": "true",
                            line { x1: num(r.x0), y1: num(y), x2: num(r.x1), y2: num(y), stroke: DIM, stroke_width: "1", vector_effect: "non-scaling-stroke" }
                            line { x1: num(r.x0), y1: num(y - tick), x2: num(r.x0), y2: num(y + tick), stroke: DIM, stroke_width: "1", vector_effect: "non-scaling-stroke" }
                            line { x1: num(r.x1), y1: num(y - tick), x2: num(r.x1), y2: num(y + tick), stroke: DIM, stroke_width: "1", vector_effect: "non-scaling-stroke" }
                            text { class: "dim-w", x: num((r.x0 + r.x1) / 2.0), y: num(y - 3.0 * k), font_size: num(fs), text_anchor: "middle", fill: DIM, "{w}" }
                            line { x1: num(x), y1: num(r.y0), x2: num(x), y2: num(r.y1), stroke: DIM, stroke_width: "1", vector_effect: "non-scaling-stroke" }
                            line { x1: num(x - tick), y1: num(r.y0), x2: num(x + tick), y2: num(r.y0), stroke: DIM, stroke_width: "1", vector_effect: "non-scaling-stroke" }
                            line { x1: num(x - tick), y1: num(r.y1), x2: num(x + tick), y2: num(r.y1), stroke: DIM, stroke_width: "1", vector_effect: "non-scaling-stroke" }
                            text {
                                class: "dim-h",
                                x: num(x - 3.0 * k),
                                y: num((r.y0 + r.y1) / 2.0),
                                font_size: num(fs),
                                text_anchor: "middle",
                                fill: DIM,
                                transform: "rotate(-90 {num(x - 3.0 * k)} {num((r.y0 + r.y1) / 2.0)})",
                                "{h}"
                            }
                        }
                    }
                }
            }
            if let Some((m, label)) = measure {
                {
                    let mid = P2::new((m.from.x + m.to.x) / 2.0, (m.from.y + m.to.y) / 2.0);
                    let tw = label.chars().count() as f64 * fs * 0.61;
                    let left = (mid.x + 6.0 * k).min(vb.x1 - tw - 6.0 * k).max(vb.x0);
                    let baseline = mid.y.max(vb.y0 + fs * 1.1).min(vb.y1 - fs * 0.3);
                    rsx! {
                        g { class: "measure", pointer_events: "none",
                            line { x1: num(m.from.x), y1: num(m.from.y), x2: num(m.to.x), y2: num(m.to.y), stroke: GUIDE, stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
                            circle { cx: num(m.from.x), cy: num(m.from.y), r: num(3.0 * k), fill: GUIDE }
                            circle { cx: num(m.to.x), cy: num(m.to.y), r: num(3.0 * k), fill: GUIDE }
                            rect { x: num(left), y: num(baseline - fs * 1.1), width: num(tw + 6.0 * k), height: num(fs * 1.4), fill: "var(--knot-editor-surface)" }
                            text { class: "measure-label", x: num(left + 3.0 * k), y: num(baseline), font_size: num(fs), fill: GUIDE, "{label}" }
                        }
                    }
                }
            }
        }
    }
}

/// The Design panel's Guides fieldset: dimensions and snapping toggles, the
/// guides with Remove buttons, and an Add form (keyboard path).
#[component]
pub fn GuidesPanel() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let mut axis = use_signal(|| GuideAxis::X);
    let mut pos = use_signal(String::new);
    let s = ctl.session.read();
    let guides = s.editor.guides.clone();
    let prefs = s.editor.prefs;
    let measure = s.editor.measure.map(|m| measure_label(&m, length_unit(), loc));
    drop(s);
    let unit = length_unit();
    let mut add = move || {
        let parsed = super::wizards::parse_mm(&pos.peek(), loc);
        if let Some(mm) = parsed {
            ctl.act(Action::Guide(GuideAction::Add(Guide { axis: *axis.peek(), mm })));
            pos.set(String::new());
        }
    };
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
            legend { class: "fieldset-legend", {t("guides-title")} }
            div { class: "flex flex-wrap items-center gap-2",
                label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.dimensions, onchange: move |_| ctl.act(Action::ToggleDimensions) } {t("guides-dimensions")} }
                label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: prefs.snap, onchange: move |_| ctl.act(Action::ToggleSnap) } {t("guides-snap")} }
            }
            p { class: "text-sm text-knot-muted", {t("guides-help")} }
            if !guides.is_empty() {
                ul { class: "list-none p-0 m-0 flex flex-col gap-1",
                    for (i, g) in guides.iter().enumerate() {
                        li { key: "{i}", class: "flex items-center gap-1",
                            {tf(if g.axis == GuideAxis::X { "guide-x" } else { "guide-y" }, &[("pos", length_text(g.mm, unit, loc).into())])}
                            button { r#type: "button", class: "btn btn-xs btn-ghost", aria_label: t("guide-remove"), onclick: move |_| ctl.act(Action::Guide(GuideAction::Remove(i))), lucide::X { ..super::icons::icon_props() } }
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                select {
                    class: "select select-sm w-auto",
                    aria_label: t("guide-axis"),
                    onchange: move |e| axis.set(if e.value() == "y" { GuideAxis::Y } else { GuideAxis::X }),
                    option { value: "x", selected: axis() == GuideAxis::X, {t("guide-axis-x")} }
                    option { value: "y", selected: axis() == GuideAxis::Y, {t("guide-axis-y")} }
                }
                input {
                    r#type: "text",
                    class: "input input-sm w-20",
                    size: "6",
                    inputmode: "decimal",
                    aria_label: t("guide-position"),
                    value: "{pos}",
                    oninput: move |e| pos.set(e.value()),
                    onkeydown: move |e| {
                        e.stop_propagation();
                        if e.key() == Key::Enter {
                            add();
                        }
                    },
                }
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| add(), {t("guide-add")} }
                button { r#type: "button", class: "btn btn-sm btn-ghost", disabled: guides.is_empty(), onclick: move |_| ctl.act(Action::Guide(GuideAction::Clear)), {t("guides-clear")} }
            }
            if let Some(m) = measure {
                p { class: "flex flex-wrap items-center gap-2 m-0", id: "measure-readout",
                    {tf("measure-readout", &[("m", m.into())])}
                    button { r#type: "button", class: "btn btn-xs btn-ghost", onclick: move |_| ctl.act(Action::ClearMeasure), {t("measure-clear")} }
                }
            }
        }
    }
}
