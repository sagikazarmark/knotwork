//! Share: the Compact code in large
//! monospace groups, Copy code, Copy link / Share…, a QR code, what the code
//! leaves out, the privacy note, and "Paste a code" (a code, a share link or a
//! celtic-knot-maker link opens as a new Document).

use dioxus::prelude::*;
use knotwork_platform::ShareOutcome;

use super::ctl::use_ctl;
use super::lifecycle::{Dialog, Modal, copy_text, use_doc};
use crate::core::doc_io::platform_error;
use crate::core::import::{ImportKind, run};
use crate::core::share::share_code;
use crate::i18n::t;

/// The Share dialog.
#[component]
pub fn ShareDialog() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let platform = doc.platform();
    let caps = platform.caps;
    let shared = use_memo(move || share_code(ctl.session.read().doc.design()));
    let mut paste = use_signal(String::new);
    let mut paste_error: Signal<Option<String>> = use_signal(|| None);
    let close = move || {
        let mut ui = doc.ui;
        if ui.peek().dialog == Some(Dialog::Share) {
            doc.cancel_pending();
            ui.write().dialog = None;
        }
    };
    let mut open_pasted = move || {
        let text = paste.peek().clone();
        match run(ImportKind::Auto, &text) {
            Ok(r) => {
                paste_error.set(None);
                let mut notes = r.losses.clone();
                notes.extend(r.assumptions.clone());
                doc.open_untitled(ctl, r.document, notes);
            }
            Err(e) => paste_error.set(Some(e)),
        }
    };
    // The dialog component survives the guard; only adoption closes it.
    if doc.ui.read().confirm.is_some() || doc.ui.read().busy {
        return rsx! {};
    }
    let body = match shared() {
        Ok(code) => {
            let url = platform.share.url(&code.code);
            let qr = knotwork_platform::qr_svg(&url);
            let (c1, u1, u2) = (code.code.clone(), url.clone(), url.clone());
            let share_platform = platform.clone();
            rsx! {
                p {
                    class: "font-mono text-2xl tracking-wider break-all bg-base-200 rounded-box p-3 my-3 select-all",
                    "data-testid": "share-code", aria_label: t("share-code-aria"), "{code.grouped}"
                }
                div { class: "flex flex-wrap items-center gap-2 my-3",
                    button { r#type: "button", class: "btn btn-sm btn-primary", autofocus: true, onclick: move |_| copy_text(doc, c1.clone(), "share-code-copied"), {t("share-copy-code")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| copy_text(doc, u1.clone(), "share-link-copied"), {t("share-copy-link")} }
                    if caps.share_sheet {
                        button {
                            r#type: "button",
                            class: "btn btn-sm",
                            onclick: move |_| {
                                let p = share_platform.clone();
                                let url = u2.clone();
                                spawn(async move {
                                    match p.share.share(&t("app-name"), &t("share-text"), &url).await {
                                        Ok(ShareOutcome::Copied) => doc.toast(t("share-link-copied"), false),
                                        Ok(_) => {}
                                        Err(e) => if let Some(m) = platform_error(&e) { doc.toast(m, true) },
                                    }
                                });
                            },
                            {t("share-sheet")}
                        }
                    }
                }
                input { class: "input input-sm w-full text-knot-muted", r#type: "text", readonly: true, value: "{url}", aria_label: t("share-url-aria") }
                match qr {
                    // `share-qr`: knot-dialogs.css sizes the SVG.
                    Ok(svg) => rsx! { div { class: "share-qr grid place-items-center my-3", "data-testid": "share-qr", role: "img", aria_label: t("share-qr-aria"), dangerous_inner_html: "{svg}" } },
                    Err(_) => rsx! { p { class: "text-sm text-knot-muted", {t("share-qr-too-long")} } },
                }
                if !code.losses.is_empty() {
                    h3 { class: "text-base font-semibold mt-3 mb-1", {t("share-losses")} }
                    ul { class: "list-disc ps-5 m-0 text-sm text-knot-muted",
                        for (i, l) in code.losses.iter().enumerate() { li { key: "{i}", "{l}" } }
                    }
                }
            }
        }
        Err(blocked) => {
            rsx! { p { class: "alert alert-warning alert-soft text-sm", role: "note", {blocked.message()} } }
        }
    };
    rsx! {
        Modal { title: t("share-title"), onclose: move |_| close(),
            footer: rsx! {
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("ui-close")} }
                    button { r#type: "button", class: "btn btn-sm btn-primary", disabled: paste.read().trim().is_empty(), onclick: move |_| open_pasted(), {t("share-open")} }
                }
            },
            {body}
            p { class: "text-sm text-knot-muted", {t("share-privacy")} }
            h3 { class: "text-base font-semibold mt-3 mb-1", {t("share-paste")} }
            div { class: "flex flex-wrap items-center gap-2 my-2",
                input {
                    r#type: "text",
                    class: "input input-sm flex-1 min-w-32",
                    aria_label: t("share-paste"),
                    placeholder: "K1…",
                    value: "{paste}",
                    oninput: move |e| { paste.set(e.value()); paste_error.set(None); },
                    onkeydown: move |e| if e.key() == Key::Enter { open_pasted(); },
                }
                if caps.clipboard_read {
                    button {
                        r#type: "button",
                        class: "btn btn-sm",
                        onclick: move |_| {
                            let p = doc.platform();
                            spawn(async move {
                                match p.clipboard.read_text().await {
                                    Ok(Some(text)) => paste.set(text.trim().to_owned()),
                                    Ok(None) => {}
                                    Err(e) => if let Some(m) = platform_error(&e) { doc.toast(m, true) },
                                }
                            });
                        },
                        {t("share-paste-button")}
                    }
                }
            }
            if let Some(e) = paste_error() { p { class: "text-sm text-error", role: "alert", "{e}" } }
        }
    }
}
