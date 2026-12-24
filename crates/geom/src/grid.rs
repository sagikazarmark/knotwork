//! Uniform grids for the point queries that would otherwise scan every item:
//! [`CellGrid`] (nearest item, by rings of cells) and [`BoxGrid`] (items by
//! bounding box). Both are deterministic — no hashing; cells are visited in a
//! fixed order and candidates come back in a fixed order — and `no_std`.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kurbo::{Point, Rect};

/// Items — points or segments — on a uniform grid of square cells sized for
/// about one item per cell, for nearest-item queries that visit the cells
/// around a point rather than every item (a Strand's flattened Centreline or
/// its ribbon-edge ends can number hundreds of thousands).
///
/// A [`search`](Self::search) visits the items of the cell containing the
/// point, then of the ring of cells around it, and so on outward, until the
/// nearest item accepted so far is nearer than every unvisited cell (with a
/// ring of margin); the caller's closure decides which items count and what
/// their distance is, so the result — including which of several equidistant
/// items wins — is exactly what a scan of every item would give.
#[derive(Clone, Debug)]
pub struct CellGrid<T> {
    cell: f64,
    /// Cell bounds of everything inserted (inclusive); `lo > hi` when empty.
    lo: (i64, i64),
    hi: (i64, i64),
    cells: BTreeMap<(i64, i64), Vec<T>>,
    /// Segments whose box covers more cells than is worth listing (long
    /// straight runs); always visited.
    long: Vec<T>,
    /// How many cells a segment may be listed in before it goes to `long`
    /// (64; unlimited for [`with_cell`](Self::with_cell)).
    max_cells: i64,
}

impl<T> Default for CellGrid<T> {
    fn default() -> Self {
        CellGrid {
            cell: 1e-6,
            lo: (i64::MAX, i64::MAX),
            hi: (i64::MIN, i64::MIN),
            cells: BTreeMap::new(),
            long: Vec::new(),
            max_cells: 64,
        }
    }
}

impl<T: Copy> CellGrid<T> {
    /// An empty grid sized for `n` items spread over `bounds`.
    pub fn sized(bounds: Option<Rect>, n: usize) -> CellGrid<T> {
        let extent = bounds.map_or(0.0, |r| r.width().max(r.height()));
        let cell = (extent / libm::sqrt(n.max(1) as f64)).max(1e-6);
        CellGrid { cell, ..CellGrid::default() }
    }

    /// An empty grid of cells `cell` wide, every segment listed in each cell
    /// it covers (no `long` list) — for [`within`](Self::within) queries,
    /// whose visiting order then depends on the cell size alone.
    pub fn with_cell(cell: f64) -> CellGrid<T> {
        CellGrid { cell: cell.max(1e-6), max_cells: i64::MAX, ..CellGrid::default() }
    }

    fn cell_of(&self, p: Point) -> (i64, i64) {
        (libm::floor(p.x / self.cell) as i64, libm::floor(p.y / self.cell) as i64)
    }

    fn grow(&mut self, c: (i64, i64)) {
        self.lo = (self.lo.0.min(c.0), self.lo.1.min(c.1));
        self.hi = (self.hi.0.max(c.0), self.hi.1.max(c.1));
    }

    /// Lists `item` at `p`.
    pub fn insert_point(&mut self, p: Point, item: T) {
        let c = self.cell_of(p);
        self.grow(c);
        self.cells.entry(c).or_default().push(item);
    }

    /// Lists `item` in every cell the box of segment `ab` covers.
    pub fn insert_segment(&mut self, a: Point, b: Point, item: T) {
        let (ca, cb) = (self.cell_of(a), self.cell_of(b));
        let (x0, x1, y0, y1) = (ca.0.min(cb.0), ca.0.max(cb.0), ca.1.min(cb.1), ca.1.max(cb.1));
        self.grow((x0, y0));
        self.grow((x1, y1));
        if (x1 - x0 + 1).saturating_mul(y1 - y0 + 1) > self.max_cells {
            self.long.push(item);
            return;
        }
        for x in x0..=x1 {
            for y in y0..=y1 {
                self.cells.entry((x, y)).or_default().push(item);
            }
        }
    }

