//! Capsules: reusable sub-Designs with named **ports**, placed,
//! rotated and mirrored into a host Design and joined to it port by port.
//!
//! **Library.** A Design carries its Capsules inline in
//! [`Design::capsule_library`] (the Document stores them there; a Pattern pack
//! may supply more later) and places them with [`Design::capsules`], each
//! [`CapsulePlacement`] naming a library Capsule by id.
//!
//! **Coordinates.** This release places **Grid** Capsules into **Grid** hosts. A
//! placement maps the Capsule's doubled coordinates into the host's: mirror
//! (`x → −x`) first, then `rotate` quarter turns clockwise on screen, then a
//! translation that puts the placed Capsule's bounding box's top-left primary dot
//! at `anchor` (even, even). Placed edges keep their Capsule-local ends (`A`/`B`)
//! and are addressed by their **host** Pivots, so Flips and Terminations on them
//! are ordinary [`EdgeRef::Pivot`]s; placements may not overlap each other or the
//! host's edges.
//!
//! **Ports.** A [`Port`] is a stub of the Capsule's Open border (its `at` names
//! the stub edge's Pivot in Capsule coordinates). [`CapsulePlacement::port_map`]
//! links a port to a stub of the host — or of an earlier placement — addressed in
//! host coordinates: the two stubs become one edge in state Cross (a straight
//! join) or Wall-along (a sealed join), addressed at the host stub's Pivot (the
//! port's own placed Pivot resolves to it as well). Unmapped ports stay stubs
//! ending in `Point` Terminations (drawn as run-offs). A mirrored placement turns
//! the Capsule over: its rotation system is reversed, so its weave is the
//! turned-over image ([`CapsulePlacement::reversing`]).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::design::{Cell, PivotKind, Side};
use crate::scaffold::{Builder, EdgeLookup, NONE, Origin, break_state};
use crate::{DartRef, Design, EdgeRef, EdgeState, Error, Hand, Pivot, Source, Termination, TerminationKind};

/// A named boundary dart of a Capsule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Port {
    /// Name, unique within the Capsule.
    pub name: String,
    /// The stub edge of the port (Capsule coordinates); `end` and `hand` are
    /// informational.
    pub at: DartRef,
}

/// A reusable sub-Design with ports.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Capsule {
    /// Id, unique within the library (a preset-style id such as `"acme.corners.knot"`
    /// or a Document-local one).
    pub id: String,
    /// The Capsule's Design (a Grid in this release; its Flips, Global flip and
    /// Terminations are placed with it).
    pub design: Box<Design>,
    /// The ports.
    pub ports: Vec<Port>,
}

impl Capsule {
    /// A Capsule of `design` with no ports.
    pub fn new(id: impl Into<String>, design: Design) -> Capsule {
        Capsule { id: id.into(), design: Box::new(design), ports: Vec::new() }
    }

    /// Adds a port on the stub at perimeter Pivot `pivot` (Capsule coordinates).
    pub fn with_port(mut self, name: impl Into<String>, pivot: Pivot) -> Capsule {
        let at = DartRef { edge: EdgeRef::Pivot(pivot), end: crate::EdgeEnd::A, hand: Hand::Left };
        self.ports.push(Port { name: name.into(), at });
        self
    }

    /// The port named `name`.
    pub fn port(&self, name: &str) -> Option<&Port> {
        self.ports.iter().find(|p| p.name == name)
    }
}

/// How a mapped port pair is joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PortJoin {
    /// One edge in state Cross: the strands run straight through.
    #[default]
    Straight,
    /// One edge in state Wall-along: the join is sealed.
    Sealed,
}

/// Where a port is joined.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PortLink {
    /// A stub of the host (or of an earlier placement), host coordinates.
    pub to: DartRef,
    /// Straight or sealed.
    pub join: PortJoin,
}

/// Rotation, mirror and anchor of a placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Placement {
    /// Host primary dot (even, even) where the placed bounding box's top-left lands.
    pub anchor: Pivot,
    /// Quarter turns clockwise on screen (`0..=3`; taken mod 4).
    pub rotate: u8,
    /// Mirror (`x → −x`) before rotating: turns the Capsule over.
    pub mirror: bool,
}

/// A Capsule placed into a host Design.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CapsulePlacement {
    /// Library id of the Capsule.
    pub capsule: String,
    /// Where and how.
    pub at: Placement,
    /// Port name → the host stub it joins.
    pub port_map: BTreeMap<String, PortLink>,
}

