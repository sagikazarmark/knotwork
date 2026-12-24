//! Embedding: Scaffold vertices and edge sites in mm.

use alloc::vec::Vec;

use knotwork_core::{DartKey, Design, EdgeKey, Knot, Origin, PolarSource, Source, VertexKey};
use kurbo::{Point, Vec2};

use crate::Error;
use crate::geo::{hyp, unit};

/// Positions of a Knot's Scaffold in millimetres (+y down).
///
/// Grid Sources map doubled Grid coordinates by `cell_mm / 2`, so a cell centre
/// `(2c + 1, 2r + 1)` lands at `((c + ½)·cell, (r + ½)·cell)`; Free graphs keep
/// their positions as millimetres. Polar and lattice Sources scale the core's
/// abstract positions (a cell, ring or lattice edge is 2 units) the same way:
/// Polar crossings sit on the true arcs and radii (the polar Pivot,
/// not the chord midpoint) and a half-integer ring's hub lies at infinity;
/// tilted Grids are rotated 45° about the panel centre; triangular and
/// hexagonal lattices have edges one cell long.
#[derive(Clone, Debug, PartialEq)]
pub struct Embedding {
    /// Position of every Scaffold vertex.
    pub vertex_pos: Vec<Point>,
    /// The cell pitch (Grid) or the Style's cell (Free graphs).
    pub cell_mm: f64,
    /// Scale applied to the Scaffold's abstract coordinates.
    pub scale: f64,
    /// Geometric midpoint of every edge (on the bent curve for bent Free edges).
    pub edge_mid: Vec<Point>,
    /// The crossing site of every edge: the midpoint, slid along Free edges, or
    /// on a Grid along the cell edge ([`Self::grid_slide`]).
    pub edge_site: Vec<Point>,
    /// The Grid's crossings are slid off their Pivots: the Wall and
    /// corner anchors then follow them.
    pub grid_slide: bool,
    /// Length of every edge's chord.
    pub edge_len: Vec<f64>,
    /// Unit direction of every dart, leaving its vertex towards the edge.
    pub dart_dir: Vec<Vec2>,
    /// Unit chord direction of every dart (towards the far vertex).
    pub dart_along: Vec<Vec2>,
    /// Per vertex: true for a vertex at infinity (the hub of a half-integer Polar
    /// ring), whose corners are the outer turning points and get no virtual bounces.
    pub at_infinity: Vec<bool>,
    /// Per edge: the crossing angle (degrees, to the edge) at which strands run
    /// straight through consecutive crossings — `(180° − corner)/2`: 45° on square
    /// cells, 60° on the triangular lattice, 30° on the honeycomb, `atan(h/w)` on a
    /// Polar cell `w` wide and `h` tall. The Style's angle is applied as an offset
    /// from 45°.
    pub natural_angle_deg: Vec<f64>,
}

/// The nearest a Grid crossing can be slid to a corner Dot, as a fraction of
/// the cell edge.
pub const GRID_SLIDE_MIN: f64 = 0.2;

/// Resumable default Grid embedding. Other constructors keep `embed` as their
/// reference path. Each edge uses exactly its arithmetic, including the quad
/// midpoint (rather than an algebraically equivalent midpoint shortcut).
pub(crate) struct GridEmbedBuild {
    next: usize,
    edges: bool,
}

impl GridEmbedBuild {
    pub(crate) fn new(cell_mm: f64) -> (Self, Embedding) {
        (
            Self { next: 0, edges: false },
            Embedding {
                vertex_pos: Vec::new(),
                cell_mm,
                scale: cell_mm / 2.0,
                edge_mid: Vec::new(),
                edge_site: Vec::new(),
                grid_slide: false,
                edge_len: Vec::new(),
                dart_dir: Vec::new(),
                dart_along: Vec::new(),
                at_infinity: Vec::new(),
                natural_angle_deg: Vec::new(),
            },
        )
    }

