//! Resolve renderer patterns to clipped ink geometry for Print. Content has no
//! SVG definitions, and PDF paints cannot refer to them. Work in list mm so the
//! pattern phase matches Screen, then translate back to Scene mm.

use alloc::vec::Vec;
use knotwork_geom::kurbo::{Affine, BezPath, Cap, Join, Rect, Shape, Stroke, StrokeOpts, Vec2, stroke};
use knotwork_geom::{Booleans, IntOverlay, Polys, Tolerances};
use knotwork_render::{DisplayItem, FillRule, LineCap, LineJoin, PatternDef, ResolvedPaint};

use super::DrawItem;
use crate::Error;

/// Total tile-shape placements per Print content, not per Region. Geometry
/// expansion remains synchronous; reject excessive density before allocating it.
const MAX_TILES: usize = 65_536;
const BATCH_TILES: usize = 256;
const TILE_LIMIT: &str = "Print pattern tile budget exceeded; increase pattern spacing or reduce physical size";

struct Tiles {
    x0: i64,
    x1: i64,
    y0: i64,
    y1: i64,
    count: usize,
}

fn tiles(bounds: Rect, pitch: f64, shapes: usize) -> Result<Tiles, Error> {
    if !pitch.is_finite() || pitch <= 0.0 {
        return Err(Error::InvalidSetting("Print pattern pitch must be finite and positive"));
    }
    if ![bounds.x0, bounds.y0, bounds.x1, bounds.y1].into_iter().all(f64::is_finite)
        || bounds.x1 < bounds.x0
        || bounds.y1 < bounds.y0
    {
        return Err(Error::InvalidGeometry("non-finite or reversed Print pattern bounds"));
    }
    let indexes = [
        libm::floor(bounds.x0 / pitch),
        libm::ceil(bounds.x1 / pitch),
        libm::floor(bounds.y0 / pitch),
        libm::ceil(bounds.y1 / pitch),
    ];
    // Exact integer range for f64 translations; do not saturate float casts.
    if indexes.iter().any(|v| !v.is_finite() || v.abs() > (1u64 << 52) as f64) {
        return Err(Error::InvalidSetting(TILE_LIMIT));
    }
    let [x0, x1, y0, y1] = indexes.map(|v| v as i64);
    let count = usize::try_from(x1 - x0)
        .ok()
        .and_then(|x| usize::try_from(y1 - y0).ok().and_then(|y| x.checked_mul(y)))
        .and_then(|n| n.checked_mul(shapes))
        .filter(|n| *n <= MAX_TILES)
        .ok_or(Error::InvalidSetting(TILE_LIMIT))?;
    Ok(Tiles { x0, x1, y0, y1, count })
}

/// Called for every patterned item before expanding any of them. DisplayItem
/// bounds include stroke ink; inflate conservatively for mitered stroke clips.
pub(super) fn preflight(item: &DisplayItem, def: &PatternDef, total: &mut usize) -> Result<(), Error> {
    let width = item.paint.stroke_width;
    if !width.is_finite() || width < 0.0 {
        return Err(Error::InvalidGeometry("invalid Print pattern stroke width"));
    }
    // Serialized DisplayItem coordinates round to .001 mm; include that
    // uncertainty so actual ink never escapes the preflight placement count.
    let pad = 0.001 + if item.paint.stroke.is_some() { width * knotwork_render::MITER_LIMIT } else { 0.0 };
    let count = tiles(item.bbox.inflate(pad, pad), def.tile_mm, def.shapes.len())?.count;
    *total = total.checked_add(count).filter(|n| *n <= MAX_TILES).ok_or(Error::InvalidSetting(TILE_LIMIT))?;
    Ok(())
}

fn ink(path: &BezPath, paint: &ResolvedPaint, tol: &Tolerances) -> Polys {
    let mut result = if paint.fill.is_some() { Polys::from_path(path, tol) } else { Polys::new() };
    if paint.stroke.is_some() && paint.stroke_width > 0.0 {
        let style = Stroke::new(paint.stroke_width)
            .with_miter_limit(knotwork_render::MITER_LIMIT)
            .with_caps(match paint.linecap {
                LineCap::Butt => Cap::Butt,
                LineCap::Round => Cap::Round,
            })
            .with_join(match paint.linejoin {
                LineJoin::Round => Join::Round,
                LineJoin::Miter => Join::Miter,
            });
        let outline = stroke(path.iter(), &style, &StrokeOpts::default(), tol.flatten_mm);
        result = result.union(&Polys::from_path(&outline, tol));
    }
    result
}

