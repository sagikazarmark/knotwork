//! Path helpers: formatting, chaining, end extension, kerb ends and circles.
//! Render owns no geometry; these re-sequence Scene paths (including
//! recovering the exact ribbon edges from the body outlines they bound), add
//! straight tangent extensions and trim kerb strokes at gap cuts.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{
    BezPath, CubicBez, Line, ParamCurve, ParamCurveArclen, ParamCurveExtrema, ParamCurveNearest, PathEl, PathSeg,
    Point, QuadBez, Rect, Shape, Vec2,
};
use knotwork_geom::{CellGrid, write_path_data};

/// Absolute path data at 3 decimals, translated by `offset` — the one formatter
/// shared with the geometry checksum.
pub(crate) fn fmt_d(path: &BezPath, offset: Vec2) -> String {
    let mut s = String::with_capacity(path.elements().len() * 20);
    write_path_data(&mut s, path, offset, 3);
    s
}

/// Adds the segments of `els` — a slice of a path, after the sub-path state
/// `(start, last)` the elements before it left — to the bounds `acc`, exactly
/// as `BezPath::bounding_box` adds them for the whole path, so a long path's
/// bounds can be computed a slice at a time. Returns the new state.
pub(crate) fn bbox_slice(els: &[PathEl], state: (Point, Point), acc: &mut Option<Rect>) -> (Point, Point) {
    let (mut start, mut last) = state;
    for &el in els {
        let seg = match el {
            PathEl::MoveTo(p) => {
                (start, last) = (p, p);
                continue;
            }
            PathEl::LineTo(p) => PathSeg::Line(Line::new(last, p)),
            PathEl::QuadTo(a, p) => PathSeg::Quad(QuadBez::new(last, a, p)),
            PathEl::CurveTo(a, b, p) => PathSeg::Cubic(CubicBez::new(last, a, b, p)),
            PathEl::ClosePath if last != start => PathSeg::Line(Line::new(last, start)),
            PathEl::ClosePath => continue,
        };
        last = seg.end();
        let bb = ParamCurveExtrema::bounding_box(&seg);
        *acc = Some(acc.map_or(bb, |u| u.union(bb)));
    }
    (start, last)
}

/// Bounds of a path in list coordinates, inflated by `pad`.
pub(crate) fn bbox(path: &BezPath, offset: Vec2, pad: f64) -> Rect {
    if path.elements().is_empty() {
        return Rect::ZERO;
    }
    let r = path.bounding_box() + offset;
    r.inflate(pad, pad)
}

pub(crate) type Key = (i64, i64);

pub(crate) fn key(p: Point) -> Key {
    (libm::round(p.x * 1e4) as i64, libm::round(p.y * 1e4) as i64)
}

fn end_point(el: &PathEl) -> Option<Point> {
    match *el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(p),
        PathEl::ClosePath => None,
    }
}

/// Concatenates paths into one, joining sub-paths whose ends meet (so a stroke
/// runs continuously through them) and closing chains that return to their
/// start. Order follows first appearance; fully deterministic.
#[cfg(test)]
pub(crate) fn chain<'a>(paths: impl IntoIterator<Item = &'a BezPath>) -> BezPath {
    let mut job = ChainJob::default();
    for p in paths {
        job.feed(p);
    }
    job.merge(usize::MAX);
    job.path()
}

/// Concatenates paths into one, joining sub-paths whose ends meet (so a stroke
/// runs continuously through them) and closing chains that return to their
/// start; order follows first appearance, fully deterministic. In steps:
/// [`feed`](Self::feed) every path, then [`merge`](Self::merge) until it
/// reports completion, then take the [`path`](Self::path) (or its
/// [`runs`](Self::runs)).
#[derive(Default)]
pub(crate) struct ChainJob {
    /// The sub-paths fed so far (each starting with a MoveTo).
    subs: Vec<Vec<PathEl>>,
    /// The next sub-path to merge.
    next: usize,
    chains: Vec<Option<Vec<PathEl>>>,
    by_start: BTreeMap<Key, usize>,
    by_end: BTreeMap<Key, usize>,
}

impl ChainJob {
    /// Splits a path into sub-paths; elements before its first MoveTo continue
    /// the previous path's last sub-path.
    pub(crate) fn feed(&mut self, p: &BezPath) {
        for el in p.elements() {
            match el {
                PathEl::MoveTo(_) => self.subs.push(alloc::vec![*el]),
                _ => {
                    if let Some(last) = self.subs.last_mut() {
                        last.push(*el);
                    }
                }
            }
        }
    }

    /// Merges up to `n` more sub-paths (all fed); true when all are merged.
    pub(crate) fn merge(&mut self, n: usize) -> bool {
        let first_pt = |c: &[PathEl]| end_point(&c[0]).unwrap_or_default();
        let last_pt = |c: &[PathEl]| c.iter().rev().find_map(end_point).unwrap_or_default();
        let end = self.subs.len().min(self.next.saturating_add(n.max(1)));
        let (chains, by_start, by_end) = (&mut self.chains, &mut self.by_start, &mut self.by_end);
        for sub in self.subs[self.next..end].iter_mut().map(core::mem::take) {
            if sub.len() < 2 {
                continue;
            }
            if matches!(sub.last(), Some(PathEl::ClosePath)) {
                chains.push(Some(sub));
                continue;
            }
            let (ks, ke) = (key(first_pt(&sub)), key(last_pt(&sub)));
            let before = by_end.get(&ks).copied();
            let after = by_start.get(&ke).copied().filter(|a| Some(*a) != before);
            match (before, after) {
                (Some(b), Some(a)) => {
                    // b + sub + a
                    let mut cb = chains[b].take().unwrap_or_default();
                    let ca = chains[a].take().unwrap_or_default();
                    by_end.remove(&ks);
                    by_start.remove(&ke);
                    let a_end = key(last_pt(&ca));
                    cb.extend(sub.into_iter().skip(1));
                    cb.extend(ca.into_iter().skip(1));
                    by_end.insert(a_end, b);
                    chains[b] = Some(cb);
                }
                (Some(b), None) => {
                    let mut cb = chains[b].take().unwrap_or_default();
                    by_end.remove(&ks);
                    cb.extend(sub.into_iter().skip(1));
                    by_end.insert(ke, b);
                    chains[b] = Some(cb);
                }
                (None, Some(a)) => {
                    let ca = chains[a].take().unwrap_or_default();
                    by_start.remove(&ke);
                    let mut c = sub;
                    c.extend(ca.into_iter().skip(1));
                    by_start.insert(ks, a);
                    chains[a] = Some(c);
                }
                (None, None) => {
                    by_start.insert(ks, chains.len());
                    by_end.insert(ke, chains.len());
                    chains.push(Some(sub));
                }
            }
        }
        self.next = end;
        self.next >= self.subs.len()
    }

