//! The lesson runner's model: a [`LessonRun`] steps through a
//! [`LessonFlow`]; each step's [`StepRun`] is the predict-then-reveal state
//! machine — questions answered (or skipped) before Reveal, answers computed
//! through `AnswerSource::compute` at Reveal, correctness with the
//! question's tolerance — and completed steps write a [`Checkpoint`]. Pure.

use std::collections::BTreeSet;

use knotwork_core::{Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_format::pack::{
    AnswerSource, AnswerValue, Checkpoint, LessonFlow, LessonStep, Prediction, RevealKind, TemplateRef, ValidityKind,
};
use knotwork_geom::{Colouring, Palette, Rgba, Style};

use super::derive::ViewKind;
use super::learning::{EduView, Locks, Presentation};
use super::packs::PackSet;

/// The `design_template` prefix of a Plait by size (`grid:5x7`).
pub const GRID_PREFIX: &str = "grid:";

/// A pupil's answer to one question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guess {
    /// A number (a count, a delta, or a Validity choice index).
    Value(i64),
    /// "Skip", recorded as such.
    Skipped,
}

/// One question's result after the reveal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// What the pupil said.
    pub guess: Guess,
    /// The answer, or why it could not be computed.
    pub answer: Result<AnswerValue, String>,
    /// Within tolerance.
    pub correct: bool,
}

/// The kind of answer a question takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerKind {
    /// A whole number (counts, gcd).
    Count,
    /// −1, 0 or +1.
    Delta,
    /// A Validity choice.
    Validity,
}

impl AnswerKind {
    /// The kind of a source.
    pub fn of(s: &AnswerSource) -> AnswerKind {
        match s {
            AnswerSource::Validity => AnswerKind::Validity,
            AnswerSource::BreakDelta { .. } => AnswerKind::Delta,
            _ => AnswerKind::Count,
        }
    }
}

/// The Validity choices offered, in order (their index is the guess).
pub const VALIDITY_CHOICES: [ValidityKind; 4] =
    [ValidityKind::Alternating, ValidityKind::NonAlternating, ValidityKind::Open, ValidityKind::NonAlternatingOpen];

/// Message id of a Validity choice.
pub fn validity_choice_id(v: ValidityKind) -> &'static str {
    match v {
        ValidityKind::Alternating => "validity-alternating",
        ValidityKind::NonAlternating => "validity-non-alternating",
        ValidityKind::Open => "validity-open",
        ValidityKind::NonAlternatingOpen => "validity-non-alternating-open",
    }
}

/// Parses a typed answer: a whole number (a leading `+` or a `−` sign allowed).
pub fn parse_guess(text: &str) -> Option<i64> {
    let t = text.trim().replace('−', "-");
    let t = t.strip_prefix('+').unwrap_or(&t);
    t.parse::<i64>().ok().filter(|v| v.abs() <= 1_000_000)
}

/// The predict-then-reveal state of one step.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct StepRun {
    /// The guesses, one per question (`None` = not answered yet).
    pub guesses: Vec<Option<Guess>>,
    /// The reveal happened.
    pub revealed: bool,
    /// Results, after the reveal.
    pub outcomes: Vec<Outcome>,
}

impl StepRun {
    /// A fresh step with `n` questions.
    pub fn new(n: usize) -> StepRun {
        StepRun { guesses: vec![None; n], ..StepRun::default() }
    }

    /// Records an answer (refused after the reveal).
    pub fn answer(&mut self, q: usize, guess: Guess) -> bool {
        if self.revealed {
            return false;
        }
        match self.guesses.get_mut(q) {
            Some(g) => {
                *g = Some(guess);
                true
            }
            None => false,
        }
    }

    /// Sets or clears an answer while typing (refused after the reveal).
    pub fn set_guess(&mut self, q: usize, guess: Option<Guess>) -> bool {
        if self.revealed {
            return false;
        }
        match self.guesses.get_mut(q) {
            Some(g) => {
                *g = guess;
                true
            }
            None => false,
        }
    }

    /// Reveal is active once every question is answered or skipped.
    pub fn can_reveal(&self) -> bool {
        !self.revealed && self.guesses.iter().all(Option::is_some)
    }

    /// Counts and Validity are visible when nothing was asked or after Reveal.
    pub fn counts_visible(&self) -> bool {
        self.guesses.is_empty() || self.revealed
    }

