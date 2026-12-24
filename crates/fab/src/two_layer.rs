//! Two-layer over/under stencil sets.
//!
//! The True Scene's `RibbonBody` pieces are split by Pass: every piece is
//! centred on one Crossing (geom cuts Strands at the inter-crossing
//! midpoints), so the *overs* stencil takes the pieces that pass over their
//! Crossing (and crossing-free Strands) and the *unders* stencil the pieces
//! that pass under it, Gap-trimmed. Wherever an over piece meets an under
//! piece of the same Strand (the straight join at an inter-crossing
//! midpoint), each piece is extended along its Centreline by half the overlap
//! — a tangent extension, a `w × overlap/2` rectangle on the join, so widths
//! stay exact — and the two windows overlap by exactly `overlap_mm` (default
//! 0.75). Both stencils share the Frame and identical registration marks.

use alloc::vec::Vec;

use knotwork_geom::kurbo::{PathSeg, Point};
use knotwork_geom::{Booleans, PassKind, Polygon, Polys, Provenance, Role, Scene, Tolerances};

use crate::Error;
use crate::material::Material;
use crate::profile::Profile;
use crate::settings::StencilSpec;
use crate::stencil::{
    BuildError, Island, StencilGeometry, analysed, cut_order, interior_point, ov, pencil_of, registration, touches,
};

type Key = (i64, i64, i64, i64);

fn k(p: Point) -> (i64, i64) {
    (libm::round(p.x * 1000.0) as i64, libm::round(p.y * 1000.0) as i64)
}

fn seg_key(a: Point, b: Point) -> Key {
    let (ka, kb) = (k(a), k(b));
    let (p, q) = if ka <= kb { (ka, kb) } else { (kb, ka) };
    (p.0, p.1, q.0, q.1)
}

struct Body {
    polys: Polys,
    prov: Provenance,
    over: bool,
}

/// The overs and unders stencils of a True-mode Scene.
pub fn two_layer(
    scene: &Scene,
    spec: &StencilSpec,
    material: &Material,
    profile: &Profile,
) -> Result<(StencilGeometry, StencilGeometry), Error> {
    two_layer_with(scene, spec, Some(material), profile)
}

