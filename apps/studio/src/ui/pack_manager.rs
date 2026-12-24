//! The Packs dialog (`/packs` over the Editor; docs/reference/packs.md): the
//! installed Pattern packs with source,
//! version, licence, counts, what they shadow and their seal; switch a pack
//! off, remove it, export it as a `.knotpack`; import one with its
//! validation report shown before it is installed; and save the user's own
//! work — the Design seen behind the dialog — as a pack. Packs are files the
//! user moves themselves — Knotwork Studio has no gallery and sends nothing.
//! One small component per part (docs/web-release.md: large `rsx!` templates
//! upset the route-split build).

use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_format::pack::archive;
use knotwork_format::pack::{Integrity, IssueSeverity};

use super::Route;
use super::ctl::use_ctl;
use super::lifecycle::{Modal, ModalSize, use_doc};
use super::packs::{KNOTPACK_FILTER, use_packs};
use super::templates::{H2, NOTE, PAGE_BTN};
use crate::core::doc_io::platform_error;
use crate::core::pack_maker::{PackSpec, UserContent, make_pack};
use crate::core::packs::{DEFAULT_PACK_ID, MAX_STORED_ZIP, PackPreview};
use crate::i18n::{t, tf};

/// `/packs`: the dialog over the Editor.
#[component]
pub fn PacksDialog() -> Element {
    let nav = navigator();
    rsx! {
        Modal { title: t("route-packs"), size: ModalSize::Large, onclose: move |_| { nav.push(Route::Editor {}); },
            div { class: "flex flex-wrap items-center gap-4",
                p { class: "text-sm text-knot-muted m-0 flex-1", id: "packs-privacy", {t("packs-page-note")} }
                Link { class: "link link-primary", to: Route::Templates {}, {t("route-templates")} }
            }
            ImportPanel {}
            PackManager {}
            if use_ctl().has_document() { MakePackForm {} }
        }
    }
}

fn integrity_id(i: &Integrity) -> &'static str {
    match i {
        Integrity::Verified { .. } => "packs-integrity-verified",
        Integrity::Unsealed { .. } => "packs-integrity-unsealed",
        Integrity::Mismatch { .. } => "packs-integrity-mismatch",
    }
}