    /// The chains, each closed when it returns to its start.
    pub(crate) fn runs(self) -> impl Iterator<Item = Vec<PathEl>> {
        let first_pt = |c: &[PathEl]| end_point(&c[0]).unwrap_or_default();
        let last_pt = |c: &[PathEl]| c.iter().rev().find_map(end_point).unwrap_or_default();
        self.chains.into_iter().flatten().map(move |mut c| {
            let closed = matches!(c.last(), Some(PathEl::ClosePath));
            if !closed && c.len() > 2 && key(first_pt(&c)) == key(last_pt(&c)) {
                c.push(PathEl::ClosePath);
            }
            c
        })
    }

    /// The chained path (the first chain's storage is reused).
    pub(crate) fn path(self) -> BezPath {
        let mut runs = self.runs();
        let Some(mut out) = runs.next() else { return BezPath::new() };
        for c in runs {
            out.extend(c);
        }
        BezPath::from_vec(out)
    }
}

fn start_dir(seg: PathSeg) -> Vec2 {
    let (p0, rest) = match seg {
        PathSeg::Line(l) => (l.p0, [Some(l.p1), None, None]),
        PathSeg::Quad(q) => (q.p0, [Some(q.p1), Some(q.p2), None]),
        PathSeg::Cubic(c) => (c.p0, [Some(c.p1), Some(c.p2), Some(c.p3)]),
    };
    rest.into_iter().flatten().map(|p| p - p0).find(|v| v.hypot2() > 1e-18).unwrap_or(Vec2::ZERO)
}

fn end_dir(seg: PathSeg) -> Vec2 {
    start_dir(seg.reverse()) * -1.0
}

/// Arc length of a path (accuracy 1 µm).
pub(crate) fn arclen(path: &BezPath) -> f64 {
    path.segments().map(|s| s.arclen(1e-3)).sum()
}

/// A safe lower bound of [`arclen`] (no chord is longer than its arc; the
/// margin absorbs the arc-length estimate's error), cheap enough to decide
/// whether the arc length is needed at all.
pub(crate) fn arclen_lower_bound(path: &BezPath) -> f64 {
    let chords: f64 = path.segments().map(|s| (s.end() - s.start()).hypot()).sum();
    0.95 * chords - 0.01
}

/// The path extended along its end tangents by `e0` before its start and `e1`
/// after its end, each clamped to a quarter of the arc length. A
/// straight end segment is lengthened in place; a curved end gets a short line.
pub(crate) fn extend_ends(path: &BezPath, e0: f64, e1: f64) -> BezPath {
    // Most Grid over redraws are one straight segment. Avoid allocating and
    // walking a segment vector (twice per Crossing) for that common case.
    if let [PathEl::MoveTo(a), PathEl::LineTo(b)] = path.elements() {
        if e0 <= 0.0 && e1 <= 0.0 {
            return path.clone();
        }
        let dir = *b - *a;
        let length = dir.hypot();
        let (e0, e1) = if e0 >= 0.0 && e1 >= 0.0 && e0.max(e1) <= 0.25 * (0.95 * length - 0.01) {
            (e0, e1)
        } else {
            (e0.clamp(0.0, 0.25 * length), e1.clamp(0.0, 0.25 * length))
        };
        let unit = if dir.hypot2() > 0.0 { dir.normalize() } else { Vec2::ZERO };
        let mut out = BezPath::with_capacity(2);
        out.move_to(*a - unit * e0);
        out.line_to(*b + unit * e1);
        return out;
    }
    extend_ends_general(path, e0, e1)
}

fn extend_ends_general(path: &BezPath, e0: f64, e1: f64) -> BezPath {
    let segs: Vec<PathSeg> = path.segments().collect();
    let closed = path.elements().iter().any(|e| matches!(e, PathEl::ClosePath));
    if (e0 <= 0.0 && e1 <= 0.0) || segs.is_empty() || closed {
        return path.clone();
    }
    // Clamping changes nothing when both lie within a quarter of a lower bound.
    let (e0, e1) = if e0 >= 0.0 && e1 >= 0.0 && e0.max(e1) <= 0.25 * arclen_lower_bound(path) {
        (e0, e1)
    } else {
        let quarter = 0.25 * arclen(path);
        (e0.clamp(0.0, quarter), e1.clamp(0.0, quarter))
    };
    extend_segments(&segs, e0, e1)
}

