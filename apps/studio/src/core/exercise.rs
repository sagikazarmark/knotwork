//! The exercise runner's model: an exercise is either a
//! *prediction* — its starting Design already has the hidden count, so the
//! learner types the number — or a *construction* — the learner edits the
//! Design until `HiddenAnswer::check` accepts it. Hints come one at a time;
//! Reveal shows the answer. Results are not stored. Pure.

use knotwork_core::Design;
use knotwork_format::pack::{ExerciseTemplate, HiddenAnswer};

/// How the learner answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseMode {
    /// Type a count (the starting Design has it already).
    Predict,
    /// Edit the Design until it is accepted.
    Build,
}

/// What Check said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckResult {
    /// Accepted.
    Correct,
    /// Not yet.
    NotYet,
    /// No answer typed (a prediction).
    NoGuess,
    /// The Design could not be checked (does not weave).
    Error(String),
}

/// An exercise being worked on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseRun {
    /// The exercise id.
    pub id: String,
    /// Prediction or construction.
    pub mode: ExerciseMode,
    /// Hints shown so far.
    pub hints_shown: usize,
    /// The last Check.
    pub result: Option<CheckResult>,
    /// The answer is shown.
    pub revealed: bool,
}

/// The mode of an exercise: a count its starting Design already satisfies
/// is a prediction.
pub fn mode_of(ex: &ExerciseTemplate) -> ExerciseMode {
    let count = matches!(ex.answer, HiddenAnswer::StrandCount(_) | HiddenAnswer::CrossingCount(_));
    if count && ex.answer.check(&ex.design.design).unwrap_or(false) {
        ExerciseMode::Predict
    } else {
        ExerciseMode::Build
    }
}

/// The hidden count of a counting answer.
pub fn answer_count(a: &HiddenAnswer) -> Option<u32> {
    match a {
        HiddenAnswer::StrandCount(n) | HiddenAnswer::CrossingCount(n) => Some(*n),
        _ => None,
    }
}

impl ExerciseRun {
    /// A fresh run.
    pub fn new(ex: &ExerciseTemplate) -> ExerciseRun {
        ExerciseRun { id: ex.id.clone(), mode: mode_of(ex), hints_shown: 0, result: None, revealed: false }
    }

    /// Shows the next hint; false when all are shown.
    pub fn hint(&mut self, total: usize) -> bool {
        if self.hints_shown < total {
            self.hints_shown += 1;
            true
        } else {
            false
        }
    }

    /// Check: a prediction compares the typed count, a
    /// construction the learner's Design through `HiddenAnswer::check`.
    pub fn check(&mut self, ex: &ExerciseTemplate, design: &Design, guess: Option<i64>) -> CheckResult {
        let r = match self.mode {
            ExerciseMode::Predict => match (guess, answer_count(&ex.answer)) {
                (None, _) => CheckResult::NoGuess,
                (Some(g), Some(n)) if g == i64::from(n) => CheckResult::Correct,
                _ => CheckResult::NotYet,
            },
            ExerciseMode::Build => match ex.answer.check(design) {
                Ok(true) => CheckResult::Correct,
                Ok(false) => CheckResult::NotYet,
                Err(e) => CheckResult::Error(e.to_string()),
            },
        };
        self.result = Some(r.clone());
        r
    }

    /// Reveal.
    pub fn reveal(&mut self) {
        self.revealed = true;
    }
}

/// `(strands, passes per Strand)` of a fingerprint answer (`"<passes>:<hash>"`).
pub fn fingerprint_summary(a: &HiddenAnswer) -> Option<(usize, Vec<u32>)> {
    let HiddenAnswer::FingerprintSet(set) = a else { return None };
    let passes = set.iter().filter_map(|f| f.to_string().split(':').next().and_then(|p| p.parse().ok())).collect();
    Some((set.len(), passes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::packs::PackSet;

    fn ex(id: &str) -> ExerciseTemplate {
        PackSet::bundled().exercise(id).unwrap_or_else(|| panic!("{id}")).clone()
    }

    #[test]
    fn modes_follow_the_starting_design() {
        assert_eq!(mode_of(&ex("knot.exercise.strings-12x9")), ExerciseMode::Predict);
        assert_eq!(mode_of(&ex("knot.exercise.graph-crossings")), ExerciseMode::Predict);
        assert_eq!(mode_of(&ex("knot.exercise.tailor-4x4")), ExerciseMode::Build);
        assert_eq!(mode_of(&ex("knot.exercise.trefoil-from-square")), ExerciseMode::Build);
        assert_eq!(mode_of(&ex("knot.exercise.copy-allen-6")), ExerciseMode::Build);
    }

    #[test]
    fn predictions_check_the_typed_count() {
        let e = ex("knot.exercise.strings-12x9");
        let mut r = ExerciseRun::new(&e);
        assert_eq!(r.check(&e, &e.design.design, None), CheckResult::NoGuess);
        assert_eq!(r.check(&e, &e.design.design, Some(1)), CheckResult::NotYet);
        assert_eq!(r.check(&e, &e.design.design, Some(3)), CheckResult::Correct, "gcd(12, 9) = 3");
    }

    #[test]
    fn constructions_check_the_design_and_hints_come_one_at_a_time() {
        let e = ex("knot.exercise.tailor-4x4");
        let mut r = ExerciseRun::new(&e);
        assert_eq!(r.check(&e, &e.design.design, Some(1)), CheckResult::NotYet, "the plait still has 4 Strands");
        // Three Breaks joining the four Strands of the 4×4 plait.
        let mut d = e.design.design.clone();
        let mut placed = 0;
        for p in d.source.user_pivots() {
            let knot = d.weave().unwrap();
            if knot.strands().len() == 1 {
                break;
            }
            if let Ok(t) = d.toggle_break(&knot, p, knotwork_core::Break::Horizontal)
                && t.delta < 0
            {
                d.as_grid_mut().unwrap().breaks.insert(p, knotwork_core::Break::Horizontal);
                placed += 1;
            }
        }
        assert_eq!(placed, 3);
        assert_eq!(r.check(&e, &d, None), CheckResult::Correct);
        let n = e.hint_ids.len();
        assert!(n >= 1);
        for _ in 0..n {
            assert!(r.hint(n));
        }
        assert!(!r.hint(n));
        assert_eq!(r.hints_shown, n);
    }

    #[test]
    fn fingerprint_answers_summarise() {
        let e = ex("knot.exercise.trefoil-from-square");
        assert_eq!(fingerprint_summary(&e.answer), Some((1, vec![6])));
        let mut r = ExerciseRun::new(&e);
        assert_eq!(r.check(&e, &e.design.design, None), CheckResult::NotYet, "Solomon's knot is not the trefoil");
    }
}