    /// True when nothing is listed.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.long.is_empty()
    }

    /// Frees up to `n` cells (and the long list) — a large grid takes a while
    /// to drop at once; true when nothing is left.
    pub fn drop_some(&mut self, n: usize) -> bool {
        self.long = Vec::new();
        for _ in 0..n {
            if self.cells.pop_last().is_none() {
                break;
            }
        }
        self.cells.is_empty()
    }

    /// Visits every item listed in a cell that the square of half-side `eps`
    /// about `p` touches — the `long` list first, then the cells in ascending
    /// `x`, then `y`, items in insertion order. A caller that needs each item
    /// once keeps its own seen-set: a segment is listed in each cell it
    /// covers. The caller tests the distance; this is the candidate sweep.
    pub fn within(&self, p: Point, eps: f64, mut visit: impl FnMut(T)) {
        for &item in &self.long {
            visit(item);
        }
        if self.cells.is_empty() {
            return;
        }
        let (x0, y0) = self.cell_of(Point::new(p.x - eps, p.y - eps));
        let (x1, y1) = self.cell_of(Point::new(p.x + eps, p.y + eps));
        for x in x0.max(self.lo.0)..=x1.min(self.hi.0) {
            for y in y0.max(self.lo.1)..=y1.min(self.hi.1) {
                for &item in self.cells.get(&(x, y)).into_iter().flatten() {
                    visit(item);
                }
            }
        }
    }

    /// Visits the items that may be nearest to `p`, nearest cells first:
    /// `visit(item)` returns the distance of an item it accepts (`None` to
    /// pass it over); the search ends once that distance is no more than the
    /// distance to every unvisited cell, or every cell has been visited. A
    /// segment is listed in each cell it covers, so a long one may be visited
    /// more than once.
    pub fn search(&self, p: Point, mut visit: impl FnMut(T) -> Option<f64>) {
        let mut best = f64::INFINITY;
        for &item in &self.long {
            if let Some(d) = visit(item) {
                best = best.min(d);
            }
        }
        if self.cells.is_empty() {
            return;
        }
        let (cx, cy) = self.cell_of(p);
        let (lo, hi) = (self.lo, self.hi);
        let mut at = |c: (i64, i64), best: &mut f64| {
            for &item in self.cells.get(&c).into_iter().flatten() {
                if let Some(d) = visit(item) {
                    *best = best.min(d);
                }
            }
        };
        let mut r: i64 = 0;
        loop {
            let (x0, x1, y0, y1) = (cx - r, cx + r, cy - r, cy + r);
            if r == 0 {
                at((cx, cy), &mut best);
            } else {
                for y in [y0, y1] {
                    if (lo.1..=hi.1).contains(&y) {
                        for x in x0.max(lo.0)..=x1.min(hi.0) {
                            at((x, y), &mut best);
                        }
                    }
                }
                for x in [x0, x1] {
                    if (lo.0..=hi.0).contains(&x) {
                        for y in (y0 + 1).max(lo.1)..=(y1 - 1).min(hi.1) {
                            at((x, y), &mut best);
                        }
                    }
                }
            }
            // Every item in an unvisited cell is more than `r` cells away;
            // one ring of margin covers the rounding in placing items and
            // the point into cells.
            if r >= 1 && best <= (r - 1) as f64 * self.cell {
                break;
            }
            if x0 <= lo.0 && x1 >= hi.0 && y0 <= lo.1 && y1 >= hi.1 {
                break;
            }
            r += 1;
        }
    }
}

/// Items placed by bounding box on a dense uniform grid over their union —
/// about one item per cell — for the point and box queries that would
/// otherwise scan every item (a stencil piece's holes are its windows:
/// thousands; the Regions' representative points as many). Candidates come
/// back in ascending index order.
pub(crate) struct BoxGrid {
    boxes: Vec<Rect>,
    origin: Point,
    cell: f64,
    nx: usize,
    ny: usize,
    /// Per cell, the items whose box covers it, ascending.
    cells: Vec<Vec<u32>>,
    /// Items covering more cells than is worth listing; always candidates.
    long: Vec<u32>,
}

impl BoxGrid {
    /// How many cells an item may be listed in before it goes to `long`.
    const MAX_CELLS: usize = 64;

