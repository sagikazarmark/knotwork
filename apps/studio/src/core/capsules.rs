//! Capsules in the editor (CONTEXT.md *Capsule*): a Grid
//! selection becomes a library Capsule whose ports are its open sides; the
//! library is renamed and pruned; Capsules are placed onto the host Grid
//! (rotated by quarter turns, mirrored, the anchor snapped to a primary dot so
//! every Pivot keeps its parity) with their ports joined to the host's
//! Open-border stubs — or an earlier placement's — by adjacency, straight or
//! sealed; placements are moved, turned and deleted. Every change is one
//! undo entry ([`Op::SetCapsuleLibrary`], [`Op::SetPlacements`]). Pure.
//!
//! **Coordinates.** A placement maps Capsule doubled coordinates by mirror
//! (`x → −x`), `rotate` quarter turns clockwise, then a translation putting
//! the placed bounding box's top-left primary dot at the anchor
//! ([`Xf`], as knotwork-core builds it).

use std::collections::{BTreeMap, BTreeSet};

use knotwork_core::{
    Border, Capsule, CapsulePlacement, Cell, DartRef, Design, EdgeEnd, EdgeRef, GridSource, Hand, Pivot, Placement,
    PortJoin, PortLink, Side, SideSet, Source, UnitRef,
};

use super::geometry::P2;
use super::ops::Op;

/// Why a Capsule command is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CapsuleError {
    /// Capsules are cut from and placed into Grid Designs only.
    NotGrid,
    /// Nothing selected.
    Empty,
    /// An id that is empty or already used.
    Id,
    /// A Border uses the Capsule as its Unit.
    InUse,
    /// No such Capsule or placement.
    Unknown,
    /// The core refused the result (overlap, non-planar ports, …).
    Core(String),
}

impl CapsuleError {
    /// The message id.
    pub fn message_id(&self) -> &'static str {
        match self {
            CapsuleError::NotGrid => "capsule-err-grid",
            CapsuleError::Empty => "capsule-err-empty",
            CapsuleError::Id => "capsule-err-id",
            CapsuleError::InUse => "capsule-err-in-use",
            CapsuleError::Unknown => "capsule-err-unknown",
            CapsuleError::Core(_) => "capsule-err-core",
        }
    }

    /// The message.
    pub fn text(&self) -> String {
        match self {
            CapsuleError::Core(m) => crate::i18n::tf(self.message_id(), &[("msg", m.clone().into())]),
            _ => crate::i18n::t(self.message_id()),
        }
    }
}

/// The first free `capsule-N` id.
pub fn next_id(design: &Design) -> String {
    (1..).map(|n| format!("capsule-{n}")).find(|id| design.capsule(id).is_none()).unwrap_or_default()
}

/// The port name of the `k`-th (0-based) Pivot along a side.
fn port_name(side: Side, k: u32) -> String {
    let s = match side {
        Side::N => "N",
        Side::E => "E",
        Side::S => "S",
        Side::W => "W",
    };
    format!("{s}{}", k + 1)
}

/// Adds a port on every live perimeter cell of every open side.
fn with_open_ports(id: &str, g: GridSource, flips: BTreeSet<EdgeRef>) -> Capsule {
    let (w, h) = (2 * g.cols as i32, 2 * g.cell_rows() as i32);
    let open = g.border.open_sides();
    let mut ports: Vec<(String, Pivot)> = Vec::new();
    for side in open.iter() {
        let n = if matches!(side, Side::N | Side::S) { g.cols } else { g.cell_rows() };
        for k in 0..n {
            let (cell, p) = match side {
                Side::N => (Cell::new(k, 0), Pivot::new(2 * k as i32 + 1, 0)),
                Side::S => (Cell::new(k, g.cell_rows() - 1), Pivot::new(2 * k as i32 + 1, h)),
                Side::W => (Cell::new(0, k), Pivot::new(0, 2 * k as i32 + 1)),
                Side::E => (Cell::new(g.cols - 1, k), Pivot::new(w, 2 * k as i32 + 1)),
            };
            if g.is_live(cell) {
                ports.push((port_name(side, k), p));
            }
        }
    }
    let mut d = Design::grid(g);
    d.flips = flips;
    let mut c = Capsule::new(id, d);
    for (name, p) in ports {
        c = c.with_port(name, p);
    }
    c
}