/// Kerb and body redraws share segment extraction and length bounds. The two
/// paths keep exactly the same extension/clamping rules as `extend_ends`.
pub(crate) fn extend_ends_pair(path: &BezPath, kerb: (f64, f64), body: (f64, f64)) -> (BezPath, BezPath) {
    if path.elements().len() == 2 {
        return (extend_ends(path, kerb.0, kerb.1), extend_ends(path, body.0, body.1));
    }
    let segs = path.segments();
    let Some(first) = segs.clone().next() else { return (path.clone(), path.clone()) };
    if path.elements().iter().any(|e| matches!(e, PathEl::ClosePath)) {
        return (path.clone(), path.clone());
    }
    let last = segs.clone().last().unwrap();
    let (d0, d1) = (start_dir(first), end_dir(last));
    let u0 = if d0.hypot2() > 0.0 { d0.normalize() } else { Vec2::ZERO };
    let u1 = if d1.hypot2() > 0.0 { d1.normalize() } else { Vec2::ZERO };
    let lower = arclen_lower_bound(path);
    let mut quarter = None;
    let mut extend = |(e0, e1): (f64, f64)| {
        if e0 <= 0.0 && e1 <= 0.0 {
            return path.clone();
        }
        let (e0, e1) = if e0 >= 0.0 && e1 >= 0.0 && e0.max(e1) <= 0.25 * lower {
            (e0, e1)
        } else {
            let q = *quarter.get_or_insert_with(|| 0.25 * arclen(path));
            (e0.clamp(0.0, q), e1.clamp(0.0, q))
        };
        // Walk borrowed segments, with shared endpoint directions and one
        // allocation per result. No intermediate segment vector or growth.
        let start = first.start() - u0 * e0;
        let end = last.end() + u1 * e1;
        let mut out = BezPath::with_capacity(path.elements().len() + 2);
        out.move_to(start);
        let mut it = segs.clone().peekable();
        let mut is_first = true;
        while let Some(s) = it.next() {
            let is_last = it.peek().is_none();
            match s {
                PathSeg::Line(l) => out.line_to(if is_last { end } else { l.p1 }),
                PathSeg::Quad(q) => {
                    if is_first && e0 > 0.0 {
                        out.line_to(q.p0);
                    }
                    out.quad_to(q.p1, q.p2);
                }
                PathSeg::Cubic(c) => {
                    if is_first && e0 > 0.0 {
                        out.line_to(c.p0);
                    }
                    out.curve_to(c.p1, c.p2, c.p3);
                }
            }
            if is_last && e1 > 0.0 && !matches!(s, PathSeg::Line(_)) {
                out.line_to(end);
            }
            is_first = false;
        }
        out
    };
    (extend(kerb), extend(body))
}

fn extend_segments(segs: &[PathSeg], e0: f64, e1: f64) -> BezPath {
    let (first, last) = (segs[0], segs[segs.len() - 1]);
    let (d0, d1) = (start_dir(first), end_dir(last));
    let u0 = if d0.hypot2() > 0.0 { d0.normalize() } else { Vec2::ZERO };
    let u1 = if d1.hypot2() > 0.0 { d1.normalize() } else { Vec2::ZERO };
    let start = first.start() - u0 * e0;
    let end = last.end() + u1 * e1;
    let n = segs.len();
    let mut out = BezPath::new();
    out.move_to(start);
    for (i, s) in segs.iter().enumerate() {
        let (is_first, is_last) = (i == 0, i == n - 1);
        match *s {
            // A straight end is collinear with its extension: move the end point.
            PathSeg::Line(l) => out.line_to(if is_last { end } else { l.p1 }),
            PathSeg::Quad(q) => {
                if is_first && e0 > 0.0 {
                    out.line_to(q.p0);
                }
                out.quad_to(q.p1, q.p2);
            }
            PathSeg::Cubic(c) => {
                if is_first && e0 > 0.0 {
                    out.line_to(c.p0);
                }
                out.curve_to(c.p1, c.p2, c.p3);
            }
        }
        if is_last && e1 > 0.0 && !matches!(s, PathSeg::Line(_)) {
            out.line_to(end);
        }
    }
    out
}

/// First and last points of a path.
pub(crate) fn ends(path: &BezPath) -> Option<(Point, Point)> {
    let els = path.elements();
    let first = end_point(els.first()?)?;
    let last = els.iter().rev().find_map(end_point)?;
    Some((first, last))
}

/// The points of a polyline path (`M L …`, optionally closed by `Z`) and
/// whether it is closed.
fn polyline_points(p: &BezPath) -> Option<(Vec<Point>, bool)> {
    let els = p.elements();
    let mut v = Vec::with_capacity(els.len());
    let mut closed = false;
    for (i, el) in els.iter().enumerate() {
        match (*el, i, closed) {
            (PathEl::MoveTo(q), 0, false) | (PathEl::LineTo(q), 1.., false) => v.push(q),
            (PathEl::ClosePath, 1.., false) => closed = true,
            _ => return None,
        }
    }
    (v.len() >= 2).then_some((v, closed))
}

/// A path from consecutive segments (one sub-path).
fn seg_path(segs: &[PathSeg], close: bool) -> BezPath {
    let mut p = BezPath::new();
    if let Some(f) = segs.first() {
        p.move_to(f.start());
    }
    for s in segs {
        match *s {
            PathSeg::Line(l) => p.line_to(l.p1),
            PathSeg::Quad(q) => p.quad_to(q.p1, q.p2),
            PathSeg::Cubic(c) => p.curve_to(c.p1, c.p2, c.p3),
        }
    }
    if close {
        p.close_path();
    }
    p
}

fn reverse_segs(segs: &[PathSeg]) -> Vec<PathSeg> {
    segs.iter().rev().map(|s| s.reverse()).collect()
}

/// The sub-paths of a fill as cyclic segment lists, each closed by a line where
/// it does not end at its start.
fn outlines(path: &BezPath) -> Vec<Vec<PathSeg>> {
    fn close(cur: &mut Vec<PathSeg>, start: Point, last: Point, out: &mut Vec<Vec<PathSeg>>) {
        if cur.is_empty() {
            return;
        }
        if (last - start).hypot2() > 1e-18 {
            cur.push(PathSeg::Line(Line::new(last, start)));
        }
        out.push(core::mem::take(cur));
    }
    let mut out = Vec::new();
    let mut cur: Vec<PathSeg> = Vec::new();
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                close(&mut cur, start, last, &mut out);
                (start, last) = (p, p);
            }
            PathEl::LineTo(p) => {
                if (p - last).hypot2() > 1e-18 {
                    cur.push(PathSeg::Line(Line::new(last, p)));
                }
                last = p;
            }
            PathEl::QuadTo(a, p) => {
                cur.push(PathSeg::Quad(QuadBez::new(last, a, p)));
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                cur.push(PathSeg::Cubic(CubicBez::new(last, a, b, p)));
                last = p;
            }
            PathEl::ClosePath => {
                close(&mut cur, start, last, &mut out);
                last = start;
            }
        }
    }
    close(&mut cur, start, last, &mut out);
    out
}

/// Segments `i, i+1, … j-1` of a cyclic list (the whole cycle when `i == j`).
fn run(segs: &[PathSeg], i: usize, j: usize) -> Vec<PathSeg> {
    let n = segs.len();
    let mut v = Vec::with_capacity(n);
    let mut k = i;
    loop {
        v.push(segs[k]);
        k = (k + 1) % n;
        if k == j {
            return v;
        }
    }
}

