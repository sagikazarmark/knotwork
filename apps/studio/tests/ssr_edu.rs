//! SSR checks of the education UI: the Pattern-pack manager,
//! the lesson runner, the exercise runner, the corpus
//! browser and the worksheet dialog.

use dioxus::prelude::*;
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::ctl::Ctl;

/// The UI language is process-wide (`i18n::set_lang`): renders run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn render(root: fn() -> Element) -> String {
    let _guard = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    knotwork_studio::i18n::set_lang(knotwork_studio::i18n::Lang::En);
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn PacksRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::pack_manager::PackManager {} }
    }
}

#[test]
fn the_pack_manager_lists_the_bundled_pack() {
    let html = render(PacksRoot);
    assert!(html.contains("data-pack=\"knot.default\""), "{html}");
    assert!(html.contains("Bundled"));
    assert!(html.contains("12 Templates, 1 lesson, 7 exercises, 5 corpus entries, 0 presets"), "counts: {html}");
    assert!(html.contains("data-export=\"knot.default\""), "the bundled pack exports");
    assert!(!html.contains("data-remove="), "and cannot be removed");
    assert!(html.contains("CC0-1.0"));
}

/// A lesson running in the ordinary editor at `step` (0-based).
fn lesson_root(step: usize) -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
    let packs = use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    let (run, template, session) = use_hook(|| {
        let set = packs.set.peek().clone();
        let flow = knotwork_studio::core::lesson::find_flow(&set, "default-six-step").unwrap().clone();
        let run = knotwork_studio::core::lesson::LessonRun::new(flow, step);
        let template = knotwork_studio::core::lesson::design_document(&set, &run.current().design_template).unwrap();
        let mut s = Session::new(template.clone());
        s.present(knotwork_studio::core::lesson::step_presentation(&run, &template.style, true));
        (run, template, s)
    });
    use_context_provider(move || Ctl::new(session.clone()));
    use_context_provider(move || knotwork_studio::ui::learn::LearnCtl::new(Some(run.clone()), Some(template.clone())));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost {
            knotwork_studio::ui::lesson::LessonRunner {}
            knotwork_studio::ui::editor::ExplainList {}
            knotwork_studio::ui::learn_lists::LessonList {}
        }
    }
}

#[component]
fn Step3Root() -> Element {
    lesson_root(2)
}

#[component]
fn Step4Root() -> Element {
    lesson_root(3)
}

#[test]
fn the_lesson_runner_in_the_editor_asks_about_the_break() {
    let html = render(Step3Root);
    assert!(html.contains("id=\"lesson-runner\""));
    assert!(html.contains(">Leave lesson<"), "a lesson can be left at any time");
    assert!(html.contains(">6 steps<"), "the Lessons list counts the steps");
    assert!(html.contains("aria-current=\"step\""), "the step list marks the current step");
    assert!(html.contains("Step 3 of 6"));
    assert!(html.contains("3. Breaks"));
    assert!(html.contains("Will this Break join two Strands"), "the pack's prompt from its own messages");
    assert!(html.contains("placeholder=\"−1, 0, +1\""));
    assert!(html.contains("The grid size is fixed in this step"));
    assert!(html.contains("Strands, Crossings and Validity appear after Reveal"), "Explain waits for the reveal");
    // The Lessons list in Learn.
    assert!(html.contains("data-flow=\"knot.default-six-step\""));
    assert!(html.contains("Celtic knots in six steps"));
}

#[test]
fn a_validity_question_offers_choices() {
    let html = render(Step4Root);
    assert!(html.contains("Will the mirrored knot still alternate over and under?"));
    assert_eq!(html.matches("type=\"radio\"").count(), 4, "Alternating, Non-alternating, Open, both");
    assert!(html.contains(">Alternating<") || html.contains(" Alternating<"));
}

#[component]
fn ListsRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::learn::LearnCtl::new(None, None));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost {
            knotwork_studio::ui::learn_lists::ExerciseList {}
            knotwork_studio::ui::corpus::CorpusBrowser {}
        }
    }
}

