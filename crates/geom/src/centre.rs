//! Centrelines: anchors at every edge a Strand passes, Wall meta points, virtual
//! bounces in wide corners, the three Curve families and Cusps.
//!
//! Route semantics (core): a half-pass `(d, h)` is in the corner at `vertex(d)` on
//! side `h` of `d`, travelling towards the midpoint of `edge(d)`. Each route entry
//! gives an **anchor** at its edge (crossing site, K&C Type-1/Type-2 meta point);
//! span `i` joins anchor `i` to anchor `i + 1` around the corner of route entry
//! `i + 1`. Corners wider than 135° get evenly spaced **virtual bounces** (the
//! missing directions of a Grid cell: panel borders and Masks behave exactly like
//! Wall-across Breaks). A span between two bounces is a **Cusp**.

use alloc::vec::Vec;
use core::f64::consts::{FRAC_PI_2, PI, TAU};

use knotwork_core::{EdgeState, HalfPass, Hand, Knot, Origin, Strand, TerminationKind};
use kurbo::{CubicBez, ParamCurve, PathSeg, Point, Vec2};

use crate::arcs::{ArcSeg, Piece, biarc_between};
use crate::embed::Embedding;
use crate::geo::{ang_vis, hyp, left, lines_meet, meet, rot_vis, unit, wrap_tau};
use crate::path::{Pos, Seg, SegPath, arc_cubics, line};
use crate::{BiarcParams, CurveFamily, Cusp, Error, MetaOffset, ResolvedStyle, TbParams};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AKind {
    Crossing,
    Along,
    Across,
    Virtual,
}

impl AKind {
    fn bounce(self) -> bool {
        matches!(self, AKind::Across | AKind::Virtual)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Anchor {
    pub p: Point,
    pub d: Vec2,
    pub kind: AKind,
    /// A Crossing's unslid site (its edge midpoint); `p` for the others.
    pub home: Point,
    /// The point a Wall or corner anchor keeps its distance from when it
    /// follows slid crossings ([`Curves::follow`]): the Pivot for a Wall, the
    /// cell centre for a virtual bounce; `p` for a Crossing.
    pub hub: Point,
}

impl Anchor {
    fn reversed(self) -> Anchor {
        Anchor { d: -self.d, ..self }
    }
}

/// How a ribbon ends at an open Strand's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cap {
    /// Square end (open-border stubs run off the panel).
    Butt,
    /// Pointed Termination.
    Point,
}

/// A Pass located on a centreline.
#[derive(Clone, Copy, Debug)]
pub(crate) struct XPos {
    pub crossing: u32,
    pub over: bool,
    pub pos: Pos,
    pub dir: Vec2,
    pub at: Point,
}

/// Where and how an open Strand ends: the point, the unit tangent pointing out of
/// the Strand, and what ends it.
#[derive(Clone, Debug)]
pub(crate) struct EndFrame {
    pub at: Point,
    pub out: Vec2,
    pub kind: crate::EndKind,
}

/// The centreline of one Strand.
#[derive(Clone, Debug)]
pub(crate) struct Centreline {
    pub path: SegPath,
    pub crossings: Vec<XPos>,
    pub caps: [Cap; 2],
    /// Start and end of an open Strand.
    pub ends: [Option<EndFrame>; 2],
}

/// Everything the families need.
pub(crate) struct Curves<'a> {
    pub knot: &'a Knot,
    pub emb: &'a Embedding,
    pub rs: &'a ResolvedStyle,
}

/// Resumable closed-Strand and open-border run-off construction. Other
/// Terminations retain the reference path below; these routes never process
/// more than the requested number of route entries, anchors or segments.
pub(crate) struct CentreBuild {
    phase: u8,
    next: usize,
    pass_at: Vec<Option<(u32, bool)>>,
    anchors: Vec<Anchor>,
    orig: Vec<Anchor>,
    route_anchor: Vec<usize>,
    joined: Vec<bool>,
    jumped: bool,
    starts: Vec<usize>,
    cusp_id: u32,
    path: SegPath,
    crossings: Vec<XPos>,
    ends: [Option<EndFrame>; 2],
}

