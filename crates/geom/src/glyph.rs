//! Zoomorph glyphs: heads, tails and feet drawn as
//! closed paths in a local frame with a **neck port**, fitted at a Zoomorph
//! Termination's anchor frame so that the neck is the Ribbon's Width and the
//! glyph continues the Strand's tangent.
//!
//! **Convention.** Glyph paths are SVG path data in glyph units. The neck port
//! is a point, a unit direction pointing *out of the Strand into the glyph*
//! and a width. The first contour starts at the neck's left corner (`at +
//! left(direction)·width/2`, left as seen travelling along `direction` on
//! screen, +y down), runs round the glyph leaving the neck parallel to
//! `direction`, and ends at the right corner; its closing segment is the neck
//! opening (where the Ribbon joins, so it carries no outline). Further contours
//! are details — eyes, nostrils — cut out of the body (even-odd).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use kurbo::{Affine, BezPath, ParamCurve, ParamCurveDeriv, PathEl, PathSeg, Point, Rect, Shape, Vec2};

use crate::StrandEnd;
use crate::geo::left;
use crate::ribbon::el_end;

/// What a glyph depicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GlyphKind {
    /// An animal head.
    Head,
    /// A tail.
    Tail,
    /// A foot, paw or other limb.
    Foot,
}

impl GlyphKind {
    /// `"head"`, `"tail"` or `"foot"`.
    pub fn as_str(self) -> &'static str {
        match self {
            GlyphKind::Head => "head",
            GlyphKind::Tail => "tail",
            GlyphKind::Foot => "foot",
        }
    }

    /// Parses [`Self::as_str`].
    pub fn parse(s: &str) -> Option<GlyphKind> {
        match s {
            "head" => Some(GlyphKind::Head),
            "tail" => Some(GlyphKind::Tail),
            "foot" => Some(GlyphKind::Foot),
            _ => None,
        }
    }
}

/// Where a glyph joins its Strand, in glyph units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NeckPort {
    /// Centre of the neck opening.
    pub at: Point,
    /// Unit direction out of the Strand into the glyph.
    pub direction: Vec2,
    /// Width of the opening.
    pub width: f64,
}

/// A head, tail or foot.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// Id, `vendor.collection.name` (built-ins are `knot.heads.*`, `knot.tails.*`, `knot.feet.*`).
    pub id: String,
    /// What it depicts.
    pub kind: GlyphKind,
    /// Human-readable name.
    pub title: String,
    /// Neck port.
    pub neck: NeckPort,
    /// Closed contours (see the module documentation for the convention).
    pub body: BezPath,
}

/// Why a glyph was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum GlyphError {
    /// SVG path data that does not parse.
    BadPath {
        /// Index of the path.
        index: usize,
    },
    /// No contour, or an open one.
    NotClosed,
    /// A neck width that is not positive, or a zero direction.
    BadNeck,
    /// The first contour does not start and end at the neck's corners (within
    /// 5 % of the neck width), so the opening does not match the declared width.
    NeckMismatch {
        /// Opening measured between the contour's first and last point, in neck widths.
        opening: f64,
    },
    /// The outline does not leave the neck within 15° of its direction (the
    /// Strand's tangent would kink at the port).
    NeckKink {
        /// Worst angle in degrees.
        angle_deg: f64,
    },
}

impl fmt::Display for GlyphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlyphError::BadPath { index } => write!(f, "path {index} is not valid SVG path data"),
            GlyphError::NotClosed => f.write_str("every contour must be closed (end with Z)"),
            GlyphError::BadNeck => f.write_str("the neck needs a positive width and a non-zero direction"),
            GlyphError::NeckMismatch { opening } => write!(
                f,
                "the first contour must start and end at the neck's corners: its opening is {opening:.3} neck widths (1 ± 5 %)"
            ),
            GlyphError::NeckKink { angle_deg } => {
                write!(f, "the outline leaves the neck at {angle_deg:.1}° to its direction (at most 15°)")
            }
        }
    }
}

impl core::error::Error for GlyphError {}

fn seg_dir(s: &PathSeg, t: f64) -> Vec2 {
    let d = match s {
        PathSeg::Line(l) => l.p1 - l.p0,
        PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
        PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
    };
    if d.hypot() > 1e-12 {
        d / d.hypot()
    } else {
        let e = s.end() - s.start();
        if e.hypot() > 1e-12 { e / e.hypot() } else { Vec2::ZERO }
    }
}