/// A ribbon edge as render strokes it in True mode.
pub(crate) struct TrueEdge {
    /// The edge: the exact curve from the piece's body outline where one
    /// matches, else geom's polyline.
    pub path: BezPath,
    /// Per end (start, end), the direction in which the body outline leaves
    /// it across the ribbon — the cut line at a gap end.
    pub cut: [Option<Vec2>; 2],
}

/// Recovers the exact curve of every `RibbonEdge` polyline of a strand from the
/// strand's `RibbonBody` outlines (`knotwork-geom` builds each body from the same curves
/// the edges are flattened from: left side, cut, right side reversed, cut),
/// together with the cut direction at each end. Vertices of the polyline lie
/// on the curve, so a body run between the polyline's end points matches when
/// every probed vertex is within `tol` of it; unmatched edges keep their
/// polyline and take the direction to the nearest end of another edge as cut
/// (pairing by end points, whatever the number of edges per piece).
///
/// Runs in steps of bounded work: a single Strand of a 200×200 Grid can have
/// hundreds of thousands of edges.
pub(crate) struct TrueEdgesJob<'p> {
    edges: Vec<&'p BezPath>,
    bodies: Vec<&'p BezPath>,
    tol: f64,
    /// 0: outlines per body, 1: outline index, 2: match per edge, 3: end
    /// index, 4: cuts per edge, 5: freeing the outlines and indexes (a large
    /// Strand's take tens of milliseconds to free at once).
    phase: u8,
    next: usize,
    outl: Vec<Vec<PathSeg>>,
    at: BTreeMap<Key, Vec<(usize, usize)>>,
    out: Vec<TrueEdge>,
    ends_of: Vec<Option<(Point, Point)>>,
    /// Bounds of every end in `ends_of`, for the end index's cell size.
    end_bounds: Option<Rect>,
    end_at: EndIndex,
}

impl<'p> TrueEdgesJob<'p> {
    pub(crate) fn new(edges: Vec<&'p BezPath>, bodies: Vec<&'p BezPath>, tol: f64) -> TrueEdgesJob<'p> {
        let n = edges.len();
        TrueEdgesJob {
            edges,
            bodies,
            tol,
            phase: 0,
            next: 0,
            outl: Vec::new(),
            at: BTreeMap::new(),
            out: Vec::with_capacity(n),
            ends_of: Vec::with_capacity(n),
            end_bounds: None,
            end_at: EndIndex::default(),
        }
    }

    /// Does up to about `budget` bodies, outlines or edges of work; true when done.
    pub(crate) fn step(&mut self, budget: usize) -> bool {
        let mut left = budget.max(1);
        while left > 0 {
            let i = self.next;
            match self.phase {
                0 if i < self.bodies.len() => self.outl.extend(outlines(self.bodies[i])),
                1 if i < self.outl.len() => {
                    for (k, s) in self.outl[i].iter().enumerate() {
                        self.at.entry(key(s.start())).or_default().push((i, k));
                    }
                }
                2 if i < self.edges.len() => {
                    let e = self.edges[i];
                    let t = match_edge(e, &self.outl, &self.at, self.tol)
                        .unwrap_or_else(|| TrueEdge { path: e.clone(), cut: [None, None] });
                    let e = ends(&t.path);
                    if let Some((a, b)) = e {
                        let bb = Rect::from_points(a, b);
                        self.end_bounds = Some(self.end_bounds.map_or(bb, |u| u.union(bb)));
                    }
                    self.ends_of.push(e);
                    self.out.push(t);
                }
                3 if i < self.ends_of.len() => {
                    if let Some((a, b)) = self.ends_of[i] {
                        self.end_at.insert(a, i, 0);
                        self.end_at.insert(b, i, 1);
                    }
                }
                4 if i < self.out.len() => {
                    left = left.saturating_sub(self.fill_cuts(i));
                }
                5 => {
                    for _ in 0..64 {
                        if self.at.pop_last().is_none() {
                            break;
                        }
                    }
                    let ends_freed = self.end_at.grid.drop_some(64);
                    let n = self.outl.len().saturating_sub(64);
                    self.outl.truncate(n);
                    if self.at.is_empty() && ends_freed && self.outl.is_empty() {
                        return true;
                    }
                }
                _ => {
                    if self.phase == 2 {
                        self.end_at = EndIndex::sized(self.end_bounds, self.ends_of.len());
                    }
                    self.phase += 1;
                    self.next = 0;
                    continue;
                }
            }
            self.next += 1;
            left -= 1.min(left);
        }
        false
    }

    /// Unmatched ends take the direction to the nearest end of another edge.
    /// Returns the extra work done (ends examined, scaled).
    fn fill_cuts(&mut self, i: usize) -> usize {
        let Some((a, b)) = self.ends_of[i] else { return 0 };
        let mut scanned = 0;
        for (k, p) in [a, b].into_iter().enumerate() {
            if self.out[i].cut[k].is_some() || key(a) == key(b) {
                continue;
            }
            let (v, n) = self.end_at.nearest(p, i, &self.ends_of);
            scanned += n;
            self.out[i].cut[k] = v;
        }
        scanned / 64
    }

    /// The edges (after [`Self::step`] reported completion).
    pub(crate) fn finish(self) -> Vec<TrueEdge> {
        self.out
    }
}

/// The ends of every edge on a [`CellGrid`], for the nearest-end queries of
/// [`TrueEdgesJob::fill_cuts`] (a single Strand's ends can number hundreds of
/// thousands). An item is `(edge, end)` with `end` 0 for the start and 1 for
/// the end.
#[derive(Default)]
struct EndIndex {
    grid: CellGrid<(u32, u8)>,
}

impl EndIndex {
    /// An empty index sized for `n` ends spread over `bounds`.
    fn sized(bounds: Option<Rect>, n: usize) -> EndIndex {
        EndIndex { grid: CellGrid::sized(bounds, n) }
    }

    fn insert(&mut self, p: Point, edge: usize, end: u8) {
        self.grid.insert_point(p, (u32::try_from(edge).unwrap_or(u32::MAX), end));
    }

