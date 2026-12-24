//! The undo log: a list of [`Op`]s with labels and an index.
//! Undo applies `invert(log[index − 1])`; redo re-applies `log[index]`.

use std::{
    cell::{Cell, OnceCell},
    rc::{Rc, Weak},
};

use knotwork_core::Error;

use super::derive::ColourSlots;
use super::doc::DocState;
use super::ops::Op;
use crate::i18n::Msg;

/// Small, immutable assignment for one published history position. No Knot or
/// geometry is retained; palette indices deliberately remain unmodulated.
#[derive(Clone, Debug, PartialEq)]
pub struct ColourSnapshot {
    /// Canonical Strand order of the published Knot.
    pub fingerprints: Vec<knotwork_core::StrandFingerprint>,
    /// Palette indices in that order, independent of the current palette length.
    pub slots: ColourSlots,
}

impl ColourSnapshot {
    fn bytes(&self) -> usize {
        self.fingerprints.capacity() * size_of::<knotwork_core::StrandFingerprint>()
            + self.slots.slots.capacity() * size_of::<usize>()
    }
}

/// A position's allocation is its identity. Coalescing replaces it; folding
/// moves it; detached async jobs cannot write into a replacement or a branch.
#[derive(Clone, Debug, Default)]
pub struct ColourPosition(Rc<PositionColours>);

/// Inherited assignments are usable before publication but are not evidence
/// that the current position has replaced the previously displayed Knot.
#[derive(Debug, Default)]
struct PositionColours {
    snapshot: OnceCell<ColourSnapshot>,
    published: Cell<bool>,
}

/// Non-owning baseline: folding/truncating history releases the snapshot even
/// while an async Document clone still refers to its former nearest position.
#[derive(Clone, Debug)]
pub struct ColourBaseline(Weak<PositionColours>);

impl PartialEq for ColourBaseline {
    fn eq(&self, other: &Self) -> bool {
        Weak::ptr_eq(&self.0, &other.0)
    }
}

impl ColourBaseline {
    /// Hold the baseline only while resolving this assignment.
    pub fn upgrade(&self) -> Option<ColourPosition> {
        self.0.upgrade().map(ColourPosition)
    }
}

impl PartialEq for ColourPosition {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl ColourPosition {
    /// Refer to this position without extending its snapshot's lifetime.
    pub fn downgrade(&self) -> ColourBaseline {
        ColourBaseline(Rc::downgrade(&self.0))
    }

    /// Assignment, if this position has been published or inherited from an
    /// appearance-only edit of a published position.
    pub fn snapshot(&self) -> Option<&ColourSnapshot> {
        self.0.snapshot.get()
    }

    /// True only after lists (including a Skeleton checkpoint) were published.
    pub fn is_published(&self) -> bool {
        self.0.published.get()
    }

    /// Remember the first published assignment, including Skeleton checkpoints.
    pub fn record(&self, knot: &knotwork_core::Knot, slots: &ColourSlots) {
        self.0.snapshot.get_or_init(|| ColourSnapshot {
            fingerprints: knot.strands().iter().map(|s| s.fingerprint).collect(),
            slots: slots.clone(),
        });
        self.0.published.set(true);
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
            + 2 * size_of::<usize>()
            + size_of::<PositionColours>()
            + self.snapshot().map_or(0, ColourSnapshot::bytes)
    }
}

/// Derivation input for a history position. Navigation to an unseen position
/// uses the nearest published snapshot (earlier position wins a distance tie).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ColourContext {
    /// Stable position identity, replaced when a gesture coalesces.
    pub position: ColourPosition,
    /// Independent allocation identifying this adopted Document.
    pub family: ColourPosition,
    /// Undo/Redo/jump, rather than a new forward edit.
    pub navigating: bool,
    /// Nearest published position when navigation began.
    pub nearest: Option<ColourBaseline>,
    /// Intended navigation state from which an unpublished branch starts.
    /// Kept through skipped forward edits until one is actually published.
    pub branch_baseline: Option<ColourBaseline>,
}

/// Coalescing window for consecutive edits with the same key (slider drags).
pub const COALESCE_MS: f64 = 1000.0;
/// Default byte cap (Q10: 64 MB desktop, 32 MB web).
pub const DEFAULT_CAP: usize = if cfg!(target_arch = "wasm32") { 32 << 20 } else { 64 << 20 };

/// One undoable gesture.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The command.
    pub op: Op,
    /// History-panel label.
    pub label: Msg,
    /// Consecutive entries with the same key within [`COALESCE_MS`] merge.
    pub coalesce: Option<&'static str>,
    /// When it was pushed (ms, caller's clock).
    pub at_ms: f64,
}