impl CapsulePlacement {
    /// A placement of `capsule` at `anchor` with no rotation, mirror or links.
    pub fn new(capsule: impl Into<String>, anchor: Pivot) -> CapsulePlacement {
        CapsulePlacement {
            capsule: capsule.into(),
            at: Placement { anchor, rotate: 0, mirror: false },
            port_map: BTreeMap::new(),
        }
    }

    /// True when the placement is orientation-reversing (mirrored): its weave is
    /// the turned-over image, as for a mirror symmetry; the UI may offer
    /// Global flip.
    pub fn reversing(&self) -> bool {
        self.at.mirror
    }

    /// Links port `name` to the host stub at perimeter Pivot `to` (straight join).
    pub fn link(mut self, name: impl Into<String>, to: Pivot) -> CapsulePlacement {
        let to = DartRef { edge: EdgeRef::Pivot(to), end: crate::EdgeEnd::A, hand: Hand::Left };
        self.port_map.insert(name.into(), PortLink { to, join: PortJoin::Straight });
        self
    }
}

/// The doubled-coordinate transform of a placement.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Transform {
    mirror: bool,
    rotate: u8,
    dx: i32,
    dy: i32,
}

impl Transform {
    /// The transform of `at` for a Capsule `w × h` in doubled units.
    pub(crate) fn new(at: &Placement, w: i32, h: i32) -> Transform {
        let mut t = Transform { mirror: at.mirror, rotate: at.rotate % 4, dx: 0, dy: 0 };
        let corners = [t.raw(0, 0), t.raw(w, 0), t.raw(0, h), t.raw(w, h)];
        let minx = corners.iter().map(|c| c.0).min().unwrap_or(0);
        let miny = corners.iter().map(|c| c.1).min().unwrap_or(0);
        t.dx = at.anchor.x - minx;
        t.dy = at.anchor.y - miny;
        t
    }

    fn raw(&self, x: i32, y: i32) -> (i32, i32) {
        let (mut x, mut y) = (if self.mirror { -x } else { x }, y);
        for _ in 0..self.rotate {
            (x, y) = (-y, x);
        }
        (x, y)
    }

    fn rawf(&self, x: f64, y: f64) -> (f64, f64) {
        let (mut x, mut y) = (if self.mirror { -x } else { x }, y);
        for _ in 0..self.rotate {
            (x, y) = (-y, x);
        }
        (x, y)
    }

    pub(crate) fn pivot(&self, p: Pivot) -> Pivot {
        let (x, y) = self.raw(p.x, p.y);
        Pivot::new(x + self.dx, y + self.dy)
    }

    pub(crate) fn point(&self, p: [f64; 2]) -> [f64; 2] {
        let (x, y) = self.rawf(p[0], p[1]);
        [x + f64::from(self.dx), y + f64::from(self.dy)]
    }

    pub(crate) fn dart(&self, d: DartRef) -> DartRef {
        let edge = match d.edge {
            EdgeRef::Pivot(p) => EdgeRef::Pivot(self.pivot(p)),
            e => e,
        };
        // A reflection reverses the rotation system: the corner on the left of a
        // dart is on its right once placed.
        let hand = if self.mirror { d.hand.other() } else { d.hand };
        DartRef { edge, end: d.end, hand }
    }
}

impl Design {
    /// The library Capsule with id `id`.
    pub fn capsule(&self, id: &str) -> Option<&Capsule> {
        self.capsule_library.iter().find(|c| c.id == id)
    }

    /// True when any placement is mirrored (turned over).
    pub fn placements_reversing(&self) -> bool {
        self.capsules.iter().any(CapsulePlacement::reversing)
    }

    /// Checks the library (unique ids, Grid Capsules, ports on stubs) and the
    /// placements' references (ids, port names); building checks the rest.
    pub fn validate_capsules(&self) -> Result<(), Error> {
        for (i, c) in self.capsule_library.iter().enumerate() {
            if self.capsule_library[..i].iter().any(|d| d.id == c.id) {
                return Err(Error::InvalidSource("duplicate Capsule id in the library"));
            }
            let g = c.design.as_grid().ok_or(Error::Unsupported("only Grid Capsules can be placed"))?;
            for (j, p) in c.ports.iter().enumerate() {
                if c.ports[..j].iter().any(|q| q.name == p.name) {
                    return Err(Error::PortMismatch { capsule: c.id.clone(), port: p.name.clone() });
                }
                port_pivot(g, p).ok_or_else(|| Error::PortMismatch { capsule: c.id.clone(), port: p.name.clone() })?;
            }
        }
        for pl in &self.capsules {
            let c = self.capsule(&pl.capsule).ok_or_else(|| Error::UnknownCapsule(pl.capsule.clone()))?;
            for name in pl.port_map.keys() {
                if c.port(name).is_none() {
                    return Err(Error::PortMismatch { capsule: c.id.clone(), port: name.clone() });
                }
            }
        }
        Ok(())
    }
}

