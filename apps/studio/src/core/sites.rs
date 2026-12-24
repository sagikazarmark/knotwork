//! Pivot sites of the Polar and lattice Sources (in the
//! editor): where each Pivot and each maskable cell lies in list mm, the
//! orientation of its Break glyph, hit-testing with the pointer hit radii (Voronoi
//! for small touch targets), keyboard steps between sites, and the pointer
//! reducer of the Break, Mask and Select tools on these Sources. Pure.
//!
//! Positions are computed from the Sources' public geometry exactly as
//! knotwork-geom embeds them (`Embedding::edge_mid`): a Polar Pivot on
//! the true arc/radius (`PolarSource::point`), triangular-lattice edges at the
//! midpoints of axial points `[2i + j, √3·(top − j)]`, honeycomb edges at √3
//! times those, tilted Grids rotated 45° about the panel centre, wrapped Grids
//! drawn as their unrolled strip (a seam Pivot has a site on both sides). The
//! tests check every Scaffold edge's embedded midpoint against these sites.
//! Inactive Pivots (beside a masked cell, or carrying a Wall) have no Crossing
//! in the Scene, which is why the sites are not read from it.

use std::collections::{BTreeMap, HashMap};
use std::f64::consts::FRAC_1_SQRT_2;

use knotwork_core::{Break, Cell, Design, Knot, LatticeExtent, LatticeKind, Origin, Pivot, PolarSource, Source};

use super::borders::StripMap;
use super::cursor::{Dir, PivotCursor};
use super::geometry::{P2, RectMm};
use super::grid_tool::{Button, Effect, Gesture, Input, PointerKind, Tool};

const SQRT3: f64 = 1.732_050_807_568_877_2;

/// One place where a Pivot is drawn and hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The Pivot.
    pub pivot: Pivot,
    /// Where (list mm).
    pub at: P2,
    /// Unit direction of a `Break::Horizontal` glyph there (tangential on a
    /// Polar Source, along the Scaffold edge on triangular and honeycomb
    /// lattices); a Vertical glyph is perpendicular.
    pub h_dir: P2,
}

/// A maskable cell and its centre (list mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellSite {
    /// The cell (sector/ring, lattice point, …).
    pub cell: Cell,
    /// Its centre.
    pub at: P2,
}

/// The sites of one Design (rebuilt after every derivation).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sites {
    /// Pivot sites.
    pub sites: Vec<Site>,
    /// Maskable cells.
    pub cells: Vec<CellSite>,
    /// The cell pitch (mm): one ring, one lattice edge.
    pub cell_mm: f64,
    /// The family of the coordinates (copy/paste between Sources).
    pub family: Family,
    /// Doubled periods of wrapping coordinates (`x` round a Polar Source or
    /// a glued pair of borders).
    pub wrap: (Option<i32>, Option<i32>),
    /// Doubled extent of the Pivot coordinates.
    pub span: (i32, i32),
    /// A Border's strip Pivots and the Unit Pivots they edit;
    /// `None` for Polar and lattice Sources.
    pub strip: Option<StripMap>,
    by_pivot: BTreeMap<Pivot, Vec<usize>>,
    buckets: HashMap<(i64, i64), Vec<usize>>,
    cell_buckets: HashMap<(i64, i64), Vec<usize>>,
}

/// Doubled coordinates of square-like Sources (Grid, Polar, tilted and
/// wrapped) or of the triangular lattice (Tri, Hex). An even offset keeps
/// Pivot parity in both, but a fragment only makes sense in its own family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Family {
    /// Grid-like doubled `(x, y)`.
    #[default]
    Square,
    /// Doubled axial `(i, j)`.
    Triangular,
}

impl Family {
    /// The family of a Source.
    pub fn of(source: &Source) -> Family {
        match source {
            Source::Lattice(l) if l.has_relative_breaks() => Family::Triangular,
            _ => Family::Square,
        }
    }

    /// The key written into clipboard fragments.
    pub fn key(self) -> &'static str {
        match self {
            Family::Square => "square",
            Family::Triangular => "triangular",
        }
    }
}

/// True for Sources whose Pivots the editor addresses through [`Sites`]
/// (Polar and lattices; the Grid has its arithmetic frame, Free graphs edges).
pub fn uses_sites(design: &Design) -> bool {
    matches!(design.source, Source::Polar(_) | Source::Lattice(_) | Source::Border(_))
}

fn unit(v: P2) -> P2 {
    let l = v.x.hypot(v.y);
    if l > 1e-12 { P2::new(v.x / l, v.y / l) } else { P2::new(1.0, 0.0) }
}

fn perp(v: P2) -> P2 {
    P2::new(-v.y, v.x)
}

/// `(i, j)` axial points of an extent (mirrors knotwork-core's `in_extent`).
fn in_extent(e: LatticeExtent, i: i64, j: i64) -> bool {
    match e {
        LatticeExtent::Triangle { side } => i >= 0 && j >= 0 && i + j < i64::from(side),
        LatticeExtent::Parallelogram { a, b } => (0..i64::from(a)).contains(&i) && (0..i64::from(b)).contains(&j),
        LatticeExtent::Hexagon { radius } => {
            let r = i64::from(radius);
            let (di, dj) = (i - r, j - r);
            di.abs().max(dj.abs()).max((di + dj).abs()) <= r
        }
        LatticeExtent::Rect { .. } => false,
    }
}