    pub(crate) fn step(&mut self, knot: &Knot, out: &mut Embedding, budget: usize) -> Result<bool, Error> {
        let sc = knot.scaffold();
        let count = if self.edges { sc.edge_count() } else { sc.vertex_count() };
        let end = self.next.saturating_add(budget.max(1)).min(count);
        for i in self.next..end {
            if !self.edges {
                let v = VertexKey(i as u32);
                let p = sc.vertex_pos(v);
                out.vertex_pos.push(Point::new(p[0] * out.scale, p[1] * out.scale));
                out.at_infinity.push(sc.outer_vertex() == Some(v));
            } else {
                let e = EdgeKey(i as u32);
                let (a, b) = sc.edge_endpoints(e);
                if a == b {
                    return Err(Error::Unsupported("loop edges"));
                }
                let (pa, pb) = (out.vertex_pos[a.0 as usize], out.vertex_pos[b.0 as usize]);
                let chord = pb - pa;
                let len = hyp(chord);
                if len.is_nan() || len <= 1e-9 {
                    return Err(Error::DegenerateEdge(e.0));
                }
                let mid = pa.midpoint(pb);
                let ctrl = Point::new(mid.x - chord.y * 0.0 / 4.0, mid.y + chord.x * 0.0 / 4.0);
                let site = Point::new(
                    0.5 * 0.5 * pa.x + 2.0 * 0.5 * 0.5 * ctrl.x + 0.5 * 0.5 * pb.x,
                    0.5 * 0.5 * pa.y + 2.0 * 0.5 * 0.5 * ctrl.y + 0.5 * 0.5 * pb.y,
                );
                out.edge_mid.push(site);
                out.edge_site.push(site);
                out.edge_len.push(len);
                out.dart_dir.extend([unit(ctrl - pa), unit(ctrl - pb)]);
                let along = unit(chord);
                out.dart_along.extend([along, -along]);
                out.natural_angle_deg.push(45.0);
            }
        }
        self.next = end;
        if end == count {
            if self.edges {
                return Ok(true);
            }
            self.edges = true;
            self.next = 0;
        }
        Ok(false)
    }
}

