//! Cut-stencil material geometry: windows, Bridges
//! and the Island graph, computed from a True-mode Scene with the polygon
//! Booleans of [`crate::poly`].
//!
//! * **Windows** are the cut-away areas: the union of every `RibbonBody` (and Zoomorph `Glyph`)
//!   (under pieces already trimmed by the Gap), one [`Polygon`] per connected
//!   area — typically one over Pass from under-gap to under-gap.
//! * **Material** is `Frame ∖ ⋃ windows`.
//! * A **Bridge** is the material left in a Gap: `halo ∩ under Ribbon ∖
//!   windows`, where the halo is the over Pass's `OverSegment` stroked to
//!   half-width `w/2 + g + o` with butt caps (the region the trim removed) — i.e. `dilate(over piece, g + o) ∩ under piece`.
//!   It lies on **both sides of the over Ribbon**, so every Crossing yields two
//!   Bridges (solomon-2x2: 8; plait 4×4: 48), ordered along the under
//!   Centreline (the one before the over Ribbon first).
//! * The **Island graph**: its nodes are the pieces of material *before
//!   bridging* — `Frame ∖ (windows ∪ Bridges)`, i.e. the Regions of the knot
//!   plus the outer material that reaches the Frame — and its edges are the
//!   Bridges, each joining the two pieces on either side of its under Ribbon.
//!   A component of the graph that contains no piece reaching the Frame is an
//!   Island (falls out when cut). With Gap 0 and no outline there are no
//!   Bridges and every enclosed Region is an Island.

use alloc::vec::Vec;

use kurbo::{Point, Rect, Vec2};

use crate::geo::{hyp, project_to_segment, simplify, unit};
use crate::grid::BoxGrid;
use crate::poly::{
    Booleans, IntOverlay, Polygon, Polys, contour_area, contour_bounds, path_contours, polygon_contains_indexed,
};
use crate::ribbon::OFFSET_TOL;
use crate::{
    BridgeMetric, CrossingInfo, Error, GeometryMode, IslandGraph, Layer, MaterialPiece, PassKind, Provenance, Role,
    Scene, SceneItem, Tolerances, flatten,
};

/// A Bridge with its polygon.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BridgeShape {
    /// Crossing index.
    pub crossing: u32,
    /// The under Pass it bridges: `strand`, `piece`, `crossing`, `pass: Under`.
    pub prov: Provenance,
    /// The material polygon.
    pub polygon: Polygon,
    /// The Bridge's neck: its narrowest chord **across the strip** (along the
    /// normal of the over Centreline, from the over window's cut edge to the
    /// trimmed under body's), sampled every 0.1 mm along the strip; chords that
    /// end on an under Ribbon edge (where the material continues) are not
    /// necks. By construction `g + o` at any crossing angle (the Gap plus the
    /// outline, exactly what the halo adds to the over half-width) unless
    /// another window cuts into it — the strength-limiting dimension fab
    /// compares with the Material's minimum Bridge. At a 90° Crossing this is
    /// the chord along the under Centreline.
    pub min_width_mm: f64,
    /// Extent of the Bridge along the over Centreline, i.e. the span across the
    /// under Ribbon it must hold (`≈ w/|sin φ|`, plus any flare where the
    /// under Ribbon curves; the dimension fab's optional `max_bridge_length`
    /// limits).
    pub length_mm: f64,
}

/// The stencil material of a True-mode Scene and a Frame (see the module docs).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialMap {
    /// The Frame rectangle.
    pub frame: Rect,
    /// Cut-away areas, in canonical order (by the Strand and piece of their
    /// first `RibbonBody`).
    pub windows: Polys,
    /// Per window: the Strand and piece of its first `RibbonBody`.
    pub window_prov: Vec<Provenance>,
    /// Per Crossing (Scene order) its Bridges, before the over Ribbon first.
    pub bridges: Vec<BridgeShape>,
    /// Material pieces before bridging (the graph's nodes, same order).
    pub pieces: Polys,
    /// Nodes are [`Self::pieces`] (`polygon_idx` indexes `pieces.polygons`);
    /// edges `(a, b, i)` with `i` indexing [`Self::bridges`].
    pub graph: IslandGraph,
    /// Each Island as one polygon set: its pieces and the Bridges between them
    /// (the part that falls out), in the order of [`IslandGraph::islands`].
    pub islands: Vec<Polys>,
}

impl MaterialMap {
    /// All material: `Frame ∖ windows`.
    pub fn material(&self) -> Polys {
        IntOverlay::default().difference(&Polys::from_rect(self.frame), &self.windows)
    }
}

