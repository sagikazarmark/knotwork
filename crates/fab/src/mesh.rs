//! Triangle meshes for the Solid Purpose: the [`Mesh`]
//! type, [`manifold_check`] and, behind the `mesh` feature, the binary STL
//! and OBJ writers ([`mesh_stl`], [`mesh_obj`]; 3MF is `mesh_3mf`).
//!
//! Vertices are millimetres on a 0.1 µm grid ([`MESH_DECIMALS`]; other output
//! rounds to 3 decimals), so what [`manifold_check`] measures is what the
//! writers emit; degeneracy is decided exactly on the integer grid.

use alloc::vec::Vec;

/// An opaque embedding payload (from `knotwork-format`): the Document's bytes and
/// their MIME type, stored where the format allows (3MF: a MustPreserve part).
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddingPayload {
    /// The bytes.
    pub bytes: Vec<u8>,
    /// MIME type (`application/json`).
    pub mime: alloc::string::String,
}

/// Metadata of a mesh file (3MF Title, Designer, Description,
/// CreationDate, Application, vendor metadata under `knot:`; the OBJ object
/// name is the title).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MeshMeta {
    /// `Title` (and the object's name).
    pub title: alloc::string::String,
    /// `Designer`.
    pub designer: Option<alloc::string::String>,
    /// `Description`.
    pub description: Option<alloc::string::String>,
    /// `CreationDate` (`YYYY-MM-DD`), only when the caller supplies it (fab
    /// has no clock).
    pub creation_date: Option<alloc::string::String>,
    /// `Application`; `None` = `Knotwork {version}`.
    pub application: Option<alloc::string::String>,
    /// Vendor metadata, written as `knot:{name}` in this order.
    pub vendor: Vec<(alloc::string::String, alloc::string::String)>,
}

/// A closed triangle mesh in millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    /// Vertex positions, mm, rounded to 0.1 µm.
    pub vertices: Vec<[f64; 3]>,
    /// Triangles as vertex indices, counter-clockwise seen from outside.
    pub triangles: Vec<[u32; 3]>,
    /// Enclosed volume, mm³ (signed; positive for outward normals).
    pub volume_mm3: f64,
    /// Bounding box `[min, max]`, mm.
    pub bbox: [[f64; 3]; 2],
    /// The [`manifold_check`] of this mesh.
    pub manifold: ManifoldReport,
}

/// What [`manifold_check`] found (C13).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ManifoldReport {
    /// Edges not shared by exactly two triangles (boundary or fins).
    pub edges_non_2: u32,
    /// Edges shared by two triangles that run the same way (inconsistent orientation).
    pub inconsistent: u32,
    /// Vertices whose triangles do not form one fan (pinches, bow-ties).
    pub nonmanifold_vertices: u32,
    /// Triangles with a repeated vertex or zero area on the 0.1 µm grid.
    pub degenerate: u32,
    /// Distinct vertices at the same position (a touching surface).
    pub coincident_vertices: u32,
    /// Connected shells.
    pub shells: u32,
    /// The signed volume is negative (normals point inward).
    pub inward: bool,
    /// Signed volume, mm³.
    pub volume_mm3: f64,
    /// Every check passed and the volume is positive.
    pub ok: bool,
}

/// Decimals of every mesh coordinate (0.1 µm): finer than the usual 3 because a
/// steep wall (a weave height over a tenth of a millimetre) turns a 0.5 µm
/// rounding into a fold of several µm.
pub const MESH_DECIMALS: u8 = 4;
const MESH_SCALE: f64 = 10_000.0;

/// Rounds to the 0.1 µm mesh grid.
pub(crate) fn round_um(v: f64) -> f64 {
    libm::round(v * MESH_SCALE) / MESH_SCALE
}

impl Mesh {
    /// A mesh from rounded vertices and triangles; volume, bounds and the
    /// manifold report are computed. Vertices are rounded to 0.1 µm here.
    pub fn new(vertices: Vec<[f64; 3]>, triangles: Vec<[u32; 3]>) -> Mesh {
        let vertices: Vec<[f64; 3]> =
            vertices.into_iter().map(|v| [round_um(v[0]), round_um(v[1]), round_um(v[2])]).collect();
        let mut bbox = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        for v in &vertices {
            for k in 0..3 {
                bbox[0][k] = bbox[0][k].min(v[k]);
                bbox[1][k] = bbox[1][k].max(v[k]);
            }
        }
        if vertices.is_empty() {
            bbox = [[0.0; 3]; 2];
        }
        let mut m = Mesh { vertices, triangles, volume_mm3: 0.0, bbox, manifold: ManifoldReport::default() };
        m.manifold = manifold_check(&m);
        m.volume_mm3 = m.manifold.volume_mm3;
        m
    }