fn tri_points(e: LatticeExtent) -> Vec<(i64, i64)> {
    let n = match e {
        LatticeExtent::Triangle { side } => i64::from(side),
        LatticeExtent::Parallelogram { a, b } => i64::from(a.max(b)),
        LatticeExtent::Hexagon { radius } => 2 * i64::from(radius) + 1,
        LatticeExtent::Rect { .. } => 0,
    };
    (0..n).flat_map(|j| (0..n).map(move |i| (i, j))).filter(|(i, j)| in_extent(e, *i, *j)).collect()
}

impl Sites {
    /// The sites of a Polar or lattice Design drawn with cells of `cell_mm`
    /// and shifted by the DisplayList offset (`list = scene + offset`).
    /// `None` for Grid and Free-graph Designs (and unknown Sources).
    ///
    /// `knot` (the Knot of `design`, when at hand) makes Polar sites exact:
    /// knotwork-geom bends Polar edges through the arc point, so a Crossing sits
    /// on that Bézier's midpoint (`Embedding::edge_site`), a little inside
    /// the arc; Pivots without an edge (masked neighbours, no Knot) keep the
    /// arc point.
    pub fn build(design: &Design, cell_mm: f64, offset: P2, knot: Option<&Knot>) -> Option<Sites> {
        if let Source::Border(_) = &design.source {
            return border(design, cell_mm, offset, knot);
        }
        let k = cell_mm / 2.0;
        let at = |x: f64, y: f64| P2::new(x * k + offset.x, y * k + offset.y);
        let mut sites = Vec::new();
        let mut cells = Vec::new();
        match &design.source {
            Source::Polar(p) => polar(p, &design.source, &at, &mut sites, &mut cells),
            Source::Lattice(l) => match (&l.lattice, l.extent) {
                (LatticeKind::Tri | LatticeKind::Hex, e) => {
                    let hex = matches!(l.lattice, LatticeKind::Hex);
                    let s = if hex { SQRT3 } else { 1.0 };
                    let top = tri_points(e).iter().map(|v| v.1).max().unwrap_or(0) as f64;
                    let pos = |x: f64, y: f64| at(s * (x + y / 2.0), s * SQRT3 * (top - y / 2.0));
                    for p in design.source.user_pivots() {
                        let f = match (p.x.rem_euclid(2), p.y.rem_euclid(2)) {
                            (1, 0) => P2::new(1.0, 0.0),
                            (0, 1) => P2::new(0.5, -SQRT3 / 2.0),
                            _ => P2::new(0.5, SQRT3 / 2.0),
                        };
                        // Horizontal = Wall-along: the glyph runs along the Scaffold edge,
                        // which on the honeycomb crosses the triangular edge at right angles.
                        let h_dir = if hex { perp(f) } else { f };
                        sites.push(Site { pivot: p, at: pos(f64::from(p.x), f64::from(p.y)), h_dir });
                    }
                    for (i, j) in tri_points(e) {
                        let cell = Cell::new(i as u32, j as u32);
                        if l.contains(cell) {
                            cells.push(CellSite { cell, at: pos(2.0 * i as f64, 2.0 * j as f64) });
                        }
                    }
                }
                (LatticeKind::Tilted | LatticeKind::Square, LatticeExtent::Rect { cols, rows }) => {
                    let tilted = matches!(l.lattice, LatticeKind::Tilted);
                    let (cx, cy) = (f64::from(cols), f64::from(rows));
                    let s = FRAC_1_SQRT_2;
                    let rot = |x: f64, y: f64| {
                        if tilted {
                            let (dx, dy) = (x - cx, y - cy);
                            at(cx + s * (dx + dy), cy + s * (dy - dx))
                        } else {
                            at(x, y)
                        }
                    };
                    let h_dir = if tilted { P2::new(s, -s) } else { P2::new(1.0, 0.0) };
                    for p in design.source.user_pivots() {
                        sites.push(Site { pivot: p, at: rot(f64::from(p.x), f64::from(p.y)), h_dir });
                    }
                    for r in 0..rows {
                        for c in 0..cols {
                            let cell = Cell::new(c, r);
                            cells.push(CellSite { cell, at: rot(f64::from(2 * c + 1), f64::from(2 * r + 1)) });
                        }
                    }
                }
                (LatticeKind::Wrapped { .. }, LatticeExtent::Rect { cols, rows }) => {
                    let wrap = l.wrap()?;
                    let (w, h) = (2 * cols as i32, 2 * rows as i32);
                    let h_dir = P2::new(1.0, 0.0);
                    for p in design.source.user_pivots() {
                        sites.push(Site { pivot: p, at: at(f64::from(p.x), f64::from(p.y)), h_dir });
                        // A seam Pivot is drawn on both edges of the unrolled strip.
                        if p.joins_horizontal_neighbours() && p.x == 0 && wrap.wraps_x() {
                            sites.push(Site { pivot: p, at: at(f64::from(w), f64::from(p.y)), h_dir });
                        }
                        if !p.joins_horizontal_neighbours() && p.y == 0 && wrap.wraps_y() {
                            sites.push(Site { pivot: p, at: at(f64::from(p.x), f64::from(h)), h_dir });
                        }
                    }
                    for r in 0..rows {
                        for c in 0..cols {
                            let cell = Cell::new(c, r);
                            cells.push(CellSite { cell, at: at(f64::from(2 * c + 1), f64::from(2 * r + 1)) });
                        }
                    }
                }
                _ => return None,
            },
            _ => return None,
        }
        if let (Source::Polar(_), Some(knot)) = (&design.source, knot)
            && let Ok(emb) = knotwork_geom::embed(design, knot, cell_mm, 0.5)
        {
            let sc = knot.scaffold();
            let exact: BTreeMap<Pivot, P2> = sc
                .edges()
                .filter_map(|e| match sc.edge_origin(e) {
                    Origin::Pivot(q) => {
                        let m = emb.edge_site.get(e.0 as usize)?;
                        Some((q, P2::new(m.x + offset.x, m.y + offset.y)))
                    }
                    _ => None,
                })
                .collect();
            for s in &mut sites {
                if let Some(at) = exact.get(&s.pivot) {
                    s.at = *at;
                }
            }
        }
        let (wrap, span) = match &design.source {
            Source::Polar(p) => ((Some(2 * p.sectors as i32), None), (2 * p.sectors as i32, 2 * p.cell_rings() as i32)),
            Source::Lattice(l) => {
                let (w, h) = match l.extent {
                    LatticeExtent::Rect { cols, rows } => (2 * cols as i32, 2 * rows as i32),
                    _ => (0, 0),
                };
                let wr = l.wrap();
                ((wr.filter(|x| x.wraps_x()).map(|_| w), wr.filter(|x| x.wraps_y()).map(|_| h)), (w, h))
            }
            _ => ((None, None), (0, 0)),
        };
        let mut out =
            Sites { sites, cells, cell_mm, family: Family::of(&design.source), wrap, span, ..Sites::default() };
        out.index();
        Some(out)
    }