/// A Capsule of the selected cells of a Grid: their bounding
/// rectangle with its Breaks and Flips, the unselected cells masked, and a
/// port on every live cell of each **open** side — a side facing more of the
/// host, or an Open side of the host's Border.
pub fn from_cells(host: &Design, cells: &BTreeSet<Cell>, id: &str) -> Result<Capsule, CapsuleError> {
    let g = host.as_grid().ok_or(CapsuleError::NotGrid)?;
    let cells: Vec<Cell> = cells.iter().copied().filter(|c| g.contains(*c)).collect();
    if cells.is_empty() {
        return Err(CapsuleError::Empty);
    }
    let c0 = cells.iter().map(|c| c.col).min().unwrap_or(0);
    let c1 = cells.iter().map(|c| c.col).max().unwrap_or(0);
    let r0 = cells.iter().map(|c| c.row).min().unwrap_or(0);
    let r1 = cells.iter().map(|c| c.row).max().unwrap_or(0);
    let mut cg = GridSource::new(c1 - c0 + 1, r1 - r0 + 1);
    let (dx, dy) = (2 * c0 as i32, 2 * r0 as i32);
    let local = |p: Pivot| Pivot::new(p.x - dx, p.y - dy);
    for (p, b) in &g.breaks {
        let q = local(*p);
        if cg.check_pivot(q).is_ok() {
            cg.breaks.insert(q, *b);
        }
    }
    for r in r0..=r1 {
        for c in c0..=c1 {
            let cell = Cell::new(c, r);
            if !cells.contains(&cell) || g.masks.contains(&cell) {
                cg.masks.insert(Cell::new(c - c0, r - r0));
            }
        }
    }
    let host_open = g.border.open_sides();
    let mut open = SideSet::NONE;
    for (side, inner) in
        [(Side::N, r0 > 0), (Side::S, r1 + 1 < g.cell_rows()), (Side::W, c0 > 0), (Side::E, c1 + 1 < g.cols)]
    {
        if inner || host_open.contains(side) {
            open.insert(side);
        }
    }
    cg.border = if open.is_empty() { Border::Closed } else { Border::Open { sides: open } };
    let flips: BTreeSet<EdgeRef> = host
        .flips
        .iter()
        .filter_map(|e| match e {
            EdgeRef::Pivot(p) => Some(local(*p)).filter(|q| cg.check_pivot(*q).is_ok()).map(EdgeRef::Pivot),
            _ => None,
        })
        .collect();
    let c = with_open_ports(id, cg, flips);
    c.design.weave().map_err(|e| CapsuleError::Core(e.to_string()))?;
    Ok(c)
}

fn library_op(design: &Design, after: Vec<Capsule>) -> Op {
    Op::SetCapsuleLibrary { before: design.capsule_library.clone(), after }
}

fn placements_op(design: &Design, after: Vec<CapsulePlacement>) -> Op {
    Op::SetPlacements { before: design.capsules.clone(), after }
}

/// *Make Capsule from selection*: the selected cells become a new library
/// Capsule. Returns the command and the new id.
pub fn make_op(design: &Design, cells: &BTreeSet<Cell>) -> Result<(Op, String), CapsuleError> {
    let id = next_id(design);
    let c = from_cells(design, cells, &id)?;
    let mut lib = design.capsule_library.clone();
    lib.push(c);
    Ok((library_op(design, lib), id))
}

/// A Border's inline Unit saved as a library Capsule and used by reference
/// (one undo entry). Returns the command and the new id.
pub fn from_unit_op(design: &Design) -> Result<(Op, String), CapsuleError> {
    let b = design.as_border().ok_or(CapsuleError::NotGrid)?;
    let UnitRef::Grid(g) = &b.unit else { return Err(CapsuleError::Unknown) };
    let id = next_id(design);
    let mut lib = design.capsule_library.clone();
    lib.push(Capsule::new(id.clone(), Design::grid(g.clone())));
    let mut nb = b.clone();
    nb.unit = UnitRef::Capsule(id.clone());
    let ops = vec![
        library_op(design, lib),
        Op::SetSource { before: Box::new(design.source.clone()), after: Box::new(Source::Border(nb)) },
    ];
    Ok((Op::Batch(ops), id))
}

fn valid_id(id: &str) -> bool {
    let id = id.trim();
    !id.is_empty() && id.len() <= 64 && !id.chars().any(char::is_control)
}

/// Renames a library Capsule and every reference to it (placements, a
/// Border's Unit and Corner unit).
pub fn rename_op(design: &Design, old: &str, new: &str) -> Result<Op, CapsuleError> {
    let new = new.trim();
    if design.capsule(old).is_none() {
        return Err(CapsuleError::Unknown);
    }
    if !valid_id(new) || (new != old && design.capsule(new).is_some()) {
        return Err(CapsuleError::Id);
    }
    let lib = design
        .capsule_library
        .iter()
        .map(|c| if c.id == old { Capsule { id: new.to_owned(), ..c.clone() } } else { c.clone() })
        .collect();
    let pls = design
        .capsules
        .iter()
        .map(|p| if p.capsule == old { CapsulePlacement { capsule: new.to_owned(), ..p.clone() } } else { p.clone() })
        .collect();
    let mut ops = vec![library_op(design, lib), placements_op(design, pls)];
    if let Some(b) = design.as_border() {
        let mut nb = b.clone();
        let fix = |r: &mut UnitRef| {
            if matches!(r, UnitRef::Capsule(id) if id == old) {
                *r = UnitRef::Capsule(new.to_owned());
            }
        };
        fix(&mut nb.unit);
        if let knotwork_core::CornerStyle::Unit(u) = &mut nb.corner {
            fix(u);
        }
        if &nb != b {
            ops.push(Op::SetSource { before: Box::new(design.source.clone()), after: Box::new(Source::Border(nb)) });
        }
    }
    Ok(Op::Batch(ops))
}

/// True when a Border refers to the Capsule.
pub fn used_by_border(design: &Design, id: &str) -> bool {
    design.as_border().is_some_and(|b| {
        let uses = |r: &UnitRef| matches!(r, UnitRef::Capsule(x) if x == id);
        uses(&b.unit) || matches!(&b.corner, knotwork_core::CornerStyle::Unit(u) if uses(u))
    })
}

