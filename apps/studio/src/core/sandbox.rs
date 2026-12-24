//! The sandbox: per-crossing Flips and
//! Point Terminations placed by hand, hit-testing of Crossings and strand
//! pieces in list mm, and the Validity explanation — badge, reason Facts,
//! violation chips and the fixes *Remove Flip*, *Move Termination by one
//! Pass* and *Make weave Plain* (never Global flip). Pure.

use std::collections::BTreeMap;

use knotwork_core::{
    CrossingId, DartKey, DartRef, Design, EdgeRef, EdgeState, Fact, FreeEdge, Hand, Knot, Scaffold, StrandId,
    Termination, TerminationKind, WeaveMode,
};
use knotwork_geom::Scene;

use super::explain::{validity_id, validity_key};
use super::explain_text::{ExplainLine, fact_text};
use super::free;
use super::geometry::P2;
use super::ops::{EdgeEdit, FlipEdit, Op};

/// A Crossing on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrossingSite {
    /// Crossing index.
    pub crossing: u32,
    /// List mm.
    pub at: P2,
    /// Its edge.
    pub edge: EdgeRef,
    /// Its over/under is the opposite of the rule.
    pub flipped: bool,
}

/// A strand piece (a Scaffold corner) on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerSite {
    /// The corner.
    pub corner: DartKey,
    /// List mm of a point on the piece.
    pub at: P2,
    /// The stable reference a Termination here stores.
    pub dart: DartRef,
    /// A Termination of the Design cuts it.
    pub cut: bool,
    /// An Open-border stub ends it (not editable).
    pub stub: bool,
}

/// Where the sandbox tools can act, published after each derivation.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SandboxHits {
    /// Crossings.
    pub crossings: Vec<CrossingSite>,
    /// Strand pieces.
    pub corners: Vec<CornerSite>,
    /// A typical spacing (cell, or median edge length) in mm, for hit radii.
    pub unit_mm: f64,
}

/// A hit of a sandbox tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandboxHit {
    /// A Crossing (index into [`SandboxHits::crossings`]).
    Crossing(usize),
    /// A strand piece (index into [`SandboxHits::corners`]).
    Corner(usize),
}

impl SandboxHits {
    /// The Crossing nearest `at` within `r` mm.
    pub fn crossing_at(&self, at: P2, r: f64) -> Option<usize> {
        nearest(self.crossings.iter().map(|c| c.at), at, r)
    }

    /// The editable strand piece nearest `at` within `r` mm.
    pub fn corner_at(&self, at: P2, r: f64) -> Option<usize> {
        nearest(self.corners.iter().map(|c| if c.stub { P2::new(f64::NAN, f64::NAN) } else { c.at }), at, r)
    }
}

fn nearest(pts: impl Iterator<Item = P2>, at: P2, r: f64) -> Option<usize> {
    pts.enumerate()
        .map(|(i, p)| (at.dist(p), i))
        .filter(|(d, _)| d.is_finite() && *d <= r)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i)| i)
}

/// The corner a stored Termination cuts (`hand` Left: the corner beside the
/// dart; Right: the one beside its clockwise neighbour).
pub fn corner_of(sc: &Scaffold, r: DartRef) -> Option<DartKey> {
    let d = sc.edge_at(r.edge)?.dart(r.end);
    Some(match r.hand {
        Hand::Left => d,
        Hand::Right => sc.cw(d),
    })
}

/// The stable reference of a corner (Left hand of its dart).
pub fn dart_ref(sc: &Scaffold, corner: DartKey) -> DartRef {
    DartRef { edge: sc.edge_ref(corner.edge()), end: corner.end(), hand: Hand::Left }
}

/// Abstract → mm scale of the Scene's embedding, fitted on the Crossings
/// (Grids: cell / 2; Free graphs: 1).
fn embed_scale(knot: &Knot, scene: &Scene) -> f64 {
    let sc = knot.scaffold();
    let (mut num, mut den) = (0.0, 0.0);
    for (c, info) in knot.crossings().iter().zip(&scene.crossings) {
        let (a, b) = sc.edge_endpoints(c.edge);
        let (pa, pb) = (sc.vertex_pos(a), sc.vertex_pos(b));
        let m = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
        num += m[0] * info.at.x + m[1] * info.at.y;
        den += m[0] * m[0] + m[1] * m[1];
    }
    if den > 1e-9 { num / den } else { scene.construction.as_ref().map_or(1.0, |c| c.cell_mm / 2.0) }
}