/// The perimeter Pivot of a port, when it is a stub of the Capsule's Grid.
fn port_pivot(g: &crate::GridSource, p: &Port) -> Option<Pivot> {
    let EdgeRef::Pivot(q) = p.at.edge else { return None };
    match g.pivot_kind(q) {
        PivotKind::Perimeter { cell, side } if g.border.open_sides().contains(side) && g.is_live(cell) => Some(q),
        _ => None,
    }
}

/// Adds every placement of `design` to a built host. Returns the lookup (a map
/// now) and the placed Capsules' Terminations in host coordinates.
pub(crate) fn place_capsules(
    b: &mut Builder,
    lookup: EdgeLookup,
    design: &Design,
) -> Result<(EdgeLookup, Vec<Termination>), Error> {
    design.validate_capsules()?;
    if !matches!(design.source, Source::Grid(_)) {
        return Err(Error::Unsupported("Capsules can be placed into Grid Designs only"));
    }
    let mut map: BTreeMap<EdgeRef, u32> = BTreeMap::new();
    for e in 0..b.edges.len() {
        if let Origin::Pivot(p) = b.edges[e].origin {
            map.insert(EdgeRef::Pivot(p), e as u32);
        }
    }
    let _ = lookup;
    let mut dead = vec![false; b.vertices.len()];
    let mut terms = Vec::new();
    for pl in &design.capsules {
        let cap = design.capsule(&pl.capsule).ok_or_else(|| Error::UnknownCapsule(pl.capsule.clone()))?;
        let cd = &cap.design;
        if !cd.capsules.is_empty() {
            return Err(Error::Unsupported("nested Capsule placements"));
        }
        let g = cd.as_grid().ok_or(Error::Unsupported("only Grid Capsules can be placed"))?;
        g.validate()?;
        let (anchor, cols, rows) = (pl.at.anchor, g.cols as i32, g.cell_rows() as i32);
        if anchor.x.rem_euclid(2) != 0 || anchor.y.rem_euclid(2) != 0 {
            return Err(Error::InvalidSource("a placement anchor must be a primary dot (even, even)"));
        }
        let t = Transform::new(&pl.at, 2 * cols, 2 * rows);
        let open = g.border.open_sides();
        // Ports by local Pivot.
        let mut linked: BTreeMap<Pivot, (&PortLink, u32)> = BTreeMap::new();
        for (name, link) in &pl.port_map {
            let port =
                cap.port(name).ok_or_else(|| Error::PortMismatch { capsule: cap.id.clone(), port: name.clone() })?;
            let lp = port_pivot(g, port)
                .ok_or_else(|| Error::PortMismatch { capsule: cap.id.clone(), port: name.clone() })?;
            let target = *map.get(&link.to.edge).ok_or(Error::InvalidEdge(link.to.edge))?;
            let te = &b.edges[target as usize];
            if !te.stub {
                return Err(Error::PortMismatch { capsule: cap.id.clone(), port: name.clone() });
            }
            if linked.values().any(|(_, e)| *e == target) {
                return Err(Error::PortMismatch { capsule: cap.id.clone(), port: name.clone() });
            }
            linked.insert(lp, (link, target));
        }
        let flip_state = |lp: Pivot, hp: Pivot, s: EdgeState| -> EdgeState {
            if s != EdgeState::Cross {
                return s;
            }
            let f =
                cd.flips.contains(&EdgeRef::Pivot(lp)) ^ cd.global_flip ^ design.flips.contains(&EdgeRef::Pivot(hp));
            if f { EdgeState::Flip } else { EdgeState::Cross }
        };
        // Cells.
        let cell_id = |c: Cell| (c.row as i32 * cols + c.col as i32) as usize;
        let mut vid = vec![NONE; (cols * rows) as usize];
        let mut slots = vec![[NONE; 4]; (cols * rows) as usize];
        for row in 0..rows {
            for col in 0..cols {
                let c = Cell::new(col as u32, row as u32);
                if !g.is_live(c) {
                    continue;
                }
                let (x, y) = c.centre();
                let p = t.point([f64::from(x), f64::from(y)]);
                let q = t.pivot(Pivot::new(x, y));
                // Placed cells may lie left of or above the host; their Origin wraps.
                let origin =
                    Origin::Cell(Cell::new(((q.x - 1).div_euclid(2)) as u32, ((q.y - 1).div_euclid(2)) as u32));
                vid[cell_id(c)] = b.vertex(origin, p);
                dead.push(false);
            }
        }
        let mut stubs = Vec::new();
        let (w, h) = (2 * cols, 2 * rows);
        for y in 0..=h {
            for x in 0..=w {
                let lp = Pivot::new(x, y);
                if !lp.has_pivot_parity() {
                    continue;
                }
                let hp = t.pivot(lp);
                match g.pivot_kind(lp) {
                    PivotKind::Interior { a, b: bb } => {
                        if vid[cell_id(a)] == NONE || vid[cell_id(bb)] == NONE {
                            continue;
                        }
                        let state = if g.is_fixed_pivot(lp) {
                            EdgeState::WallAlong
                        } else {
                            flip_state(lp, hp, break_state(lp, g.break_at(lp)))
                        };
                        let e = b.edge(vid[cell_id(a)], vid[cell_id(bb)], state, Origin::Pivot(hp), false);
                        let (sa, sb) = if lp.joins_horizontal_neighbours() { (0, 2) } else { (3, 1) };
                        slots[cell_id(a)][sa] = 2 * e;
                        slots[cell_id(bb)][sb] = 2 * e + 1;
                        claim(&mut map, EdgeRef::Pivot(hp), e)?;
                    }
                    PivotKind::Perimeter { cell, side } => {
                        if !open.contains(side) || vid[cell_id(cell)] == NONE {
                            continue;
                        }
                        let v = vid[cell_id(cell)];
                        let slot = match side {
                            Side::E => 0,
                            Side::N => 1,
                            Side::W => 2,
                            Side::S => 3,
                        };
                        if let Some((link, target)) = linked.get(&lp) {
                            // Re-target the host stub: its far end moves onto this cell.
                            let te = *target as usize;
                            let far = 2 * *target + 1;
                            let s = b.darts[far as usize].vertex;
                            dead[s as usize] = true;
                            b.darts[far as usize].vertex = v;
                            b.edges[te].stub = false;
                            let host_ref = match b.edges[te].origin {
                                Origin::Pivot(p) => p,
                                _ => hp,
                            };
                            b.edges[te].set_state(match link.join {
                                PortJoin::Straight => flip_state(lp, host_ref, EdgeState::Cross),
                                PortJoin::Sealed => EdgeState::WallAlong,
                            });
                            slots[cell_id(cell)][slot] = far;
                            claim(&mut map, EdgeRef::Pivot(hp), *target)?;
                        } else {
                            let (dx, dy) = match side {
                                Side::N => (0, -1),
                                Side::E => (1, 0),
                                Side::S => (0, 1),
                                Side::W => (-1, 0),
                            };
                            let sp = t.point([f64::from(x + dx), f64::from(y + dy)]);
                            let s = b.vertex(Origin::Stub(hp), sp);
                            dead.push(false);
                            let e = b.edge(v, s, flip_state(lp, hp, EdgeState::Cross), Origin::Pivot(hp), true);
                            slots[cell_id(cell)][slot] = 2 * e;
                            stubs.push((s, 2 * e + 1));
                            claim(&mut map, EdgeRef::Pivot(hp), e)?;
                        }
                    }
                    PivotKind::Outside => {}
                }
            }
        }
        for (i, v) in vid.iter().enumerate() {
            if *v == NONE {
                continue;
            }
            let mut ds: Vec<u32> = slots[i].iter().copied().filter(|d| *d != NONE).collect();
            if t.mirror {
                ds.reverse();
            }
            b.rotation(*v, &ds);
        }
        for (s, d) in stubs {
            b.rotation(s, &[d]);
        }
        for tm in &cd.terminations {
            let kind = match &tm.kind {
                TerminationKind::Merge { with } => TerminationKind::Merge { with: t.dart(*with) },
                k => k.clone(),
            };
            terms.push(Termination { at: t.dart(tm.at), kind });
        }
    }
    b.remove_vertices(&dead);
    Ok((EdgeLookup::Map(map), terms))
}

/// Records `r → e`, refusing a reference that already names another edge.
fn claim(map: &mut BTreeMap<EdgeRef, u32>, r: EdgeRef, e: u32) -> Result<(), Error> {
    match map.insert(r, e) {
        Some(old) if old != e => Err(Error::InvalidSource("Capsule placements overlap")),
        _ => Ok(()),
    }
}
