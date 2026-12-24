//! The lesson runner panel: step list, the step's
//! instruction and locks, predict-then-reveal questions (a number, −1/0/+1,
//! or a Validity choice; Skip), Reveal with "You said …; it is …" feedback,
//! the step's Facts and corpus card, Next step; plus the canvas overlay of
//! the reveal (Strand numbers, ringed Crossings, the Break-delta Pivot).

use dioxus::prelude::*;
use knotwork_format::pack::{AnswerValue, RevealKind};

use super::ctl::use_ctl;
use super::learn::{self, use_learn};
use super::lifecycle::use_doc;
use super::packs::use_packs;
use crate::core::explain_text::{Focus, explain_lines};
use crate::core::lesson::{
    AnswerKind, Guess, LessonRun, VALIDITY_CHOICES, fact_kind, parse_guess, strand_label_points, validity_choice_id,
};
use crate::i18n::{t, tf};

fn num(v: f64) -> String {
    knotwork_geom::format_number(v, 3)
}

/// A value in words: a count, a signed delta, or a Validity.
fn value_text(v: AnswerValue, kind: AnswerKind) -> String {
    match (v, kind) {
        (AnswerValue::Validity(k), _) => t(validity_choice_id(k)),
        (AnswerValue::Count(n), AnswerKind::Delta) if n > 0 => format!("+{n}"),
        (AnswerValue::Count(n), AnswerKind::Delta) if n < 0 => format!("−{}", n.unsigned_abs()),
        (AnswerValue::Count(n), _) => crate::i18n::num(n as f64, 0),
    }
}

fn guess_text(g: i64, kind: AnswerKind) -> String {
    match kind {
        AnswerKind::Validity => {
            VALIDITY_CHOICES.get(g as usize).map_or_else(|| g.to_string(), |k| t(validity_choice_id(*k)))
        }
        _ => value_text(AnswerValue::Count(g), kind),
    }
}

/// The feedback line of one question (`prediction-correct` /
/// `prediction-off-by`).
pub fn outcome_text(q: usize, run: &LessonRun) -> String {
    let Some(o) = run.run.outcomes.get(q) else { return String::new() };
    let kind = run.questions().get(q).map_or(AnswerKind::Count, |p| AnswerKind::of(&p.answer_from));
    let Ok(answer) = &o.answer else { return t("prediction-not-computable") };
    let answer = value_text(*answer, kind);
    match o.guess {
        Guess::Skipped => tf("prediction-skipped", &[("answer", answer.into())]),
        Guess::Value(g) => tf(
            if o.correct { "prediction-correct" } else { "prediction-off-by" },
            &[("guess", guess_text(g, kind).into()), ("answer", answer.into())],
        ),
    }
}