/// The sites of every Crossing and strand piece of `knot` (laid out as
/// `scene`) in list mm (`list = scene + offset`).
pub fn sandbox_hits(design: &Design, knot: &Knot, scene: &Scene, offset: P2) -> SandboxHits {
    let sc = knot.scaffold();
    let k = embed_scale(knot, scene);
    let vpos = |v| {
        let p = sc.vertex_pos(v);
        P2::new(p[0] * k, p[1] * k)
    };
    let fg = free::free(design);
    // Edge sites: the Scene's crossing points, else the (bent) midpoint.
    let mut site: Vec<P2> = sc
        .edges()
        .map(|e| {
            let (a, b) = sc.edge_endpoints(e);
            let bend = match (sc.edge_ref(e), fg) {
                (EdgeRef::Free(id), Some(g)) => g.edges.get(&id).map_or(0, |x: &FreeEdge| x.bend),
                _ => 0,
            };
            free::midpoint(vpos(a), vpos(b), bend)
        })
        .collect();
    for (c, info) in knot.crossings().iter().zip(&scene.crossings) {
        site[c.edge.0 as usize] = P2::new(info.at.x, info.at.y);
    }
    let shift = |p: P2| P2::new(p.x + offset.x, p.y + offset.y);
    let crossings = knot
        .crossings()
        .iter()
        .map(|c| CrossingSite {
            crossing: c.id.0,
            at: shift(site[c.edge.0 as usize]),
            edge: sc.edge_ref(c.edge),
            flipped: c.flipped,
        })
        .collect();
    // Cut corners: every Termination's, and the second end of a Merge.
    let user: Vec<DartKey> = design
        .terminations
        .iter()
        .flat_map(|t| {
            let with = match &t.kind {
                TerminationKind::Merge { with } => corner_of(sc, *with),
                _ => None,
            };
            [corner_of(sc, t.at), with]
        })
        .flatten()
        .collect();
    let angle = |from: P2, to: P2| (-(to.y - from.y)).atan2(to.x - from.x);
    let mut corners = Vec::with_capacity(sc.dart_count());
    for d in (0..sc.dart_count() as u32).map(DartKey) {
        let v = sc.dart_vertex(d);
        let pv = vpos(v);
        let n = sc.ccw(d);
        let (s1, s2) = (site[d.edge().0 as usize], site[n.edge().0 as usize]);
        let (a1, a2) = (angle(pv, s1), angle(pv, s2));
        let tau = std::f64::consts::TAU;
        let mut sweep = (a2 - a1).rem_euclid(tau);
        if n == d || sweep < 1e-9 {
            sweep = tau;
        }
        let b = a1 + sweep / 2.0;
        let near = pv.dist(s1).min(pv.dist(s2));
        let half = sweep / 2.0;
        let r = if half < 85f64.to_radians() { (0.5 * near / half.cos()).min(0.9 * near) } else { 0.5 * near };
        let at = P2::new(pv.x + r * b.cos(), pv.y - r * b.sin());
        let cut = user.contains(&d);
        corners.push(CornerSite {
            corner: d,
            at: shift(at),
            dart: dart_ref(sc, d),
            cut,
            stub: !cut && sc.termination_at(d).is_some(),
        });
    }
    let unit_mm = match &scene.construction {
        Some(c) => c.cell_mm,
        None => {
            let mut l: Vec<f64> = sc
                .edges()
                .map(|e| {
                    let (a, b) = sc.edge_endpoints(e);
                    vpos(a).dist(vpos(b))
                })
                .collect();
            l.sort_by(f64::total_cmp);
            l.get(l.len() / 2).copied().unwrap_or(10.0)
        }
    };
    SandboxHits { crossings, corners, unit_mm }
}

/// Toggles the Flip of one Crossing's edge.
pub fn toggle_flip(design: &Design, edge: EdgeRef) -> Op {
    let on = design.flips.contains(&edge);
    Op::SetFlips(vec![FlipEdit { edge, before: on, after: !on }])
}

