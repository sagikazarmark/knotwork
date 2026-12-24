//! Zoomorph glyph files: one head, tail or foot
//! per `heads/<name>.json`.
//!
//! ```json
//! { "format": "knot-glyph", "format_version": "1.0.0",
//!   "id": "acme.heads.wolf", "kind": "head", "title": "Wolf head", "licence": "CC0-1.0",
//!   "neck": { "at": [0, 0], "direction": [1, 0], "width": 1 },
//!   "paths": ["M 0 -0.5 C … 0 0.5 Z", "M 2 -0.5 a 0.15 0.15 0 1 0 -0.3 0 …Z"] }
//! ```
//!
//! Paths are SVG path data in glyph units (any scale: the glyph is fitted so
//! that `neck.width` becomes the Ribbon's Width). The first contour starts at
//! the neck's left corner (`at + left(direction)·width/2`, left as seen
//! travelling along `direction`, +y down), leaves parallel to `direction`, runs
//! round the glyph and ends at the right corner; its closing segment is the
//! neck opening. Further contours are details (eyes) cut out even-odd.
//! [`knotwork_geom::Glyph::validate`] checks the convention (opening = width ± 5 %,
//! within 15° of the direction).

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, PathEl, Point, Vec2};
use knotwork_geom::{Glyph, GlyphKind, NeckPort};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::dto::{Map, Num};
use crate::{Error, Layout, write_value};

/// The `format` value of a glyph file.
pub const GLYPH_FORMAT: &str = "knot-glyph";
/// The glyph file format version this build writes.
pub const GLYPH_FORMAT_VERSION: &str = "1.0.0";

/// The neck port of a glyph file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "NeckPort"))]
pub struct NeckDto {
    /// Centre of the neck opening.
    pub at: [Num; 2],
    /// Direction out of the Strand into the glyph.
    pub direction: [Num; 2],
    /// Width of the opening (> 0).
    pub width: Num,
}

/// A glyph file (`heads/*.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Glyph"))]
pub struct GlyphDto {
    /// Always `"knot-glyph"`.
    #[cfg_attr(feature = "schemars", schemars(extend("const" = "knot-glyph")))]
    pub format: String,
    /// `1.x.y`.
    pub format_version: String,
    /// `vendor.collection.name`.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^[a-z0-9_-]+(\.[a-z0-9_-]+)+$")))]
    pub id: String,
    /// `"head"`, `"tail"` or `"foot"`.
    pub kind: String,
    /// Display name.
    #[serde(default)]
    pub title: String,
    /// Licence (SPDX id or free text).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Neck port.
    pub neck: NeckDto,
    /// Closed contours as SVG path data.
    pub paths: Vec<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

fn invalid(path: &str, m: impl ToString) -> Error {
    Error::invalid(path, m.to_string())
}

/// Parses a glyph file and validates the neck convention.
pub fn parse_glyph(bytes: &[u8]) -> Result<Glyph, Error> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| Error::Json(e.to_string()))?;
    crate::limits::check_value(&v)?;
    let dto: GlyphDto = serde_json::from_value(v).map_err(|e| invalid("", e))?;
    glyph_from_dto(&dto)
}

/// A validated glyph from its file shape.
pub fn glyph_from_dto(d: &GlyphDto) -> Result<Glyph, Error> {
    if d.format != GLYPH_FORMAT {
        return Err(invalid("/format", "expected \"knot-glyph\""));
    }
    match semver::Version::parse(&d.format_version) {
        Ok(v) if v.major == 1 => {}
        _ => return Err(Error::BadVersion(d.format_version.clone())),
    }
    if !crate::presets::is_valid_id(&d.id) {
        return Err(invalid("/id", "expected vendor.collection.name ([a-z0-9_-] segments)"));
    }
    let kind = GlyphKind::parse(&d.kind).ok_or_else(|| invalid("/kind", "expected head, tail or foot"))?;
    let f = |n: Num, p: &str| if n.0.is_finite() { Ok(n.0) } else { Err(invalid(p, "non-finite number")) };
    let neck = NeckPort {
        at: Point::new(f(d.neck.at[0], "/neck/at")?, f(d.neck.at[1], "/neck/at")?),
        direction: Vec2::new(f(d.neck.direction[0], "/neck/direction")?, f(d.neck.direction[1], "/neck/direction")?),
        width: f(d.neck.width, "/neck/width")?,
    };
    let paths: Vec<&str> = d.paths.iter().map(String::as_str).collect();
    Glyph::from_svg(d.id.clone(), kind, d.title.clone(), neck, &paths).map_err(|e| match e {
        knotwork_geom::GlyphError::BadPath { index } => invalid(&alloc::format!("/paths/{index}"), e),
        _ => invalid("/paths", e),
    })
}

/// The file shape of a glyph: one path string per contour at 4 decimals.
pub fn glyph_to_dto(g: &Glyph) -> GlyphDto {
    let mut paths = Vec::new();
    let mut cur: Vec<PathEl> = Vec::new();
    let flush = |cur: &mut Vec<PathEl>, paths: &mut Vec<String>| {
        if !cur.is_empty() {
            let mut s = String::new();
            knotwork_geom::write_path_elements(&mut s, cur, Vec2::ZERO, 4);
            paths.push(s);
            cur.clear();
        }
    };
    for el in g.body.elements() {
        if matches!(el, PathEl::MoveTo(_)) {
            flush(&mut cur, &mut paths);
        }
        cur.push(*el);
    }
    flush(&mut cur, &mut paths);
    let n = &g.neck;
    GlyphDto {
        format: GLYPH_FORMAT.to_owned(),
        format_version: GLYPH_FORMAT_VERSION.to_owned(),
        id: g.id.clone(),
        kind: g.kind.as_str().to_owned(),
        title: g.title.clone(),
        licence: None,
        neck: NeckDto {
            at: [Num(n.at.x), Num(n.at.y)],
            direction: [Num(n.direction.x), Num(n.direction.y)],
            width: Num(n.width),
        },
        paths,
        ext: Map::new(),
    }
}

/// Writes a glyph file (Pretty layout).
pub fn write_glyph(g: &Glyph) -> Result<Vec<u8>, Error> {
    write_dto(&glyph_to_dto(g))
}

/// Writes a glyph file shape (Pretty layout).
pub fn write_dto(d: &GlyphDto) -> Result<Vec<u8>, Error> {
    let v = serde_json::to_value(d).map_err(|e| Error::Write(e.to_string()))?;
    write_value(&v, Layout::Pretty)
}

/// The SVG path data of a glyph body (for previews).
pub fn glyph_path_data(p: &BezPath, decimals: u8) -> String {
    let mut s = String::new();
    knotwork_geom::write_path_data(&mut s, p, Vec2::ZERO, decimals);
    s
}