/// Elements of the first contour (MoveTo … before ClosePath) and the rest.
fn split_first(body: &BezPath) -> (Vec<PathEl>, Vec<PathEl>) {
    let els = body.elements();
    let end = els.iter().position(|e| matches!(e, PathEl::ClosePath)).unwrap_or(els.len());
    let rest = els.get(end + 1..).unwrap_or(&[]).to_vec();
    (els[..end].to_vec(), rest)
}

impl Glyph {
    /// A glyph from SVG path data (all contours closed), validated.
    pub fn from_svg(
        id: impl Into<String>,
        kind: GlyphKind,
        title: impl Into<String>,
        neck: NeckPort,
        paths: &[&str],
    ) -> Result<Glyph, GlyphError> {
        let mut body = BezPath::new();
        for (index, d) in paths.iter().enumerate() {
            let p = BezPath::from_svg(d).map_err(|_| GlyphError::BadPath { index })?;
            body.extend(p.iter());
        }
        let g = Glyph { id: id.into(), kind, title: title.into(), neck, body };
        g.validate()?;
        Ok(g)
    }

    /// Checks the convention: closed contours, the first contour's ends at the
    /// neck corners (opening = width ± 5 %), leaving and arriving within 15° of
    /// the neck direction.
    pub fn validate(&self) -> Result<(), GlyphError> {
        let n = &self.neck;
        let dl = n.direction.hypot();
        if !(n.width > 0.0 && n.width.is_finite() && dl > 1e-9 && dl.is_finite()) {
            return Err(GlyphError::BadNeck);
        }
        let d = n.direction / dl;
        let els = self.body.elements();
        if els.is_empty() {
            return Err(GlyphError::NotClosed);
        }
        // Every MoveTo starts a contour that must end in ClosePath.
        let mut open = false;
        for e in els {
            match e {
                PathEl::MoveTo(_) => {
                    if open {
                        return Err(GlyphError::NotClosed);
                    }
                    open = true;
                }
                PathEl::ClosePath => open = false,
                _ => {}
            }
        }
        if open {
            return Err(GlyphError::NotClosed);
        }
        let (first, _) = split_first(&self.body);
        let segs: Vec<PathSeg> = BezPath::from_vec(first).segments().collect();
        let (Some(a), Some(b)) = (segs.first(), segs.last()) else { return Err(GlyphError::NotClosed) };
        let (pa, pb) = (a.start(), b.end());
        let half = 0.5 * n.width;
        let want_a = n.at + left(d) * half;
        let want_b = n.at - left(d) * half;
        let opening = (pa - pb).hypot() / n.width;
        if (pa - want_a).hypot() > 0.05 * n.width || (pb - want_b).hypot() > 0.05 * n.width {
            return Err(GlyphError::NeckMismatch { opening });
        }
        let ang = |v: Vec2| libm::acos(v.dot(d).clamp(-1.0, 1.0)).to_degrees();
        // Leaves the neck into the glyph; arrives back out of it.
        let worst = ang(seg_dir(a, 0.0)).max(ang(-seg_dir(b, 1.0)));
        if worst > 15.0 {
            return Err(GlyphError::NeckKink { angle_deg: worst });
        }
        Ok(())
    }

    /// The outline to stroke with kerbs: the first contour without its neck
    /// opening, plus every detail contour.
    pub fn edge(&self) -> BezPath {
        let (first, rest) = split_first(&self.body);
        let mut p = BezPath::from_vec(first);
        p.extend(rest);
        p
    }

    /// Bounding box in glyph units.
    pub fn bounds(&self) -> Rect {
        self.body.bounding_box()
    }

    /// The body with its neck opening pushed back into the Strand by
    /// `overlap` neck widths, so that the fill covers the Ribbon's end (no
    /// anti-aliased seam at the port).
    fn overlapped_body(&self, overlap: f64) -> BezPath {
        let (first, rest) = split_first(&self.body);
        let n = &self.neck;
        let d = n.direction / n.direction.hypot().max(1e-12);
        let back = d * (overlap * n.width);
        let mut p = BezPath::from_vec(first);
        let (start, end) = match (p.elements().first(), p.elements().last().and_then(el_end)) {
            (Some(PathEl::MoveTo(s)), Some(e)) => (*s, e),
            _ => return self.body.clone(),
        };
        p.line_to(end - back);
        p.line_to(start - back);
        p.close_path();
        p.extend(rest);
        p
    }
}

/// How far a fitted glyph's fill reaches back over the Ribbon, in neck widths.
const NECK_OVERLAP: f64 = 0.15;