impl CentreBuild {
    pub(crate) fn phase_name(&self) -> &'static str {
        match self.phase {
            0 => "centreline pass slots",
            1 => "centreline passes",
            2 => "centreline anchors",
            3 | 5 => "centreline snapshot",
            4 => "centreline follow",
            6 => "centreline blend",
            7 => "centreline spans",
            8 => "centreline lengths",
            9 => "centreline crossings",
            _ => "centreline finish",
        }
    }
    pub(crate) fn new(strand: &Strand, knot: &Knot) -> Option<Self> {
        if strand.around.is_some() || strand.route.is_empty() {
            return None;
        }
        if !strand.closed {
            let sc = knot.scaffold();
            let stub = |h: HalfPass| {
                matches!(sc.vertex_origin(sc.dart_vertex(h.dart)), Origin::Stub(_)) && sc.is_run_off(sc.corner_of(h))
            };
            if !stub(strand.route[0]) || !strand.end.is_some_and(stub) {
                return None;
            }
        }
        Some(Self {
            phase: 0,
            next: 0,
            pass_at: Vec::new(),
            anchors: Vec::new(),
            orig: Vec::new(),
            route_anchor: Vec::new(),
            joined: Vec::new(),
            jumped: false,
            starts: Vec::new(),
            cusp_id: 0,
            path: SegPath::new(Vec::new(), strand.closed),
            crossings: Vec::new(),
            ends: [None, None],
        })
    }

    /// One bounded slice. Scratch arrays are populated in slices as well;
    /// no whole-route clone is hidden at a phase boundary.
    pub(crate) fn step(&mut self, curves: &Curves<'_>, strand: &Strand, budget: usize) -> bool {
        #[cfg(feature = "layout-profile")]
        let _profile = (self.phase == 7).then(|| crate::profile::Scope(5, std::time::Instant::now()));
        let n = strand.route.len();
        let follow = curves.emb.grid_slide;
        let blend = matches!(curves.rs.family, CurveFamily::TangentBezier(tb) if tb.blend && tb.blend_weight > 0.0);
        let len = match self.phase {
            3 | 4 if !follow => 0,
            5 | 6 if !blend => 0,
            0 | 2 | 9 => n,
            1 => strand.passes.len(),
            3..=7 => self.anchors.len(),
            8 => self.path.segs.len(),
            _ => return true,
        };
        let end = self.next.saturating_add(budget.max(1)).min(len);
        for i in self.next..end {
            match self.phase {
                0 => self.pass_at.push(None),
                1 => {
                    let p = &strand.passes[i];
                    self.pass_at[p.route_index as usize] = Some((p.crossing.0, p.over));
                }
                2 => {
                    let route = &strand.route;
                    self.route_anchor.push(self.anchors.len());
                    self.anchors.push(curves.anchor(route[i]));
                    self.joined.resize(self.anchors.len(), false);
                    *self.joined.last_mut().unwrap() = self.jumped;
                    self.jumped = curves.knot.scaffold().next_half_pass(route[i]) != route[(i + 1) % n];
                    if (strand.closed || i + 1 < n) && !self.jumped {
                        curves.virtuals(route[(i + 1) % n], &mut self.anchors);
                    }
                }
                3 => self.orig.push(self.anchors[i]),
                4 => curves.follow_range(&mut self.anchors, &self.orig, &self.joined, strand.closed, i..i + 1),
                5 => {
                    if i < self.orig.len() {
                        self.orig[i] = self.anchors[i];
                    } else {
                        self.orig.push(self.anchors[i]);
                    }
                }
                6 => curves.blend_range(&mut self.anchors, &self.orig, strand.closed, i..i + 1),
                7 => {
                    if i == 0 && !strand.closed {
                        let a = self.anchors[0];
                        let l = curves.run_off(strand.route[0]);
                        push_segs(&mut self.path.segs, alloc::vec![line(a.p - a.d * l, a.p)], None);
                    }
                    curves.spans_range(
                        &self.anchors,
                        &self.joined,
                        strand.closed,
                        &mut self.path.segs,
                        &mut self.starts,
                        &mut self.cusp_id,
                        i..i + 1,
                    );
                    if i + 1 == self.anchors.len() && !strand.closed {
                        let a = self.anchors[i];
                        let l = curves.run_off(strand.end.unwrap());
                        push_segs(&mut self.path.segs, alloc::vec![line(a.p, a.p + a.d * l)], None);
                    }
                }
                8 => {
                    self.path.cum.push(self.path.len);
                    self.path.len += self.path.segs[i].len;
                }
                9 => {
                    if let Some((crossing, over)) = self.pass_at[i] {
                        let a = self.anchors[self.route_anchor[i]];
                        let pos = self.path.norm(Pos { seg: self.starts[self.route_anchor[i]], off: 0.0 });
                        self.crossings.push(XPos { crossing, over, pos, dir: a.d, at: a.p });
                    }
                }
                _ => unreachable!(),
            }
        }
        self.next = end;
        if end == len {
            if self.phase == 2 && strand.closed {
                self.joined[0] = self.jumped;
            }
            if self.phase == 7 && !strand.closed && !self.path.segs.is_empty() {
                let first = &self.path.segs[0];
                let last = self.path.segs.last().unwrap();
                self.ends = [
                    Some(EndFrame {
                        at: crate::path::seg_start(first.seg),
                        out: -unit(first.tangent(0.0)),
                        kind: crate::EndKind::RunOff,
                    }),
                    Some(EndFrame { at: last.seg.end(), out: unit(last.tangent(1.0)), kind: crate::EndKind::RunOff }),
                ];
            }
            self.phase += 1;
            self.next = 0;
        }
        false
    }

    pub(crate) fn finish(self) -> Result<Centreline, Error> {
        if self.path.segs.is_empty() {
            return Err(Error::NonFinite);
        }
        Ok(Centreline { path: self.path, crossings: self.crossings, caps: [Cap::Butt; 2], ends: self.ends })
    }
}

