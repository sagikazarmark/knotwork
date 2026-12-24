//! What is drawn of the design: resolved, painted paths in Scene mm.
//!
//! Print draws `knotwork_render`'s DisplayList (its `d` strings are parsed back
//! with kurbo, so the PDF carries exactly the coordinates of the SVG, 3
//! decimals). The Transfer sheet strokes Scene items directly: it has no fills
//! by construction.

use alloc::vec::Vec;

use knotwork_geom::kurbo::{
    Affine, BezPath, Line, ParamCurve, ParamCurveArclen, ParamCurveDeriv, ParamCurveNearest, PathSeg, Point, Rect,
    Shape, Vec2,
};
use knotwork_geom::{Booleans, GeometryMode, IntOverlay, Layer, Polys, Rgba, Role, Scene, Style, Tolerances};
use knotwork_render::{
    DisplayItem, FillRule, LineCap, LineJoin, ResolvedPaint, SvgBackground, SvgOptions, View, display_list,
};

use crate::Error;
use crate::spec::{Ink, PrintSpec, TransferLines, TransferSheetSpec};

#[path = "print_patterns.rs"]
mod patterns;

/// Non-photo blue.
pub const NON_PHOTO_BLUE: Rgba = Rgba(0xa4, 0xdd, 0xed, 0xff);

/// One drawable path of the design.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawItem {
    /// Geometry, Scene mm.
    pub path: BezPath,
    /// Paint (widths in mm).
    pub paint: ResolvedPaint,
    /// Bounds including half the stroke width, Scene mm.
    pub bbox: Rect,
    /// Layer.
    pub layer: Layer,
}

/// The design's drawn paths and the drawn rectangle.
#[derive(Clone, Debug, PartialEq)]
pub struct Content {
    /// Paths in draw order.
    pub items: Vec<DrawItem>,
    /// The drawn rectangle (Scene mm) that must fit a page.
    pub drawn: Rect,
}

fn is_grey(c: Rgba) -> bool {
    c.0 == c.1 && c.1 == c.2 && c.0 != 0 && c.0 != 255
}

/// The View with the PrintSpec's Construction grey.
pub fn print_view(spec: &PrintSpec) -> View {
    match spec.view.clone() {
        View::Construction { dots, breaks, bands, cell_lines, .. } => {
            View::Construction { dots, breaks, bands, cell_lines, grey_k: spec.grey_k.min(100) }
        }
        v => v,
    }
}

/// DisplayList settings shared by synchronous and cooperative Print preparation.
pub fn print_list_options() -> SvgOptions {
    SvgOptions {
        background: SvgBackground::FromStyle,
        a11y: false,
        ids: false,
        generator: None,
        pretty: false,
        ..SvgOptions::default()
    }
}

pub(crate) use print_list_options as list_options;

/// Drawn rectangle of a DisplayList, in Scene mm.
pub(crate) fn list_rect(size: knotwork_geom::kurbo::Size, offset: Vec2) -> Rect {
    Rect::from_origin_size(Point::ZERO - offset, size)
}

fn parse(item: &DisplayItem, back: Vec2) -> Result<BezPath, Error> {
    let mut p = BezPath::from_svg(&item.d).map_err(|_| Error::Internal("unparsable DisplayItem path"))?;
    p.apply_affine(Affine::translate(back));
    Ok(p)
}

/// The Print design: the DisplayList of `spec.view` in Scene mm.
pub fn print_content(scene: &Scene, style: &Style, spec: &PrintSpec) -> Result<Content, Error> {
    crate::require_full_scene(scene)?;
    let view = print_view(spec);
    let list = display_list(scene, &view, style, &list_options()).map_err(Error::Render)?;
    print_content_from_list(scene, &list, spec)
}

