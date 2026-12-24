//! Document ▸ Shape fill from underlay: the placed SVG
//! underlay's first closed contour, mapped into Scene mm with the underlay's
//! placement, filled by `knotwork_core::shape_fill` at the Style's cell pitch. The
//! new Document keeps the underlay so the fill can be compared with it. Pure.

use base64::Engine as _;
use knotwork_core::{Design, FillLattice, shape_fill};
use knotwork_format::Document;
use knotwork_geom::{Quantity, UnitContext, resolve};

use super::geometry::P2;
use super::underlay::Underlay;

/// Why no fill was made.
#[derive(Clone, Debug, PartialEq)]
pub enum ShapeFillError {
    /// No underlay is placed.
    NoUnderlay,
    /// The underlay is not an SVG.
    NotSvg,
    /// The underlay's image was not kept (too large; import it again).
    NotStored,
    /// The SVG has no usable closed outline.
    Outline(String),
    /// The outline cannot be filled (self-crossing, too small, too large).
    Fill(String),
}

impl ShapeFillError {
    /// Message id of the explanation (`$detail` carries the detail, if any).
    pub fn message_id(&self) -> &'static str {
        match self {
            ShapeFillError::NoUnderlay | ShapeFillError::NotSvg => "shape-fill-needs-svg",
            ShapeFillError::NotStored => "shape-fill-not-stored",
            ShapeFillError::Outline(_) => "shape-fill-no-outline",
            ShapeFillError::Fill(_) => "shape-fill-failed",
        }
    }

    /// The detail, if any.
    pub fn detail(&self) -> String {
        match self {
            ShapeFillError::Outline(d) | ShapeFillError::Fill(d) => d.clone(),
            _ => String::new(),
        }
    }
}

/// The underlay's SVG outline in Scene mm.
pub fn underlay_outline(u: &Underlay) -> Result<Vec<[f64; 2]>, ShapeFillError> {
    if u.mime != "image/svg+xml" {
        return Err(ShapeFillError::NotSvg);
    }
    let data = u.data.as_deref().ok_or(ShapeFillError::NotStored)?;
    let b64 = data.split_once(',').map_or(data, |(_, b)| b);
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).map_err(|_| ShapeFillError::NotStored)?;
    let text = String::from_utf8(bytes).map_err(|_| ShapeFillError::Outline("not UTF-8".into()))?;
    let o = knotwork_format::import::svg_outline(&text).map_err(|e| ShapeFillError::Outline(e.to_string()))?;
    // User units → image px (the underlay's natural size spans the viewBox).
    let (sx, sy, ox, oy) = match o.view_box {
        Some([x, y, w, h]) if w > 0.0 && h > 0.0 => (u.px.0 / w, u.px.1 / h, x, y),
        _ => (1.0, 1.0, 0.0, 0.0),
    };
    Ok(o.points
        .iter()
        .map(|p| {
            let q = u.image_to_scene(((p[0] - ox) * sx, (p[1] - oy) * sy));
            [q.x, q.y]
        })
        .collect())
}

/// A new Document filling the underlay's outline with a Free graph at the
/// Style's cell pitch (all edges Cross), keeping the Style and the underlay.
pub fn shape_fill_document(doc: &Document, underlay: Option<&Underlay>) -> Result<Document, ShapeFillError> {
    let u = underlay.ok_or(ShapeFillError::NoUnderlay)?;
    let outline = underlay_outline(u)?;
    let ctx = UnitContext { cell_mm: 10.0, width_mm: None, stitch_mm: None };
    let spacing = resolve(doc.style.cell, &ctx).ok().filter(|v| v.is_finite() && *v > 0.5).unwrap_or(10.0);
    let g = shape_fill(&outline, spacing, FillLattice::Square).map_err(|e| ShapeFillError::Fill(e.to_string()))?;
    let style = knotwork_geom::Style { cell: Quantity::mm(spacing), ..doc.style.clone() };
    let mut out = Document::new(Design::free(g), style);
    out.meta.notes = Some(format!("Shape fill of {} at {spacing} mm.", u.name));
    let _ = super::underlay::write(&mut out, Some(u));
    Ok(out)
}

impl Underlay {
    /// An image pixel (from the image's top-left) in Scene mm.
    pub fn image_to_scene(&self, px: (f64, f64)) -> P2 {
        let local = P2::new((px.0 - self.px.0 / 2.0) * self.mm_per_px, (px.1 - self.px.1 / 2.0) * self.mm_per_px);
        let (s, c) = self.rotation_deg.to_radians().sin_cos();
        P2::new(self.centre.x + local.x * c - local.y * s, self.centre.y + local.x * s + local.y * c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::geometry::RectMm;

    const HEART: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="90mm" viewBox="0 0 100 90"><path d="M 50 85 C 20 65 0 45 5 25 C 10 5 40 0 50 20 C 60 0 90 5 95 25 C 100 45 80 65 50 85 Z"/></svg>"#;

    #[test]
    fn fills_the_placed_underlay() {
        let fit = RectMm { x0: 0.0, y0: 0.0, x1: 200.0, y1: 180.0 };
        let u = Underlay::from_bytes("heart.svg", "image/svg+xml", HEART.as_bytes(), fit).unwrap();
        let outline = underlay_outline(&u).unwrap();
        // Fitted inside 200 × 180 mm: the heart spans about the whole box.
        let (x0, x1) = outline.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        assert!(x1 - x0 > 150.0, "{x0}..{x1}");
        let doc = Document::new(Design::grid(knotwork_core::GridSource::new(2, 2)), knotwork_geom::Style::default());
        let filled = shape_fill_document(&doc, Some(&u)).unwrap();
        let k = filled.design.weave().unwrap();
        assert_eq!(*k.validity(), knotwork_core::Validity::Alternating);
        assert!(k.strands().iter().all(|s| s.closed));
        assert!(super::super::underlay::read(&filled).is_some(), "the underlay stays");
        // Not an SVG, or none at all.
        let png = Underlay { mime: "image/png".into(), ..u.clone() };
        assert_eq!(shape_fill_document(&doc, Some(&png)), Err(ShapeFillError::NotSvg));
        assert_eq!(shape_fill_document(&doc, None), Err(ShapeFillError::NoUnderlay));
    }
}