impl Curves<'_> {
    /// The crossing angle at edge `e`: the Style's angle is the one at a square
    /// cell's 90° corner, applied as an offset from the edge's natural angle
    /// ([`Embedding::natural_angle_deg`]).
    fn theta(&self, e: knotwork_core::EdgeKey) -> f64 {
        let natural = self.emb.natural_angle_deg.get(e.0 as usize).copied().unwrap_or(45.0);
        (self.rs.crossing_angle_deg + natural - 45.0).clamp(15.0, 75.0).to_radians()
    }

    /// Meta-point offset for an edge of length `l`.
    fn delta(&self, l: f64) -> f64 {
        meta_offset_mm(self.rs, l)
    }

    /// The anchor of a half-pass at its edge.
    pub(crate) fn anchor(&self, h: HalfPass) -> Anchor {
        let sc = self.knot.scaffold();
        let d = h.dart;
        let e = d.edge();
        let t = self.emb.along(d);
        let nl = left(t);
        let nh = if h.hand == Hand::Left { nl } else { -nl };
        match sc.edge_state(e) {
            EdgeState::Cross | EdgeState::Flip => {
                let th = self.theta(e);
                let p = self.emb.site(e);
                Anchor {
                    p,
                    d: t * libm::cos(th) - nh * libm::sin(th),
                    kind: AKind::Crossing,
                    home: self.emb.mid(e),
                    hub: p,
                }
            }
            EdgeState::WallAlong => {
                let hub = self.emb.mid(e);
                let p = hub + nh * self.delta(self.emb.len(e));
                Anchor { p, d: t, kind: AKind::Along, home: p, hub }
            }
            EdgeState::WallAcross => {
                let hub = self.emb.mid(e);
                let p = hub - t * self.delta(self.emb.len(e));
                Anchor { p, d: -nh, kind: AKind::Across, home: p, hub }
            }
        }
    }

    /// Virtual bounces in the corner a half-pass is in, in travel order.
    pub(crate) fn virtuals(&self, next: HalfPass, out: &mut Vec<Anchor>) {
        let sc = self.knot.scaffold();
        let dn = next.dart;
        let (x, sigma) = match next.hand {
            Hand::Right => (sc.cw(dn), 1.0),
            Hand::Left => (sc.ccw(dn), -1.0),
        };
        let v = sc.dart_vertex(dn);
        if self.emb.at_infinity.get(v.0 as usize).copied().unwrap_or(false) {
            // The corners of a hub at infinity are the outer turning points: the
            // span between its two crossings already turns outside the last ring.
            return;
        }
        let (dx, dd) = (self.emb.dir(x), self.emb.dir(dn));
        let raw = wrap_tau(ang_vis(dd) - ang_vis(dx));
        let mut alpha = if sigma > 0.0 { raw } else { TAU - raw };
        if x == dn || !(1e-9..=TAU - 1e-9).contains(&alpha) {
            alpha = TAU;
        }
        let k = (libm::round(alpha / FRAC_PI_2) as i64 - 1).max(0) as usize;
        if k == 0 {
            return;
        }
        let lref = 0.5 * (self.emb.len(x.edge()) + self.emb.len(dn.edge()));
        let rho = (0.5 * lref - self.delta(lref)).max(0.1 * lref);
        let pv = self.emb.pos(v);
        for j in 1..=k {
            let beta = sigma * alpha * j as f64 / (k + 1) as f64;
            let u = rot_vis(dx, beta);
            let p = pv + u * rho;
            out.push(Anchor { p, d: rot_vis(u, sigma * FRAC_PI_2), kind: AKind::Virtual, home: p, hub: pv });
        }
    }

    /// The family's span between two anchors.
    fn span(&self, a: &Anchor, b: &Anchor, out: &mut Vec<Seg>, cusp: Option<u32>) {
        let mut segs = Vec::new();
        if let Some(l) = collinear(a, b) {
            segs.push(l);
        } else {
            match self.rs.family {
                CurveFamily::TangentBezier(tb) => segs.push(hermite(a, b, tb.user_scale / 8.0)),
                CurveFamily::ArcLine(_) => {
                    if !fillet(a, b, self.rs.turn_radius_mm, &mut segs) {
                        segs.push(hermite(a, b, 1.0));
                    }
                }
                CurveFamily::Biarc(_) => {
                    let arcs = arcs_between(a, b);
                    if arcs.is_empty() {
                        segs.push(hermite(a, b, 1.0));
                    } else {
                        pieces_to_segs(a.p, &arcs, &mut segs);
                    }
                }
            }
        }
        push_segs(out, segs, cusp);
    }

    /// A Pointed Cusp of the Biarc family: a pointed arch — two arcs meeting
    /// at an apex — instead of the mitre's two straight legs: the vesica lobe
    /// of a triquetra, the sweeping corner of a Solomon's knot. Each arm
    /// continues the circle of the neighbouring span through its anchor (G²
    /// there; `prev` and `next` are the anchors beyond `a` and `b`) when that
    /// circle bends the way the Cusp turns and the two circles meet ahead of
    /// both anchors; otherwise (a neighbouring span that is straight or
    /// S-shaped at the anchor — a continued circle would bend inward and the
    /// arch would dimple) the arms are the arcs tangent at `a` and `b` that
    /// meet at the mitre point. None only when the rays do not meet.
    fn arch(&self, prev: Option<&Anchor>, a: &Anchor, b: &Anchor, next: Option<&Anchor>) -> Option<Vec<PathSeg>> {
        let (mitre, _, _) = meet(a.p, a.d, b.p, b.d)?;
        let turn = a.d.cross(b.d);
        let bends_with = |arc: &ArcSeg| arc.sweep * turn > 0.0;
        let into = prev.and_then(|p| match arcs_between(p, a).last()? {
            Piece::Arc(arc) if bends_with(arc) => Some(*arc),
            _ => None,
        });
        let out_of = next.and_then(|q| match arcs_between(b, q).first()? {
            Piece::Arc(arc) if bends_with(arc) => Some(*arc),
            _ => None,
        });
        if let (Some(into), Some(out_of)) = (into, out_of)
            && let Some(segs) = self.arch_continued(a, b, &into, &out_of, mitre)
        {
            return Some(segs);
        }
        // Inscribed in the mitre: the arc leaving `a` along `a.d` through the
        // mitre point, and the arc from there into `b` along `b.d`.
        let first = ArcSeg::from_tangent(a.p, a.d, mitre);
        let second = ArcSeg::from_tangent(b.p, -b.d, mitre);
        let mut segs = Vec::new();
        match first {
            Some(arc) => arc_cubics(arc.c, arc.r, arc.a0, arc.sweep, &mut segs),
            None => segs.push(line(a.p, mitre)),
        }
        match second {
            Some(arc) => {
                // Built from `b` backwards: play it from the mitre to `b`.
                let a0 = arc.a0 + arc.sweep;
                arc_cubics(arc.c, arc.r, a0, -arc.sweep, &mut segs);
            }
            None => segs.push(line(mitre, b.p)),
        }
        Some(segs)
    }

    /// The arch whose arms continue `into` (through `a`) and `out_of` (through
    /// `b`) to the circles' intersection nearest the mitre point; None when
    /// the circles do not meet ahead of both anchors.
    fn arch_continued(
        &self,
        a: &Anchor,
        b: &Anchor,
        into: &ArcSeg,
        out_of: &ArcSeg,
        mitre: Point,
    ) -> Option<Vec<PathSeg>> {
        // The circles' intersections; the apex is the one ahead of `a` along
        // its arc's sense and behind `b` along the other's, nearest the mitre.
        let (c1, r1, c2, r2) = (into.c, into.r, out_of.c, out_of.r);
        let d = hyp(c2 - c1);
        if d < 1e-9 || d > r1 + r2 - 1e-9 || d < (r1 - r2).abs() + 1e-9 {
            return None;
        }
        let x = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
        let h = libm::sqrt((r1 * r1 - x * x).max(0.0));
        let u = (c2 - c1) / d;
        let m = c1 + u * x;
        let candidates = [m + left(u) * h, m - left(u) * h];
        let sweep_from = |arc: &ArcSeg, from: Point, to: Point| -> f64 {
            // Signed turn from `from` to `to` about the arc's centre, in the arc's sense.
            let a0 = libm::atan2(from.y - arc.c.y, from.x - arc.c.x);
            let a1 = libm::atan2(to.y - arc.c.y, to.x - arc.c.x);
            let sign = if arc.sweep >= 0.0 { 1.0 } else { -1.0 };
            wrap_tau((a1 - a0) * sign) * sign
        };
        // The tangent of a circle at `p`, in the sense of `arc`.
        let tangent_at = |arc: &ArcSeg, p: Point| -> Vec2 {
            let r = p - arc.c;
            if arc.sweep >= 0.0 { Vec2::new(-r.y, r.x) } else { Vec2::new(r.y, -r.x) }
        };
        let turn = a.d.cross(b.d);
        let mut best: Option<(f64, Point, f64, f64)> = None;
        for apex in candidates {
            let s1 = sweep_from(into, a.p, apex);
            let s2 = sweep_from(out_of, apex, b.p);
            // Each arm turns less than a half circle and does not run backwards.
            if s1.abs() < 1e-6 || s1.abs() > PI || s2.abs() < 1e-6 || s2.abs() > PI {
                continue;
            }
            // The apex points outward: the corner turns the way the Cusp turns.
            // Past each arm's farthest point the arms would meet descending — a dimple.
            if tangent_at(into, apex).cross(tangent_at(out_of, apex)) * turn <= 0.0 {
                continue;
            }
            let dist = hyp(apex - mitre);
            if best.is_none_or(|(d0, ..)| dist < d0) {
                best = Some((dist, apex, s1, s2));
            }
        }
        let (_, apex, s1, s2) = best?;
        let mut segs = Vec::new();
        let a0 = libm::atan2(a.p.y - c1.y, a.p.x - c1.x);
        arc_cubics(c1, r1, a0, s1, &mut segs);
        let b0 = libm::atan2(apex.y - c2.y, apex.x - c2.x);
        arc_cubics(c2, r2, b0, s2, &mut segs);
        Some(segs)
    }

    /// A Cusp between two bounces; `prev`/`next` are the anchors beyond them
    /// (the Biarc family's pointed arch continues their arcs).
    fn cusp(&self, prev: Option<&Anchor>, a: &Anchor, b: &Anchor, next: Option<&Anchor>, out: &mut Vec<Seg>, id: u32) {
        let mut segs = Vec::new();
        let mut shape = self.rs.cusp;
        let mut r = self.rs.cusp_radius_mm;
        if let (CurveFamily::ArcLine(al), Cusp::Pointed) = (self.rs.family, shape)
            && !al.pointed_corners
        {
            shape = Cusp::Round { r: crate::Quantity::mm(self.rs.turn_radius_mm) };
            r = self.rs.turn_radius_mm;
        }
        if let (CurveFamily::Biarc(_), Cusp::Pointed) = (self.rs.family, shape)
            && let Some(arch) = self.arch(prev, a, b, next)
        {
            push_segs(out, arch, Some(id));
            return;
        }
        match meet(a.p, a.d, b.p, b.d) {
            None => segs.push(hermite(a, b, 1.0)),
            Some((x, s, u)) => match shape {
                Cusp::Pointed => {
                    segs.push(line(a.p, x));
                    segs.push(line(x, b.p));
                }
                Cusp::Round { .. } => {
                    // The Biarc family rounds a turn-back with the span's own arcs (constant
                    // curvature through the turn); a fillet's straight legs would show.
                    let arcs =
                        if matches!(self.rs.family, CurveFamily::Biarc(_)) { arcs_between(a, b) } else { Vec::new() };
                    if !arcs.is_empty() {
                        pieces_to_segs(a.p, &arcs, &mut segs);
                    } else if !fillet(a, b, r, &mut segs) {
                        segs.push(hermite(a, b, 1.0));
                    }
                }
                Cusp::Polygonal { n } => polygonal(a, b, r, n.max(1), &mut segs),
                Cusp::Ogee => {
                    let m = s.min(u);
                    let bi = unit(b.d - a.d);
                    let bi = if hyp(bi) > 0.0 { bi } else { left(a.d) };
                    let tip = x - bi * (0.3 * m);
                    segs.push(PathSeg::Cubic(CubicBez::new(a.p, a.p + a.d * (0.55 * s), tip + bi * (0.35 * m), tip)));
                    segs.push(PathSeg::Cubic(CubicBez::new(tip, tip + bi * (0.35 * m), b.p - b.d * (0.55 * u), b.p)));
                }
            },
        }
        push_segs(out, segs, Some(id));
    }

    /// Spans through a list of anchors (`closed`: also last → first).
    /// `joined[i]`: anchor `i` is reached through a Merge (a plain connector, never a Cusp).
    fn spans(
        &self,
        anchors: &[Anchor],
        joined: &[bool],
        closed: bool,
        out: &mut Vec<Seg>,
        starts: &mut Vec<usize>,
        cusp_id: &mut u32,
    ) {
        self.spans_range(anchors, joined, closed, out, starts, cusp_id, 0..anchors.len());
    }

    fn spans_range(
        &self,
        anchors: &[Anchor],
        joined: &[bool],
        closed: bool,
        out: &mut Vec<Seg>,
        starts: &mut Vec<usize>,
        cusp_id: &mut u32,
        range: core::ops::Range<usize>,
    ) {
        let n = anchors.len();
        let m = if closed { n } else { n.saturating_sub(1) };
        for i in range {
            starts.push(out.len());
            if i >= m {
                break;
            }
            let (a, b) = (&anchors[i], &anchors[(i + 1) % n]);
            let jump = joined.get((i + 1) % n).copied().unwrap_or(false);
            if a.kind.bounce() && b.kind.bounce() && !jump {
                let prev = if closed || i > 0 { Some(&anchors[(i + n - 1) % n]) } else { None };
                let next = if closed || i + 2 < n { Some(&anchors[(i + 2) % n]) } else { None };
                // A neighbour reached through a Merge jump is no continuation.
                let prev = prev.filter(|_| !joined.get(i).copied().unwrap_or(false));
                let next = next.filter(|_| !joined.get((i + 2) % n).copied().unwrap_or(false));
                self.cusp(prev, a, b, next, out, *cusp_id);
                *cusp_id += 1;
            } else {
                self.span(a, b, out, None);
            }
        }
    }

    /// With a Grid's crossings slid off their Pivots the Wall and
    /// corner anchors follow them, each moving by the difference
    /// between where the slid crossings next to it and where the unslid ones
    /// would put it — so the Style's turn offset survives as a bias and nothing
    /// moves at slide ½. Between two crossings an anchor takes the junction of
    /// the biarc from the one to the other (position and tangent); next to one
    /// crossing it slides along its own line (through its hub, perpendicular
    /// to its direction) to where the span from that crossing is a single arc.
    /// A Wall anchor never comes nearer its Pivot than the Style's turn offset
    /// (the two Strands passing a Wall keep their spacing); a virtual bounce
    /// keeps between 0.05 and 0.45 cell from its cell centre. `joined[i]`:
    /// anchor `i` is reached through a Merge jump, so it and the anchor before
    /// it are no neighbours.
    fn follow(&self, anchors: &mut [Anchor], joined: &[bool], closed: bool) {
        if !self.emb.grid_slide {
            return;
        }
        let n = anchors.len();
        if n < 2 {
            return;
        }
        let orig: Vec<Anchor> = anchors.to_vec();
        self.follow_range(anchors, &orig, joined, closed, 0..n);
    }

    fn follow_range(
        &self,
        anchors: &mut [Anchor],
        orig: &[Anchor],
        joined: &[bool],
        closed: bool,
        range: core::ops::Range<usize>,
    ) {
        if !self.emb.grid_slide || anchors.len() < 2 {
            return;
        }
        let n = anchors.len();
        let cell = self.emb.cell_mm;
        let jumped = |i: usize| joined.get(i).copied().unwrap_or(false);
        let crossing = |j: Option<usize>| j.map(|j| orig[j]).filter(|s| s.kind == AKind::Crossing);
        for i in range {
            let a = orig[i];
            if a.kind == AKind::Crossing {
                continue;
            }
            let before = i.checked_sub(1).or(closed.then_some(n - 1)).filter(|_| !jumped(i));
            let after = (i + 1 < n).then_some(i + 1).or(closed.then_some(0)).filter(|&j| !jumped(j));
            let (prev, next) = (crossing(before), crossing(after));
            let (p, d) = match (prev, next) {
                (Some(l), Some(r)) => {
                    let (Some((pm, tm)), Some((ph, th))) =
                        (junction(l.p, l.d, r.p, r.d), junction(l.home, l.d, r.home, r.d))
                    else {
                        continue;
                    };
                    (a.p + (pm - ph), rot_vis(a.d, ang_vis(tm) - ang_vis(th)))
                }
                (Some(s), None) | (None, Some(s)) => {
                    let (Some(at), Some(home)) = (arc_apex(&a, s.p, s.d), arc_apex(&a, s.home, s.d)) else {
                        continue;
                    };
                    (a.p + (at - home), a.d)
                }
                (None, None) => continue,
            };
            let out = unit(a.p - a.hub);
            if hyp(out) < 1e-9 {
                continue;
            }
            let far = (p - a.hub).dot(out);
            let lo = if a.kind == AKind::Virtual { 0.05 * cell } else { (a.p - a.hub).dot(out) };
            let clamped = far.clamp(lo, (0.45 * cell).max(lo));
            let p = p + out * (clamped - far);
            if hyp(p - a.p) > 1.5 * cell || hyp(d) < 1e-9 {
                continue;
            }
            anchors[i].p = p;
            anchors[i].d = unit(d);
        }
    }

    /// K&C direction blending at meta points (keeps G¹: one direction per anchor).
    fn blend(&self, anchors: &mut [Anchor], closed: bool) {
        let CurveFamily::TangentBezier(tb) = self.rs.family else {
            return;
        };
        if !tb.blend || tb.blend_weight <= 0.0 {
            return;
        }
        let n = anchors.len();
        if n < 3 {
            return;
        }
        let orig: Vec<Anchor> = anchors.to_vec();
        self.blend_range(anchors, &orig, closed, 0..n);
    }

    fn blend_range(&self, anchors: &mut [Anchor], orig: &[Anchor], closed: bool, range: core::ops::Range<usize>) {
        let CurveFamily::TangentBezier(tb) = self.rs.family else { return };
        let n = anchors.len();
        if !tb.blend || tb.blend_weight <= 0.0 || n < 3 {
            return;
        }
        for i in range {
            if orig[i].kind == AKind::Crossing || (!closed && (i == 0 || i == n - 1)) {
                continue;
            }
            let (p, q) = (&orig[(i + n - 1) % n], &orig[(i + 1) % n]);
            let chord = unit(q.p - p.p);
            let lambda = (p.d.dot(q.d) + 1.0) / 2.0;
            let w = (tb.blend_weight * lambda).clamp(0.0, 1.0);
            let d = orig[i].d;
            let mixed = d + (chord - d) * w;
            if hyp(mixed) > 1e-6 && chord.dot(d) > 0.0 {
                anchors[i].d = unit(mixed);
            }
        }
    }

    /// The centreline of a Strand.
    pub(crate) fn strand(&self, strand: &Strand) -> Result<Centreline, Error> {
        let sc = self.knot.scaffold();
        if let Some(v) = strand.around {
            let mut segs = Vec::new();
            arc_cubics(self.emb.pos(v), 0.35 * self.emb.cell_mm, 0.0, TAU, &mut segs);
            let segs = segs.into_iter().map(|s| Seg::new(s, None)).collect();
            return Ok(Centreline {
                path: SegPath::new(segs, true),
                crossings: Vec::new(),
                caps: [Cap::Butt; 2],
                ends: [None, None],
            });
        }
        let route = &strand.route;
        if route.is_empty() {
            return Err(Error::Unsupported("empty strand route"));
        }
        let n = route.len();
        let mut pass_at: Vec<Option<(u32, bool)>> = alloc::vec![None; n];
        for p in &strand.passes {
            pass_at[p.route_index as usize] = Some((p.crossing.0, p.over));
        }
        // Anchors in travel order, remembering which belong to route entries.
        let mut anchors = Vec::with_capacity(2 * n);
        let mut route_anchor = Vec::with_capacity(n);
        let mut joined = Vec::with_capacity(2 * n);
        let mut jumped = false;
        for i in 0..n {
            route_anchor.push(anchors.len());
            anchors.push(self.anchor(route[i]));
            joined.resize(anchors.len(), false);
            if let Some(j) = joined.last_mut() {
                *j = jumped;
            }
            // A Merge jumps between corners: the span is a plain connector.
            let jump = sc.next_half_pass(route[i]) != route[(i + 1) % n];
            if (strand.closed || i + 1 < n) && !jump {
                self.virtuals(route[(i + 1) % n], &mut anchors);
            }
            jumped = jump;
        }
        if strand.closed
            && let Some(j) = joined.first_mut()
        {
            *j = jumped;
        }
        self.follow(&mut anchors, &joined, strand.closed);
        self.blend(&mut anchors, strand.closed);
        let mut segs: Vec<Seg> = Vec::new();
        let mut cusp_id = 0u32;
        let mut caps = [Cap::Butt; 2];
        // Start of an open Strand.
        if !strand.closed {
            let first = route[0];
            let a0 = anchors[0];
            let v0 = sc.dart_vertex(first.dart);
            if matches!(sc.vertex_origin(v0), Origin::Stub(_)) {
                let l = self.run_off(first);
                push_segs(&mut segs, alloc::vec![line(a0.p - a0.d * l, a0.p)], None);
            } else {
                caps[0] = Cap::Point;
                let mut corner = alloc::vec![self.anchor(sc.reverse_half_pass(first)).reversed()];
                self.virtuals(first, &mut corner);
                corner.push(a0);
                self.follow(&mut corner, &[], false);
                let mut cs = Vec::new();
                self.spans(&corner, &[], false, &mut cs, &mut Vec::new(), &mut cusp_id);
                let (_, tail) = split_segs(&cs, self.end_cut(&cs, false));
                segs.extend(tail);
            }
        }
        let mut starts = Vec::new();
        self.spans(&anchors, &joined, strand.closed, &mut segs, &mut starts, &mut cusp_id);
        // End of an open Strand.
        if let (false, Some(end)) = (strand.closed, strand.end) {
            let last = anchors[anchors.len() - 1];
            let ve = sc.dart_vertex(end.dart);
            if matches!(sc.vertex_origin(ve), Origin::Stub(_)) {
                let l = self.run_off(end);
                push_segs(&mut segs, alloc::vec![line(last.p, last.p + last.d * l)], None);
            } else {
                caps[1] = Cap::Point;
                let mut corner = alloc::vec![last];
                self.virtuals(end, &mut corner);
                corner.push(self.anchor(end));
                self.follow(&mut corner, &[], false);
                let mut cs = Vec::new();
                self.spans(&corner, &[], false, &mut cs, &mut Vec::new(), &mut cusp_id);
                let (head, _) = split_segs(&cs, self.end_cut(&cs, true));
                segs.extend(head);
            }
        }
        if segs.is_empty() {
            return Err(Error::NonFinite);
        }
        // End frames, and Loop Terminations drawn as a small closed loop.
        let mut ends = [None, None];
        let mut shift = 0;
        if !strand.closed {
            let kind_at = |h: HalfPass| -> crate::EndKind {
                let c = sc.corner_of(h);
                match sc.termination_at(c) {
                    _ if sc.is_run_off(c) => crate::EndKind::RunOff,
                    Some(TerminationKind::Loop) => crate::EndKind::Loop,
                    Some(TerminationKind::Zoomorph { glyph }) => crate::EndKind::Zoomorph { glyph: glyph.clone() },
                    _ => crate::EndKind::Point,
                }
            };
            let first = &segs[0];
            let (p0, d0) = (crate::path::seg_start(first.seg), unit(first.tangent(0.0)));
            let last = &segs[segs.len() - 1];
            let (p1, d1) = (last.seg.end(), unit(last.tangent(1.0)));
            let k0 = kind_at(route[0]);
            let k1 = strand.end.map_or(crate::EndKind::Point, kind_at);
            if k0 == crate::EndKind::Loop {
                let mut lp = Vec::new();
                self.end_loop(p0, d0, self.emb.pos(sc.dart_vertex(route[0].dart)), &mut lp);
                let mut pre: Vec<Seg> = lp.into_iter().map(|s| Seg::new(s, None)).collect();
                shift = pre.len();
                pre.append(&mut segs);
                segs = pre;
                caps[0] = Cap::Butt;
            }
            if k1 == crate::EndKind::Loop {
                let mut lp = Vec::new();
                let v = strand.end.map_or(p1, |h| self.emb.pos(sc.dart_vertex(h.dart)));
                self.end_loop(p1, d1, v, &mut lp);
                segs.extend(lp.into_iter().map(|s| Seg::new(s, None)));
                caps[1] = Cap::Butt;
            }
            ends = [Some(EndFrame { at: p0, out: -d0, kind: k0 }), Some(EndFrame { at: p1, out: d1, kind: k1 })];
        }
        let path = SegPath::new(segs, strand.closed);
        let mut crossings = Vec::new();
        for i in 0..n {
            if let Some((c, over)) = pass_at[i] {
                let a = anchors[route_anchor[i]];
                let pos = path.norm(Pos { seg: starts[route_anchor[i]] + shift, off: 0.0 });
                crossings.push(XPos { crossing: c, over, pos, dir: a.d, at: a.p });
            }
        }
        Ok(Centreline { path, crossings, caps, ends })
    }

    /// A Loop Termination: a full circle tangent to the strand at `p` (travelling
    /// along `d` at both ends), bulging away from `away` (the vertex of the cut
    /// corner, i.e. into the free space outside the turn). Its radius is 0.7 Width
    /// (at least 0.12 cell), so the ribbon shows a small ring.
    fn end_loop(&self, p: Point, d: Vec2, away: Point, out: &mut Vec<PathSeg>) {
        let r = (0.7 * self.rs.width_mm).max(0.12 * self.rs.cell_mm);
        let mut n = Vec2::new(d.y, -d.x);
        if n.dot(p - away) < 0.0 {
            n = -n;
        }
        let c = p + n * r;
        let a0 = libm::atan2(p.y - c.y, p.x - c.x);
        // Increasing angle turns clockwise on screen; pick the sense that starts along d.
        let t = Vec2::new(-libm::sin(a0), libm::cos(a0));
        let sweep = if t.dot(d) >= 0.0 { TAU } else { -TAU };
        arc_cubics(c, r, a0, sweep, out);
    }

    /// Length of the straight run off an open-border stub. The run-offs of
    /// neighbouring border crossings (`l` apart) converge at `2θ` and would meet
    /// `(l/2)/sin θ` out; each stops where the two ends — round caps included, with
    /// their kerbs — still clear each other by the Gap: `(l/2 − w/2 − o − g/2)/sin θ`.
    fn run_off(&self, h: HalfPass) -> f64 {
        let l = self.emb.len(h.dart.edge());
        let sin = libm::sin(self.theta(h.dart.edge())).max(0.3);
        let o: f64 = self.rs.outline_mm.iter().sum();
        let clear = 0.5 * self.rs.width_mm + o + 0.5 * self.rs.gap_mm;
        ((0.5 * l - clear) / sin).max(0.1 * l)
    }

    /// Where a Termination cuts its corner path: the two ends are `w + 2g` apart.
    fn end_cut(&self, cs: &[Seg], head: bool) -> f64 {
        let total: f64 = cs.iter().map(|s| s.len).sum();
        let half_gap = 0.5 * self.rs.width_mm + self.rs.gap_mm;
        let at = if head { 0.5 * total - half_gap } else { 0.5 * total + half_gap };
        at.clamp(0.1 * total, 0.9 * total)
    }
}