    fn bucket(&self, p: P2) -> (i64, i64) {
        let b = self.cell_mm.max(1e-6);
        ((p.x / b).floor() as i64, (p.y / b).floor() as i64)
    }

    fn index(&mut self) {
        for (i, s) in self.sites.iter().enumerate() {
            self.by_pivot.entry(s.pivot).or_default().push(i);
            let b = self.bucket(s.at);
            self.buckets.entry(b).or_default().push(i);
        }
        for (i, c) in self.cells.iter().enumerate() {
            let b = self.bucket(c.at);
            self.cell_buckets.entry(b).or_default().push(i);
        }
    }

    fn near<'a>(
        &self,
        buckets: &'a HashMap<(i64, i64), Vec<usize>>,
        at: P2,
        r_mm: f64,
    ) -> impl Iterator<Item = usize> + 'a {
        let (bx, by) = self.bucket(at);
        let n = (r_mm / self.cell_mm.max(1e-6)).ceil() as i64 + 1;
        (by - n..=by + n)
            .flat_map(move |y| (bx - n..=bx + n).map(move |x| (x, y)))
            .filter_map(move |b| buckets.get(&b))
            .flatten()
            .copied()
    }

    /// The nearest site within `r_mm` whose Pivot passes `keep`.
    pub fn nearest(&self, at: P2, r_mm: f64, keep: impl Fn(Pivot) -> bool) -> Option<(usize, f64)> {
        self.near(&self.buckets, at, r_mm)
            .map(|i| (i, self.sites[i].at.dist(at)))
            .filter(|(i, d)| *d <= r_mm && keep(self.sites[*i].pivot))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
    }

    /// True when `p` can carry a Break here: an editable Pivot of the Source,
    /// or on a Border a strip Pivot that edits its Unit or Corner unit.
    pub fn editable(&self, source: &Source, p: Pivot) -> bool {
        match &self.strip {
            Some(m) => m.contains_key(&p),
            None => source.is_user_pivot(p),
        }
    }

    /// The Break a site shows (a Border's is its Unit's).
    pub fn break_at(&self, design: &Design, p: Pivot) -> Break {
        match &self.strip {
            Some(m) => super::borders::strip_break(design, m, p),
            None => design.source.break_at(p),
        }
    }

    /// Every Break to draw, by site Pivot.
    pub fn breaks(&self, design: &Design) -> Vec<(Pivot, Break)> {
        match &self.strip {
            Some(m) => super::borders::strip_breaks(design, m),
            None => design.source.breaks().map(|b| b.iter().map(|(p, b)| (*p, *b)).collect()).unwrap_or_default(),
        }
    }

    /// The editable Pivot under a list-mm point: within
    /// `max(12, 0.35·cell)` px for a mouse, `max(44, 0.45·cell)` for touch,
    /// `max(20, 0.35·cell)` for a pen; when the cell is under 44 px on touch,
    /// every point within a cell of a site hits its nearest one (Voronoi).
    pub fn hit(&self, source: &Source, at: P2, px_per_mm: f64, pointer: PointerKind) -> Option<Pivot> {
        let cell_px = self.cell_mm * px_per_mm;
        let voronoi = pointer == PointerKind::Touch && cell_px < 44.0;
        let r_mm = if voronoi { self.cell_mm } else { pointer.hit_radius_px(cell_px) / px_per_mm.max(1e-9) };
        self.nearest(at, r_mm, |p| self.editable(source, p)).map(|(i, _)| self.sites[i].pivot)
    }

    /// The maskable cell whose centre is nearest, within ¾ of a cell.
    pub fn cell_at(&self, source: &Source, at: P2) -> Option<Cell> {
        let r = 0.75 * self.cell_mm;
        self.near(&self.cell_buckets, at, r)
            .map(|i| (i, self.cells[i].at.dist(at)))
            .filter(|(i, d)| *d <= r && source.check_cell(self.cells[*i].cell).is_ok())
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| self.cells[i].cell)
    }

    /// Every site of a Pivot (two for a seam Pivot of a wrap).
    pub fn of(&self, p: Pivot) -> impl Iterator<Item = &Site> + '_ {
        self.by_pivot.get(&p).into_iter().flatten().map(|i| &self.sites[*i])
    }

    /// The first position of a Pivot.
    pub fn pos(&self, p: Pivot) -> Option<P2> {
        self.of(p).next().map(|s| s.at)
    }

    /// The centre of a cell.
    pub fn cell_pos(&self, c: Cell) -> Option<P2> {
        self.cells.iter().find(|x| x.cell == c).map(|x| x.at)
    }

    /// The Break glyph at a site: a bar `0.45·cell` either side.
    pub fn glyph(&self, s: &Site, b: Break) -> Option<(P2, P2)> {
        let d = match b {
            Break::None => return None,
            Break::Horizontal => s.h_dir,
            Break::Vertical => perp(s.h_dir),
        };
        let h = 0.45 * self.cell_mm;
        Some((P2::new(s.at.x - d.x * h, s.at.y - d.y * h), P2::new(s.at.x + d.x * h, s.at.y + d.y * h)))
    }

    /// The first editable Pivot (top-most, then left-most site).
    pub fn first(&self, source: &Source) -> Option<Pivot> {
        self.sites
            .iter()
            .filter(|s| self.editable(source, s.pivot))
            .min_by(|a, b| a.at.y.total_cmp(&b.at.y).then(a.at.x.total_cmp(&b.at.x)))
            .map(|s| s.pivot)
    }

    /// The keyboard step from cursor `c`. On square-family Sources
    /// (Polar, tilted, wrapped) the Grid's rule in doubled coordinates —
    /// Left/Right `x ∓ 2`, Up/Down `y ∓ 1` towards the goal column — with the
    /// wraps (sectors round a Polar Source; glued borders); on triangular and
    /// honeycomb lattices the nearest editable site within ±60° of the
    /// arrow, straight ahead preferred. `None` at the edge.
    pub fn step(&self, source: &Source, c: PivotCursor, dir: Dir) -> Option<PivotCursor> {
        let set = |pivot: Pivot| PivotCursor { pivot, goal_x: pivot.x };
        let keep = |pivot: Pivot| PivotCursor { pivot, goal_x: c.goal_x };
        let user = |p: Pivot| self.editable(source, p);
        match dir {
            Dir::PageUp | Dir::PageDown => {
                let d = if dir == Dir::PageUp { Dir::Up } else { Dir::Down };
                let mut cur = c;
                for _ in 0..5 {
                    match self.step(source, cur, d) {
                        Some(n) => cur = n,
                        None => break,
                    }
                }
                return (cur.pivot != c.pivot).then_some(cur);
            }
            Dir::First => return self.first(source).filter(|p| *p != c.pivot).map(set),
            Dir::Home | Dir::End => {
                let start = self.pos(c.pivot)?;
                let band = 0.5 * self.cell_mm;
                let pick = self.sites.iter().filter(|s| user(s.pivot) && (s.at.y - start.y).abs() <= band).min_by(
                    |a, b| {
                        let k = if dir == Dir::Home { 1.0 } else { -1.0 };
                        (k * a.at.x).total_cmp(&(k * b.at.x))
                    },
                )?;
                return (pick.pivot != c.pivot).then_some(set(pick.pivot));
            }
            _ => {}
        }
        let p = c.pivot;
        if self.family == Family::Square {
            let wx = |x: i32| self.wrap.0.map_or(x, |w| x.rem_euclid(w));
            let wy = |y: i32| self.wrap.1.map_or(y, |h| y.rem_euclid(h));
            return match dir {
                Dir::Left | Dir::Right => {
                    let step = if dir == Dir::Left { -2 } else { 2 };
                    // Skip Pivots that are not editable (masked on both sides).
                    (1..=self.span.0 / 2 + 1)
                        .map(|k| Pivot::new(wx(p.x + k * step), p.y))
                        .take_while(|q| *q != p)
                        .find(|q| user(*q))
                        .map(set)
                }
                _ => {
                    let y = wy(if dir == Dir::Up { p.y - 1 } else { p.y + 1 });
                    let near = [Pivot::new(wx(p.x - 1), y), Pivot::new(wx(p.x + 1), y)]
                        .into_iter()
                        .filter(|q| user(*q))
                        .min_by_key(|q| ((q.x - c.goal_x).abs(), -q.x));
                    near.or_else(|| {
                        // The nearest editable Pivot of that row.
                        self.sites
                            .iter()
                            .filter(|s| s.pivot.y == y && user(s.pivot))
                            .min_by_key(|s| ((s.pivot.x - c.goal_x).abs(), -s.pivot.x))
                            .map(|s| s.pivot)
                    })
                    .map(keep)
                }
            };
        }
        let start = self.pos(p)?;
        let (dx, dy) = match dir {
            Dir::Left => (-1.0, 0.0),
            Dir::Right => (1.0, 0.0),
            Dir::Up => (0.0, -1.0),
            _ => (0.0, 1.0),
        };
        self.sites
            .iter()
            .filter(|s| s.pivot != p && user(s.pivot))
            .filter_map(|s| {
                let (vx, vy) = (s.at.x - start.x, s.at.y - start.y);
                let d = vx.hypot(vy);
                let cos = (vx * dx + vy * dy) / d.max(1e-12);
                // Within ±60° of the arrow; prefer near and straight ahead.
                (d > 1e-9 && cos >= 0.49).then_some((s.pivot, d * (1.0 + 2.0 * (1.0 - cos))))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(q, _)| set(q))
    }

    /// The drawing's extent of the sites (list mm).
    pub fn rect(&self) -> Option<RectMm> {
        let mut it = self.sites.iter().map(|s| s.at).chain(self.cells.iter().map(|c| c.at));
        let first = it.next()?;
        Some(it.fold(RectMm::from_points(first, first), |r, p| RectMm {
            x0: r.x0.min(p.x),
            y0: r.y0.min(p.y),
            x1: r.x1.max(p.x),
            y1: r.y1.max(p.y),
        }))
    }
}