impl IslandGraph {
    /// The Islands: per graph component that contains no piece reaching the
    /// Frame, its node indices (components in order of their first node).
    pub fn islands(&self) -> Vec<Vec<usize>> {
        let mut slot: alloc::collections::BTreeMap<usize, usize> = alloc::collections::BTreeMap::new();
        let mut out: Vec<Vec<usize>> = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if n.touches_frame {
                continue;
            }
            let k = *slot.entry(n.component).or_insert_with(|| {
                out.push(Vec::new());
                out.len() - 1
            });
            out[k].push(i);
        }
        out
    }

    /// Number of Islands after bridging.
    pub fn island_count(&self) -> usize {
        self.islands().len()
    }

    /// Number of pieces that would be Islands without any Bridge (every
    /// enclosed Region): nodes that do not themselves reach the Frame.
    pub fn unbridged_island_count(&self) -> usize {
        self.nodes.iter().filter(|n| !n.borders_frame).count()
    }
}

/// Pieces smaller than this are numerical slivers, not material (mm²).
const MIN_PIECE_MM2: f64 = 2e-3;
/// Bridges are grown by this before closing the windows over them, so that
/// micrometre seams along their cut edges do not split pieces (mm).
const SEAL_MM: f64 = 0.01;
/// Bridge width sampling step across the under Ribbon (mm).
const SAMPLE_MM: f64 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Windows,
    Bridges,
    Islands,
    Done,
}

/// The Scene data the stencil stage reads.
pub(crate) struct Inputs<'a> {
    pub(crate) items: &'a [SceneItem],
    pub(crate) crossings: &'a [CrossingInfo],
    pub(crate) width_mm: f64,
    pub(crate) gap_mm: f64,
    pub(crate) outline_mm: f64,
}

impl<'a> Inputs<'a> {
    pub(crate) fn of(scene: &'a Scene) -> Inputs<'a> {
        Inputs {
            items: &scene.items,
            crossings: &scene.crossings,
            width_mm: scene.width_mm,
            gap_mm: scene.gap_mm,
            outline_mm: scene.outline_mm.iter().sum(),
        }
    }
}

/// Where a Bridge sits: the line through its centroid along the over
/// Centreline (`p + d·a`), and where that line leaves it (`a_lo`, `a_hi`) —
/// beyond those ends lie the pieces it joins.
#[derive(Clone, Copy, Debug)]
struct Probe {
    p: Point,
    d: Vec2,
    a_lo: f64,
    a_hi: f64,
}

/// The incremental stencil stage: windows (one unit), one Crossing's Bridges
/// per unit, then the Island graph (one unit).
pub(crate) struct StencilBuild {
    frame: Rect,
    ov: IntOverlay,
    flatten_mm: f64,
    phase: Phase,
    next: usize,
    windows: Polys,
    window_prov: Vec<Provenance>,
    wbox: Vec<Rect>,
    /// Per Crossing position: its OverSegment and UnderHidden item.
    /// Per Crossing position: its OverSegment, its UnderHidden and up to two
    /// under `UnderPiece`s (the under Centreline either side of the Gap).
    find: Vec<[Option<usize>; 4]>,
    bridges: Vec<BridgeShape>,
    probes: Vec<Probe>,
    /// Per Crossing, its Gap grown by `SEAL_MM` along the over Centreline
    /// (closes the windows over the Bridges for the unbridged pieces).
    seals: Vec<Polys>,
    map: Option<MaterialMap>,
}

impl StencilBuild {
    pub(crate) fn new(frame: Rect, tol: &Tolerances) -> StencilBuild {
        StencilBuild {
            frame,
            ov: IntOverlay::new(tol),
            flatten_mm: if tol.flatten_mm.is_finite() && tol.flatten_mm > 0.0 { tol.flatten_mm } else { 0.02 },
            phase: Phase::Windows,
            next: 0,
            windows: Polys::new(),
            window_prov: Vec::new(),
            wbox: Vec::new(),
            find: Vec::new(),
            bridges: Vec::new(),
            probes: Vec::new(),
            seals: Vec::new(),
            map: None,
        }
    }

    /// Units of work for `crossings` Crossings.
    pub(crate) fn units(crossings: usize) -> usize {
        crossings + 2
    }

    pub(crate) fn is_done(&self) -> bool {
        self.phase == Phase::Done
    }

