//! The Document held by the editor with its revision counters.

use knotwork_core::{Design, Error, GridSource};
use knotwork_format::Document;

use super::ops::Op;

/// The Document as an opaque value plus the counters derivations key on.
#[derive(Clone, Debug, PartialEq)]
pub struct DocState {
    /// The Document (Design + Style + View/Editor/Fabrication settings).
    pub document: Document,
    /// Bumped by every Design change.
    pub design_rev: u64,
    /// Bumped by every Style change.
    pub style_rev: u64,
    /// Transient historical colour assignment; never serialised in a Document.
    pub colours: super::history::ColourContext,
}

impl DocState {
    /// Wraps a Document at revision 1.
    pub fn new(document: Document) -> DocState {
        DocState { document, design_rev: 1, style_rev: 1, colours: Default::default() }
    }

    /// The Design.
    pub fn design(&self) -> &Design {
        &self.document.design
    }

    /// The Grid Source, if any.
    pub fn grid(&self) -> Option<&GridSource> {
        self.document.design.as_grid()
    }

    /// Applies a command and bumps the narrowest revision(s).
    pub fn apply(&mut self, op: &Op) -> Result<(), Error> {
        op.apply(&mut self.document)?;
        if op.touches_design() {
            self.design_rev += 1;
        }
        if op.touches_style() {
            self.style_rev += 1;
        }
        Ok(())
    }

    /// Replaces the whole Document (Open, Template): every revision moves on.
    pub fn replace(&mut self, document: Document) {
        self.document = document;
        self.design_rev += 1;
        self.style_rev += 1;
        self.colours = Default::default();
    }
}