/// A glyph reference as a Zoomorph Termination stores it:
/// `<id>[;mirror][;rotate=<degrees>]` — `knot.heads.hound;mirror`. `mirror`
/// reflects the glyph across its neck axis (a head looking the other way);
/// `rotate` turns it about the neck centre by up to ±30° (which bends the
/// Strand's tangent at the port by as much).
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphRef {
    /// Glyph id.
    pub id: String,
    /// Reflect across the neck axis.
    pub mirror: bool,
    /// Extra turn in degrees, clamped to ±30.
    pub rotate_deg: f64,
}

impl GlyphRef {
    /// Parses a reference; unknown modifiers are ignored.
    pub fn parse(s: &str) -> GlyphRef {
        let mut parts = s.split(';');
        let id = parts.next().unwrap_or("").trim().to_string();
        let mut r = GlyphRef { id, mirror: false, rotate_deg: 0.0 };
        for p in parts {
            let p = p.trim();
            if p == "mirror" {
                r.mirror = true;
            } else if let Some(v) = p.strip_prefix("rotate=")
                && let Ok(v) = v.trim().parse::<f64>()
                && v.is_finite()
            {
                r.rotate_deg = v.clamp(-30.0, 30.0);
            }
        }
        r
    }
}

impl fmt::Display for GlyphRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.id)?;
        if self.mirror {
            f.write_str(";mirror")?;
        }
        if self.rotate_deg != 0.0 {
            write!(f, ";rotate={}", self.rotate_deg)?;
        }
        Ok(())
    }
}

/// A glyph placed at a Strand end.
#[derive(Clone, Debug, PartialEq)]
pub struct FittedGlyph {
    /// Glyph id.
    pub id: String,
    /// Glyph units → Scene mm.
    pub transform: Affine,
    /// Closed contours in mm (fill even-odd).
    pub body: BezPath,
    /// Outline without the neck opening, plus details (kerb strokes).
    pub edge: BezPath,
    /// The fitted neck's centre, unit direction and width in mm.
    pub neck: NeckPort,
}

/// Fits a glyph at an end's anchor frame: neck centre on `end.at`,
/// neck direction along `end.tangent`, neck width `end.width_mm` — exactly, so
/// well within the ±5 % tolerance — with the reference's mirror and turn.
/// Glyphs are kept upright: one whose top (the left of its neck direction)
/// would face down the page is mirrored, and `;mirror` flips that choice.
pub fn fit_glyph(glyph: &Glyph, end: &StrandEnd, r: &GlyphRef) -> FittedGlyph {
    let n = &glyph.neck;
    let d = n.direction / n.direction.hypot().max(1e-12);
    let s = end.width_mm / n.width;
    let t = end.tangent / end.tangent.hypot().max(1e-12);
    let mut a = Affine::translate(-n.at.to_vec2());
    a = Affine::rotate(-libm::atan2(d.y, d.x)) * a;
    // Upright: a glyph whose top would face down the page (a Strand ending
    // leftwards) is mirrored; `;mirror` flips that choice.
    let upright = t.x < -1e-9;
    if r.mirror != upright {
        a = Affine::scale_non_uniform(1.0, -1.0) * a;
    }
    a = Affine::rotate(-r.rotate_deg.clamp(-30.0, 30.0).to_radians()) * a;
    a = Affine::scale(s) * a;
    a = Affine::rotate(libm::atan2(t.y, t.x)) * a;
    a = Affine::translate(end.at.to_vec2()) * a;
    let mut body = glyph.overlapped_body(NECK_OVERLAP);
    body.apply_affine(a);
    let mut edge = glyph.edge();
    edge.apply_affine(a);
    let dir = a.as_coeffs();
    let dv = Vec2::new(dir[0] * d.x + dir[2] * d.y, dir[1] * d.x + dir[3] * d.y);
    FittedGlyph {
        id: glyph.id.clone(),
        transform: a,
        body,
        edge,
        neck: NeckPort { at: a * n.at, direction: dv / dv.hypot().max(1e-12), width: end.width_mm },
    }
}

/// Glyphs by id.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GlyphLibrary {
    /// The glyphs.
    pub glyphs: BTreeMap<String, Glyph>,
}

impl GlyphLibrary {
    /// An empty library.
    pub fn new() -> GlyphLibrary {
        GlyphLibrary::default()
    }

    /// Adds (or replaces) a glyph.
    pub fn insert(&mut self, g: Glyph) {
        self.glyphs.insert(g.id.clone(), g);
    }

    /// The glyph with this id.
    pub fn get(&self, id: &str) -> Option<&Glyph> {
        self.glyphs.get(id)
    }