    /// Reveals with the computed answers and tolerances (one per question).
    /// Returns false when Reveal is not active yet.
    pub fn reveal(&mut self, answers: Vec<(Result<AnswerValue, String>, u32)>) -> bool {
        if !self.can_reveal() {
            return false;
        }
        self.outcomes = self
            .guesses
            .iter()
            .zip(answers)
            .map(|(g, (answer, tol))| {
                let guess = g.unwrap_or(Guess::Skipped);
                let correct = match (guess, &answer) {
                    (Guess::Value(v), Ok(a)) => a.accepts(v, tol),
                    _ => false,
                };
                Outcome { guess, answer, correct }
            })
            .collect();
        self.revealed = true;
        true
    }
}

/// A flow being run.
#[derive(Clone, Debug, PartialEq)]
pub struct LessonRun {
    /// The flow.
    pub flow: LessonFlow,
    /// Current step (0-based).
    pub step: usize,
    /// The current step's predict/reveal state.
    pub run: StepRun,
    /// `(step, guess, correct)` per prediction made (skips are not recorded).
    pub record: Vec<(u32, i64, bool)>,
    /// Steps completed.
    pub completed: BTreeSet<usize>,
}

/// Resolve a flow by exact id, `knot.<id>`, or the one
/// flow whose id ends in `.<id>`.
pub fn find_flow<'a>(packs: &'a PackSet, id: &str) -> Option<&'a LessonFlow> {
    if let Some(f) = packs.lesson(id) {
        return Some(f);
    }
    if let Some(f) = packs.lesson(&format!("knot.{id}")) {
        return Some(f);
    }
    let suffix = format!(".{id}");
    let found: Vec<&LessonFlow> = packs.lessons().into_iter().filter(|f| f.id.ends_with(&suffix)).collect();
    if let [one] = found.as_slice() { Some(*one) } else { None }
}

/// The Document a `design_template` names: `grid:CxR` (a Plait), a Template
/// id or `corpus:<id>` in the packs. Template flags are cleared.
pub fn design_document(packs: &PackSet, reference: &str) -> Option<Document> {
    let mut doc = if let Some(size) = reference.strip_prefix(GRID_PREFIX) {
        let size = size.trim().replace(['X', '×'], "x");
        let (c, r) = size.split_once('x')?;
        let (c, r) = (c.trim().parse::<u32>().ok()?, r.trim().parse::<u32>().ok()?);
        if !(1..=64).contains(&c) || !(1..=64).contains(&r) {
            return None;
        }
        Document::new(Design::grid(GridSource::new(c, r)), Style::default())
    } else {
        packs.design_for(reference)?.clone()
    };
    doc.meta.template = false;
    if let TemplateRef::Template(id) = TemplateRef::parse(reference) {
        doc.meta.ext.insert("template_id".to_owned(), id.into());
    }
    Some(doc)
}

/// The Style a step is shown in before the reveal (Strands
/// uncoloured) — one ink.
pub fn predict_style(style: &Style) -> Style {
    Style { colouring: Colouring::Single(Rgba(40, 40, 40, 255)), ..style.clone() }
}

/// The Style of `ColourStrands`: one Okabe–Ito colour per Strand.
pub fn reveal_style(style: &Style) -> Style {
    Style {
        colouring: Colouring::PerStrand { overrides: Default::default() },
        palette: Palette::OkabeIto,
        ..style.clone()
    }
}

/// The snake_case Fact kind (`facts_shown`, `FACT_KINDS`) of a Fluent id.
pub fn fact_kind(id: &str) -> &'static str {
    match id {
        "fact-grid-size" => "grid_size",
        "fact-strands-observed" => "strand_count_observed",
        i if i.starts_with("fact-strands-") => "strand_count_theorem",
        "fact-crossings" | "fact-crossings-observed" => "crossing_count",
        "fact-regions" => "region_count",
        i if i.starts_with("fact-parity-") => "parity",
        "fact-max-strands" => "max_strands",
        "fact-monolinear-budget" => "monolinear_budget",
        "fact-alternation-theorem" => "alternation_theorem",
        i if i.starts_with("fact-pass-") => "pass_over_because",
        "fact-break-mapping" => "break_mapping",
        "fact-break-merge" | "fact-break-split" | "fact-break-none" | "explain-break-removal" => "break_effect",
        "fact-break-predict" => "break_prediction",
        i if i.starts_with("fact-validity-") => "validity_reason",
        i if i.starts_with("fact-symmetry-") => "symmetry_statement",
        "fact-known-knot" => "known_knot",
        "fact-strand-detail" => "strand_detail",
        _ => "",
    }
}

