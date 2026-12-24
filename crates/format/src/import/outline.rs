//! Outlines for the boundary-following shape fill (`knotwork_core::shape_fill`):
//! a closed polygon in mm from an SVG file or a JSON point list.

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, PathEl};
use svgtypes::{Length, LengthUnit, PointsParser, Transform, ViewBox};

use super::ImportError;
use super::xml::{Element, parse};

/// Flattening tolerance of curved outlines (mm).
const OUTLINE_TOL: f64 = 0.1;

/// The first closed contour of an SVG file, flattened within 0.1 mm, in mm.
///
/// Reads the first `<path d>`, `<polygon points>`, `<rect>`, `<circle>` or
/// `<ellipse>` in document order (the first sub-path of a path), with the
/// `transform`s of the shape and of the groups above it applied. Lengths are
/// SVG user units scaled to mm by the root's `width` (mm, cm, in, pt, pc, or
/// px at 96 dpi) over its `viewBox` width; without both a user unit is a
/// millimetre.
pub fn outline_from_svg(src: &str) -> Result<Vec<[f64; 2]>, ImportError> {
    let o = svg_outline(src)?;
    Ok(o.points.iter().map(|p| [p[0] * o.mm_per_unit, p[1] * o.mm_per_unit]).collect())
}

/// An SVG outline in the file's own user units ([`svg_outline`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SvgOutline {
    /// The contour in SVG user units.
    pub points: Vec<[f64; 2]>,
    /// The root's `viewBox` (x, y, width, height), if any.
    pub view_box: Option<[f64; 4]>,
    /// Millimetres per user unit (see [`outline_from_svg`]).
    pub mm_per_unit: f64,
}

/// [`outline_from_svg`] before scaling: the contour in user units, with the
/// `viewBox` (to map it onto a placed image, as the app's underlay does).
pub fn svg_outline(src: &str) -> Result<SvgOutline, ImportError> {
    let root = parse(src).map_err(|e| ImportError::Syntax { line: e.line, col: e.col, message: e.message })?;
    if root.name != "svg" {
        return Err(ImportError::Invalid("not an SVG document".to_string()));
    }
    let view_box = root.attr("viewBox").and_then(|v| v.parse::<ViewBox>().ok());
    let scale = user_unit_mm(&root, view_box);
    let (shape, ctm) = find_shape(&root)?.ok_or(ImportError::Missing("a path, polygon, rect, circle or ellipse"))?;
    let ctm = ctm * transform_of(shape)?;
    let num = |k: &str| shape.attr(k).and_then(|v| v.parse::<Length>().ok()).map_or(0.0, |l| l.number);
    let mut path = match shape.name.as_str() {
        "path" => {
            let d = shape.attr("d").ok_or(ImportError::Missing("d"))?;
            BezPath::from_svg(d).map_err(|e| ImportError::Invalid(format!("path data: {e}")))?
        }
        "polygon" | "polyline" => {
            let mut p = BezPath::new();
            for (i, (x, y)) in PointsParser::from(shape.attr("points").unwrap_or("")).enumerate() {
                if i == 0 {
                    p.move_to((x, y));
                } else {
                    p.line_to((x, y));
                }
            }
            p.close_path();
            p
        }
        "rect" => {
            let (x, y, w, h) = (num("x"), num("y"), num("width"), num("height"));
            let mut p = BezPath::new();
            p.move_to((x, y));
            p.line_to((x + w, y));
            p.line_to((x + w, y + h));
            p.line_to((x, y + h));
            p.close_path();
            p
        }
        _ => {
            let (cx, cy) = (num("cx"), num("cy"));
            let (rx, ry) = if shape.name == "circle" { (num("r"), num("r")) } else { (num("rx"), num("ry")) };
            let e = knotwork_geom::kurbo::Ellipse::new((cx, cy), (rx, ry), 0.0);
            knotwork_geom::kurbo::Shape::to_path(&e, 1e-3)
        }
    };
    if ctm != Affine::IDENTITY {
        path.apply_affine(ctm);
    }
    let mut pts: Vec<[f64; 2]> = Vec::new();
    let mut started = false;
    let mut done = false;
    knotwork_geom::kurbo::flatten(path.iter(), OUTLINE_TOL / scale.max(1e-9), |el| {
        if done {
            return;
        }
        match el {
            PathEl::MoveTo(p) => {
                if started {
                    done = true;
                } else {
                    started = true;
                    pts.push([p.x, p.y]);
                }
            }
            PathEl::LineTo(p) => pts.push([p.x, p.y]),
            PathEl::ClosePath => done = true,
            _ => {}
        }
    });
    if pts.len() < 3 {
        return Err(ImportError::Invalid("the outline needs at least three points".to_string()));
    }
    Ok(SvgOutline { points: pts, view_box: view_box.map(|v| [v.x, v.y, v.w, v.h]), mm_per_unit: scale })
}