fn polar(
    p: &PolarSource,
    source: &Source,
    at: &dyn Fn(f64, f64) -> P2,
    sites: &mut Vec<Site>,
    cells: &mut Vec<CellSite>,
) {
    let pt = |x: f64, y: f64| {
        let q = p.point(x, y);
        at(q[0], q[1])
    };
    for q in source.user_pivots() {
        let t = p.angle(f64::from(q.x));
        // Tangential (Horizontal) Breaks run along the ring.
        let h_dir = unit(P2::new(-t.sin(), -t.cos()));
        sites.push(Site { pivot: q, at: pt(f64::from(q.x), f64::from(q.y)), h_dir });
    }
    for r in 0..p.cell_rings() {
        for s in 0..p.sectors {
            let cell = Cell::new(s, r);
            if p.can_mask(cell) {
                cells.push(CellSite { cell, at: pt(f64::from(2 * s + 1), f64::from(2 * r + 1)) });
            }
        }
    }
}

/// The sites of a Border: one per strip Pivot that edits the Unit
/// or a Corner unit ([`super::borders::strip_map`]), at the Crossing of its
/// Scaffold edge when the Knot is at hand (the midpoint of the edge's two
/// vertices, exactly as knotwork-geom embeds it) and on the strip mapped along
/// the path otherwise; a Horizontal Break's glyph runs along the path.
fn border(design: &Design, cell_mm: f64, offset: P2, knot: Option<&Knot>) -> Option<Sites> {
    let b = design.as_border()?;
    let layout = b.layout(design).ok()?;
    let map = super::borders::strip_map(design).ok()?;
    let k = cell_mm / 2.0;
    let mut exact: BTreeMap<Pivot, P2> = BTreeMap::new();
    if let Some(knot) = knot {
        let sc = knot.scaffold();
        for e in sc.edges() {
            if let Origin::Pivot(q) = sc.edge_origin(e)
                && map.contains_key(&q)
            {
                let (a, z) = sc.edge_endpoints(e);
                let (pa, pz) = (sc.vertex_pos(a), sc.vertex_pos(z));
                exact.insert(q, P2::new((pa[0] + pz[0]) / 2.0 * k + offset.x, (pa[1] + pz[1]) / 2.0 * k + offset.y));
            }
        }
    }
    let on_path = |x: f64, y: f64| {
        let q = layout.point(x, y);
        P2::new(q[0] * cell_mm + offset.x, q[1] * cell_mm + offset.y)
    };
    let sites = map
        .keys()
        .map(|p| {
            let (x, y) = (f64::from(p.x) / 2.0, f64::from(p.y) / 2.0);
            let (a, z) = (on_path(x - 0.25, y), on_path(x + 0.25, y));
            let at = exact.get(p).copied().unwrap_or_else(|| on_path(x, y));
            Site { pivot: *p, at, h_dir: unit(P2::new(z.x - a.x, z.y - a.y)) }
        })
        .collect();
    let w = 2 * layout.strip_cols as i32;
    let mut out = Sites {
        sites,
        cells: Vec::new(),
        cell_mm,
        family: Family::Square,
        wrap: (layout.closed.then_some(w), None),
        span: (w, 2 * layout.width as i32),
        strip: Some(map),
        ..Sites::default()
    };
    out.index();
    Some(out)
}