/// How the editor shows a step: before the reveal Skeleton in one ink with
/// the counts hidden and the locks on; after it (or with nothing to predict)
/// the Finished view with the step's reveal kinds. `opening` closes the
/// construction player unless the step animates without a question.
pub fn step_presentation(run: &LessonRun, base: &Style, opening: bool) -> Presentation {
    let visible = run.run.counts_visible();
    let colour = run.shows(|r| matches!(r, RevealKind::ColourStrands));
    let animate = run.reveals().iter().find_map(|r| match r {
        RevealKind::AnimateConstruction { upto } => Some((*upto).clamp(1, 8)),
        _ => None,
    });
    let edu = EduView {
        locks: run.locks(),
        counts_hidden: !visible,
        highlight_crossings: run.shows(|r| matches!(r, RevealKind::HighlightCrossings)),
        strand_numbers: colour,
        focus_pivot: run.focus_pivot(),
    };
    let style = if !visible {
        predict_style(base)
    } else if colour {
        reveal_style(base)
    } else {
        base.clone()
    };
    Presentation {
        edu,
        style: Some(style),
        view: Some(if visible { ViewKind::Finished } else { ViewKind::Skeleton }),
        symmetry: Some(run.current().symmetry.iter().map(|s| (*s).into()).collect()),
        playback: match (animate, opening) {
            (Some(n), _) => Some(n),
            (None, true) => Some(0),
            (None, false) => None,
        },
    }
}

/// `lesson/{flow}` (`Checkpoint::key`).
pub fn checkpoint_key(flow: &str) -> String {
    format!("lesson/{flow}")
}

/// Where each Strand's number is drawn, list mm: a point a third of
/// the way along its Centreline (Centrelines start at an inter-crossing
/// midpoint, so labels of neighbouring Strands do not pile up there).
pub fn strand_label_points(
    scene: &knotwork_geom::Scene,
    offset: super::geometry::P2,
) -> Vec<(u32, super::geometry::P2)> {
    use knotwork_geom::kurbo::PathEl;
    let mut out: Vec<(u32, super::geometry::P2)> = Vec::new();
    for item in scene.items.iter().filter(|i| i.role == knotwork_geom::Role::Centreline) {
        let Some(s) = item.prov.strand else { continue };
        if out.iter().any(|(x, _)| *x == s) {
            continue;
        }
        let els = item.path.elements();
        let pick = els.get(els.len() / 3).or_else(|| els.first());
        let p = match pick {
            Some(PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p)) => *p,
            _ => continue,
        };
        out.push((s, super::geometry::P2::new(p.x + offset.x, p.y + offset.y)));
    }
    out.sort_by_key(|(s, _)| *s);
    out
}

impl LessonRun {
    /// Starts `flow` at `step` (clamped).
    pub fn new(flow: LessonFlow, step: usize) -> LessonRun {
        let step = step.min(flow.steps.len().saturating_sub(1));
        let mut r = LessonRun { flow, step, run: StepRun::default(), record: Vec::new(), completed: BTreeSet::new() };
        r.run = StepRun::new(r.questions().len());
        r
    }

    /// Resumes from a Checkpoint of the same flow.
    pub fn resume(flow: LessonFlow, cp: &Checkpoint) -> LessonRun {
        let mut r = LessonRun::new(flow, cp.step as usize);
        r.record = cp.predictions.clone();
        r.completed = (0..r.step).collect();
        r
    }

    /// The current step.
    pub fn current(&self) -> &LessonStep {
        &self.flow.steps[self.step]
    }

    /// Steps in the flow.
    pub fn len(&self) -> usize {
        self.flow.steps.len()
    }

    /// True for a flow without steps.
    pub fn is_empty(&self) -> bool {
        self.flow.steps.is_empty()
    }

    /// The current step's questions.
    pub fn questions(&self) -> Vec<Prediction> {
        let Some(step) = self.flow.steps.get(self.step) else { return Vec::new() };
        step.predict.clone()
    }