/// A JSON point list: `[[x, y], …]` or `{ "points": [[x, y], …] }`, in mm.
pub fn outline_from_json(src: &str) -> Result<Vec<[f64; 2]>, ImportError> {
    let v: serde_json::Value = serde_json::from_str(src).map_err(|e| ImportError::Syntax {
        line: e.line(),
        col: e.column(),
        message: e.to_string(),
    })?;
    let list = v.get("points").unwrap_or(&v);
    let arr = list.as_array().ok_or_else(|| ImportError::Invalid("expected an array of [x, y] points".to_string()))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, p) in arr.iter().enumerate() {
        let xy = p.as_array().filter(|a| a.len() == 2);
        match xy.and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?])) {
            Some(q) if q[0].is_finite() && q[1].is_finite() => out.push(q),
            _ => return Err(ImportError::Invalid(format!("point {i} is not [x, y]"))),
        }
    }
    if out.len() < 3 {
        return Err(ImportError::Invalid("the outline needs at least three points".to_string()));
    }
    Ok(out)
}

/// The first shape in document order, skipping `defs`, `clipPath`, `mask`,
/// `symbol` and the descriptive elements, with the product of the
/// `transform`s of the groups above it (the root's included). A transform
/// that does not parse is an [`ImportError::Invalid`].
fn find_shape(root: &Element) -> Result<Option<(&Element, Affine)>, ImportError> {
    let base = transform_of(root)?;
    let mut stack: Vec<(&Element, Affine)> = root.elements().map(|e| (e, base)).collect();
    stack.reverse();
    while let Some((x, ctm)) = stack.pop() {
        if matches!(x.name.as_str(), "path" | "polygon" | "polyline" | "rect" | "circle" | "ellipse") {
            return Ok(Some((x, ctm)));
        }
        if !matches!(x.name.as_str(), "defs" | "clipPath" | "mask" | "symbol" | "title" | "desc" | "metadata") {
            let ctm = ctm * transform_of(x)?;
            let mut kids: Vec<(&Element, Affine)> = x.elements().map(|e| (e, ctm)).collect();
            kids.reverse();
            stack.extend(kids);
        }
    }
    Ok(None)
}

/// An element's `transform` as an affine map (identity without one).
fn transform_of(e: &Element) -> Result<Affine, ImportError> {
    let Some(t) = e.attr("transform") else { return Ok(Affine::IDENTITY) };
    let t: Transform = t.parse().map_err(|err| ImportError::Invalid(format!("transform {t:?}: {err}")))?;
    Ok(Affine::new([t.a, t.b, t.c, t.d, t.e, t.f]))
}

/// The size of a length's unit in mm; `None` for a user unit (and for units
/// that have no fixed size here: `em`, `ex`, `%`).
fn unit_mm(l: Length) -> Option<f64> {
    match l.unit {
        LengthUnit::Mm => Some(1.0),
        LengthUnit::Cm => Some(10.0),
        LengthUnit::In => Some(25.4),
        LengthUnit::Pt => Some(25.4 / 72.0),
        LengthUnit::Pc => Some(25.4 / 6.0),
        LengthUnit::Px => Some(25.4 / 96.0),
        LengthUnit::None | LengthUnit::Em | LengthUnit::Ex | LengthUnit::Percent => None,
    }
}

/// mm per SVG user unit: the root's `width` over its `viewBox` width (a
/// unitless or percentage width is CSS px); 1 without both.
fn user_unit_mm(root: &Element, view_box: Option<ViewBox>) -> f64 {
    let width = root.attr("width").and_then(|w| w.parse::<Length>().ok()).filter(|l| l.unit != LengthUnit::Percent);
    match (width, view_box) {
        (Some(w), Some(vb)) if w.number > 0.0 => w.number * unit_mm(w).unwrap_or(25.4 / 96.0) / vb.w,
        _ => 1.0,
    }
}