/// The command log.
#[derive(Clone, Debug, PartialEq)]
pub struct History {
    entries: Vec<Entry>,
    index: usize,
    saved_index: Option<usize>,
    bytes: usize,
    cap: usize,
    colours: Vec<ColourPosition>,
    /// Small value copy of the selected branch baseline, owned and accounted
    /// here before redo truncation. Documents/jobs hold only weak references.
    branch_baseline: Option<ColourPosition>,
    /// Entries folded away by the cap (the oldest ones); the panel shows a marker.
    pub folded: usize,
}

impl Default for History {
    fn default() -> Self {
        History::new(DEFAULT_CAP)
    }
}

impl History {
    /// An empty log with a byte cap; the empty state counts as saved.
    pub fn new(cap: usize) -> History {
        History {
            entries: Vec::new(),
            index: 0,
            saved_index: Some(0),
            bytes: 0,
            cap,
            folded: 0,
            colours: vec![ColourPosition::default()],
            branch_baseline: None,
        }
    }

    /// Entries, oldest first.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Number of applied entries.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Something to undo.
    pub fn can_undo(&self) -> bool {
        self.index > 0
    }

    /// Something to redo.
    pub fn can_redo(&self) -> bool {
        self.index < self.entries.len()
    }

    /// Modified since the last save (or since opening).
    pub fn is_dirty(&self) -> bool {
        self.saved_index != Some(self.index)
    }

    /// Marks the current state as saved.
    pub fn mark_saved(&mut self) {
        self.saved_index = Some(self.index);
    }

    /// The saved snapshot is not the current history position (an async save
    /// completed after an edit or undo). Never retain the previous saved marker.
    pub fn invalidate_saved(&mut self) {
        self.saved_index = None;
    }

    /// Approximate heap use.
    pub fn bytes(&self) -> usize {
        self.bytes
            + self.colours.iter().map(ColourPosition::bytes).sum::<usize>()
            + self.branch_baseline.as_ref().map_or(0, ColourPosition::bytes)
    }

    /// Bind a newly constructed Session's Document to the initial position.
    pub fn bind_colours(&self, doc: &mut DocState) {
        doc.colours.position = self.colours[self.index].clone();
    }

    fn select_colours(&self, doc: &mut DocState, navigating: bool) {
        self.bind_colours(doc);
        doc.colours.navigating = navigating;
        doc.colours.branch_baseline = None;
        doc.colours.nearest = if navigating {
            self.colours
                .iter()
                .enumerate()
                .filter(|(_, p)| p.is_published())
                .min_by_key(|(i, _)| (i.abs_diff(self.index), *i))
                .map(|(_, p)| p.downgrade())
        } else {
            None
        };
    }

    /// Account for newly published snapshots in the same cap as commands.
    pub fn trim_colours(&mut self) {
        if self.colours[self.index].is_published() {
            self.branch_baseline = None;
        }
        self.enforce_cap();
    }

    /// Applies `op` to `doc` and records it (truncating the redo tail). No-ops are
    /// not recorded. Returns false when nothing changed.
    pub fn dispatch(
        &mut self,
        doc: &mut DocState,
        op: Op,
        label: Msg,
        coalesce: Option<&'static str>,
        now_ms: f64,
    ) -> Result<bool, Error> {
        if op.is_noop() {
            return Ok(false);
        }
        doc.apply(&op)?;
        // Standalone History users can derive before the first dispatch too.
        self.colours[self.index] = doc.colours.position.clone();
        let inherited = (!op.touches_design()).then(|| self.colours[self.index].snapshot().cloned()).flatten();
        let position = ColourPosition::default();
        if let Some(snapshot) = inherited {
            let _ = position.0.snapshot.set(snapshot);
        }
        // A branch starts at the intended navigation position even if its
        // slow derivation has not replaced the future's visible Knot yet.
        // Use the same small-snapshot rule for settled and unsettled branches.
        let baseline = if doc.colours.navigating {
            if doc.colours.position.snapshot().is_some() {
                Some(doc.colours.position.downgrade())
            } else {
                doc.colours.nearest.clone()
            }
        } else if !doc.colours.position.is_published() {
            doc.colours.branch_baseline.clone()
        } else {
            None
        };
        // Copy only the assignment values, before truncation can release its
        // original position. This owner is included in bytes()/cap folding.
        self.branch_baseline =
            baseline.as_ref().and_then(ColourBaseline::upgrade).and_then(|p| p.snapshot().cloned()).map(|snapshot| {
                let owned = ColourPosition::default();
                let _ = owned.0.snapshot.set(snapshot);
                owned
            });
        let baseline = self.branch_baseline.as_ref().map(ColourPosition::downgrade);
        let at_tip = self.index == self.entries.len();
        self.truncate_tail();
        let saved_here = self.saved_index == Some(self.index);
        if let (Some(key), Some(last)) = (coalesce, self.entries.last_mut())
            && at_tip
            && last.coalesce == Some(key)
            && now_ms - last.at_ms <= COALESCE_MS
            && !saved_here
            && let Some(merged) = merge(&last.op, &op)
        {
            self.bytes = self.bytes - last.op.approx_bytes() + merged.approx_bytes();
            last.op = merged;
            last.label = label;
            last.at_ms = now_ms;
            self.colours[self.index] = position;
            self.enforce_cap();
            self.select_colours(doc, false);
            doc.colours.branch_baseline = baseline;
            return Ok(true);
        }
        self.bytes += op.approx_bytes();
        self.entries.push(Entry { op, label, coalesce, at_ms: now_ms });
        self.index += 1;
        self.colours.push(position);
        self.enforce_cap();
        self.select_colours(doc, false);
        doc.colours.branch_baseline = baseline;
        Ok(true)
    }