/// The meta-point offset of the resolved Style for an edge of
/// length `l`: how far the turn-back point sits from the Wall's centre, and
/// half the distance between the two Strands that pass a Wall.
pub(crate) fn meta_offset_mm(rs: &ResolvedStyle, l: f64) -> f64 {
    match rs.family {
        CurveFamily::TangentBezier(TbParams { meta_offset, .. }) => match meta_offset {
            MetaOffset::Auto => 0.25 * l,
            MetaOffset::Mm(v) => v.clamp(0.0, 0.45 * l),
            MetaOffset::Ratio(r) => r.clamp(0.0, 0.45) * l,
        },
        // Auto: (1 − 1/√2)·|e|, where the turn from a 45° port into the
        // Wall is a single arc centred on the Dot beyond the Wall's end
        // (radius |e|/√2 through both crossings) — K&C's 0.25 was tuned
        // for cubics and leaves every Grid turn-back a biarc.
        CurveFamily::Biarc(BiarcParams { meta_offset }) => match meta_offset {
            MetaOffset::Auto => (1.0 - core::f64::consts::FRAC_1_SQRT_2) * l,
            MetaOffset::Mm(v) => v.clamp(0.0, 0.45 * l),
            MetaOffset::Ratio(r) => r.clamp(0.0, 0.45) * l,
        },
        // The apex of the single arc of radius r tangent to the two 45° diagonals.
        CurveFamily::ArcLine(_) => (rs.turn_radius_mm * (core::f64::consts::SQRT_2 - 1.0)).clamp(0.05 * l, 0.45 * l),
    }
}