/// Deletes a library Capsule and its placements (refused while a Border uses it).
pub fn delete_op(design: &Design, id: &str) -> Result<Op, CapsuleError> {
    if design.capsule(id).is_none() {
        return Err(CapsuleError::Unknown);
    }
    if used_by_border(design, id) {
        return Err(CapsuleError::InUse);
    }
    let lib = design.capsule_library.iter().filter(|c| c.id != id).cloned().collect();
    let pls: Vec<CapsulePlacement> = design.capsules.iter().filter(|p| p.capsule != id).cloned().collect();
    let mut ops = Vec::new();
    if pls.len() != design.capsules.len() {
        ops.push(placements_op(design, pls));
    }
    ops.push(library_op(design, lib));
    Ok(Op::Batch(ops))
}

// ───────────────────────────── placements ─────────────────────────────

/// The doubled-coordinate transform of a placement (knotwork-core's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Xf {
    mirror: bool,
    rotate: u8,
    dx: i32,
    dy: i32,
}

impl Xf {
    fn raw(&self, x: i32, y: i32) -> (i32, i32) {
        let (mut x, mut y) = (if self.mirror { -x } else { x }, y);
        for _ in 0..self.rotate {
            (x, y) = (-y, x);
        }
        (x, y)
    }

    /// The transform of `at` for a Capsule `w × h` (doubled units).
    pub fn new(at: &Placement, w: i32, h: i32) -> Xf {
        let mut t = Xf { mirror: at.mirror, rotate: at.rotate % 4, dx: 0, dy: 0 };
        let c = [t.raw(0, 0), t.raw(w, 0), t.raw(0, h), t.raw(w, h)];
        t.dx = at.anchor.x - c.iter().map(|p| p.0).min().unwrap_or(0);
        t.dy = at.anchor.y - c.iter().map(|p| p.1).min().unwrap_or(0);
        t
    }

    /// A Capsule Pivot in host coordinates.
    pub fn pivot(&self, p: Pivot) -> Pivot {
        let (x, y) = self.raw(p.x, p.y);
        Pivot::new(x + self.dx, y + self.dy)
    }
}

/// A Capsule's size in doubled units `(w, h)`, unrotated.
pub fn size(c: &Capsule) -> (i32, i32) {
    c.design.as_grid().map_or((2, 2), |g| (2 * g.cols as i32, 2 * g.cell_rows() as i32))
}

/// The placed bounding box: top-left primary dot and doubled `(w, h)`.
pub fn placed_box(c: &Capsule, at: &Placement) -> (Pivot, i32, i32) {
    let (w, h) = size(c);
    let (w, h) = if at.rotate % 2 == 1 { (h, w) } else { (w, h) };
    (at.anchor, w, h)
}

/// The anchor (a primary dot) that centres a Capsule's placed box on `d`
/// (doubled coordinates): snapped so every Pivot keeps its parity.
pub fn anchor_at(c: &Capsule, rotate: u8, d: P2) -> Pivot {
    let (w, h) = size(c);
    let (w, h) = if rotate % 2 == 1 { (h, w) } else { (w, h) };
    let snap = |v: f64| ((v / 2.0).round() * 2.0) as i32;
    Pivot::new(snap(d.x - f64::from(w) / 2.0), snap(d.y - f64::from(h) / 2.0))
}

/// The ports of a placement in host coordinates, by name.
pub fn placed_ports(c: &Capsule, at: &Placement) -> Vec<(String, Pivot)> {
    let (w, h) = size(c);
    let t = Xf::new(at, w, h);
    c.ports
        .iter()
        .filter_map(|p| match p.at.edge {
            EdgeRef::Pivot(q) => Some((p.name.clone(), t.pivot(q))),
            _ => None,
        })
        .collect()
}

/// Stubs a new port can join: the host Grid's Open-border stubs and the
/// unjoined ports of `earlier` placements, minus the stubs already joined.
fn free_stubs(design: &Design, earlier: &[CapsulePlacement]) -> BTreeSet<Pivot> {
    let mut out = BTreeSet::new();
    if let Some(g) = design.as_grid() {
        let (w, h) = (2 * g.cols as i32, 2 * g.cell_rows() as i32);
        for side in g.border.open_sides().iter() {
            let n = if matches!(side, Side::N | Side::S) { g.cols } else { g.cell_rows() };
            for k in 0..n {
                let (cell, p) = match side {
                    Side::N => (Cell::new(k, 0), Pivot::new(2 * k as i32 + 1, 0)),
                    Side::S => (Cell::new(k, g.cell_rows() - 1), Pivot::new(2 * k as i32 + 1, h)),
                    Side::W => (Cell::new(0, k), Pivot::new(0, 2 * k as i32 + 1)),
                    Side::E => (Cell::new(g.cols - 1, k), Pivot::new(w, 2 * k as i32 + 1)),
                };
                if g.is_live(cell) && !g.is_fixed_pivot(p) {
                    out.insert(p);
                }
            }
        }
    }
    for pl in earlier {
        let Some(c) = design.capsule(&pl.capsule) else { continue };
        for (name, p) in placed_ports(c, &pl.at) {
            if !pl.port_map.contains_key(&name) {
                out.insert(p);
            }
        }
        for link in pl.port_map.values() {
            if let EdgeRef::Pivot(p) = link.to.edge {
                out.remove(&p);
            }
        }
    }
    out
}

