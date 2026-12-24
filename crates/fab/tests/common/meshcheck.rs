//! An independent manifold checker for written meshes: it reads
//! the bytes (binary STL welded by exact position, or the 3MF model XML) and
//! checks closure, orientation and volume with its own data structures, so it
//! shares nothing with `knotwork_fab::manifold_check`.
#![allow(dead_code)]

use std::collections::HashMap;

/// What the checker found.
#[derive(Debug, Default)]
pub struct Check {
    pub vertices: usize,
    pub triangles: usize,
    /// Every undirected edge is used by exactly two triangles.
    pub closed: bool,
    /// The two uses of every edge run opposite ways.
    pub oriented: bool,
    /// STL: every stored normal points the way the winding does.
    pub normals_agree: bool,
    /// Signed volume, mm³.
    pub volume: f64,
    /// Connected components (by shared vertices).
    pub shells: usize,
    /// Bounding box.
    pub min: [f64; 3],
    pub max: [f64; 3],
}

fn analyse(verts: &[[f64; 3]], tris: &[[usize; 3]]) -> Check {
    let mut edges: HashMap<(usize, usize), (u32, u32)> = HashMap::new();
    let mut volume = 0.0;
    for t in tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let e = edges.entry((a.min(b), a.max(b))).or_default();
            if a < b {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
        }
        let [p, q, r] = [verts[t[0]], verts[t[1]], verts[t[2]]];
        volume += (p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0])
            + p[2] * (q[0] * r[1] - q[1] * r[0]))
            / 6.0;
    }
    let closed = edges.values().all(|&(f, b)| f + b == 2);
    let oriented = edges.values().all(|&(f, b)| f == 1 && b == 1);
    // Components.
    let mut parent: Vec<usize> = (0..verts.len()).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for t in tris {
        for k in 1..3 {
            let (a, b) = (root(&mut parent, t[0]), root(&mut parent, t[k]));
            parent[a.max(b)] = a.min(b);
        }
    }
    let mut used = vec![false; verts.len()];
    for t in tris {
        for &i in t {
            used[i] = true;
        }
    }
    let shells = (0..verts.len()).filter(|&i| used[i] && root(&mut parent, i) == i).count();
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for v in verts {
        for k in 0..3 {
            min[k] = min[k].min(v[k]);
            max[k] = max[k].max(v[k]);
        }
    }
    Check {
        vertices: verts.len(),
        triangles: tris.len(),
        closed,
        oriented,
        normals_agree: true,
        volume,
        shells,
        min,
        max,
    }
}

/// Checks a binary STL, welding vertices by their exact `f32` bits.
pub fn check_stl(bytes: &[u8]) -> Check {
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 84 + 50 * n, "STL length");
    let f = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
    let mut index: HashMap<[u32; 3], usize> = HashMap::new();
    let mut verts: Vec<[f64; 3]> = Vec::new();
    let mut tris = Vec::with_capacity(n);
    let mut normals_agree = true;
    for i in 0..n {
        let o = 84 + 50 * i;
        let normal = [f(o), f(o + 4), f(o + 8)];
        let mut t = [0usize; 3];
        let mut p = [[0f64; 3]; 3];
        for k in 0..3 {
            let v = [f(o + 12 + 12 * k), f(o + 16 + 12 * k), f(o + 20 + 12 * k)];
            p[k] = v.map(f64::from);
            let key = v.map(f32::to_bits);
            t[k] = *index.entry(key).or_insert_with(|| {
                verts.push(v.map(f64::from));
                verts.len() - 1
            });
        }
        let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let w = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let c = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        let d = c[0] * f64::from(normal[0]) + c[1] * f64::from(normal[1]) + c[2] * f64::from(normal[2]);
        if d < 0.0 {
            normals_agree = false;
        }
        tris.push(t);
    }
    Check { normals_agree, ..analyse(&verts, &tris) }
}

/// Checks the mesh of a 3MF package (stored ZIP) through its model XML.
pub fn check_3mf(bytes: &[u8]) -> Check {
    let parts = knotwork_fab::read_stored_zip(bytes).expect("stored zip");
    let model = parts.iter().find(|(n, _)| n == "3D/3dmodel.model").expect("model part");
    let text = std::str::from_utf8(&model.1).unwrap();
    let doc = roxmltree::Document::parse(text).unwrap();
    assert_eq!(doc.root_element().attribute("unit"), Some("millimeter"));
    let num = |n: &roxmltree::Node, a: &str| n.attribute(a).unwrap().parse::<f64>().unwrap();
    let verts: Vec<[f64; 3]> = doc
        .descendants()
        .filter(|n| n.has_tag_name("vertex"))
        .map(|n| [num(&n, "x"), num(&n, "y"), num(&n, "z")])
        .collect();
    let tris: Vec<[usize; 3]> = doc
        .descendants()
        .filter(|n| n.has_tag_name("triangle"))
        .map(|n| ["v1", "v2", "v3"].map(|a| n.attribute(a).unwrap().parse::<usize>().unwrap()))
        .collect();
    assert!(tris.iter().flatten().all(|&i| i < verts.len()));
    analyse(&verts, &tris)
}