/// Embeds the Scaffold of `knot` (built from `design`) in mm.
///
/// `slide` places crossings: along Free-graph edges, 0..1 from the
/// edge's first vertex; on a Grid, along the cell edge from its corner Dot of
/// even parity (`column + row` even — the centre of a 2×2) to the odd one, so
/// that below 0.5 the holes round the even Dots shrink and the lobes round the
/// odd ones grow (the proportion of a carved Solomon's knot) and above 0.5 the
/// reverse; an open border's run-offs stay on their Pivots. Other Sources
/// always use the midpoint.
pub fn embed(design: &Design, knot: &Knot, cell_mm: f64, slide: f64) -> Result<Embedding, Error> {
    let sc = knot.scaffold();
    let (scale, grid) = match &design.source {
        Source::Free(_) => (1.0, false),
        _ => (cell_mm / 2.0, true),
    };
    let polar = design.as_polar();
    let mut at_infinity = alloc::vec![false; sc.vertex_count()];
    if let Some(v) = sc.outer_vertex() {
        at_infinity[v.0 as usize] = true;
    }
    let mut vertex_pos: Vec<Point> = sc
        .vertices()
        .map(|v| {
            let p = sc.vertex_pos(v);
            Point::new(p[0] * scale, p[1] * scale)
        })
        .collect();
    if let (Some(p), Some(v)) = (polar, sc.outer_vertex()) {
        // A representative point of the hub's Region: on the outer boundary.
        let q = p.point(0.0, f64::from(2 * p.cell_rings() - 1));
        vertex_pos[v.0 as usize] = Point::new(q[0] * scale, q[1] * scale);
    }
    let grid_slide = matches!(design.source, Source::Grid(_)) && slide.is_finite() && (slide - 0.5).abs() > 1e-9;
    let grid_t = slide.clamp(GRID_SLIDE_MIN, 1.0 - GRID_SLIDE_MIN);
    let slide = if grid || !slide.is_finite() { 0.5 } else { slide.clamp(0.05, 0.95) };
    let ne = sc.edge_count();
    let mut edge_mid = Vec::with_capacity(ne);
    let mut edge_site = Vec::with_capacity(ne);
    let mut edge_len = Vec::with_capacity(ne);
    let mut dart_dir = Vec::with_capacity(2 * ne);
    let mut dart_along = Vec::with_capacity(2 * ne);
    for e in sc.edges() {
        let (a, b) = sc.edge_endpoints(e);
        if a == b {
            return Err(Error::Unsupported("loop edges"));
        }
        let (pa, pb) = (vertex_pos[a.0 as usize], vertex_pos[b.0 as usize]);
        if let Some(p) = polar
            && let Some(f) =
                polar_edge(p, sc.edge_origin(e), at_infinity[a.0 as usize], at_infinity[b.0 as usize], scale)
        {
            edge_mid.push(f.site);
            edge_site.push(f.site);
            edge_len.push(f.len);
            dart_dir.push(f.along);
            dart_dir.push(-f.along);
            dart_along.push(f.along);
            dart_along.push(-f.along);
            continue;
        }
        let chord = pb - pa;
        let len = hyp(chord);
        if len.is_nan() || len <= 1e-9 {
            return Err(Error::DegenerateEdge(e.0));
        }
        let bend = match (sc.edge_origin(e), &design.source) {
            (Origin::FreeEdge(id), Source::Free(g)) => {
                g.edges.get(&id).map_or(0.0, |fe| f64::from(fe.bend.clamp(-1, 1)))
            }
            _ => 0.0,
        };
        let mid = match (polar, sc.edge_origin(e)) {
            // Polar crossings sit on the arc (tangential edges) or the ring boundary
            // (radial edges), where the chord direction is the curve's tangent.
            (Some(p), Origin::Pivot(q)) => {
                let s = p.point(f64::from(q.x), f64::from(q.y));
                Point::new(s[0] * scale, s[1] * scale)
            }
            _ => pa.midpoint(pb),
        };
        // Matches the core's control point for bent Free edges.
        let ctrl = Point::new(mid.x - chord.y * bend / 4.0, mid.y + chord.x * bend / 4.0);
        let quad = |t: f64| {
            let u = 1.0 - t;
            Point::new(
                u * u * pa.x + 2.0 * t * u * ctrl.x + t * t * pb.x,
                u * u * pa.y + 2.0 * t * u * ctrl.y + t * t * pb.y,
            )
        };
        edge_mid.push(quad(0.5));
        let site = match sc.edge_origin(e) {
            Origin::Pivot(p) if grid_slide && !sc.is_stub(e) => {
                // The cell edge runs along the Pivot's odd axis between two corner
                // Dots of opposite parity; the crossing sits `grid_t` of the way
                // from the even one to the odd one.
                let (c0, c1) = if p.x.rem_euclid(2) != 0 {
                    (((p.x - 1) / 2, p.y / 2), ((p.x + 1) / 2, p.y / 2))
                } else {
                    ((p.x / 2, (p.y - 1) / 2), (p.x / 2, (p.y + 1) / 2))
                };
                let (even, odd) = if (c0.0 + c0.1).rem_euclid(2) == 0 { (c0, c1) } else { (c1, c0) };
                let at = |c: (i32, i32)| Point::new(f64::from(c.0) * cell_mm, f64::from(c.1) * cell_mm);
                at(even).lerp(at(odd), grid_t)
            }
            _ => quad(slide),
        };
        edge_site.push(site);
        edge_len.push(len);
        let along = unit(chord);
        dart_dir.push(unit(ctrl - pa));
        dart_dir.push(unit(ctrl - pb));
        dart_along.push(along);
        dart_along.push(-along);
    }
    let border = design.as_border().and_then(|b| b.layout(design).ok());
    let natural_angle_deg = sc.edges().map(|e| natural_angle(design, border.as_ref(), sc.edge_origin(e))).collect();
    Ok(Embedding {
        vertex_pos,
        cell_mm,
        scale,
        edge_mid,
        edge_site,
        grid_slide,
        edge_len,
        dart_dir,
        dart_along,
        at_infinity,
        natural_angle_deg,
    })
}