    /// A grid over `boxes` (normalised; a non-finite box is never a candidate).
    pub(crate) fn new(boxes: Vec<Rect>) -> BoxGrid {
        let boxes: Vec<Rect> = boxes.into_iter().map(|b| b.abs()).collect();
        let finite = boxes.iter().filter(|b| b.is_finite());
        let all = finite.clone().copied().reduce(|u, b| u.union(b));
        let n = finite.count().max(1);
        let (origin, w, h) = all.map_or((Point::ZERO, 0.0, 0.0), |b| (b.origin(), b.width(), b.height()));
        let cell = (w.max(h) / libm::sqrt(n as f64)).max(1e-6);
        let nx = (libm::floor(w / cell) as usize + 1).min(n);
        let ny = (libm::floor(h / cell) as usize + 1).min(n);
        let mut g = BoxGrid { boxes, origin, cell, nx, ny, cells: alloc::vec![Vec::new(); nx * ny], long: Vec::new() };
        for i in 0..g.boxes.len() {
            let b = g.boxes[i];
            if !b.is_finite() {
                continue;
            }
            let (x0, y0) = g.cell_of(Point::new(b.x0, b.y0));
            let (x1, y1) = g.cell_of(Point::new(b.x1, b.y1));
            let id = u32::try_from(i).unwrap_or(u32::MAX);
            if (x1 - x0 + 1) * (y1 - y0 + 1) > Self::MAX_CELLS {
                g.long.push(id);
                continue;
            }
            for y in y0..=y1 {
                for x in x0..=x1 {
                    g.cells[y * g.nx + x].push(id);
                }
            }
        }
        g
    }

    /// The cell of `p`, clamped to the grid.
    fn cell_of(&self, p: Point) -> (usize, usize) {
        let c = |v: f64, n: usize| (libm::floor(v / self.cell).max(0.0) as usize).min(n - 1);
        (c(p.x - self.origin.x, self.nx), c(p.y - self.origin.y, self.ny))
    }

    /// The items whose box contains `p` ([`Rect::contains`]), ascending.
    pub(crate) fn at(&self, p: Point) -> Vec<usize> {
        if !p.is_finite() || self.cells.is_empty() {
            return Vec::new();
        }
        let (x, y) = self.cell_of(p);
        let mut out: Vec<usize> = self.cells[y * self.nx + x]
            .iter()
            .chain(&self.long)
            .map(|&i| i as usize)
            .filter(|&i| self.boxes[i].contains(p))
            .collect();
        out.sort_unstable();
        out
    }

