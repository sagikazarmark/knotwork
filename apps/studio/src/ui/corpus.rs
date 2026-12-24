//! The historical corpus: a corpus entry's card — title,
//! place, date, region, confidence, citation, image licence note and
//! reconstruction notes, never an image — and the browser listing every
//! entry of the loaded packs, each openable read-only or as a copy.

use dioxus::prelude::*;
use knotwork_format::pack::{Citation, Confidence, CorpusRegion, ObjectKind};

use super::packs::use_packs;
use crate::core::packs::date_text;
use crate::i18n::{t, tf};

/// Message id of a region.
pub fn region_id(r: CorpusRegion) -> &'static str {
    match r {
        CorpusRegion::Irish => "corpus-region-irish",
        CorpusRegion::Northumbrian => "corpus-region-northumbrian",
        CorpusRegion::Welsh => "corpus-region-welsh",
        CorpusRegion::Pictish => "corpus-region-pictish",
        CorpusRegion::Scottish => "corpus-region-scottish",
        CorpusRegion::Other => "corpus-region-other",
    }
}

/// Message id of a confidence grade.
pub fn confidence_id(c: Confidence) -> &'static str {
    match c {
        Confidence::Exact => "corpus-confidence-exact",
        Confidence::Close => "corpus-confidence-close",
        Confidence::Schematic => "corpus-confidence-schematic",
    }
}

/// A citation as one line: `Author, Title (Year), locator. Publisher.`
pub fn citation_text(c: &Citation) -> String {
    let mut s = format!("{}, {} ({}), {}.", c.author.trim(), c.title.trim(), c.year.trim(), c.locator.trim());
    if let Some(p) = c.publisher.as_deref().filter(|p| !p.trim().is_empty()) {
        s.push(' ');
        s.push_str(p.trim());
        s.push('.');
    }
    s
}

fn object_text(o: &ObjectKind) -> String {
    match o {
        ObjectKind::ManuscriptFolio { shelfmark, folio } => format!("{shelfmark}, f. {folio}"),
        ObjectKind::Stone { catalogue_no, location } => match location {
            Some(l) => format!("{catalogue_no} ({l})"),
            None => catalogue_no.clone(),
        },
        ObjectKind::Metalwork { museum_no } => museum_no.clone(),
    }
}

/// One entry's card; with `open`, the Open buttons.
#[component]
pub fn CorpusCard(id: String, open: bool) -> Element {
    let packs = use_packs();
    let set = packs.set.read().clone();
    let Some(c) = set.corpus(&id) else { return rsx! {} };
    let e = c.entry.clone();
    let title = t(&e.title_id);
    let date = date_text(&e);
    let cites: Vec<String> = std::iter::once(&e.citation).chain(e.see_also.iter()).map(citation_text).collect();
    let conf = e.reconstruction_confidence;
    let conf_class = match conf {
        Confidence::Exact => "badge badge-sm badge-outline badge-success",
        Confidence::Close => "badge badge-sm badge-outline badge-info",
        Confidence::Schematic => "badge badge-sm badge-outline badge-warning",
    };
    rsx! {
        article {
            class: "card card-border border-knot-border bg-base-100",
            "data-corpus": "{e.id}",
            aria_label: "{title}",
            div { class: "card-body p-3 gap-1 text-base [&>p]:grow-0",
                h4 { class: "card-title text-base m-0", "{title}" }
                p { class: "flex flex-wrap items-center gap-1 m-0",
                    span { class: "badge badge-sm badge-outline", "data-testid": "badge", {t(region_id(e.region))} }
                    span { class: "badge badge-sm badge-outline", "data-testid": "badge", "{date}" }
                    span { class: "{conf_class}", "data-testid": "badge", {t(confidence_id(conf))} }
                }
                p { class: "text-sm text-knot-muted m-0", "{e.place} · {object_text(&e.object)}" }
                h5 { class: "text-sm font-semibold text-knot-muted mt-2 mb-0", {t("corpus-citation")} }
                ul { class: "list-disc ps-5 text-sm m-0",
                    for (i, c) in cites.into_iter().enumerate() { li { key: "{i}", "{c}" } }
                }
                h5 { class: "text-sm font-semibold text-knot-muted mt-2 mb-0", {t("corpus-licence-note")} }
                p { class: "text-sm text-knot-muted m-0", "{e.image_licence_note}" }
                h5 { class: "text-sm font-semibold text-knot-muted mt-2 mb-0", {t("corpus-reconstruction")} }
                p { class: "text-sm text-knot-muted m-0", "{e.reconstruction_notes}" }
                if let Some(r) = e.reviewed_by.as_deref() {
                    p { class: "text-sm text-knot-muted m-0", {tf("corpus-reviewed-by", &[("name", r.to_owned().into())])} }
                }
                if open {
                    CorpusOpen { id: e.id.clone() }
                }
            }
        }
    }
}

