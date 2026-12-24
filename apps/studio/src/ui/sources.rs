//! Polar, lattice and wrapped Designs: parameters, symmetry and editing controls.

use dioxus::prelude::*;
use knotwork_core::{Design, Half, LatticeExtent, LatticeKind, PolarKind, Source, SymmetryOp, Wrap};

use super::ctl::use_ctl;
use crate::core::new_source::polar_rotations;
use crate::core::state::Action;
use crate::i18n::{Arg, t, tf};

/// A short, localised description of a Polar or lattice Source
/// (`Annulus, 12 sectors × 3 rings`).
pub fn source_label(d: &Design) -> String {
    match &d.source {
        Source::Polar(p) => {
            let kind = match p.kind {
                PolarKind::Annulus => t("source-annulus"),
                PolarKind::Disc => t("source-disc"),
                PolarKind::Rosette { k } => crate::t!("source-rosette", k = k),
            };
            tf(
                "source-polar-size",
                &[("kind", Arg::from(kind)), ("sectors", Arg::from(p.sectors)), ("rings", Arg::from(half(p.rings)))],
            )
        }
        Source::Lattice(l) => {
            let size = match l.extent {
                LatticeExtent::Rect { cols, rows } => format!("{cols} × {rows}"),
                LatticeExtent::Triangle { side } => side.to_string(),
                LatticeExtent::Parallelogram { a, b } => format!("{a} × {b}"),
                LatticeExtent::Hexagon { radius } => radius.to_string(),
            };
            let id = match (&l.lattice, l.wrap()) {
                (_, Some(Wrap::Torus)) => "source-torus",
                (_, Some(Wrap::Cylinder { .. })) => "source-cylinder",
                (LatticeKind::Tri, _) => "source-triangle",
                (LatticeKind::Hex, _) => "source-hexagon",
                (LatticeKind::Tilted, _) => "source-tilted",
                _ => "source-lattice",
            };
            tf(id, &[("size", Arg::from(size))])
        }
        Source::Grid(g) => format!("{} × {}", g.cols, g.cell_rows()),
        Source::Border(_) => super::border::border_label(d),
        _ => t("source-other"),
    }
}

fn half(h: Half) -> String {
    if h.is_integer() { h.ceil().to_string() } else { crate::i18n::num(h.to_f64(), 1) }
}

fn parse_u(s: &str) -> u32 {
    s.trim().parse().unwrap_or(0)
}

fn parse_half(s: &str) -> Half {
    let v: f64 = s.trim().replace(',', ".").parse().unwrap_or(0.0);
    Half((v * 2.0).round().max(0.0) as u32)
}

/// The Design panel's part for a Polar or lattice Design.
#[component]
pub fn SourcePanel() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let design = s.doc.design().clone();
    let sym = s.editor.symmetry.clone();
    let square = s.is_square();
    drop(s);
    let label = source_label(&design);
    let polar = design.as_polar().cloned();
    let lattice = design.as_lattice().cloned();
    let rot = sym.iter().find_map(|o| if let SymmetryOp::PolarRot(k) = o { Some(*k) } else { None });
    let toggle = move |op: SymmetryOp, id: &'static str, enabled: bool| {
        rsx! {
            div { class: "flex flex-wrap items-center gap-2", key: "{id}",
                label { class: "label cursor-pointer gap-2",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", disabled: !enabled, checked: sym.contains(&op), onchange: move |_| ctl.act(Action::ToggleSymmetry(op)) }
                    {t(id)}
                }
            }
        }
    };
    let relative = lattice.as_ref().is_some_and(|l| l.has_relative_breaks());
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm", "data-testid": "source-panel",
            legend { class: "fieldset-legend", {t("source-title")} }
            p { id: "source-label", class: "font-semibold m-0", "{label}" }
            SourceSizeFields {}
            if relative { p { class: "text-sm text-knot-muted", {t("source-relative-breaks")} } }
            if polar.is_some() { p { class: "text-sm text-knot-muted", {t("source-polar-breaks")} } }
            if lattice.as_ref().is_some_and(|l| l.is_wrapped()) { p { class: "text-sm text-knot-muted", {t("source-wrapped-note")} } }
        }
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
            legend { class: "fieldset-legend", {t("ui-symmetry")} }
            if let Some(p) = polar {
                div { class: "flex flex-wrap items-center gap-2",
                    label { class: "label", r#for: "polar-rot", {t("sym-polar-rot-label")} }
                    select {
                        id: "polar-rot",
                        class: "select select-sm w-auto",
                        onchange: move |e| ctl.act(Action::SetPolarRot(e.value().parse::<u32>().ok())),
                        option { value: "", selected: rot.is_none(), {t("sym-polar-rot-off")} }
                        for kk in polar_rotations(p.sectors) {
                            option { key: "{kk}", value: "{kk}", selected: rot == Some(kk), {crate::t!("sym-polar-rot", k = kk)} }
                        }
                    }
                }
                {toggle(SymmetryOp::MirrorH, "sym-polar-mirror", true)}
            } else if relative {
                p { class: "text-sm text-knot-muted", {t("sym-none-here")} }
            } else {
                {toggle(SymmetryOp::MirrorH, "sym-mirror-h", true)}
                {toggle(SymmetryOp::MirrorV, "sym-mirror-v", true)}
                {toggle(SymmetryOp::Rot2, "sym-rot2", true)}
                {toggle(SymmetryOp::Rot4, "sym-rot4", square)}
            }
        }
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
            legend { class: "fieldset-legend", {t("source-clear")} }
            div { class: "flex flex-wrap items-center gap-2",
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::ClearBreaks), {t("ui-clear-breaks")} }
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::ClearMasks), {t("ui-clear-masks")} }
            }
            p { class: "text-sm text-knot-muted", {t("source-share-na")} }
            p { class: "text-sm text-knot-muted", {t("playback-grid-only")} }
        }
    }
}