    /// The items whose box overlaps `r` (closed), ascending.
    pub(crate) fn overlapping(&self, r: Rect) -> Vec<usize> {
        if !r.is_finite() || self.cells.is_empty() {
            return Vec::new();
        }
        let (x0, y0) = self.cell_of(Point::new(r.x0, r.y0));
        let (x1, y1) = self.cell_of(Point::new(r.x1, r.y1));
        let touches = |b: &Rect| b.x0 <= r.x1 && r.x0 <= b.x1 && b.y0 <= r.y1 && r.y0 <= b.y1;
        let mut out: Vec<usize> = self.long.iter().map(|&i| i as usize).filter(|&i| touches(&self.boxes[i])).collect();
        for y in y0..=y1 {
            for x in x0..=x1 {
                out.extend(
                    self.cells[y * self.nx + x].iter().map(|&i| i as usize).filter(|&i| touches(&self.boxes[i])),
                );
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poly::{Polygon, contour_bounds, polygon_contains_indexed};
    use kurbo::Vec2;

    fn rng(s: &mut u64) -> f64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s % 10_000) as f64 / 100.0
    }

    #[test]
    fn cell_grid_search_finds_what_a_scan_finds() {
        for seed in 1..12u64 {
            let mut s = seed | 1;
            // Points on a coarse lattice (many ties), plus segments including a
            // long one, and a far-off point so the grid is sparse.
            let pts: Vec<Point> = (0..300)
                .map(|_| Point::new(libm::round(rng(&mut s) / 5.0) * 5.0, libm::round(rng(&mut s) / 5.0) * 5.0))
                .chain([Point::new(900.0, 900.0)])
                .collect();
            let segs: Vec<(Point, Point)> = (0..600)
                .map(|k| {
                    let a = Point::new(rng(&mut s), rng(&mut s));
                    let b =
                        if k % 100 == 0 { a + Vec2::new(90.0, -90.0) } else { a + Vec2::new(rng(&mut s) * 0.05, 0.3) };
                    (a, b)
                })
                .collect();
            let bounds =
                pts.iter().fold(None::<Rect>, |b, p| Some(b.map_or(Rect::from_points(*p, *p), |b| b.union_pt(*p))));
            let mut points = CellGrid::sized(bounds, pts.len());
            for (i, p) in pts.iter().enumerate() {
                points.insert_point(*p, i as u32);
            }
            let sb = segs.iter().fold(None::<Rect>, |b, (p, q)| {
                Some(b.map_or(Rect::from_points(*p, *q), |b| b.union(Rect::from_points(*p, *q))))
            });
            let mut lines = CellGrid::sized(sb, segs.len());
            for (i, (a, b)) in segs.iter().enumerate() {
                lines.insert_segment(*a, *b, i as u32);
            }
            assert!(!lines.long.is_empty());
            let dist_seg = |p: Point, (a, b): (Point, Point)| {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.hypot2()).clamp(0.0, 1.0);
                (a + ab * t - p).hypot()
            };
            for probe in pts.iter().copied().chain((0..100).map(|_| Point::new(rng(&mut s), rng(&mut s)))) {
                // Nearest other point, more than 1 µm away, lowest index among equals.
                let want = (0..pts.len())
                    .map(|i| ((pts[i] - probe).hypot2(), i))
                    .filter(|(d2, _)| *d2 > 1e-12)
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let mut got: Option<(f64, usize)> = None;
                points.search(probe, |i| {
                    let d2 = (pts[i as usize] - probe).hypot2();
                    if d2 <= 1e-12 {
                        return None;
                    }
                    let k = (d2, i as usize);
                    if got.is_none_or(|g| k.0.total_cmp(&g.0).then(k.1.cmp(&g.1)).is_lt()) {
                        got = Some(k);
                    }
                    Some(libm::sqrt(d2))
                });
                assert_eq!(got, want, "seed {seed} probe {probe:?}");
                // Nearest segment, first among equals.
                let want = (0..segs.len())
                    .map(|i| (dist_seg(probe, segs[i]), i))
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let mut got: Option<(f64, usize)> = None;
                lines.search(probe, |i| {
                    let k = (dist_seg(probe, segs[i as usize]), i as usize);
                    if got.is_none_or(|g| k.0.total_cmp(&g.0).then(k.1.cmp(&g.1)).is_lt()) {
                        got = Some(k);
                    }
                    Some(k.0)
                });
                assert_eq!(got, want, "seed {seed} probe {probe:?}");
            }
        }
        let empty: CellGrid<u32> = CellGrid::default();
        let mut n = 0;
        empty.search(Point::ZERO, |_| {
            n += 1;
            None
        });
        assert_eq!(n, 0);
        let mut g: CellGrid<u8> = CellGrid::sized(Some(Rect::new(0.0, 0.0, 10.0, 10.0)), 100);
        for i in 0..100u8 {
            g.insert_point(Point::new(f64::from(i % 10), f64::from(i / 10)), i);
        }
        assert!(!g.is_empty());
        while !g.drop_some(7) {}
        assert!(g.is_empty());
    }

