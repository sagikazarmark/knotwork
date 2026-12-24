//! The lesson runner's controller: the running
//! [`LessonRun`] and the step's Design as loaded, provided as context at the
//! root, and the operations the runner's buttons perform — open a step
//! (load its Design, apply its locks and the predict presentation), reveal
//! (compute the answers, colour and number the Strands, ring the Crossings,
//! play the construction), next step (checkpoint on the device), resume and
//! reset. Checkpoints go through the platform's device-local Prefs.

use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_format::Document;
use knotwork_format::pack::Checkpoint;
use knotwork_platform::Platform;

use super::ctl::Ctl;
use super::lifecycle::DocCtl;
use crate::core::derive::ViewKind;
use crate::core::doc_io::Loaded;
use crate::core::learning::{EduView, Presentation};
use crate::core::lesson::step_presentation;
use crate::core::lesson::{Guess, LessonRun, design_document};
use crate::core::lifecycle::Lifecycle;
use crate::core::packs::PackSet;
use crate::core::state::{Action, InspectorCategory};
use crate::i18n::{t, tf};

/// The running lesson, provided as context at the root.
#[derive(Clone, Copy)]
pub struct LearnCtl {
    /// The flow being run.
    pub lesson: Signal<Option<LessonRun>>,
    /// The current step's Document as loaded (Break deltas and the base
    /// Style come from it).
    pub template: Signal<Option<Rc<Document>>>,
    /// The flow's last step was completed.
    pub finished: Signal<bool>,
    /// The exercise being worked on.
    pub exercise: Signal<Option<crate::core::exercise::ExerciseRun>>,
}

impl LearnCtl {
    /// The controller, optionally with a running lesson.
    pub fn new(run: Option<LessonRun>, template: Option<Document>) -> LearnCtl {
        LearnCtl {
            lesson: Signal::new(run),
            template: Signal::new(template.map(Rc::new)),
            finished: Signal::new(false),
            exercise: Signal::new(None),
        }
    }
}

/// Prepared learning state owned by a pending Document adoption. No live
/// runner, presentation or inspector state changes until adoption succeeds.
#[derive(Clone, Debug, PartialEq)]
pub enum LearningAdoption {
    /// A lesson step, with its unmodified base Style for Reveal/Leave.
    Lesson { run: Box<LessonRun>, template: Rc<Document>, presentation: Box<Presentation>, open: bool },
    /// An exercise starts with the adopted Document's ordinary presentation.
    Exercise(crate::core::exercise::ExerciseRun),
}

impl LearningAdoption {
    pub(super) fn activate(self, ctl: Ctl, mut learn: LearnCtl) {
        clear_runner(learn);
        let open = match self {
            Self::Lesson { run, template, presentation, open } => {
                let title = t(&run.current().title_id);
                let text = tf("lesson-step-opened", &[("n", (run.step + 1).into()), ("title", title.into())]);
                learn.lesson.set(Some(*run));
                learn.template.set(Some(template));
                ctl.act(Action::Present(presentation));
                announce(ctl, text);
                open
            }
            Self::Exercise(run) => {
                learn.exercise.set(Some(run));
                true
            }
        };
        if open {
            ctl.act(Action::OpenInspector(InspectorCategory::Learn));
            focus_adopted_learning(ctl);
        }
    }
}

/// A start can originate in a route that unmounts immediately, so the task
/// belongs to the root. Wait for both adoption's render and modal dismissal;
/// later answers/steps never enqueue another focus request.
fn focus_adopted_learning(ctl: Ctl) {
    let generation = ctl.session.peek().loads;
    dioxus::core::spawn_forever(async move {
        super::ctl::yield_frame().await;
        for _ in 0..100 {
            {
                let s = ctl.session.peek();
                if s.loads != generation || s.ui.inspector != InspectorCategory::Learn || !s.ui.inspector_open() {
                    return;
                }
            }
            match document::eval(
                r#"
                const visible = el => el && el.isConnected && !el.closest('[hidden], [inert]') &&
                    (el.checkVisibility ? el.checkVisibility() : el.getClientRects().length > 0) &&
                    getComputedStyle(el).visibility !== 'hidden';
                if ([...document.querySelectorAll('[role=dialog][aria-modal=true]')].some(visible)) return false;
                const panel = document.getElementById('studio-learn-panel');
                const target = document.querySelector('#studio-inspector [data-inspector-open="studio-learn-panel"]');
                if (!visible(panel) || !visible(target) || target.disabled || target.getAttribute('aria-pressed') !== 'true') return false;
                target.focus({preventScroll: true});
                return document.activeElement === target;
                "#,
            )
            .join::<bool>()
            .await
            {
                Ok(false) => super::lifecycle::sleep_ms(50).await,
                _ => return,
            }
        }
    });
}

fn clear_runner(mut learn: LearnCtl) {
    learn.lesson.set(None);
    learn.exercise.set(None);
    learn.template.set(None);
    learn.finished.set(false);
}

fn leave_category(ctl: Ctl) {
    let mut session = ctl.session;
    let mut s = session.write();
    if s.ui.inspector == InspectorCategory::Learn {
        // Automatic fallback preserves both visibility preferences. Only an
        // explicit start/navigation request opens the inspector.
        s.ui.inspector = InspectorCategory::Design;
    }
}