    /// The current step's locks.
    pub fn locks(&self) -> Locks {
        let s = self.current();
        Locks { size: s.locked || s.lock_breaks, breaks: s.lock_breaks }
    }

    /// The Pivot the step's Break-delta question is about.
    pub fn focus_pivot(&self) -> Option<Pivot> {
        self.questions().iter().find_map(|q| match q.answer_from {
            AnswerSource::BreakDelta { pivot, .. } => Some(Pivot::new(pivot[0], pivot[1])),
            _ => None,
        })
    }

    /// Goes to step `n` (clamped): a fresh predict/reveal state.
    pub fn go(&mut self, n: usize) {
        self.step = n.min(self.len().saturating_sub(1));
        self.run = StepRun::new(self.questions().len());
    }

    /// Computes the answers and reveals. `current` is the Design on the
    /// canvas (counts and Validity after the pupil's edits), `template` the
    /// step's Design as loaded (Break deltas are about it), `packs` resolves a
    /// question's own Template. Records the predictions. False when Reveal is
    /// not active.
    pub fn reveal(&mut self, current: &Design, template: &Design, packs: &PackSet) -> bool {
        let answers: Vec<(Result<AnswerValue, String>, u32)> = self
            .questions()
            .iter()
            .map(|q| {
                let other = q.template.as_deref().and_then(|t| design_document(packs, t));
                let design = match (&q.answer_from, &other) {
                    (_, Some(doc)) => &doc.design,
                    (AnswerSource::BreakDelta { .. }, None) => template,
                    _ => current,
                };
                (q.answer_from.compute(design).map_err(|e| e.to_string()), q.tolerance)
            })
            .collect();
        if !self.run.reveal(answers) {
            return false;
        }
        let step = self.step as u32;
        for o in &self.run.outcomes {
            if let Guess::Value(v) = o.guess {
                self.record.push((step, v, o.correct));
            }
        }
        true
    }

    /// Marks the current step complete; true when it asks for a checkpoint.
    pub fn complete(&mut self) -> bool {
        self.completed.insert(self.step);
        self.current().checkpoint
    }

    /// The step a Checkpoint resumes at: the first step not completed.
    pub fn resume_step(&self) -> usize {
        (0..self.len()).find(|i| !self.completed.contains(i)).unwrap_or(self.len().saturating_sub(1))
    }

    /// The Checkpoint to store now.
    pub fn checkpoint(&self, now_ms: u64) -> Checkpoint {
        Checkpoint {
            flow: self.flow.id.clone(),
            step: self.resume_step() as u32,
            predictions: self.record.clone(),
            saved_at_local: now_ms,
        }
    }

    /// The reveal kinds of the current step, once revealed (all of them when
    /// the step has no questions).
    pub fn reveals(&self) -> &[RevealKind] {
        if self.run.revealed || self.questions().is_empty() { &self.current().reveal } else { &[] }
    }