fn push_segs(out: &mut Vec<Seg>, segs: Vec<PathSeg>, cusp: Option<u32>) {
    for s in segs {
        let seg = Seg::new(s, cusp);
        if seg.len > 1e-9 && seg.len.is_finite() {
            out.push(seg);
        }
    }
}

/// Splits segments at arc length `at`.
fn split_segs(segs: &[Seg], at: f64) -> (Vec<Seg>, Vec<Seg>) {
    let mut head = Vec::new();
    let mut tail = Vec::new();
    let mut acc = 0.0;
    for s in segs {
        if acc + s.len <= at {
            head.push(*s);
        } else if acc >= at {
            tail.push(*s);
        } else {
            let k = at - acc;
            for (part, dst) in [(s.sub(0.0, k), &mut head), (s.sub(k, s.len), &mut tail)] {
                let seg = Seg::new(part, s.cusp);
                if seg.len > 1e-9 {
                    dst.push(seg);
                }
            }
        }
        acc += s.len;
    }
    (head, tail)
}

/// The Biarc family's span: one arc where one fits both tangents (the
/// span is symmetric about its chord's bisector), else the equal-length
/// biarc; empty for coincident anchors.
fn arcs_between(a: &Anchor, b: &Anchor) -> Vec<Piece> {
    let ch = b.p - a.p;
    if hyp(ch) < 1e-12 {
        return Vec::new();
    }
    let a0 = libm::atan2(a.d.cross(ch), a.d.dot(ch));
    let a1 = libm::atan2(ch.cross(b.d), ch.dot(b.d));
    if (a0 - a1).abs() < 1e-7 && a0.abs() < FRAC_PI_2 - 1e-7 {
        return match ArcSeg::from_tangent(a.p, a.d, b.p) {
            Some(arc) => alloc::vec![Piece::Arc(arc)],
            None => alloc::vec![Piece::Line(b.p)],
        };
    }
    biarc_between(a.p, a.d, b.p, b.d)
}