/// Ordinary adoption already reset the presentation. Clear only the old
/// runner; restoring its Style here would overwrite the new Document.
pub(super) fn document_adopted(ctl: Ctl, learn: LearnCtl) {
    clear_runner(learn);
    leave_category(ctl);
}

/// The learn controller from context.
pub fn use_learn() -> LearnCtl {
    use_context::<LearnCtl>()
}

fn announce(ctl: Ctl, text: String) {
    let mut session = ctl.session;
    let mut s = session.write();
    let n = s.ui.announcement.0 + 1;
    s.ui.announcement = (n, text);
}

fn adopt_step(ctl: Ctl, doc: DocCtl, packs: &PackSet, run: LessonRun, guard: bool, open: bool) {
    let Some(mut document) = design_document(packs, &run.current().design_template) else {
        doc.toast(tf("lesson-design-missing", &[("id", run.current().design_template.clone().into())]), true);
        return;
    };
    let template = Rc::new(document.clone());
    let pres = step_presentation(&run, &document.style, true);
    if let Some(s) = &pres.style {
        document.style = s.clone();
    }
    doc.load_learning(
        ctl,
        Loaded { document, lifecycle: Lifecycle::untitled(doc.fresh_id()), notices: vec![] },
        LearningAdoption::Lesson { run: Box::new(run), template, presentation: Box::new(pres), open },
        guard,
    );
}

/// Starts a flow from its first step (or `step`).
pub fn start(ctl: Ctl, doc: DocCtl, packs: &PackSet, run: LessonRun) {
    adopt_step(ctl, doc, packs, run, true, true);
}

/// Records an answer.
pub fn answer(learn: LearnCtl, q: usize, guess: Guess) {
    let mut lesson = learn.lesson;
    if let Some(r) = lesson.write().as_mut() {
        r.run.answer(q, guess);
    }
}

/// Reveal: computes the answers on the Design now on the canvas
/// (Break deltas on the step's Design as loaded), then applies the step's
/// reveal kinds and announces the result.
pub fn reveal(ctl: Ctl, learn: LearnCtl, packs: &PackSet) {
    let Some(template) = learn.template.peek().clone() else { return };
    let current = ctl.session.peek().doc.design().clone();
    let mut lesson = learn.lesson;
    let pres = {
        let mut w = lesson.write();
        let Some(run) = w.as_mut() else { return };
        if !run.reveal(&current, &template.design, packs) {
            return;
        }
        step_presentation(run, &template.style, false)
    };
    ctl.act(Action::Present(Box::new(pres)));
    let text = lesson.peek().as_ref().map(outcome_summary).unwrap_or_default();
    announce(ctl, text);
}

/// "You said 1; it is 1 — correct." for each question, joined.
pub fn outcome_summary(run: &LessonRun) -> String {
    run.run.outcomes.iter().enumerate().map(|(i, _)| super::lesson::outcome_text(i, run)).collect::<Vec<_>>().join(" ")
}

/// Store a Checkpoint in the device's Prefs.
pub fn save_checkpoint(platform: &Platform, run: &LessonRun) -> Checkpoint {
    let cp = run.checkpoint(platform.clock.now().unwrap_or(0));
    let _ = platform.prefs.set(&crate::core::lesson::checkpoint_key(&cp.flow), &cp.to_json());
    cp
}

/// The stored Checkpoint of a flow, if any.
pub fn stored_checkpoint(platform: &Platform, flow: &str) -> Option<Checkpoint> {
    let key = crate::core::lesson::checkpoint_key(flow);
    platform.prefs.get(&key).and_then(|j| Checkpoint::from_json(&j).ok()).filter(|c| c.flow == flow)
}

/// Deletes a flow's Checkpoint ("Reset").
pub fn reset_checkpoint(platform: &Platform, flow: &str) {
    let key = crate::core::lesson::checkpoint_key(flow);
    let _ = platform.prefs.remove(&key);
}

/// Completes the step (writing its Checkpoint) and opens the next one, or
/// marks the flow finished.
pub fn next(ctl: Ctl, doc: DocCtl, learn: LearnCtl, packs: &PackSet) {
    let Some(mut run) = learn.lesson.peek().clone() else { return };
    if run.complete() {
        save_checkpoint(&doc.platform(), &run);
    }
    if run.step + 1 < run.len() {
        run.go(run.step + 1);
        adopt_step(ctl, doc, packs, run, false, false);
    } else {
        let mut lesson = learn.lesson;
        lesson.set(Some(run));
        let mut finished = learn.finished;
        finished.set(true);
        announce(ctl, t("lesson-finished"));
    }
}

/// Goes to a step (the step list).
pub fn go(ctl: Ctl, doc: DocCtl, learn: LearnCtl, packs: &PackSet, n: usize) {
    let Some(mut run) = learn.lesson.peek().clone() else { return };
    run.go(n);
    adopt_step(ctl, doc, packs, run, false, false);
}

/// Leaves learning. A lesson restores its base Style and clears its
/// presentation; an exercise has no presentation to undo.
pub fn stop(ctl: Ctl, learn: LearnCtl) {
    let lesson = learn.lesson.peek().is_some();
    let base = learn.template.peek().as_ref().map(|d| d.style.clone());
    clear_runner(learn);
    if lesson {
        ctl.act(Action::Present(Box::new(Presentation {
            edu: EduView::default(),
            style: base,
            view: Some(ViewKind::Finished),
            symmetry: Some(Vec::new()),
            playback: Some(0),
        })));
    }
    leave_category(ctl);
}