/// Open read-only (Breaks and size locked, the citation stays in the
/// Explain panel's context) or as an editable copy, both as a new Untitled
/// Document.
#[component]
fn CorpusOpen(id: String) -> Element {
    let ctl = super::ctl::use_ctl();
    let doc = super::lifecycle::use_doc();
    let packs = use_packs();
    let open = move |read_only: bool, id: String| {
        let set = packs.set.peek().clone();
        let Some(c) = set.corpus(&id) else { return };
        let mut document = c.document.clone();
        document.meta.template = false;
        document.meta.ext.insert("corpus_id".to_owned(), id.clone().into());
        let edu = crate::core::learning::EduView {
            locks: crate::core::learning::Locks { size: read_only, breaks: read_only },
            ..Default::default()
        };
        let mut ui = doc.ui;
        ui.write().after_load =
            Some(crate::core::state::Action::Present(Box::new(crate::core::learning::Presentation {
                edu,
                style: None,
                view: None,
                symmetry: Some(Vec::new()),
                playback: Some(0),
            })));
        doc.open_untitled(
            ctl,
            document,
            vec![t(if read_only { "corpus-opened-read-only" } else { "corpus-opened-copy" })],
        );
        navigator().push(super::Route::Editor {});
    };
    let id2 = id.clone();
    rsx! {
        div { class: "card-actions mt-auto pt-1",
            button { r#type: "button", class: "btn btn-sm btn-primary", onclick: move |_| open(true, id.clone()), {t("corpus-open-read-only")} }
            button { r#type: "button", class: "btn btn-sm", onclick: move |_| open(false, id2.clone()), {t("corpus-open-copy")} }
        }
    }
}

/// The historical corpus: every entry of the loaded packs, oldest
/// first, with an optional region filter; no images.
#[component]
pub fn CorpusBrowser() -> Element {
    let packs = use_packs();
    let mut region: Signal<Option<CorpusRegion>> = use_signal(|| None);
    let set = packs.set.read().clone();
    let mut entries: Vec<(i32, String, CorpusRegion)> =
        set.corpus_entries().into_iter().map(|c| (c.entry.date_range[0], c.entry.id.clone(), c.entry.region)).collect();
    entries.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    let mut regions: Vec<CorpusRegion> = Vec::new();
    for (_, _, r) in &entries {
        if !regions.contains(r) {
            regions.push(*r);
        }
    }
    let shown: Vec<String> =
        entries.into_iter().filter(|(_, _, r)| region().is_none_or(|x| x == *r)).map(|(_, id, _)| id).collect();
    rsx! {
        section { id: "corpus", aria_labelledby: "corpus-heading",
            h2 { id: "corpus-heading", class: "{super::templates::H2}", {t("corpus-title")} }
            p { class: "{super::templates::NOTE}", {t("corpus-note")} }
            div { class: "flex flex-wrap items-center gap-2 my-3", role: "group", aria_label: t("corpus-filter"),
                button {
                    r#type: "button",
                    class: super::templates::pressed_class(region().is_none()),
                    aria_pressed: region().is_none(),
                    onclick: move |_| region.set(None),
                    {t("templates-all")}
                }
                for r in regions {
                    button {
                        key: "{r:?}",
                        r#type: "button",
                        class: super::templates::pressed_class(region() == Some(r)),
                        aria_pressed: region() == Some(r),
                        onclick: move |_| region.set(Some(r)),
                        {t(region_id(r))}
                    }
                }
            }
            div { class: "grid grid-cols-[repeat(auto-fill,minmax(22rem,1fr))] gap-3",
                for id in shown { CorpusCard { key: "{id}", id: id.clone(), open: true } }
            }
        }
    }
}
