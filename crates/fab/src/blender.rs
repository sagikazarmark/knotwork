//! Blender hand-off: a
//! Python script that rebuilds the Solid's lifted Centrelines in Blender as
//! Bézier curves with a round bevel of the section's width, at 1 Blender unit
//! = 1 mm (the scene's unit scale is set to 0.001, length unit millimetres).
//!
//! The curves are [`solid_curves`] — the middle of the section, on the
//! Solid's surface, in the mesh's coordinates — simplified within 5 µm and
//! given automatic handles. Run it with `blender --python FILE.py` (or open it
//! in Blender's Text Editor and press Run Script); it adds one collection
//! named after the design with one curve object per Strand piece.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use knotwork_geom::{Scene, format_number};

use crate::Error;
use crate::mesh::MeshMeta;
use crate::solid::{CrossSection, SolidCurve, SolidSpec, solid_curves};

/// The script body that builds the curves from `STRANDS`.
const BUILD_PY: &str = r#"

def build():
    scene = bpy.context.scene
    units = scene.unit_settings
    units.system = 'METRIC'
    units.scale_length = 0.001
    units.length_unit = 'MILLIMETERS'
    coll = bpy.data.collections.new(TITLE)
    scene.collection.children.link(coll)
    for name, cyclic, points in STRANDS:
        cu = bpy.data.curves.new(name, type='CURVE')
        cu.dimensions = '3D'
        cu.resolution_u = 8
        if hasattr(cu, 'bevel_mode'):
            cu.bevel_mode = 'ROUND'
        cu.bevel_depth = WIDTH_MM / 2
        cu.bevel_resolution = 6
        cu.use_fill_caps = True
        sp = cu.splines.new('BEZIER')
        sp.bezier_points.add(len(points) - 1)
        for bp, co in zip(sp.bezier_points, points):
            bp.co = co
            bp.handle_left_type = 'AUTO'
            bp.handle_right_type = 'AUTO'
        sp.use_cyclic_u = cyclic
        ob = bpy.data.objects.new(name, cu)
        coll.objects.link(ob)
    screen = bpy.context.screen
    for area in screen.areas if screen else []:
        if area.type == 'VIEW_3D':
            for space in area.spaces:
                if space.type == 'VIEW_3D':
                    space.clip_start = 0.01
                    space.clip_end = 10000.0


build()
"#;

/// Simplification tolerance of the hand-off curves, mm.
pub const BLENDER_TOL_MM: f64 = 0.005;

fn py_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Ramer–Douglas–Peucker in 3D.
fn simplify(pts: &[[f64; 3]], tol: f64, closed: bool) -> Vec<[f64; 3]> {
    fn rdp(p: &[[f64; 3]], tol: f64, keep: &mut [bool], a: usize, b: usize) {
        if b <= a + 1 {
            return;
        }
        let (pa, pb) = (p[a], p[b]);
        let d = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let (mut far, mut at) = (0.0, a);
        for (k, q) in p.iter().enumerate().take(b).skip(a + 1) {
            let v = [q[0] - pa[0], q[1] - pa[1], q[2] - pa[2]];
            let t = if l2 > 0.0 { ((v[0] * d[0] + v[1] * d[1] + v[2] * d[2]) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let e = [v[0] - t * d[0], v[1] - t * d[1], v[2] - t * d[2]];
            let dist = libm::sqrt(e[0] * e[0] + e[1] * e[1] + e[2] * e[2]);
            if dist > far {
                far = dist;
                at = k;
            }
        }
        if far > tol {
            keep[at] = true;
            rdp(p, tol, keep, a, at);
            rdp(p, tol, keep, at, b);
        }
    }
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let n = pts.len();
    let mut keep = alloc::vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    if closed {
        // Split the loop at its farthest point from the start too.
        keep[n / 2] = true;
        rdp(pts, tol, &mut keep, 0, n / 2);
        rdp(pts, tol, &mut keep, n / 2, n - 1);
    } else {
        rdp(pts, tol, &mut keep, 0, n - 1);
    }
    pts.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

/// The Blender script for a Solid's curves (see the module docs).
pub fn blender_script(scene: &Scene, spec: &SolidSpec, meta: &MeshMeta) -> Result<String, Error> {
    let curves = solid_curves(scene, spec)?;
    Ok(blender_script_for(&curves, scene.width_mm, spec, meta))
}

/// [`blender_script`] from already computed curves.
pub fn blender_script_for(curves: &[SolidCurve], width_mm: f64, spec: &SolidSpec, meta: &MeshMeta) -> String {
    let title = if meta.title.is_empty() { "knot" } else { meta.title.as_str() };
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# Knotwork {}: Blender hand-off (curves) for {}",
        env!("CARGO_PKG_VERSION"),
        title.replace('\n', " ")
    );
    s.push_str(
        "#\n\
# Run:   blender --python THIS_FILE.py\n\
#   or:  Blender > Scripting > Open > Run Script\n\
# Units: millimetres. The scene's unit scale is set to 0.001, so 1 Blender\n\
#        unit = 1 mm and the curves need no rescaling.\n\
# Adds one collection with one Bezier curve per Strand piece: the lifted\n\
# Centreline at the middle of the section, on the Solid's surface, with a\n\
# round bevel of the section's width. The printable mesh is the 3MF/STL/OBJ\n\
# export of the same Document.\n\
import bpy\n\n",
    );
    let _ = writeln!(s, "TITLE = {}", py_str(title));
    let _ = writeln!(s, "WIDTH_MM = {}", format_number(width_mm, 4));
    let _ = writeln!(s, "THICKNESS_MM = {}", format_number(spec.cross_section.thickness_mm(width_mm), 4));
    let _ = writeln!(s, "SECTION = {}", py_str(spec.cross_section.as_str()));
    let _ = writeln!(s, "WEAVE_HEIGHT_MM = {}", format_number(spec.weave_height(width_mm), 4));
    if !matches!(spec.cross_section, CrossSection::Round) {
        s.push_str("# The bevel is round; the exact section is in the mesh export.\n");
    }
    s.push_str("STRANDS = [\n");
    let mut count = alloc::collections::BTreeMap::<u32, u32>::new();
    for c in curves {
        let n = count.entry(c.strand).or_insert(0);
        *n += 1;
        let name = if curves.iter().filter(|d| d.strand == c.strand).count() > 1 {
            alloc::format!("Strand {} piece {}", c.strand + 1, n)
        } else {
            alloc::format!("Strand {}", c.strand + 1)
        };
        let mut pts = c.points.clone();
        if c.closed {
            pts.push(pts[0]);
        }
        let mut pts = simplify(&pts, BLENDER_TOL_MM, c.closed);
        if c.closed && pts.len() > 1 {
            pts.pop();
        }
        let _ = write!(s, "    ({}, {}, (", py_str(&name), if c.closed { "True" } else { "False" });
        for (k, p) in pts.iter().enumerate() {
            if k % 4 == 0 {
                s.push_str("\n        ");
            }
            let _ = write!(s, "({}, {}, {}), ", format_number(p[0], 4), format_number(p[1], 4), format_number(p[2], 4));
        }
        s.push_str("\n    )),\n");
    }
    s.push_str("]\n\n");
    s.push_str(BUILD_PY);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simplify_keeps_corners_and_drops_collinear_points() {
        let pts: Vec<[f64; 3]> = (0..11).map(|i| [f64::from(i), 0.0, 0.0]).chain([[10.0, 5.0, 0.0]]).collect();
        let s = simplify(&pts, 0.01, false);
        assert_eq!(s, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 5.0, 0.0]]);
        assert_eq!(py_str("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }
}