/// The natural crossing angle of an edge (see [`Embedding::natural_angle_deg`]).
fn natural_angle(design: &Design, border: Option<&knotwork_core::BorderLayout>, o: Origin) -> f64 {
    match &design.source {
        // A Border cell is `cell_length` along the path and one cell across: the
        // strands run straight through when they meet the edge at atan(across / along).
        Source::Border(_) => {
            let (Some(lay), Origin::Pivot(q)) = (border, o) else { return 45.0 };
            let w = lay.cell_length(0.5 * f64::from(q.x));
            let a = if q.joins_horizontal_neighbours() { libm::atan2(1.0, w) } else { libm::atan2(w, 1.0) };
            a.to_degrees().clamp(25.0, 65.0)
        }
        Source::Lattice(l) => match l.lattice {
            knotwork_core::LatticeKind::Tri => 60.0,
            knotwork_core::LatticeKind::Hex => 30.0,
            _ => 45.0,
        },
        Source::Polar(p) => {
            let Origin::Pivot(q) = o else { return 45.0 };
            let y = f64::from(q.y);
            let mut sectors = f64::from(p.sectors);
            if let (knotwork_core::PolarKind::Rosette { k }, 1) = (p.kind, q.y) {
                sectors = f64::from(k);
            }
            // The cell around the crossing: w along the ring, h across it.
            let w = p.radius(y) * core::f64::consts::TAU / sectors;
            let h = p.radius(y + 1.0) - p.radius((y - 1.0).max(0.0));
            if w <= 0.0 || h <= 0.0 {
                return 45.0;
            }
            let a = if q.joins_horizontal_neighbours() { libm::atan2(h, w) } else { libm::atan2(w, h) };
            a.to_degrees().clamp(25.0, 65.0)
        }
        _ => 45.0,
    }
}

struct PolarEdge {
    site: Point,
    len: f64,
    along: Vec2,
}

/// The frame of an edge to a vertex at infinity: its site on the ring boundary,
/// running radially outwards from the cell (A end) towards the hub (B end), one
/// ring long.
fn polar_edge(p: &PolarSource, o: Origin, a_inf: bool, b_inf: bool, scale: f64) -> Option<PolarEdge> {
    let Origin::Pivot(q) = o else { return None };
    if !(a_inf || b_inf) {
        return None;
    }
    let s = p.point(f64::from(q.x), f64::from(q.y));
    let t = p.angle(f64::from(q.x));
    let out = Vec2::new(libm::cos(t), -libm::sin(t));
    Some(PolarEdge {
        site: Point::new(s[0] * scale, s[1] * scale),
        len: 2.0 * scale,
        along: if b_inf { out } else { -out },
    })
}

impl Embedding {
    pub(crate) fn pos(&self, v: VertexKey) -> Point {
        self.vertex_pos[v.0 as usize]
    }
    pub(crate) fn dir(&self, d: DartKey) -> Vec2 {
        self.dart_dir[d.0 as usize]
    }
    pub(crate) fn along(&self, d: DartKey) -> Vec2 {
        self.dart_along[d.0 as usize]
    }
    pub(crate) fn len(&self, e: EdgeKey) -> f64 {
        self.edge_len[e.0 as usize]
    }
    pub(crate) fn mid(&self, e: EdgeKey) -> Point {
        self.edge_mid[e.0 as usize]
    }
    pub(crate) fn site(&self, e: EdgeKey) -> Point {
        self.edge_site[e.0 as usize]
    }
}