    /// The built-in CC0 library: schematic `knot.heads.hound`,
    /// `knot.heads.bird`, `knot.heads.serpent`, `knot.tails.fish` and
    /// `knot.feet.claw`, each with its neck at the origin pointing along +x,
    /// one unit wide.
    pub fn builtin() -> GlyphLibrary {
        let mut lib = GlyphLibrary::new();
        let neck = NeckPort { at: Point::ZERO, direction: Vec2::new(1.0, 0.0), width: 1.0 };
        for (id, kind, title, paths) in BUILTIN {
            if let Ok(g) = Glyph::from_svg(*id, *kind, *title, neck, paths) {
                lib.insert(g);
            }
        }
        lib
    }
}

/// An eye: a circle of radius `r` (diameter `d`) whose rightmost point is
/// `(x, y)`, as two half arcs.
macro_rules! eye {
    ($x:literal, $y:literal, $r:literal, $d:literal) => {
        concat!("M ", $x, " ", $y, " a ", $r, " ", $r, " 0 1 0 -", $d, " 0 a ", $r, " ", $r, " 0 1 0 ", $d, " 0 Z")
    };
}

type BuiltinGlyph = (&'static str, GlyphKind, &'static str, &'static [&'static str]);

/// The built-in glyphs (drawn for Knotwork, CC0). Glyph units: the neck is one
/// unit wide at the origin and the glyph extends along +x.
const BUILTIN: &[BuiltinGlyph] = &[
    (
        "knot.heads.hound",
        GlyphKind::Head,
        "Hound head",
        &[
            "M 0 -0.5 C 0.45 -0.5 0.7 -0.75 0.95 -1.0 L 0.85 -1.95 C 1.2 -1.65 1.45 -1.35 1.6 -1.05 \
             C 2.0 -0.98 2.45 -0.8 2.95 -0.55 C 3.3 -0.42 3.35 -0.18 3.1 -0.08 L 2.35 -0.06 \
             L 3.0 0.28 C 2.9 0.5 2.55 0.58 2.0 0.56 C 1.3 0.54 0.55 0.5 0 0.5 Z",
            eye!("2.0", "-0.52", "0.15", "0.3"),
        ],
    ),
    (
        "knot.heads.bird",
        GlyphKind::Head,
        "Bird head",
        &[
            "M 0 -0.5 C 0.55 -0.5 0.9 -0.9 1.45 -1.02 C 2.05 -1.12 2.45 -0.85 2.62 -0.45 \
             C 3.25 -0.42 3.65 -0.1 3.52 0.4 C 3.35 0.12 3.0 0.02 2.62 0.08 \
             C 2.3 0.38 1.8 0.6 1.2 0.6 C 0.7 0.6 0.4 0.5 0 0.5 Z",
            eye!("1.99", "-0.48", "0.14", "0.28"),
        ],
    ),
    (
        "knot.heads.serpent",
        GlyphKind::Head,
        "Serpent head",
        &[
            "M 0 -0.5 C 0.8 -0.5 1.2 -0.85 1.9 -0.85 C 2.6 -0.85 3.0 -0.45 3.0 -0.06 L 3.6 -0.06 \
             L 3.85 -0.3 L 3.68 0 L 3.85 0.3 L 3.6 0.06 L 3.0 0.06 C 3.0 0.45 2.6 0.85 1.9 0.85 \
             C 1.2 0.85 0.8 0.5 0 0.5 Z",
            eye!("2.28", "-0.35", "0.13", "0.26"),
        ],
    ),
    (
        "knot.tails.fish",
        GlyphKind::Tail,
        "Fish tail",
        &["M 0 -0.5 C 0.6 -0.5 1.0 -0.6 1.4 -0.9 L 2.6 -1.7 C 2.4 -1.0 2.25 -0.4 2.0 0 \
           C 2.25 0.4 2.4 1.0 2.6 1.7 L 1.4 0.9 C 1.0 0.6 0.6 0.5 0 0.5 Z"],
    ),
    (
        "knot.feet.claw",
        GlyphKind::Foot,
        "Three-toed claw",
        &["M 0 -0.5 C 0.6 -0.5 0.9 -0.6 1.2 -0.8 L 2.3 -1.3 C 2.5 -1.32 2.55 -1.1 2.42 -1.02 L 1.65 -0.45 \
           L 2.7 -0.28 C 2.88 -0.22 2.88 0.02 2.7 0.06 L 1.65 0.18 L 2.42 0.8 C 2.55 0.9 2.45 1.12 2.28 1.06 \
           L 1.15 0.75 C 0.8 0.56 0.5 0.5 0 0.5 Z"],
    ),
];

/// The built-in glyphs' ids, kinds and titles.
pub fn builtin_glyph_ids() -> impl Iterator<Item = (&'static str, GlyphKind, &'static str)> {
    BUILTIN.iter().map(|(id, k, t, _)| (*id, *k, *t))
}