pub(crate) fn two_layer_with(
    scene: &Scene,
    spec: &StencilSpec,
    material: Option<&Material>,
    profile: &Profile,
) -> Result<(StencilGeometry, StencilGeometry), Error> {
    let base = analysed(scene, spec)?;
    let base: &Scene = &base;
    let frame = base.frame.ok_or(Error::InvalidGeometry("no frame"))?;
    let tol = Tolerances::default();
    let ov = ov();
    let overlap = spec.two_layer.map_or(0.75, |t| t.overlap_mm);
    let half = if overlap.is_finite() { 0.5 * overlap.max(0.0) } else { 0.375 };
    let mut bodies: Vec<Body> = Vec::new();
    let mut segs: alloc::collections::BTreeMap<Key, Vec<(usize, Point, Point)>> = alloc::collections::BTreeMap::new();
    for it in base.items.iter().filter(|i| i.role == Role::RibbonBody) {
        let polys = Polys::from_path(&it.path, &tol);
        if polys.is_empty() {
            continue;
        }
        let idx = bodies.len();
        for s in it.path.segments() {
            if let PathSeg::Line(l) = s
                && (l.p1 - l.p0).hypot() > 1e-3
            {
                segs.entry(seg_key(l.p0, l.p1)).or_default().push((idx, l.p0, l.p1));
            }
        }
        bodies.push(Body { polys, prov: it.prov, over: it.prov.pass != Some(PassKind::Under) });
    }
    // Junctions: a straight join shared by an over and an under piece of one Strand.
    let mut ext: Vec<Vec<Polys>> = (0..bodies.len()).map(|_| Vec::new()).collect();
    if half > 0.0 {
        for list in segs.values() {
            let [(a_idx, a, b), (b_idx, _, _)] = list.as_slice() else { continue };
            let (ba, bb) = (&bodies[*a_idx], &bodies[*b_idx]);
            if a_idx == b_idx || ba.prov.strand != bb.prov.strand || ba.over == bb.over {
                continue;
            }
            let d = *b - *a;
            let len = d.hypot();
            let n = knotwork_geom::kurbo::Vec2::new(-d.y, d.x) / len;
            let m = a.midpoint(*b);
            for (bi, other) in [(*a_idx, *b_idx), (*b_idx, *a_idx)] {
                // Extend away from the body's own interior, into its neighbour
                // only: an under piece shorter than the extension ends at its Gap,
                // which must stay unpainted.
                let dir = if bodies[bi].polys.contains(m + n * 0.01) { -n } else { n };
                let c = alloc::vec![*a, *b, *b + dir * half, *a + dir * half];
                ext[bi].push(ov.intersection(&Polys::from_contours(&[c], &tol), &bodies[other].polys));
            }
        }
    }
    let layer = |over: bool| -> Vec<(Polygon, Provenance)> {
        let mut parts: Vec<Polys> = Vec::new();
        for (i, b) in bodies.iter().enumerate().filter(|(_, b)| b.over == over) {
            parts.push(b.polys.clone());
            parts.extend(ext[i].iter().cloned());
        }
        let u = ov.union_all(&parts);
        u.polygons
            .into_iter()
            .map(|g| {
                let p = interior_point(&g);
                let prov =
                    p.and_then(|p| bodies.iter().filter(|b| b.over == over).find(|b| b.polys.contains(p))).map_or_else(
                        Provenance::default,
                        |b| Provenance { strand: b.prov.strand, piece: b.prov.piece, ..Provenance::default() },
                    );
                (g, prov)
            })
            .collect()
    };
    let make = |windows: Vec<(Polygon, Provenance)>| -> Result<StencilGeometry, Error> {
        let mut windows = windows;
        windows.sort_by_key(|w| (w.1.strand, w.1.piece));
        let design_windows: Vec<Polygon> = windows.iter().map(|w| w.0.clone()).collect();
        let delta = pencil_of(spec, material);
        let delta = if delta.is_finite() { delta.max(0.0) } else { 0.0 };
        let mut applied = 0.0;
        if delta > 0.0 {
            match crate::stencil::inset_windows(&windows, delta, base.gap_mm) {
                Ok(w) => {
                    windows = w;
                    applied = delta;
                }
                Err(BuildError::OffsetRefused { .. }) => {}
                Err(e) => return Err(e.into()),
            }
        }
        let all = Polys { polygons: windows.iter().map(|w| w.0.clone()).collect() };
        let material_polys = ov.difference(&Polys::from_rect(frame), &all);
        let islands: Vec<Island> = material_polys
            .polygons
            .iter()
            .filter(|g| !g.bounds().is_some_and(|b| touches(b, frame)) && g.area() >= 2e-3)
            .enumerate()
            .map(|(i, g)| Island {
                id: u32::try_from(i).unwrap_or(u32::MAX),
                area_mm2: g.area(),
                centroid: g.centroid(),
                nearest_material: g.centroid(),
                polygon: g.clone().into(),
            })
            .collect();
        let mut two = spec.clone();
        two.two_layer.get_or_insert_with(Default::default);
        let (marks, misplaced) = registration(&two, material, frame, base.bounds);
        let (window_polys, window_prov): (Vec<Polygon>, Vec<Provenance>) = windows.into_iter().unzip();
        let mut g = StencilGeometry {
            frame,
            design: base.bounds,
            windows: window_polys,
            window_prov,
            design_windows,
            bridges: Vec::new(),
            bridge_at: Vec::new(),
            islands,
            graph: None,
            marks,
            pieces: u32::try_from(material_polys.len()).unwrap_or(u32::MAX),
            cut_order: Vec::new(),
            pencil_offset_mm: applied,
            simplify_mm: None,
            paths: 0,
            nodes: 0,
            misplaced_marks: misplaced,
        };
        if let Some(t) = spec.simplify_mm.filter(|t| t.is_finite() && *t > 0.0) {
            crate::stencil::simplify(&mut g, t);
        }
        g.cut_order = cut_order(&g.windows, &g.marks, spec.cut_order.unwrap_or(profile.cut_order));
        g.recount();
        Ok(g)
    };
    let overs = make(layer(true))?;
    let unders = make(layer(false))?;
    Ok((overs, unders))
}
