//! The Print dialog: the Design, a
//! Transfer sheet or a dot-grid sheet on chosen paper at a locked 100 %
//! scale, with tiling and overlap, crop and registration marks, scale bar,
//! mirror, Construction ink, the counts caption, a page-count preview and
//! the first page drawn at true aspect, C05 issues with Fix buttons, the
//! always-visible "Print at 100 %" banner, and **Print** /
//! **Download PDF** through the platform.

use dioxus::prelude::*;
use knotwork_fab::{LineWeight, Orientation, Severity};
use knotwork_platform::{ExportOutcome, PrintOutcome};

use super::Route;
use super::ctl::use_ctl;
use super::export::{ACTIONS, BODY, FIELDSET, JobSizing, OutputFrame, ROW, SCROLL, SizeProof, reveal, use_output};
use super::style_panel::use_host;
use super::style_panel::use_num_locale;
use crate::core::derive::{ViewChoice, ViewKind};
use crate::core::explain_text::counts_caption;
use crate::core::export::JobSize;
use crate::core::fab_export::PurposeChoice;
use crate::core::print::{
    ConstructionInk, LINES, PrintOptions, SheetKind, apply_fix, build_pdf, cell_mm, fix_label, issue_text, lines_key,
    paper_ids, paper_label_id, pdf_filename, report_header, severity_icon, summary_lines,
};
use crate::core::quantity::{NumLocale, QtyRule, UnitChoice, format_num, parse_quantity};
use crate::i18n::{t, tf};

/// A secondary note.
const NOTE: &str = "text-sm text-knot-muted";

/// A Blob URL lets the browser load the SVG in a separate task instead of
/// parsing a data URL during the DOM commit. Own it for exactly the mounted
/// preview's lifetime; native renderers retain their existing data URL.
#[derive(PartialEq)]
struct PreviewImageSource {
    uri: String,
    object_url: bool,
}

impl PreviewImageSource {
    fn new(uri: &str) -> Self {
        #[cfg(target_arch = "wasm32")]
        if let Some(svg) = uri.strip_prefix("data:image/svg+xml;charset=utf-8,") {
            let url = (|| {
                let text = js_sys::decode_uri_component(svg)?;
                let parts = js_sys::Array::new();
                parts.push(&text);
                let options = web_sys::BlobPropertyBag::new();
                options.set_type("image/svg+xml");
                let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)?;
                web_sys::Url::create_object_url_with_blob(&blob)
            })();
            if let Ok(uri) = url {
                return Self { uri, object_url: true };
            }
        }
        Self { uri: uri.into(), object_url: false }
    }
}

impl Drop for PreviewImageSource {
    fn drop(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if self.object_url {
            let _ = web_sys::Url::revoke_object_url(&self.uri);
        }
    }
}

#[component]
fn PrintPreviewImage(uri: String) -> Element {
    let source = use_memo(use_reactive!(|uri| PreviewImageSource::new(&uri)));
    rsx! {
        img { class: "max-w-full [max-block-size:26rem] bg-base-100 shadow", src: "{source.read().uri}", alt: t("print-preview") }
    }
}