    /// True when the step's revealed kinds include `f`.
    pub fn shows(&self, f: impl Fn(&RevealKind) -> bool) -> bool {
        self.reveals().iter().any(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn six_step() -> (PackSet, LessonFlow) {
        let packs = PackSet::bundled();
        let flow = find_flow(&packs, "default-six-step").expect("the default flow").clone();
        (packs, flow)
    }

    fn design_of(packs: &PackSet, run: &LessonRun) -> Design {
        design_document(packs, &run.current().design_template).expect("step design").design
    }

    #[test]
    fn the_six_step_flow_answers_are_golden() {
        let (packs, flow) = six_step();
        let mut run = LessonRun::new(flow, 0);
        assert_eq!(run.len(), 6);
        let golden: [&[i64]; 5] = [&[2], &[1, 3], &[-1], &[0], &[2]];
        for (i, want) in golden.iter().enumerate() {
            run.go(i);
            let d = design_of(&packs, &run);
            assert_eq!(run.questions().len(), want.len(), "step {}", i + 1);
            for (q, w) in want.iter().enumerate() {
                run.run.answer(q, Guess::Value(*w));
            }
            assert!(run.reveal(&d, &d, &packs));
            for (q, w) in want.iter().enumerate() {
                let o = &run.run.outcomes[q];
                assert_eq!(o.answer.as_ref().map(|a| a.as_i64()), Ok(*w), "step {} q{q}", i + 1);
                assert!(o.correct);
            }
        }
        // Step 3's Pivot is ringed; step 1 locks the Breaks, step 3 does not.
        run.go(2);
        assert_eq!(run.focus_pivot(), Some(Pivot::new(3, 2)));
        assert_eq!(run.locks(), Locks { size: true, breaks: false });
        run.go(0);
        assert_eq!(run.locks(), Locks { size: true, breaks: true });
        // Step 6 has no question: its reveals are shown at once.
        run.go(5);
        assert!(run.run.counts_visible());
        assert!(run.shows(|r| matches!(r, RevealKind::ShowCorpusEntry { .. })));
    }

    #[test]
    fn tolerance_skip_and_wrong_answers() {
        let (packs, flow) = six_step();
        let mut run = LessonRun::new(flow, 0);
        let d = design_of(&packs, &run);
        run.run.answer(0, Guess::Value(3));
        run.reveal(&d, &d, &packs);
        assert!(!run.run.outcomes[0].correct, "4×6 has 2 Strands, not 3");
        run.flow.steps[0].predict[0].tolerance = 1;
        run.go(0);
        run.run.answer(0, Guess::Value(3));
        run.reveal(&d, &d, &packs);
        assert!(run.run.outcomes[0].correct, "within ±1");
        run.go(0);
        run.run.answer(0, Guess::Skipped);
        assert!(run.run.can_reveal(), "a skip unlocks Reveal");
        run.reveal(&d, &d, &packs);
        assert!(!run.run.outcomes[0].correct);
        assert_eq!(run.record.len(), 2, "skips are not recorded");
    }

    #[test]
    fn edits_count_toward_after_questions_but_not_break_deltas() {
        let (packs, flow) = six_step();
        let mut run = LessonRun::new(flow, 4);
        let template = design_of(&packs, &run);
        // The pupil joins all four... a single Break on 4×6 joins two Strands.
        let mut edited = template.clone();
        let knot = edited.weave().unwrap();
        let e = edited.toggle_break(&knot, Pivot::new(3, 2), knotwork_core::Break::Horizontal).unwrap();
        edited.as_grid_mut().unwrap().breaks.insert(Pivot::new(3, 2), knotwork_core::Break::Horizontal);
        assert_eq!(e.delta, -1);
        run.run.answer(0, Guess::Value(1));
        run.reveal(&edited, &template, &packs);
        assert_eq!(run.run.outcomes[0].answer, Ok(AnswerValue::Count(1)), "counted on the edited Design");
        // Step 3 asks about the template even after the pupil placed the Break.
        run.go(2);
        run.run.answer(0, Guess::Value(-1));
        run.reveal(&edited, &template, &packs);
        assert!(run.run.outcomes[0].correct);
    }

    #[test]
    fn checkpoints_round_trip_and_resume() {
        let (packs, flow) = six_step();
        let mut run = LessonRun::new(flow.clone(), 0);
        let d = design_of(&packs, &run);
        run.run.answer(0, Guess::Value(2));
        run.reveal(&d, &d, &packs);
        assert!(run.complete());
        let cp = run.checkpoint(1_700_000_000_000);
        assert_eq!(cp.key(), "lesson/knot.default-six-step");
        assert_eq!(checkpoint_key(&cp.flow), cp.key());
        assert_eq!(cp.step, 1);
        let back = Checkpoint::from_json(&cp.to_json()).unwrap();
        assert_eq!(back, cp);
        let resumed = LessonRun::resume(flow, &back);
        assert_eq!(resumed.step, 1);
        assert_eq!(resumed.record, vec![(0, 2, true)]);
        assert_eq!(resumed.resume_step(), 1);
    }

    #[test]
    fn fact_kinds_cover_the_catalogue() {
        assert_eq!(fact_kind("fact-strands-plait"), "strand_count_theorem");
        assert_eq!(fact_kind("fact-strands-observed"), "strand_count_observed");
        assert_eq!(fact_kind("fact-parity-holds"), "parity");
        assert_eq!(fact_kind("fact-validity-flip"), "validity_reason");
        for k in knotwork_format::pack::FACT_KINDS {
            assert!(!k.is_empty());
        }
        assert_eq!(parse_guess(" −1 "), Some(-1));
        assert_eq!(parse_guess("+1"), Some(1));
        assert_eq!(parse_guess("two"), None);
    }
}