#[test]
fn exercises_and_the_corpus_on_learn() {
    let html = render(ListsRoot);
    // Exercises.
    assert_eq!(html.matches("data-exercise=\"knot.exercise.").count(), 7);
    assert!(html.contains("How many Strands? 12 × 9"));
    // Corpus: five entries with badges, citation, licence note; no images.
    let corpus = html.split("id=\"corpus\"").nth(1).unwrap();
    assert_eq!(corpus.matches("data-corpus=\"knot.corpus.").count(), 5);
    assert!(corpus.contains(">Schematic<") && corpus.contains(">Pictish<"));
    assert!(corpus.contains("Lindisfarne"));
    assert!(corpus.contains(">Open read-only<") && corpus.contains(">Open as a copy<"));
    assert!(!corpus.contains("<img"), "no images in the corpus");
    assert!(corpus.contains(">Citation<") && corpus.contains(">About this reconstruction<"));
}

#[component]
fn ExerciseRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
    let packs = use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    let ex = packs.set.peek().exercise("knot.exercise.tailor-4x4").unwrap().clone();
    use_context_provider(|| Ctl::new(Session::new(ex.design.clone())));
    let learn = use_context_provider(|| knotwork_studio::ui::learn::LearnCtl::new(None, None));
    use_hook(move || {
        let mut run = knotwork_studio::core::exercise::ExerciseRun::new(&ex);
        run.hint(ex.hint_ids.len());
        run.reveal();
        let mut e = learn.exercise;
        e.set(Some(run));
    });
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::exercise::ExerciseRunner {} }
    }
}

#[test]
fn the_exercise_runner_shows_hints_one_at_a_time_and_reveals() {
    let html = render(ExerciseRoot);
    assert!(html.contains("Tailor the count"));
    assert!(html.contains("Edit the Design on the canvas"), "a construction exercise");
    assert!(html.contains("id=\"exercise-check\""));
    assert!(html.contains("Hint (1 of"), "one hint shown");
    assert_eq!(html.matches("data-testid=\"hints\"").count(), 1);
    assert!(html.contains("The answer is 1 Strand."));
}

#[component]
fn WorksheetRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
    use_context_provider(|| Ctl::new(Session::default()));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::worksheet::WorksheetDialog {} }
    }
}

#[test]
fn the_worksheet_dialog_offers_levels_set_languages_and_the_dyslexia_preset() {
    let html = render(WorksheetRoot);
    assert!(html.contains("role=\"dialog\""));
    assert!(html.contains("from the current Design (2 × 3 cells)"), "the start Document is a 2 × 3 Grid");
    for label in [
        "Level 1: dots",
        "Level 3: construction and half the Breaks",
        "A set of all three levels",
        "Answer key on its own page",
        "Dyslexia-friendly",
    ] {
        assert!(html.contains(label), "{label}");
    }
    assert!(html.contains(">English<"));
    for lang in knotwork_studio::i18n::Lang::ALL.into_iter().filter(|l| l.is_draft()) {
        assert!(!html.contains(lang.endonym()), "draft language {} is hidden", lang.tag());
    }
    assert!(html.contains("id=\"worksheet-download\""));
    assert!(html.contains("1 page"));
}

#[component]
fn AdoptionRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::learn::LearnCtl::new(None, None));
    rsx! { knotwork_studio::ui::lifecycle::DocHost { AdoptionProbe {} } }
}

