//! The Style panel: Width and Gap as locale-aware
//! quantities with units, cell size, Curve family, Cusp, Colouring and
//! palettes, stroke style with its outline, background, View hints from the
//! DisplayList, and Style presets (load, save as, open file, reset). Every
//! control dispatches one [`StyleEdit`]; consecutive edits of a field within
//! 1 s coalesce into one undo entry, so a slider drag is one entry.

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_geom::{Colouring, Cusp, Palette, Quantity, Rgb, Rgba, StrokeStyle, UnitContext};
use knotwork_platform::{FileFilter, Platform};
use knotwork_render::Warning;

use super::ctl::{Ctl, use_ctl};
use super::lifecycle::{DocCtl, sleep_ms};
use crate::core::appearance::AppearanceAction;
use crate::core::quantity::{NumLocale, QtyRule, UnitChoice, convert, format_num, format_quantity, parse_quantity};
use crate::core::state::Action;
use crate::core::style_edit::{
    ColouringChoice, CuspChoice, FamilyChoice, PaletteChoice, StrokeChoice, StyleEdit, colouring_of, cusp_of,
    family_of, has_meta_offset, hex, meta_offset_of, outline_of, palette_of, parse_palette, single_colour_of,
    stroke_of, unit_context, user_preset,
};
use crate::i18n::{Arg, t, tf};

/// Style preset files (`*.style.json`).
const STYLE_FILTER: FileFilter =
    FileFilter { label: "Knotwork Style preset", extensions: &["json"], mimes: &["application/json"] };

/// The UI's number convention: the UI language's, or the Settings
/// override; the calling component re-renders when it changes.
pub fn use_num_locale() -> NumLocale {
    super::prefs::subscribe();
    crate::i18n::num_locale()
}

/// The platform from context and the lifecycle host's toasts (absent when
/// a component is rendered on its own, e.g. in SSR tests).
#[derive(Clone, Copy)]
pub struct Host {
    platform: CopyValue<Platform>,
    doc: Option<DocCtl>,
}

impl Host {
    /// The platform.
    pub fn platform(&self) -> Platform {
        self.platform.read().clone()
    }

    /// Shows a toast through the lifecycle host, if there is one.
    pub fn toast(&self, text: String, error: bool) {
        if let Some(d) = self.doc {
            d.toast(text, error);
        }
    }
}

/// See [`Host`].
pub fn use_host() -> Host {
    let platform = use_context::<Platform>();
    let doc = try_use_context::<DocCtl>();
    use_hook(move || Host { platform: CopyValue::new(platform), doc })
}

/// Dispatches a Style edit.
fn edit(ctl: super::ctl::Ctl, e: StyleEdit, loc: NumLocale) {
    ctl.act(Action::Appearance(AppearanceAction::Style(e, loc)));
}

/// `#rrggbb` of an Rgba (the colour input has no alpha).
fn hex_of(c: Rgba) -> String {
    hex(c.rgb())
}

fn rgba_of(s: &str) -> Option<Rgba> {
    Rgb::parse_hex(s).map(Rgb::opaque)
}

/// A pending preview belongs to this exact Document state, not just its value.
fn document_stamp(ctl: Option<Ctl>) -> Option<(u64, u64, u64)> {
    ctl.map(|ctl| {
        let s = ctl.session.peek();
        (s.loads, s.doc.design_rev, s.doc.style_rev)
    })
}