/// One question: its prompt and input, Skip, and after the reveal the feedback.
#[component]
fn Question(index: usize) -> Element {
    let learn = use_learn();
    let lesson = learn.lesson.read();
    let Some(run) = lesson.as_ref() else { return rsx! {} };
    let Some(q) = run.questions().get(index).cloned() else { return rsx! {} };
    let kind = AnswerKind::of(&q.answer_from);
    let revealed = run.run.revealed;
    let guess = run.run.guesses.get(index).copied().flatten();
    let outcome = run.run.outcomes.get(index).map(|o| (outcome_text(index, run), o.correct));
    drop(lesson);
    let input_id = format!("lesson-q{index}");
    let set = move |g: Option<Guess>| {
        let mut lesson = learn.lesson;
        if let Some(r) = lesson.write().as_mut() {
            r.run.set_guess(index, g);
        }
    };
    let skipped = guess == Some(Guess::Skipped);
    rsx! {
        div { class: "my-3", "data-testid": "lesson-question", "data-question": "{index}",
            if kind == AnswerKind::Validity {
                fieldset { class: "fieldset border border-knot-border rounded-box p-2 text-base", disabled: revealed,
                    legend { class: "fieldset-legend text-base", {t(&q.ask_id)} }
                    for (i, k) in VALIDITY_CHOICES.into_iter().enumerate() {
                        label { key: "{i}", class: "label cursor-pointer gap-2 text-base-content",
                            input {
                                r#type: "radio",
                                class: "radio radio-sm",
                                name: "{input_id}",
                                checked: guess == Some(Guess::Value(i as i64)),
                                onchange: move |_| set(Some(Guess::Value(i as i64))),
                            }
                            {t(validity_choice_id(k))}
                        }
                    }
                }
            } else {
                label { class: "block font-semibold mb-1", r#for: "{input_id}", {t(&q.ask_id)} }
                div { class: "flex flex-wrap items-center gap-2 my-1",
                    input {
                        id: "{input_id}",
                        class: "input text-2xl text-center w-24",
                        r#type: "text",
                        inputmode: "numeric",
                        autocomplete: "off",
                        size: "4",
                        disabled: revealed,
                        placeholder: if kind == AnswerKind::Delta { "−1, 0, +1" } else { "?" },
                        value: match guess { Some(Guess::Value(v)) => guess_text(v, kind), _ => String::new() },
                        oninput: move |e| set(parse_guess(&e.value()).map(Guess::Value)),
                        onkeydown: move |e| e.stop_propagation(),
                    }
                }
            }
            if !revealed {
                button {
                    r#type: "button",
                    class: if skipped { "btn btn-sm btn-primary btn-active" } else { "btn btn-sm btn-ghost" },
                    aria_pressed: if skipped { "true" } else { "false" },
                    onclick: move |_| set(if skipped { None } else { Some(Guess::Skipped) }),
                    {t("lesson-skip")}
                }
            }
            if let Some((text, ok)) = outcome {
                // `ok` / `off` stay as the e2e hooks (`[data-testid=outcome].ok`).
                p { class: if ok { OUTCOME_OK } else { OUTCOME_OFF }, "data-testid": "outcome", role: "status",
                    if ok { "✓ " } else { "✗ " }
                    "{text}"
                }
            }
        }
    }
}

/// The feedback line after a reveal, right: daisyUI's soft alert, plus the
/// `ok` / `off` tokens the e2e scripts look for.
pub const OUTCOME_OK: &str = "alert alert-soft alert-success text-base font-semibold my-2 ok";
/// … and off the mark.
pub const OUTCOME_OFF: &str = "alert alert-soft alert-warning text-base font-semibold my-2 off";

/// The step's Facts after the reveal (`facts_shown`; all context Facts when empty).
#[component]
fn StepFacts() -> Element {
    let ctl = use_ctl();
    let learn = use_learn();
    let lesson = learn.lesson.read();
    let Some(run) = lesson.as_ref() else { return rsx! {} };
    if !run.shows(|r| matches!(r, RevealKind::ShowFacts)) {
        return rsx! {};
    }
    let kinds = run.current().facts_shown.clone();
    let pivot = run.focus_pivot();
    drop(lesson);
    let s = ctl.session.read();
    let d = ctl.derived.read();
    let Some(knot) = d.knot.clone().filter(|_| d.knot_for == s.doc.design_rev) else {
        return rsx! { p { class: "text-sm text-knot-muted", {t("canvas-updating")} } };
    };
    let sym: Vec<knotwork_core::SymmetryOp> = s.editor.symmetry.iter().copied().collect();
    let focus = Focus { pivot, ..Focus::default() };
    let lines: Vec<_> = explain_lines(s.doc.design(), &knot, &sym, focus, true)
        .into_iter()
        .filter(|l| kinds.is_empty() || kinds.iter().any(|k| k == fact_kind(l.id)))
        .collect();
    drop(s);
    drop(d);
    rsx! {
        h4 { class: "text-base font-semibold mt-3 mb-1", {t("lesson-facts")} }
        ul { class: "list-disc ps-4 m-0",
            for (i, l) in lines.into_iter().enumerate() {
                li { key: "{i}-{l.id}", class: "mb-1 leading-snug", "data-fact": l.id, "{l.text}" }
            }
        }
    }
}

/// The runner.
#[component]
pub fn LessonRunner() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let learn = use_learn();
    let packs = use_packs();
    let lesson = learn.lesson.read();
    let Some(run) = lesson.as_ref() else { return rsx! {} };
    let title = t(&run.flow.title_id);
    let step = run.current().clone();
    let n = run.step;
    let total = run.len();
    let questions = run.questions().len();
    let revealed = run.run.revealed;
    let can_reveal = run.run.can_reveal();
    let visible = run.run.counts_visible();
    let locks = run.locks();
    let corpus: Option<String> = run.reveals().iter().find_map(|r| match r {
        RevealKind::ShowCorpusEntry { id } => Some(id.clone()),
        _ => None,
    });
    let steps: Vec<(usize, String, bool)> =
        run.flow.steps.iter().enumerate().map(|(i, s)| (i, t(&s.title_id), run.completed.contains(&i))).collect();
    drop(lesson);
    let finished = (learn.finished)();
    let last = n + 1 >= total;
    rsx! {
        section { class: "mb-4", id: "lesson-runner", aria_labelledby: "lesson-title",
            header { class: "flex items-center gap-2",
                h2 { id: "lesson-title", class: "text-base font-semibold m-0 flex-1", "{title}" }
                button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| learn::stop(ctl, learn), {t("lesson-leave")} }
            }
            if total > 1 {
                // `current` stays as the hook of the SSR tests beside `aria-current`.
                ol { class: "flex flex-wrap gap-1 list-none p-0 my-2", "data-testid": "lesson-steps", aria_label: t("lesson-steps"),
                    for (i, name, done) in steps {
                        li { key: "{i}",
                            button {
                                r#type: "button",
                                aria_current: if i == n { "step" },
                                class: if i == n { "btn btn-xs btn-primary btn-active current" } else { "btn btn-xs" },
                                onclick: move |_| learn::go(ctl, doc, learn, &packs.set.peek(), i),
                                if done { "✓ " }
                                "{name}"
                            }
                        }
                    }
                }
                p { class: "text-sm text-knot-muted", {tf("lesson-step-of", &[("n", (n + 1).into()), ("total", total.into())])} }
            }
            h3 { id: "lesson-step-title", class: "text-base font-semibold mt-3 mb-1", {t(&step.title_id)} }
            p { class: "leading-relaxed", {t(&step.instruction_id)} }
            if locks.breaks {
                p { class: "text-sm", span { class: "me-1", aria_hidden: "true", "🔒" } {t("lesson-locked-breaks")} }
            } else if locks.size {
                p { class: "text-sm", span { class: "me-1", aria_hidden: "true", "🔒" } {t("lesson-locked-size")} }
            }
            if questions > 0 {
                div { role: "group", aria_labelledby: "lesson-step-title",
                    if !visible { p { class: "text-sm text-knot-muted", {t("lesson-predict-first")} } }
                    for i in 0..questions {
                        Question { key: "{n}-{i}", index: i }
                    }
                }
                if !revealed {
                    button {
                        r#type: "button",
                        id: "lesson-reveal",
                        class: "btn btn-primary min-w-32 my-2",
                        disabled: !can_reveal,
                        title: if can_reveal { t("lesson-reveal") } else { t("lesson-reveal-disabled") },
                        onclick: move |_| learn::reveal(ctl, learn, &packs.set.peek()),
                        {t("lesson-reveal")}
                    }
                }
            }
            if visible {
                StepFacts {}
                if let Some(id) = corpus {
                    div { class: "my-2", super::corpus::CorpusCard { id, open: false } }
                }
            }
            if finished {
                p { class: OUTCOME_OK, "data-testid": "outcome", role: "status", {t("lesson-finished")} }
            } else {
                button {
                    r#type: "button",
                    id: "lesson-next",
                    class: "btn btn-primary min-w-32 my-2",
                    disabled: questions > 0 && !revealed,
                    onclick: move |_| learn::next(ctl, doc, learn, &packs.set.peek()),
                    {t(if last { "lesson-finish" } else { "lesson-next" })}
                }
            }
        }
    }
}