/// Exercise the real UI controllers in their Dioxus scopes, including the
/// actual pending value consumed by confirmation (no alternate adoption model).
#[component]
fn AdoptionProbe() -> Element {
    let ctl = knotwork_studio::ui::ctl::use_ctl();
    let mut doc = knotwork_studio::ui::lifecycle::use_doc();
    let learn = knotwork_studio::ui::learn::use_learn();
    let packs = knotwork_studio::ui::packs::use_packs();
    use_hook(move || {
        use knotwork_studio::core::learning::{EduView, Locks, Presentation};
        use knotwork_studio::core::lesson::{Guess, LessonRun, find_flow};
        use knotwork_studio::core::state::{Action, InspectorCategory};
        use knotwork_studio::ui::{exercise, learn as learning};

        let set = packs.set.peek().clone();
        let flow = find_flow(&set, "default-six-step").unwrap().clone();
        let run = LessonRun::new(flow.clone(), 2);
        learning::start(ctl, doc, &set, run);
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Learn);
        assert!(ctl.session.peek().editor.edu.counts_hidden);
        learning::answer(learn, 0, Guess::Value(1));
        ctl.act(Action::OpenInspector(InspectorCategory::Design));
        let previous = learn.lesson.peek().clone();
        let template = learn.template.peek().clone();
        let document = ctl.session.peek().doc.document.clone();
        let edu = ctl.session.peek().editor.edu;
        let announcement = ctl.session.peek().ui.announcement.clone();
        let generation = ctl.session.peek().loads;
        doc.life.write().unsaved_load = true;

        // A start must leave the entire old lesson intact until confirmation.
        exercise::start_exercise(ctl, doc, learn, "knot.exercise.tailor-4x4", &set);
        assert!(doc.ui.peek().confirm.is_some());
        assert_eq!(*learn.lesson.peek(), previous);
        assert!(learn.exercise.peek().is_none());
        assert_eq!(*learn.template.peek(), template);
        assert_eq!(ctl.session.peek().doc.document, document);
        assert_eq!(ctl.session.peek().editor.edu, edu);
        assert_eq!(ctl.session.peek().ui.announcement, announcement);
        assert_eq!(ctl.session.peek().loads, generation);
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Design);
        doc.cancel_pending();
        assert_eq!(*learn.lesson.peek(), previous);
        assert_eq!(ctl.session.peek().editor.edu, edu);

        exercise::start_exercise(ctl, doc, learn, "knot.exercise.tailor-4x4", &set);
        let pending = doc.ui.write().confirm.take().unwrap();
        doc.run(ctl, pending);
        assert!(learn.lesson.peek().is_none());
        assert!(learn.template.peek().is_none());
        assert_eq!(learn.exercise.peek().as_ref().unwrap().id, "knot.exercise.tailor-4x4");
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Learn);
        assert!(!ctl.session.peek().editor.edu.counts_hidden);
        assert_eq!(ctl.session.peek().loads, generation + 1);

        // The inverse transition also preserves the exercise on cancellation.
        let mut exercise = learn.exercise;
        exercise.write().as_mut().unwrap().hint(3);
        let previous_exercise = exercise.peek().clone();
        let exercise_document = ctl.session.peek().doc.document.clone();
        doc.life.write().unsaved_load = true;
        learning::start(ctl, doc, &set, LessonRun::new(flow.clone(), 2));
        assert_eq!(*exercise.peek(), previous_exercise);
        assert!(learn.lesson.peek().is_none());
        doc.cancel_pending();
        assert_eq!(*exercise.peek(), previous_exercise);
        assert_eq!(ctl.session.peek().doc.document, exercise_document);

        // Missing lesson Design does not replace the live exercise either.
        let mut missing = LessonRun::new(flow.clone(), 0);
        missing.flow.steps[0].design_template = "missing-template".into();
        learning::start(ctl, doc, &set, missing);
        assert_eq!(*exercise.peek(), previous_exercise);
        assert_eq!(ctl.session.peek().doc.document, exercise_document);

        learning::start(ctl, doc, &set, LessonRun::new(flow, 2));
        let pending = doc.ui.write().confirm.take().unwrap();
        doc.run(ctl, pending);
        assert!(learn.exercise.peek().is_none());
        assert_eq!(learn.lesson.peek().as_ref().unwrap().step, 2);
        assert!(ctl.session.peek().editor.edu.counts_hidden);
        ctl.act(Action::OpenInspector(InspectorCategory::Design));
        learning::answer(learn, 0, Guess::Skipped);
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Design, "answers do not reopen Learn");
        learning::go(ctl, doc, learn, &set, 3);
        assert_eq!(learn.lesson.peek().as_ref().unwrap().step, 3);
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Design, "step adoption does not reopen Learn");

        // Corpus uses the existing after_load staging API. Its locks must be
        // bound to this pending adoption and applied after clearing the runner.
        ctl.act(Action::OpenInspector(InspectorCategory::Learn));
        doc.life.write().unsaved_load = true;
        doc.ui.write().after_load = Some(Action::Present(Box::new(Presentation {
            edu: EduView { locks: Locks { size: true, breaks: true }, ..Default::default() },
            style: None,
            view: None,
            symmetry: Some(Vec::new()),
            playback: Some(0),
        })));
        let ordinary = Session::default().doc.document;
        doc.open_untitled(ctl, ordinary.clone(), vec![]);
        assert!(doc.ui.peek().after_load.is_none(), "post-load action belongs to pending adoption");
        assert!(learn.lesson.peek().is_some());
        let pending = doc.ui.write().confirm.take().unwrap();
        doc.run(ctl, pending);
        assert!(learn.lesson.peek().is_none());
        assert!(learn.exercise.peek().is_none());
        assert!(!*learn.finished.peek());
        assert_eq!(ctl.session.peek().doc.document, ordinary, "old lesson Style must not overwrite adopted Style");
        assert!(ctl.session.peek().editor.edu.locks.breaks);
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Design);

        // This nonempty corpus Document has never been persisted, even though
        // adoption reset its undo log. Starting an exercise must first guard it.
        assert!(!ctl.session.peek().history.is_dirty());
        assert!(doc.modified(&ctl));
        let corpus_generation = ctl.session.peek().loads;
        exercise::start_exercise(ctl, doc, learn, "knot.exercise.tailor-4x4", &set);
        assert!(doc.ui.peek().confirm.is_some());
        assert!(learn.exercise.peek().is_none());
        assert_eq!(ctl.session.peek().doc.document, ordinary);
        assert_eq!(ctl.session.peek().loads, corpus_generation);
        assert!(ctl.session.peek().editor.edu.locks.breaks, "pending adoption must preserve corpus locks");

        // Explicitly accept the guarded adoption, as in the transitions above.
        // Only committing it drops corpus locks and activates the exercise.
        let pending = doc.ui.write().confirm.take().unwrap();
        doc.run(ctl, pending);
        assert!(doc.ui.peek().confirm.is_none());
        assert_eq!(ctl.session.peek().loads, corpus_generation + 1);
        assert_eq!(learn.exercise.peek().as_ref().unwrap().id, "knot.exercise.tailor-4x4");
        assert!(!ctl.session.peek().editor.edu.locks.breaks);
        // Leaving an exercise falls back only when Learn is selected.
        ctl.act(Action::CloseInspector);
        let visibility = {
            let s = ctl.session.peek();
            (s.ui.inspector_wide_open, s.ui.inspector_compact_open)
        };
        learning::stop(ctl, learn);
        assert!(learn.exercise.peek().is_none());
        assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Design);
        let s = ctl.session.peek();
        assert_eq!((s.ui.inspector_wide_open, s.ui.inspector_compact_open), visibility);
    });
    rsx! { p { "Adoption checked" } }
}