/// What the Cut tool makes (Terminations library).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CutKind {
    /// A clean pointed end.
    #[default]
    Point,
    /// A small closed loop.
    Loop,
    /// Two picked ends flow into each other.
    Merge,
    /// A Zoomorph head, tail or limb (drawn as a glyph).
    Zoomorph,
}

impl CutKind {
    /// All, in picker order.
    pub const ALL: [CutKind; 4] = [CutKind::Point, CutKind::Loop, CutKind::Merge, CutKind::Zoomorph];

    /// Stable key (form values, e2e).
    pub fn key(self) -> &'static str {
        match self {
            CutKind::Point => "point",
            CutKind::Loop => "loop",
            CutKind::Merge => "merge",
            CutKind::Zoomorph => "zoomorph",
        }
    }

    /// The Termination kind of a one-corner cut (`None` for Merge, which needs two).
    pub fn kind(self, glyph: &str) -> Option<TerminationKind> {
        match self {
            CutKind::Point => Some(TerminationKind::Point),
            CutKind::Loop => Some(TerminationKind::Loop),
            CutKind::Zoomorph => Some(TerminationKind::Zoomorph { glyph: glyph.trim().to_owned() }),
            CutKind::Merge => None,
        }
    }
}

/// The Design's Termination that cuts `corner` (at it, or merged with it).
pub fn termination_at(design: &Design, sc: &Scaffold, corner: DartKey) -> Option<usize> {
    design.terminations.iter().position(|t| {
        corner_of(sc, t.at) == Some(corner)
            || matches!(&t.kind, TerminationKind::Merge { with } if corner_of(sc, *with) == Some(corner))
    })
}

/// Adds a Termination.
pub fn add_termination(design: &Design, t: Termination) -> Op {
    let mut after = design.terminations.clone();
    after.push(t);
    Op::SetTerminations { before: design.terminations.clone(), after }
}

/// Removes Termination `i`.
pub fn remove_termination(design: &Design, i: usize) -> Op {
    let mut after = design.terminations.clone();
    if i < after.len() {
        after.remove(i);
    }
    Op::SetTerminations { before: design.terminations.clone(), after }
}

/// Cuts the strand piece at `corner` with a Point Termination, or removes
/// the Termination already cutting it.
pub fn toggle_termination(design: &Design, knot: &Knot, corner: DartKey) -> Op {
    let sc = knot.scaffold();
    match termination_at(design, sc, corner) {
        Some(i) => remove_termination(design, i),
        None => add_termination(design, Termination { at: dart_ref(sc, corner), kind: TerminationKind::Point }),
    }
}

/// Undoes what flips one Crossing: its Flip override, or a Free edge in state Flip.
fn unflip(design: &Design, edge: EdgeRef) -> Option<Op> {
    if design.flips.contains(&edge) {
        return Some(Op::SetFlips(vec![FlipEdit { edge, before: true, after: false }]));
    }
    if let (EdgeRef::Free(id), Some(g)) = (edge, free::free(design))
        && let Some(e) = g.edges.get(&id)
        && e.state == EdgeState::Flip
    {
        let after = FreeEdge { state: EdgeState::Cross, ..*e };
        return Some(Op::FreeEdges(vec![EdgeEdit { id, before: Some(*e), after: Some(after) }]));
    }
    None
}

/// *Remove Flip* at one Crossing.
pub fn remove_flip(design: &Design, knot: &Knot, crossing: CrossingId) -> Option<Op> {
    let c = knot.crossings().get(crossing.0 as usize)?;
    if !c.flipped {
        return None;
    }
    unflip(design, knot.scaffold().edge_ref(c.edge))
}

/// *Remove Flip* at every flipped Crossing.
pub fn remove_all_flips(design: &Design, knot: &Knot) -> Option<Op> {
    let ops: Vec<Op> =
        knot.crossings().iter().filter(|c| c.flipped).filter_map(|c| remove_flip(design, knot, c.id)).collect();
    (!ops.is_empty()).then_some(Op::Batch(ops))
}