/// The junction of the biarc from `p0` along `t0` to `p3` along `t1`: the
/// point where its two arcs meet and the tangent there (the chord direction
/// when the first piece is a line). None for coincident points.
fn junction(p0: Point, t0: Vec2, p3: Point, t1: Vec2) -> Option<(Point, Vec2)> {
    match biarc_between(p0, t0, p3, t1).first()? {
        Piece::Arc(arc) => Some((arc.b, arc.end_tangent())),
        Piece::Line(b) => Some((*b, unit(*b - p0))),
    }
}

/// Where anchor `a` would sit on its own line (through `a.p`, perpendicular
/// to `a.d`) for the span from a crossing at `s` heading `sd` to be a single
/// arc: the arc's centre is where that line meets the crossing's normal and
/// the anchor lies one radius from the centre on its own side. None when the
/// normal runs along the line or the radius is absurd.
fn arc_apex(a: &Anchor, s: Point, sd: Vec2) -> Option<Point> {
    let along = left(a.d);
    let c = lines_meet(a.p, along, s, left(sd))?;
    let r = hyp(s - c);
    if !r.is_finite() || r < 1e-6 {
        return None;
    }
    let side = if (a.p - c).dot(along) >= 0.0 { 1.0 } else { -1.0 };
    Some(c + along * (side * r))
}