    #[test]
    fn within_visits_the_cells_about_the_point_in_key_order() {
        // The order lift relies on: cells ascending in x then y, items in
        // insertion order, every cell a segment covers (no long list).
        let mut s = 3u64;
        let segs: Vec<(Point, Point)> = (0..200)
            .map(|k| {
                let a = Point::new(rng(&mut s) * 0.3, rng(&mut s) * 0.3);
                let b = if k % 50 == 0 { a + Vec2::new(25.0, 7.0) } else { a + Vec2::new(rng(&mut s) * 0.03, 1.1) };
                (a, b)
            })
            .collect();
        let cell = 2.0;
        let mut g: CellGrid<u32> = CellGrid::with_cell(cell);
        let mut reference: BTreeMap<(i64, i64), Vec<u32>> = BTreeMap::new();
        let key = |v: f64| libm::floor(v / cell) as i64;
        for (i, (a, b)) in segs.iter().enumerate() {
            g.insert_segment(*a, *b, i as u32);
            for x in key(a.x.min(b.x))..=key(a.x.max(b.x)) {
                for y in key(a.y.min(b.y))..=key(a.y.max(b.y)) {
                    reference.entry((x, y)).or_default().push(i as u32);
                }
            }
        }
        assert!(g.long.is_empty(), "with_cell lists every segment in its cells");
        for _ in 0..100 {
            let (p, eps) = (Point::new(rng(&mut s) * 0.3, rng(&mut s) * 0.3), 0.05 + rng(&mut s) * 0.02);
            let mut want = Vec::new();
            for x in key(p.x - eps)..=key(p.x + eps) {
                for y in key(p.y - eps)..=key(p.y + eps) {
                    want.extend(reference.get(&(x, y)).into_iter().flatten().copied());
                }
            }
            let mut got = Vec::new();
            g.within(p, eps, |i| got.push(i));
            assert_eq!(got, want, "{p:?} ± {eps}");
        }
    }

    #[test]
    fn box_grid_matches_a_scan_of_every_box() {
        let mut s = 7u64;
        // Small boxes, points, a few large ones (listed as `long`), a
        // non-finite one, and an inverted one.
        let mut boxes: Vec<Rect> = (0..400)
            .map(|k| {
                let (x, y) = (rng(&mut s), rng(&mut s));
                let w = match k % 10 {
                    0 => 0.0,
                    1 => 100.0,
                    _ => rng(&mut s) * 0.05,
                };
                Rect::new(x, y, x + w, y + w * 0.7)
            })
            .collect();
        boxes.push(Rect::new(f64::NAN, 0.0, 1.0, 1.0));
        boxes.push(Rect::new(30.0, 30.0, 20.0, 25.0));
        let grid = BoxGrid::new(boxes.clone());
        assert!(!grid.long.is_empty());
        let norm: Vec<Rect> = boxes.iter().map(|b| b.abs()).collect();
        let mut probes: Vec<Point> = (0..300).map(|_| Point::new(rng(&mut s), rng(&mut s))).collect();
        probes.extend(norm.iter().filter(|b| b.is_finite()).step_by(3).map(|b| b.origin()));
        probes.push(Point::new(-10.0, -10.0));
        probes.push(Point::new(200.0, 50.0));
        for p in &probes {
            let want: Vec<usize> = (0..norm.len()).filter(|&i| norm[i].is_finite() && norm[i].contains(*p)).collect();
            assert_eq!(grid.at(*p), want, "{p:?}");
        }
        for w in probes.windows(2) {
            let r = Rect::from_points(w[0], w[1]);
            let want: Vec<usize> = (0..norm.len())
                .filter(|&i| {
                    let b = norm[i];
                    b.is_finite() && b.x0 <= r.x1 && r.x0 <= b.x1 && b.y0 <= r.y1 && r.y0 <= b.y1
                })
                .collect();
            assert_eq!(grid.overlapping(r), want, "{r:?}");
        }
        assert!(BoxGrid::new(Vec::new()).at(Point::ZERO).is_empty());
        assert!(BoxGrid::new(Vec::new()).overlapping(Rect::new(0.0, 0.0, 1.0, 1.0)).is_empty());
        // A polygon with many holes contains the same points through the grid.
        let outer = Polygon::from_rect(Rect::new(0.0, 0.0, 100.0, 100.0)).outer;
        let holes: Vec<Vec<Point>> = (0..19)
            .flat_map(|i| (0..19).map(move |j| (i, j)))
            .map(|(i, j)| {
                let (x, y) = (f64::from(i) * 5.0 + 1.0, f64::from(j) * 5.0 + 1.0);
                let mut h = Polygon::from_rect(Rect::new(x, y, x + 3.0, y + 3.0)).outer;
                h.reverse();
                h
            })
            .collect();
        let g = Polygon { outer, holes };
        let hg = BoxGrid::new(g.holes.iter().map(|h| contour_bounds(h).unwrap()).collect());
        for p in &probes {
            assert_eq!(polygon_contains_indexed(&g, &hg, *p), g.contains(*p), "{p:?}");
        }
    }
}