#[test]
fn learning_starts_commit_with_adoption_and_cancellation_preserves_the_previous_runner() {
    assert!(render(AdoptionRoot).contains("Adoption checked"));
}

fn analysis_root(hidden: bool) -> Element {
    use_context_provider(|| {
        let mut session = Session::default();
        session.editor.edu.counts_hidden = hidden;
        session.editor.playback.open = true;
        session.editor.playback.step = 8;
        session.editor.playback.maths = true;
        Ctl::new(session)
    });
    rsx! {
        knotwork_studio::ui::validity::ValidityPanel {}
        knotwork_studio::ui::playback::PlaybackPanel {}
    }
}

#[component]
fn HiddenAnalysisRoot() -> Element {
    analysis_root(true)
}

#[component]
fn RevealedAnalysisRoot() -> Element {
    analysis_root(false)
}

#[test]
fn counts_hidden_suppresses_validity_and_playback_facts_but_keeps_lesson_playback() {
    let hidden = render(HiddenAnalysisRoot);
    assert!(hidden.contains("data-testid=\"playback\""));
    assert!(hidden.contains("data-testid=\"playback-stage\""));
    assert!(!hidden.contains("validity-heading"));
    assert!(!hidden.contains("data-validity="));
    assert!(!hidden.contains("data-fact="));
    assert!(!hidden.contains("Show the maths"));
    let revealed = render(RevealedAnalysisRoot);
    assert!(revealed.contains("validity-heading"));
    assert!(revealed.contains("data-validity="));
    assert!(revealed.contains("data-fact="));
    assert!(revealed.contains("Show the maths"));
}

#[derive(Clone, Routable, PartialEq)]
enum JoinRoute {
    #[route("/")]
    JoinSurface {},
}

#[component]
fn JoinSurface() -> Element {
    rsx! { knotwork_studio::ui::studio::EditorShell {} }
}

