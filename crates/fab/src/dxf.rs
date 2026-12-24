//! DXF writer, feature `dxf`.
//!
//! A small, deterministic ASCII DXF writer — HEADER, TABLES (LTYPE, LAYER),
//! ENTITIES — with two flavours:
//!
//! * [`DxfFlavour::R13Flat`] — `$ACADVER = AC1012` for Silhouette Studio Basic
//!   Edition: every entity on layer `0`, no BLOCKS section, no groups;
//! * [`DxfFlavour::R2000Layered`] — `$ACADVER = AC1015` for CAM: one layer per
//!   operation (`CUT`, `SCORE`, `ENGRAVE`, `REG` with ACI 1, 5, 7, 30 by
//!   default, or the Profile's names and colours).
//!
//! Both declare millimetres (`$INSUNITS = 4`, `$MEASUREMENT = 1`) and the
//! extents (`$EXTMIN`/`$EXTMAX` = the bounds), and write only LINE, ARC and
//! LWPOLYLINE (closed flag set on closed contours; arcs as bulges from
//! `knotwork_geom::to_arc_polyline`). Scene
//! coordinates are +y down; DXF is +y up, so `y' = y_min + y_max − y` (the
//! extents stay the bounds) and bulges change sign. Numbers are fixed-point
//! (3 decimals for coordinates, 6 for bulges and angles); handles are
//! sequential; the same input gives the same bytes.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::Layer;
use knotwork_geom::kurbo::{Point, Rect};

use crate::Error;
use crate::prepare::Layered;
use crate::profile::{DxfFlavour, OPERATIONS, Profile};
use knotwork_geom::kurbo::Vec2;
use knotwork_geom::{ArcPolyline, to_arc_polyline};

/// A DXF layer: name and AutoCAD Colour Index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DxfLayer {
    /// Layer name.
    pub name: String,
    /// ACI colour (1 red, 5 blue, 7 white/black, 30 orange).
    pub aci: u8,
}

/// Which entities carry the geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DxfEntities {
    /// One LWPOLYLINE per contour, arcs as bulges (default; keeps contours
    /// joined, as Easel and LightBurn want).
    #[default]
    Polylines,
    /// One LINE or ARC per segment (for importers without LWPOLYLINE).
    LinesAndArcs,
}

/// The default layer of an operation in the 2000 flavour.
pub fn default_dxf_layer(op: Layer) -> DxfLayer {
    let (name, aci) = match op {
        Layer::Cut => ("CUT", 1),
        Layer::Score => ("SCORE", 5),
        Layer::Engrave => ("ENGRAVE", 7),
        Layer::Registration => ("REG", 30),
        _ => ("0", 7),
    };
    DxfLayer { name: name.to_string(), aci }
}

/// Writes `layered` as DXF with the default layer names of `flavour`: `0` for R13
/// flat; `CUT`/`SCORE`/`ENGRAVE`/`REG` for
/// 2000. Curves are converted to lines and arcs within `tol_mm`.
pub fn laser_dxf(layered: &Layered, flavour: DxfFlavour, tol_mm: f64) -> Result<Vec<u8>, Error> {
    let layers: Vec<(DxfLayer, Vec<ArcPolyline>)> = OPERATIONS
        .iter()
        .map(|&op| {
            let l = match flavour {
                DxfFlavour::R13Flat => DxfLayer { name: "0".into(), aci: 7 },
                DxfFlavour::R2000Layered => default_dxf_layer(op),
            };
            (l, polylines(layered, op, tol_mm))
        })
        .collect();
    write_dxf(&layers, layered.bounds, flavour, DxfEntities::Polylines)
}