/// Port mapping by adjacency: every port whose placed Pivot is a free stub
/// is joined to it (keeping the join kind `keep` had for that port).
pub fn auto_ports(
    design: &Design,
    c: &Capsule,
    at: &Placement,
    earlier: &[CapsulePlacement],
    keep: &BTreeMap<String, PortLink>,
) -> BTreeMap<String, PortLink> {
    let free = free_stubs(design, earlier);
    placed_ports(c, at)
        .into_iter()
        .filter(|(_, p)| free.contains(p))
        .map(|(name, p)| {
            let join = keep.get(&name).map_or(PortJoin::Straight, |l| l.join);
            let to = DartRef { edge: EdgeRef::Pivot(p), end: EdgeEnd::A, hand: Hand::Left };
            (name, PortLink { to, join })
        })
        .collect()
}

/// Checks that the placements build (no overlap, ports planar).
fn check(design: &Design, after: &[CapsulePlacement]) -> Result<(), CapsuleError> {
    let mut d = design.clone();
    d.capsules = after.to_vec();
    d.weave().map(|_| ()).map_err(|e| CapsuleError::Core(e.to_string()))
}

/// Places a library Capsule (ports joined by adjacency).
pub fn place_op(design: &Design, id: &str, at: Placement) -> Result<Op, CapsuleError> {
    if design.as_grid().is_none() {
        return Err(CapsuleError::NotGrid);
    }
    let c = design.capsule(id).ok_or(CapsuleError::Unknown)?;
    let port_map = auto_ports(design, c, &at, &design.capsules, &BTreeMap::new());
    let mut after = design.capsules.clone();
    after.push(CapsulePlacement { capsule: id.to_owned(), at, port_map });
    check(design, &after)?;
    Ok(placements_op(design, after))
}

/// Moves, turns or mirrors placement `index` (its ports re-joined by adjacency).
pub fn edit_op(design: &Design, index: usize, at: Placement) -> Result<Op, CapsuleError> {
    let pl = design.capsules.get(index).ok_or(CapsuleError::Unknown)?;
    let c = design.capsule(&pl.capsule).ok_or(CapsuleError::Unknown)?;
    let mut after = design.capsules.clone();
    after[index].at = at;
    after[index].port_map = auto_ports(design, c, &at, &design.capsules[..index], &pl.port_map);
    // Later placements re-join too (a stub may have appeared or gone).
    for i in index + 1..after.len() {
        if let Some(ci) = design.capsule(&after[i].capsule) {
            let keep = after[i].port_map.clone();
            after[i].port_map = auto_ports(design, ci, &after[i].at, &after[..i], &keep);
        }
    }
    check(design, &after)?;
    Ok(placements_op(design, after))
}

/// Sets how port `port` of placement `index` is joined (`None`: not joined,
/// it runs off).
pub fn join_op(design: &Design, index: usize, port: &str, join: Option<PortJoin>) -> Result<Op, CapsuleError> {
    let pl = design.capsules.get(index).ok_or(CapsuleError::Unknown)?;
    let c = design.capsule(&pl.capsule).ok_or(CapsuleError::Unknown)?;
    let mut after = design.capsules.clone();
    match join {
        None => {
            after[index].port_map.remove(port);
        }
        Some(j) => match after[index].port_map.get_mut(port) {
            Some(l) => l.join = j,
            None => {
                let mut keep = BTreeMap::new();
                let dummy = DartRef { edge: EdgeRef::Pivot(Pivot::new(1, 0)), end: EdgeEnd::A, hand: Hand::Left };
                keep.insert(port.to_owned(), PortLink { to: dummy, join: j });
                let auto = auto_ports(design, c, &pl.at, &design.capsules[..index], &keep);
                let link = auto.get(port).cloned().ok_or(CapsuleError::Unknown)?;
                after[index].port_map.insert(port.to_owned(), link);
            }
        },
    }
    check(design, &after)?;
    Ok(placements_op(design, after))
}

/// Deletes placement `index` (later placements re-join by adjacency).
pub fn remove_op(design: &Design, index: usize) -> Result<Op, CapsuleError> {
    if index >= design.capsules.len() {
        return Err(CapsuleError::Unknown);
    }
    let mut after = design.capsules.clone();
    after.remove(index);
    for i in index..after.len() {
        if let Some(ci) = design.capsule(&after[i].capsule) {
            let keep = after[i].port_map.clone();
            after[i].port_map = auto_ports(design, ci, &after[i].at, &after[..i], &keep);
        }
    }
    check(design, &after)?;
    Ok(placements_op(design, after))
}

// ───────────────────────────── the session ─────────────────────────────

/// A Capsule being placed: it follows the pointer until a click drops it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceDraft {
    /// Library id.
    pub capsule: String,
    /// Quarter turns clockwise.
    pub rotate: u8,
    /// Mirrored (turned over).
    pub mirror: bool,
    /// Where it would land (the snapped anchor under the pointer).
    pub anchor: Option<Pivot>,
}