/// Restore all Print/Transfer-sheet options from a Document, with defaults for old Documents.
pub fn restore_print(dto: Option<&knotwork_format::FabricationDto>) -> PrintOptions {
    use crate::core::fab_export::value_mm;
    let mut o = PrintOptions::default();
    let Some(dto) = dto else { return o };
    if dto.purpose.as_deref() == Some("transfer_sheet") {
        o.sheet = SheetKind::Transfer;
    }
    if let Some(p) = &dto.paper {
        if let Some(s) = p.get("size").and_then(|v| v.as_str()) {
            o.paper = s.into();
        }
        o.orientation = if p.get("orientation").and_then(|v| v.as_str()) == Some("landscape") {
            Orientation::Landscape
        } else {
            Orientation::Portrait
        };
        if let Some(n) = p.get("margin").and_then(value_mm) {
            o.margin_mm = n;
        }
        if let Some(n) = p.get("width").and_then(value_mm) {
            o.custom_mm.0 = n;
        }
        if let Some(n) = p.get("height").and_then(value_mm) {
            o.custom_mm.1 = n;
        }
    }
    if let Some(p) = dto.specs.get("print") {
        let word = |key: &str| p.get(key).and_then(|v| v.as_str()).unwrap_or("");
        if let Some(s) = SheetKind::from_key(word("sheet")) {
            o.sheet = s;
        }
        if let Some(n) = p.get("tile_overlap").and_then(value_mm) {
            o.overlap_mm = n;
        }
        macro_rules! flags { ($($f:ident),*) => { $(if let Some(b) = p.get(stringify!($f)).and_then(|v| v.as_bool()) { o.$f = b; })* }; }
        flags!(tiling, crop_marks, registration, scale_bar, mirror, caption);
        o.view = super::export::restore_output_view(p.get("view"));
        if let Some(i) = ConstructionInk::from_key(word("ink")) {
            o.ink = i;
        }
        o.dot_pitch_mm = p.get("dot_pitch").and_then(value_mm);
    }
    if let Some(p) = dto.specs.get("transfer_sheet") {
        if let Some(l) =
            p.get("lines").and_then(|v| v.as_str()).and_then(|s| LINES.into_iter().find(|l| lines_key(*l).0 == s))
        {
            o.lines = l;
        }
        if let Some(l) = p
            .get("line_weight")
            .and_then(value_mm)
            .and_then(|n| LineWeight::ALL.into_iter().find(|l| (l.mm() - n).abs() < 1e-9))
        {
            o.line = l;
        }
        if let Some(b) = p.get("ticks").and_then(|v| v.as_bool()) {
            o.ticks = b;
        }
    }
    o
}

/// Update the owned paper/Print/Transfer fields without losing other Purpose or extension data.
pub fn write_print(o: &PrintOptions, dto: &mut knotwork_format::FabricationDto) {
    use crate::core::fab_export::{merge_output_spec, merge_output_value, mm_value};
    use serde_json::{Value, json};
    merge_output_value(
        dto.paper.get_or_insert(Value::Null),
        json!({
            "size": o.paper, "orientation": if o.orientation == Orientation::Landscape { "landscape" } else { "portrait" },
            "width": mm_value(o.custom_mm.0), "height": mm_value(o.custom_mm.1), "margin": mm_value(o.margin_mm),
        }),
    );
    merge_output_spec(
        dto,
        "print",
        json!({
            "sheet": o.sheet.key(), "tiling": o.tiling, "tile_overlap": mm_value(o.overlap_mm),
            "crop_marks": o.crop_marks, "registration": o.registration, "scale_bar": o.scale_bar,
            "mirror": o.mirror, "view": super::export::output_view_value(o.view), "ink": o.ink.key(),
            "caption": o.caption, "dot_pitch": o.dot_pitch_mm.map(mm_value),
        }),
    );
    merge_output_spec(
        dto,
        "transfer_sheet",
        json!({
            "lines": lines_key(o.lines).0, "line_weight": mm_value(o.line.mm()), "ticks": o.ticks,
        }),
    );
}