    fn truncate_tail(&mut self) {
        if self.index < self.entries.len() {
            self.colours.truncate(self.index + 1);
            for e in self.entries.drain(self.index..) {
                self.bytes -= e.op.approx_bytes();
            }
            if self.saved_index.is_some_and(|s| s > self.index) {
                self.saved_index = None;
            }
        }
    }

    fn enforce_cap(&mut self) {
        while self.bytes() > self.cap && self.entries.len() > 1 {
            // At the base there is nothing applied to fold. Retire the farthest
            // redo instead, preserving the current position and one gesture.
            if self.index == 0 {
                let e = self.entries.pop().unwrap();
                self.bytes -= e.op.approx_bytes();
                self.colours.pop();
                if self.saved_index.is_some_and(|s| s > self.entries.len()) {
                    self.saved_index = None;
                }
                continue;
            }
            let e = self.entries.remove(0);
            self.colours.remove(0);
            self.bytes -= e.op.approx_bytes();
            self.index -= 1;
            self.folded += 1;
            self.saved_index = match self.saved_index {
                Some(0) | None => None,
                Some(s) => Some(s - 1),
            };
        }
    }

    /// Undoes one entry; returns its label.
    pub fn undo(&mut self, doc: &mut DocState) -> Result<Option<Msg>, Error> {
        if !self.can_undo() {
            return Ok(None);
        }
        let e = &self.entries[self.index - 1];
        doc.apply(&e.op.invert())?;
        self.index -= 1;
        self.branch_baseline = None;
        let label = e.label.clone();
        self.select_colours(doc, true);
        Ok(Some(label))
    }

    /// Redoes one entry; returns its label.
    pub fn redo(&mut self, doc: &mut DocState) -> Result<Option<Msg>, Error> {
        if !self.can_redo() {
            return Ok(None);
        }
        let e = &self.entries[self.index];
        doc.apply(&e.op)?;
        self.index += 1;
        self.branch_baseline = None;
        let label = e.label.clone();
        self.select_colours(doc, true);
        Ok(Some(label))
    }

    /// Moves to the state after `target` entries (0 = before the first entry).
    pub fn jump(&mut self, doc: &mut DocState, target: usize) -> Result<(), Error> {
        let target = target.min(self.entries.len());
        while self.index > target {
            self.undo(doc)?;
        }
        while self.index < target {
            self.redo(doc)?;
        }
        Ok(())
    }

    /// Forgets everything (LoadDesign resets the log).
    pub fn reset(&mut self) {
        *self = History::new(self.cap);
    }

    /// True when an applied entry of this session wrote the Break now at
    /// `pivot` (its effect is phrased as what the Break
    /// did; a Break loaded from file is phrased as what removing it would do).
    pub fn placed_this_session(&self, pivot: knotwork_core::Pivot) -> bool {
        fn wrote(op: &Op, p: knotwork_core::Pivot) -> bool {
            match op {
                Op::SetBreaks(e) => e.iter().any(|e| e.pivot == p && e.after != knotwork_core::Break::None),
                Op::Batch(ops) => ops.iter().any(|o| wrote(o, p)),
                _ => false,
            }
        }
        self.entries[..self.index].iter().any(|e| wrote(&e.op, pivot))
    }
}