    /// Reverses every triangle (flips the normals).
    pub fn flipped(mut self) -> Mesh {
        for t in &mut self.triangles {
            t.swap(1, 2);
        }
        self.manifold = manifold_check(&self);
        self.volume_mm3 = self.manifold.volume_mm3;
        self
    }

    /// Surface area, mm².
    pub fn area_mm2(&self) -> f64 {
        self.triangles.iter().map(|t| 0.5 * norm(self.cross(t))).sum()
    }

    /// The (unnormalised) normal `(b − a) × (c − a)` of a triangle.
    pub fn cross(&self, t: &[u32; 3]) -> [f64; 3] {
        let [a, b, c] = t.map(|i| self.vertices[i as usize]);
        cross(sub(b, a), sub(c, a))
    }

    /// Unit normal of a triangle (zero for a degenerate one).
    pub fn normal(&self, t: &[u32; 3]) -> [f64; 3] {
        let n = self.cross(t);
        let l = norm(n);
        if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0; 3] }
    }
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn norm(a: [f64; 3]) -> f64 {
    libm::sqrt(dot(a, a))
}

/// Integer µm coordinates of a rounded vertex.
fn grid(v: [f64; 3]) -> [i64; 3] {
    v.map(|c| libm::round(c * MESH_SCALE) as i64)
}

/// Checks a mesh: every edge shared by exactly
/// two triangles running opposite ways (closed, consistently oriented), every
/// vertex a single fan, no degenerate triangle, no two vertices at one
/// position, and a positive signed volume (outward normals). `ok` needs all
/// of them; the number of shells is reported, not judged.
pub fn manifold_check(mesh: &Mesh) -> ManifoldReport {
    let tris = &mesh.triangles;
    let nv = mesh.vertices.len();
    let mut r = ManifoldReport::default();
    if tris.iter().any(|t| t.iter().any(|&i| i as usize >= nv)) {
        r.degenerate = tris.len() as u32;
        return r;
    }
    // Edges: (undirected key, forward?) sorted.
    let mut edges: Vec<(u64, bool)> = Vec::with_capacity(tris.len() * 3);
    let mut volume = 0.0;
    for t in tris {
        let [a, b, c] = *t;
        if a == b || b == c || c == a {
            r.degenerate += 1;
        } else {
            let [pa, pb, pc] = t.map(|i| grid(mesh.vertices[i as usize]));
            let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]].map(i128::from);
            let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]].map(i128::from);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            if n == [0, 0, 0] {
                r.degenerate += 1;
            }
        }
        let [pa, pb, pc] = t.map(|i| mesh.vertices[i as usize]);
        volume += dot(pa, cross(pb, pc)) / 6.0;
        for (x, y) in [(a, b), (b, c), (c, a)] {
            let (lo, hi) = if x < y { (x, y) } else { (y, x) };
            edges.push(((u64::from(lo) << 32) | u64::from(hi), x < y));
        }
    }
    edges.sort_unstable();
    let mut i = 0;
    while i < edges.len() {
        let mut j = i;
        let mut fwd = 0;
        while j < edges.len() && edges[j].0 == edges[i].0 {
            fwd += usize::from(edges[j].1);
            j += 1;
        }
        let n = j - i;
        if n != 2 {
            r.edges_non_2 += 1;
        } else if fwd != 1 {
            r.inconsistent += 1;
        }
        i = j;
    }
    // Vertex fans: the opposite edges of a vertex's triangles form one cycle.
    let mut link: Vec<(u32, u32, u32)> = Vec::with_capacity(tris.len() * 3);
    for &[a, b, c] in tris {
        link.push((a, b, c));
        link.push((b, c, a));
        link.push((c, a, b));
    }
    link.sort_unstable();
    let mut i = 0;
    while i < link.len() {
        let mut j = i;
        while j < link.len() && link[j].0 == link[i].0 {
            j += 1;
        }
        let fan = &link[i..j];
        // Follow b → c from the first entry.
        let mut cur = fan[0].1;
        let mut steps = 0;
        let mut ok = true;
        loop {
            let Some(next) = fan.iter().find(|e| e.1 == cur) else {
                ok = false;
                break;
            };
            cur = next.2;
            steps += 1;
            if cur == fan[0].1 || steps > fan.len() {
                break;
            }
        }
        if !ok || steps != fan.len() || cur != fan[0].1 {
            r.nonmanifold_vertices += 1;
        }
        i = j;
    }
    // Coincident vertices.
    let mut pos: Vec<([i64; 3], u32)> = Vec::new();
    let mut used = alloc::vec![false; nv];
    for t in tris {
        for &k in t {
            used[k as usize] = true;
        }
    }
    for (k, v) in mesh.vertices.iter().enumerate() {
        if used[k] {
            pos.push((grid(*v), k as u32));
        }
    }
    pos.sort_unstable();
    r.coincident_vertices = pos.windows(2).filter(|w| w[0].0 == w[1].0).count() as u32;
    // Shells: union-find over vertices along edges.
    let mut uf = knotwork_core::UnionFind::new(nv);
    for &[a, b, c] in tris {
        uf.union(a as usize, b as usize);
        uf.union(a as usize, c as usize);
    }
    r.shells = (0..nv).filter(|&k| used[k] && uf.find(k) == k).count() as u32;
    r.volume_mm3 = volume;
    r.inward = volume < 0.0;
    r.ok = !tris.is_empty()
        && r.edges_non_2 == 0
        && r.inconsistent == 0
        && r.nonmanifold_vertices == 0
        && r.degenerate == 0
        && r.coincident_vertices == 0
        && volume > 0.0;
    r
}