/// Convert an already completed Print DisplayList to physical content. Callers
/// can build the list cooperatively using [`print_view`] and [`print_list_options`].
pub fn print_content_from_list(
    scene: &Scene,
    list: &knotwork_render::DisplayList,
    spec: &PrintSpec,
) -> Result<Content, Error> {
    crate::require_full_scene(scene)?;
    let mut pattern_tiles = 0;
    for item in &list.items {
        if let Some(id) = &item.paint.pattern {
            let def =
                list.defs.iter().find(|d| &d.id == id).ok_or(Error::Internal("missing Print pattern definition"))?;
            patterns::preflight(item, def, &mut pattern_tiles)?;
        }
    }
    let back = -list.offset;
    let drawn = list_rect(list.size, list.offset);
    let mut items = Vec::with_capacity(list.items.len() + 1);
    if let (true, Some(bg)) = (list.background_rect, list.background)
        && bg != Rgba::WHITE
    {
        let paint = ResolvedPaint::fill(bg, FillRule::NonZero);
        items.push(DrawItem { path: drawn.to_path(0.1), paint, bbox: drawn, layer: Layer::Regions });
    }
    for it in &list.items {
        if let Some(id) = &it.paint.pattern {
            let def =
                list.defs.iter().find(|d| &d.id == id).ok_or(Error::Internal("missing Print pattern definition"))?;
            items.extend(patterns::expand(it, def, back)?);
            continue;
        }
        let mut paint = it.paint.clone();
        if spec.non_photo_blue && it.layer == Layer::Construction {
            paint.fill = paint.fill.map(|c| if is_grey(c) { NON_PHOTO_BLUE } else { c });
            paint.stroke = paint.stroke.map(|c| if is_grey(c) { NON_PHOTO_BLUE } else { c });
        }
        if paint.fill.is_none() && paint.stroke.is_none() {
            continue;
        }
        items.push(DrawItem { path: parse(it, back)?, paint, bbox: it.bbox + back, layer: it.layer });
    }
    let mut drawn = drawn;
    if let Some(d) = &spec.depth_annotations {
        for it in crate::annotate::depth_items(scene, d) {
            drawn = drawn.union(it.bbox);
            items.push(it);
        }
    }
    Ok(Content { items, drawn })
}

fn ink(i: Ink) -> Rgba {
    match i {
        Ink::Black => Rgba::BLACK,
        Ink::Grey(k) => knotwork_render::grey_k(f64::from(k.min(100))).opaque(),
        Ink::NonPhotoBlue => NON_PHOTO_BLUE,
    }
}

/// Start point and unit tangent, end point and unit tangent of a path.
pub(crate) fn ends(path: &BezPath) -> Option<((Point, Vec2), (Point, Vec2))> {
    let segs: Vec<PathSeg> = path.segments().collect();
    let first = *segs.iter().find(|s| s.arclen(1e-6) > 1e-9)?;
    let last = *segs.iter().rev().find(|s| s.arclen(1e-6) > 1e-9)?;
    let dir = |s: &PathSeg, t: f64| -> Vec2 {
        let exact = match s {
            PathSeg::Line(l) => l.p1 - l.p0,
            PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
            PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
        };
        let d = if exact.hypot() > 1e-12 {
            exact
        } else {
            // Degenerate end handle: step inwards.
            let h = 1e-4;
            if t < 0.5 { s.eval(h) - s.eval(0.0) } else { s.eval(1.0) - s.eval(1.0 - h) }
        };
        let n = d.hypot();
        if n > 0.0 { d / n } else { Vec2::new(1.0, 0.0) }
    };
    Some(((first.eval(0.0), dir(&first, 0.0)), (last.eval(1.0), dir(&last, 1.0))))
}

/// Stop-cut ticks: one at each Gap boundary of every under
/// pass, where the under Strand stops — two per Crossing, in Scene item
/// order. On a True Scene a tick is the Scene's `GapCut` there: the cut the
/// visible piece's two edges end on, so the tick joins them exactly, along
/// the over Ribbon's edge, however the Strands curve. Where the Scene has no
/// cut for a boundary (a Painted Scene, which trims nothing; the rare gap
/// that swallows a piece end) the tick is a segment of `tick_mm` centred on
/// the under Centreline and perpendicular to its tangent there.
pub fn stop_cut_ticks(scene: &Scene, tick_mm: f64) -> Vec<BezPath> {
    let cuts: Vec<_> = scene.items.iter().filter(|i| i.role == Role::GapCut).collect();
    // A cut belongs to the boundary whose Centreline point it passes nearest;
    // the hidden Centreline's end lies on the cut up to the difference between
    // the straight-line gap and the traced one (well under a Width).
    let limit = scene.width_mm.max(tick_mm);
    let mut out = Vec::new();
    for it in scene.items.iter().filter(|i| i.role == Role::UnderHidden) {
        let Some((a, b)) = ends(&it.path) else { continue };
        for (at, t) in [a, b] {
            let cut = cuts
                .iter()
                .filter(|c| c.prov.strand == it.prov.strand && c.prov.piece == it.prov.piece)
                .map(|c| (distance_to_path(&c.path, at), c))
                .filter(|(d, _)| *d <= limit)
                .min_by(|x, y| x.0.total_cmp(&y.0));
            match cut {
                Some((_, c)) => out.push(c.path.clone()),
                None => {
                    let n = Vec2::new(-t.y, t.x) * (0.5 * tick_mm);
                    let l = Line::new(at - n, at + n);
                    let mut p = BezPath::new();
                    p.move_to(l.p0);
                    p.line_to(l.p1);
                    out.push(p);
                }
            }
        }
    }
    out
}