impl PlaceDraft {
    /// The placement it would make.
    pub fn placement(&self) -> Option<Placement> {
        Some(Placement { anchor: self.anchor?, rotate: self.rotate, mirror: self.mirror })
    }
}

/// Capsule commands (Design panel, canvas, keys); each Document edit is one
/// undo entry.
#[derive(Clone, Debug, PartialEq)]
pub enum CapsuleAction {
    /// The selected cells become a library Capsule.
    MakeFromSelection,
    /// A Border's inline Unit becomes a library Capsule it refers to.
    MakeFromUnit,
    /// Rename (old id, new id).
    Rename(String, String),
    /// Delete a library Capsule and its placements.
    Delete(String),
    /// Start placing a library Capsule on the canvas.
    Place(String),
    /// Turn the Capsule being placed a quarter clockwise.
    TurnDraft,
    /// Mirror the Capsule being placed.
    MirrorDraft,
    /// Stop placing.
    CancelPlace,
    /// Turn placement `i` a quarter clockwise.
    Turn(usize),
    /// Mirror placement `i` (turns it over).
    Mirror(usize),
    /// Move placement `i` by whole cells.
    Move(usize, i32, i32),
    /// Delete placement `i`.
    Remove(usize),
    /// How port `name` of placement `i` is joined.
    Join(usize, String, PortJoin),
}

impl super::state::Session {
    fn refuse_capsule(&mut self, e: &CapsuleError) {
        let msg = e.text();
        self.ui.notice = Some(msg.clone());
        self.announce(msg);
    }

    /// A mirrored placement turns its Capsule over: say so and
    /// offer Global flip, as a mirror symmetry does.
    fn turned_over(&mut self) {
        self.editor.flip_offer = Some(knotwork_core::SymmetryOp::MirrorH);
        let msg = crate::i18n::t("capsule-turned-over");
        self.ui.notice = Some(msg.clone());
        self.announce(msg);
    }

    fn capsule_commit(&mut self, r: Result<Op, CapsuleError>, label: crate::i18n::Msg, now_ms: f64) -> bool {
        match r {
            Ok(op) if op.is_noop() => false,
            Ok(op) => self.commit(op, label, now_ms),
            Err(e) => {
                self.refuse_capsule(&e);
                false
            }
        }
    }

    /// A Capsule command.
    pub(super) fn capsule_action(&mut self, a: CapsuleAction, now_ms: f64) -> bool {
        use crate::i18n::{Msg, t};
        let design = self.doc.design().clone();
        let placement = |i: usize| design.capsules.get(i).map(|p| p.at);
        match a {
            CapsuleAction::MakeFromSelection => {
                let cells = self.editor.selection.cells.clone();
                match make_op(&design, &cells) {
                    Ok((op, id)) => self.commit(op, Msg::new("history-capsule-make").arg("id", id), now_ms),
                    Err(e) => {
                        self.refuse_capsule(&e);
                        false
                    }
                }
            }
            CapsuleAction::MakeFromUnit => match from_unit_op(&design) {
                Ok((op, id)) => self.commit(op, Msg::new("history-capsule-make").arg("id", id), now_ms),
                Err(e) => {
                    self.refuse_capsule(&e);
                    false
                }
            },
            CapsuleAction::Rename(old, new) => {
                let label = Msg::new("history-capsule-rename").arg("id", new.trim().to_owned());
                self.capsule_commit(rename_op(&design, &old, &new), label, now_ms)
            }
            CapsuleAction::Delete(id) => {
                let label = Msg::new("history-capsule-delete").arg("id", id.clone());
                self.capsule_commit(delete_op(&design, &id), label, now_ms)
            }
            CapsuleAction::Place(id) => {
                if design.as_grid().is_none() {
                    self.refuse_capsule(&CapsuleError::NotGrid);
                    return false;
                }
                if design.capsule(&id).is_none() {
                    return false;
                }
                self.editor.placing = Some(PlaceDraft { capsule: id, rotate: 0, mirror: false, anchor: None });
                self.editor.context = None;
                self.announce(t("a11y-capsule-placing"));
                false
            }
            CapsuleAction::TurnDraft | CapsuleAction::MirrorDraft => {
                if let Some(d) = self.editor.placing.as_mut() {
                    if a == CapsuleAction::TurnDraft {
                        d.rotate = (d.rotate + 1) % 4;
                    } else {
                        d.mirror = !d.mirror;
                    }
                }
                false
            }
            CapsuleAction::CancelPlace => {
                self.editor.placing = None;
                false
            }
            CapsuleAction::Turn(i) => {
                let Some(mut at) = placement(i) else { return false };
                at.rotate = (at.rotate + 1) % 4;
                self.capsule_commit(edit_op(&design, i, at), Msg::new("history-capsule-turn"), now_ms)
            }
            CapsuleAction::Mirror(i) => {
                let Some(mut at) = placement(i) else { return false };
                at.mirror = !at.mirror;
                let ok = self.capsule_commit(edit_op(&design, i, at), Msg::new("history-capsule-mirror"), now_ms);
                if ok && at.mirror {
                    self.turned_over();
                }
                ok
            }
            CapsuleAction::Move(i, dx, dy) => {
                let Some(mut at) = placement(i) else { return false };
                at.anchor = Pivot::new(at.anchor.x + 2 * dx, at.anchor.y + 2 * dy);
                self.capsule_commit(edit_op(&design, i, at), Msg::new("history-capsule-move"), now_ms)
            }
            CapsuleAction::Remove(i) => {
                self.capsule_commit(remove_op(&design, i), Msg::new("history-capsule-remove"), now_ms)
            }
            CapsuleAction::Join(i, port, join) => {
                self.capsule_commit(join_op(&design, i, &port, Some(join)), Msg::new("history-capsule-join"), now_ms)
            }
        }
    }