/// A locale-aware quantity input with a unit picker: typed text is parsed with the
/// UI locale, a unit typed
/// after the number wins over the picker, a parse error is shown inline and
/// keeps the last value. Optional live preview after 50 ms of quiet; Enter
/// and blur commit at once. Physical scale must never use a partial number.
#[component]
pub fn QuantityField(
    id: &'static str,
    label_id: &'static str,
    value: Quantity,
    rule: QtyRule,
    units: Vec<UnitChoice>,
    ctx: UnitContext,
    #[props(default = true)] live_preview: bool,
    on_change: EventHandler<Quantity>,
) -> Element {
    #[cfg(test)]
    crate::core::work_counts::record(|c| c.quantity += 1);
    let loc = use_num_locale();
    let mut text: Signal<Option<String>> = use_signal(|| None);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut generation = use_signal(|| 0u64);
    // QuantityField is also used without an editor provider (standalone forms
    // and tests). Props still reconcile those fields; the editor additionally
    // protects against adoption/undo before the next render or effect runs.
    let ctl = try_use_context::<Ctl>();
    let stamp = use_memo(move || {
        ctl.map(|ctl| {
            let s = ctl.session.read();
            (s.loads, s.doc.design_rev, s.doc.style_rev)
        })
    });
    let stamp = stamp();
    let mut model = use_hook(|| CopyValue::new((value, stamp)));
    let mut observed = use_hook(|| CopyValue::new((value, stamp)));
    let mut own_preview = use_hook(|| CopyValue::new(None));
    model.set((value, stamp));
    use_effect(use_reactive((&value, &stamp), move |current| {
        if *observed.peek() != current {
            // An echo of our own preview must not eat trailing decimals, unit
            // suffixes or further typing. Every external revision supersedes it.
            if *own_preview.peek() != Some(current) {
                generation += 1;
                // Every Break changes the stamp. Pristine controls already
                // display their props; don't schedule a second render merely
                // to clear an absent draft or error.
                if text.peek().is_some() {
                    text.set(None);
                }
                if error.peek().is_some() {
                    error.set(None);
                }
            }
            observed.set(current);
            own_preview.set(None);
        }
    }));
    let mut publish = move |q| {
        on_change.call(q);
        own_preview.set(Some((q, document_stamp(ctl))));
    };
    let unit = UnitChoice::of(value.unit);
    let shown = text().unwrap_or_else(|| format_quantity(value, loc).split(' ').next().unwrap_or("").to_string());
    let rule2 = rule.clone();
    let parse = move |s: &str| -> Result<Quantity, String> {
        parse_quantity(s, loc, &rule2, unit).map_err(|e| {
            let arg = match &e {
                crate::core::quantity::QtyError::NotANumber(s) | crate::core::quantity::QtyError::UnknownUnit(s) => {
                    s.clone()
                }
                crate::core::quantity::QtyError::UnitNotAllowed(u) => u.suffix().to_string(),
                _ => String::new(),
            };
            tf(e.message_id(), &[("input", Arg::from(arg.clone())), ("unit", Arg::from(arg))])
        })
    };
    let parse2 = parse.clone();
    let err_id = format!("{id}-err");
    let invalid = error().is_some();
    rsx! {
        // The label takes its own line: value and unit side by side fit the 15 rem panel.
        div { class: "studio-quantity-field",
            label { class: "label", r#for: "{id}", {t(label_id)} }
            input {
                id: "{id}",
                class: if invalid { "input input-sm w-20 input-error" } else { "input input-sm w-20" },
                r#type: "text",
                inputmode: "decimal",
                size: "6",
                value: "{shown}",
                aria_invalid: if invalid { "true" } else { "false" },
                aria_describedby: if invalid { err_id.clone() } else { String::new() },
                oninput: move |e| {
                    let s = e.value();
                    // Invalid input also cancels the last valid preview.
                    let g = *generation.peek() + 1;
                    generation.set(g);
                    text.set(Some(s.clone()));
                    match parse(&s) {
                        Ok(q) => {
                            error.set(None);
                            if !live_preview { return; }
                            spawn(async move {
                                sleep_ms(50).await;
                                if *generation.peek() == g
                                    && document_stamp(ctl) == stamp
                                    && *model.peek() == (value, stamp)
                                    && q != value
                                {
                                    publish(q);
                                }
                            });
                        }
                        Err(m) => error.set(Some(m)),
                    }
                },
                onchange: move |e| {
                    // Enter or blur: commit now and show the stored value.
                    let g = *generation.peek() + 1;
                    generation.set(g);
                    if document_stamp(ctl) != stamp || *model.peek() != (value, stamp) {
                        text.set(None);
                        error.set(None);
                        return;
                    }
                    match parse2(&e.value()) {
                        Ok(q) => {
                            error.set(None);
                            text.set(None);
                            if q != value {
                                publish(q);
                            }
                        }
                        Err(m) => error.set(Some(m)),
                    }
                },
                onkeydown: move |e| {
                    if (e.modifiers().ctrl() || e.modifiers().meta())
                        && matches!(super::canvas::key_name(&e.key()), Some(crate::core::state::KeyName::Char('e' | 'p')))
                    {
                        return;
                    }
                    e.stop_propagation();
                    if e.key() == Key::Escape && text.peek().is_some() {
                        // Consume the draft revert before the document-level
                        // Escape fallback can dismiss the whole inspector.
                        e.prevent_default();
                        generation += 1;
                        text.set(None);
                        error.set(None);
                    }
                },
            }
            select {
                class: "select select-sm w-auto",
                aria_label: tf("qty-unit-of", &[("field", Arg::from(t(label_id)))]),
                onchange: move |e| {
                    generation += 1;
                    if document_stamp(ctl) != stamp || *model.peek() != (value, stamp) {
                        return;
                    }
                    if let Some(u) = UnitChoice::from_key(&e.value())
                        && let Some(q) = convert(value, u, &ctx)
                    {
                        text.set(None);
                        error.set(None);
                        publish(q);
                    }
                },
                for u in units.iter().copied() {
                    option { key: "{u.key()}", value: u.key(), selected: Some(u) == unit, {t(u.label_id())} }
                }
            }
            if let Some(m) = error() {
                p { id: "{err_id}", class: "text-sm text-error m-0 w-full", role: "alert",
                    onmounted: move |_| {
                        // Keep focus on the input. Scroll just the sheet, not
                        // the surrounding work area or the canvas.
                        let field = serde_json::Value::String(id.into());
                        let _ = document::eval(&format!(r#"
                            requestAnimationFrame(() => {{
                                const input = document.getElementById({field});
                                const group = input?.closest('.studio-quantity-field');
                                const panel = group?.closest('.studio-inspector-body');
                                if (!panel || !group.contains(document.activeElement)) return;
                                const box = group.getBoundingClientRect(), view = panel.getBoundingClientRect();
                                if (box.bottom > view.bottom)
                                    panel.scrollTop += Math.min(box.bottom - view.bottom + 5, input.getBoundingClientRect().top - view.top - 5);
                            }});
                            return true;
                        "#));
                    },
                    "{m} " {t("qty-kept")}
                }
            }
        }
    }
}

/// A `<select>` over a keyed choice list.
pub(crate) fn choice_select<C: Copy + PartialEq + 'static>(
    id: &'static str,
    label_id: &'static str,
    all: &'static [C],
    current: C,
    key: fn(C) -> &'static str,
    label: fn(C) -> &'static str,
    from_key: fn(&str) -> Option<C>,
    skip: Option<C>,
    mut on: impl FnMut(C) + 'static,
) -> Element {
    rsx! {
        div { class: "studio-choice-field",
            label { class: "label", r#for: "{id}", {t(label_id)} }
            select {
                id: "{id}",
                class: "select select-sm w-full",
                onchange: move |e| {
                    if let Some(c) = from_key(&e.value()) {
                        on(c);
                    }
                },
                for c in all.iter().copied().filter(|c| Some(*c) != skip || *c == current) {
                    option { key: "{key(c)}", value: key(c), selected: c == current, {t(label(c))} }
                }
            }
        }
    }
}

/// Complete Style controls, kept mounted across Studio category changes.
/// The shell keys this body by Session.loads on successful Document adoption.
#[component]
pub fn StyleContents(#[props(default = true)] active: bool) -> Element {
    #[cfg(test)]
    crate::core::work_counts::record(|c| c.style += 1);
    let ctl = use_ctl();
    let loc = use_num_locale();
    let inputs = use_memo(move || {
        let s = ctl.session.read();
        (s.doc.document.style.clone(), s.doc.grid().is_some(), s.is_free())
    });
    let (style, is_grid, is_free) = inputs();
    let ctx = unit_context(&style);
    // The empty space between two parallel runs of a Grid: cell/√2 apart on
    // the Pivots, `2·min(t, 1 − t)` of that with the crossings slid to `t` of
    // their cell edges, less the Width.
    let slide_t = if style.slide.is_finite() {
        let t = style.slide.clamp(knotwork_geom::GRID_SLIDE_MIN, 1.0 - knotwork_geom::GRID_SLIDE_MIN);
        t.min(1.0 - t)
    } else {
        0.5
    };
    let space_between_runs = is_grid
        .then(|| convert(style.width, UnitChoice::Cell, &ctx))
        .flatten()
        .map(|q| 2.0 * slide_t * core::f64::consts::FRAC_1_SQRT_2 - q.value);
    let family = family_of(&style);
    // The turn offset: Auto, or a fraction of the edge on a slider.
    // Auto's own value is shown so the slider starts where the drawing is.
    let meta_offset = meta_offset_of(&style);
    let meta_auto_value = if family == FamilyChoice::Biarc { 1.0 - core::f64::consts::FRAC_1_SQRT_2 } else { 0.25 };
    // The crossing slide: along the cell edge from the even-parity
    // Dot on a Grid (a motif control: ½ is the Pivot), along the edge on a
    // Free graph; nothing to slide on the other Sources.
    let slide_range = {
        if is_grid {
            Some((knotwork_geom::GRID_SLIDE_MIN, 1.0 - knotwork_geom::GRID_SLIDE_MIN))
        } else if is_free {
            Some((0.05, 0.95))
        } else {
            None
        }
    };
    let slide = if style.slide.is_finite() { style.slide.clamp(0.05, 0.95) } else { 0.5 };
    let cusp = cusp_of(&style);
    let colouring = colouring_of(&style);
    let palette = palette_of(&style);
    let stroke = stroke_of(&style);
    let outline = outline_of(&style);
    let single = single_colour_of(&style);
    let width_slider = convert(style.width, UnitChoice::Cell, &ctx).map(|q| q.value);
    let width_unit = UnitChoice::of(style.width.unit).unwrap_or(UnitChoice::Cell);
    rsx! {
        div { class: "flex flex-col gap-2 min-w-0 text-sm",
            // The selected Strand's colour and orphaned overrides.
            super::layers::StrandInspector {}
            section { class: "style-whole-scope min-w-0", aria_labelledby: "ux-style-whole-heading",
            h3 { id: "ux-style-whole-heading", class: "text-base font-semibold m-0", {t("ux-style-whole")} }
            p { class: "text-sm text-knot-muted my-1", {t("ux-style-whole-hint")} }
            div { class: "flex flex-col gap-2",
                QuantityField {
                    id: "style-width",
                    label_id: "style-width",
                    value: style.width,
                    rule: QtyRule::width(UnitChoice::Cell),
                    units: vec![UnitChoice::Cell, UnitChoice::Mm, UnitChoice::In, UnitChoice::Stitch],
                    ctx,
                    on_change: move |q| edit(ctl, StyleEdit::Width(q), loc),
                }
                if let Some(v) = width_slider {
                    div { class: "flex items-center gap-2",
                        input {
                            r#type: "range",
                            class: "range range-sm range-primary flex-1 min-w-0",
                            aria_label: t("style-width"),
                            min: "0.05",
                            max: "0.6",
                            step: "0.01",
                            value: "{v}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>()
                                    && let Some(q) = convert(Quantity::cell(v), width_unit, &ctx)
                                {
                                    edit(ctl, StyleEdit::Width(q), loc);
                                }
                            },
                        }
                        span { class: "text-sm text-knot-muted whitespace-nowrap", "{format_num(v, 2, loc)} " {t("unit-cell")} }
                    }
                }
                if let Some(sp) = space_between_runs {
                    p { class: "text-sm text-knot-muted my-0", "data-testid": "space-between-runs",
                        if sp > 0.005 {
                            {tf("style-space-between-runs", &[("value", Arg::from(format_num(sp, 2, loc)))])}
                        } else {
                            {t("style-space-between-runs-none")}
                        }
                    }
                }
                QuantityField {
                    id: "style-gap",
                    label_id: "style-gap",
                    value: style.gap,
                    rule: QtyRule::gap(UnitChoice::Width),
                    units: vec![UnitChoice::Width, UnitChoice::Mm, UnitChoice::In, UnitChoice::Stitch],
                    ctx,
                    on_change: move |q| edit(ctl, StyleEdit::Gap(q), loc),
                }
                QuantityField {
                    id: "style-cell",
                    live_preview: false,
                    label_id: "style-cell",
                    value: style.cell,
                    rule: QtyRule::length(UnitChoice::Mm),
                    units: vec![UnitChoice::Mm, UnitChoice::In],
                    ctx,
                    on_change: move |q| edit(ctl, StyleEdit::Cell(q), loc),
                }
                PresetRow {}
                details { id: "studio-curves-section", class: "studio-form-section",
                    summary { class: "style-summary cursor-pointer font-semibold py-2",
                        span { {t("style-family")} }
                        span { class: "style-summary-value", "{t(family.label_id())} · {t(cusp.label_id())}" }
                    }
                {choice_select("style-family", "style-family", FamilyChoice::ALL, family, FamilyChoice::key, FamilyChoice::label_id, FamilyChoice::from_key, None, move |c| edit(ctl, StyleEdit::Family(c), loc))}
                if has_meta_offset(&style) {
                    div { class: "studio-slider-field", "data-testid": "style-meta-offset",
                        div { class: "flex flex-wrap items-center gap-2",
                            label { class: "label", r#for: "style-meta-offset", title: t("style-meta-offset-hint"), {t("style-meta-offset")} }
                            label { class: "label cursor-pointer gap-2 ms-auto",
                                input {
                                    id: "style-meta-offset-auto",
                                    r#type: "checkbox",
                                    class: "checkbox checkbox-sm",
                                    checked: meta_offset.is_none(),
                                    onchange: move |e| {
                                        let v = if e.checked() { None } else { Some(meta_auto_value) };
                                        edit(ctl, StyleEdit::MetaOffset(v), loc);
                                    },
                                }
                                {t("style-meta-offset-auto")}
                            }
                        }
                        div { class: "studio-slider-row",
                            input {
                                id: "style-meta-offset",
                                r#type: "range",
                                class: "range range-sm range-primary flex-1 min-w-0",
                                aria_label: t("style-meta-offset"),
                                min: "0.05",
                                max: "0.45",
                                step: "0.01",
                                value: "{meta_offset.unwrap_or(meta_auto_value)}",
                                disabled: meta_offset.is_none(),
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        edit(ctl, StyleEdit::MetaOffset(Some(v)), loc);
                                    }
                                },
                            }
                            span { class: "text-sm text-knot-muted whitespace-nowrap", "{format_num(meta_offset.unwrap_or(meta_auto_value), 2, loc)} " {t("unit-edge")} }
                        }
                    }
                }
                if let Some((lo, hi)) = slide_range {
                    div { class: "studio-slider-field", "data-testid": "style-slide",
                        label { class: "label", r#for: "style-slide", title: t("style-slide-hint"), {t("style-slide")} }
                        div { class: "studio-slider-row",
                            input {
                                id: "style-slide",
                                r#type: "range",
                                class: "range range-sm range-primary flex-1 min-w-0",
                                aria_label: t("style-slide"),
                                min: "{lo}",
                                max: "{hi}",
                                step: "0.01",
                                value: "{slide}",
                                list: "style-slide-ticks",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        edit(ctl, StyleEdit::Slide(v), loc);
                                    }
                                },
                            }
                            datalist { id: "style-slide-ticks", option { value: "0.5" } }
                            span { class: "text-sm text-knot-muted whitespace-nowrap", "{format_num(slide, 2, loc)} " {t("unit-edge")} }
                        }
                    }
                }
                {choice_select("style-cusp", "style-cusp", CuspChoice::ALL, cusp, CuspChoice::key, CuspChoice::label_id, CuspChoice::from_key, None, move |c| edit(ctl, StyleEdit::Cusp(c), loc))}
                if let Cusp::Round { r } = style.cusp {
                    QuantityField {
                        id: "style-cusp-radius",
                        label_id: "style-cusp-radius",
                        value: r,
                        rule: QtyRule { allowed: vec![UnitChoice::Cell, UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In], default_unit: Some(UnitChoice::Cell), positive: true },
                        units: vec![UnitChoice::Cell, UnitChoice::Mm, UnitChoice::In],
                        ctx,
                        on_change: move |q| edit(ctl, StyleEdit::CuspRadius(q), loc),
                    }
                }
                if let Cusp::Polygonal { n } = style.cusp {
                    div { class: "flex flex-wrap items-center gap-2",
                        label { class: "label", r#for: "style-cusp-segments", {t("style-cusp-segments")} }
                        input {
                            id: "style-cusp-segments",
                            class: "input input-sm w-16",
                            r#type: "number",
                            min: "2",
                            max: "12",
                            value: "{n}",
                            onchange: move |e| {
                                if let Ok(v) = e.value().trim().parse::<u8>() {
                                    edit(ctl, StyleEdit::CuspSegments(v), loc);
                                }
                            },
                            onkeydown: move |e| e.stop_propagation(),
                        }
                    }
                }
                }
                {choice_select("style-colouring", "style-colouring", ColouringChoice::ALL, colouring, ColouringChoice::key, ColouringChoice::label_id, ColouringChoice::from_key, Some(ColouringChoice::Custom), move |c| edit(ctl, StyleEdit::Colouring(c), loc))}
                if matches!(style.colouring, Colouring::Single(_) | Colouring::Region { .. }) {
                    div { class: "flex flex-wrap items-center gap-2",
                        label { class: "label", r#for: "style-colour", {t("style-colour")} }
                        input {
                            id: "style-colour",
                            class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                            r#type: "color",
                            value: hex_of(single),
                            oninput: move |e| {
                                if let Some(c) = rgba_of(&e.value()) {
                                    edit(ctl, StyleEdit::SingleColour(c), loc);
                                }
                            },
                        }
                    }
                }
                if let Colouring::Region { a, b, .. } = style.colouring {
                    div { class: "flex flex-wrap items-center gap-2",
                        span { class: "label", {t("style-region-colours")} }
                        input {
                            r#type: "color",
                            class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                            aria_label: "{t(\"style-region-colours\")} 1",
                            value: hex_of(a),
                            oninput: move |e| {
                                if let Some(c) = rgba_of(&e.value()) {
                                    edit(ctl, StyleEdit::RegionColours(c, b), loc);
                                }
                            },
                        }
                        input {
                            r#type: "color",
                            class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                            aria_label: "{t(\"style-region-colours\")} 2",
                            value: hex_of(b),
                            oninput: move |e| {
                                if let Some(c) = rgba_of(&e.value()) {
                                    edit(ctl, StyleEdit::RegionColours(a, c), loc);
                                }
                            },
                        }
                    }
                }
                if matches!(style.colouring, Colouring::PerStrand { .. } | Colouring::PerBraid) {
                    {choice_select("style-palette", "style-palette", PaletteChoice::ALL, palette, PaletteChoice::key, PaletteChoice::label_id, PaletteChoice::from_key, None, move |c| edit(ctl, StyleEdit::Palette(c), loc))}
                    if palette == PaletteChoice::Custom {
                        CustomPaletteEditor {}
                    } else {
                        div { class: "flex flex-wrap gap-0.5", aria_hidden: "true",
                            for (i, c) in knotwork_render::palette_colours(&style.palette).iter().enumerate() {
                                span { key: "{i}", class: "size-5 rounded-field border border-knot-control", style: "background:{hex(*c)}" }
                            }
                        }
                    }
                }
                details { id: "studio-stroke-section", class: "studio-form-section",
                    summary { class: "style-summary cursor-pointer font-semibold py-2",
                        span { {t("style-stroke")} }
                        span { class: "style-summary-value",
                            if stroke == StrokeChoice::Ribbon && outline.is_none() { {t("ux-style-ribbon-plain")} }
                            else { {t(stroke.label_id())} }
                        }
                    }
                {choice_select("style-stroke", "style-stroke", StrokeChoice::ALL, stroke, StrokeChoice::key, StrokeChoice::label_id, StrokeChoice::from_key, None, move |c| edit(ctl, StyleEdit::Stroke(c), loc))}
                if let StrokeStyle::Ribbon { outline: o } = &style.stroke {
                    label { class: "label flex cursor-pointer gap-2",
                        input {
                            r#type: "checkbox",
                            class: "checkbox checkbox-sm",
                            checked: o.is_some(),
                            onchange: move |e| edit(ctl, StyleEdit::OutlineOn(e.checked()), loc),
                        }
                        {t("style-outline")}
                    }
                }
                if let Some(k) = outline {
                    QuantityField {
                        id: "style-outline-width",
                        label_id: "style-outline-width",
                        value: k.width,
                        rule: QtyRule { allowed: vec![UnitChoice::Width, UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In], default_unit: Some(UnitChoice::Width), positive: true },
                        units: vec![UnitChoice::Width, UnitChoice::Mm, UnitChoice::In],
                        ctx,
                        on_change: move |q| edit(ctl, StyleEdit::OutlineWidth(q), loc),
                    }
                    if let knotwork_geom::Paint::Colour(c) = k.colour {
                        div { class: "studio-field-grid",
                            label { class: "label", r#for: "style-outline-colour", {t("style-outline-colour")} }
                            input {
                                id: "style-outline-colour",
                                class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                                r#type: "color",
                                value: hex_of(c),
                                oninput: move |e| {
                                    if let Some(c) = rgba_of(&e.value()) {
                                        edit(ctl, StyleEdit::OutlineColour(c), loc);
                                    }
                                },
                            }
                        }
                    }
                }
                if let StrokeStyle::Centreline { width_mm } = style.stroke {
                    div { class: "flex flex-wrap items-center gap-2",
                        label { class: "label", r#for: "style-line-width", {t("style-line-width")} }
                        input {
                            id: "style-line-width",
                            class: "input input-sm w-20",
                            r#type: "text",
                            inputmode: "decimal",
                            size: "5",
                            value: format_num(width_mm, 3, loc),
                            onchange: move |e| {
                                if let Some(v) = crate::core::quantity::parse_number(&e.value(), loc) {
                                    edit(ctl, StyleEdit::LineWidth(v), loc);
                                }
                            },
                            onkeydown: move |e| e.stop_propagation(),
                        }
                    }
                }
                }
                section { id: "ux-style-background-section", class: "studio-stacked-field studio-form-section", aria_labelledby: "ux-style-background-heading",
                    h4 { id: "ux-style-background-heading", class: "font-semibold my-1", {t("style-background")} }
                    div { class: "studio-form-actions",
                    label { class: "label cursor-pointer gap-2",
                        input {
                            r#type: "checkbox",
                            class: "checkbox checkbox-sm",
                            checked: style.background.is_none(),
                            onchange: move |e| {
                                let b = if e.checked() { None } else { Some(Rgba::WHITE) };
                                edit(ctl, StyleEdit::Background(b), loc);
                            },
                        }
                        {t("style-transparent")}
                    }
                        input {
                            r#type: "color",
                            class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                            aria_label: t("style-background"),
                            value: hex_of(style.background.unwrap_or(Rgba::WHITE)),
                            disabled: style.background.is_none(),
                            oninput: move |e| {
                                if let Some(c) = rgba_of(&e.value()) {
                                    edit(ctl, StyleEdit::Background(Some(c)), loc);
                                }
                            },
                        }
                    }
                if style.background.is_none() {
                    p { class: "text-sm text-warning my-1", {t("hint-transparent-true")} }
                }
                }
                StyleWarnings { active }
            }
            // --- Art --- tool-aware warnings (K01) for the chosen Tool.
            super::fab_export::ToolWarnings {}
            details { id: "studio-art-section",
                summary { class: "style-summary cursor-pointer font-semibold py-2",
                    span { {t("style-art")} }
                    span { class: "style-summary-value", {super::art::art_summary(&style)} }
                }
                super::art::ArtControls {}
            }
            details { id: "studio-effects-section",
                summary { class: "style-summary cursor-pointer font-semibold py-2",
                    span { {t("style-effects")} }
                    span { class: "style-summary-value", {super::art::effects_summary(&style)} }
                }
                super::art::EffectsControls {}
            }
            }
        }
    }
}

/// Palette operations read the current Style at dispatch time, so rapid native
/// colour input events cannot overwrite a neighbouring swatch's latest edit.
#[derive(Clone, Copy)]
enum PaletteChange {
    Set(usize, Rgb),
    Add,
    Remove(usize),
    Move(usize, usize),
}

impl PaletteChange {
    fn apply(self, colours: &mut Vec<Rgb>) {
        match self {
            Self::Set(i, c) => {
                if let Some(slot) = colours.get_mut(i) {
                    *slot = c;
                }
            }
            Self::Add => colours.push(colours.last().copied().unwrap_or(Rgb(0, 0, 0))),
            Self::Remove(i) if colours.len() > 1 && i < colours.len() => {
                colours.remove(i);
            }
            Self::Move(i, j) if i < colours.len() && j < colours.len() => colours.swap(i, j),
            _ => {}
        }
    }
}

fn change_palette(ctl: Ctl, loc: NumLocale, change: PaletteChange) {
    let Palette::Custom(mut colours) = ctl.session.peek().doc.document.style.palette.clone() else { return };
    change.apply(&mut colours);
    edit(ctl, StyleEdit::CustomPalette(colours), loc);
}

/// Native swatches for discovery, precise hex fields, and a retained advanced
/// list editor for pasting a complete palette. All use the existing StyleEdit.
#[component]
fn CustomPaletteEditor() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let s = ctl.session.read();
    let colours = match &s.doc.document.style.palette {
        Palette::Custom(v) => v.clone(),
        _ => Vec::new(),
    };
    let stamp = (s.loads, s.doc.design_rev, s.doc.style_rev);
    drop(s);
    let mut text: Signal<Option<String>> = use_signal(|| None);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    use_effect(use_reactive((&stamp,), move |_| {
        text.set(None);
        error.set(None);
    }));
    let shown = text().unwrap_or_else(|| colours.iter().map(|c| hex(*c)).collect::<Vec<_>>().join(" "));
    rsx! {
        div { class: "style-palette-editor @container/palette grid gap-2 min-w-0", role: "group", aria_label: t("style-custom-palette"),
            p { class: "text-sm text-knot-muted my-1", {t("ux-style-palette-hint")} }
            for (i, colour) in colours.iter().copied().enumerate() {
                PaletteSwatch { key: "{i}", index: i, colour, count: colours.len(), stamp }
            }
            button { r#type: "button", class: "btn btn-sm justify-self-start", onclick: move |_| change_palette(ctl, loc, PaletteChange::Add), {t("ux-style-palette-add")} }
            details { class: "studio-form-section",
                summary { class: "cursor-pointer py-2", {t("ux-style-palette-advanced")} }
                label { class: "label", r#for: "style-custom-palette", {t("style-custom-palette")} }
                textarea {
                    id: "style-custom-palette", class: "textarea textarea-sm w-full", rows: "3",
                    spellcheck: "false", value: "{shown}",
                    placeholder: t("style-custom-palette.hint"),
                    aria_invalid: if error().is_some() { "true" } else { "false" },
                    aria_describedby: "ux-style-palette-help ux-style-palette-error",
                    oninput: move |e| text.set(Some(e.value())),
                    onchange: move |e| {
                        if document_stamp(Some(ctl)) != Some(stamp) { return; }
                        match parse_palette(&e.value()) {
                            Ok(v) => {
                                error.set(None);
                                text.set(None);
                                edit(ctl, StyleEdit::CustomPalette(v), loc);
                            }
                            Err(bad) => error.set(Some(tf("style-custom-palette.error", &[("input", bad.into())]))),
                        }
                    },
                    onkeydown: move |e| {
                        e.stop_propagation();
                        if e.key() == Key::Escape { text.set(None); error.set(None); }
                    },
                }
                p { id: "ux-style-palette-help", class: "text-xs text-knot-muted my-1", {t("style-custom-palette.hint")} }
                p { id: "ux-style-palette-error", class: "text-sm text-error m-0", role: "alert", {error().unwrap_or_default()} }
            }
        }
    }
}

#[component]
fn PaletteSwatch(index: usize, colour: Rgb, count: usize, stamp: (u64, u64, u64)) -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let mut text: Signal<Option<String>> = use_signal(|| None);
    let mut invalid = use_signal(|| false);
    use_effect(use_reactive((&stamp, &colour), move |_| {
        text.set(None);
        invalid.set(false);
    }));
    let id = format!("style-palette-hex-{index}");
    let err_id = format!("{id}-error");
    let label = tf("ux-style-palette-colour", &[("n", (index + 1).into())]);
    rsx! {
        div { class: "style-palette-row",
            label { class: "col-span-full text-xs text-knot-muted", r#for: "{id}", "{label}" }
            div { class: "style-palette-inputs flex items-center gap-1 min-w-0",
                input {
                    r#type: "color", class: "style-palette-swatch size-8 shrink-0 p-0.5 border border-knot-control rounded-field bg-base-100 cursor-pointer", aria_label: "{label}", value: hex(colour),
                    oninput: move |e| {
                        if let Some(c) = Rgb::parse_hex(&e.value()) { change_palette(ctl, loc, PaletteChange::Set(index, c)); }
                    },
                }
                input {
                    id: "{id}", r#type: "text", class: "input input-sm style-palette-hex w-full min-w-0 px-1 font-mono",
                    aria_label: "{label} (#rrggbb)",
                    value: text().unwrap_or_else(|| hex(colour)), spellcheck: "false", maxlength: "7",
                    aria_invalid: if invalid() { "true" } else { "false" },
                    aria_describedby: if invalid() { err_id.clone() } else { String::new() },
                    oninput: move |e| { text.set(Some(e.value())); invalid.set(false); },
                    onchange: move |e| {
                        if document_stamp(Some(ctl)) != Some(stamp) { return; }
                        if let Some(c) = Rgb::parse_hex(e.value().trim()) {
                            text.set(None);
                            invalid.set(false);
                            change_palette(ctl, loc, PaletteChange::Set(index, c));
                        } else { invalid.set(true); }
                    },
                    onkeydown: move |e| {
                        e.stop_propagation();
                        if e.key() == Key::Escape { text.set(None); invalid.set(false); }
                    },
                }
            }
            div { class: "style-palette-actions",
                button {
                    r#type: "button", class: "btn btn-xs", disabled: index == 0,
                    aria_label: tf("ux-style-palette-earlier", &[("n", (index + 1).into())]),
                    title: tf("ux-style-palette-earlier", &[("n", (index + 1).into())]),
                    onclick: move |_| change_palette(ctl, loc, PaletteChange::Move(index, index.saturating_sub(1))),
                    span { aria_hidden: "true", "↑" }
                }
                button {
                    r#type: "button", class: "btn btn-xs", disabled: index + 1 >= count,
                    aria_label: tf("ux-style-palette-later", &[("n", (index + 1).into())]),
                    title: tf("ux-style-palette-later", &[("n", (index + 1).into())]),
                    onclick: move |_| change_palette(ctl, loc, PaletteChange::Move(index, index + 1)),
                    span { aria_hidden: "true", "↓" }
                }
                button {
                    r#type: "button", class: "btn btn-xs", disabled: count <= 1,
                    aria_label: tf("ux-style-palette-remove", &[("n", (index + 1).into())]),
                    title: tf("ux-style-palette-remove", &[("n", (index + 1).into())]),
                    onclick: move |_| change_palette(ctl, loc, PaletteChange::Remove(index)),
                    lucide::X { ..super::icons::icon_props() }
                }
            }
            if invalid() {
                p { id: "{err_id}", class: "col-span-full text-sm text-error m-0", role: "alert", {t("ux-style-palette-hex-error")} }
            }
        }
    }
}

/// Derivation progress must not rerender every retained Style control. Only
/// this leaf subscribes to the derived warnings, and inactive Style needs no
/// subscription at all. The controls (and their draft state) stay mounted.
#[component]
fn StyleWarnings(active: bool) -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let warnings = use_memo(use_reactive((&active,), move |(active,)| {
        if !active {
            return (Vec::new(), Vec::new());
        }
        let d = ctl.derived.read();
        (
            d.lists.as_ref().map(|l| l.main.list.header().warnings.clone()).unwrap_or_default(),
            d.scene.as_ref().map(|s| s.warnings.clone()).unwrap_or_default(),
        )
    }));
    let warnings = warnings.read();
    rsx! {
        for (i, h) in warnings.1.iter().filter_map(|w| geometry_hint(w, loc)).enumerate() {
            p { key: "g{i}", class: "text-sm text-warning my-1", role: "status", "data-testid": "hint-gap-overlap", "{h}" }
        }
        for (i, w) in warnings.0.iter().enumerate() {
            p { key: "{i}", class: "text-sm text-warning my-1", role: "status", {warning_text(w, loc)} }
        }
    }
}

/// The Style panel's hint for a geometry warning the Style can fix, with the
/// numbers to aim for; None for
/// the rest.
pub fn geometry_hint(w: &knotwork_geom::Warning, loc: NumLocale) -> Option<String> {
    use knotwork_geom::Warning as G;
    match w {
        G::GapOverlap { width_mm, gap_mm, outline_mm, limit_mm, cell_mm } => {
            let c = cell_mm.max(1e-9);
            Some(tf(
                "hint-gap-overlap",
                &[
                    ("sum", Arg::from(format_num((0.5 * width_mm + gap_mm + outline_mm) / c, 2, loc))),
                    ("limit", Arg::from(format_num(limit_mm / c, 2, loc))),
                    ("room", Arg::from(format_num((limit_mm - 0.5 * width_mm).max(0.0) / c, 2, loc))),
                ],
            ))
        }
        G::WallOverlap { width_mm, outline_mm, spacing_mm, cell_mm } => Some(tf(
            "hint-wall-overlap",
            &[
                ("spacing", Arg::from(format_num(spacing_mm / cell_mm.max(1e-9), 2, loc))),
                ("offset", Arg::from(format_num((width_mm + 2.0 * outline_mm) / (2.0 * cell_mm.max(1e-9)), 2, loc))),
            ],
        )),
        _ => None,
    }
}

/// A DisplayList warning as an inline hint.
pub fn warning_text(w: &Warning, loc: NumLocale) -> String {
    match w {
        Warning::PaletteExhausted { needed, available } => {
            tf("hint-palette-exhausted", &[("strands", Arg::from(*needed)), ("colours", Arg::from(*available))])
        }
        Warning::LowContrast { ratio, .. } => {
            tf("hint-low-contrast", &[("ratio", Arg::from(format_num(*ratio, 1, loc)))])
        }
        Warning::ModeForced { reason } => tf("hint-mode-forced", &[("reason", Arg::from(reason.clone()))]),
        Warning::OrphanOverride { .. } => t("hint-orphan-override"),
        Warning::NoRegionGeometry => t("hint-no-region-geometry"),
    }
}

/// Load a bundled or pack preset, open a preset file, save the Style as a preset,
/// reset to the default Style.
#[component]
fn PresetRow() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let doc = use_host();
    let bundled = use_hook(knotwork_format::presets::bundled_styles);
    // The bundled Styles, then those of the loaded Pattern packs (a pack's
    // preset with a bundled id shadows it).
    let packs = try_use_context::<super::packs::PacksCtl>();
    let mut presets = bundled.clone();
    if let Some(p) = packs {
        for s in p.set.read().style_presets() {
            presets.retain(|x| x.id != s.id);
            presets.push(s.clone());
        }
    }
    let mut chosen: Signal<String> = use_signal(String::new);
    let mut naming: Signal<Option<String>> = use_signal(|| None);
    let presets2 = presets.clone();
    let load = move |_| {
        let id = chosen.peek().clone();
        if let Some(p) = presets2.iter().find(|p| p.id == id) {
            edit(ctl, StyleEdit::Preset { name: p.name.clone(), style: Box::new(p.values.clone()) }, loc);
        }
    };
    let open_file = move |_| {
        let platform = doc.platform();
        spawn(async move {
            match platform.store.import_file(&STYLE_FILTER).await {
                Ok(Some(f)) => match knotwork_format::presets::parse_style(&f.bytes) {
                    Ok(p) => edit(ctl, StyleEdit::Preset { name: p.name.clone(), style: Box::new(p.values) }, loc),
                    Err(e) => doc.toast(tf("style-preset-bad", &[("msg", e.to_string().into())]), true),
                },
                Ok(None) | Err(knotwork_platform::Error::Cancelled) => {}
                Err(e) => doc.toast(tf("style-preset-bad", &[("msg", e.to_string().into())]), true),
            }
        });
    };
    let mut save = move || {
        let Some(name) = naming.peek().clone() else { return };
        naming.set(None);
        let preset = user_preset(&name, &ctl.session.peek().doc.document.style);
        let platform = doc.platform();
        spawn(async move {
            let bytes = match knotwork_format::presets::write_style(&preset) {
                Ok(b) => b,
                Err(e) => return doc.toast(e.to_string(), true),
            };
            let file = format!("{}.style.json", preset.id.trim_start_matches("user."));
            match platform.store.export(&file, "application/json", &bytes).await {
                Ok(knotwork_platform::ExportOutcome::Cancelled) | Err(knotwork_platform::Error::Cancelled) => {}
                Ok(_) => doc.toast(tf("style-preset-saved", &[("name", preset.name.clone().into())]), false),
                Err(e) => doc.toast(e.to_string(), true),
            }
        });
    };
    rsx! {
        section { id: "studio-presets-section", class: "studio-form-section mt-3 text-sm", aria_labelledby: "ux-style-preset-heading",
            h4 { id: "ux-style-preset-heading", class: "font-semibold my-1", {t("style-preset")} }
            div { class: "studio-choice-action",
                select {
                    class: "select select-sm w-full min-w-0",
                    aria_label: t("style-preset"),
                    onchange: move |e| chosen.set(e.value()),
                    option { value: "", {t("style-preset-choose")} }
                    for p in presets.iter() {
                        option { key: "{p.id}", value: "{p.id}", "{p.name}" }
                    }
                }
                button { r#type: "button", class: "btn btn-sm", disabled: chosen().is_empty(), onclick: load, {t("style-preset-load")} }
            }
            details {
                summary { class: "cursor-pointer py-2 text-knot-muted", {t("style-preset-manage")} }
                div { class: "studio-form-actions",
                    button { r#type: "button", class: "btn btn-sm", onclick: open_file, {t("style-preset-open")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| naming.set(Some(String::new())), {t("style-preset-save")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| edit(ctl, StyleEdit::Reset, loc), {t("style-preset-reset")} }
                }
            }
            if let Some(name) = naming() {
                div { class: "flex flex-wrap items-center gap-2",
                    label { class: "label", r#for: "preset-name", {t("style-preset-name")} }
                    input {
                        id: "preset-name",
                        class: "input input-sm w-full",
                        r#type: "text",
                        value: "{name}",
                        oninput: move |e| naming.set(Some(e.value())),
                        onkeydown: move |e| {
                            e.stop_propagation();
                            if e.key() == Key::Enter {
                                save();
                            } else if e.key() == Key::Escape {
                                naming.set(None);
                            }
                        },
                    }
                    button { r#type: "button", class: "btn btn-xs btn-primary", onclick: move |_| save(), {t("style-preset-save")} }
                }
            }
        }
    }
}

#[cfg(test)]
mod palette_tests {
    use super::*;
    use crate::core::state::Session;

    #[test]
    fn pristine_quantity_fields_render_once_per_break_revision() {
        use std::{cell::RefCell, rc::Rc};
        fn root(out: Rc<RefCell<Option<Ctl>>>) -> Element {
            let ctl = use_context_provider(|| {
                Ctl::new(Session::new(knotwork_format::Document::new(
                    knotwork_core::Design::grid(knotwork_core::GridSource::new(20, 20)),
                    knotwork_geom::Style::default(),
                )))
            });
            *out.borrow_mut() = Some(ctl);
            rsx! {
                QuantityField {
                    id: "test-width", label_id: "style-width",
                    value: Quantity::cell(0.3), rule: QtyRule::width(UnitChoice::Cell),
                    units: vec![UnitChoice::Cell, UnitChoice::Mm], ctx: UnitContext::default(),
                    on_change: move |_| {},
                }
            }
        }
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, out.clone());
        dom.rebuild_in_place();
        let ctl = out.borrow().unwrap();
        let flush = |dom: &mut VirtualDom| {
            for _ in 0..4 {
                dom.process_events();
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
            }
        };
        flush(&mut dom);
        for _ in 0..3 {
            crate::core::work_counts::take();
            dom.in_runtime(|| assert!(ctl.key(crate::core::state::KeyName::Enter, Default::default())));
            flush(&mut dom);
            assert_eq!(crate::core::work_counts::take().quantity, 1);
            dom.in_runtime(|| ctl.derived.peek().trash.borrow_mut().collect(usize::MAX));
        }
    }

    #[test]
    fn palette_locales_parse_and_format_accessible_action_names() {
        for (lang, source) in [
            ("en", include_str!("../../locales/en/ux-style.ftl")),
            ("hu", include_str!("../../locales/hu/ux-style.ftl")),
        ] {
            let resource = fluent_bundle::FluentResource::try_new(source.to_string()).expect("valid Style messages");
            let mut bundle = fluent_bundle::FluentBundle::new(vec![lang.parse().unwrap()]);
            bundle.add_resource(resource).unwrap();
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("n", 2);
            for id in [
                "ux-style-palette-colour",
                "ux-style-palette-earlier",
                "ux-style-palette-later",
                "ux-style-palette-remove",
            ] {
                let mut errors = Vec::new();
                let pattern = bundle.get_message(id).unwrap().value().unwrap();
                let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
                assert!(errors.is_empty(), "{lang}/{id}: {errors:?}");
                assert!(text.contains('2'), "{lang}/{id} identifies its swatch");
            }
        }
    }

    #[test]
    fn editing_pasted_palette_and_reordering_round_trips_through_history() {
        let mut session = Session::default();
        let original = session.doc.document.style.clone();
        let mut colours = parse_palette("#123456, #abcdef\n#fedcba").unwrap();
        PaletteChange::Set(1, Rgb(0x11, 0x22, 0x33)).apply(&mut colours);
        PaletteChange::Move(1, 0).apply(&mut colours);
        PaletteChange::Add.apply(&mut colours);
        PaletteChange::Remove(2).apply(&mut colours);
        assert_eq!(colours, parse_palette("#112233 #123456 #fedcba").unwrap());
        assert!(session.edit_style(StyleEdit::CustomPalette(colours.clone()), NumLocale::Point, 0.0));
        // A second swatch edit follows the existing one-second coalescing rule.
        PaletteChange::Set(2, Rgb(0x44, 0x55, 0x66)).apply(&mut colours);
        assert!(session.edit_style(StyleEdit::CustomPalette(colours.clone()), NumLocale::Point, 50.0));
        assert_eq!(session.history.entries().len(), 1);
        session.history.undo(&mut session.doc).unwrap();
        assert_eq!(session.doc.document.style, original);
        session.history.redo(&mut session.doc).unwrap();
        assert_eq!(session.doc.document.style.palette, Palette::Custom(colours));
    }

    #[test]
    fn palette_keeps_last_colour_and_ignores_stale_positions() {
        let mut colours = vec![Rgb(1, 2, 3)];
        for change in [
            PaletteChange::Remove(0),
            PaletteChange::Remove(9),
            PaletteChange::Move(0, 1),
            PaletteChange::Set(1, Rgb(0, 0, 0)),
        ] {
            change.apply(&mut colours);
            assert_eq!(colours, vec![Rgb(1, 2, 3)]);
        }
        colours.clear();
        PaletteChange::Add.apply(&mut colours);
        assert_eq!(colours, vec![Rgb(0, 0, 0)]);
    }

    #[test]
    fn custom_palette_renders_precise_inputs_and_boundary_actions() {
        fn root() -> Element {
            use_context_provider(|| {
                let mut session = Session::default();
                session.doc.document.style.palette = Palette::Custom(vec![Rgb(0x12, 0x34, 0x56)]);
                Ctl::new(session)
            });
            rsx! { CustomPaletteEditor {} }
        }
        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("type=\"color\""));
        assert!(html.contains("id=\"style-palette-hex-0\""));
        assert!(html.contains("value=\"#123456\""));
        assert!(html.contains("<textarea") && html.contains("id=\"style-custom-palette\""));
        assert_eq!(
            html.matches(" disabled").count(),
            3,
            "both reorder directions and removing the last colour are disabled: {html}"
        );
    }
}