/// Writes `layered` with the Profile's DXF flavour (default 2000) and layer
/// names/colours; tool layers that never output (LightBurn T1) are omitted.
pub fn profile_dxf(layered: &Layered, profile: &Profile, tol_mm: f64) -> Result<Vec<u8>, Error> {
    let flavour = profile.dxf.unwrap_or(DxfFlavour::R2000Layered);
    let mut layers = Vec::new();
    for &op in &OPERATIONS {
        let spec = profile.layer(op);
        if spec.is_some_and(|s| !s.output) {
            continue;
        }
        let l = match (flavour, spec) {
            (DxfFlavour::R13Flat, _) => DxfLayer { name: "0".into(), aci: 7 },
            (_, Some(s)) => DxfLayer { name: s.dxf_name.to_string(), aci: s.aci },
            (_, None) => default_dxf_layer(op),
        };
        layers.push((l, polylines(layered, op, tol_mm)));
    }
    write_dxf(&layers, layered.bounds, flavour, DxfEntities::Polylines)
}

fn polylines(layered: &Layered, op: Layer, tol_mm: f64) -> Vec<ArcPolyline> {
    layered.layer(op).iter().flat_map(|p| to_arc_polyline(p, tol_mm)).collect()
}

/// Fixed-point number, never `-0`, never NaN.
fn num(v: f64, dp: i32) -> String {
    let k = libm::pow(10.0, f64::from(dp));
    let mut r = if v.is_finite() { libm::round(v * k) / k } else { 0.0 };
    if r == 0.0 {
        r = 0.0;
    }
    format!("{r:.prec$}", prec = dp as usize)
}

struct W {
    out: String,
    handle: u32,
}

impl W {
    fn pair(&mut self, code: u16, value: &str) {
        self.out.push_str(&format!("{code:>3}\n{value}\n"));
    }
    fn handle(&mut self) {
        let h = format!("{:X}", self.handle);
        self.handle += 1;
        self.pair(5, &h);
    }
    fn xy(&mut self, code: u16, p: Point) {
        self.pair(code, &num(p.x, 3));
        self.pair(code + 10, &num(p.y, 3));
    }
    fn xyz(&mut self, code: u16, p: Point) {
        self.xy(code, p);
        self.pair(code + 20, "0.0");
    }
    fn entity(&mut self, kind: &str, layer: &str) {
        self.pair(0, kind);
        self.handle();
        self.pair(100, "AcDbEntity");
        self.pair(8, layer);
    }
}