    /// The vector from `p` to the nearest end of an edge other than `skip`
    /// that is more than 1 µm away — the first in edge order (start before
    /// end) among equals — and the number of ends examined.
    fn nearest(&self, p: Point, skip: usize, ends: &[Option<(Point, Point)>]) -> (Option<Vec2>, usize) {
        let mut best: Option<(f64, (u32, u8), Vec2)> = None;
        let mut examined = 0;
        self.grid.search(p, |id @ (j, which)| {
            if j as usize == skip {
                return None;
            }
            let (x, y) = ends[j as usize]?;
            let v = if which == 0 { x - p } else { y - p };
            let d2 = v.hypot2();
            examined += 1;
            if d2 <= 1e-12 {
                return None;
            }
            let better = match best {
                None => true,
                Some((bd, bid, _)) => match d2.total_cmp(&bd) {
                    core::cmp::Ordering::Less => true,
                    core::cmp::Ordering::Equal => id < bid,
                    core::cmp::Ordering::Greater => false,
                },
            };
            if better {
                best = Some((d2, id, v));
            }
            Some(libm::sqrt(d2))
        });
        (best.map(|b| b.2), examined)
    }
}

fn match_edge(
    e: &BezPath,
    outl: &[Vec<PathSeg>],
    at: &BTreeMap<Key, Vec<(usize, usize)>>,
    tol: f64,
) -> Option<TrueEdge> {
    let (pts, closed_poly) = polyline_points(e)?;
    let n = pts.len();
    let (a, b) = (pts[0], pts[n - 1]);
    let closed = closed_poly || key(a) == key(b);
    // Interior vertices lie on the curve; a lone chord's midpoint within the
    // flattening tolerance of it.
    let probes: Vec<Point> = if n > 2 {
        let step = ((n - 2) / 4).max(1);
        (1..n - 1).step_by(step).map(|i| pts[i]).collect()
    } else {
        alloc::vec![a.midpoint(b)]
    };
    let chord: f64 = pts.windows(2).map(|w| (w[1] - w[0]).hypot()).sum();
    let mut best: Option<(f64, TrueEdge)> = None;
    let mut consider = |segs: Vec<PathSeg>, cut: [Option<Vec2>; 2]| {
        let len: f64 = segs.iter().map(|s| s.arclen(ARCLEN_ACC)).sum();
        // A polyline inscribed in a curve is never longer than the curve.
        if len < chord - 1e-3 || len > 1.05 * chord + tol {
            return;
        }
        let err = libm::sqrt(
            probes
                .iter()
                .map(|p| segs.iter().map(|s| s.nearest(*p, 1e-6).distance_sq).fold(f64::INFINITY, f64::min))
                .fold(0.0, f64::max),
        );
        if err <= tol && best.as_ref().is_none_or(|(b, _)| err < *b) {
            best = Some((err, TrueEdge { path: seg_path(&segs, closed), cut }));
        }
    };
    let unit = |v: Vec2| (v.hypot2() > 1e-18).then(|| v.normalize());
    for &(o, ia) in at.get(&key(a))? {
        let segs = &outl[o];
        let m = segs.len();
        if closed {
            consider(run(segs, ia, ia), [None, None]);
            continue;
        }
        // Away from vertex `i` along the outline, backwards and forwards.
        let before = |i: usize| unit(end_dir(segs[(i + m - 1) % m]) * -1.0);
        let after = |i: usize| unit(start_dir(segs[i]));
        for &(o2, ib) in at.get(&key(b)).into_iter().flatten() {
            if o2 != o || ib == ia {
                continue;
            }
            consider(run(segs, ia, ib), [before(ia), after(ib)]);
            consider(reverse_segs(&run(segs, ib, ia)), [after(ia), before(ib)]);
        }
    }
    best.map(|b| b.1)
}

/// Arc-length accuracy for trimming (mm).
const ARCLEN_ACC: f64 = 1e-5;

/// How far (mm, at most) the inner half of a kerb stops short of a gap cut:
/// enough to clear the cut's anti-aliasing at print resolutions (≈ 1 px at
/// 300 dpi).
const KERB_INNER_MM: f64 = 0.1;

/// How far (mm, at most) the kerb reaches inside the edge along that stretch:
/// enough to lie under the body edge's anti-aliasing (≈ ½ px at 300 dpi), little
/// enough not to darken the cut.
const KERB_BAND_MM: f64 = 0.04;

/// A True-mode kerb run (chained edges) stroked at half-width `hw` with butt
/// caps, with its gap-cut ends made to look exactly as a Painted halo leaves
/// them: the kerb ends flush with the cut on the outside, and
/// nothing of it lies under the body's anti-aliased cut edge.
///
/// At each end with a cut direction (gap cuts and strand ends; piece
/// boundaries continue into the next piece and have none), the run is
/// shortened until both cap corners lie at least `min(hw/4, 0.1 mm)` on the
/// body side of the cut; the band from the shortened end to the cut, between
/// the outer kerb line and `min(hw/8, 0.04 mm)` inside the edge, is pushed onto
/// `ends` to be filled or stroked. So the kerb's inner half — otherwise hidden
/// under the body fill — no longer shows through the body's soft cut edge,
/// where a Painted halo leaves only body and background, while the body's soft
/// side edge still has kerb beneath it right up to the cut. Closed runs and
/// pointed tips (both edges ending at one point, never a cut) are left
/// unchanged.
/// The fills and strokes that finish kerb runs at their cuts (see [`kerb_ends`]).
#[derive(Default)]
pub(crate) struct KerbEnds {
    /// Closed polygons to fill in the kerb colour (oblique or curved ends).
    pub wedges: BezPath,
    /// Straight segments to stroke in the kerb colour, butt-capped, at
    /// [`KerbEnds::cap_width`] (square ends: the same rectangle in half the bytes).
    pub caps: BezPath,
}

impl KerbEnds {
    /// Stroke width of [`KerbEnds::caps`] for a kerb of half-width `hw`.
    pub(crate) fn cap_width(hw: f64) -> f64 {
        hw + kerb_band(hw)
    }
}

fn kerb_band(hw: f64) -> f64 {
    (0.125 * hw).min(KERB_BAND_MM)
}