/// Distance from `p` to the nearest point of `path`.
fn distance_to_path(path: &BezPath, p: Point) -> f64 {
    libm::sqrt(path.segments().map(|s| s.nearest(p, 1e-6).distance_sq).fold(f64::INFINITY, f64::min))
}

/// The Transfer-sheet design: ribbon edges and/or centrelines and stop-cut
/// ticks, stroked at the line weight with butt caps, no fills.
/// Edges need a True-geometry Scene (only it trims the under ribbons).
/// With ticks enabled, stroke the visible bodies' union: the cuts and edges
/// then share endpoints, including one-sided slivers at tight turns. Joining
/// bodies removes internal piece seams and includes cuts at a piece boundary
/// where no separate `GapCut` exists.
pub fn transfer_content(scene: &Scene, spec: &TransferSheetSpec) -> Result<Content, Error> {
    crate::require_full_scene(scene)?;
    let edges = matches!(spec.lines, TransferLines::EdgesOnly | TransferLines::Both);
    let centre = matches!(spec.lines, TransferLines::CentrelineOnly | TransferLines::Both);
    let closed_edges = edges && spec.stop_cut_ticks && spec.tick_mm > 0.0 && scene.mode == GeometryMode::True;
    if scene.items.is_empty() {
        return Err(Error::Render(knotwork_render::Error::EmptyScene));
    }
    if edges && scene.mode != GeometryMode::True && !scene.crossings.is_empty() {
        return Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode });
    }
    let w = spec.thermal.as_ref().map_or(spec.line_mm.mm(), |t| t.line_mm);
    let colour = if spec.thermal.is_some() { Rgba::BLACK } else { ink(spec.ink) };
    let paint = ResolvedPaint {
        stroke: Some(colour),
        stroke_width: w,
        linecap: LineCap::Butt,
        linejoin: LineJoin::Round,
        opacity: 1.0,
        ..ResolvedPaint::default()
    };
    let mut items = Vec::new();
    let mut push = |path: BezPath, layer: Layer| {
        if path.elements().len() < 2 {
            return;
        }
        let bbox = path.bounding_box().inflate(0.5 * w, 0.5 * w);
        items.push(DrawItem { path, paint: paint.clone(), bbox, layer });
    };
    if closed_edges {
        let tol = Tolerances::default();
        let bodies: Vec<_> = scene
            .items
            .iter()
            .filter(|i| i.role == Role::RibbonBody)
            .map(|i| Polys::from_path(&i.path, &tol))
            .collect();
        for polygon in IntOverlay::new(&tol).union_all(&bodies).polygons {
            push(polygon.to_bezpath(), Layer::Strands);
        }
    }
    for it in &scene.items {
        let want = match it.role {
            Role::RibbonEdge => edges && !closed_edges,
            Role::OverSegment | Role::UnderPiece => centre,
            _ => false,
        };
        if want {
            push(it.path.clone(), Layer::Strands);
        }
    }
    if spec.stop_cut_ticks && spec.tick_mm > 0.0 && !closed_edges {
        for p in stop_cut_ticks(scene, spec.tick_mm) {
            push(p, Layer::Marks);
        }
    }
    let drawn = items.iter().fold(scene.bounds, |r, i| r.union(i.bbox));
    let mut drawn = drawn;
    if let Some(d) = &spec.print.depth_annotations {
        for it in crate::annotate::depth_items(scene, d) {
            drawn = drawn.union(it.bbox);
            items.push(it);
        }
    }
    Ok(Content { items, drawn })
}