// ───────────────────────────── the site reducer ─────────────────────────────

/// The Break, Mask and Select tools on a Polar or lattice Source: tap cycles
/// (Shift reverses), right-click clears, a drag paints the first site's new
/// value onto every site it passes (paint-or-erase decided by the first), the Mask
/// tool paints cells, the Select tool draws a marquee.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum SiteTool {
    /// Nothing under the pointer.
    #[default]
    Idle,
    /// Over a site.
    Hover {
        /// Its Pivot.
        pivot: Pivot,
    },
    /// Pressed on a site: a tap candidate.
    Pressed {
        /// Its Pivot.
        pivot: Pivot,
        /// Where (px).
        down_px: P2,
        /// When.
        t0: f64,
        /// Pointer kind.
        pointer: PointerKind,
    },
    /// Painting sites.
    Painting {
        /// Value painted.
        value: Break,
        /// Sites so far.
        painted: Vec<Pivot>,
        /// Pointer kind.
        pointer: PointerKind,
    },
    /// Painting cells.
    Masking {
        /// Masked or not.
        value: bool,
        /// Cells so far.
        cells: Vec<Cell>,
    },
    /// Rubber band.
    Marquee {
        /// From (mm).
        from_mm: P2,
        /// Shift.
        add: bool,
        /// Alt.
        subtract: bool,
    },
    /// Dragging the view.
    Panning {
        /// Last px.
        last_px: P2,
    },
}