pub(crate) fn kerb_ends(edge: &TrueEdge, hw: f64, ends: &mut KerbEnds) -> BezPath {
    let one = edge.path.elements().iter().skip(1).all(|e| !matches!(e, PathEl::MoveTo(_) | PathEl::ClosePath));
    let mut segs: Vec<PathSeg> = edge.path.segments().collect();
    if segs.is_empty() || !one || hw <= 0.0 {
        return edge.path.clone();
    }
    let (a, b) = (segs[0].start(), segs[segs.len() - 1].end());
    if key(a) == key(b) {
        return edge.path.clone();
    }
    if let Some(along) = edge.cut[1] {
        trim_end(&mut segs, along, hw, ends);
    }
    if let Some(along) = edge.cut[0] {
        let mut r = reverse_segs(&segs);
        trim_end(&mut r, along, hw, ends);
        segs = reverse_segs(&r);
    }
    seg_path(&segs, false)
}

/// Splits segments at arc length `s` from their start.
fn split_at_len(segs: &[PathSeg], s: f64) -> (Vec<PathSeg>, Vec<PathSeg>) {
    let mut acc = 0.0;
    for (k, seg) in segs.iter().enumerate() {
        let len = seg.arclen(ARCLEN_ACC);
        if acc + len >= s {
            let u = if len > 0.0 { seg.inv_arclen(s - acc, ARCLEN_ACC).clamp(0.0, 1.0) } else { 0.0 };
            let mut kept = segs[..k].to_vec();
            let mut removed = Vec::with_capacity(segs.len() - k);
            if u > 0.0 {
                kept.push(seg.subsegment(0.0..u));
            }
            if u < 1.0 {
                removed.push(seg.subsegment(u..1.0));
            }
            removed.extend_from_slice(&segs[k + 1..]);
            return (kept, removed);
        }
        acc += len;
    }
    (segs.to_vec(), Vec::new())
}

/// Shortens `segs` at its end, where it meets a cut running in direction
/// `along`, and pushes the band to the cut onto `ends` (see [`kerb_ends`]).
fn trim_end(segs: &mut Vec<PathSeg>, along: Vec2, hw: f64, ends: &mut KerbEnds) {
    let Some(&last) = segs.last() else { return };
    let e = last.end();
    let d = end_dir(last);
    if along.hypot2() < 1e-12 || d.hypot2() < 1e-18 {
        return;
    }
    let d = d.normalize();
    let perp = |v: Vec2| Vec2::new(-v.y, v.x);
    // Unit normal of the cut, pointing into the gap (away from the body).
    let mut ng = perp(along).normalize();
    if ng.dot(d) < 0.0 {
        ng = -ng;
    }
    let ngd = ng.dot(d).max(0.2);
    // The edge's outward normal: away from the body, which lies along the cut.
    let side = if perp(d).dot(along) > 0.0 { -1.0 } else { 1.0 };
    let m = perp(d) * side;
    let ngm = ng.dot(m);
    let inner = (0.25 * hw).min(KERB_INNER_MM);
    let band = kerb_band(hw);
    let t = (hw * ngm.abs() + inner) / ngd;
    let total: f64 = segs.iter().map(|s| s.arclen(ARCLEN_ACC)).sum();
    if t >= total {
        return; // the edge is shorter than the trim; leave it
    }
    let (kept, removed) = split_at_len(segs, total - t);
    let Some(&kl) = kept.last() else { return };
    // The removed stretch as points with outward normals.
    let mut pts: Vec<Point> = Vec::new();
    knotwork_geom::kurbo::flatten(seg_path(&removed, false).iter(), 1e-3, |el| {
        if let PathEl::MoveTo(p) | PathEl::LineTo(p) = el {
            pts.push(p);
        }
    });
    if pts.len() < 2 {
        return;
    }
    let dc = end_dir(kl);
    let dc = if dc.hypot2() > 1e-18 { dc.normalize() } else { d };
    let k = pts.len() - 1;
    let normal = |i: usize| {
        let dir = if i == 0 {
            dc
        } else {
            let v = pts[(i + 1).min(k)] - pts[i - 1];
            if v.hypot2() > 1e-18 { v.normalize() } else { d }
        };
        perp(dir) * side
    };
    let in_body = |p: Point| (p - e).dot(ng) < 0.0;
    // From slightly behind the new end (overlapping the stroke, so no
    // anti-aliasing seam) along the outer kerb line to the cut, along the cut to
    // just inside the edge, and back.
    let c = pts[0];
    let back = c - dc * (0.25 * hw).min(0.05);
    let nc = perp(dc) * side;
    *segs = kept;
    let straight = (dc - d).hypot() < 1e-4 && pts.iter().all(|p| (*p - e).cross(d).abs() < 1e-6);
    if straight && (hw + band) * ngm.abs() < 1e-3 {
        // A straight end at a square cut (within 1 µm across the band): the
        // band is a rectangle, i.e. a butt stroke along its centre line.
        let mid = m * (0.5 * (hw - band));
        ends.caps.move_to(back + mid);
        ends.caps.line_to(e + mid);
        return;
    }
    let wedges = &mut ends.wedges;
    wedges.move_to(back + nc * hw);
    for i in 0..k {
        let q = pts[i] + normal(i) * hw;
        if in_body(q) {
            wedges.line_to(q);
        }
    }
    wedges.line_to(e + m * hw - d * (hw * ngm / ngd));
    wedges.line_to(e - m * band + d * (band * ngm / ngd));
    for i in (0..k).rev() {
        let q = pts[i] - normal(i) * band;
        if in_body(q) {
            wedges.line_to(q);
        }
    }
    wedges.line_to(back - nc * band);
    wedges.close_path();
}

/// Drops line vertices that lie on the straight line between their neighbours
/// (within 1 nm) — lossless for strokes and fills, and it keeps straight runs
/// of a plait to one `L` command.
pub(crate) fn drop_collinear(path: &BezPath) -> BezPath {
    drop_collinear_owned(path.clone())
}

