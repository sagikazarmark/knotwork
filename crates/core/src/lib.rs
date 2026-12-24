#![doc = include_str!("../README.md")]
//!
//! ## API map
//!
//! * a [`Design`] holds a [`Source`] (a [`GridSource`], [`FreeSource`],
//!   [`PolarSource`] or [`LatticeSource`])
//!   plus per-element overrides;
//! * [`Design::scaffold`] builds the [`Scaffold`], a planar graph with a
//!   rotation system and an [`EdgeState`] per edge;
//! * [`Knot::from_scaffold`] (or [`Design::weave`], or the incremental
//!   [`KnotBuilder`]) traces the Strands, assigns over/under from the
//!   chequerboard rule and reports Regions, [`Stats`] and [`Validity`];
//! * [`random`] takes its generator by injection and pins [`ChaCha8Rng`];
//! * [`fit_border`] enumerates Border repeat counts under a [`FitPolicy`]
//!   (model units; `knotwork-fab` adds millimetres);
//! * [`shape_fill`] fills a closed outline with a boundary-following Free graph.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod border;
mod capsule;
mod compact;
mod design;
mod error;
mod explain;
mod fit;
mod half;
mod identity;
mod join;
mod lattice;
mod pd;
mod random;
mod scaffold;
mod shape_fill;
mod symmetry;
mod symmetry_report;
mod terminate;
mod toggle;
mod weave;

pub use border::{
    BlockKind, BorderBlock, BorderCorner, BorderLayout, BorderPath, BorderRun, BorderSource, CORNER_TURN_DEG,
    CornerStyle, MAX_BORDER_CELLS, UnitRef,
};
pub use capsule::{Capsule, CapsulePlacement, Placement, Port, PortJoin, PortLink};
pub use compact::CompactModel;
pub use design::{
    Anchor, Border, Break, Cell, DartRef, Design, EdgeEnd, EdgeRef, FreeEdge, FreeEdgeId, FreeSource, FreeVertex,
    FreeVertexId, GridSource, Hand, Pivot, Side, SideSet, Source, StitchParams, StrandOverride, Termination,
    TerminationKind, WeaveMode,
};
pub use error::Error;
pub use explain::{
    Citation, Diagonal, Explain, Fact, FactDetail, KnownKnot, Theorem, applicable_theorem, explain_break, known_knot,
    symmetry_fact,
};
pub use fit::{DEFAULT_FIT_TOLERANCE, FitCandidate, FitPolicy, MAX_FIT_CANDIDATES, fit_border};
pub use half::Half;
pub use identity::strand_identity_match;
pub use join::{JoinOutcome, JoinPolicy, join_strands};
pub use lattice::{
    Axis, LatticeExtent, LatticeKind, LatticeSource, MAX_LATTICE, PolarCell, PolarKind, PolarPivot, PolarSource,
    Unrolled, Wrap,
};
pub use pd::{PdCode, PdComponent};
pub use random::{Filters, RandomSpec, filter_violations, random};
pub use scaffold::{DartKey, EdgeKey, EdgeState, FaceId, InvariantFailure, Origin, Scaffold, UnionFind, VertexKey};
pub use shape_fill::{FillLattice, MAX_FILL_VERTICES, shape_fill};
pub use symmetry::{Orbit, OrbitMember, SymmetricWrite, SymmetryOp, orbits, symmetry_preserves_weave};
pub use symmetry_report::{
    DihedralClass, Frieze, FriezeClass, OpSymmetry, PanelOp, SymmetryReport, WeaveSymmetry, classify_symmetry,
};
pub use terminate::{
    PassStep, corner_of_ref, corner_one_pass_along, corner_ref, fix_termination_parity, move_termination_by_one_pass,
};
pub use toggle::ToggleEffect;
pub use weave::{
    Crossing, CrossingId, HalfPass, Knot, KnotBuilder, Pass, PassRef, Progress, Region, RegionId, Stats, Strand,
    StrandFingerprint, StrandId, Validity,
};

/// The pinned pseudo-random generator; re-exported so callers
/// construct exactly the generator [`random`] expects.
pub use rand_chacha::ChaCha8Rng;
/// Re-exported so callers can seed [`ChaCha8Rng`] without a direct dependency.
pub use rand_core::{Rng as RngCore, SeedableRng};

/// Greatest common divisor (`gcd(0, n) = n`).
pub fn gcd(a: u64, b: u64) -> u64 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// FNV-1a 64-bit: the stable, dependency-free hash behind every fingerprint
/// (Strand fingerprints here, Scene fingerprints in geom). Feed it bytes with
/// [`Fnv1a::write`]; start from [`Fnv1a::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fnv1a(pub u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a::new()
    }
}

impl Fnv1a {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    /// The offset basis.
    pub const fn new() -> Fnv1a {
        Fnv1a(Self::OFFSET)
    }

    /// Hashes `bytes` in.
    pub fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(Self::PRIME);
        }
    }

    /// The hash so far.
    pub const fn finish(self) -> u64 {
        self.0
    }
}
