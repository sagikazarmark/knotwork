//! `/help`: first-edit walkthrough, shortcuts and domain glossary.
//! **About** includes the attribution because the
//! app ships bytes under a licence that asks to be shown with them: the
//! typeface worksheet PDFs embed (OFL-1.1 §2 — its copyright
//! line and licence text travel with every copy of the font). The CLI's
//! `knotwork licences` prints the same.

use dioxus::prelude::*;

use crate::i18n::{t, tf};
use crate::ui::Route;

/// First-use help, learning routes and About (including bundled licences).
#[component]
pub fn HelpPage() -> Element {
    let version = env!("CARGO_PKG_VERSION");
    rsx! {
        main { class: "page p-8 max-w-[50rem] overflow-auto h-dvh",
            h1 { class: "text-2xl font-bold mb-3", {t("route-help")} }
            Link { class: "link link-primary", to: Route::Editor {}, {t("ui-back-to-editor")} }
            section { class: "mt-8", aria_labelledby: "help-first-edit",
                h2 { id: "help-first-edit", class: "text-xl font-bold mb-2", {t("creation-help-first")} }
                ol { class: "list-decimal ps-6 space-y-3",
                    for id in ["creation-help-start", "creation-help-break", "creation-help-observe", "creation-help-undo", "creation-help-save"] {
                        li { {t(id)} }
                    }
                }
                Link { class: "link link-primary inline-block mt-3", to: Route::NewDocument {}, {t("new-document-title")} }
            }
            section { class: "mt-8", aria_labelledby: "help-shortcuts",
                h2 { id: "help-shortcuts", class: "text-xl font-bold mb-2", {t("creation-help-shortcuts")} }
                p { class: "my-2", {t("creation-help-key-scope")} }
                dl { class: "grid grid-cols-[auto_1fr] gap-x-5 gap-y-2",
                    for (keys, id) in [
                        ("Ctrl / ⌘ + N", "doc-new"), ("Ctrl / ⌘ + O", "doc-open"),
                        ("Ctrl / ⌘ + S", "doc-save"), ("Ctrl / ⌘ + Z", "ui-undo"),
                        ("Ctrl / ⌘ + Shift + Z", "ui-redo"), ("Ctrl / ⌘ + 0", "creation-help-fit"),
                    ] { dt { kbd { "{keys}" } } dd { {t(id)} } }
                }
                p { class: "my-3", {t("creation-help-canvas-keys")} }
            }
            section { class: "mt-8", aria_labelledby: "help-glossary",
                h2 { id: "help-glossary", class: "text-xl font-bold mb-2", {t("creation-help-glossary")} }
                dl { class: "space-y-2",
                    for (term_id, note_id) in [
                        ("creation-term-document", "creation-term-document-note"),
                        ("creation-term-design", "creation-term-design-note"),
                        ("creation-term-source", "creation-term-source-note"),
                        ("creation-term-scaffold", "creation-term-scaffold-note"),
                        ("creation-term-knot", "creation-term-knot-note"),
                        ("creation-term-pivot", "creation-term-pivot-note"),
                        ("creation-term-break", "creation-term-break-note"),
                        ("creation-term-mask", "creation-term-mask-note"),
                        ("creation-term-strand", "creation-term-strand-note"),
                        ("creation-term-crossing", "creation-term-crossing-note"),
                        ("creation-term-style", "creation-term-style-note"),
                        ("creation-term-view", "creation-term-view-note"),
                        ("creation-term-artifact", "creation-term-artifact-note"),
                    ] {
                        div { dt { class: "font-semibold", {t(term_id)} }
                            dd { {t(note_id)} }
                        }
                    }
                }
            }
            section { class: "mt-8", aria_labelledby: "help-learning",
                h2 { id: "help-learning", class: "text-xl font-bold mb-2", {t("creation-help-learning")} }
                p { class: "my-2", {t("creation-help-learning-note")} }
                Link { class: "link link-primary", to: Route::Learn {}, {t("studio-learn")} }
                h3 { class: "text-lg font-bold mt-4 mb-1", {t("playback-title")} }
                p { class: "my-2", {t("creation-help-playback")} }
                p { class: "my-2", {t("creation-help-playback-keys")} }
                Link { class: "link link-primary", to: Route::Editor {}, {t("ui-back-to-editor")} }
            }
            section { class: "mt-8", "aria-labelledby": "about-h",
                h2 { id: "about-h", class: "text-xl font-bold mb-2", {t("about-title")} }
                p { class: "my-2", {tf("about-version", &[("version", version.into())])} }
                p { class: "my-2", {t("about-code-licence")} }
                h3 { class: "text-lg font-bold mt-4 mb-1", {t("about-typeface-title")} }
                p { class: "my-2",
                    {tf("about-typeface", &[("family", knotwork_fonts::FAMILY.into())])}
                }
                p { class: "my-2 text-sm opacity-80",
                    {tf("about-typeface-source", &[("source", knotwork_fonts::SOURCE.into()), ("sha256", knotwork_fonts::SHA256.into())])}
                }
                details { class: "my-2",
                    summary { class: "cursor-pointer link", {t("about-typeface-licence")} }
                    pre { class: "mt-2 p-3 text-xs whitespace-pre-wrap bg-base-200 rounded", {knotwork_fonts::OFL} }
                }
            }
        }
    }
}
