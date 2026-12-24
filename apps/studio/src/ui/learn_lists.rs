//! Learn's education sections: lesson flows with
//! Start and Resume (from the stored Checkpoint), and the
//! exercises of the loaded packs.

use dioxus::prelude::*;

use super::ctl::use_ctl;
use super::learn::{self, use_learn};
use super::lifecycle::use_doc;
use super::packs::use_packs;
use super::templates::{BODY, CARD, GRID, H2, NOTE};
use crate::core::lesson::LessonRun;
use crate::i18n::{t, tf};

/// Every lesson flow of the loaded packs.
#[component]
pub fn LessonList() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let packs = use_packs();
    let set = packs.set.read().clone();
    let platform = doc.platform();
    let flows: Vec<_> =
        set.lessons().into_iter().map(|f| (f.clone(), learn::stored_checkpoint(&platform, &f.id))).collect();
    let mut epoch = use_signal(|| 0u32);
    let _ = epoch();
    rsx! {
        section { id: "lessons", aria_labelledby: "lessons-heading",
            h2 { id: "lessons-heading", class: "{H2}", {t("lessons-title")} }
            p { class: "{NOTE}", {t("lessons-note")} }
            ul { class: "grid gap-3 list-none p-0",
                for (flow, cp) in flows {
                    li { key: "{flow.id}", class: "{CARD}", "data-testid": "template-card", "data-flow": "{flow.id}",
                        div { class: "{BODY}",
                            h3 { class: "card-title text-base m-0", {t(&flow.title_id)} }
                            p { class: "text-sm text-knot-muted m-0", {tf("lessons-steps", &[("n", flow.steps.len().into())])} }
                            if !flow.curriculum_tags.is_empty() {
                                ul { class: "flex flex-wrap gap-x-4 gap-y-1 list-none p-0 m-0",
                                    for (i, tag) in flow.curriculum_tags.iter().enumerate() {
                                        li { key: "{i}", class: "text-sm text-knot-muted", "{tag}" }
                                    }
                                }
                            }
                            div { class: "card-actions mt-auto",
                                button {
                                    r#type: "button",
                                    class: "btn btn-sm btn-primary",
                                    onclick: {
                                        let flow = flow.clone();
                                        move |_| {
                                            let run = LessonRun::new(flow.clone(), 0);
                                            learn::start(ctl, doc, &packs.set.peek(), run);
                                            navigator().push(super::Route::Editor {});
                                        }
                                    },
                                    {t("lessons-start")}
                                }
                                if let Some(cp) = cp.clone() {
                                    button {
                                        r#type: "button",
                                        class: "btn btn-sm",
                                        onclick: {
                                            let flow = flow.clone();
                                            move |_| {
                                                let run = LessonRun::resume(flow.clone(), &cp);
                                                learn::start(ctl, doc, &packs.set.peek(), run);
                                                navigator().push(super::Route::Editor {});
                                            }
                                        },
                                        {tf("lessons-resume", &[("n", (cp.step + 1).into())])}
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn btn-sm",
                                        onclick: {
                                            let id = flow.id.clone();
                                            move |_| {
                                                learn::reset_checkpoint(&doc.platform(), &id);
                                                epoch += 1;
                                            }
                                        },
                                        {t("lessons-reset")}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The exercises of the loaded packs.
#[component]
pub fn ExerciseList() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let learn = use_learn();
    let packs = use_packs();
    let set = packs.set.read().clone();
    let items: Vec<(String, String, String)> =
        set.exercises().into_iter().map(|e| (e.id.clone(), t(&e.title_id), t(&e.prompt_id))).collect();
    rsx! {
        section { id: "exercises", aria_labelledby: "exercises-heading",
            h2 { id: "exercises-heading", class: "{H2}", {t("exercises-title")} }
            p { class: "{NOTE}", {t("exercises-note")} }
            ul { class: "{GRID}",
                for (id, title, prompt) in items {
                    li { key: "{id}", class: "{CARD}", "data-testid": "template-card", "data-exercise": "{id}",
                        div { class: "{BODY}",
                            h3 { class: "card-title text-base m-0", "{title}" }
                            p { class: "text-sm m-0", "{prompt}" }
                            div { class: "card-actions mt-auto",
                                button {
                                    r#type: "button",
                                    class: "btn btn-sm btn-primary",
                                    onclick: move |_| {
                                        super::exercise::start_exercise(ctl, doc, learn, &id, &packs.set.peek());
                                        navigator().push(super::Route::Editor {});
                                    },
                                    {t("exercises-start")}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