    /// Drops the Capsule being placed at its anchor (one undo entry).
    fn drop_capsule(&mut self, now_ms: f64) -> bool {
        let Some(d) = self.editor.placing.clone() else { return false };
        let Some(at) = d.placement() else { return false };
        let design = self.doc.design().clone();
        let label = crate::i18n::Msg::new("history-capsule-place").arg("id", d.capsule.clone());
        let ok = self.capsule_commit(place_op(&design, &d.capsule, at), label, now_ms);
        if ok {
            self.editor.placing = None;
            if at.mirror {
                self.turned_over();
            }
        }
        ok
    }

    /// The pointer while a Capsule is being placed: it follows the pointer
    /// (snapped to primary dots), a click drops it, a right-click stops;
    /// panning still works. `None` when not placing.
    pub(super) fn place_input(
        &mut self,
        input: &super::grid_tool::Input,
        frame: Option<&super::geometry::GridFrame>,
        now_ms: f64,
    ) -> Option<bool> {
        use super::grid_tool::{Button, GridTool, Input};
        let draft = self.editor.placing.clone()?;
        if matches!(self.editor.grid_tool, GridTool::Panning { .. }) {
            return None;
        }
        let c = self.doc.design().capsule(&draft.capsule)?.clone();
        let frame = frame?;
        match *input {
            Input::Move { mm, .. } => {
                self.editor.pointer_mm = Some(mm);
                if let Some(d) = self.editor.placing.as_mut() {
                    d.anchor = Some(anchor_at(&c, d.rotate, frame.doubled(mm)));
                }
                Some(false)
            }
            Input::Down { button: Button::Middle, .. } => None,
            Input::Down { .. } if self.editor.space_held => None,
            Input::Down { button: Button::Secondary, .. } => {
                self.editor.placing = None;
                Some(false)
            }
            Input::Down { mm, .. } => {
                if let Some(d) = self.editor.placing.as_mut() {
                    d.anchor = Some(anchor_at(&c, d.rotate, frame.doubled(mm)));
                }
                Some(self.drop_capsule(now_ms))
            }
            Input::Leave => {
                self.editor.pointer_mm = None;
                Some(false)
            }
            Input::Up { .. } | Input::Cancel => Some(false),
        }
    }

    /// Keys while placing: R turns, M mirrors, Enter drops at the Pivot
    /// cursor, Escape stops.
    pub(super) fn place_key(&mut self, key: super::state::KeyName, now_ms: f64) -> Option<bool> {
        use super::state::KeyName as K;
        let draft = self.editor.placing.clone()?;
        let a = match key {
            K::Char('r') => CapsuleAction::TurnDraft,
            K::Char('m') => CapsuleAction::MirrorDraft,
            K::Escape => CapsuleAction::CancelPlace,
            K::Enter => {
                let c = self.doc.design().capsule(&draft.capsule)?.clone();
                let p = self.editor.cursor.pivot;
                let d = P2::new(f64::from(p.x), f64::from(p.y));
                if let Some(x) = self.editor.placing.as_mut() {
                    x.anchor = Some(anchor_at(&c, x.rotate, d));
                }
                return Some(self.drop_capsule(now_ms));
            }
            _ => return None,
        };
        self.capsule_action(a, now_ms);
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::Break;
    use knotwork_format::Document;
    use knotwork_geom::Style;

    fn host(cols: u32, rows: u32, open: &[Side]) -> Design {
        let mut g = GridSource::new(cols, rows);
        if !open.is_empty() {
            g.border = Border::Open { sides: SideSet::of(open) };
        }
        Design::grid(g)
    }

    fn apply(d: &Design, op: &Op) -> Design {
        let mut doc = Document::new(d.clone(), Style::default());
        op.apply(&mut doc).unwrap();
        doc.design
    }

    #[test]
    fn a_selection_becomes_a_capsule_with_ports_on_its_open_sides() {
        let mut d = host(6, 4, &[]);
        d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
        d.flips.insert(EdgeRef::Pivot(Pivot::new(4, 3)));
        // Columns 1–2, rows 0–1: the west, east and south sides face the host; north is its closed edge.
        let cells: BTreeSet<Cell> = (0..2).flat_map(|r| (1..3).map(move |c| Cell::new(c, r))).collect();
        let c = from_cells(&d, &cells, "c").unwrap();
        let g = c.design.as_grid().unwrap();
        assert_eq!((g.cols, g.cell_rows()), (2, 2));
        assert_eq!(g.break_at(Pivot::new(1, 2)), Break::Horizontal, "the Break moved with the cells");
        assert!(c.design.flips.contains(&EdgeRef::Pivot(Pivot::new(2, 3))));
        assert_eq!(g.border.open_sides(), SideSet::of(&[Side::E, Side::S, Side::W]));
        let names: Vec<&str> = c.ports.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["E1", "E2", "S1", "S2", "W1", "W2"]);
        // Unselected cells inside the bounding box are masked.
        let l: BTreeSet<Cell> = [Cell::new(1, 0), Cell::new(2, 1)].into();
        let c = from_cells(&d, &l, "l").unwrap();
        assert_eq!(c.design.as_grid().unwrap().masks.len(), 2);
        assert_eq!(from_cells(&d, &BTreeSet::new(), "x").unwrap_err(), CapsuleError::Empty);
    }