    /// One unit of work.
    pub(crate) fn step(&mut self, inp: &Inputs) {
        match self.phase {
            Phase::Windows => {
                self.windows_step(inp);
                self.phase = Phase::Bridges;
            }
            Phase::Bridges => {
                if self.next < inp.crossings.len() {
                    self.bridge_step(inp, self.next);
                    self.next += 1;
                }
                if self.next >= inp.crossings.len() {
                    self.phase = Phase::Islands;
                }
            }
            Phase::Islands => {
                self.islands_step();
                self.phase = Phase::Done;
            }
            Phase::Done => {}
        }
    }

    pub(crate) fn finish(mut self, inp: &Inputs) -> MaterialMap {
        while !self.is_done() {
            self.step(inp);
        }
        self.into_map()
    }

    /// The result (empty before the stage is done).
    pub(crate) fn into_map(mut self) -> MaterialMap {
        self.map.take().unwrap_or_else(|| MaterialMap {
            frame: self.frame,
            windows: Polys::new(),
            window_prov: Vec::new(),
            bridges: Vec::new(),
            pieces: Polys::new(),
            graph: IslandGraph::default(),
            islands: Vec::new(),
        })
    }

    fn windows_step(&mut self, inp: &Inputs) {
        let ov = self.ov;
        let bodies: Vec<(Provenance, Polys)> = inp
            .items
            .iter()
            .filter(|it| matches!(it.role, Role::RibbonBody | Role::Glyph))
            .map(|it| {
                let c = path_contours(&it.path, self.flatten_mm);
                (it.prov, if it.role == Role::Glyph { ov.normalise_even_odd(&c) } else { ov.normalise(&c) })
            })
            .filter(|b| !b.1.is_empty())
            .collect();
        let parts: Vec<Polys> = bodies.iter().map(|b| b.1.clone()).collect();
        let windows = ov.union_all(&parts);
        let wbox: Vec<Rect> = windows.polygons.iter().map(|g| g.bounds().unwrap_or(Rect::ZERO)).collect();
        // Provenance: the first body (in Scene order) inside each window.
        let mut prov: Vec<Option<Provenance>> = alloc::vec![None; windows.len()];
        for (bp, b) in &bodies {
            let Some(p) = b.polygons.first().and_then(|g| g.outer.first().copied()) else { continue };
            let hit = (0..windows.len()).find(|&j| {
                wbox[j].inflate(2e-3, 2e-3).contains(p) && {
                    let g = &windows.polygons[j];
                    g.contains(p) || g.contours().any(|c| dist_to_contour(p, c) <= 2e-3)
                }
            });
            if let Some(j) = hit
                && prov[j].is_none()
            {
                prov[j] = Some(Provenance { strand: bp.strand, piece: bp.piece, ..Provenance::default() });
            }
        }
        let mut order: Vec<usize> = (0..windows.len()).collect();
        order.sort_by_key(|&j| prov[j].map(|p| (p.strand, p.piece)));
        self.windows = Polys { polygons: order.iter().map(|&j| windows.polygons[j].clone()).collect() };
        self.window_prov = order.iter().map(|&j| prov[j].unwrap_or_default()).collect();
        self.wbox = order.iter().map(|&j| wbox[j]).collect();
        // Crossing id → position; then each crossing's OverSegment and UnderHidden.
        let ids = inp.crossings.iter().map(|c| c.index as usize + 1).max().unwrap_or(0);
        let mut pos = alloc::vec![usize::MAX; ids];
        for (k, c) in inp.crossings.iter().enumerate() {
            pos[c.index as usize] = k;
        }
        self.find = alloc::vec![[None; 4]; inp.crossings.len()];
        for (i, it) in inp.items.iter().enumerate() {
            let slot = match (it.role, it.prov.pass) {
                (Role::OverSegment, _) => 0,
                (Role::UnderHidden, _) => 1,
                (Role::UnderPiece, Some(PassKind::Under)) => 2,
                _ => continue,
            };
            let Some(k) = it.prov.crossing.and_then(|c| pos.get(c as usize)).copied().filter(|k| *k != usize::MAX)
            else {
                continue;
            };
            let f = &mut self.find[k];
            if slot == 2 && f[2].is_some() {
                f[3].get_or_insert(i);
            } else {
                f[slot].get_or_insert(i);
            }
        }
    }