pub(super) fn expand(item: &DisplayItem, def: &PatternDef, back: Vec2) -> Result<Vec<DrawItem>, Error> {
    preflight(item, def, &mut 0)?;
    if !back.x.is_finite() || !back.y.is_finite() {
        return Err(Error::InvalidGeometry("non-finite Print pattern translation"));
    }
    let tol = Tolerances::default();
    let path = BezPath::from_svg(&item.d).map_err(|_| Error::Internal("unparsable Print pattern path"))?;
    let clip = ink(&path, &item.paint, &tol);
    let Some(bounds) = clip.bounds() else { return Ok(Vec::new()) };
    let t = def.tile_mm;
    let tiles = tiles(bounds, t, def.shapes.len())?;
    let tile = Polys::from_rect(knotwork_geom::kurbo::Rect::new(0.0, 0.0, t, t));
    let ov = IntOverlay::new(&tol);
    let mut out = Vec::new();
    for (d, paint) in &def.shapes {
        let shape = BezPath::from_svg(d).map_err(|_| Error::Internal("unparsable Print pattern tile"))?;
        // SVG pattern tiles clip ink at their own edges before repetition.
        let shape = ink(&shape, paint, &tol).intersection(&tile).to_bezpath();
        let mut pieces = Vec::with_capacity(BATCH_TILES);
        let mut path = BezPath::new();
        let flush = |pieces: &mut Vec<Polys>, path: &mut BezPath| {
            let clipped = ov.union_all(pieces).intersection(&clip).to_bezpath();
            path.extend(clipped.elements().iter().copied());
            pieces.clear();
        };
        for y in tiles.y0..tiles.y1 {
            for x in tiles.x0..tiles.x1 {
                let placed = Affine::translate((x as f64 * t, y as f64 * t)) * &shape;
                pieces.push(Polys::from_path(&placed, &tol));
                if pieces.len() == BATCH_TILES {
                    flush(&mut pieces, &mut path);
                }
            }
        }
        if !pieces.is_empty() {
            flush(&mut pieces, &mut path);
        }
        if path.elements().is_empty() {
            continue;
        }
        path.apply_affine(Affine::translate(back));
        let Some(colour) = paint.fill.or(paint.stroke) else { continue };
        let mut resolved = ResolvedPaint::fill(colour, FillRule::NonZero);
        resolved.opacity = paint.opacity * item.paint.opacity;
        out.push(DrawItem { bbox: path.bounding_box(), path, paint: resolved, layer: item.layer });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_geom::{Layer, Rgba, Role};

    fn item() -> DisplayItem {
        DisplayItem {
            id: None,
            role: Role::RegionFill,
            layer: Layer::Regions,
            z: 0,
            group: None,
            path: knotwork_render::DisplayPath::from(String::from("deliberately not parsed before budget check"))
                .into(),
            bbox: Rect::new(0.0, 0.0, 40.0, 40.0),
            paint: ResolvedPaint::fill(Rgba::BLACK, FillRule::NonZero),
            hit: None,
        }
    }
    fn definition(pitch: f64) -> PatternDef {
        PatternDef {
            id: "dense".into(),
            tile_mm: pitch,
            shapes: alloc::vec![("M0 0L1 0L1 1Z".into(), ResolvedPaint::fill(Rgba::BLACK, FillRule::NonZero))],
        }
    }

    #[test]
    fn pathological_density_fails_before_path_parsing_or_expansion() {
        assert_eq!(expand(&item(), &definition(0.02), Vec2::ZERO), Err(Error::InvalidSetting(TILE_LIMIT)));
        for pitch in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MIN_POSITIVE] {
            assert!(preflight(&item(), &definition(pitch), &mut 0).is_err());
        }
        let mut invalid = item();
        invalid.bbox.x1 = f64::INFINITY;
        assert!(matches!(preflight(&invalid, &definition(1.0), &mut 0), Err(Error::InvalidGeometry(_))));
    }

    #[test]
    fn budget_is_total_across_items_and_tile_shapes() {
        let mut total = 0;
        let def = definition(0.2); // 40,000 placements each, individually permitted.
        preflight(&item(), &def, &mut total).unwrap();
        assert_eq!(preflight(&item(), &def, &mut total), Err(Error::InvalidSetting(TILE_LIMIT)));
        let mut def = def;
        def.shapes.push(def.shapes[0].clone());
        assert_eq!(preflight(&item(), &def, &mut 0), Err(Error::InvalidSetting(TILE_LIMIT)));
    }

    #[test]
    fn multiple_batches_preserve_clipped_ink_area() {
        let mut item = item();
        item.d = "M0 0L40 0L40 40L0 40Z".into();
        let out = expand(&item, &definition(1.0), Vec2::ZERO).unwrap();
        // 1600 half-square tiles, crossing six batch boundaries.
        let area: f64 = out.iter().map(|i| i.path.area().abs()).sum();
        assert!((area - 800.0).abs() < 0.01, "{area}");
        assert!(out.iter().all(|i| i.paint.pattern.is_none()));
    }
}
