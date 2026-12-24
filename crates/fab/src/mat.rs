//! Mat tiling: a stencil whose Frame
//! exceeds the mat's cut area is split along its long axis into sections,
//! each with its own Frame, sharing a registration pair at every cut.
//!
//! Windows are never cut: each goes whole to one section, greedily in order of
//! their centres along the axis, so that every section's content plus two
//! Frame margins stays within the mat. A section's Frame spans its windows
//! plus the margin (and the shared marks), the full height of the original
//! Frame across. At the cut between two sections — the midpoint between
//! their contents — a crosshair pair is cut in both sections' margins
//! (the top one with the asymmetry notch), so they align like repeats; with
//! `tabs` each section carries its number as a scored 4 mm label in the
//! top-left of its Frame margin.

use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Point, Rect, Shape};
use knotwork_geom::{Booleans, Polys};

use crate::profile::{Bed, CutOrder};
use crate::settings::StencilSpec;
use crate::stencil::{Mark, MarkKind, NOTCH_MM, RegistrationKind, StencilGeometry, cut_order, ov, rect_path};

/// Height of the section-number label, mm.
pub const TAB_MM: f64 = 4.0;

fn cut_mark(spec: &StencilSpec, c: Point) -> (Mark, f64) {
    let (arm, slot) = match spec.registration {
        RegistrationKind::CrosshairSlots { arm_mm, slot_mm } => {
            (if arm_mm.is_finite() && arm_mm > 0.0 { arm_mm } else { 6.0 }, slot_mm.unwrap_or(1.0).max(1.0))
        }
        _ => (6.0, 1.0),
    };
    let (a, s) = (0.5 * arm, 0.5 * slot);
    let pts =
        [(-s, -a), (s, -a), (s, -s), (a, -s), (a, s), (s, s), (s, a), (-s, a), (-s, s), (-a, s), (-a, -s), (-s, -s)];
    let mut p = knotwork_geom::kurbo::BezPath::new();
    p.move_to(Point::new(c.x + pts[0].0, c.y + pts[0].1));
    for (x, y) in &pts[1..] {
        p.line_to(Point::new(c.x + x, c.y + y));
    }
    p.close_path();
    (Mark { kind: MarkKind::Crosshair, at: c, path: p, flip: false }, a)
}