/// What the site reducer reads.
pub struct SiteCtx<'a> {
    /// Tool.
    pub tool: Tool,
    /// The Design (a Border's Breaks are read through its sites).
    pub design: &'a Design,
    /// Its sites.
    pub sites: &'a Sites,
    /// px per mm.
    pub px_per_mm: f64,
    /// Space held (temporary Pan).
    pub space_held: bool,
    /// The kind of the hovering pointer.
    pub hover_kind: PointerKind,
}

fn masked(source: &Source, c: Cell) -> bool {
    super::ops::source_masks_of(source).is_some_and(|m| m.contains(&c))
}

/// `(state, input) → (state, effects)`, the [`super::grid_tool::reduce`] of sites.
pub fn reduce(state: &SiteTool, input: &Input, ctx: &SiteCtx) -> (SiteTool, Vec<Effect>) {
    use SiteTool as S;
    let source = &ctx.design.source;
    let hit = |mm: P2, k: PointerKind| ctx.sites.hit(source, mm, ctx.px_per_mm, k);
    let clear =
        || vec![Effect::Ghost(Vec::new()), Effect::MarqueeRect(None), Effect::SetHover(None), Effect::HoverCell(None)];
    match (state, input) {
        (_, Input::Cancel) | (_, Input::Leave) => {
            let mut fx = clear();
            if matches!(state, S::Painting { .. } | S::Masking { .. }) {
                fx.push(Effect::Dragging(false));
            }
            (S::Idle, fx)
        }
        (S::Panning { last_px }, Input::Move { px, .. }) => {
            (S::Panning { last_px: *px }, vec![Effect::Pan { dx: px.x - last_px.x, dy: px.y - last_px.y }])
        }
        (S::Panning { .. }, Input::Up { .. }) => (S::Idle, Vec::new()),
        (S::Panning { .. }, _) => (state.clone(), Vec::new()),
        (_, Input::Down { px, button, .. }) if *button == Button::Middle || ctx.tool == Tool::Pan || ctx.space_held => {
            (S::Panning { last_px: *px }, vec![Effect::SetHover(None)])
        }
        (S::Idle | S::Hover { .. }, Input::Move { mm, .. }) => match ctx.tool {
            Tool::Break | Tool::Select => {
                let p = hit(*mm, ctx.hover_kind);
                (p.map_or(S::Idle, |pivot| S::Hover { pivot }), vec![Effect::SetHover(p)])
            }
            _ => (S::Idle, vec![Effect::HoverCell(ctx.sites.cell_at(source, *mm))]),
        },
        // Select: marquee.
        (S::Idle | S::Hover { .. }, Input::Down { mm, button: Button::Primary, mods, .. })
            if ctx.tool == Tool::Select =>
        {
            let st = S::Marquee { from_mm: *mm, add: mods.shift, subtract: mods.alt };
            (st, vec![Effect::MarqueeRect(Some(RectMm::from_points(*mm, *mm)))])
        }
        (S::Marquee { from_mm, .. }, Input::Move { mm, .. }) => {
            (state.clone(), vec![Effect::MarqueeRect(Some(RectMm::from_points(*from_mm, *mm)))])
        }
        (S::Marquee { from_mm, add, subtract }, Input::Up { mm, .. }) => (
            S::Idle,
            vec![
                Effect::MarqueeRect(None),
                Effect::SelectRect { rect: RectMm::from_points(*from_mm, *mm), add: *add, subtract: *subtract },
            ],
        ),
        // Mask (Flood is Grid-only and falls back to painting).
        (S::Idle | S::Hover { .. }, Input::Down { mm, button: Button::Primary, .. })
            if matches!(ctx.tool, Tool::MaskPaint | Tool::MaskFlood) =>
        {
            let Some(cell) = ctx.sites.cell_at(source, *mm) else { return (S::Idle, Vec::new()) };
            let value = !masked(source, cell);
            (S::Masking { value, cells: vec![cell] }, vec![Effect::Dragging(true), Effect::HoverCell(Some(cell))])
        }
        (S::Masking { value, cells }, Input::Move { mm, .. }) => {
            let mut cells = cells.clone();
            let c = ctx.sites.cell_at(source, *mm);
            if let Some(c) = c
                && !cells.contains(&c)
            {
                cells.push(c);
            }
            (S::Masking { value: *value, cells }, vec![Effect::HoverCell(c)])
        }
        (S::Masking { value, cells }, Input::Up { .. }) => (
            S::Idle,
            vec![Effect::Dragging(false), Effect::Commit(Gesture::Masks { cells: cells.clone(), value: *value })],
        ),
        // Break.
        (S::Idle | S::Hover { .. }, Input::Down { mm, button, mods, pointer, t_ms, px }) if ctx.tool == Tool::Break => {
            let Some(p) = hit(*mm, *pointer) else { return (S::Idle, vec![Effect::SetHover(None)]) };
            if *button == Button::Secondary || mods.alt {
                return (S::Hover { pivot: p }, vec![Effect::Commit(Gesture::Clear { pivot: p })]);
            }
            (S::Pressed { pivot: p, down_px: *px, t0: *t_ms, pointer: *pointer }, vec![Effect::SetHover(Some(p))])
        }
        (S::Pressed { pivot, down_px, t0, pointer }, Input::Up { px, mods, t_ms, .. }) => {
            let tap = t_ms - t0 <= 700.0 && px.dist(*down_px) <= pointer.threshold_px();
            let fx =
                if tap { vec![Effect::Commit(Gesture::Cycle { pivot: *pivot, reverse: mods.shift })] } else { vec![] };
            (S::Hover { pivot: *pivot }, fx)
        }
        (S::Pressed { pivot, down_px, pointer, .. }, Input::Move { px, mm, mods }) => {
            if px.dist(*down_px) <= pointer.threshold_px() {
                return (state.clone(), Vec::new());
            }
            let value = super::grid_tool::cycle(ctx.sites.break_at(ctx.design, *pivot), mods.shift);
            let mut painted = vec![*pivot];
            if let Some(q) = hit(*mm, *pointer)
                && q != *pivot
            {
                painted.push(q);
            }
            let ghost = painted.iter().map(|p| (*p, value)).collect();
            (S::Painting { value, painted, pointer: *pointer }, vec![Effect::Dragging(true), Effect::Ghost(ghost)])
        }
        (S::Painting { value, painted, pointer }, Input::Move { mm, .. }) => {
            let mut painted = painted.clone();
            if let Some(q) = hit(*mm, *pointer)
                && !painted.contains(&q)
            {
                painted.push(q);
            }
            let ghost = painted.iter().map(|p| (*p, *value)).collect();
            (S::Painting { value: *value, painted, pointer: *pointer }, vec![Effect::Ghost(ghost)])
        }
        (S::Painting { value, painted, .. }, Input::Up { .. }) => (
            S::Idle,
            vec![
                Effect::Ghost(Vec::new()),
                Effect::Dragging(false),
                Effect::Commit(Gesture::Paint { pivots: painted.clone(), value: *value }),
            ],
        ),
        _ => (state.clone(), Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid_tool::Mods;
    use knotwork_core::{Axis, Half, LatticeSource, Origin, Wrap};

    fn designs() -> Vec<(&'static str, Design)> {
        vec![
            ("annulus", Design::polar(PolarSource::annulus(6, Half::int(2)))),
            ("annulus-half", Design::polar(PolarSource::annulus(5, Half(3)))),
            ("disc", Design::polar(PolarSource::disc(6, 3))),
            ("rosette", Design::polar(PolarSource::rosette(6, 3, 3))),
            ("tri", Design::lattice(LatticeSource::triangle(4))),
            ("hex", Design::lattice(LatticeSource::hexagon(2))),
            ("tilted", Design::lattice(LatticeSource::tilted(3, 4))),
            ("torus", Design::lattice(LatticeSource::wrapped(4, 3, Wrap::Torus))),
            ("cylinder", Design::lattice(LatticeSource::wrapped(5, 2, Wrap::Cylinder { axis: Axis::Y }))),
        ]
    }

    /// Every Scaffold edge's embedded midpoint (knotwork-geom) is a site of its Pivot.
    #[test]
    fn sites_match_the_embedding() {
        for (name, d) in designs() {
            let cell = 10.0;
            let knot = d.weave().unwrap();
            let sites = Sites::build(&d, cell, P2::default(), Some(&knot)).unwrap_or_else(|| panic!("{name}"));
            // Without the Knot, Polar sites sit on the arc point: within a fifth of a cell.
            let rough = Sites::build(&d, cell, P2::default(), None).unwrap();
            for (a, b) in sites.sites.iter().zip(&rough.sites) {
                assert!(a.at.dist(b.at) < 0.2 * cell, "{name}: {:?}", a.pivot);
            }
            let knot = match knot.unrolled(&d).unwrap() {
                Some(u) => u.knot,
                None => knot,
            };
            let emb = knotwork_geom::embed(&d, &knot, cell, 0.5).unwrap();
            let sc = knot.scaffold();
            let mut checked = 0;
            for e in sc.edges() {
                let Origin::Pivot(q) = sc.edge_origin(e) else { continue };
                let m = emb.edge_mid[e.0 as usize];
                let m = P2::new(m.x, m.y);
                // A far-side seam copy addresses the seam Pivot.
                let q = match d.as_lattice().and_then(|l| l.wrap()) {
                    Some(w) => {
                        let LatticeExtent::Rect { cols, rows } = d.as_lattice().unwrap().extent else { unreachable!() };
                        let x = if w.wraps_x() && q.x == 2 * cols as i32 { 0 } else { q.x };
                        let y = if w.wraps_y() && q.y == 2 * rows as i32 { 0 } else { q.y };
                        Pivot::new(x, y)
                    }
                    None => q,
                };
                let best = sites.of(q).map(|s| s.at.dist(m)).fold(f64::INFINITY, f64::min);
                assert!(best < 1e-6, "{name}: {q:?} embedded at {m:?}, nearest site {best}");
                checked += 1;
            }
            assert!(checked > 0, "{name}");
            // Every site is editable.
            assert!(sites.sites.iter().all(|s| d.source.is_user_pivot(s.pivot)), "{name}");
        }
    }

    #[test]
    fn hit_radii_follow_the_pointer_and_voronoi_on_small_touch_cells() {
        let d = Design::polar(PolarSource::annulus(8, Half::int(2)));
        let s = Sites::build(&d, 10.0, P2::new(5.0, 5.0), None).unwrap();
        let site = s.sites[0];
        let near = P2::new(site.at.x + 1.0, site.at.y);
        // 4 px/mm: cell 40 px; 1 mm = 4 px is within every radius.
        for k in [PointerKind::Mouse, PointerKind::Pen, PointerKind::Touch] {
            assert_eq!(s.hit(&d.source, near, 4.0, k), Some(site.pivot), "{k:?}");
        }
        // 4 mm off at 4 px/mm = 16 px: outside the mouse's 14 px (0.35·40), inside pen's 20 px.
        let off = P2::new(site.at.x + site.h_dir.y * 4.0, site.at.y - site.h_dir.x * 4.0);
        let m = s.hit(&d.source, off, 4.0, PointerKind::Mouse);
        assert!(m.is_none() || m != Some(site.pivot) || s.sites.iter().any(|o| o.at.dist(off) < site.at.dist(off)));
        assert!(s.hit(&d.source, off, 4.0, PointerKind::Pen).is_some());
        // Voronoi: 40 px cells are under 44 px, so touch hits the nearest site even 4.5 mm away.
        let far = P2::new(site.at.x + 4.5, site.at.y);
        assert!(s.hit(&d.source, far, 4.0, PointerKind::Touch).is_some());
        // Far outside the drawing nothing is hit.
        assert_eq!(s.hit(&d.source, P2::new(-500.0, -500.0), 4.0, PointerKind::Touch), None);
    }

    #[test]
    fn site_reducer_taps_paints_masks_and_clears() {
        let d = Design::lattice(LatticeSource::triangle(4));
        let s = Sites::build(&d, 10.0, P2::default(), None).unwrap();
        let ctx = SiteCtx {
            tool: Tool::Break,
            design: &d,
            sites: &s,
            px_per_mm: 4.0,
            space_held: false,
            hover_kind: PointerKind::Mouse,
        };
        let a = s.sites[0];
        let px = |p: P2| P2::new(p.x * 4.0, p.y * 4.0);
        let down = |p: P2, button| Input::Down {
            px: px(p),
            mm: p,
            button,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let up = |p: P2| Input::Up { px: px(p), mm: p, mods: Mods::default(), t_ms: 50.0 };
        let (st, _) = reduce(&SiteTool::Idle, &down(a.at, Button::Primary), &ctx);
        let (_, fx) = reduce(&st, &up(a.at), &ctx);
        assert!(fx.contains(&Effect::Commit(Gesture::Cycle { pivot: a.pivot, reverse: false })));
        let (_, fx) = reduce(&SiteTool::Idle, &down(a.at, Button::Secondary), &ctx);
        assert!(fx.contains(&Effect::Commit(Gesture::Clear { pivot: a.pivot })));
        // A drag over a second site paints both with the first one's next value.
        let b = *s.sites.iter().find(|x| x.pivot != a.pivot && x.at.dist(a.at) < 12.0).unwrap();
        let (st, _) = reduce(&SiteTool::Idle, &down(a.at, Button::Primary), &ctx);
        let (st, _) = reduce(&st, &Input::Move { px: px(b.at), mm: b.at, mods: Mods::default() }, &ctx);
        let (_, fx) = reduce(&st, &up(b.at), &ctx);
        assert!(
            fx.contains(&Effect::Commit(Gesture::Paint { pivots: vec![a.pivot, b.pivot], value: Break::Horizontal }))
        );
        // Mask tool: a cell.
        let ctx = SiteCtx { tool: Tool::MaskPaint, ..ctx };
        let c = s.cells[0];
        let (st, _) = reduce(&SiteTool::Idle, &down(c.at, Button::Primary), &ctx);
        let (_, fx) = reduce(&st, &up(c.at), &ctx);
        assert!(fx.contains(&Effect::Commit(Gesture::Masks { cells: vec![c.cell], value: true })));
    }

    #[test]
    fn keyboard_steps_reach_every_site() {
        for (name, d) in designs() {
            let s = Sites::build(&d, 10.0, P2::default(), None).unwrap();
            let start = s.first(&d.source).unwrap();
            let mut seen = std::collections::BTreeSet::from([start]);
            let mut todo = vec![PivotCursor { pivot: start, goal_x: start.x }];
            while let Some(c) = todo.pop() {
                for dir in [Dir::Left, Dir::Right, Dir::Up, Dir::Down] {
                    if let Some(n) = s.step(&d.source, c, dir)
                        && seen.insert(n.pivot)
                    {
                        todo.push(n);
                    }
                }
            }
            let all: std::collections::BTreeSet<Pivot> = d.source.user_pivots().into_iter().collect();
            assert_eq!(seen, all, "{name}: every Pivot reachable by arrows");
        }
    }
}
