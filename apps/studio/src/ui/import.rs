//! "Import…": paste a celtic-knot-maker link, an
//! ASCII map or a Knotwork code, choose the kind (or let it be detected), see what
//! the importer lost and assumed, then Open it as a new Document.

use dioxus::prelude::*;

use super::ctl::use_ctl;
use super::lifecycle::{Dialog, Modal, ModalSize, use_doc};
use crate::core::import::{ImportKind, detect, run};
use crate::i18n::{t, tf};

/// The Import dialog.
#[component]
pub fn ImportDialog() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let mut text = use_signal(String::new);
    let mut kind = use_signal(|| ImportKind::Auto);
    let preview = use_memo(move || {
        let s = text.read();
        if s.trim().is_empty() { None } else { Some(run(kind(), &s)) }
    });
    let close = move || {
        let mut ui = doc.ui;
        if ui.peek().dialog == Some(Dialog::Import) {
            doc.cancel_pending();
            ui.write().dialog = None;
        }
    };
    let open = move || {
        if let Some(Ok(r)) = preview() {
            let mut notes = vec![tf("import-opened", &[("kind", t(r.kind.label_id()).into())])];
            notes.extend(r.losses.iter().cloned());
            doc.open_untitled(ctl, r.document, notes);
        }
    };
    let detected = {
        let s = text.read();
        (!s.trim().is_empty() && kind() == ImportKind::Auto).then(|| detect(&s))
    };
    let ok = matches!(preview(), Some(Ok(_)));
    // Keep local inputs mounted behind the unsaved decision and save picker.
    if doc.ui.read().confirm.is_some() || doc.ui.read().busy {
        return rsx! {};
    }
    rsx! {
        Modal { title: t("import-title"), onclose: move |_| close(), size: ModalSize::Wide,
            footer: rsx! {
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("doc-cancel")} }
                    button { r#type: "button", class: "btn btn-sm btn-primary", disabled: !ok, onclick: move |_| open(), {t("import-open")} }
                }
            },
            p { class: "text-sm text-knot-muted", {t("import-help")} }
            div { class: "flex flex-wrap items-center gap-2 my-2",
                label { class: "label", r#for: "imp-kind", {t("import-kind")} }
                select {
                    id: "imp-kind",
                    class: "select select-sm w-auto",
                    onchange: move |e| kind.set(ImportKind::from_key(&e.value())),
                    for k in ImportKind::ALL {
                        option { value: k.key(), selected: k == kind(), {t(k.label_id())} }
                    }
                }
                if let Some(d) = detected { span { class: "text-sm text-knot-muted", {tf("import-detected", &[("kind", t(d.label_id()).into())])} } }
            }
            textarea {
                class: "textarea textarea-sm w-full font-mono",
                rows: "8",
                autofocus: true,
                aria_label: t("import-text"),
                placeholder: "https://w-shadow.com/celtic-knots/#cols=…&rows=…&k=…",
                value: "{text}",
                oninput: move |e| text.set(e.value()),
            }
            match preview() {
                None => rsx! {},
                Some(Err(e)) => rsx! { p { class: "text-sm text-error", role: "alert", "{e}" } },
                Some(Ok(r)) => {
                    let size = r.document.design.as_grid().map(|g| format!("{} × {}", g.cols, g.cell_rows())).unwrap_or_default();
                    let strands = r.document.design.weave().map(|k| k.strands().len()).unwrap_or(0);
                    rsx! {
                        p { class: "text-sm text-success", role: "status",
                            {tf("import-preview", &[("size", size.into()), ("strands", crate::t!("status-strands", n = strands).into())])}
                        }
                        if !r.losses.is_empty() {
                            h3 { class: "text-base font-semibold mt-3 mb-1", {t("import-losses")} }
                            ul { class: "list-disc ps-5 m-0 text-sm text-knot-muted", for (i, l) in r.losses.iter().enumerate() { li { key: "{i}", "{l}" } } }
                        }
                        if !r.assumptions.is_empty() {
                            h3 { class: "text-base font-semibold mt-3 mb-1", {t("import-assumptions")} }
                            ul { class: "list-disc ps-5 m-0 text-sm text-knot-muted", for (i, l) in r.assumptions.iter().enumerate() { li { key: "{i}", "{l}" } } }
                        }
                    }
                }
            }
        }
    }
}
