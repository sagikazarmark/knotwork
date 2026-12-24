//! The exercise runner: the prompt, an answer field for a
//! prediction, hints one at a time, Check against the hidden answer, and
//! Reveal (the count, the answer Design drawn beside the learner's, or the
//! Strands a fingerprint answer asks for). Results are not stored.

use dioxus::prelude::*;
use knotwork_format::pack::HiddenAnswer;

use super::ctl::use_ctl;
use super::learn::use_learn;
use super::lesson::{OUTCOME_OFF, OUTCOME_OK};
use super::lifecycle::use_doc;
use super::packs::use_packs;
use crate::core::exercise::{CheckResult, ExerciseMode, ExerciseRun, fingerprint_summary};
use crate::core::lesson::parse_guess;
use crate::i18n::{t, tf};

/// Starts an exercise: its Design as a new Untitled Document, the runner open.
pub fn start_exercise(
    ctl: super::ctl::Ctl,
    doc: super::lifecycle::DocCtl,
    _learn: super::learn::LearnCtl,
    id: &str,
    packs: &crate::core::packs::PackSet,
) {
    let Some(ex) = packs.exercise(id) else { return };
    let mut document = ex.design.clone();
    document.meta.template = false;
    doc.load_learning(
        ctl,
        crate::core::doc_io::Loaded {
            document,
            lifecycle: crate::core::lifecycle::Lifecycle::untitled(doc.fresh_id()),
            notices: vec![],
        },
        super::learn::LearningAdoption::Exercise(ExerciseRun::new(ex)),
        true,
    );
}

#[component]
fn Reveal() -> Element {
    let doc = use_doc();
    let ctl = use_ctl();
    let learn = use_learn();
    let packs = use_packs();
    let Some(run) = learn.exercise.read().clone() else { return rsx! {} };
    let set = packs.set.read().clone();
    let Some(ex) = set.exercise(&run.id) else { return rsx! {} };
    match &ex.answer {
        HiddenAnswer::StrandCount(n) => {
            rsx! { p { class: OUTCOME_OK, "data-testid": "outcome", {crate::t!("exercise-answer-strands", n = *n)} } }
        }
        HiddenAnswer::CrossingCount(n) => {
            rsx! { p { class: OUTCOME_OK, "data-testid": "outcome", {crate::t!("exercise-answer-crossings", n = *n)} } }
        }
        HiddenAnswer::Design(answer) => {
            let thumb =
                crate::core::templates::thumbnail_svg(answer).ok().map(|s| crate::core::templates::svg_data_url(&s));
            let answer = (**answer).clone();
            rsx! {
                p { class: "my-2", {t("exercise-answer-design")} }
                if let Some(src) = thumb {
                    img { class: "block rounded-box border border-knot-border bg-base-100 max-w-full my-2", src: "{src}", alt: t("exercise-answer-design"), width: "220" }
                }
                button {
                    r#type: "button",
                    class: "btn btn-sm",
                    onclick: move |_| {
                        let mut d = answer.clone();
                        d.meta.template = false;
                        doc.open_untitled(ctl, d, vec![]);
                    },
                    {t("exercise-open-answer")}
                }
            }
        }
        a @ HiddenAnswer::FingerprintSet(_) => {
            let (n, passes) = fingerprint_summary(a).unwrap_or_default();
            let passes: Vec<String> = passes.iter().map(u32::to_string).collect();
            rsx! { p { class: OUTCOME_OK, "data-testid": "outcome", {tf("exercise-answer-fingerprints", &[("n", n.into()), ("passes", passes.join(", ").into())])} } }
        }
    }
}