/// [`drop_collinear`] in place.
pub(crate) fn drop_collinear_owned(path: BezPath) -> BezPath {
    let mut v = path.into_elements();
    if v.len() < 3 {
        return BezPath::from_vec(v);
    }
    // `v[..w]` is the output so far; it never overtakes the input at `r`.
    let mut w = 0;
    for r in 0..v.len() {
        let el = v[r];
        if let PathEl::LineTo(c) = el
            && w >= 2
            && let (Some(a), PathEl::LineTo(b)) = (end_point(&v[w - 2]), v[w - 1])
        {
            let (ab, bc, ac) = (b - a, c - b, c - a);
            let off = libm::fabs(ac.cross(ab)) / ac.hypot().max(1e-12);
            if ab.dot(bc) > 0.0 && off <= 1e-6 {
                v[w - 1] = PathEl::LineTo(c);
                continue;
            }
        }
        v[w] = el;
        w += 1;
    }
    v.truncate(w);
    BezPath::from_vec(v)
}

/// A circle as four cubics (κ = 0.5522847498), clockwise in +y-down space.
pub(crate) fn circle(out: &mut BezPath, c: Point, r: f64) {
    const K: f64 = 0.552_284_749_8;
    let k = K * r;
    out.move_to((c.x + r, c.y));
    out.curve_to((c.x + r, c.y + k), (c.x + k, c.y + r), (c.x, c.y + r));
    out.curve_to((c.x - k, c.y + r), (c.x - r, c.y + k), (c.x - r, c.y));
    out.curve_to((c.x - r, c.y - k), (c.x - k, c.y - r), (c.x, c.y - r));
    out.curve_to((c.x + k, c.y - r), (c.x + r, c.y - k), (c.x + r, c.y));
    out.close_path();
}