/// Splits a stencil into mat-sized sections. Returns the
/// stencil unchanged (one element) when it fits the mat as it is or turned,
/// when it is too wide across for the mat, or when a single window is longer
/// than a section can be.
pub fn mat_tiles(geom: &StencilGeometry, mat: &Bed, spec: &StencilSpec) -> Vec<StencilGeometry> {
    let f = geom.frame;
    let (w, h) = (f.width(), f.height());
    if !(w.is_finite() && h.is_finite()) || mat.fits(w, h) || mat.fits(h, w) {
        return vec![geom.clone()];
    }
    let horizontal = w >= h;
    let across = if horizontal { h } else { w };
    let (lo_m, hi_m) = (mat.w_mm.min(mat.h_mm), mat.w_mm.max(mat.h_mm));
    let limit = if across <= lo_m + 1e-9 {
        hi_m
    } else if across <= hi_m + 1e-9 {
        lo_m
    } else {
        return vec![geom.clone()];
    };
    let m = if spec.frame_margin_mm.is_finite() { spec.frame_margin_mm.max(10.0) } else { 15.0 };
    let span = |r: Rect| if horizontal { (r.x0, r.x1) } else { (r.y0, r.y1) };
    let along = |p: Point| if horizontal { p.x } else { p.y };
    let boxes: Vec<Rect> = geom.windows.iter().map(|g| g.bounds().unwrap_or(Rect::ZERO)).collect();
    let mut order: Vec<usize> = (0..geom.windows.len()).collect();
    let centre = |i: usize| {
        let (a, b) = span(boxes[i]);
        0.5 * (a + b)
    };
    order.sort_by(|&a, &b| centre(a).total_cmp(&centre(b)).then(a.cmp(&b)));
    // Greedy sections: (lo, hi, windows).
    let mut sections: Vec<(f64, f64, Vec<usize>)> = Vec::new();
    for i in order {
        let (a, b) = span(boxes[i]);
        if b - a + 2.0 * m > limit {
            return vec![geom.clone()];
        }
        match sections.last_mut() {
            Some((lo, hi, ws)) if hi.max(b) - lo.min(a) + 2.0 * m <= limit => {
                *lo = lo.min(a);
                *hi = hi.max(b);
                ws.push(i);
            }
            _ => sections.push((a, b, vec![i])),
        }
    }
    if sections.len() <= 1 {
        return vec![geom.clone()];
    }
    let cuts: Vec<f64> = sections.windows(2).map(|s| 0.5 * (s[0].1 + s[1].0)).collect();
    let (d_lo, d_hi) = if horizontal { (geom.design.y0, geom.design.y1) } else { (geom.design.x0, geom.design.x1) };
    let (f_lo, f_hi) = if horizontal { (f.y0, f.y1) } else { (f.x0, f.x1) };
    let (f_a0, f_a1) = span(f);
    let world = |u: f64, v: f64| if horizontal { Point::new(u, v) } else { Point::new(v, u) };
    let ov = ov();
    let n = sections.len();
    let mut out = Vec::with_capacity(n);
    for (k, (lo, hi, ws)) in sections.iter().enumerate() {
        let mut marks: Vec<Mark> = Vec::new();
        let mut a0 = lo - m;
        let mut a1 = hi + m;
        for (j, &c) in cuts.iter().enumerate() {
            if j + 1 != k && j != k {
                continue;
            }
            for (t, v) in [(0, 0.5 * (f_lo + d_lo)), (1, 0.5 * (d_hi + f_hi))] {
                let (mk, half) = cut_mark(spec, world(c, v));
                if j + 1 == k {
                    a0 = a0.min(c - half - 2.0);
                } else {
                    a1 = a1.max(c + half + 2.0);
                }
                let at = mk.at;
                marks.push(mk);
                if t == 0 {
                    let nc = Point::new(
                        at.x + half + 1.0 + 0.5 * NOTCH_MM,
                        at.y - (half - 0.5 * NOTCH_MM).max(0.5 * NOTCH_MM),
                    );
                    marks.push(Mark {
                        kind: MarkKind::Notch,
                        at: nc,
                        path: rect_path(Rect::from_center_size(nc, (NOTCH_MM, NOTCH_MM))),
                        flip: false,
                    });
                }
            }
        }
        let (a0, a1) = (a0.max(f_a0), a1.min(f_a1));
        let frame = if horizontal { Rect::new(a0, f.y0, a1, f.y1) } else { Rect::new(f.x0, a0, f.x1, a1) };
        let inside = |p: Point| (a0..a1).contains(&along(p));
        // The original marks that lie in this section.
        for mk in &geom.marks {
            let b = mk.path.bounding_box();
            if frame.contains(Point::new(b.x0, b.y0)) && frame.contains(Point::new(b.x1, b.y1)) {
                marks.push(mk.clone());
            }
        }
        let tabs = spec.mat_tiling.as_ref().is_none_or(|t| t.tabs);
        if tabs {
            let label = alloc::format!("{}", k + 1);
            let o = Point::new(frame.x0 + 3.0, frame.y0 + 3.0 + TAB_MM);
            marks.push(Mark {
                kind: MarkKind::Label,
                at: o,
                path: crate::font::stroke_label(o, &label, TAB_MM),
                flip: false,
            });
        }
        let windows: Vec<_> = ws.iter().map(|&i| geom.windows[i].clone()).collect();
        let window_prov: Vec<_> = ws.iter().map(|&i| geom.window_prov[i]).collect();
        let design_windows: Vec<_> = geom
            .design_windows
            .iter()
            .filter(|g| {
                g.bounds().is_some_and(|b| {
                    let (a, b2) = span(b);
                    let c = 0.5 * (a + b2);
                    c >= *lo - 1e-9 && c <= *hi + 1e-9
                })
            })
            .cloned()
            .collect();
        let (bridges, bridge_at): (Vec<_>, Vec<_>) = geom
            .bridges
            .iter()
            .zip(&geom.bridge_at)
            .filter(|(_, p)| along(**p) >= *lo && along(**p) <= *hi)
            .map(|(b, p)| (b.clone(), *p))
            .unzip();
        let islands: Vec<_> = geom.islands.iter().filter(|i| inside(i.centroid)).cloned().collect();
        let all = Polys { polygons: windows.clone() };
        let material = ov.difference(&Polys::from_rect(frame), &all);
        let pieces = u32::try_from(material.len()).unwrap_or(u32::MAX);
        let design = {
            let mut d = geom.design;
            if horizontal {
                d.x0 = d.x0.max(*lo);
                d.x1 = d.x1.min(*hi);
            } else {
                d.y0 = d.y0.max(*lo);
                d.y1 = d.y1.min(*hi);
            }
            d
        };
        let mut g = StencilGeometry {
            frame,
            design,
            windows,
            window_prov,
            design_windows,
            bridges,
            bridge_at,
            islands,
            graph: None,
            marks,
            pieces,
            cut_order: Vec::new(),
            pencil_offset_mm: geom.pencil_offset_mm,
            simplify_mm: geom.simplify_mm,
            paths: 0,
            nodes: 0,
            misplaced_marks: 0,
        };
        g.cut_order = cut_order(&g.windows, &g.marks, spec.cut_order.unwrap_or(CutOrder::InnerFirst));
        g.recount();
        out.push(g);
    }
    out
}