/// Import pack…, then the report of what was picked.
#[component]
pub fn ImportPanel() -> Element {
    let packs = use_packs();
    let doc = use_doc();
    let mut pending: Signal<Option<Rc<PackPreview>>> = use_signal(|| None);
    let import = move |_| {
        let p = doc.platform();
        spawn(async move {
            match p.store.import_file(&KNOTPACK_FILTER).await {
                Ok(Some(opened)) => match packs.preview(&opened.bytes) {
                    Ok(preview) => pending.set(Some(Rc::new(preview))),
                    Err(e) => doc.toast(tf("packs-import-failed", &[("msg", e.into())]), true),
                },
                Ok(None) => {}
                Err(e) => {
                    if let Some(m) = platform_error(&e) {
                        doc.toast(m, true);
                    }
                }
            }
        });
    };
    rsx! {
        section { aria_labelledby: "packs-import-heading",
            h2 { id: "packs-import-heading", class: "{H2}", {t("packs-import")} }
            p { class: "{NOTE}", {t("packs-import-note")} }
            button { r#type: "button", class: "{PAGE_BTN}", id: "packs-import", onclick: import, {t("packs-import")} }
            if pending.read().is_some() { PreviewReport { pending } }
        }
    }
}

/// The validation report of a picked `.knotpack`, with Install and Cancel.
#[component]
pub fn PreviewReport(pending: Signal<Option<Rc<PackPreview>>>) -> Element {
    let packs = use_packs();
    let doc = use_doc();
    let Some(p) = pending.read().clone() else { return rsx! {} };
    let m = &p.user.pack.manifest;
    let licence = m.licence.clone().unwrap_or_else(|| t("packs-no-licence"));
    let meta = tf(
        "packs-preview-meta",
        &[("id", m.id.clone().into()), ("version", m.version.clone().into()), ("licence", licence.into())],
    );
    let issues: Vec<(bool, String)> = p
        .issues
        .iter()
        .map(|i| (i.severity == IssueSeverity::Error, format!("{} · {}{} — {}", i.code, i.file, i.path, i.message)))
        .collect();
    let shadows: Vec<String> = p.shadows.iter().map(|s| format!("{} → {}", s.id, s.hides.join(", "))).collect();
    let ok = p.installable();
    let p2 = p.clone();
    let install = move |_| {
        if let Some(name) = packs.install(&p2) {
            if let Some(error) = packs.storage_error.peek().clone() {
                doc.toast(error, true);
            } else {
                doc.toast(tf("packs-imported", &[("name", name.into())]), false);
            }
            pending.set(None);
        }
    };
    rsx! {
        div {
            class: "card card-border border-knot-border bg-base-100 my-3",
            id: "pack-preview",
            role: "region",
            aria_label: t("packs-preview-label"),
            div { class: "card-body p-3 gap-1 text-base [&>p]:grow-0",
                h3 { class: "card-title text-base m-0", {tf("packs-preview-title", &[("name", m.name.clone().into())])} }
                p { class: "text-sm text-knot-muted m-0", "{meta}" }
                p { class: "text-sm m-0", "data-integrity": p.integrity.as_str(), {t(integrity_id(&p.integrity))} }
                if let Some(v) = p.replaces.clone() { p { class: "m-0", {tf("packs-preview-replaces", &[("version", v.into())])} } }
                if issues.is_empty() { p { class: "m-0", {t("packs-preview-ok")} } }
                if p.errors() > 0 { p { class: "text-error font-semibold m-0", {crate::t!("packs-preview-errors", n = p.errors())} } }
                if p.warnings() > 0 { p { class: "text-warning m-0", {crate::t!("packs-preview-warnings", n = p.warnings())} } }
                if !issues.is_empty() {
                    ul { class: "list-disc ps-5 text-sm m-0",
                        for (k, (error, text)) in issues.into_iter().enumerate() {
                            li { key: "{k}", class: if error { "text-error font-semibold" } else { "text-warning" }, "{text}" }
                        }
                    }
                }
                if !shadows.is_empty() {
                    p { class: "m-0", {crate::t!("packs-preview-shadows", n = shadows.len())} }
                    ul { class: "list-disc ps-5 text-sm m-0",
                        for (k, s) in shadows.into_iter().enumerate() { li { key: "{k}", code { "{s}" } } }
                    }
                }
                div { class: "card-actions mt-2",
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| pending.set(None), {t("packs-cancel")} }
                    button { r#type: "button", class: "btn btn-sm btn-primary", id: "packs-install", disabled: !ok, onclick: install, {t("packs-install")} }
                }
            }
        }
    }
}

/// The installed packs.
#[component]
pub fn PackManager() -> Element {
    let packs = use_packs();
    let set = packs.set.read().clone();
    let mut ids: Vec<String> = set.bundled_packs().iter().map(|p| p.id().to_owned()).collect();
    ids.extend(set.user().iter().map(|u| u.pack.id().to_owned()));
    rsx! {
        section { id: "packs", aria_labelledby: "packs-heading",
            h2 { id: "packs-heading", class: "{H2}", {t("packs-title")} }
            if let Some(error) = packs.storage_error.read().clone() {
                p { class: "text-error", role: "status", "{error}" }
                p { class: "text-knot-muted", {t("packs-not-kept")} }
            }
            ul { class: "list bg-base-100 rounded-box border border-knot-border",
                for id in ids { PackRow { key: "{id}", id } }
            }
        }
    }
}

/// One installed pack.
#[component]
fn PackRow(id: String) -> Element {
    let packs = use_packs();
    let doc = use_doc();
    let mut confirming = use_signal(|| false);
    let set = packs.set.read().clone();
    let user = set.user().iter().find(|u| u.pack.id() == id).cloned();
    let bundled = set.bundled_packs().into_iter().find(|p| p.id() == id);
    let Some(p) = user.as_ref().map(|u| (*u.pack).clone()).or(bundled) else { return rsx! {} };
    let counts = tf(
        "packs-counts",
        &[
            ("templates", p.templates.len().into()),
            ("lessons", p.lessons.len().into()),
            ("exercises", p.exercises.len().into()),
            ("corpus", p.corpus.len().into()),
        ],
    );
    let presets = crate::t!("packs-presets", n = p.presets.len());
    let licence = p.manifest.licence.clone().unwrap_or_else(|| t("packs-no-licence"));
    let enabled = user.as_ref().is_none_or(|u| u.enabled);
    let big = user.as_ref().is_some_and(|u| u.zip.len() > MAX_STORED_ZIP);
    let integrity = user.as_ref().map(|u| u.integrity.clone());
    let shadows: Vec<String> = set.shadows(&id).into_iter().map(|s| s.id).collect();
    let source = if user.is_some() { t("packs-source-imported") } else { t("packs-bundled") };
    let export = {
        let id = id.clone();
        move |_| {
            let Some((name, bytes)) = packs.set.peek().export(&id) else { return };
            let platform = doc.platform();
            let title = id.clone();
            doc.bg(async move {
                match platform.store.export(&name, archive::MIME, &bytes).await {
                    Ok(knotwork_platform::ExportOutcome::Cancelled) => {}
                    Ok(_) => doc.toast(tf("packs-exported", &[("name", title.into())]), false),
                    Err(e) => {
                        if let Some(m) = platform_error(&e) {
                            doc.toast(m, true);
                        }
                    }
                }
            });
        }
    };
    let toggle = {
        let id = id.clone();
        move |e: FormEvent| packs.set_enabled(&id, e.checked())
    };
    let remove = {
        let id = id.clone();
        move |_| packs.remove(&id)
    };
    rsx! {
        // `disabled` stays as the e2e hook for a switched-off pack.
        li { "data-pack": "{id}", class: if enabled { "list-row" } else { "list-row disabled" },
            div { class: "list-col-grow min-w-0",
                div { class: if enabled { "flex flex-wrap items-center gap-2" } else { "flex flex-wrap items-center gap-2 opacity-60" },
                    strong { "{p.manifest.name} {p.manifest.version}" }
                    code { "{id}" }
                    span { class: "badge badge-sm badge-outline", "data-testid": "badge", "{source}" }
                }
                p { class: "text-sm text-knot-muted m-0",
                    "{counts}, {presets}"
                    " · "
                    {tf("templates-licence", &[("licence", licence.into())])}
                    if let Some(i) = integrity { " · " span { "data-integrity": i.as_str(), {t(integrity_id(&i))} } }
                }
                if !shadows.is_empty() && enabled {
                    p { class: "text-sm text-knot-muted m-0", {tf("packs-shadows", &[("n", shadows.len().into()), ("ids", shadows.join(", ").into())])} }
                }
                if big { p { class: "text-sm text-knot-muted m-0", {t("packs-not-kept")} } }
            }
            div { class: "flex flex-wrap items-center gap-2",
                if user.is_some() {
                    label { class: "label cursor-pointer gap-2",
                        input { r#type: "checkbox", class: "toggle toggle-sm", checked: enabled, "data-enable": "{id}", onchange: toggle }
                        {t("packs-enabled")}
                    }
                }
                button { r#type: "button", class: "btn btn-sm", "data-export": "{id}", onclick: export, {t("packs-export")} }
                if user.is_some() && id != DEFAULT_PACK_ID {
                    if confirming() {
                        div { role: "group", aria_label: t("creation-pack-remove-title"),
                            p { role: "status", {tf("creation-pack-remove-note", &[("name", p.manifest.name.clone().into())])} }
                            button { r#type: "button", class: "btn btn-sm btn-error", "data-confirm-remove": "{id}", onclick: remove,
                                {tf("creation-pack-remove-confirm", &[("name", p.manifest.name.clone().into())])}
                            }
                            button { r#type: "button", class: "btn btn-sm", onclick: move |_| confirming.set(false), {t("packs-cancel")} }
                        }
                    } else {
                        button { r#type: "button", class: "btn btn-sm btn-error", "data-remove": "{id}", onclick: move |_| confirming.set(true), {t("packs-remove")} }
                    }
                }
            }
        }
    }
}

/// "Save my work as a pack": the open Design, its Style, the user Materials.
#[component]
pub fn MakePackForm() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let mut spec = use_signal(PackSpec::default);
    let capsules = ctl.session.read().doc.document.design.capsule_library.len();
    let materials = doc
        .platform()
        .prefs
        .get(crate::core::fab_export::pref::USER_MATERIALS)
        .map(|j| crate::core::fab_export::parse_user_materials(&j))
        .unwrap_or_default();
    let n_materials = materials.len();
    let save = move |_| {
        let content =
            UserContent { document: Some(ctl.session.peek().doc.document.clone()), materials: materials.clone() };
        let s = spec.peek().clone();
        match make_pack(&s, &content) {
            Err(e) => doc.toast(e.text(), true),
            Ok((name, bytes)) => {
                let platform = doc.platform();
                let title = if s.name.trim().is_empty() { s.id.clone() } else { s.name.clone() };
                doc.bg(async move {
                    match platform.store.export(&name, archive::MIME, &bytes).await {
                        Ok(knotwork_platform::ExportOutcome::Cancelled) => {}
                        Ok(_) => doc.toast(tf("packs-make-saved", &[("name", title.into())]), false),
                        Err(e) => {
                            if let Some(m) = platform_error(&e) {
                                doc.toast(m, true);
                            }
                        }
                    }
                });
            }
        }
    };
    rsx! {
        section { id: "pack-make", aria_labelledby: "pack-make-heading",
            h2 { id: "pack-make-heading", class: "{H2}", {t("packs-make-title")} }
            p { class: "{NOTE}", {t("packs-make-note")} }
            MakeFields { spec }
            fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
                legend { class: "fieldset-legend", {t("packs-make-include")} }
                label { class: "label cursor-pointer gap-2",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: spec.read().design, onchange: move |e: FormEvent| spec.write().design = e.checked() }
                    {crate::t!("packs-make-design", capsules = capsules)}
                }
                label { class: "label cursor-pointer gap-2",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: spec.read().style, onchange: move |e: FormEvent| spec.write().style = e.checked() }
                    {t("packs-make-style")}
                }
                label { class: "label cursor-pointer gap-2",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: spec.read().materials, disabled: n_materials == 0, onchange: move |e: FormEvent| spec.write().materials = e.checked() }
                    {crate::t!("packs-make-materials", n = n_materials)}
                }
            }
            button { r#type: "button", class: "btn btn-sm btn-primary", id: "pack-make-save", onclick: save, {t("packs-make-save")} }
        }
    }
}

/// Id, name and licence of the pack to make.
#[component]
fn MakeFields(spec: Signal<PackSpec>) -> Element {
    let s = spec.read().clone();
    rsx! {
        div { class: "grid grid-cols-[auto_1fr] items-center gap-x-3 gap-y-1 my-3 text-sm",
            label { class: "label", r#for: "pack-make-id", {t("packs-make-id")} }
            input { r#type: "text", id: "pack-make-id", class: "input input-sm w-full", value: "{s.id}", spellcheck: false, oninput: move |e: FormEvent| spec.write().id = e.value() }
            label { class: "label", r#for: "pack-make-name", {t("packs-make-name")} }
            input { r#type: "text", id: "pack-make-name", class: "input input-sm w-full", value: "{s.name}", oninput: move |e: FormEvent| spec.write().name = e.value() }
            label { class: "label", r#for: "pack-make-licence", {t("packs-make-licence")} }
            input { r#type: "text", id: "pack-make-licence", class: "input input-sm w-full", value: "{s.licence}", spellcheck: false, oninput: move |e: FormEvent| spec.write().licence = e.value() }
        }
    }
}