/// Invalid mounted fields. Conditional fields unregister when removed.
#[derive(Clone, Copy)]
pub struct PrintFields(pub Signal<std::collections::BTreeSet<&'static str>>);

/// Parses a physical length, accepting zero when the field's minimum does.
pub fn parse_mm_draft(text: &str, min: f64, loc: NumLocale) -> Result<f64, String> {
    let rule = QtyRule { positive: false, ..QtyRule::length(UnitChoice::Mm) };
    let parsed = parse_quantity(text, loc, &rule, None)
        .ok()
        .and_then(|q| knotwork_geom::resolve(q, &knotwork_geom::UnitContext::default()).ok())
        .filter(|v| v.is_finite() && *v >= min);
    parsed.ok_or_else(|| tf("print-mm-min", &[("min", format_num(min, 3, loc).into())]))
}

/// A millimetre field (bare numbers are mm; `in` converts).
#[component]
pub fn MmField(
    id: &'static str,
    label_id: &'static str,
    value: f64,
    min: f64,
    on_change: EventHandler<f64>,
) -> Element {
    let loc = use_num_locale();
    let mut draft = use_signal(|| format_num(value, 3, loc));
    let mut committed = use_signal(|| value);
    let fields = try_consume_context::<PrintFields>();
    // External presets/fixes replace the draft; our own commits retain typed precision.
    use_effect(use_reactive!(|(value, loc)| {
        if *committed.peek() != value {
            committed.set(value);
            draft.set(format_num(value, 3, loc));
        }
    }));
    use_effect(use_reactive!(|(min, loc)| {
        let invalid = parse_mm_draft(&draft(), min, loc).is_err();
        if let Some(PrintFields(mut fields)) = fields {
            if invalid {
                fields.write().insert(id);
            } else {
                fields.write().remove(id);
            }
        }
    }));
    use_drop(move || {
        if let Some(PrintFields(mut fields)) = fields {
            // The parent can already be dropping when the entire dialog closes.
            if let Ok(mut fields) = fields.try_write() {
                fields.remove(id);
            }
        }
    });
    let err = parse_mm_draft(&draft(), min, loc).err();
    rsx! {
        div { class: ROW,
            label { class: "label min-w-28", r#for: "{id}", {t(label_id)} }
            input {
                id: "{id}",
                r#type: "text",
                class: if err.is_some() { "input input-sm w-20 input-error" } else { "input input-sm w-20" },
                inputmode: "decimal",
                size: "6",
                value: "{draft}",
                aria_invalid: if err.is_some() { "true" } else { "false" },
                aria_describedby: err.as_ref().map(|_| format!("{id}-error")),
                oninput: move |e| {
                    let text = e.value();
                    let parsed = parse_mm_draft(&text, min, loc);
                    draft.set(text);
                    // Update synchronously: submission can race the next render/effect.
                    if let Some(PrintFields(mut fields)) = fields {
                        if parsed.is_err() { fields.write().insert(id); } else { fields.write().remove(id); }
                    }
                    if let Ok(v) = parsed {
                        committed.set(v);
                        on_change.call(v);
                    }
                },
            }
            span { class: NOTE, {t("unit-mm")} }
            if let Some(message) = err.as_ref() { span { id: "{id}-error", class: "text-sm text-error", role: "alert", "{message}" } }
        }
    }
}

fn check(
    label_id: &'static str,
    on: bool,
    f: impl Fn(&mut PrintOptions, bool) + 'static,
    mut o: Signal<PrintOptions>,
) -> Element {
    rsx! {
        label { class: "label flex cursor-pointer gap-2 my-1",
            input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: on, onchange: move |e| f(&mut o.write(), e.checked()) }
            {t(label_id)}
        }
    }
}

/// `/print`: the dialog over the Editor.
#[component]
pub fn PrintDialog() -> Element {
    let ctl = use_ctl();
    let adoption = ctl.session.read().loads;
    let nav = navigator();
    let close = move || {
        nav.replace(Route::Editor {});
    };
    rsx! {
        OutputFrame { title: t("route-print"), onclose: move |_| close(),
            PrintBody { key: "{adoption}", onclose: move |_| close() }
        }
    }
}

/// The Print settings, preview, issues and actions: the body of the Print
/// dialog, also shown inside the Export dialog for the Print and Transfer
/// sheet Purposes (so the Purpose picker stays in reach). `onclose` is the
/// Close button. Valid settings belong to the Document.
#[component]
pub fn PrintBody(onclose: EventHandler<()>) -> Element {
    let ctl = use_ctl();
    let glyph_revision = super::ctl::use_glyph_revision();
    let host = use_host();
    let loc = use_num_locale();
    let out = use_output();
    super::export::use_output_document(out, ctl, host);
    let mut opts = out.print;
    let mut fab = out.fab;
    let mut resets = use_signal(|| 0u32);
    let mut busy = use_signal(|| false);
    let fields = use_context_provider(|| PrintFields(Signal::new(Default::default()))).0;
    let caps = host.platform().caps;
    let revs = use_memo(move || {
        let s = ctl.session.read();
        (s.doc.design_rev, s.doc.style_rev)
    });
    let title = use_memo(move || ctl.session.read().doc.document.meta.title.clone());
    let slots = use_memo(move || ctl.derived.read().slots.clone());
    let purpose =
        use_memo(
            move || {
                if opts.read().sheet == SheetKind::Transfer { PurposeChoice::Transfer } else { PurposeChoice::Print }
            },
        );
    let size = use_memo(move || {
        if opts.read().sheet == SheetKind::DotGrid { JobSize::AsDesigned } else { fab.read().size_for(purpose()) }
    });
    let inputs = use_memo(move || {
        (revs(), glyph_revision(), opts(), title(), *super::prefs::I18N_EPOCH.read(), slots(), size())
    });
    let prep = super::export::use_output_preview(
        inputs,
        move |(_, _, o, _, _, slots, size), mut cache: crate::core::print::PrintPreviewCache, request| async move {
            let value = async {
                if !super::export::automatic_output_allowed(&ctl.session.peek().doc) {
                    return Err(concat!(
                        "Automatic preview is paused for this large Design. ",
                        "Print builds and validates the full Artifact."
                    )
                    .into());
                }
                let document = ctl.session.peek().doc.document.clone();
                cache.prepare_sized(document, &o, size, Some(&slots), || request.pause()).await
            }
            .await;
            (cache, value)
        },
    );
    let caption = use_memo(move || {
        let _ = revs();
        let _ = super::prefs::I18N_EPOCH.read();
        let derived = ctl.derived.read();
        derived.knot.as_ref().map(|k| counts_caption(&ctl.session.peek().doc.document.design, k)).unwrap_or_default()
    });
    let o = opts();
    let bar = knotwork_fab::scale_bar_mm(crate::core::print::paper(&o).printable().width());
    let (filename, title, grid_size, pitch) = {
        let session = ctl.session.read();
        let document = &session.doc.document;
        (
            pdf_filename(document, &o),
            document.meta.title.clone().unwrap_or_else(|| t("ui-untitled")),
            document.design.as_grid().map(|g| (g.cols, g.cell_rows())),
            o.dot_pitch_mm.or_else(|| cell_mm(&document.style)).unwrap_or(10.0),
        )
    };
    let is_grid = grid_size.is_some();
    let prepared = prep();
    let p = prepared.as_ref().map(|p| &p.prep);
    let preview = prepared.as_ref().ok().and_then(|p| p.data_uri.as_deref());
    let deferred = !super::export::automatic_output_allowed(&ctl.session.peek().doc);
    let errors = p.as_ref().map_or(if deferred { 0 } else { 1 }, |p| p.report.summary.errors);
    let empty = (p.is_err() && o.sheet != SheetKind::DotGrid).then(|| super::export::empty_output(ctl)).flatten();
    let ready = empty.is_none() && (p.is_ok() || deferred) && errors == 0 && fields.read().is_empty() && !busy();
    let invalid = !fields.read().is_empty();
    let close = move || onclose.call(());
    let build = move || async move {
        if !fields.peek().is_empty() {
            return Err(t("print-invalid-fields"));
        }
        let mut session = ctl.session;
        out.sync_document(&host.platform(), &mut session.write());
        let o = opts.peek().clone();
        let mut document = ctl.session.peek().doc.document.clone();
        if size() != JobSize::AsDesigned {
            if let Ok(p) = prep() {
                document.style.cell = p.cell;
            } else if !super::export::automatic_output_allowed(&ctl.session.peek().doc) {
                let mut cache = crate::core::export::OutputSceneCache::default();
                size()
                    .apply(&mut document, purpose().purpose(), None, &mut cache, || async {
                        super::ctl::yield_frame().await;
                        true
                    })
                    .await?;
            } else {
                return Err(t("export-validating-layout"));
            }
        }
        let slots = ctl.derived.peek().slots.clone();
        build_pdf(&document, &o, Some(&slots), false).map_err(|e| e.to_string())
    };
    let do_print = move |_| {
        if *busy.peek() || !fields.peek().is_empty() {
            return;
        }
        let title = title.clone();
        busy.set(true);
        let platform = host.platform();
        spawn(async move {
            super::ctl::yield_frame().await;
            match build().await {
                Ok(a) => match platform.printer.print_pdf(&a.bytes, &title).await {
                    Ok(PrintOutcome::Dialog) => host.toast(t("print-sent"), false),
                    Ok(PrintOutcome::OpenedViewer) => host.toast(t("print-opened-viewer"), false),
                    Ok(PrintOutcome::Unsupported) => {
                        host.toast(tf("print-failed", &[("msg", t("print-unsupported").into())]), true)
                    }
                    Err(knotwork_platform::Error::Cancelled) => {}
                    Err(e) => host.toast(tf("print-failed", &[("msg", e.to_string().into())]), true),
                },
                Err(e) => host.toast(tf("print-failed", &[("msg", e.to_string().into())]), true),
            }
            busy.set(false);
        });
    };
    let name = filename.clone();
    let do_download = move |_| {
        if *busy.peek() || !fields.peek().is_empty() {
            return;
        }
        let name = name.clone();
        busy.set(true);
        let platform = host.platform();
        spawn(async move {
            super::ctl::yield_frame().await;
            match build().await {
                Ok(a) => match platform.store.export(&name, a.mime, &a.bytes).await {
                    Ok(ExportOutcome::Saved(h)) => {
                        host.toast(tf("export-saved", &[("name", h.name().to_owned().into())]), false)
                    }
                    Ok(ExportOutcome::Downloaded { name }) => {
                        host.toast(tf("export-downloaded", &[("name", name.into())]), false)
                    }
                    Ok(ExportOutcome::Cancelled) | Err(knotwork_platform::Error::Cancelled) => {}
                    Err(e) => host.toast(tf("print-failed", &[("msg", e.to_string().into())]), true),
                },
                Err(e) => host.toast(tf("print-failed", &[("msg", e.to_string().into())]), true),
            }
            busy.set(false);
        });
    };
    rsx! {
                div { class: SCROLL,
                p { class: "alert alert-warning alert-soft text-sm font-semibold m-0", role: "note",
                    if o.scale_bar && o.sheet != SheetKind::DotGrid {
                        {tf("print-at-100", &[("length", (bar as u32).into())])}
                    } else { {t("print-at-100.pdf")} }
                }
                div { class: BODY,
                    div { key: "{resets()}",
                        fieldset { class: FIELDSET,
                            legend { class: "fieldset-legend", {t("print-sheet")} }
                            div { class: ROW,
                                select {
                                    class: "select select-sm w-auto",
                                    aria_label: t("print-sheet"),
                                    onchange: move |e| {
                                        if let Some(k) = SheetKind::from_key(&e.value()) {
                                            opts.write().sheet = k;
                                        }
                                    },
                                    for k in SheetKind::ALL.iter().copied() {
                                        option {
                                            key: "{k.key()}",
                                            value: k.key(),
                                            selected: o.sheet == k,
                                            disabled: k == SheetKind::DotGrid && !is_grid,
                                            {t(k.label_id())}
                                        }
                                    }
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-sm",
                                    title: t("print-transfer-preset.tooltip"),
                                    onclick: move |_| {
                                        let p = opts.peek().transfer_preset();
                                        opts.set(p);
                                    },
                                    {t("print-transfer-preset")}
                                }
                                Link { id: "open-worksheet", class: "link link-primary text-sm inline-flex items-center min-h-[44px]", to: Route::Worksheet {}, {t("worksheet-open")} }
                            }
                        }
                        if o.sheet != SheetKind::DotGrid {
                            JobSizing { key: "{purpose().key()}", purpose: purpose(), framed: false, construction: o.sheet == SheetKind::Design && o.view.kind == ViewKind::Construction }
                        }
                        fieldset { class: FIELDSET,
                            legend { class: "fieldset-legend", {t("print-paper")} }
                            div { class: ROW,
                                select {
                                    class: "select select-sm w-auto",
                                    aria_label: t("print-paper"),
                                    onchange: move |e| opts.write().paper = e.value(),
                                    for id in paper_ids() {
                                        option { key: "{id}", value: id, selected: o.paper == id, {t(paper_label_id(id))} }
                                    }
                                }
                                div { class: "flex flex-wrap items-center gap-3", role: "radiogroup", aria_label: t("print-orientation"),
                                    for (or, id) in [(Orientation::Portrait, "orientation-portrait"), (Orientation::Landscape, "orientation-landscape")] {
                                        label { key: "{id}", class: "label cursor-pointer gap-2",
                                            input { r#type: "radio", class: "radio radio-sm", name: "orientation", checked: o.orientation == or, onchange: move |_| opts.write().orientation = or }
                                            {t(id)}
                                        }
                                    }
                                }
                            }
                            if o.paper == "custom" {
                                div { role: "group", aria_label: t("print-custom-size"),
                                    MmField { id: "paper-w", label_id: "print-custom-w", value: o.custom_mm.0, min: 50.0, on_change: move |v| opts.write().custom_mm.0 = v }
                                    MmField { id: "paper-h", label_id: "print-custom-h", value: o.custom_mm.1, min: 50.0, on_change: move |v| opts.write().custom_mm.1 = v }
                                }
                            }
                            MmField { id: "paper-margin", label_id: "print-margin", value: o.margin_mm, min: 0.0, on_change: move |v| opts.write().margin_mm = v }
                            div { class: ROW,
                                label { class: "label min-w-28", r#for: "print-scale", {t("print-scale")} }
                                input { id: "print-scale", r#type: "text", class: "input input-sm w-48 text-knot-muted", readonly: true, aria_readonly: "true", value: t("print-scale-locked") }
                            }
                            p { class: NOTE, {t("print-scale-note")} }
                        }
                        if o.sheet != SheetKind::DotGrid {
                            fieldset { class: FIELDSET,
                                legend { class: "fieldset-legend", {t("print-tiling")} }
                                {check("print-tiling", o.tiling, |o, v| o.tiling = v, opts)}
                                if o.tiling {
                                    MmField { id: "print-overlap", label_id: "print-overlap", value: o.overlap_mm, min: 0.0, on_change: move |v| opts.write().overlap_mm = v }
                                    {check("print-crop-marks", o.crop_marks, |o, v| o.crop_marks = v, opts)}
                                    {check("print-registration", o.registration, |o, v| o.registration = v, opts)}
                                }
                                label { class: "label flex cursor-pointer gap-2 my-1",
                                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: o.scale_bar, onchange: move |e| opts.write().scale_bar = e.checked() }
                                    {tf("print-scale-bar", &[("length", (bar as u32).into())])}
                                }
                                {check("print-mirror", o.mirror, |o, v| o.mirror = v, opts)}
                            }
                        }
                        match o.sheet {
                            SheetKind::Design => rsx! {
                                fieldset { class: FIELDSET,
                                    legend { class: "fieldset-legend", {t("print-view")} }
                                    div { class: ROW,
                                        select {
                                            class: "select select-sm w-auto",
                                            aria_label: t("print-view"),
                                            onchange: move |e| {
                                                if let Some(k) = ViewKind::from_key(&e.value()) {
                                                    let mut w = opts.write();
                                                    w.view = w.view.with_kind(k);
                                                }
                                            },
                                            for k in ViewKind::ALL {
                                                option { key: "{k.key()}", value: k.key(), selected: o.view.kind == k, {t(ViewChoice::of(k).label_id())} }
                                            }
                                        }
                                    }
                                    if o.view.kind == ViewKind::Construction {
                                        div { class: ROW,
                                            label { class: "label min-w-28", r#for: "print-ink", {t("print-construction")} }
                                            select {
                                                id: "print-ink",
                                                class: "select select-sm w-auto",
                                                onchange: move |e| {
                                                    if let Some(i) = ConstructionInk::from_key(&e.value()) {
                                                        opts.write().ink = i;
                                                    }
                                                },
                                                for i in ConstructionInk::ALL.iter().copied() {
                                                    option { key: "{i.key()}", value: i.key(), selected: o.ink == i, {t(i.label_id())} }
                                                }
                                            }
                                        }
                                    }
                                    {check("print-caption", o.caption, |o, v| o.caption = v, opts)}
                                    if o.caption {
                                        ul { class: "list-disc ps-5 m-0 text-sm",
                                            for (i, l) in caption.read().iter().enumerate() { li { key: "{i}", "{l}" } }
                                        }
                                    }
                                }
                            },
                            SheetKind::Transfer => rsx! {
                                fieldset { class: FIELDSET,
                                    legend { class: "fieldset-legend", {t("sheet-transfer")} }
                                    div { class: ROW,
                                        label { class: "label min-w-28", r#for: "transfer-lines", {t("print-transfer-lines")} }
                                        select {
                                            id: "transfer-lines",
                                            class: "select select-sm w-auto",
                                            onchange: move |e| {
                                                if let Some(l) = LINES.iter().copied().find(|l| lines_key(*l).0 == e.value()) {
                                                    opts.write().lines = l;
                                                }
                                            },
                                            for l in LINES {
                                                option { key: "{lines_key(l).0}", value: lines_key(l).0, selected: o.lines == l, {t(lines_key(l).1)} }
                                            }
                                        }
                                    }
                                    div { class: ROW,
                                        label { class: "label min-w-28", r#for: "transfer-weight", {t("print-line-weight")} }
                                        select {
                                            id: "transfer-weight",
                                            class: "select select-sm w-auto",
                                            onchange: move |e| {
                                                if let Some(w) = LineWeight::ALL.iter().copied().find(|w| w.mm().to_string() == e.value()) {
                                                    opts.write().line = w;
                                                }
                                            },
                                            for w in LineWeight::ALL {
                                                option { key: "{w.mm()}", value: "{w.mm()}", selected: o.line == w, "{format_num(w.mm(), 2, loc)} mm" }
                                            }
                                        }
                                    }
                                    {check("print-ticks", o.ticks, |o, v| o.ticks = v, opts)}
                                }
                            },
                            SheetKind::DotGrid => rsx! {
                                fieldset { class: FIELDSET,
                                    legend { class: "fieldset-legend", {t("sheet-dot-grid")} }
                                    if let Some((cols, rows)) = grid_size {
                                        p { class: "text-sm m-0", {tf("print-grid-size", &[("cols", cols.into()), ("rows", rows.into())])} }
                                    }
                                    MmField { id: "dot-pitch", label_id: "print-pitch", value: pitch, min: 2.0, on_change: move |v| opts.write().dot_pitch_mm = Some(v) }
                                    p { class: NOTE, {t("print-dot-grid-note")} }
                                }
                            },
                        }
                    }
                    div {
                        h3 { class: "text-base font-semibold mt-0 mb-2", {t("print-preview")} }
                        if invalid {
                            p { class: NOTE, {t("proof-last-valid")} }
                        } else if let Ok(proof) = &prepared {
                            SizeProof { grid: proof.grid_mm, artwork: proof.artwork_mm, footprint: None, basis: size().parts().0 }
                        }
                        div { class: "preview card card-border border-knot-border bg-knot-canvas p-2 grid place-items-center min-h-64",
                            match (&p, preview) {
                                (Ok(_), Some(uri)) => rsx! { PrintPreviewImage { uri } },
                                (Err(_), _) if empty.is_some() => rsx! { super::export::EmptyOutput { message: empty.clone().unwrap() } },
                                (Err(m), _) if m.as_str() == t("export-validating-layout") => rsx! { p { class: "text-sm", role: "status", "{m}" } },
                                (Err(m), _) => rsx! { p { class: "text-sm text-error", {tf("print-failed", &[("msg", m.as_str().into())])} } },
                                _ => rsx! {},
                            }
                        }
                        h3 { id: "proof-issues", tabindex: "-1", class: "text-base font-semibold mt-3 mb-1", {t("print-issues")} }
                        if !invalid && let Ok(p) = &p {
                            p { role: "status", class: if p.report.ok() { "text-sm font-semibold text-success m-0" } else { "text-sm font-semibold text-error m-0" }, {report_header(&p.report)} }
                            ul { class: "list-none m-0 p-0 text-sm",
                                for (i, issue) in p.report.issues.iter().enumerate() {
                                    li { key: "{i}", class: "flex flex-wrap gap-2 items-start py-1 border-b border-knot-border",
                                        span {
                                            class: match issue.severity { Severity::Error => "text-error", Severity::Warning => "text-warning", Severity::Note => "text-info" },
                                            "{severity_icon(issue.severity)} {issue_text(issue, loc)}"
                                        }
                                        for (j, f) in issue.fixes.iter().cloned().enumerate() {
                                            button {
                                                key: "{j}",
                                                r#type: "button",
                                                class: "btn btn-xs btn-outline btn-primary",
                                                onclick: move |_| { apply_fix(&mut opts.write(), &f.action); reveal("#proof-issues"); },
                                                {fix_label(&f, loc)}
                                            }
                                        }
                                    }
                                }
                            }
                            for (i, n) in p.report.notes.iter().enumerate() {
                                p { key: "n{i}", class: NOTE, {t(n)} }
                            }
                        }
                    }
                }
                if !caps.print_pdf_inline {
                    p { class: NOTE, {t("print-inline-note")} }
                }
                div { class: ROW,
                    span { class: NOTE, {t("proof-retained")} }
                    button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| {
                        opts.set(PrintOptions::default());
                        fab.write().set_size(PurposeChoice::Print, JobSize::AsDesigned);
                        fab.write().set_size(PurposeChoice::Transfer, JobSize::AsDesigned);
                        resets += 1;
                        reveal("#paper-margin");
                    }, {t("settings-reset")} }
                    span { class: "text-sm text-knot-muted min-w-0 break-all", "{filename}" }
                }
                }
                super::lifecycle::ToastMessage {}
                div { class: ACTIONS,
                    div { class: "proof-status", aria_live: "polite",
                        if invalid {
                            button { class: "link text-error", onclick: move |_| reveal("[aria-invalid=true]"), {t("print-invalid-fields")} }
                        } else if let Ok(p) = &p {
                            if errors > 0 {
                                button { class: "link text-error", onclick: move |_| reveal("#proof-issues"), {report_header(&p.report)} }
                            } else {
                                span { {summary_lines(&p.summary, loc).join(" · ")} }
                            }
                        } else if let Some(message) = empty { span { "{message}" } }
                        else if let Err(m) = &p { span { "{m}" } }
                    }
                    button { id: "print-download", r#type: "button", class: "btn btn-sm", disabled: !ready, onclick: do_download, {t("print-download")} }
                    span { class: "ms-auto" }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("ui-close")} }
                    button {
                        id: "print-do",
                        r#type: "button",
                        class: "btn btn-sm btn-primary",
                        disabled: !ready,
                        onclick: do_print,
                        if busy() { {t("print-busy")} } else { {t("print-do")} }
                    }
                }
    }
}