    fn bridge_step(&mut self, inp: &Inputs, k: usize) {
        let ov = self.ov;
        let c = &inp.crossings[k];
        let Some([Some(oi), Some(hi), u0, u1]) = self.find.get(k).copied() else { return };
        let h = 0.5 * inp.width_mm;
        let dil = h + inp.gap_mm.max(0.0) + inp.outline_mm.max(0.0);
        let over = simplify(&flatten(&inp.items[oi].path, OFFSET_TOL));
        let hid = simplify(&flatten(&inp.items[hi].path, OFFSET_TOL));
        if over.len() < 2 || hid.len() < 2 || h.is_nan() || h <= 0.0 {
            return;
        }
        let halo = stroke(&ov, &over, dil);
        // The under Ribbon through the Gap, continued past the halo along the
        // under Centreline (its UnderPieces; straight where there is none) so
        // that its edges, not its ends, meet the halo's boundary.
        let n_h = hid.len();
        let sin = libm::sin(c.angle_deg.to_radians()).abs().max(0.2);
        let ext = h / sin + 0.1;
        let sides: Vec<Vec<Point>> = [u0, u1]
            .into_iter()
            .flatten()
            .map(|i| simplify(&flatten(&inp.items[i].path, OFFSET_TOL)))
            .filter(|p| p.len() >= 2)
            .collect();
        let near_pt = |a: Point, b: Point| hyp(a - b) < 1e-6;
        // Before the Gap: the piece that ends where the Gap starts, walked back.
        let before = sides.iter().find(|p| near_pt(p[p.len() - 1], hid[0])).map(|p| {
            let mut v: Vec<Point> = p.iter().rev().copied().collect();
            v = walk(&v, ext);
            v.reverse();
            v
        });
        let after = sides.iter().find(|p| near_pt(p[0], hid[n_h - 1])).map(|p| walk(p, ext));
        let mut under_line = Vec::with_capacity(n_h + 8);
        match before {
            Some(v) => under_line.extend_from_slice(&v[..v.len() - 1]),
            None => under_line.push(hid[0] - unit(hid[1] - hid[0]) * ext),
        }
        under_line.extend_from_slice(&hid);
        match after {
            Some(v) => under_line.extend_from_slice(&v[1..]),
            None => under_line.push(hid[n_h - 1] + unit(hid[n_h - 1] - hid[n_h - 2]) * ext),
        }
        let under = stroke(&ov, &simplify(&under_line), h);
        let patch = ov.intersection(&halo, &under);
        self.seals.push(ov.intersection(&stroke(&ov, &over, dil + SEAL_MM), &under));
        let Some(pb) = patch.bounds() else { return };
        let near = Polys {
            polygons: (0..self.windows.len())
                .filter(|&j| self.wbox[j].overlaps(pb))
                .map(|j| self.windows.polygons[j].clone())
                .collect(),
        };
        let parts = ov.difference(&patch, &near);
        let max_area = parts.polygons.iter().map(Polygon::area).fold(0.0, f64::max);
        let mut u = unit(hid[n_h - 1] - hid[0]);
        if hyp(u) < 0.5 {
            u = Vec2::new(-c.over_tangent.y, c.over_tangent.x);
        }
        let d = if hyp(c.over_tangent) > 0.5 { unit(c.over_tangent) } else { Vec2::new(-u.y, u.x) };
        let prov = inp.items[hi].prov;
        let mut found: Vec<(f64, BridgeShape, Probe)> = parts
            .polygons
            .into_iter()
            .filter(|g| {
                let a = g.area();
                a >= 1e-4 && a >= 0.02 * max_area
            })
            .map(|g| {
                let m = measure(&g, &near, c.at, d);
                let s = (g.centroid() - c.at).dot(u);
                let b = BridgeShape { crossing: c.index, prov, polygon: g, min_width_mm: m.width, length_mm: m.length };
                (s, b, m.probe)
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, b, p) in found {
            self.bridges.push(b);
            self.probes.push(p);
        }
    }

    fn islands_step(&mut self) {
        let ov = self.ov;
        let mut parts = core::mem::take(&mut self.seals);
        parts.push(self.windows.clone());
        let solid = ov.union_all(&parts);
        let pieces = ov.difference(&Polys::from_rect(self.frame), &solid);
        let pieces = Polys { polygons: pieces.polygons.into_iter().filter(|g| g.area() >= MIN_PIECE_MM2).collect() };
        let boxes: Vec<Rect> = pieces.polygons.iter().map(|g| g.bounds().unwrap_or(Rect::ZERO)).collect();
        let f = self.frame;
        let e = 2.0 * ov.scale_mm;
        let borders: Vec<bool> = boxes
            .iter()
            .map(|b| {
                (b.x0 - f.x0).abs() < e || (b.y0 - f.y0).abs() < e || (f.x1 - b.x1).abs() < e || (f.y1 - b.y1).abs() < e
            })
            .collect();
        // Smallest pieces first: a probe usually lies in a small Region. A
        // piece's holes (the windows: thousands on a large Grid) are looked up
        // on a grid of their bounds rather than each tested per probe.
        let mut by_size: Vec<usize> = (0..pieces.len()).collect();
        by_size.sort_by(|&a, &b| (boxes[a].area()).total_cmp(&boxes[b].area()).then(a.cmp(&b)));
        let hole_grids: Vec<BoxGrid> = pieces
            .polygons
            .iter()
            .map(|g| BoxGrid::new(g.holes.iter().map(|h| contour_bounds(h).unwrap_or(Rect::ZERO)).collect()))
            .collect();
        let locate = |p: Point| {
            by_size
                .iter()
                .copied()
                .find(|&i| boxes[i].contains(p) && polygon_contains_indexed(&pieces.polygons[i], &hole_grids[i], p))
        };
        let mut edges = Vec::new();
        for (bi, pr) in self.probes.iter().enumerate() {
            let at = |a: f64| pr.p + pr.d * a;
            let side = |a: f64, sgn: f64| [0.01, 0.05, 0.2].iter().find_map(|e| locate(at(a + sgn * e)));
            if let (Some(a), Some(b)) = (side(pr.a_lo, -1.0), side(pr.a_hi, 1.0))
                && a != b
            {
                edges.push((a.min(b), a.max(b), bi));
            }
        }
        // Components across Bridges.
        let np = pieces.len();
        let mut uf = knotwork_core::UnionFind::new(np);
        for &(a, b, _) in &edges {
            uf.union(a, b);
        }
        let comp: Vec<usize> = (0..np).map(|i| uf.find(i)).collect();
        let mut comp_frame = alloc::vec![false; np];
        for i in 0..np {
            if borders[i] {
                comp_frame[comp[i]] = true;
            }
        }
        // Non-island material, for the nearest-point search.
        let mut grid = SegGrid::new(f);
        let any_island = (0..np).any(|i| !comp_frame[comp[i]]);
        for i in (0..np).filter(|&i| any_island && comp_frame[comp[i]]) {
            for c in pieces.polygons[i].contours() {
                grid.add_contour(c);
            }
        }
        let nodes: Vec<MaterialPiece> = (0..np)
            .map(|i| {
                let g = &pieces.polygons[i];
                let centroid = g.centroid();
                let touches_frame = comp_frame[comp[i]];
                let nearest_material = if touches_frame { centroid } else { grid.nearest_to(g).unwrap_or(centroid) };
                MaterialPiece {
                    polygon_idx: i,
                    area_mm2: g.area(),
                    centroid,
                    touches_frame,
                    nearest_material,
                    borders_frame: borders[i],
                    component: comp[i],
                }
            })
            .collect();
        let graph = IslandGraph { nodes, edges };
        let mut inner: alloc::collections::BTreeMap<usize, Vec<usize>> = alloc::collections::BTreeMap::new();
        for &(a, _, bi) in &graph.edges {
            if !graph.nodes[a].touches_frame {
                inner.entry(graph.nodes[a].component).or_default().push(bi);
            }
        }
        let islands = graph
            .islands()
            .into_iter()
            .map(|members| {
                let mut parts: Vec<Polys> = members.iter().map(|&i| pieces.polygons[i].clone().into()).collect();
                let comp = graph.nodes[members[0]].component;
                for &bi in inner.get(&comp).into_iter().flatten() {
                    parts.push(self.bridges[bi].polygon.clone().into());
                }
                ov.union_all(&parts)
            })
            .collect();
        self.map = Some(MaterialMap {
            frame: self.frame,
            windows: core::mem::take(&mut self.windows),
            window_prov: core::mem::take(&mut self.window_prov),
            bridges: core::mem::take(&mut self.bridges),
            pieces,
            graph,
            islands,
        });
    }
}

/// A butt-capped stroke of a polyline (a rectangle when it is straight).
fn stroke(ov: &IntOverlay, pts: &[Point], r: f64) -> Polys {
    if pts.len() == 2 {
        let d = unit(pts[1] - pts[0]);
        let m = Vec2::new(-d.y, d.x) * r;
        let mut c = alloc::vec![pts[0] + m, pts[1] + m, pts[1] - m, pts[0] - m];
        if contour_area(&c) < 0.0 {
            c.reverse();
        }
        return Polygon { outer: c, holes: Vec::new() }.into();
    }
    ov.stroke(pts, r)
}

/// What [`measure`] finds.
struct Measure {
    width: f64,
    length: f64,
    probe: Probe,
}

/// Where the line `{q : (q − x)·dir = v}` crosses the contours, as positions
/// along `along`, sorted.
fn cuts(cs: &[Vec<(f64, f64)>], v: f64, out: &mut Vec<f64>) {
    out.clear();
    for c in cs {
        let m = c.len();
        for j in 0..m {
            let (p, q) = (c[j], c[(j + 1) % m]);
            if (p.0 > v) != (q.0 > v) {
                out.push(p.1 + (v - p.0) * (q.1 - p.1) / (q.0 - p.0));
            }
        }
    }
    out.sort_by(f64::total_cmp);
}

/// Measures a Bridge in the frame of its Crossing `x`, with `d` the over
/// Centreline's direction and `m ⟂ d`. The Bridge is a strip along `d`
/// between the over window and the trimmed under body, ended by the under
/// Ribbon's edges, beyond which the material continues.
///
/// * width: the shortest chord along `m` whose both ends lie on a cut edge
///   (within 10 µm of a window in `near`), sampled every 0.1 mm along `d` —
///   chords ending on an under Ribbon edge are not necks and are skipped (when
///   none qualifies, the longest chord);
/// * length: the extent along `d`.
fn measure(g: &Polygon, near: &Polys, x: Point, d: Vec2) -> Measure {
    let m = Vec2::new(-d.y, d.x);
    // (a, b): a along d, b along m.
    let loc = |p: &Point| {
        let v = *p - x;
        (v.dot(d), v.dot(m))
    };
    let cs: Vec<Vec<(f64, f64)>> = g.contours().map(|c| c.iter().map(loc).collect()).collect();
    // Probe line through the centroid along d (cuts by b = const).
    let cen = g.centroid();
    let (ac, bc) = loc(&cen);
    let swapped: Vec<Vec<(f64, f64)>> = cs.iter().map(|c| c.iter().map(|&(a, b)| (b, a)).collect()).collect();
    let mut xs = Vec::new();
    cuts(&swapped, bc, &mut xs);
    let (a_lo, a_hi) = match (xs.first(), xs.last()) {
        (Some(lo), Some(hi)) => (*lo - ac, *hi - ac),
        _ => (0.0, 0.0),
    };
    let probe = Probe { p: cen, d, a_lo, a_hi };
    let (mut a0, mut a1) = (f64::INFINITY, f64::NEG_INFINITY);
    for &(a, _) in &cs[0] {
        a0 = a0.min(a);
        a1 = a1.max(a);
    }
    let length = a1 - a0;
    if length.is_nan() || length <= 0.0 {
        return Measure { width: 0.0, length: 0.0, probe };
    }
    // Window edges near the Bridge.
    let bb = g.bounds().unwrap_or(Rect::ZERO).inflate(0.05, 0.05);
    let mut edges: Vec<(Point, Point)> = Vec::new();
    for w in &near.polygons {
        for c in w.contours() {
            let k = c.len();
            for j in 0..k {
                let (p, q) = (c[j], c[(j + 1) % k]);
                if Rect::from_points(p, q).overlaps(bb) {
                    edges.push((p, q));
                }
            }
        }
    }
    let on_cut = |p: Point| edges.iter().any(|&(a, b)| project_to_segment(p, a, b).0 <= 0.01);
    let e = (0.5 * SAMPLE_MM).min(0.25 * length);
    let k = libm::ceil((length - 2.0 * e) / SAMPLE_MM).max(1.0) as usize;
    let (mut neck, mut longest) = (f64::INFINITY, 0.0f64);
    for i in 0..=k {
        let a = a0 + e + (length - 2.0 * e) * i as f64 / k as f64;
        cuts(&cs, a, &mut xs);
        for w in xs.as_chunks::<2>().0 {
            let chord = w[1] - w[0];
            longest = longest.max(chord);
            let at = |b: f64| x + d * a + m * b;
            if on_cut(at(w[0])) && on_cut(at(w[1])) {
                neck = neck.min(chord);
            }
        }
    }
    let width = if neck.is_finite() { neck } else { longest };
    Measure { width, length, probe }
}

fn dist_to_contour(p: Point, c: &[Point]) -> f64 {
    let m = c.len();
    (0..m).map(|j| project_to_segment(p, c[j], c[(j + 1) % m]).0).fold(f64::INFINITY, f64::min)
}

/// A uniform grid of segments for nearest-point queries. Not [`crate::grid::CellGrid`]:
/// this one is dense and anchored on the Frame, and its ring order (row-major
/// within a ring) decides which of two equidistant material edges an Island's
/// nearest point goes to — a tie that symmetric stencils do produce — so it
/// stays as it is rather than change those points.
struct SegGrid {
    origin: Point,
    cell: f64,
    nx: usize,
    ny: usize,
    cells: Vec<Vec<u32>>,
    segs: Vec<(Point, Point)>,
}

impl SegGrid {
    fn new(frame: Rect) -> SegGrid {
        let (w, h) = (frame.width().max(1e-3), frame.height().max(1e-3));
        let cell = libm::sqrt(w * h / 65536.0).max(0.5);
        let nx = (libm::ceil(w / cell) as usize).max(1);
        let ny = (libm::ceil(h / cell) as usize).max(1);
        SegGrid { origin: frame.origin(), cell, nx, ny, cells: alloc::vec![Vec::new(); nx * ny], segs: Vec::new() }
    }