/// *Make weave Plain*: the Plain weave rule, no Flip overrides and no Free
/// edge in state Flip. Terminations stay.
pub fn make_plain(design: &Design) -> Option<Op> {
    let mut ops = Vec::new();
    if design.weave != WeaveMode::Plain {
        ops.push(Op::SetWeave { before: design.weave, after: WeaveMode::Plain });
    }
    if !design.flips.is_empty() {
        ops.push(Op::SetFlips(
            design.flips.iter().map(|e| FlipEdit { edge: *e, before: true, after: false }).collect(),
        ));
    }
    if let Some(g) = free::free(design) {
        let edits: Vec<EdgeEdit> = g
            .edges
            .iter()
            .filter(|(_, e)| e.state == EdgeState::Flip)
            .map(|(k, e)| EdgeEdit {
                id: *k,
                before: Some(*e),
                after: Some(FreeEdge { state: EdgeState::Cross, ..*e }),
            })
            .collect();
        if !edits.is_empty() {
            ops.push(Op::FreeEdges(edits));
        }
    }
    (!ops.is_empty()).then_some(Op::Batch(ops))
}

/// *Move Termination by one Pass*: knotwork-core's canonical fix
/// (`fix_termination_parity`) — one of the Design's Terminations at
/// an end of `strand` moved one Pass forward or back, the first move that
/// leaves fewer Strands breaking the parity rule — as one command.
pub fn move_termination(design: &Design, knot: &Knot, strand: StrandId) -> Option<Op> {
    let fixed = knotwork_core::fix_termination_parity(design, knot, strand)?;
    Some(Op::SetTerminations { before: design.terminations.clone(), after: fixed.terminations })
}

/// A violating Crossing in the Validity panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrossingChip {
    /// Crossing index.
    pub crossing: u32,
    /// It carries a Flip (offers *Remove Flip*).
    pub flipped: bool,
}

/// An open Strand in the Validity panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrandChip {
    /// Strand index.
    pub strand: u32,
    /// Passes between its ends when odd (it cannot alternate).
    pub odd: Option<u32>,
    /// *Move Termination by one Pass* applies.
    pub movable: bool,
}

/// The Validity explanation.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidityReport {
    /// `alternating` / `non-alternating` / `open` / `non-alternating-open`.
    pub key: &'static str,
    /// The badge's message id.
    pub label_id: &'static str,
    /// Reason Facts in display order.
    pub reasons: Vec<ExplainLine>,
    /// Violating Crossings (at most [`MAX_CHIPS`]).
    pub crossings: Vec<CrossingChip>,
    /// Open Strands (at most [`MAX_CHIPS`]).
    pub strands: Vec<StrandChip>,
    /// Flipped Crossings in the whole Knot (*Remove all Flips*).
    pub flipped: usize,
    /// *Make weave Plain* would change the Design.
    pub can_make_plain: bool,
}

/// Chips listed per kind.
pub const MAX_CHIPS: usize = 40;

