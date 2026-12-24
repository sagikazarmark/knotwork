//! The wizards: fit-to-field and fit-to-length from
//! the Design panel, each applied as one undo step; and the calibration
//! wizards of the Export dialog — the pencil offset from a 20 mm test square
//! and the tear-test record — which store a calibrated user Material (Prefs)
//! and offer its preset file for download.

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_core::{Anchor, Half};
use knotwork_fab::Protocol;
use knotwork_geom::UnitContext;

use super::ctl::use_ctl;
use super::export::use_output;
use super::lifecycle::{Modal, ModalSize};
use super::style_panel::{use_host, use_num_locale};
use crate::core::borders::{LengthInput, fit_length, length_fit_op};
use crate::core::export::{ExportOptions, ScreenPreviewCache};
use crate::core::fab_export::material_preset_bytes;
use crate::core::quantity::{NumLocale, QtyRule, UnitChoice, format_num, parse_quantity};
use crate::core::wizards::{
    COUPON_LENGTHS, COUPON_WIDTHS, FieldInput, calibrate_pencil, calibrate_tear, field_fit_op, fit_field, fit_op,
    iso_date, pencil_offset, preset_filename, tear_record, test_square_svg, tested_by,
};
use crate::i18n::{t, tf};

/// Which wizard is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wizard {
    /// Pencil-offset calibration.
    Pencil,
    /// Tear-test record.
    Tear,
    /// Fit to field.
    FitField,
    /// Fit to length.
    FitLength,
}

/// Shell-owned Fit request. The Document generation prevents a retained dialog
/// from applying an old draft after adoption; viewport changes do not reset it.
#[derive(Clone, Copy)]
pub struct FitCtl(Signal<Option<(u64, Wizard)>>);

impl FitCtl {
    pub(super) fn new() -> Self {
        Self(Signal::new(None))
    }

    /// Open a Fit wizard for the current Document generation.
    pub fn open(mut self, generation: u64, which: Wizard) {
        self.0.set(Some((generation, which)));
    }
}

/// Mounted beside the Studio shell, outside its responsive inspector and grid.
/// FitDialog owns the input drafts; keeping this child mounted preserves its
/// DOM, selection and focus while the inspector changes visibility.
#[component]
pub(super) fn FitDialogs() -> Element {
    let ctl = use_ctl();
    let mut fit = use_context::<FitCtl>();
    let generation = use_memo(move || ctl.session.read().loads);
    use_effect(move || {
        let current = generation();
        if fit.0.peek().is_some_and(|(opened, _)| opened != current) {
            fit.0.set(None);
        }
    });
    let request = *fit.0.read();
    rsx! {
        if let Some((opened, which)) = request.filter(|(opened, _)| *opened == generation()) {
            super::design_panel::ResolveResize { key: "{opened}", onclose: move |_| fit.0.set(None),
                FitDialog { which, on_close: move |_| fit.0.set(None) }
            }
        }
    }
}