/// The size of a Polar or lattice Design, editable after creation:
/// sectors × rings, side, radius or columns × rows; Resize is one undo entry
/// and keeps the Breaks and Masks that still fit.
#[component]
pub fn SourceSizeFields() -> Element {
    let ctl = use_ctl();
    let mut a_edit: Signal<Option<String>> = use_signal(|| None);
    let mut b_edit: Signal<Option<String>> = use_signal(|| None);
    let src = ctl.session.read().doc.design().source.clone();
    let Some((a, b, two)) = crate::core::new_source::source_size(&src) else { return rsx! {} };
    let (la, lb, step_b) = match &src {
        Source::Polar(p) => {
            ("new-sectors", "new-rings", if matches!(p.kind, PolarKind::Annulus) { "0.5" } else { "1" })
        }
        Source::Lattice(l) => match l.extent {
            LatticeExtent::Triangle { .. } => ("new-side", "ui-rows", "1"),
            LatticeExtent::Hexagon { .. } => ("new-radius", "ui-rows", "1"),
            _ => ("ui-cols", "ui-rows", "1"),
        },
        _ => ("ui-cols", "ui-rows", "1"),
    };
    let a_val = a_edit().unwrap_or_else(|| a.to_string());
    let b_val = b_edit().unwrap_or_else(|| half(b));
    let mut commit = move || {
        let na = a_edit.peek().as_deref().map_or(a, parse_u);
        let nb = b_edit.peek().as_deref().map_or(b, parse_half);
        a_edit.set(None);
        b_edit.set(None);
        if (na, nb) != (a, b) {
            ctl.act(Action::ResizeSource(na, nb));
        }
    };
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            label { class: "label", r#for: "source-a", {t(la)} }
            input {
                id: "source-a", class: "input input-sm w-16", r#type: "number", min: "1", step: "1", value: "{a_val}",
                oninput: move |e| a_edit.set(Some(e.value())),
                onchange: move |_| commit(),
                onkeydown: move |e| { e.stop_propagation(); if e.key() == Key::Enter { commit(); } },
            }
            if two {
                label { class: "label", r#for: "source-b", {t(lb)} }
                input {
                    id: "source-b", class: "input input-sm w-16", r#type: "number", min: "0", step: "{step_b}", value: "{b_val}",
                    oninput: move |e| b_edit.set(Some(e.value())),
                    onchange: move |_| commit(),
                    onkeydown: move |e| { e.stop_propagation(); if e.key() == Key::Enter { commit(); } },
                }
            }
            button { r#type: "button", class: "btn btn-sm", id: "source-resize", onclick: move |_| commit(), {t("ui-resize")} }
        }
    }
}