fn join_shell(hidden: bool) -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    use_context_provider(|| knotwork_studio::ui::learn::LearnCtl::new(None, None));
    use_context_provider(|| {
        use knotwork_studio::core::derive::Derived;
        use knotwork_studio::core::state::{Action, InspectorCategory};
        let mut s = Session::new(knotwork_format::Document::new(
            knotwork_core::Design::grid(knotwork_core::GridSource::new(6, 4)),
            knotwork_geom::Style::default(),
        ));
        let mut derived = Derived::default();
        derived.derive_sync(&s.doc, s.editor.view);
        // A pre-existing numeric entry must also become safe when counts hide.
        assert!(s.act(Action::Join, derived.knot.as_deref(), 0.0));
        // Keep the numeric entry in the redo list too: History renders both.
        s.act(Action::Undo, None, 1.0);
        s.editor.edu.counts_hidden = hidden;
        s.act(Action::OpenInspector(InspectorCategory::History), None, 4.0);
        Ctl::new(s)
    });
    rsx! { knotwork_studio::ui::lifecycle::DocHost { Router::<JoinRoute> {} } }
}

#[component]
fn HiddenJoinRoot() -> Element {
    join_shell(true)
}

#[component]
fn RevealedJoinRoot() -> Element {
    join_shell(false)
}

#[test]
fn full_studio_history_redacts_join_answers_until_counts_are_revealed() {
    let hidden = render(HiddenJoinRoot);
    assert_eq!(hidden.matches("data-testid=\"canvas-wrap\"").count(), 1);
    assert!(hidden.contains("id=\"studio-history-panel\""));
    let history = hidden.split("data-testid=\"history\"").nth(1).unwrap().split("</ol>").next().unwrap();
    assert!(history.contains(">Join Strands</button>"), "Join stays discoverable in History: {history}");
    assert!(!hidden.contains("Join Strands: 2"), "no numeric Join label anywhere in the shell");
    assert!(!hidden.contains("data-validity="));
    assert!(!hidden.contains("data-fact="));
    assert!(hidden.contains("count hidden until the reveal"));

    let revealed = render(RevealedJoinRoot);
    assert!(revealed.contains("Join Strands: 2 → 1"), "Reveal restores the detailed History label");
}

#[test]
fn validity_retains_inactive_content_then_refreshes_and_clears_hidden_counts() {
    use knotwork_studio::core::state::Action;
    use std::cell::RefCell;
    use std::rc::Rc;

    type Controls = Rc<RefCell<Option<(Ctl, Signal<bool>)>>>;
    fn root(out: Controls) -> Element {
        let ctl = use_context_provider(|| Ctl::new(Session::default()));
        let active = use_signal(|| false);
        *out.borrow_mut() = Some((ctl, active));
        rsx! { knotwork_studio::ui::validity::ValidityPanel { active: active() } }
    }
    let _guard = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    knotwork_studio::i18n::set_lang(knotwork_studio::i18n::Lang::En);
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(root, out.clone());
    dom.rebuild_in_place();
    let (mut ctl, mut active) = out.borrow().unwrap();
    assert!(!dioxus_ssr::render(&dom).contains("data-validity="), "inactive mount defers the report");
    dom.in_runtime(|| active.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let original = dioxus_ssr::render(&dom);
    assert!(original.contains("data-validity=\"alternating\""));
    dom.in_runtime(|| active.set(false));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.in_runtime(|| ctl.act(Action::BorderOpen));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(dioxus_ssr::render(&dom), original, "inactive edits preserve the retained DOM");
    dom.in_runtime(|| active.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let open = dioxus_ssr::render(&dom);
    assert!(open.contains("data-validity=\"open\""));
    assert!(open.contains("data-testid=\"why-not\""));
    dom.in_runtime(|| active.set(false));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(dioxus_ssr::render(&dom), open, "the disclosure remains mounted while inactive");
    dom.in_runtime(|| ctl.session.write().editor.edu.counts_hidden = true);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(!dioxus_ssr::render(&dom).contains("data-validity="), "counts-hidden discards retained facts too");
    dom.in_runtime(|| ctl.session.write().editor.edu.counts_hidden = false);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(!dioxus_ssr::render(&dom).contains("data-validity="), "inactive Reveal still defers computation");
    dom.in_runtime(|| active.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(dioxus_ssr::render(&dom).contains("data-validity=\"open\""));
}