    fn ix(&self, v: f64, o: f64, n: usize) -> usize {
        let i = libm::floor((v - o) / self.cell);
        if i < 0.0 { 0 } else { (i as usize).min(n - 1) }
    }

    fn add_contour(&mut self, c: &[Point]) {
        let m = c.len();
        for j in 0..m {
            let (a, b) = (c[j], c[(j + 1) % m]);
            let id = self.segs.len() as u32;
            self.segs.push((a, b));
            let (x0, x1) =
                (self.ix(a.x.min(b.x), self.origin.x, self.nx), self.ix(a.x.max(b.x), self.origin.x, self.nx));
            let (y0, y1) =
                (self.ix(a.y.min(b.y), self.origin.y, self.ny), self.ix(a.y.max(b.y), self.origin.y, self.ny));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.cells[y * self.nx + x].push(id);
                }
            }
        }
    }

    fn nearest(&self, p: Point) -> Option<(f64, Point)> {
        if self.segs.is_empty() {
            return None;
        }
        let (cx, cy) = (self.ix(p.x, self.origin.x, self.nx) as i64, self.ix(p.y, self.origin.y, self.ny) as i64);
        let mut best: Option<(f64, Point)> = None;
        let max_r = self.nx.max(self.ny) as i64;
        for r in 0..=max_r {
            if let Some((d, _)) = best
                && d < (r as f64 - 1.0) * self.cell
            {
                break;
            }
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    if (y - cy).abs() != r && (x - cx).abs() != r {
                        continue;
                    }
                    if x < 0 || y < 0 || x >= self.nx as i64 || y >= self.ny as i64 {
                        continue;
                    }
                    for &s in &self.cells[y as usize * self.nx + x as usize] {
                        let (a, b) = self.segs[s as usize];
                        let (d, q) = project_to_segment(p, a, b);
                        if best.is_none_or(|bb| d < bb.0) {
                            best = Some((d, q));
                        }
                    }
                }
            }
        }
        best
    }

    /// The point of the indexed segments nearest to the boundary of `g`
    /// (sampled every 0.1 mm).
    fn nearest_to(&self, g: &Polygon) -> Option<Point> {
        let mut best: Option<(f64, Point)> = None;
        for c in g.contours() {
            let m = c.len();
            for j in 0..m {
                let (a, b) = (c[j], c[(j + 1) % m]);
                let k = libm::ceil(hyp(b - a) / SAMPLE_MM).max(1.0) as usize;
                for i in 0..k {
                    if let Some(hit) = self.nearest(a.lerp(b, i as f64 / k as f64))
                        && best.is_none_or(|bb| hit.0 < bb.0)
                    {
                        best = Some(hit);
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
}

/// The stencil material of a True-mode Scene within `frame`:
/// windows, Bridges with their metrics, material pieces and the Island graph.
/// Errors with [`Error::NeedsTrueGeometry`] on a Painted Scene.
pub fn material_map(scene: &Scene, frame: Rect, tol: &Tolerances) -> Result<MaterialMap, Error> {
    if scene.detail != crate::ScreenDetail::Full || scene.mode != GeometryMode::True {
        return Err(Error::NeedsTrueGeometry);
    }
    let inp = Inputs::of(scene);
    Ok(StencilBuild::new(frame, tol).finish(&inp))
}

/// The Scene items, Bridge metrics and Island graph of a [`MaterialMap`] whose
/// items will follow `base_len` existing items (see [`stencil_scene`]).
pub(crate) fn scene_parts(map: &MaterialMap, base_len: usize) -> (Vec<SceneItem>, Vec<BridgeMetric>, IslandGraph) {
    let mut items = Vec::new();
    for (g, prov) in map.windows.polygons.iter().zip(&map.window_prov) {
        items.push(SceneItem { path: g.to_bezpath(), role: Role::Window, layer: Layer::Cut, prov: *prov, z: 0 });
    }
    let frame_idx = base_len + items.len();
    items.push(SceneItem {
        path: Polygon::from_rect(map.frame).to_bezpath(),
        role: Role::Frame,
        layer: Layer::Frame,
        prov: Provenance::default(),
        z: 0,
    });
    let mut island_idx = Vec::with_capacity(map.islands.len());
    for (i, p) in map.islands.iter().enumerate() {
        island_idx.push(base_len + items.len());
        let prov = Provenance { piece: i as u32, ..Provenance::default() };
        items.push(SceneItem { path: p.to_bezpath(), role: Role::Island, layer: Layer::Preview, prov, z: 0 });
    }
    // Bridge items in canonical order (under Strand, piece), metrics per Crossing.
    let mut order: Vec<usize> = (0..map.bridges.len()).collect();
    order.sort_by_key(|&i| (map.bridges[i].prov.strand, map.bridges[i].prov.piece, i));
    let mut bridge_idx = alloc::vec![0; map.bridges.len()];
    for i in order {
        let b = &map.bridges[i];
        bridge_idx[i] = base_len + items.len();
        items.push(SceneItem {
            path: b.polygon.to_bezpath(),
            role: Role::Bridge,
            layer: Layer::Preview,
            prov: b.prov,
            z: 1,
        });
    }
    let metrics = map
        .bridges
        .iter()
        .zip(&bridge_idx)
        .map(|(b, &idx)| BridgeMetric {
            crossing: b.crossing,
            min_width_mm: b.min_width_mm,
            length_mm: b.length_mm,
            polygon_idx: idx,
        })
        .collect();
    let mut graph = map.graph.clone();
    let mut of_node = alloc::vec![frame_idx; graph.nodes.len()];
    for (i, members) in map.graph.islands().iter().enumerate() {
        for &k in members {
            of_node[k] = island_idx[i];
        }
    }
    for (n, idx) in graph.nodes.iter_mut().zip(of_node) {
        n.polygon_idx = idx;
    }
    (items, metrics, graph)
}

/// A copy of a True-mode Scene with the stencil added, exactly
/// as [`crate::layout`] produces it for `LayoutOptions { frame_margin_mm:
/// Some(m), with_islands: true, .. }` on Cut stencil / Laser:
///
/// * `frame = bounds.inflate(m, m)`;
/// * items appended after the existing ones, in canonical order: one
///   `Window` per window (`Layer::Cut`, compound path, outer contours and
///   holes oriented oppositely — fill even-odd or non-zero), the `Frame`
///   rectangle (`Layer::Frame`), one `Island` per Island (`Layer::Preview`)
///   and one `Bridge` per Bridge (`Layer::Preview`, provenance of its under
///   Pass) — what render's Stencil preview draws;
/// * `bridges`: two [`BridgeMetric`]s per Crossing (Scene Crossing order),
///   `polygon_idx` = the index of its `Bridge` item;
/// * `islands`: the [`IslandGraph`]; a node's `polygon_idx` is the index of
///   its Island's `Island` item, or of the `Frame` item for material
///   connected to the Frame.
pub fn stencil_scene(scene: &Scene, frame_margin_mm: f64, tol: &Tolerances) -> Result<Scene, Error> {
    if !frame_margin_mm.is_finite() {
        return Err(Error::NonFinite);
    }
    let frame = scene.bounds.inflate(frame_margin_mm, frame_margin_mm);
    let map = material_map(scene, frame, tol)?;
    let (items, bridges, graph) = scene_parts(&map, scene.items.len());
    let mut out = scene.clone();
    out.frame = Some(frame);
    out.items.extend(items);
    out.bridges = bridges;
    out.islands = Some(graph);
    Ok(out)
}

/// The start of a polyline up to arc length `len` (all of it when shorter).
fn walk(p: &[Point], len: f64) -> Vec<Point> {
    let mut out = alloc::vec![p[0]];
    let mut left = len;
    for w in p.windows(2) {
        let l = hyp(w[1] - w[0]);
        if l >= left {
            out.push(w[0].lerp(w[1], if l > 0.0 { left / l } else { 0.0 }));
            return out;
        }
        left -= l;
        out.push(w[1]);
    }
    out
}