    #[test]
    fn library_commands_round_trip() {
        let d = host(4, 2, &[Side::E]);
        let cells: BTreeSet<Cell> = [Cell::new(2, 0), Cell::new(3, 0), Cell::new(2, 1), Cell::new(3, 1)].into();
        let (op, id) = make_op(&d, &cells).unwrap();
        assert_eq!(id, "capsule-1");
        let d1 = apply(&d, &op);
        assert_eq!(next_id(&d1), "capsule-2");
        assert_eq!(apply(&d1, &op.invert()), d);
        let placed =
            apply(&d1, &place_op(&d1, &id, Placement { anchor: Pivot::new(8, 0), rotate: 0, mirror: false }).unwrap());
        // Rename follows the placements.
        let r = rename_op(&placed, &id, "corner").unwrap();
        let renamed = apply(&placed, &r);
        assert_eq!(renamed.capsules[0].capsule, "corner");
        assert_eq!(apply(&renamed, &r.invert()), placed);
        assert_eq!(rename_op(&placed, &id, " ").unwrap_err(), CapsuleError::Id);
        // Delete removes its placements; undo restores both.
        let del = delete_op(&placed, &id).unwrap();
        let gone = apply(&placed, &del);
        assert!(gone.capsule_library.is_empty() && gone.capsules.is_empty());
        assert_eq!(apply(&gone, &del.invert()), placed);
    }

    #[test]
    fn placing_twice_joins_ports_by_adjacency() {
        // A 4 × 2 host open on the east; a 2 × 2 Capsule open west and east.
        let mut d = host(4, 2, &[Side::E]);
        let mut g = GridSource::new(2, 2);
        g.border = Border::Open { sides: SideSet::of(&[Side::W, Side::E]) };
        d.capsule_library.push(with_open_ports("c", g, BTreeSet::new()));
        let plait = |cols| host(cols, 2, &[Side::E]).weave().unwrap();
        // First placement right of the host: its west ports join the host's stubs.
        let op = place_op(&d, "c", Placement { anchor: Pivot::new(8, 0), rotate: 0, mirror: false }).unwrap();
        let d1 = apply(&d, &op);
        assert_eq!(d1.capsules[0].port_map.keys().cloned().collect::<Vec<_>>(), ["W1", "W2"]);
        // Second right of the first: joins the first's free east ports.
        let op2 = place_op(&d1, "c", Placement { anchor: Pivot::new(12, 0), rotate: 0, mirror: false }).unwrap();
        let d2 = apply(&d1, &op2);
        assert_eq!(d2.capsules[1].port_map.len(), 2);
        let k = d2.weave().unwrap();
        assert_eq!(k.counts().crossings, plait(8).counts().crossings, "a straight continuation of the plait");
        // Overlapping the host is refused.
        assert!(matches!(
            place_op(&d, "c", Placement { anchor: Pivot::new(4, 0), rotate: 0, mirror: false }),
            Err(CapsuleError::Core(_))
        ));
        // Turned half: its east ports now face west and join again.
        let t = edit_op(&d2, 1, Placement { anchor: Pivot::new(12, 0), rotate: 2, mirror: false }).unwrap();
        let d3 = apply(&d2, &t);
        assert_eq!(d3.capsules[1].port_map.keys().cloned().collect::<Vec<_>>(), ["E1", "E2"]);
        assert_eq!(apply(&d3, &t.invert()), d2);
        // Moved away and turned a quarter: nothing to join.
        let t = edit_op(&d2, 1, Placement { anchor: Pivot::new(20, 0), rotate: 1, mirror: false }).unwrap();
        assert!(apply(&d2, &t).capsules[1].port_map.is_empty());
        // Sealed join; unjoin; remove.
        let s = join_op(&d2, 0, "W1", Some(PortJoin::Sealed)).unwrap();
        assert_eq!(apply(&d2, &s).capsules[0].port_map["W1"].join, PortJoin::Sealed);
        // An adjacent port cannot be left unjoined: its stub would sit on the host's.
        assert!(matches!(join_op(&d2, 0, "W1", None), Err(CapsuleError::Core(_))));
        let rm = remove_op(&d2, 0).unwrap();
        let d4 = apply(&d2, &rm);
        assert_eq!(d4.capsules.len(), 1);
        assert_eq!(apply(&d4, &rm.invert()), d2);
    }