/// Merges two consecutive commands of the same kind into one (coalescing).
fn merge(a: &Op, b: &Op) -> Option<Op> {
    match (a, b) {
        (Op::SetStyle { before, .. }, Op::SetStyle { after, .. }) => {
            Some(Op::SetStyle { before: before.clone(), after: after.clone() })
        }
        (Op::SetBreaks(x), Op::SetBreaks(y)) => {
            let mut all = x.clone();
            for e in y {
                match all.iter_mut().find(|p| p.pivot == e.pivot) {
                    Some(p) => p.after = e.after,
                    None => all.push(*e),
                }
            }
            all.retain(|e| e.before != e.after);
            Some(Op::SetBreaks(all))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, Design, GridSource, Pivot};
    use knotwork_format::Document;
    use knotwork_geom::Style;

    fn state() -> DocState {
        DocState::new(Document::new(Design::grid(GridSource::new(4, 4)), Style::default()))
    }

    #[test]
    fn branch_baseline_is_accounted_survives_fold_and_releases_on_publication() {
        let mut doc = state();
        let mut history = History::default();
        history.bind_colours(&mut doc);
        for x in [2, 4, 6] {
            let op = brk(&doc, Pivot::new(x, 1), Break::Horizontal);
            history.dispatch(&mut doc, op, Msg::new("break"), None, 0.0).unwrap();
        }
        let knot = doc.design().weave().unwrap();
        doc.colours.position.record(&knot, &ColourSlots::next(None, &knot, 4));
        let original = doc.colours.position.downgrade();
        let expected = doc.colours.position.snapshot().unwrap().clone();
        history.jump(&mut doc, 2).unwrap();
        let op = brk(&doc, Pivot::new(3, 2), Break::Horizontal);
        history.dispatch(&mut doc, op, Msg::new("branch"), None, 0.0).unwrap();
        assert!(original.upgrade().is_none(), "copy values, never retain the truncated future position");
        let baseline = doc.colours.branch_baseline.clone().unwrap();
        assert_eq!(baseline.upgrade().unwrap().snapshot(), Some(&expected));
        let baseline_bytes = baseline.upgrade().unwrap().bytes();
        assert_eq!(
            history.bytes(),
            history.bytes + history.colours.iter().map(ColourPosition::bytes).sum::<usize>() + baseline_bytes
        );
        let async_doc = doc.clone();
        history.cap = history.bytes() - history.entries[0].op.approx_bytes() - history.colours[0].bytes();
        history.trim_colours();
        assert_eq!(history.folded, 1);
        assert!(history.bytes() <= history.cap);
        assert_eq!(baseline.upgrade().unwrap().snapshot(), Some(&expected));
        let knot = doc.design().weave().unwrap();
        doc.colours.position.record(&knot, &ColourSlots::next(None, &knot, 4));
        let before = history.bytes();
        history.trim_colours();
        assert!(history.bytes() <= before - baseline_bytes);
        assert!(baseline.upgrade().is_none());
        assert!(async_doc.colours.branch_baseline.as_ref().unwrap().upgrade().is_none());
    }

    #[test]
    fn cap_releases_nearest_snapshot_after_navigation_publication() {
        let mut doc = state();
        let mut history = History::default();
        history.bind_colours(&mut doc);
        let knot = doc.design().weave().unwrap();
        doc.colours.position.record(&knot, &ColourSlots::next(None, &knot, 4));
        let retired = Rc::downgrade(&doc.colours.position.0);
        for x in [2, 4, 6] {
            let op = brk(&doc, Pivot::new(x, 1), Break::Horizontal);
            history.dispatch(&mut doc, op, Msg::new("break"), None, 0.0).unwrap();
        }
        history.jump(&mut doc, 1).unwrap();
        assert!(doc.colours.nearest.is_some());
        let async_doc = doc.clone();
        let knot = doc.design().weave().unwrap();
        doc.colours.position.record(&knot, &ColourSlots::next(None, &knot, 4));
        history.cap = history.bytes() - history.entries[0].op.approx_bytes() - history.colours[0].bytes();
        history.trim_colours();
        assert_eq!(history.folded, 1);
        assert!(history.bytes() <= history.cap);
        assert!(retired.upgrade().is_none(), "nearest must not keep a folded snapshot alive outside the cap");
        assert!(async_doc.colours.nearest.as_ref().unwrap().upgrade().is_none());
    }

    fn brk(doc: &DocState, p: Pivot, b: Break) -> Op {
        Op::set_breaks(&doc.document.design, [(p, b)]).unwrap()
    }

    #[test]
    fn undo_redo_and_dirty() {
        let mut doc = state();
        let orig = doc.document.clone();
        let mut h = History::default();
        assert!(!h.is_dirty());
        let op = brk(&doc, Pivot::new(2, 1), Break::Horizontal);
        assert!(h.dispatch(&mut doc, op, Msg::new("x"), None, 0.0).unwrap());
        assert!(h.is_dirty());
        h.undo(&mut doc).unwrap();
        assert_eq!(doc.document, orig);
        assert!(!h.is_dirty());
        h.redo(&mut doc).unwrap();
        assert_eq!(doc.document.design.as_grid().unwrap().break_at(Pivot::new(2, 1)), Break::Horizontal);
        h.mark_saved();
        assert!(!h.is_dirty());
    }

    #[test]
    fn noop_is_not_recorded_and_tail_truncates() {
        let mut doc = state();
        let mut h = History::default();
        let noop = brk(&doc, Pivot::new(2, 1), Break::None);
        assert!(!h.dispatch(&mut doc, noop, Msg::new("x"), None, 0.0).unwrap());
        assert_eq!(h.entries().len(), 0);
        for (i, x) in [2, 4, 6].into_iter().enumerate() {
            let op = brk(&doc, Pivot::new(x, 1), Break::Vertical);
            h.dispatch(&mut doc, op, Msg::new("x"), None, i as f64).unwrap();
        }
        h.undo(&mut doc).unwrap();
        h.undo(&mut doc).unwrap();
        let op = brk(&doc, Pivot::new(3, 2), Break::Vertical);
        h.dispatch(&mut doc, op, Msg::new("y"), None, 9.0).unwrap();
        assert_eq!(h.entries().len(), 2);
        assert!(!h.can_redo());
    }

    #[test]
    fn coalescing_window() {
        let mut doc = state();
        let mut h = History::default();
        let a = brk(&doc, Pivot::new(2, 1), Break::Vertical);
        h.dispatch(&mut doc, a, Msg::new("x"), Some("k"), 0.0).unwrap();
        let b = brk(&doc, Pivot::new(4, 1), Break::Vertical);
        h.dispatch(&mut doc, b, Msg::new("x"), Some("k"), 500.0).unwrap();
        assert_eq!(h.entries().len(), 1);
        let c = brk(&doc, Pivot::new(6, 1), Break::Vertical);
        h.dispatch(&mut doc, c, Msg::new("x"), Some("k"), 5000.0).unwrap();
        assert_eq!(h.entries().len(), 2);
        h.jump(&mut doc, 0).unwrap();
        assert!(doc.document.design.as_grid().unwrap().breaks.is_empty());
    }

    #[test]
    fn growing_coalesced_gesture_folds_old_entries_and_remains_undoable() {
        let mut doc = state();
        let mut h = History::default();
        let first = brk(&doc, Pivot::new(2, 1), Break::Vertical);
        h.dispatch(&mut doc, first, Msg::new("first"), None, 0.0).unwrap();
        h.mark_saved();
        let saved = doc.document.clone();
        let mut second = brk(&doc, Pivot::new(4, 1), Break::Vertical);
        let Op::SetBreaks(edits) = &mut second else { unreachable!() };
        edits.shrink_to_fit();
        h.dispatch(&mut doc, second, Msg::new("gesture"), Some("breaks"), 1.0).unwrap();
        h.cap = h.bytes();
        let third = brk(&doc, Pivot::new(6, 1), Break::Vertical);
        h.dispatch(&mut doc, third, Msg::new("gesture"), Some("breaks"), 2.0).unwrap();
        let edited = doc.document.clone();
        assert_eq!(h.folded, 1);
        assert_eq!(h.entries().len(), 1);
        assert_eq!(h.index(), 1);
        assert!(h.bytes() <= h.cap);
        h.undo(&mut doc).unwrap();
        assert_eq!(doc.document, saved);
        assert!(!h.is_dirty());
        h.redo(&mut doc).unwrap();
        assert_eq!(doc.document, edited);
        assert!(h.is_dirty());
    }

    #[test]
    fn byte_cap_folds_oldest() {
        let mut doc = state();
        let mut h = History::new(300);
        for x in [2, 4, 6, 3, 5] {
            let op = brk(&doc, Pivot::new(x, if x % 2 == 0 { 1 } else { 2 }), Break::Vertical);
            h.dispatch(&mut doc, op, Msg::new("x"), None, 0.0).unwrap();
        }
        assert!(h.bytes() <= 300 || h.entries().len() == 1);
        assert!(h.folded > 0);
        assert_eq!(h.index(), h.entries().len());
    }
}