/// Pieces starting at `from` as path segments.
fn pieces_to_segs(from: Point, pieces: &[Piece], out: &mut Vec<PathSeg>) {
    let mut at = from;
    for pc in pieces {
        match pc {
            Piece::Line(p) => {
                out.push(line(at, *p));
                at = *p;
            }
            Piece::Arc(arc) => {
                arc_cubics(arc.c, arc.r, arc.a0, arc.sweep, out);
                at = arc.b;
            }
        }
    }
}

/// A straight line when both directions run along the chord.
fn collinear(a: &Anchor, b: &Anchor) -> Option<PathSeg> {
    let c = unit(b.p - a.p);
    let tol = 1e-9;
    (a.d.cross(c).abs() < tol && b.d.cross(c).abs() < tol && a.d.dot(c) > 0.0 && b.d.dot(c) > 0.0)
        .then(|| line(a.p, b.p))
}

/// Hermite cubic with a K&C-style magnitude, normalised so that `scale = 1`
/// (UserScale 8) reproduces a circular arc for symmetric spans.
fn hermite(a: &Anchor, b: &Anchor, scale: f64) -> PathSeg {
    let chord = hyp(b.p - a.p);
    let tau = libm::acos(a.d.dot(b.d).clamp(-1.0, 1.0));
    let ratio = if tau < 1e-6 {
        1.0 / 3.0
    } else {
        (4.0 / 3.0) * libm::tan(tau / 4.0) / (2.0 * libm::sin(tau / 2.0)).max(1e-6)
    };
    let hl = chord * ratio.min(1.0) * scale;
    PathSeg::Cubic(CubicBez::new(a.p, a.p + a.d * hl, b.p - b.d * hl, b.p))
}