/// The runner, in the editor's right column while an exercise is open.
#[component]
pub fn ExerciseRunner() -> Element {
    let ctl = use_ctl();
    let learn = use_learn();
    let packs = use_packs();
    let mut guess = use_signal(String::new);
    // The runner stays mounted across inspector changes, but a successful
    // Document adoption invalidates its previous answer draft (even same id).
    let generation = use_memo(move || ctl.session.read().loads);
    use_effect(move || {
        let _ = generation();
        guess.set(String::new());
    });
    let Some(run) = learn.exercise.read().clone() else { return rsx! {} };
    let set = packs.set.read().clone();
    let Some(ex) = set.exercise(&run.id).cloned() else { return rsx! {} };
    let total = ex.hint_ids.len();
    let hints: Vec<String> = ex.hint_ids.iter().take(run.hints_shown).map(|h| t(h)).collect();
    let result = run.result.clone().map(|r| match r {
        CheckResult::Correct => (OUTCOME_OK, t("exercise-correct")),
        CheckResult::NotYet => (OUTCOME_OFF, t("exercise-not-yet")),
        CheckResult::NoGuess => (OUTCOME_OFF, t("exercise-no-guess")),
        CheckResult::Error(e) => (OUTCOME_OFF, tf("exercise-error", &[("msg", e.into())])),
    });
    let counts_strands = matches!(ex.answer, HiddenAnswer::StrandCount(_));
    let source = super::corpus::citation_text(&ex.source);
    let ex2 = ex.clone();
    let check = move |_| {
        let design = ctl.session.peek().doc.design().clone();
        let g = parse_guess(&guess.peek());
        let mut e = learn.exercise;
        if let Some(r) = e.write().as_mut() {
            r.check(&ex2, &design, g);
        }
    };
    rsx! {
        section { class: "mb-4", id: "exercise-runner", aria_labelledby: "exercise-title",
            header { class: "flex items-center gap-2",
                h2 { id: "exercise-title", class: "text-base font-semibold m-0 flex-1", {t(&ex.title_id)} }
                button {
                    r#type: "button",
                    class: "btn btn-sm btn-ghost",
                    onclick: move |_| super::learn::stop(ctl, learn),
                    {t("exercise-leave")}
                }
            }
            p { class: "leading-relaxed", {t(&ex.prompt_id)} }
            if run.mode == ExerciseMode::Predict {
                div { class: "my-3", "data-testid": "lesson-question",
                    label { class: "block font-semibold mb-1", r#for: "exercise-answer", {t(if counts_strands { "exercise-your-strands" } else { "exercise-your-crossings" })} }
                    input {
                        id: "exercise-answer",
                        class: "input text-2xl text-center w-24",
                        r#type: "text",
                        inputmode: "numeric",
                        autocomplete: "off",
                        size: "4",
                        value: "{guess}",
                        oninput: move |e| guess.set(e.value()),
                        onkeydown: move |e| e.stop_propagation(),
                    }
                }
            } else {
                p { class: "text-sm text-knot-muted", {t("exercise-build-note")} }
            }
            div { class: "flex flex-wrap items-center gap-2 my-2",
                button { r#type: "button", id: "exercise-check", class: "btn btn-primary", onclick: check, {t("exercise-check")} }
                button {
                    r#type: "button",
                    id: "exercise-hint",
                    class: "btn",
                    disabled: run.hints_shown >= total,
                    onclick: move |_| {
                        let mut e = learn.exercise;
                        if let Some(r) = e.write().as_mut() {
                            r.hint(total);
                        }
                    },
                    {tf("exercise-hint", &[("n", run.hints_shown.into()), ("total", total.into())])}
                }
                button {
                    r#type: "button",
                    id: "exercise-reveal",
                    class: "btn",
                    disabled: run.revealed,
                    onclick: move |_| {
                        let mut e = learn.exercise;
                        if let Some(r) = e.write().as_mut() {
                            r.reveal();
                        }
                    },
                    {t("exercise-reveal")}
                }
            }
            if let Some((class, text)) = result {
                p { class: "{class}", "data-testid": "outcome", role: "status", "{text}" }
            }
            if !hints.is_empty() {
                ol { class: "list-decimal ps-5 my-2", "data-testid": "hints", aria_label: t("exercise-hints"),
                    for (i, h) in hints.into_iter().enumerate() { li { key: "{i}", class: "mb-1", "{h}" } }
                }
            }
            if run.revealed { Reveal {} }
            p { class: "text-sm text-knot-muted", {tf("exercise-source", &[("source", source.into())])} }
            p { class: "text-sm text-knot-muted", "{ex.licence_note}" }
        }
    }
}