/// The Validity badge, its reasons, chips and available fixes.
pub fn validity_report(design: &Design, knot: &Knot) -> ValidityReport {
    let facts = knot.validity_facts(design);
    let reasons =
        facts.iter().map(|f| ExplainLine { id: f.id(), text: fact_text(f), detail: None }).collect::<Vec<_>>();
    let mut crossings = Vec::new();
    let mut strands = Vec::new();
    let odd: BTreeMap<u32, u32> = facts
        .iter()
        .filter_map(|f| match f {
            Fact::TerminationParity { strand, passes } => Some((strand.0, *passes)),
            _ => None,
        })
        .collect();
    for f in &facts {
        match f {
            Fact::ValidityFlip { crossings: cs } | Fact::ValidityFree { crossings: cs } => {
                for c in cs.iter().take(MAX_CHIPS) {
                    let flipped = knot.crossings().get(c.0 as usize).is_some_and(|x| x.flipped);
                    crossings.push(CrossingChip { crossing: c.0, flipped });
                }
            }
            Fact::ValidityOpen { strands: ss } => {
                for s in ss.iter().take(MAX_CHIPS) {
                    let o = odd.get(&s.0).copied();
                    let movable = o.is_some() && move_termination(design, knot, *s).is_some();
                    strands.push(StrandChip { strand: s.0, odd: o, movable });
                }
            }
            _ => {}
        }
    }
    ValidityReport {
        key: validity_key(knot.validity()),
        label_id: validity_id(knot.validity()),
        reasons,
        crossings,
        strands,
        flipped: knot.crossings().iter().filter(|c| c.flipped).count(),
        can_make_plain: make_plain(design).is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, FreeSource, GridSource, Pivot};
    use knotwork_format::Document;
    use knotwork_geom::{LayoutOptions, Purpose, Style, layout};

    fn apply(d: &Design, op: &Op) -> Design {
        let mut doc = Document::new(d.clone(), Style::default());
        op.apply(&mut doc).unwrap();
        doc.design
    }

    fn hits(d: &Design) -> (Knot, SandboxHits) {
        let k = d.weave().unwrap();
        let s = layout(&k, d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
        let h = sandbox_hits(d, &k, &s, P2::default());
        (k, h)
    }

    #[test]
    fn flip_one_crossing_then_fix_it() {
        let d = Design::grid(GridSource::new(3, 3));
        let (k, h) = hits(&d);
        assert_eq!(h.crossings.len(), k.crossings().len());
        let c = h.crossings[2];
        let flipped = apply(&d, &toggle_flip(&d, c.edge));
        let kf = flipped.weave().unwrap();
        assert_eq!(validity_key(kf.validity()), "non-alternating");
        let r = validity_report(&flipped, &kf);
        assert_eq!(r.crossings, vec![CrossingChip { crossing: 2, flipped: true }]);
        assert_eq!(r.reasons[0].id, "fact-validity-flip");
        assert_eq!(r.flipped, 1);
        assert!(r.can_make_plain);
        // Remove Flip restores the original Design; so does Make weave Plain.
        assert_eq!(apply(&flipped, &remove_flip(&flipped, &kf, CrossingId(2)).unwrap()), d);
        assert_eq!(apply(&flipped, &remove_all_flips(&flipped, &kf).unwrap()), d);
        assert_eq!(apply(&flipped, &make_plain(&flipped).unwrap()), d);
        assert!(make_plain(&d).is_none(), "already Plain");
    }

    #[test]
    fn crossing_sites_hit_on_the_grid() {
        let d = Design::grid(GridSource::new(2, 3));
        let (_, h) = hits(&d);
        for (i, c) in h.crossings.iter().enumerate() {
            assert_eq!(h.crossing_at(P2::new(c.at.x + 0.5, c.at.y - 0.5), 2.0), Some(i));
            let EdgeRef::Pivot(p) = c.edge else { panic!("grid edge") };
            // Doubled coordinates × cell/2 (default cell 10 mm).
            assert!((c.at.x - f64::from(p.x) * 5.0).abs() < 1e-6 && (c.at.y - f64::from(p.y) * 5.0).abs() < 1e-6);
        }
    }

    #[test]
    fn cut_makes_an_open_strand_and_the_cut_toggles_off() {
        let d = Design::grid(GridSource::new(2, 2));
        let (k, h) = hits(&d);
        // A corner piece inside the first cell.
        let i = h.corners.iter().position(|c| !c.stub).unwrap();
        let cut = apply(&d, &toggle_termination(&d, &k, h.corners[i].corner));
        let kc = cut.weave().unwrap();
        assert_eq!(validity_key(kc.validity()), "open");
        let (_, h2) = hits(&cut);
        let j = h2.corners.iter().position(|c| c.cut).expect("the cut is a site");
        assert_eq!(apply(&cut, &toggle_termination(&cut, &kc, h2.corners[j].corner)), d);
    }

    #[test]
    fn move_termination_fixes_odd_parity() {
        // Two cuts on the trefoil's one Strand an odd number of Passes apart.
        let d0 = Design::free(FreeSource::polygon(3, 30.0));
        let k0 = d0.weave().unwrap();
        let sc = k0.scaffold();
        let s = &k0.strands()[0];
        let c0 = sc.corner_of(s.route[0]);
        // The corner after the first Pass.
        let p = s.passes[0].route_index as usize;
        let c1 = sc.corner_of(s.route[p + 1]);
        let mut d = d0.clone();
        for c in [c0, c1] {
            d.terminations.push(Termination { at: dart_ref(sc, c), kind: TerminationKind::Point });
        }
        let k = d.weave().unwrap();
        let r = validity_report(&d, &k);
        assert!(r.reasons.iter().any(|l| l.id == "fact-validity-termination-parity"), "{:?}", r.reasons);
        let chip = r.strands.iter().find(|c| c.odd.is_some()).expect("an odd Strand");
        assert!(chip.movable);
        let fixed = apply(&d, &move_termination(&d, &k, StrandId(chip.strand)).unwrap());
        let kf = fixed.weave().unwrap();
        assert!(validity_report(&fixed, &kf).strands.iter().all(|c| c.odd.is_none()));
        assert_eq!(fixed.terminations.len(), 2, "moved, not added");
    }

    #[test]
    fn free_edge_in_state_flip_is_removed_by_remove_flip() {
        let mut g = FreeSource::polygon(3, 30.0);
        g.edges.get_mut(&knotwork_core::FreeEdgeId(0)).unwrap().state = EdgeState::Flip;
        let d = Design::free(g);
        let k = d.weave().unwrap();
        let r = validity_report(&d, &k);
        assert_eq!(r.flipped, 1);
        let fixed = apply(&d, &remove_all_flips(&d, &k).unwrap());
        assert_eq!(validity_key(fixed.weave().unwrap().validity()), "alternating");
        let _ = Break::None;
        let _ = Pivot::new(1, 0);
    }

    #[test]
    fn the_cut_tool_makes_loops_zoomorphs_and_merges() {
        use crate::core::cursor::PivotCursor;
        use crate::core::grid_tool::Mods;
        use crate::core::state::{Action, KeyName, Session};
        let doc = knotwork_format::Document::new(Design::grid(GridSource::new(4, 4)), knotwork_geom::Style::default());
        let mut s = Session::new(doc);
        s.act(Action::SetSandbox(true), None, 0.0);
        let cut = |s: &mut Session, p: Pivot, t: f64| {
            s.editor.cursor = PivotCursor { pivot: p, goal_x: p.x };
            let k = s.doc.design().weave().unwrap();
            s.key(KeyName::Char('u'), Mods::default(), Some(&k), t);
        };
        // Loop.
        s.act(Action::SetCutKind(CutKind::Loop), None, 0.0);
        cut(&mut s, Pivot::new(3, 2), 0.0);
        assert_eq!(s.doc.design().terminations.last().map(|t| t.kind.clone()), Some(TerminationKind::Loop));
        // Zoomorph with its glyph id.
        s.act(Action::SetCutKind(CutKind::Zoomorph), None, 0.0);
        s.act(Action::SetZoomorphGlyph("bird".into()), None, 0.0);
        cut(&mut s, Pivot::new(5, 2), 100.0);
        assert_eq!(
            s.doc.design().terminations.last().map(|t| t.kind.clone()),
            Some(TerminationKind::Zoomorph { glyph: "bird".into() })
        );
        assert_eq!(s.history.entries().len(), 2);
        // Merge: two ends, one undo entry.
        s.act(Action::SetCutKind(CutKind::Merge), None, 0.0);
        cut(&mut s, Pivot::new(2, 5), 200.0);
        assert!(s.editor.merge_first.is_some());
        assert_eq!(s.history.entries().len(), 2, "the first end alone changes nothing");
        cut(&mut s, Pivot::new(6, 5), 300.0);
        assert!(s.editor.merge_first.is_none());
        let t = s.doc.design().terminations.last().unwrap().clone();
        assert!(matches!(t.kind, TerminationKind::Merge { .. }), "{t:?}");
        assert_eq!(s.history.entries().len(), 3);
        // Cutting either end of the Merge again removes it.
        let k = s.doc.design().weave().unwrap();
        let TerminationKind::Merge { with } = t.kind else { unreachable!() };
        let c = corner_of(k.scaffold(), with).unwrap();
        assert!(termination_at(s.doc.design(), k.scaffold(), c).is_some());
        cut(&mut s, Pivot::new(6, 5), 400.0);
        assert_eq!(s.doc.design().terminations.len(), 2);
        s.act(Action::Undo, None, 500.0);
        assert_eq!(s.doc.design().terminations.len(), 3);
    }
}
