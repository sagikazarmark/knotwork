//! Planar-diagram (PD) code of a closed Knot.
//!
//! Conventions (KnotTheory`, SnapPy and SageMath agree on them):
//!
//! * the arcs of the 4-valent diagram — the pieces of a Strand between two
//!   consecutive Crossings, whichever Pass is over — are labelled `1, 2, …`
//!   along each component's orientation, the components in Strand order, so
//!   each component holds a run of consecutive labels and its last arc returns
//!   to its first;
//! * a Crossing is `[a, b, c, d]`: `a` is the **incoming under** arc and
//!   `b, c, d` follow **counter-clockwise as seen on screen** (Knotwork's +y-down
//!   coordinates are mirrored to the usual y-up picture first: the Scaffold's
//!   rotation system is already counter-clockwise on screen), so `c`
//!   is the outgoing under arc and `b`, `d` are the over arcs;
//! * a Crossing is positive when the over strand runs from `d` to `b`, negative
//!   when it runs from `b` to `d` (KnotTheory's `PositiveQ`).
//!
//! Crossing-free components (circles that cross nothing) have no arcs and
//! cannot be written in PD form; they are left out and listed in
//! [`PdCode::omitted`] so emitters can say so.

use alloc::vec;
use alloc::vec::Vec;

use crate::scaffold::NONE;
use crate::{Error, Hand, Knot, StrandId, Validity};

/// One component of a [`PdCode`]: a Strand with at least one Crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdComponent {
    /// The Strand.
    pub strand: StrandId,
    /// The label of its first arc (the arc arriving at its first Pass).
    pub first: u32,
    /// Number of arcs (= Passes).
    pub arcs: u32,
}

impl PdComponent {
    /// True when `label` is one of this component's arcs.
    pub fn contains(&self, label: u32) -> bool {
        label >= self.first && label < self.first + self.arcs
    }
    /// The arc following `label` along the orientation.
    pub fn next(&self, label: u32) -> u32 {
        if label + 1 == self.first + self.arcs { self.first } else { label + 1 }
    }
}

/// A planar-diagram code (see the module docs for the conventions).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdCode {
    /// One `[a, b, c, d]` per Crossing, in Crossing order.
    pub crossings: Vec<[u32; 4]>,
    /// The components in label order.
    pub components: Vec<PdComponent>,
    /// Crossing-free closed Strands that the code cannot express.
    pub omitted: Vec<StrandId>,
    /// The Knot's Validity (Alternating or NonAlternating), for comments.
    pub validity: Validity,
}

impl PdCode {
    /// Number of arcs (the largest label).
    pub fn arc_count(&self) -> u32 {
        self.components.iter().map(|c| c.arcs).sum()
    }

    /// The component an arc belongs to.
    pub fn component_of(&self, label: u32) -> Option<usize> {
        self.components.iter().position(|c| c.contains(label))
    }

    /// The sign of a Crossing: `+1` when the over strand runs `d → b`, `−1` for
    /// `b → d`. A two-arc component whose arcs are both over at one Crossing
    /// is ambiguous; it is read as `b → d`.
    pub fn sign(&self, x: &[u32; 4]) -> i32 {
        let [_, b, _, d] = *x;
        match self.component_of(b) {
            Some(c) if self.components[c].next(b) == d => -1,
            Some(_) => 1,
            None => 0,
        }
    }

    /// The writhe: the sum of the Crossing signs.
    pub fn writhe(&self) -> i32 {
        self.crossings.iter().map(|x| self.sign(x)).sum()
    }

    /// The linking number of components `i` and `j` (indices into
    /// [`PdCode::components`]): half the sum of the signs of the Crossings
    /// between them.
    pub fn linking_number(&self, i: usize, j: usize) -> i32 {
        let mut s = 0;
        for x in &self.crossings {
            let (ci, cj) = (self.component_of(x[0]), self.component_of(x[1]));
            if (ci == Some(i) && cj == Some(j)) || (ci == Some(j) && cj == Some(i)) {
                s += self.sign(x);
            }
        }
        s / 2
    }
}

impl Knot {
    /// The planar-diagram code of a closed Knot.
    ///
    /// # Errors
    ///
    /// [`Error::Unsupported`] for Knots with open Strands or merged
    /// Terminations, for diagrams that are not planar (torus wraps) and for
    /// Knots without any Crossing.
    pub fn pd_code(&self) -> Result<PdCode, Error> {
        let sc = self.scaffold();
        if !self.validity().is_closed() {
            return Err(Error::Unsupported("open strands have no PD code"));
        }
        if sc.has_merges() || sc.has_terminations() {
            return Err(Error::Unsupported("terminated strands have no PD code"));
        }
        if sc.genus() > 0 {
            return Err(Error::Unsupported("a PD code needs a planar diagram"));
        }
        if self.crossings().is_empty() {
            return Err(Error::Unsupported("a knot without crossings has no PD code"));
        }
        // Ports around a Crossing on edge e, counter-clockwise on screen, with
        // x = the A dart (2e) drawn pointing east: 0 = A side north (the corner
        // counter-clockwise of x), 1 = A side south, 2 = B side south (the
        // corner counter-clockwise of x's twin), 3 = B side north.
        let mut ports = vec![[NONE; 4]; self.crossings().len()];
        let mut components = Vec::new();
        let mut omitted = Vec::new();
        let mut next_label = 1u32;
        for s in self.strands() {
            let n = s.passes.len() as u32;
            if n == 0 {
                omitted.push(s.id);
                continue;
            }
            components.push(PdComponent { strand: s.id, first: next_label, arcs: n });
            for (k, p) in s.passes.iter().enumerate() {
                let k = k as u32;
                let incoming = next_label + k;
                let outgoing = next_label + (k + 1) % n;
                // A Pass enters on the side of its hand (Left = the corner
                // counter-clockwise of the dart) and leaves diagonally opposite.
                let end = p.entering.0 & 1;
                let side = u32::from(p.hand == Hand::Right);
                let pin = 2 * end + side;
                let pout = 2 * (1 - end) + side;
                let slot = &mut ports[p.crossing.0 as usize];
                slot[pin as usize] = incoming;
                slot[pout as usize] = outgoing;
            }
            next_label += n;
        }
        let mut crossings = Vec::with_capacity(ports.len());
        for (c, slot) in self.crossings().iter().zip(&ports) {
            if slot.contains(&NONE) {
                return Err(Error::Unsupported("a crossing is not reached by two passes"));
            }
            let u = self.pass(c.under);
            let start = (2 * (u.entering.0 & 1) + u32::from(u.hand == Hand::Right)) as usize;
            crossings.push([slot[start], slot[(start + 1) % 4], slot[(start + 2) % 4], slot[(start + 3) % 4]]);
        }
        Ok(PdCode { crossings, components, omitted, validity: self.validity().clone() })
    }
}
