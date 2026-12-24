//! Region fill geometry: the background between the Ribbons as fill polygons.
//!
//! The Regions are the bounding box minus the full, untrimmed Ribbons — each
//! Centreline stroked at `w/2`, united with the `RibbonBody` and `Glyph`
//! pieces so pointed Cusps stay pointed — without the outer component. Each
//! becomes one [`Role::RegionFill`] item whose `prov.piece` is the index of
//! the [`crate::RegionInfo`] whose representative point lies inside (Regions
//! without one are skipped: their parity is unknown).

use alloc::vec::Vec;

use kurbo::{BezPath, PathEl, Point, Rect};

use crate::grid::BoxGrid;
use crate::{Booleans, IntOverlay, Layer, Polys, Provenance, Role, Scene, SceneItem, Tolerances, flatten};

/// The Region fill items of a Scene, in polygon order (empty without Width).
pub fn region_fills(scene: &Scene) -> Vec<SceneItem> {
    let tol = Tolerances::default();
    let ov = IntOverlay::new(&tol);
    let r = 0.5 * scene.width_mm;
    if !(r.is_finite() && r > 0.0) {
        return Vec::new();
    }
    let mut parts: Vec<Polys> = Vec::new();
    for it in &scene.items {
        match it.role {
            Role::Centreline => {
                for sub in subpaths(&it.path) {
                    let closed = matches!(sub.elements().last(), Some(PathEl::ClosePath));
                    let mut pts = flatten(&sub, tol.flatten_mm);
                    if closed && pts.len() > 2 {
                        // Run past the seam so the butt caps overlap.
                        let p1 = pts[1];
                        pts.push(p1);
                    }
                    parts.push(ov.stroke(&pts, r));
                }
            }
            Role::RibbonBody | Role::Glyph => parts.push(Polys::from_path(&it.path, &tol)),
            _ => {}
        }
    }
    let ribbons = ov.union_all(&parts);
    let Some(b) = ribbons.bounds() else { return Vec::new() };
    let frame = b.inflate(2.0, 2.0);
    let bg = Polys::from_rect(frame).difference(&ribbons);
    let corner = Point::new(frame.x0 + 0.5, frame.y0 + 0.5);
    // The Regions' representative points on a grid: a background polygon
    // takes the first Region (in order) whose point lies inside it, found
    // among the points within its bounds rather than all of them.
    let points = BoxGrid::new(
        scene
            .regions
            .iter()
            .map(|ri| {
                if ri.outer {
                    Rect::new(f64::NAN, f64::NAN, f64::NAN, f64::NAN)
                } else {
                    Rect::from_points(ri.centroid, ri.centroid)
                }
            })
            .collect(),
    );
    let mut out = Vec::new();
    for g in bg.polygons {
        if g.contains(corner) || g.area() < 1e-6 {
            continue;
        }
        let Some(gb) = g.bounds() else { continue };
        let ri = points.overlapping(gb).into_iter().map(|i| &scene.regions[i]).find(|ri| g.contains(ri.centroid));
        let Some(ri) = ri else { continue };
        out.push(SceneItem {
            path: g.to_bezpath(),
            role: Role::RegionFill,
            layer: Layer::Regions,
            prov: Provenance { strand: None, crossing: None, pass: None, piece: ri.index },
            z: 0,
        });
    }
    out
}

/// `scene` with its [`region_fills`] added (any earlier ones replaced).
pub fn with_region_fills(mut scene: Scene) -> Scene {
    scene.items.retain(|i| i.role != Role::RegionFill);
    let fills = region_fills(&scene);
    scene.items.extend(fills);
    scene
}

fn subpaths(p: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    for el in p.elements() {
        if matches!(el, PathEl::MoveTo(_)) || out.is_empty() {
            out.push(BezPath::new());
        }
        if let Some(cur) = out.last_mut() {
            cur.push(*el);
        }
    }
    out.retain(|p| p.elements().len() > 1);
    out
}