/// Binary STL (secondary export; STL carries no units — the numbers
/// are mm, see note `fab-note-stl-units`). An 80-byte header naming Knotwork and
/// the unit, the triangle count, then per triangle its unit normal and three
/// vertices as little-endian `f32`, attribute 0.
#[cfg(feature = "mesh")]
pub fn mesh_stl(mesh: &Mesh) -> Vec<u8> {
    let mut out = Vec::with_capacity(84 + 50 * mesh.triangles.len());
    let mut header = [b' '; 80];
    let text = alloc::format!("Knotwork {} binary STL, units mm", env!("CARGO_PKG_VERSION"));
    let n = text.len().min(80);
    header[..n].copy_from_slice(&text.as_bytes()[..n]);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(mesh.triangles.len() as u32).to_le_bytes());
    for t in &mesh.triangles {
        for c in mesh.normal(t) {
            out.extend_from_slice(&(c as f32).to_le_bytes());
        }
        for &i in t {
            for c in mesh.vertices[i as usize] {
                out.extend_from_slice(&(c as f32).to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

/// Wavefront OBJ with a `# units mm` comment: `v x y z` per vertex
/// at 1 µm, then `f a b c` (1-based), one object named `name`.
#[cfg(feature = "mesh")]
pub fn mesh_obj(mesh: &Mesh, name: &str) -> Vec<u8> {
    use core::fmt::Write;
    use knotwork_geom::format_number;
    let mut s = alloc::string::String::with_capacity(32 * (mesh.vertices.len() + mesh.triangles.len()) + 128);
    let _ = writeln!(s, "# Knotwork {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(s, "# units mm");
    let _ = writeln!(s, "# {} vertices, {} triangles", mesh.vertices.len(), mesh.triangles.len());
    let clean: alloc::string::String =
        name.chars().map(|c| if c.is_whitespace() || c.is_control() { '_' } else { c }).collect();
    let _ = writeln!(s, "o {}", if clean.is_empty() { "knot" } else { &clean });
    for v in &mesh.vertices {
        let _ = writeln!(
            s,
            "v {} {} {}",
            format_number(v[0], MESH_DECIMALS),
            format_number(v[1], MESH_DECIMALS),
            format_number(v[2], MESH_DECIMALS)
        );
    }
    for t in &mesh.triangles {
        let _ = writeln!(s, "f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1);
    }
    s.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit cube, outward.
    pub(crate) fn cube() -> Mesh {
        let v = (0..8).map(|i| [f64::from(i & 1), f64::from((i >> 1) & 1), f64::from((i >> 2) & 1)]).collect();
        let t = alloc::vec![
            [0, 2, 1],
            [1, 2, 3],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 6, 3],
            [3, 6, 7],
            [0, 4, 2],
            [2, 4, 6],
            [1, 3, 5],
            [3, 7, 5],
        ];
        Mesh::new(v, t)
    }

    #[test]
    fn cube_is_manifold() {
        let c = cube();
        assert!(c.manifold.ok, "{:?}", c.manifold);
        assert!((c.volume_mm3 - 1.0).abs() < 1e-12);
        assert_eq!(c.manifold.shells, 1);
        assert!((c.area_mm2() - 6.0).abs() < 1e-12);
        let f = c.clone().flipped();
        assert!(f.manifold.inward && !f.manifold.ok);
        let mut open = c.clone();
        open.triangles.pop();
        let r = manifold_check(&open);
        assert_eq!(r.edges_non_2, 3);
        assert!(!r.ok);
        let mut bad = c;
        bad.triangles[0] = [0, 1, 2];
        let r = manifold_check(&bad);
        assert!(r.inconsistent > 0 && !r.ok);
    }
}
