//! Border Sources in the editor: Document ▸ New ▸ Border, the
//! Design panel's Border section (path, Unit and Corner unit editors, Corner
//! style, fit policy and candidates, repeats, open-path ends) and the canvas
//! overlay of a path being drawn point by point.
//!
//! The canvas's Break tool writes through any repeat into the Unit (all
//! repeats follow, `core::borders`); the inline editors below write the same
//! Grids at their own Pivots.

use dioxus::prelude::*;
use knotwork_core::{BorderPath, Break, Cell, CornerStyle, Design, FitPolicy, Pivot, TerminationKind};
use knotwork_geom::format_number;

use super::ctl::use_ctl;
use crate::core::borders::{
    BorderAction, BorderSpec, CornerChoice, PathKind, UnitPart, end_key, end_kinds, fit_rows, part_capsule, part_grid,
    summary,
};
use crate::core::new_source::SizeRule;
use crate::core::state::Action;
use crate::i18n::{Arg, t, tf};

fn num(v: f64) -> String {
    format_number(v, 3)
}

/// A number for display in the UI locale (one decimal).
fn n1(v: f64) -> String {
    crate::i18n::num(v, 1)
}

fn parse_f(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse_u(s: &str) -> Option<u32> {
    s.trim().parse::<u32>().ok()
}

/// The label of a Pivot of the inline Unit editor.
fn pivot_aria(p: Pivot, b: Break) -> String {
    let (row, col) = crate::core::cursor::pivot_row_col(p);
    tf(
        "border-pivot-aria",
        &[("row", row.into()), ("col", col.into()), ("brk", t(crate::core::explain::break_id(b)).into())],
    )
}

/// The New dialog's Border fields.
#[derive(Clone, Copy, PartialEq)]
pub struct BorderForm {
    kind: Signal<PathKind>,
    length: Signal<String>,
    w: Signal<String>,
    h: Signal<String>,
    cols: Signal<String>,
    width: Signal<String>,
    corner: Signal<CornerChoice>,
}

/// The New dialog's Border fields (hook).
pub fn use_border_form() -> BorderForm {
    let d = BorderSpec::default();
    BorderForm {
        kind: use_signal(|| d.kind),
        length: use_signal(|| num(d.length)),
        w: use_signal(|| num(d.w)),
        h: use_signal(|| num(d.h)),
        cols: use_signal(|| d.unit_cols.to_string()),
        width: use_signal(|| d.width.to_string()),
        corner: use_signal(|| d.corner),
    }
}

impl BorderForm {
    /// Validate only active fields; invalid text stays in its retained signal.
    pub fn spec(&self) -> Result<BorderSpec, String> {
        let mut spec = BorderSpec { kind: (self.kind)(), corner: (self.corner)(), ..BorderSpec::default() };
        match spec.kind {
            PathKind::Straight => spec.length = creation_path_size(&(self.length)(), "border-length")?,
            PathKind::Rectangle => {
                spec.w = creation_path_size(&(self.w)(), "border-rect-w")?;
                spec.h = creation_path_size(&(self.h)(), "border-rect-h")?;
            }
            PathKind::Polyline | PathKind::Closed => {}
        }
        let rule = SizeRule::whole(1, crate::core::borders::MAX_UNIT);
        spec.unit_cols = rule.parse(&(self.cols)(), "border-unit-cols").map_err(|e| e.render())?.ceil();
        spec.width = rule.parse(&(self.width)(), "border-unit-rows").map_err(|e| e.render())?.ceil();
        Ok(spec)
    }
}

/// Path lengths are positive decimals, not restricted to the old spinner step.
fn creation_path_size(value: &str, label: &'static str) -> Result<f64, String> {
    let error = |id| tf(id, &[("field", t(label).into())]);
    if value.trim().is_empty() {
        return Err(error("creation-required"));
    }
    let n = parse_f(value).ok_or_else(|| error("creation-number"))?;
    if n <= 0.0 {
        return Err(format!("{}: {}", t(label), t("qty-err-positive")));
    }
    if n > crate::core::borders::MAX_PATH {
        return Err(format!(
            "{} {}",
            tf(
                "creation-range",
                &[
                    ("field", t(label).into()),
                    ("min", 0.into()),
                    ("max", (crate::core::borders::MAX_PATH as u32).into()),
                ]
            ),
            t("qty-err-positive")
        ));
    }
    Ok(n)
}

fn field(id: &'static str, label: &'static str, mut sig: Signal<String>, whole: bool) -> Element {
    let rule = SizeRule::whole(1, crate::core::borders::MAX_UNIT);
    let error = if whole {
        rule.parse(&sig(), label).err().map(|e| e.render())
    } else {
        creation_path_size(&sig(), label).err()
    };
    rsx! {
        div { class: "creation-field",
            label { class: "label", r#for: "{id}", {t(label)} }
            input {
                id: "{id}", class: "input input-sm w-20", r#type: "text", inputmode: if whole { "numeric" } else { "decimal" }, value: "{sig}",
                aria_invalid: if error.is_some() { "true" } else { "false" }, aria_describedby: "{id}-hint {id}-error",
                oninput: move |e| sig.set(e.value()),
            }
            small { id: "{id}-hint", class: "text-knot-muted",
                if whole { {tf("creation-whole-hint", &[("min", 1.into()), ("max", rule.max.into())])} }
                else { {t("qty-err-positive")} " ≤ " {crate::i18n::num(crate::core::borders::MAX_PATH, 0)} }
            }
            small { id: "{id}-error", class: "text-error", aria_live: "polite", {error.clone().unwrap_or_default()} }
        }
    }
}

/// Border fields in the New Document chooser.
pub fn new_border_fields(f: BorderForm) -> Element {
    let mut kind = f.kind;
    let mut corner = f.corner;
    let k = kind();
    rsx! {
        div { class: "flex flex-wrap items-center gap-2 my-1", role: "radiogroup", aria_label: t("border-path"),
            for pk in PathKind::ALL {
                label { key: "{pk.key()}", class: "label cursor-pointer gap-2",
                    input { r#type: "radio", class: "radio radio-sm", name: "border-path", id: "new-border-{pk.key()}", checked: k == pk, onchange: move |_| kind.set(pk) }
                    {t(pk.label_id())}
                }
            }
        }
        div { class: "flex flex-wrap items-center gap-2 my-1",
            match k {
                PathKind::Straight => field("new-border-length", "border-length", f.length, false),
                PathKind::Rectangle => rsx! {
                    {field("new-border-w", "border-rect-w", f.w, false)}
                    {field("new-border-h", "border-rect-h", f.h, false)}
                },
                _ => rsx! { p { class: "text-sm text-knot-muted", {t("border-draw-note")} } },
            }
        }
        div { class: "flex flex-wrap items-center gap-2 my-1",
            {field("new-border-cols", "border-unit-cols", f.cols, true)}
            {field("new-border-width", "border-unit-rows", f.width, true)}
        }
        div { class: "flex flex-wrap items-center gap-2 my-1",
            label { class: "label", r#for: "new-border-corner", {t("border-corner")} }
            select {
                id: "new-border-corner",
                class: "select select-sm w-auto",
                onchange: move |e| {
                    if let Some(c) = CornerChoice::ALL.into_iter().find(|c| c.key() == e.value()) {
                        corner.set(c);
                    }
                },
                for c in CornerChoice::ALL {
                    option { key: "{c.key()}", value: c.key(), selected: corner() == c, {t(c.label_id())} }
                }
            }
        }
        p { class: "text-sm text-knot-muted", {t("new-border-note")} }
    }
}

#[cfg(test)]
mod creation_tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn path_dimensions_accept_positive_decimals_without_rounding() {
        for value in ["", "   ", "bad", "NaN", "inf", "-1", "0", "4000.01"] {
            assert!(creation_path_size(value, "border-length").is_err(), "{value}");
        }
        for (value, expected) in [("0.25", 0.25), ("12,75", 12.75), ("4000", 4000.0)] {
            assert_eq!(creation_path_size(value, "border-length"), Ok(expected));
        }
    }

    #[derive(Clone)]
    struct Seed(Rc<RefCell<Option<BorderForm>>>);

    fn root(seed: Seed) -> Element {
        let form = use_border_form();
        use_hook(move || {
            *seed.0.borrow_mut() = Some(form);
        });
        // The chooser uses spec() to gate Create.
        rsx! {
            {new_border_fields(form)}
            button { id: "test-create", disabled: form.spec().is_err(), "Create" }
        }
    }

    fn html_after(dom: &mut VirtualDom, change: impl FnOnce()) -> String {
        dom.in_runtime(change);
        for _ in 0..3 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        dioxus_ssr::render(dom)
    }

    fn tag<'a>(html: &'a str, id: &str) -> &'a str {
        html.split(&format!("id=\"{id}\"")).nth(1).unwrap().split('>').next().unwrap()
    }

    #[test]
    fn border_fields_retain_errors_gate_create_and_ignore_inactive_dimensions() {
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Seed(out.clone()));
        dom.rebuild_in_place();
        let mut form = out.borrow().unwrap();
        for (mut signal, id, label, values) in [
            (form.w, "new-border-w", "border-rect-w", vec!["", "bad", "NaN", "0", "4001"]),
            (form.h, "new-border-h", "border-rect-h", vec!["", "-2", "inf"]),
            (form.cols, "new-border-cols", "border-unit-cols", vec!["", "2.5", "0", "25"]),
            (form.width, "new-border-width", "border-unit-rows", vec!["", "1,5", "25"]),
        ] {
            let original = dom.in_runtime(&*signal);
            for value in values {
                let html = html_after(&mut dom, || signal.set(value.into()));
                let input = tag(&html, id);
                assert!(input.contains(&format!("value=\"{value}\"")), "{input}");
                assert!(input.contains("aria-invalid=\"true\""));
                assert!(input.contains(&format!("aria-describedby=\"{id}-hint {id}-error\"")));
                assert!(html.contains(&format!("id=\"{id}-error\"")));
                assert!(tag(&html, "test-create").contains("disabled"));
                let error = dom.in_runtime(|| form.spec().unwrap_err());
                assert!(error.contains(&t(label)), "{error}");
                assert_eq!(dom.in_runtime(&*signal), value);
            }
            let html = html_after(&mut dom, || signal.set(original));
            assert!(!tag(&html, "test-create").contains("disabled"));
            assert!(tag(&html, id).contains("aria-invalid=\"false\""));
        }
        html_after(&mut dom, || {
            form.length.set("bad".into());
            form.w.set("12,75".into());
        });
        assert_eq!(dom.in_runtime(|| form.spec().unwrap().w), 12.75, "hidden Straight draft is ignored");
        let html = html_after(&mut dom, || form.kind.set(PathKind::Straight));
        assert!(tag(&html, "new-border-length").contains("value=\"bad\""));
        assert!(tag(&html, "test-create").contains("disabled"));
        html_after(&mut dom, || form.length.set("12.25".into()));
        assert_eq!(dom.in_runtime(|| form.spec().unwrap().length), 12.25);
        for kind in [PathKind::Polyline, PathKind::Closed] {
            let html = html_after(&mut dom, || {
                form.kind.set(kind);
                form.length.set("bad".into());
                form.w.set("bad".into());
                form.h.set("bad".into());
            });
            assert!(!tag(&html, "test-create").contains("disabled"));
            assert_eq!(dom.in_runtime(|| form.spec().unwrap().kind), kind);
        }
        let html = html_after(&mut dom, || form.kind.set(PathKind::Rectangle));
        assert!(tag(&html, "new-border-w").contains("value=\"bad\""));
        assert!(tag(&html, "new-border-h").contains("aria-invalid=\"true\""));
        assert!(tag(&html, "test-create").contains("disabled"));
    }
}

