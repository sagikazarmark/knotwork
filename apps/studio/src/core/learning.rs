//! Shared lesson presentation and editing locks, also used by corpus viewing.

use super::ops::Op;
use super::playback::PlaybackAction;
use super::state::Session;

/// Editing restrictions declared by a lesson step or read-only corpus entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Locks {
    /// Grid size, Masks, Border and Source are fixed.
    pub size: bool,
    /// Breaks, Flips and Global flip are fixed.
    pub breaks: bool,
}

impl Locks {
    /// The message explaining why an operation is refused.
    pub fn refuses(&self, op: &Op) -> Option<&'static str> {
        match op {
            Op::Batch(ops) => ops.iter().find_map(|o| self.refuses(o)),
            Op::SetBreaks(_) | Op::UnitBreaks { .. } | Op::SetFlips(_) | Op::SetGlobalFlip { .. } if self.breaks => {
                Some("edu-locked-breaks")
            }
            Op::Resize { .. }
            | Op::SetMasks { .. }
            | Op::SetBorder { .. }
            | Op::ReplaceDesign { .. }
            | Op::SetSource { .. }
            | Op::FreeVertices(_)
            | Op::FreeEdges(_)
            | Op::UnitMasks { .. }
            | Op::SetCapsuleLibrary { .. }
            | Op::SetPlacements { .. }
            | Op::SetTerminations { .. }
            | Op::SetWeave { .. }
                if self.size =>
            {
                Some("edu-locked-size")
            }
            _ => None,
        }
    }
}

/// How the editor presents a lesson step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EduView {
    /// The step's editing restrictions.
    pub locks: Locks,
    /// Counts and Validity are hidden until Reveal.
    pub counts_hidden: bool,
    /// Crossings are ringed.
    pub highlight_crossings: bool,
    /// Each Strand is labelled with its number.
    pub strand_numbers: bool,
    /// The Pivot named by a Break-delta question.
    pub focus_pivot: Option<knotwork_core::Pivot>,
}

impl EduView {
    /// A hover prediction would disclose an answer before Reveal.
    pub const fn no_what_if(&self) -> bool {
        self.counts_hidden
    }
}

/// The Break a prediction writes, by name.
pub fn break_word(b: knotwork_core::Break) -> &'static str {
    match b {
        knotwork_core::Break::None => "none",
        knotwork_core::Break::Horizontal => "horizontal",
        knotwork_core::Break::Vertical => "vertical",
    }
}

/// A temporary lesson presentation, applied without an undo entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Presentation {
    /// Locks and reveal marks.
    pub edu: EduView,
    /// Appearance override; None keeps the current Style.
    pub style: Option<knotwork_geom::Style>,
    /// View override.
    pub view: Option<super::derive::ViewKind>,
    /// Active Symmetry operations; None keeps them.
    pub symmetry: Option<Vec<knotwork_core::SymmetryOp>>,
    /// Construction playback step; zero closes, None leaves it unchanged.
    pub playback: Option<u8>,
}

impl Session {
    /// Applies a lesson presentation without modifying history.
    pub fn present(&mut self, p: Presentation) {
        self.editor.edu = p.edu;
        self.editor.what_if = None;
        if let Some(style) = p.style {
            self.present_style(style);
        }
        if let Some(view) = p.view {
            self.editor.view.kind = view;
        }
        if let Some(ops) = p.symmetry {
            self.editor.symmetry = ops.into_iter().collect();
        }
        if let Some(pivot) = p.edu.focus_pivot
            && self.doc.grid().is_some_and(|g| g.is_user_pivot(pivot))
        {
            self.editor.cursor = super::cursor::PivotCursor { pivot, goal_x: pivot.x };
        }
        let reduced = self.ui.reduced_motion;
        match p.playback {
            Some(0) => {
                self.editor.playback.act(PlaybackAction::Close, reduced);
            }
            Some(step) => {
                self.editor.playback.act(PlaybackAction::Open, reduced);
                self.editor
                    .playback
                    .act(if reduced { PlaybackAction::Seek(step) } else { PlaybackAction::Play }, reduced);
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ops::BreakEdit;
    use knotwork_core::{Break, Pivot};

    #[test]
    fn lesson_locks_refuse_only_the_declared_edits() {
        let brk =
            Op::SetBreaks(vec![BreakEdit { pivot: Pivot::new(1, 2), before: Break::None, after: Break::Vertical }]);
        let size = Locks { size: true, breaks: false };
        assert_eq!(size.refuses(&brk), None);
        let grid = knotwork_core::GridSource::new(2, 2);
        let resize = Op::Resize {
            anchor: knotwork_core::Anchor::TopLeft,
            before: Box::new(grid.clone()),
            after: Box::new(grid),
        };
        assert_eq!(size.refuses(&resize), Some("edu-locked-size"));
        let all = Locks { size: true, breaks: true };
        assert_eq!(all.refuses(&Op::Batch(vec![brk])), Some("edu-locked-breaks"));
        assert_eq!(Locks::default().refuses(&resize), None);
    }
}