/// An axis-aligned rectangle path.
pub(crate) fn rect_path(r: Rect) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((r.x0, r.y0));
    p.line_to((r.x1, r.y0));
    p.line_to((r.x1, r.y1));
    p.line_to((r.x0, r.y1));
    p.close_path();
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn straight_extension_matches_general_path_including_clamps_and_zero_length() {
        for (a, b) in [
            (Point::ZERO, Point::ZERO),
            (Point::new(0.1, -3.0), Point::new(9.0, 7.0)),
            (Point::ZERO, Point::new(0.001, 0.002)),
        ] {
            let mut path = BezPath::new();
            path.move_to(a);
            path.line_to(b);
            for e0 in [-1.0, 0.0, 0.0001, 0.1, 100.0] {
                for e1 in [-1.0, 0.0, 0.0001, 0.1, 100.0] {
                    assert_eq!(extend_ends(&path, e0, e1), extend_ends_general(&path, e0, e1));
                }
            }
        }
    }

    #[test]
    fn paired_extensions_match_independent_paths() {
        for seed in 0..30 {
            let path = messy(45, seed);
            for kerb in [(0.0, 0.0), (-1.0, 0.1), (0.1, 0.2), (1000.0, 1000.0)] {
                let body = (kerb.0 * 2.0, kerb.1 * 2.0);
                assert_eq!(
                    extend_ends_pair(&path, kerb, body),
                    (extend_ends_general(&path, kerb.0, kerb.1), extend_ends_general(&path, body.0, body.1))
                );
                // Also exercise open paths (messy contains ClosePath elements).
                let path = BezPath::from_vec(
                    path.elements().iter().copied().filter(|el| !matches!(el, PathEl::ClosePath)).collect(),
                );
                assert_eq!(
                    extend_ends_pair(&path, kerb, body),
                    (extend_ends_general(&path, kerb.0, kerb.1), extend_ends_general(&path, body.0, body.1))
                );
            }
        }
    }

    fn rng(s: &mut u64) -> f64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s % 10_000) as f64 / 100.0
    }

    /// A long path with every element kind, several sub-paths, closed and
    /// open, and runs of collinear lines.
    fn messy(n: usize, seed: u64) -> BezPath {
        let mut s = seed | 1;
        let mut p = BezPath::new();
        for i in 0..n {
            let q = Point::new(rng(&mut s), rng(&mut s));
            match (i % 11, rng(&mut s) as u32 % 4) {
                (0, _) => p.move_to(q),
                (5, _) => p.close_path(),
                (_, 0) => p.quad_to(Point::new(rng(&mut s), rng(&mut s)), q),
                (_, 1) => p.curve_to(Point::new(rng(&mut s), rng(&mut s)), Point::new(rng(&mut s), rng(&mut s)), q),
                _ => {
                    p.line_to(q);
                    p.line_to(q + (q - Point::ZERO) * 0.5);
                }
            }
        }
        p
    }

    #[test]
    fn slices_format_and_bound_like_the_whole_path() {
        let p = messy(3000, 7);
        let off = Vec2::new(1.25, -3.5);
        let (whole, bb) = (fmt_d(&p, off), p.bounding_box());
        let els = p.elements();
        for chunk in [1, 2, 3, 7, 64, 4096] {
            let (mut d, mut acc, mut st, mut i) = (String::new(), None, Default::default(), 0);
            while i < els.len() {
                let end = (i + chunk).min(els.len());
                if i > 0 {
                    d.push(' ');
                }
                knotwork_geom::write_path_elements(&mut d, &els[i..end], off, 3);
                st = bbox_slice(&els[i..end], st, &mut acc);
                i = end;
            }
            assert_eq!(d, whole, "chunk {chunk}");
            assert_eq!(acc.unwrap_or_default(), bb, "chunk {chunk}");
        }
    }

    #[test]
    fn chain_and_edge_jobs_do_not_depend_on_the_budget() {
        let paths: Vec<BezPath> = (1..40).map(|s| messy(60, s)).collect();
        let whole = chain(&paths);
        let mut job = ChainJob::default();
        for p in &paths {
            job.feed(p);
        }
        while !job.merge(1) {}
        assert_eq!(job.path(), whole);
        // Edges matched against the bodies they bound, in steps of one.
        let mut body = BezPath::new();
        body.move_to((0.0, 0.0));
        body.curve_to((3.0, 1.0), (6.0, 1.0), (9.0, 0.0));
        body.line_to((9.0, 2.0));
        body.curve_to((6.0, 3.0), (3.0, 3.0), (0.0, 2.0));
        body.close_path();
        let mut left = BezPath::new();
        knotwork_geom::kurbo::flatten(body.iter().take(2), 0.01, |el| left.push(el));
        let (edges, bodies) = (vec![&left, &paths[0]], vec![&body, &paths[1]]);
        let mut one = TrueEdgesJob::new(edges.clone(), bodies.clone(), 0.05);
        while !one.step(usize::MAX) {}
        let mut stepped = TrueEdgesJob::new(edges, bodies, 0.05);
        while !stepped.step(1) {}
        let (a, b) = (one.finish(), stepped.finish());
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!((&x.path, x.cut), (&y.path, y.cut));
        }
        assert!(a[0].path.elements().len() < left.elements().len(), "the curve is recovered");
    }

    #[test]
    fn end_index_matches_a_scan_of_every_end() {
        // The reference `fill_cuts` once did: the nearest end of another edge
        // more than 1 µm away, the first in edge order among equals.
        fn reference(ends: &[Option<(Point, Point)>], i: usize, p: Point) -> Option<Vec2> {
            ends.iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .filter_map(|(_, e)| *e)
                .flat_map(|(x, y)| [x - p, y - p])
                .filter(|v| v.hypot2() > 1e-12)
                .min_by(|u, v| u.hypot2().total_cmp(&v.hypot2()))
        }
        for seed in 1..12u64 {
            let mut s = seed | 1;
            // Ends on a coarse lattice so that ties and coincidences are common.
            let mut ends: Vec<Option<(Point, Point)>> = (0..300)
                .map(|k| {
                    if k % 17 == 0 {
                        return None;
                    }
                    let q = |s: &mut u64| libm::round(rng(s) / 5.0) * 5.0;
                    Some((Point::new(q(&mut s), q(&mut s)), Point::new(q(&mut s), q(&mut s))))
                })
                .collect();
            // A few ends far off, so the grid is sparse where most ends are.
            ends.push(Some((Point::new(900.0, 900.0), Point::new(-400.0, 50.0))));
            let bounds = ends.iter().flatten().map(|&(a, b)| Rect::from_points(a, b)).reduce(|u, r| u.union(r));
            let mut ix = EndIndex::sized(bounds, ends.len());
            for (i, e) in ends.iter().enumerate() {
                if let Some((a, b)) = *e {
                    ix.insert(a, i, 0);
                    ix.insert(b, i, 1);
                }
            }
            for (i, e) in ends.iter().enumerate() {
                let Some((a, b)) = *e else { continue };
                for p in [a, b] {
                    assert_eq!(ix.nearest(p, i, &ends).0, reference(&ends, i, p), "seed {seed}, edge {i}");
                }
            }
        }
        // An index of nothing, and of ends that all coincide.
        let empty: Vec<Option<(Point, Point)>> = Vec::new();
        assert_eq!(EndIndex::sized(None, 0).nearest(Point::ZERO, 0, &empty).0, None);
        let same = vec![Some((Point::new(1.0, 1.0), Point::new(1.0, 1.0))); 5];
        let mut ix = EndIndex::sized(Some(Rect::from_points((1.0, 1.0), (1.0, 1.0))), 5);
        for i in 0..5 {
            ix.insert(Point::new(1.0, 1.0), i, 0);
            ix.insert(Point::new(1.0, 1.0), i, 1);
        }
        assert_eq!(ix.nearest(Point::new(1.0, 1.0), 2, &same).0, None);
    }

    #[test]
    fn drop_collinear_in_place_matches_copying() {
        fn reference(path: &BezPath) -> BezPath {
            let els = path.elements();
            if els.len() < 3 {
                return path.clone();
            }
            let mut out: Vec<PathEl> = Vec::with_capacity(els.len());
            for &el in els {
                let n = out.len();
                if let PathEl::LineTo(c) = el
                    && n >= 2
                    && let (Some(a), PathEl::LineTo(b)) = (end_point(&out[n - 2]), out[n - 1])
                {
                    let (ab, bc, ac) = (b - a, c - b, c - a);
                    let off = libm::fabs(ac.cross(ab)) / ac.hypot().max(1e-12);
                    if ab.dot(bc) > 0.0 && off <= 1e-6 {
                        out[n - 1] = PathEl::LineTo(c);
                        continue;
                    }
                }
                out.push(el);
            }
            BezPath::from_vec(out)
        }
        for seed in 1..20 {
            let p = messy(500, seed);
            assert_eq!(drop_collinear(&p), reference(&p));
            assert_eq!(drop_collinear_owned(p.clone()), reference(&p));
        }
    }

    fn line(a: (f64, f64), b: (f64, f64)) -> BezPath {
        let mut p = BezPath::new();
        p.move_to(a);
        p.line_to(b);
        p
    }

    #[test]
    fn chain_joins_and_closes() {
        let a = line((0.0, 0.0), (1.0, 0.0));
        let b = line((1.0, 0.0), (1.0, 1.0));
        let c = line((1.0, 1.0), (0.0, 0.0));
        let out = chain([&a, &c, &b]);
        assert_eq!(fmt_d(&out, Vec2::ZERO), "M 1 1 L 0 0 L 1 0 L 1 1 Z");
        let gap = line((5.0, 5.0), (6.0, 6.0));
        let out = chain([&a, &gap]);
        assert_eq!(fmt_d(&out, Vec2::ZERO), "M 0 0 L 1 0 M 5 5 L 6 6");
    }

    #[test]
    fn extend_lines_in_place_and_curves_with_lines() {
        let a = line((0.0, 0.0), (10.0, 0.0));
        assert_eq!(fmt_d(&extend_ends(&a, 1.0, 1.0), Vec2::ZERO), "M -1 0 L 11 0");
        assert_eq!(fmt_d(&extend_ends(&a, 100.0, 100.0), Vec2::ZERO), "M -2.5 0 L 12.5 0");
        let mut c = BezPath::new();
        c.move_to((0.0, 0.0));
        c.curve_to((0.0, 1.0), (1.0, 2.0), (2.0, 2.0));
        c.line_to((4.0, 2.0));
        assert_eq!(fmt_d(&extend_ends(&c, 0.5, 0.5), Vec2::ZERO), "M 0 -0.5 L 0 0 C 0 1 1 2 2 2 L 4.5 2");
    }
}