/// `Rectangle border, 22 Units, 4 corners`.
pub fn border_label(d: &Design) -> String {
    match summary(d) {
        Some((kind, repeats, corners, _)) => tf(
            "source-border",
            &[
                ("kind", Arg::from(t(kind.label_id()))),
                ("repeats", Arg::from(repeats)),
                ("corners", Arg::from(corners)),
            ],
        ),
        None => t("source-other"),
    }
}

/// A number field that commits on change or Enter.
#[component]
fn NumField(
    id: String,
    label: String,
    value: String,
    step: &'static str,
    disabled: bool,
    on_commit: EventHandler<String>,
) -> Element {
    let mut edit: Signal<Option<String>> = use_signal(|| None);
    let shown = edit().unwrap_or_else(|| value.clone());
    let mut commit = move || {
        if let Some(v) = edit.take() {
            on_commit.call(v);
        }
    };
    rsx! {
        label { class: "label", r#for: "{id}", "{label}" }
        input {
            id: "{id}", class: "input input-sm w-16", r#type: "number", min: "0", step: "{step}", value: "{shown}", disabled,
            oninput: move |e| edit.set(Some(e.value())),
            onchange: move |_| commit(),
            onkeydown: move |e| { e.stop_propagation(); if e.key() == Key::Enter { commit(); } },
        }
    }
}

/// The inline editor of the Unit or the Corner unit: a small Grid whose
/// Pivots cycle their Break (Shift reverses) and whose cells toggle their
/// Mask in Mask mode. Every repeat on the canvas follows.
#[component]
pub fn UnitEditor(part: UnitPart) -> Element {
    let ctl = use_ctl();
    let mut masking = use_signal(|| false);
    let s = ctl.session.read();
    let Some(g) = part_grid(s.doc.design(), part).cloned() else { return rsx! {} };
    drop(s);
    let (w, h) = (2 * g.cols as i32, 2 * g.cell_rows() as i32);
    let px = (180.0 / f64::from(g.cols.max(g.cell_rows()))).clamp(10.0, 36.0);
    let pre = if part == UnitPart::Unit { "unit" } else { "corner" };
    let pivots: Vec<(Pivot, Break)> = g.user_pivots().map(|p| (p, g.break_at(p))).collect();
    let cells: Vec<(Cell, bool)> = (0..g.cell_rows())
        .flat_map(|r| (0..g.cols).map(move |c| Cell::new(c, r)))
        .map(|c| (c, g.masks.contains(&c)))
        .collect();
    let mask_on = masking();
    let label = if part == UnitPart::Unit { t("border-unit-editor") } else { t("border-corner-editor") };
    rsx! {
        div { class: "unit-editor", id: "{pre}-editor",
            svg {
                class: if mask_on { "unit-grid masking" } else { "unit-grid" },
                role: "group",
                "aria-label": "{label}",
                width: num(f64::from(g.cols) * px),
                height: num(f64::from(g.cell_rows()) * px),
                view_box: "-0.2 -0.2 {w as f64 + 0.4} {h as f64 + 0.4}",
                for (c, m) in cells {
                    rect {
                        key: "c{c.col}-{c.row}",
                        id: "{pre}-cell-{c.col}-{c.row}",
                        x: "{2 * c.col}", y: "{2 * c.row}", width: "2", height: "2",
                        fill: if m { "#c9c9cf" } else { "#ffffff" },
                        stroke: "#9a9aa2", stroke_width: "0.06",
                        role: if mask_on { "button" },
                        tabindex: if mask_on { "0" } else { "-1" },
                        "aria-label": tf("border-cell-aria", &[("row", (c.row + 1).into()), ("col", (c.col + 1).into()), ("masked", m.into())]),
                        "aria-pressed": if mask_on { if m { "true" } else { "false" } },
                        onclick: move |_| if mask_on { ctl.act(Action::Border(BorderAction::UnitMask(part, c))) },
                        onkeydown: move |e| {
                            if mask_on && (e.key() == Key::Enter || e.key() == Key::Character(" ".into())) {
                                e.prevent_default();
                                e.stop_propagation();
                                ctl.act(Action::Border(BorderAction::UnitMask(part, c)));
                            }
                        },
                    }
                }
                for (p, b) in pivots {
                    g { key: "p{p.x}-{p.y}",
                        match b {
                            Break::Horizontal => rsx! { line { x1: num(f64::from(p.x) - 0.9), y1: "{p.y}", x2: num(f64::from(p.x) + 0.9), y2: "{p.y}", stroke: "#1a1a1a", stroke_width: "0.3", stroke_linecap: "round", pointer_events: "none" } },
                            Break::Vertical => rsx! { line { x1: "{p.x}", y1: num(f64::from(p.y) - 0.9), x2: "{p.x}", y2: num(f64::from(p.y) + 0.9), stroke: "#1a1a1a", stroke_width: "0.3", stroke_linecap: "round", pointer_events: "none" } },
                            Break::None => rsx! {},
                        }
                        if !mask_on {
                            // Keep the visible Pivot small; a transparent hit disc
                            // stays below half the nearest-Pivot distance (√2 / 2).
                            circle {
                                cx: "{p.x}", cy: "{p.y}", r: "0.42",
                                fill: "#0b5cad", fill_opacity: if b == Break::None { "0.25" } else { "0.08" },
                                pointer_events: "none", "aria-hidden": "true",
                            }
                            circle {
                                id: "{pre}-pivot-{p.x}-{p.y}",
                                class: "unit-pivot",
                                cx: "{p.x}", cy: "{p.y}", r: "0.68",
                                fill: "transparent", pointer_events: "all",
                                role: "button", tabindex: "0",
                                "aria-label": pivot_aria(p, b),
                                onclick: move |e| ctl.act(Action::Border(BorderAction::UnitBreak(part, p, e.modifiers().shift()))),
                                onkeydown: move |e| {
                                    if matches!(e.key(), Key::Enter) || e.key() == Key::Character(" ".into()) {
                                        e.prevent_default();
                                        e.stop_propagation();
                                        ctl.act(Action::Border(BorderAction::UnitBreak(part, p, e.modifiers().shift())));
                                    }
                                },
                            }
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2 mt-1",
                label { class: "label cursor-pointer gap-2",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", id: "{pre}-mask-mode", checked: mask_on, onchange: move |e| masking.set(e.checked()) }
                    {t("border-mask-mode")}
                }
                button { r#type: "button", class: "btn btn-xs", id: "{pre}-clear", onclick: move |_| ctl.act(Action::Border(BorderAction::ClearUnit(part))), {t("border-unit-clear")} }
            }
        }
    }
}

/// What the Border sections read from the Session.
fn border_state(ctl: super::ctl::Ctl) -> Option<(Design, knotwork_core::BorderSource)> {
    let s = ctl.session.read();
    let d = s.doc.design().clone();
    let b = d.as_border()?.clone();
    Some((d, b))
}

/// The Design panel's Border section: path, Unit, corners, fit, ends.
#[component]
pub fn BorderPanel() -> Element {
    let ctl = use_ctl();
    let open = border_state(ctl).is_some_and(|(_, b)| !b.path.is_closed());
    rsx! {
        BorderPathFields {}
        BorderUnitFields {}
        BorderCornerFields {}
        BorderFitFields {}
        if open {
            BorderEndFields {}
        }
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0",
            legend { class: "fieldset-legend", {t("capsule-title")} }
            super::capsule::CapsuleLibrary { place: false }
        }
    }
}

fn act(ctl: super::ctl::Ctl, a: BorderAction) {
    ctl.act(Action::Border(a));
}

/// The path: its kind and length, sizes, and drawing on the canvas.
#[component]
fn BorderPathFields() -> Element {
    let ctl = use_ctl();
    let Some((design, b)) = border_state(ctl) else { return rsx! {} };
    let (cell, drawing) = {
        let s = ctl.session.read();
        (crate::core::wizards::cell_mm(&s.doc.document).unwrap_or(10.0), s.editor.path_draw.clone())
    };
    let kind = PathKind::of(&b.path);
    let label = border_label(&design);
    let path_mm = b.path.length() * cell;
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0", id: "border-panel",
            legend { class: "fieldset-legend", {t("border-title")} }
            p { id: "source-label", class: "font-semibold m-0", "{label}" }
            div { class: "flex flex-wrap items-center gap-2",
                span { {t(kind.label_id())} }
                span { class: "text-sm text-knot-muted", {tf("border-path-length", &[("cells", n1(b.path.length()).into()), ("mm", n1(path_mm).into())])} }
            }
            match b.path.clone() {
                BorderPath::Straight { length_units } => rsx! {
                    div { class: "flex flex-wrap items-center gap-2",
                        NumField {
                            id: "border-length", label: t("border-length"), value: num(length_units), step: "0.5", disabled: false,
                            on_commit: move |v: String| if let Some(x) = parse_f(&v) { act(ctl, BorderAction::Path(BorderPath::Straight { length_units: x })) },
                        }
                    }
                },
                BorderPath::Rectangle { w, h } => rsx! {
                    div { class: "flex flex-wrap items-center gap-2",
                        NumField {
                            id: "border-rect-w", label: t("border-rect-w"), value: num(w), step: "0.5", disabled: false,
                            on_commit: move |v: String| if let Some(x) = parse_f(&v) { act(ctl, BorderAction::Path(BorderPath::Rectangle { w: x, h })) },
                        }
                        NumField {
                            id: "border-rect-h", label: t("border-rect-h"), value: num(h), step: "0.5", disabled: false,
                            on_commit: move |v: String| if let Some(x) = parse_f(&v) { act(ctl, BorderAction::Path(BorderPath::Rectangle { w, h: x })) },
                        }
                    }
                },
                BorderPath::Polyline(p) | BorderPath::Closed(p) => rsx! {
                    p { class: "text-sm text-knot-muted", {tf("border-points", &[("n", p.len().into())])} }
                },
            }
            if let Some(d) = drawing {
                div { class: "flex flex-wrap items-center gap-2 bg-knot-accent-bg rounded-box p-1", role: "status",
                    span { {tf("border-drawing", &[("n", d.points.len().into())])} }
                    button { r#type: "button", class: "btn btn-sm btn-primary", id: "border-path-finish", onclick: move |_| act(ctl, BorderAction::FinishPath), {t("border-path-finish")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| act(ctl, BorderAction::UndoPoint), {t("border-path-undo")} }
                    button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| act(ctl, BorderAction::CancelPath), {t("border-path-cancel")} }
                }
                p { class: "text-sm text-knot-muted", {t("border-draw-help")} }
            } else if kind.drawn() {
                div { class: "flex flex-wrap items-center gap-2",
                    button { r#type: "button", class: "btn btn-sm", id: "border-redraw", onclick: move |_| act(ctl, BorderAction::DrawPath(kind == PathKind::Closed)), {t("border-redraw")} }
                }
            }
        }
    }
}

/// The Unit: inline Grid or a library Capsule, its size and its editor.
#[component]
fn BorderUnitFields() -> Element {
    let ctl = use_ctl();
    let Some((design, b)) = border_state(ctl) else { return rsx! {} };
    let (ucols, urows) = b.unit.resolve(&design).map_or((1, 1), |g| (g.cols, g.cell_rows()));
    let unit_capsule = part_capsule(&design, UnitPart::Unit).map(str::to_owned);
    let grid_capsules: Vec<String> =
        design.capsule_library.iter().filter(|c| c.design.as_grid().is_some()).map(|c| c.id.clone()).collect();
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0",
            legend { class: "fieldset-legend", {t("border-unit")} }
            div { class: "flex flex-wrap items-center gap-2",
                label { class: "label", r#for: "border-unit-source", {t("border-unit-source")} }
                select {
                    id: "border-unit-source",
                    class: "select select-sm w-auto",
                    onchange: move |e| {
                        let v = e.value();
                        act(ctl, BorderAction::UnitSource(if v.is_empty() { None } else { Some(v) }));
                    },
                    option { value: "", selected: unit_capsule.is_none(), {t("border-unit-inline")} }
                    for id in grid_capsules {
                        option { key: "{id}", value: "{id}", selected: unit_capsule.as_deref() == Some(id.as_str()), {tf("border-unit-capsule", &[("id", id.clone().into())])} }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                NumField {
                    id: "border-unit-cols", label: t("border-unit-cols"), value: ucols.to_string(), step: "1", disabled: unit_capsule.is_some(),
                    on_commit: move |v: String| if let Some(c) = parse_u(&v) { act(ctl, BorderAction::UnitSize(c, urows)) },
                }
                NumField {
                    id: "border-unit-rows", label: t("border-unit-rows"), value: urows.to_string(), step: "1", disabled: unit_capsule.is_some(),
                    on_commit: move |v: String| if let Some(r) = parse_u(&v) { act(ctl, BorderAction::UnitSize(ucols, r)) },
                }
            }
            UnitEditor { part: UnitPart::Unit }
            p { class: "text-sm text-knot-muted", {t("border-unit-note")} }
            if unit_capsule.is_none() {
                div { class: "flex flex-wrap items-center gap-2",
                    button {
                        r#type: "button", class: "btn btn-sm", id: "border-unit-to-capsule",
                        onclick: move |_| ctl.act(Action::Capsule(crate::core::capsules::CapsuleAction::MakeFromUnit)),
                        {t("border-unit-to-capsule")}
                    }
                }
            }
        }
    }
}

/// The Corner style and the dedicated Corner unit's editor.
#[component]
fn BorderCornerFields() -> Element {
    let ctl = use_ctl();
    let Some((design, b)) = border_state(ctl) else { return rsx! {} };
    let corner = CornerChoice::of(&b.corner);
    let corners = b.corners(&design).map_or(0, |c| c.len());
    let dedicated = matches!(b.corner, CornerStyle::Unit(_));
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0",
            legend { class: "fieldset-legend", {t("border-corner")} }
            div { class: "flex flex-wrap items-center gap-2", role: "radiogroup", aria_label: t("border-corner"),
                for c in CornerChoice::ALL {
                    label { key: "{c.key()}", class: "label cursor-pointer gap-2",
                        input { r#type: "radio", class: "radio radio-sm", name: "border-corner", id: "border-corner-{c.key()}", checked: corner == c, onchange: move |_| act(ctl, BorderAction::Corner(c)) }
                        {t(c.label_id())}
                    }
                }
            }
            p { class: "text-sm text-knot-muted", {tf("border-corners", &[("n", corners.into())])} }
            if dedicated {
                UnitEditor { part: UnitPart::Corner }
            }
        }
    }
}

/// The fit policy, the candidates in mm, the repeat count and Fit to length.
#[component]
fn BorderFitFields() -> Element {
    let ctl = use_ctl();
    // Isolated SSR controls have no shell; interactive Fit is shell-owned.
    let fit = try_use_context::<super::wizards::FitCtl>();
    let Some((design, b)) = border_state(ctl) else { return rsx! {} };
    let rows = fit_rows(&ctl.session.read().doc.document);
    let layout = b.layout(&design).ok();
    let auto = b.repeats.is_none();
    let current = layout.as_ref().map_or(0, |l| l.repeats);
    let stretch = layout.as_ref().map_or(0.0, |l| l.mean_stretch() * 100.0);
    let (policy, tol) = match b.fit {
        FitPolicy::Stretch { tolerance } => ("stretch", tolerance * 100.0),
        FitPolicy::Spacer => ("spacer", 5.0),
        FitPolicy::Exact => ("exact", 5.0),
    };
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0",
            legend { class: "fieldset-legend", {t("border-fit")} }
            div { class: "flex flex-wrap items-center gap-2",
                label { class: "label", r#for: "border-fit-policy", {t("border-fit-policy")} }
                select {
                    id: "border-fit-policy",
                    class: "select select-sm w-auto",
                    onchange: move |e| act(ctl, BorderAction::Fit(match e.value().as_str() {
                        "spacer" => FitPolicy::Spacer,
                        "exact" => FitPolicy::Exact,
                        _ => FitPolicy::Stretch { tolerance: tol / 100.0 },
                    })),
                    for (key, id) in [("stretch", "border-fit-stretch"), ("spacer", "border-fit-spacer"), ("exact", "border-fit-exact")] {
                        option { key: "{key}", value: key, selected: policy == key, {t(id)} }
                    }
                }
                if policy == "stretch" {
                    NumField {
                        id: "border-fit-tolerance", label: t("border-fit-tolerance"), value: num(tol), step: "0.5", disabled: false,
                        on_commit: move |v: String| if let Some(x) = parse_f(&v).filter(|x| (0.0..99.0).contains(x)) { act(ctl, BorderAction::Fit(FitPolicy::Stretch { tolerance: x / 100.0 })) },
                    }
                }
            }
            p { class: "text-sm text-knot-muted", id: "border-fit-current", {tf("border-fit-current", &[("n", current.into()), ("stretch", n1(stretch).into())])} }
            ul { class: "list-none p-0 m-0 flex flex-col gap-1", role: "radiogroup", aria_label: t("border-fit-candidates"), id: "border-fit-candidates",
                li {
                    label { class: "label cursor-pointer gap-2 items-start whitespace-normal break-words",
                        input { r#type: "radio", class: "radio radio-sm shrink-0", name: "border-fit", id: "border-fit-auto", checked: auto, onchange: move |_| act(ctl, BorderAction::Repeats(None)) }
                        {t("border-fit-auto")}
                    }
                }
                for (i, r) in rows.into_iter().enumerate() {
                    li { key: "{i}",
                        label { class: "label cursor-pointer gap-2 items-start whitespace-normal break-words",
                            input {
                                r#type: "radio", class: "radio radio-sm shrink-0", name: "border-fit", id: "border-fit-{r.repeats}", "data-repeats": "{r.repeats}",
                                checked: !auto && b.repeats == Some(r.repeats),
                                onchange: move |_| act(ctl, BorderAction::Repeats(Some(r.repeats))),
                            }
                            {fit_row_text(&r)}
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                NumField {
                    id: "border-repeats", label: t("border-repeats"), value: b.repeats.map_or_else(String::new, |r| r.to_string()), step: "1", disabled: false,
                    on_commit: move |v: String| act(ctl, BorderAction::Repeats(parse_u(&v).filter(|r| *r > 0))),
                }
                button { r#type: "button", class: "btn btn-sm", id: "open-fit-length",
                    onclick: move |_| fit.expect("Fit commands require the Studio shell").open(ctl.session.peek().loads, super::wizards::Wizard::FitLength),
                    {t("fit-length-open")}
                }
            }
        }
    }
}

/// One fit candidate's text (with its spacer, if any).
fn fit_row_text(r: &crate::core::borders::FitRow) -> String {
    let mut s = tf(
        "border-fit-row",
        &[
            ("repeats", r.repeats.into()),
            ("stretch", n1(r.stretch_pct).into()),
            ("unit", n1(r.unit_mm).into()),
            ("length", n1(r.length_mm).into()),
        ],
    );
    if let Some(sp) = r.spacer_mm {
        s.push(' ');
        s.push_str(&tf("fit-length-spacer", &[("mm", format!("{}\u{a0}{}", n1(sp), t("unit-mm")).into())]));
    }
    s
}

/// The Terminations ending an open path.
#[component]
fn BorderEndFields() -> Element {
    let ctl = use_ctl();
    let Some((_, b)) = border_state(ctl) else { return rsx! {} };
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0",
            legend { class: "fieldset-legend", {t("border-ends")} }
            BorderEndRow { at_end: false, kind: b.terminations.0.clone() }
            BorderEndRow { at_end: true, kind: b.terminations.1.clone() }
            p { class: "text-sm text-knot-muted", {t("border-ends-note")} }
        }
    }
}

/// One end: its Termination kind and, for a Zoomorph, the glyph id.
#[component]
fn BorderEndRow(at_end: bool, kind: Option<TerminationKind>) -> Element {
    let ctl = use_ctl();
    let id = if at_end { "border-end-end" } else { "border-end-start" };
    let label = if at_end { t("border-end-end") } else { t("border-end-start") };
    let glyph = match &kind {
        Some(TerminationKind::Zoomorph { glyph }) => Some(glyph.clone()),
        _ => None,
    };
    let current = end_key(&kind);
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            label { class: "label", r#for: "{id}", "{label}" }
            select {
                id: "{id}",
                class: "select select-sm w-auto",
                onchange: move |e| {
                    let k = end_kinds().into_iter().find(|(key, _)| *key == e.value()).and_then(|(_, k)| k);
                    act(ctl, BorderAction::End(at_end, k));
                },
                for (key, _) in end_kinds() {
                    option { key: "{key}", value: key, selected: current == key, {t(crate::core::borders::end_label_id(key))} }
                }
            }
            if let Some(gl) = glyph {
                super::art::GlyphPicker {
                    id: format!("{id}-glyph"),
                    value: gl,
                    on_change: move |g| act(ctl, BorderAction::End(at_end, Some(TerminationKind::Zoomorph { glyph: g }))),
                }
            }
        }
    }
}

/// The path being drawn on the canvas: its points, segments and the rubber
/// band to the pointer (list mm).
#[component]
pub fn PathDrawOverlay() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let Some(d) = s.editor.path_draw.clone() else { return rsx! {} };
    let Some(cell) =
        s.editor.sites.as_deref().map(|x| x.cell_mm).or_else(|| crate::core::wizards::cell_mm(&s.doc.document))
    else {
        return rsx! {};
    };
    let o = s.editor.list_offset;
    let k = 1.0 / s.editor.viewport.scale();
    let pointer = s.editor.pointer_mm;
    drop(s);
    let pts: Vec<(f64, f64)> = d.points.iter().map(|p| (p[0] * cell + o.x, p[1] * cell + o.y)).collect();
    let mut dpath = String::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        dpath.push_str(&format!("{}{} {} ", if i == 0 { "M" } else { "L" }, num(*x), num(*y)));
    }
    let band = pts.last().copied().zip(pointer);
    let close = (d.closed && pts.len() >= 3).then(|| (pts[pts.len() - 1], pts[0]));
    rsx! {
        g { class: "path-draw", pointer_events: "none", "aria-hidden": "true",
            if !dpath.is_empty() {
                path { d: "{dpath}", fill: "none", stroke: "#b4006e", stroke_width: "2.5", vector_effect: "non-scaling-stroke" }
            }
            if let Some((a, z)) = close {
                line { x1: num(a.0), y1: num(a.1), x2: num(z.0), y2: num(z.1), stroke: "#b4006e", stroke_width: "1.5", stroke_dasharray: "2 3", vector_effect: "non-scaling-stroke" }
            }
            if let Some((a, p)) = band {
                line { x1: num(a.0), y1: num(a.1), x2: num(p.x), y2: num(p.y), stroke: "#b4006e", stroke_width: "1.5", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
            }
            for (i, (x, y)) in pts.iter().enumerate() {
                circle { key: "{i}", class: "path-point", cx: num(*x), cy: num(*y), r: num(5.0 * k), fill: if i == 0 { "#b4006e" } else { "#ffffff" }, stroke: "#b4006e", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
        }
    }
}