/// Writes DXF from layers of arc polylines (Scene mm, +y down) — the
/// low-level entry the Profile and geom paths share. Errors only when the
/// bounds are not finite.
pub fn write_dxf(
    layers: &[(DxfLayer, Vec<ArcPolyline>)],
    bounds: Rect,
    flavour: DxfFlavour,
    entities: DxfEntities,
) -> Result<Vec<u8>, Error> {
    if ![bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|v| v.is_finite()) {
        return Err(Error::InvalidGeometry("non-finite bounds"));
    }
    let flip = bounds.y0 + bounds.y1;
    let map = |p: Point| Point::new(p.x, flip - p.y);
    let mut w = W { out: String::new(), handle: 0x10 };

    // Layer table entries (unique names, first colour wins), plus layer 0.
    let mut table: Vec<DxfLayer> = alloc::vec![DxfLayer { name: "0".into(), aci: 7 }];
    for (l, _) in layers {
        if !table.iter().any(|t| t.name == l.name) {
            table.push(l.clone());
        }
    }

    // Entities first (into a buffer) so $HANDSEED is known.
    let mut ents = W { out: String::new(), handle: 0x100 };
    for (l, polys) in layers {
        for p in polys {
            let verts: Vec<(Point, f64)> = p.vertices.iter().map(|(at, b)| (map(*at), -b)).collect();
            if verts.len() < 2 && !(p.closed && !verts.is_empty()) {
                continue;
            }
            match entities {
                DxfEntities::Polylines => {
                    ents.entity("LWPOLYLINE", &l.name);
                    ents.pair(100, "AcDbPolyline");
                    ents.pair(90, &verts.len().to_string());
                    ents.pair(70, if p.closed { "1" } else { "0" });
                    for (at, b) in &verts {
                        ents.xy(10, *at);
                        if *b != 0.0 {
                            ents.pair(42, &num(*b, 6));
                        }
                    }
                }
                DxfEntities::LinesAndArcs => {
                    let n = verts.len();
                    let segs = if p.closed { n } else { n - 1 };
                    for i in 0..segs {
                        let (a, b) = (verts[i].0, verts[(i + 1) % n].0);
                        let bulge = verts[i].1;
                        match bulge_arc(a, b, bulge) {
                            Some((c, r)) => {
                                let (s, e) = if bulge > 0.0 { (a, b) } else { (b, a) };
                                let deg = |p: Point| {
                                    let d = libm::atan2(p.y - c.y, p.x - c.x).to_degrees();
                                    if d < 0.0 { d + 360.0 } else { d }
                                };
                                ents.entity("ARC", &l.name);
                                ents.pair(100, "AcDbCircle");
                                ents.xyz(10, c);
                                ents.pair(40, &num(r, 6));
                                ents.pair(100, "AcDbArc");
                                ents.pair(50, &num(deg(s), 6));
                                ents.pair(51, &num(deg(e), 6));
                            }
                            None => {
                                ents.entity("LINE", &l.name);
                                ents.pair(100, "AcDbLine");
                                ents.xyz(10, a);
                                ents.xyz(11, b);
                            }
                        }
                    }
                }
            }
        }
    }

    // HEADER
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    w.pair(9, "$ACADVER");
    w.pair(1, flavour.acadver());
    w.pair(9, "$INSUNITS");
    w.pair(70, "4");
    w.pair(9, "$MEASUREMENT");
    w.pair(70, "1");
    w.pair(9, "$EXTMIN");
    w.xyz(10, Point::new(bounds.x0, bounds.y0));
    w.pair(9, "$EXTMAX");
    w.xyz(10, Point::new(bounds.x1, bounds.y1));
    w.pair(9, "$HANDSEED");
    let seed = format!("{:X}", ents.handle);
    w.pair(5, &seed);
    w.pair(0, "ENDSEC");

    // TABLES: LTYPE (CONTINUOUS), LAYER.
    w.pair(0, "SECTION");
    w.pair(2, "TABLES");
    w.pair(0, "TABLE");
    w.pair(2, "LTYPE");
    w.handle();
    w.pair(100, "AcDbSymbolTable");
    w.pair(70, "1");
    w.pair(0, "LTYPE");
    w.handle();
    w.pair(100, "AcDbSymbolTableRecord");
    w.pair(100, "AcDbLinetypeTableRecord");
    w.pair(2, "CONTINUOUS");
    w.pair(70, "0");
    w.pair(3, "Solid line");
    w.pair(72, "65");
    w.pair(73, "0");
    w.pair(40, "0.0");
    w.pair(0, "ENDTAB");
    w.pair(0, "TABLE");
    w.pair(2, "LAYER");
    w.handle();
    w.pair(100, "AcDbSymbolTable");
    w.pair(70, &table.len().to_string());
    for l in &table {
        w.pair(0, "LAYER");
        w.handle();
        w.pair(100, "AcDbSymbolTableRecord");
        w.pair(100, "AcDbLayerTableRecord");
        w.pair(2, &l.name);
        w.pair(70, "0");
        w.pair(62, &l.aci.to_string());
        w.pair(6, "CONTINUOUS");
    }
    w.pair(0, "ENDTAB");
    w.pair(0, "ENDSEC");

    // ENTITIES
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    w.out.push_str(&ents.out);
    w.pair(0, "ENDSEC");
    w.pair(0, "EOF");
    Ok(w.out.into_bytes())
}

/// Centre and radius of a bulged segment from `from` to `to` (`None` for a
/// straight or degenerate one). Positive bulges turn counter-clockwise in the
/// points' own frame (x right, y up), as in `knotwork_geom::ArcPolyline`.
pub fn bulge_arc(from: Point, to: Point, bulge: f64) -> Option<(Point, f64)> {
    if bulge == 0.0 || !bulge.is_finite() {
        return None;
    }
    let chord = to - from;
    let len = chord.hypot();
    if len < 1e-12 {
        return None;
    }
    let half = len / 2.0;
    let left = Vec2::new(-chord.y, chord.x) / len;
    let centre = from.midpoint(to) + left * (half * (1.0 - bulge * bulge) / (2.0 * bulge));
    Some((centre, half * (1.0 + bulge * bulge) / (2.0 * bulge.abs())))
}