/// A length typed in mm (or with a unit) in the UI locale.
pub fn parse_mm(s: &str, loc: NumLocale) -> Option<f64> {
    let rule = QtyRule { positive: false, ..QtyRule::length(UnitChoice::Mm) };
    parse_quantity(s, loc, &rule, None)
        .ok()
        .and_then(|q| knotwork_geom::resolve(q, &UnitContext::default()).ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
}

fn mm(v: f64, loc: NumLocale) -> String {
    format!("{}\u{a0}{}", format_num(v, 1, loc), t("unit-mm"))
}

/// A row of controls.
const ROW: &str = "flex flex-wrap items-center gap-2 my-1";
/// A secondary note.
const NOTE: &str = "text-sm text-knot-muted";
/// An inline validation message.
const FIELD_ERROR: &str = "text-sm text-error";

/// A text field bound to a signal.
#[component]
fn TextField(
    id: &'static str,
    label_id: &'static str,
    value: Signal<String>,
    size: Option<u32>,
    #[props(default)] millimetres: bool,
    error: Option<String>,
) -> Element {
    let mut value = value;
    // Width from the `size` hint, as complete class literals.
    let class = match size {
        Some(s) if s >= 20 => "input input-sm w-64",
        Some(s) if s >= 12 => "input input-sm w-44",
        _ => "input input-sm w-24",
    };
    rsx! {
        div { class: ROW,
            label { class: "label min-w-28", r#for: "{id}", {t(label_id)} if millimetres { " ({t(\"unit-mm\")})" } }
            input {
                id: "{id}",
                class,
                r#type: "text",
                size: "{size.unwrap_or(8)}",
                value: "{value}",
                aria_invalid: error.is_some(),
                aria_describedby: error.as_ref().map(|_| format!("{id}-error")),
                oninput: move |e| value.set(e.value()),
                onkeydown: move |e| { if e.key() != Key::Escape { e.stop_propagation(); } },
            }
            if let Some(ref message) = error {
                p { id: "{id}-error", role: "alert", class: "text-sm text-error w-full", "{message}" }
            }
        }
    }
}

/// Today's date from the platform clock.
fn today(platform: &knotwork_platform::Platform) -> String {
    platform.clock.now().map_or_else(|| "1970-01-01".into(), iso_date)
}

/// The calibration wizards of the Export dialog.
#[component]
pub fn CalibrationDialog(which: Wizard, on_close: EventHandler<()>) -> Element {
    let host = use_host();
    let out = use_output();
    let loc = use_num_locale();
    let mut fab = out.fab;
    let readings = use_signal(String::new);
    let who = use_signal(String::new);
    let tool = use_signal(|| t("tracing-pencil05"));
    let mut grid = use_signal(|| [[true; 4]; 8]);
    let mut saved: Signal<Option<knotwork_fab::Material>> = use_signal(|| None);
    let base = fab.read().material().or_else(|| knotwork_fab::shipped_material("pet_190").cloned());
    let Some(base) = base else { return rsx! {} };
    let offset = pencil_offset(&readings(), loc);
    let tear = calibrate_tear(&base, &tear_record(&grid()), &tested_by("", "", "", Protocol::TearTest));
    let title = if which == Wizard::Pencil { "cal-pencil-title" } else { "cal-tear-title" };
    let save = {
        let base = base.clone();
        move |_| {
            let platform = host.platform();
            let date = today(&platform);
            let m = if which == Wizard::Pencil {
                let Ok(off) = pencil_offset(&readings.peek(), loc) else { return };
                calibrate_pencil(&base, off, &tested_by(&who.peek(), &date, &tool.peek(), Protocol::PencilTrace))
            } else {
                let tb = tested_by(&who.peek(), &date, &tool.peek(), Protocol::TearTest);
                let Ok((m, _)) = calibrate_tear(&base, &tear_record(&grid.peek()), &tb) else { return };
                m
            };
            {
                let mut w = fab.write();
                w.add_user_material(m.clone());
                if which == Wizard::Pencil {
                    // The calibrated Material's value applies from now on.
                    w.stencil.pencil_offset_mm = None;
                }
            }
            if let Err(e) = out.save_fab(&platform) {
                saved.set(None);
                host.toast(tf("cal-save-failed", &[("msg", e.to_string().into())]), true);
                return;
            }
            host.toast(tf("cal-saved", &[("material", m.label.to_string().into())]), false);
            saved.set(Some(m));
        }
    };
    let download = move |_| {
        let Some(m) = saved.peek().clone() else { return };
        let platform = host.platform();
        spawn(async move {
            match material_preset_bytes(&m) {
                Ok(bytes) => match platform.store.export(&preset_filename(&m), "application/json", &bytes).await {
                    Ok(_) | Err(knotwork_platform::Error::Cancelled) => {}
                    Err(e) => host.toast(tf("export-failed", &[("msg", e.to_string().into())]), true),
                },
                Err(e) => host.toast(tf("export-failed", &[("msg", e.into())]), true),
            }
        });
    };
    let download_square = move |_| {
        let platform = host.platform();
        spawn(async move {
            let svg = test_square_svg();
            let _ = platform.store.export("knot-pencil-test-20mm.svg", "image/svg+xml", svg.as_bytes()).await;
        });
    };
    rsx! {
        // An inline card in the Export dialog (not a popover); the dialog
        // role makes it the focus trap's top dialog while it is open.
        div {
            class: "card card-border border-knot-border bg-base-100 p-3 text-sm",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "wizard-title",
            onkeydown: move |e| {
                e.stop_propagation();
                if e.key() == Key::Escape {
                    on_close.call(());
                }
            },
            h3 { id: "wizard-title", class: "text-base font-semibold mt-0 mb-1", {t(title)} }
            p { class: NOTE, {tf("cal-base", &[("material", base.label.to_string().into())])} }
            if which == Wizard::Pencil {
                ol { class: "list-decimal ps-6 my-2 flex flex-col gap-1",
                    li { {t("cal-pencil-step1")} " " button { r#type: "button", id: "cal-square", class: "btn btn-xs", onclick: download_square, {t("cal-download-square")} } }
                    li { {t("cal-pencil-step2")} }
                    li { {t("cal-pencil-step3")} }
                }
                TextField { id: "cal-readings", label_id: "cal-readings", value: readings, size: 24 }
                match &offset {
                    Ok(o) => rsx! { p { class: "font-semibold", id: "cal-result", {tf("cal-pencil-result", &[("mm", format_num(*o, 3, loc).into())])} } },
                    Err(e) if !readings().trim().is_empty() => rsx! { p { class: FIELD_ERROR, role: "alert", {t(e.message_id())} } },
                    Err(_) => rsx! {},
                }
            } else {
                p { class: "my-2", {t("cal-tear-help")} }
                table { class: "table table-sm w-auto text-center [&_th]:px-1.5 [&_td]:px-1.5",
                    thead {
                        tr {
                            th { {t("cal-tear-width")} }
                            for l in COUPON_LENGTHS {
                                th { key: "{l}", {mm(l, loc)} }
                            }
                        }
                    }
                    tbody {
                        for (i, w) in COUPON_WIDTHS.iter().enumerate() {
                            tr { key: "{i}",
                                th { {format!("{}\u{a0}{}", format_num(*w, 2, loc), t("unit-mm"))} }
                                for (j, l) in COUPON_LENGTHS.iter().enumerate() {
                                    td { key: "{j}",
                                        input {
                                            r#type: "checkbox",
                                            class: "checkbox checkbox-sm",
                                            aria_label: tf("cal-tear-cell", &[("w", format_num(*w, 2, loc).into()), ("l", format_num(*l, 0, loc).into())]),
                                            checked: grid()[i][j],
                                            onchange: move |e| grid.write()[i][j] = e.checked(),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                match &tear {
                    Ok((_, o)) => rsx! {
                        p { class: "font-semibold", id: "cal-result",
                            {tf("cal-tear-result", &[("min", mm(o.min_bridge_mm, loc).into()), ("len", mm(o.max_bridge_length_mm, loc).into())])}
                        }
                    },
                    Err(e) => rsx! { p { class: FIELD_ERROR, role: "alert", {t(e.message_id())} } },
                }
            }
            TextField { id: "cal-who", label_id: "cal-who", value: who, size: 16 }
            TextField { id: "cal-tool", label_id: "cal-tool", value: tool, size: 16 }
            div { class: "flex flex-wrap items-center justify-end gap-2 mt-2",
                if saved().is_some() {
                    button { r#type: "button", id: "cal-download", class: "btn btn-sm me-auto", onclick: download, {t("cal-download-preset")} }
                }
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| on_close.call(()), {t("ui-close")} }
                button {
                    r#type: "button",
                    class: "btn btn-sm btn-primary",
                    id: "cal-save",
                    disabled: if which == Wizard::Pencil { offset.is_err() } else { tear.is_err() },
                    onclick: save,
                    {t("cal-save")}
                }
            }
        }
    }
}

/// Key both images to the same committed Document. Only the proposed image
/// changes while the maker compares candidates; neither touches History.
#[derive(Clone, Copy, PartialEq)]
struct FitImage {
    revision: (u64, u64, u64),
    resize: Option<(u32, u32, f64, Anchor)>,
    artwork_field: Option<(f64, f64)>,
}

#[derive(PartialEq)]
enum FitProof {
    Paused,
    Ready {
        preview: std::rc::Rc<crate::core::export::ScreenPreview>,
        cell_mm: f64,
        strands: usize,
        breaks: std::rc::Rc<Vec<(knotwork_core::Pivot, knotwork_core::Break)>>,
    },
}

fn use_fit_image(
    input: Memo<Option<FitImage>>,
    requested: Signal<Option<FitImage>>,
) -> Memo<Result<std::rc::Rc<FitProof>, String>> {
    use crate::core::derive::{ColourSlots, render_style};
    let ctl = use_ctl();
    let task = use_memo(move || (input(), input() == requested()));
    super::export::use_output_preview(task, move |(key, explicit), mut cache: ScreenPreviewCache, request| async move {
        let Some(key) = key else { return (cache, Ok(None)) };
        let mut copy = ctl.session.peek().doc.document.clone();
        if let Some((cols, rows, cell, anchor)) = key.resize
            && let Some(op) = fit_op(&copy, cols, Half::int(rows), cell, anchor)
            && let Err(e) = op.apply(&mut copy)
        {
            return (cache, Err(e.to_string()));
        }
        let mut state = crate::core::doc::DocState::new(copy);
        if !explicit && !super::export::automatic_output_allowed(&state) {
            return (cache, Ok(Some(std::rc::Rc::new(FitProof::Paused))));
        }
        if let Some(field) = key.artwork_field {
            match cache.fit_field(&mut state.document, field, || request.pause()).await {
                Ok(true) => {}
                Ok(false) => return (cache, Ok(None)),
                Err(e) => return (cache, Err(e)),
            }
        }
        let Some(grid) = state.grid() else { return (cache, Ok(None)) };
        let Some(cell_mm) = crate::core::wizards::cell_mm(&state.document) else {
            return (cache, Err(t("size-unreachable")));
        };
        if grid.masks.len() == grid.cols as usize * grid.cell_rows() as usize {
            return (cache, Err(t("studio-no-weave")));
        }
        let mut strands = 0;
        let result = cache
            .prepare_with_style(
                &state.document,
                &ExportOptions::default(),
                |style, knot| {
                    strands = knot.strands().len();
                    let d = ctl.derived.peek();
                    if key.resize.is_none() {
                        return render_style(style, knot, &d.slots);
                    }
                    let prev = d.knot.as_deref().map(|k| (k, &d.slots));
                    let slots = ColourSlots::next(prev, knot, knotwork_render::palette_colours(&style.palette).len());
                    render_style(style, knot, &slots)
                },
                || request.pause(),
            )
            .await
            .map(|p| {
                p.map(|preview| {
                    std::rc::Rc::new(FitProof::Ready {
                        preview,
                        cell_mm,
                        strands,
                        breaks: std::rc::Rc::new(grid.breaks.iter().map(|(&p, &b)| (p, b)).collect()),
                    })
                })
            });
        (cache, result)
    })
}

/// Keep large Break lists out of the DOM until the maker asks for locations.
#[component]
fn FitBreaks(breaks: std::rc::Rc<Vec<(knotwork_core::Pivot, knotwork_core::Break)>>) -> Element {
    let mut limit = use_signal(|| 0usize);
    let count = crate::t!("fit-breaks", n = breaks.len());
    if breaks.is_empty() {
        return rsx! { span { "{count}" } };
    }
    rsx! {
        details {
            summary { class: "cursor-pointer", onclick: move |_| limit.set(20), "{count}" }
            for &(pivot, brk) in breaks.iter().take(limit()) {
                {
                    let (row, col) = crate::core::cursor::pivot_row_col(pivot);
                    rsx! { p { {crate::t!("status-pivot-break", row = row, col = col, brk = t(crate::core::explain::break_id(brk)))} } }
                }
            }
            if limit() < breaks.len() {
                button { class: "btn btn-sm", aria_label: "{count}", onclick: move |_| limit += 20, lucide::Plus { ..super::icons::icon_props() } }
            }
        }
    }
}

/// The fit wizards of the Design panel.
#[component]
pub fn FitDialog(which: Wizard, on_close: EventHandler<()>) -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let fw = use_signal(|| "300".to_string());
    let fh = use_signal(|| "200".to_string());
    let margin = use_signal(|| "10".to_string());
    let mut keep_cell = use_signal(|| false);
    let mut artwork = use_signal(|| true);
    let target = use_signal(|| "600".to_string());
    let excluded = use_signal(|| "0".to_string());
    let stretch = use_signal(|| "5".to_string());
    let mut chosen = use_signal(|| 0usize);
    let mut show_all = use_signal(|| false);
    let input = use_memo(move || {
        if which != Wizard::FitField {
            return None;
        }
        let (w, h, m) = (parse_mm(&fw(), loc)?, parse_mm(&fh(), loc)?, parse_mm(&margin(), loc)?);
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        Some(FieldInput { w_mm: w, h_mm: h, margin_mm: m, keep_cell: keep_cell() })
    });
    let usable = use_memo(move || input().map(|f| (f.w_mm - 2.0 * f.margin_mm, f.h_mm - 2.0 * f.margin_mm)));
    let field = use_memo(move || input().map(|f| fit_field(&ctl.session.read().doc.document, &f, 8)));
    let original = use_memo(move || {
        let s = ctl.session.read();
        (which == Wizard::FitField && s.doc.grid().is_some()).then_some(FitImage {
            revision: (s.loads, s.doc.design_rev, s.doc.style_rev),
            resize: None,
            artwork_field: None,
        })
    });
    let proposal = use_memo(move || {
        let mut key = original()?;
        let fits = field()?;
        let f = fits.get(chosen().min(fits.len().saturating_sub(1)))?;
        key.resize = Some((f.cols, f.rows, f.cell_mm, ctl.session.read().editor.resize_anchor));
        if artwork() && !keep_cell() {
            key.artwork_field = usable();
        }
        Some(key)
    });
    let mut request_before = use_signal(|| None);
    let mut request_after = use_signal(|| None);
    let before = use_fit_image(original, request_before);
    let after = use_fit_image(proposal, request_after);
    let s = ctl.session.read();
    let doc = s.doc.document.clone();
    let anchor = s.editor.resize_anchor;
    let counts_hidden = s.editor.edu.counts_hidden;
    drop(s);
    let title = if which == Wizard::FitField { "fit-field-title" } else { "fit-length-title" };
    let close = move || on_close.call(());
    // Candidates (re-evaluated on every keystroke; cheap arithmetic).
    enum Rows {
        Field(Vec<knotwork_fab::FieldFit>),
        Length(Vec<knotwork_fab::LengthFit>, u32, LengthInput),
        Invalid,
    }
    let rows = if which == Wizard::FitField {
        field().map_or(Rows::Invalid, Rows::Field)
    } else {
        // A Border: the Unit's length is the repeat.
        let c = doc.design.as_border().and_then(|b| b.unit.resolve(&doc.design).ok()).map_or(1, |g| g.cols);
        let st = crate::core::quantity::parse_number(stretch().trim().trim_end_matches('%'), loc);
        match (parse_mm(&target(), loc), parse_mm(&excluded(), loc), st) {
            (Some(tg), Some(ex), Some(st)) if tg > 0.0 => {
                let input = LengthInput { target_mm: tg, excluded_mm: ex, stretch_pct: st };
                Rows::Length(fit_length(&doc, &input), c, input)
            }
            _ => Rows::Invalid,
        }
    };
    let n = match &rows {
        Rows::Field(v) => v.len(),
        Rows::Length(v, _, _) => v.len(),
        Rows::Invalid => 0,
    };
    let pick = chosen().min(n.saturating_sub(1));
    let dimensions = |(x, y)| format!("{} × {} {}", format_num(x, 3, loc), format_num(y, 3, loc), t("unit-mm"));
    let overrun = usable().and_then(|(w, h)| {
        let proof = after().ok()?;
        let FitProof::Ready { preview, .. } = proof.as_ref() else { return None };
        let (aw, ah) = preview.artwork_mm;
        (aw > w || ah > h).then(|| dimensions(((aw - w).max(0.0), (ah - h).max(0.0))))
    });
    let apply_op = match &rows {
        Rows::Field(v) => v.get(pick).and_then(|f| {
            let proof = after().ok()?;
            let FitProof::Ready { cell_mm, .. } = proof.as_ref() else { return None };
            if artwork() && overrun.is_some() {
                return None;
            }
            let mut selected = *f;
            selected.cell_mm = *cell_mm;
            field_fit_op(&doc, &selected, anchor)
        }),
        Rows::Length(v, _, input) => v
            .get(pick)
            .and_then(|f| length_fit_op(&doc, f, input))
            .map(|op| (op, crate::i18n::Msg::new("history-fit-length").arg("repeats", v[pick].repeats))),
        Rows::Invalid => None,
    };
    let border_name = crate::ui::border::border_label(&doc.design);
    let slack =
        |f: &knotwork_fab::FieldFit| format!("{} × {}", format_num(f.slack.width, 2, loc), mm(f.slack.height, loc));
    let positive = |value: &str, label| {
        (!parse_mm(value, loc).is_some_and(|v| v > 0.0)).then(|| tf("fit-positive", &[("field", t(label).into())]))
    };
    let nonnegative = |value: &str, label| {
        parse_mm(value, loc).is_none().then(|| tf("fit-nonnegative", &[("field", t(label).into())]))
    };
    rsx! {
        Modal {
            title: t(title), size: ModalSize::Wide,
            class: "fit-dialog text-sm [inline-size:min(34rem,94vw)]",
            onclose: move |_| close(),
            footer: rsx! {
                div { class: "flex flex-wrap items-center justify-end gap-2 pt-3",
                    // The comparison scrolls on phones; keep a Grid-only
                    // overrun visible at the point of commitment.
                    if !artwork() && let Some(excess) = &overrun {
                        strong { class: "text-error w-full", role: "status", {t("fit-overrun")} ": {excess}" }
                    }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("export-cancel")} }
                    button {
                        r#type: "button", class: "btn btn-sm btn-primary", id: "fit-apply",
                        disabled: apply_op.is_none(),
                        onclick: move |_| {
                            if let Some((op, label)) = apply_op.clone()
                                && ctl.commit(op, label)
                            {
                                close();
                            }
                        },
                        {t(if which == Wizard::FitField { "resize-apply" } else { "fit-apply" })}
                    }
                }
            },
            if which == Wizard::FitField {
                p { class: NOTE, {t("fit-intent")} }
                TextField { id: "fit-w", label_id: "fit-field-width", value: fw, millimetres: true, error: positive(&fw(), "fit-field-width") }
                TextField { id: "fit-h", label_id: "fit-field-height", value: fh, millimetres: true, error: positive(&fh(), "fit-field-height") }
                TextField { id: "fit-margin", label_id: "fit-margin", value: margin, millimetres: true, error: nonnegative(&margin(), "fit-margin") }
                fieldset { class: "studio-form-actions",
                    legend { class: "font-semibold", {t("size-by")} }
                    for (mode, id) in [(true, "size-ribbon"), (false, "fit-grid-only")] {
                        label { class: "label cursor-pointer gap-2",
                            input { r#type: "radio", name: "fit-boundary", class: "radio radio-sm",
                                checked: artwork() == mode, onchange: move |_| artwork.set(mode) }
                            {t(id)}
                        }
                    }
                }
                label { class: "label flex cursor-pointer gap-2 my-1",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: keep_cell(), onchange: move |e| keep_cell.set(e.checked()) }
                    {t("fit-keep-cell")}
                }
                if let Some((cols, rows, _, _)) = proposal().and_then(|key| key.resize)
                    && let Some(grid) = doc.design.as_grid() {
                    div { class: "fit-comparison", aria_live: "polite",
                        for (label, w, h, image) in [("fit-current", grid.cols, grid.cell_rows(), before()), ("fit-proposed", cols, rows, after())] {
                            figure { key: "{label}",
                                figcaption { strong { {t(label)} } " · {w} × {h}" }
                                match image.as_deref() {
                                    Ok(FitProof::Paused) => rsx! {
                                        button { class: "btn btn-sm", onclick: move |_| {
                                            if label == "fit-current" { request_before.set(original()); }
                                            else { request_after.set(proposal()); }
                                        }, {t("export-preview")} }
                                    },
                                    Ok(FitProof::Ready { preview, strands, breaks, .. }) => rsx! {
                                        img { src: "{preview.data_uri}", alt: t(label) }
                                        if !counts_hidden { span { {crate::t!("status-strands", n = *strands)} } }
                                        FitBreaks { breaks: breaks.clone() }
                                    },
                                    Err(msg) => rsx! { span { "{msg}" } },
                                }
                            }
                        }
                    }
                    if let Ok(FitProof::Ready { preview, cell_mm, .. }) = after().as_deref()
                        && let Some((w,h)) = usable() {
                        {
                            let (aw, ah) = preview.artwork_mm;
                            rsx! {
                                div { class: "fit-measurements grid gap-1 my-3 tabular-nums", role: "status",
                                    span { {t("fit-usable")} ": " {dimensions((w,h))} }
                                    if let Some(grid) = preview.grid_mm {
                                        span { {t("size-grid")} ": " {dimensions(grid)} }
                                    }
                                    strong { {t("size-ribbon")} ": " {dimensions((aw, ah))} }
                                    span { {tf("fit-cell", &[("cell", format!("{} {}", format_num(*cell_mm, 6, loc), t("unit-mm")).into())])} }
                                    if let Some(excess) = &overrun {
                                        if artwork() {
                                            strong { class: "text-error", {t("fit-overrun")} ": {excess}" }
                                            if keep_cell() { span { {t("fit-unlock-cell")} } }
                                        }
                                    } else {
                                        strong { {t("fit-within")} }
                                    }
                                }
                            }
                        }
                    }
                    p { class: NOTE, {t("ui-anchor")} ": " {t(super::design_panel::anchor_msg(anchor))} }
                }
            } else {
                p { class: NOTE, {tf("fit-length-strip", &[("border", border_name.into())])} }
                TextField { id: "fit-target", label_id: "fit-length-target", value: target, millimetres: true, error: positive(&target(), "fit-length-target") }
                TextField { id: "fit-excluded", label_id: "fit-length-excluded", value: excluded, millimetres: true, error: nonnegative(&excluded(), "fit-length-excluded") }
                TextField { id: "fit-stretch", label_id: "fit-length-stretch", value: stretch, error: crate::core::quantity::parse_number(stretch().trim().trim_end_matches('%'), loc).is_none().then(|| t("fit-invalid-stretch")) }
            }
            match rows {
                Rows::Invalid => rsx! {},
                Rows::Field(v) if v.is_empty() => rsx! { p { class: NOTE, {t("fit-none")} } },
                Rows::Length(v, _, _) if v.is_empty() => rsx! { p { class: NOTE, {t("fit-none")} } },
                Rows::Field(v) => rsx! {
                    ul { class: "list-none p-0 my-2 flex flex-col gap-1", role: "radiogroup", aria_label: t(title),
                        for (k, f) in v.into_iter().take(if show_all() { n } else { 3 }).enumerate() {
                            li { key: "{k}",
                                label { class: "label cursor-pointer gap-2 whitespace-normal items-start",
                                    input { r#type: "radio", class: "radio radio-sm mt-0.5", name: "fit", checked: k == pick, onchange: move |_| chosen.set(k),
                                        aria_label: if artwork() { format!("{} × {}", f.cols, f.rows) } else { tf("fit-field-row", &[
                                            ("cols", f.cols.into()), ("rows", f.rows.into()), ("cell", mm(f.cell_mm, loc).into()),
                                            ("w", format_num(f.resulting.width, 1, loc).into()), ("h", format_num(f.resulting.height, 1, loc).into()),
                                            ("slack", slack(&f).into()),
                                        ]) }
                                    }
                                    span { class: "fit-choice",
                                        strong { "{f.cols} × {f.rows}" }
                                        if !artwork() {
                                            span { {tf("fit-cell", &[("cell", mm(f.cell_mm, loc).into())])} }
                                            span { {t("size-grid")} " · {format_num(f.resulting.width, 1, loc)} × {mm(f.resulting.height, loc)}" }
                                            span { {tf("fit-slack", &[("slack", slack(&f).into())])} }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if n > 3 && !show_all() {
                        button { class: "btn btn-sm", onclick: move |_| show_all.set(true), {tf("fit-show-all", &[("count", n.into())])} }
                    }
                },
                Rows::Length(v, c, _) => rsx! {
                    ul { class: "list-none p-0 my-2 flex flex-col gap-1", role: "radiogroup", aria_label: t(title),
                        for (k, f) in v.into_iter().enumerate() {
                            li { key: "{k}",
                                label { class: "label cursor-pointer gap-2 whitespace-normal items-start",
                                    input { r#type: "radio", class: "radio radio-sm mt-0.5", name: "fit", checked: k == pick, onchange: move |_| chosen.set(k) }
                                    span {
                                        {tf("fit-length-row", &[
                                            ("repeats", f.repeats.into()), ("cells", (f.repeats * c).into()),
                                            ("cell", mm(f.cell_mm, loc).into()),
                                            ("stretch", format_num(f.stretch_pct, 1, loc).into()),
                                            ("length", mm(f.resulting_mm, loc).into()),
                                        ])}
                                        if let Some(sp) = f.spacer_mm {
                                            " " {tf("fit-length-spacer", &[("mm", mm(sp, loc).into())])}
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