/// Line–arc–line fillet of radius ≤ `r` between two anchors; false when the
/// rays do not meet ahead of both.
fn fillet(a: &Anchor, b: &Anchor, r: f64, out: &mut Vec<PathSeg>) -> bool {
    let Some(f) = fillet_geom(a, b, r) else {
        return false;
    };
    out.push(line(a.p, f.t0));
    arc_cubics(f.centre, f.r, f.a0, f.sweep, out);
    out.push(line(f.t1, b.p));
    true
}

struct Fillet {
    t0: Point,
    t1: Point,
    centre: Point,
    r: f64,
    a0: f64,
    sweep: f64,
}

fn fillet_geom(a: &Anchor, b: &Anchor, r: f64) -> Option<Fillet> {
    let (x, s, u) = meet(a.p, a.d, b.p, b.d)?;
    let tau = libm::atan2(a.d.cross(b.d), a.d.dot(b.d));
    let half = libm::tan(tau.abs() / 2.0);
    if half.is_nan() || half <= 1e-9 || tau.abs() > PI - 1e-6 {
        return None;
    }
    let tl = (r.max(0.0) * half).min(s).min(u);
    let r = tl / half;
    if r <= 1e-9 {
        return None;
    }
    let t0 = x - a.d * tl;
    let t1 = x + b.d * tl;
    let n = if tau > 0.0 { Vec2::new(-a.d.y, a.d.x) } else { Vec2::new(a.d.y, -a.d.x) };
    let centre = t0 + n * r;
    let a0 = libm::atan2(t0.y - centre.y, t0.x - centre.x);
    Some(Fillet { t0, t1, centre, r, a0, sweep: tau })
}

fn polygonal(a: &Anchor, b: &Anchor, r: f64, n: u8, out: &mut Vec<PathSeg>) {
    let Some(f) = fillet_geom(a, b, r) else {
        out.push(hermite(a, b, 1.0));
        return;
    };
    out.push(line(a.p, f.t0));
    let at = |k: u8| {
        let ang = f.a0 + f.sweep * f64::from(k) / f64::from(n);
        Point::new(f.centre.x + f.r * libm::cos(ang), f.centre.y + f.r * libm::sin(ang))
    };
    for k in 0..n {
        out.push(line(at(k), at(k + 1)));
    }
    out.push(line(f.t1, b.p));
}