    #[test]
    fn anchors_snap_to_primary_dots_and_mirroring_reverses() {
        let c = with_open_ports("c", GridSource::new(3, 2), BTreeSet::new());
        let a = anchor_at(&c, 0, P2::new(10.4, 3.2));
        assert_eq!((a.x.rem_euclid(2), a.y.rem_euclid(2)), (0, 0));
        assert_eq!(
            placed_box(&c, &Placement { anchor: a, rotate: 1, mirror: false }).1,
            4,
            "a quarter turn swaps w and h"
        );
        let at = Placement { anchor: Pivot::new(0, 0), rotate: 0, mirror: true };
        let t = Xf::new(&at, 6, 4);
        assert_eq!(t.pivot(Pivot::new(0, 1)), Pivot::new(6, 1), "mirrored: west becomes east");
        let pl = CapsulePlacement { capsule: "c".into(), at, port_map: BTreeMap::new() };
        assert!(pl.reversing());
    }

    #[test]
    fn a_border_unit_saved_as_a_capsule() {
        let d = crate::core::borders::BorderSpec::default().design().unwrap();
        let (op, id) = from_unit_op(&d).unwrap();
        let d1 = apply(&d, &op);
        assert!(used_by_border(&d1, &id));
        assert_eq!(delete_op(&d1, &id).unwrap_err(), CapsuleError::InUse);
        assert_eq!(d1.weave().unwrap().counts(), d.weave().unwrap().counts());
        let r = rename_op(&d1, &id, "band").unwrap();
        let d2 = apply(&d1, &r);
        assert!(used_by_border(&d2, "band"));
        for e in
            [CapsuleError::NotGrid, CapsuleError::Empty, CapsuleError::Id, CapsuleError::InUse, CapsuleError::Unknown]
        {
            assert!(e.message_id().starts_with("capsule-err-"));
        }
    }

    use crate::core::geometry::GridFrame;
    use crate::core::grid_tool::{Button, Input, Mods, PointerKind};
    use crate::core::state::{Action, KeyName, Session};

    fn click(s: &mut Session, f: &GridFrame, d: (f64, f64)) -> bool {
        let mm = f.at(0, 0);
        let mm = P2::new(mm.x + d.0 * f.cell_mm / 2.0, mm.y + d.1 * f.cell_mm / 2.0);
        let px = s.editor.viewport.mm_to_px(mm);
        s.pointer(Input::Move { px, mm, mods: Mods::default() }, Some(f), None, 0.0);
        let down = Input::Down {
            px,
            mm,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let a = s.pointer(down, Some(f), None, 0.0);
        let b = s.pointer(Input::Up { px, mm, mods: Mods::default(), t_ms: 10.0 }, Some(f), None, 10.0);
        a || b
    }

    #[test]
    fn make_place_twice_mirror_and_undo_through_the_session() {
        let mut s = Session::new(Document::new(host(4, 2, &[Side::E]), Style::default()));
        let f = GridFrame { origin: P2::new(10.0, 10.0), cell_mm: 10.0, cols: 4, rows: 2 };
        s.editor.frame = Some(f);
        s.editor.viewport.size_px = P2::new(1000.0, 600.0);
        // Make a Capsule of the two east columns (open west, where the Grid continues, and east).
        s.editor.selection.cells = [Cell::new(2, 0), Cell::new(3, 0), Cell::new(2, 1), Cell::new(3, 1)].into();
        assert!(s.act(Action::Capsule(CapsuleAction::MakeFromSelection), None, 0.0));
        let c = s.doc.design().capsule("capsule-1").unwrap().clone();
        assert_eq!(c.ports.len(), 4);
        // Place it east of the Grid: the pointer centres it; a click drops it.
        s.act(Action::Capsule(CapsuleAction::Place("capsule-1".into())), None, 0.0);
        assert!(click(&mut s, &f, (10.2, 2.1)));
        assert!(s.editor.placing.is_none());
        let pl = s.doc.design().capsules[0].clone();
        assert_eq!(pl.at.anchor, Pivot::new(8, 0));
        assert_eq!(pl.port_map.len(), 2, "the west ports joined the Grid's stubs");
        // Twice: east of the first.
        s.act(Action::Capsule(CapsuleAction::Place("capsule-1".into())), None, 0.0);
        assert!(click(&mut s, &f, (14.0, 2.0)));
        assert_eq!(s.doc.design().capsules.len(), 2);
        assert_eq!(s.doc.design().capsules[1].port_map.len(), 2);
        assert_eq!(s.history.entries().len(), 3);
        // Placing onto the Grid is refused with a notice; nothing recorded.
        s.act(Action::Capsule(CapsuleAction::Place("capsule-1".into())), None, 0.0);
        assert!(!click(&mut s, &f, (4.0, 2.0)));
        assert!(s.ui.notice.is_some() && s.editor.placing.is_some());
        s.key(KeyName::Escape, Mods::default(), None, 0.0);
        assert!(s.editor.placing.is_none());
        // Mirror the second: turned over, Global flip offered.
        assert!(s.act(Action::Capsule(CapsuleAction::Mirror(1)), None, 0.0));
        assert!(s.doc.design().placements_reversing());
        assert!(s.editor.flip_offer.is_some());
        assert!(s.act(Action::AcceptFlipOffer, None, 0.0));
        assert!(s.doc.design().global_flip);
        // Undo back to the empty library.
        for _ in 0..5 {
            s.act(Action::Undo, None, 0.0);
        }
        assert!(s.doc.design().capsules.is_empty() && s.doc.design().capsule_library.is_empty());
    }
}