/// The reveal's marks over the canvas: Strand numbers, Crossings
/// ringed, the Pivot a Break-delta question is about.
#[component]
pub fn RevealOverlay() -> Element {
    let ctl = use_ctl();
    let edu = use_memo(move || ctl.session.read().editor.edu);
    let e = edu();
    if !(e.strand_numbers || e.highlight_crossings || e.focus_pivot.is_some()) {
        return rsx! {};
    }
    let s = ctl.session.read();
    let d = ctl.derived.read();
    let current = d.knot_for == s.doc.design_rev;
    let crossings: Vec<crate::core::geometry::P2> =
        if e.highlight_crossings { s.editor.crossing_at.as_ref().clone() } else { Vec::new() };
    let labels = match (&d.scene, e.strand_numbers && current) {
        (Some(sc), true) => strand_label_points(sc, s.editor.list_offset),
        _ => Vec::new(),
    };
    let focus = e.focus_pivot.zip(s.editor.frame).map(|(p, f)| f.pivot_mm(p));
    let r = d.scene.as_ref().map_or(2.0, |sc| sc.width_mm.max(1.0));
    let font = (r * 1.4).max(3.0);
    drop(s);
    drop(d);
    rsx! {
        g { class: "reveal-overlay", pointer_events: "none", "aria-hidden": "true",
            for (i, c) in crossings.iter().enumerate() {
                circle { key: "c{i}", class: "reveal-crossing", cx: num(c.x), cy: num(c.y), r: num(r * 0.55), fill: "none", stroke: "#b4006e", stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
            }
            if let Some(p) = focus {
                circle { class: "reveal-focus", cx: num(p.x), cy: num(p.y), r: num(r * 1.3), fill: "none", stroke: "#0b5cad", stroke_width: "3", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
            }
            for (s, p) in labels {
                g { key: "s{s}", class: "strand-number", "data-strand-number": "{s + 1}",
                    circle { cx: num(p.x), cy: num(p.y), r: num(font * 0.75), fill: "#ffffff", stroke: "#1b1b1f", stroke_width: "1", vector_effect: "non-scaling-stroke" }
                    text { x: num(p.x), y: num(p.y), font_size: num(font), text_anchor: "middle", dominant_baseline: "central", fill: "#1b1b1f", font_weight: "700", "{s + 1}" }
                }
            }
        }
    }
}
