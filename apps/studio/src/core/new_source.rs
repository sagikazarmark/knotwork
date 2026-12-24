//! Document ▸ New for the Polar and lattice Sources (in the
//! editor): what the New dialog asks for and the Document it makes. Pure.

use knotwork_core::{
    Axis, Break, Cell, Design, Half, LatticeExtent, LatticeSource, Pivot, PolarKind, PolarSource, Source, Wrap,
};
use knotwork_format::Document;
use knotwork_geom::Style;

use super::ops::Op;

/// Largest side offered by the dialog (the core allows more; the editor
/// stays responsive up to here).
pub const MAX_SIDE: u32 = 120;

/// A numeric field's accepted range and step. Shared by creation and Grid
/// resize so HTML hints and submission validation cannot disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeRule {
    /// Smallest value, in half steps.
    pub min: Half,
    /// Largest value, in whole steps.
    pub max: u32,
    /// Whether half steps are allowed.
    pub half: bool,
}

impl SizeRule {
    /// A whole-number field, including both endpoints.
    pub const fn whole(min: u32, max: u32) -> Self {
        Self { min: Half::int(min), max, half: false }
    }

    /// Annuli can start at half a ring.
    pub const ANNULUS: Self = Self { min: Half(1), max: MAX_SIDE, half: true };

    /// Parse a retained draft without rounding or clamping. Errors name the
    /// field and can be rendered beside it in the current UI language.
    pub fn parse(self, value: &str, field: &'static str) -> Result<Half, crate::i18n::Msg> {
        let error = |id| crate::i18n::Msg::new(id).arg("field", crate::i18n::t(field));
        let value = value.trim();
        if value.is_empty() {
            return Err(error("creation-required"));
        }
        let n = value
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or_else(|| error("creation-number"))?;
        if (n * if self.half { 2.0 } else { 1.0 }).fract() != 0.0 {
            return Err(error(if self.half { "creation-half" } else { "creation-whole" }));
        }
        if n < f64::from(self.min.0) / 2.0 || n > f64::from(self.max) {
            return Err(error("creation-range").arg("min", self.min.to_string()).arg("max", self.max));
        }
        Ok(Half((n * 2.0) as u32))
    }
}

/// The Polar kinds offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolarChoice {
    /// Rings around a hole (half rings allowed).
    Annulus,
    /// A centre vertex plus rings.
    Disc,
    /// A central `k`-gon plus rings.
    Rosette,
}

/// The lattices offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatticeChoice {
    /// A triangle of the triangular lattice, `side` points a side.
    Triangle,
    /// A hexagonal region of the honeycomb, `radius`.
    Hexagon,
    /// A Grid at 45°.
    Tilted,
}

/// The wraps offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapChoice {
    /// Left and right glued (a band round a bangle).
    CylinderAround,
    /// Top and bottom glued.
    CylinderUp,
    /// Both glued.
    Torus,
}

/// What Document ▸ New makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NewSpec {
    /// A Polar Source.
    Polar {
        /// Kind.
        kind: PolarChoice,
        /// Sectors.
        sectors: u32,
        /// Rings (half steps for an annulus).
        rings: Half,
        /// Rosette corners.
        k: u32,
    },
    /// A triangular, honeycomb or tilted lattice.
    Lattice {
        /// Which.
        kind: LatticeChoice,
        /// Triangle side, hexagon radius, or tilted columns.
        a: u32,
        /// Tilted rows (unused otherwise).
        b: u32,
    },
    /// A wrapped square lattice.
    Wrapped {
        /// Which wrap.
        wrap: WrapChoice,
        /// Columns.
        cols: u32,
        /// Rows.
        rows: u32,
    },
}

impl Default for NewSpec {
    fn default() -> Self {
        NewSpec::Polar { kind: PolarChoice::Annulus, sectors: 12, rings: Half::int(3), k: 3 }
    }
}

/// Why a spec cannot be built; message ids with their arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewError {
    /// A size outside `1..=MAX_SIDE` (or fewer than 3 sectors).
    Range,
    /// Disc and rosette need whole rings.
    WholeRings,
    /// The rosette's corners must divide the sectors (k ≥ 3).
    RosetteK,
    /// The core refused it.
    Core(String),
}

impl NewError {
    /// The message id shown inline.
    pub fn message_id(&self) -> &'static str {
        match self {
            NewError::Range => "new-err-range",
            NewError::WholeRings => "new-err-whole-rings",
            NewError::RosetteK => "new-err-rosette-k",
            NewError::Core(_) => "new-err-core",
        }
    }
}

impl NewSpec {
    /// The Design, validated.
    pub fn design(&self) -> Result<Design, NewError> {
        let d = self.validated_design()?;
        d.weave().map_err(|e| NewError::Core(e.to_string()))?;
        Ok(d)
    }

    /// Validate constructor parameters without tracing the Knot. Creation
    /// forms use this while typing; the editor derives large Knots in slices.
    pub fn validated_design(&self) -> Result<Design, NewError> {
        let ok = |v: u32| (1..=MAX_SIDE).contains(&v);
        let d = match *self {
            NewSpec::Polar { kind, sectors, rings, k } => {
                if !(3..=MAX_SIDE).contains(&sectors) || rings.0 == 0 || rings.ceil() > MAX_SIDE {
                    return Err(NewError::Range);
                }
                let src = match kind {
                    PolarChoice::Annulus => PolarSource::annulus(sectors, rings),
                    PolarChoice::Disc | PolarChoice::Rosette if !rings.is_integer() => {
                        return Err(NewError::WholeRings);
                    }
                    PolarChoice::Disc => PolarSource::disc(sectors, rings.ceil()),
                    PolarChoice::Rosette => {
                        if k < 3 || !sectors.is_multiple_of(k) {
                            return Err(NewError::RosetteK);
                        }
                        PolarSource::rosette(sectors, rings.ceil(), k)
                    }
                };
                src.validate().map_err(|e| NewError::Core(e.to_string()))?;
                Design::polar(src)
            }
            NewSpec::Lattice { kind, a, b } => {
                if !ok(a) || (kind == LatticeChoice::Tilted && !ok(b)) {
                    return Err(NewError::Range);
                }
                let l = match kind {
                    LatticeChoice::Triangle => LatticeSource::triangle(a),
                    LatticeChoice::Hexagon => LatticeSource::hexagon(a),
                    LatticeChoice::Tilted => LatticeSource::tilted(a, b),
                };
                l.validate().map_err(|e| NewError::Core(e.to_string()))?;
                Design::lattice(l)
            }
            NewSpec::Wrapped { wrap, cols, rows } => {
                if !ok(cols) || !ok(rows) {
                    return Err(NewError::Range);
                }
                let w = match wrap {
                    WrapChoice::CylinderAround => Wrap::Cylinder { axis: Axis::Y },
                    WrapChoice::CylinderUp => Wrap::Cylinder { axis: Axis::X },
                    WrapChoice::Torus => Wrap::Torus,
                };
                let l = LatticeSource::wrapped(cols, rows, w);
                l.validate().map_err(|e| NewError::Core(e.to_string()))?;
                Design::lattice(l)
            }
        };
        Ok(d)
    }

    /// A new Untitled Document with the default Style.
    pub fn document(&self) -> Result<Document, NewError> {
        Ok(Document::new(self.design()?, Style::default()))
    }
}

/// The two sizes the Design panel edits on a Polar or lattice Source:
/// sectors × rings (Polar), side or radius (triangle, hexagon; `b` unused),
/// `a × b` (tilted, wrapped, parallelogram). `None` for other Sources.
pub fn source_size(source: &Source) -> Option<(u32, Half, bool)> {
    match source {
        Source::Polar(p) => Some((p.sectors, p.rings, true)),
        Source::Lattice(l) => Some(match l.extent {
            LatticeExtent::Rect { cols, rows } => (cols, Half::int(rows), true),
            LatticeExtent::Parallelogram { a, b } => (a, Half::int(b), true),
            LatticeExtent::Triangle { side } => (side, Half::int(1), false),
            LatticeExtent::Hexagon { radius } => (radius, Half::int(1), false),
        }),
        _ => None,
    }
}

/// Resizes a Polar or lattice Source after creation (one undo entry,
/// [`Op::SetSource`]): Breaks and Masks that still have a place are kept,
/// the others dropped (and restored by undo).
pub fn resize_op(design: &Design, a: u32, b: Half) -> Result<Op, NewError> {
    let ok = |v: u32| (1..=MAX_SIDE).contains(&v);
    let mut next = match &design.source {
        Source::Polar(p) => {
            if !(3..=MAX_SIDE).contains(&a) || b.0 == 0 || b.ceil() > MAX_SIDE {
                return Err(NewError::Range);
            }
            if !matches!(p.kind, PolarKind::Annulus) && !b.is_integer() {
                return Err(NewError::WholeRings);
            }
            if let PolarKind::Rosette { k } = p.kind
                && !a.is_multiple_of(k)
            {
                return Err(NewError::RosetteK);
            }
            Source::Polar(PolarSource {
                sectors: a,
                rings: b,
                breaks: Default::default(),
                masks: Default::default(),
                ..p.clone()
            })
        }
        Source::Lattice(l) => {
            let bb = b.ceil();
            let extent = match l.extent {
                LatticeExtent::Rect { .. } if ok(a) && ok(bb) => LatticeExtent::Rect { cols: a, rows: bb },
                LatticeExtent::Parallelogram { .. } if ok(a) && ok(bb) => LatticeExtent::Parallelogram { a, b: bb },
                LatticeExtent::Triangle { .. } if ok(a) => LatticeExtent::Triangle { side: a },
                LatticeExtent::Hexagon { .. } if ok(a) => LatticeExtent::Hexagon { radius: a },
                _ => return Err(NewError::Range),
            };
            Source::Lattice(LatticeSource {
                extent,
                breaks: Default::default(),
                masks: Default::default(),
                ..l.clone()
            })
        }
        _ => return Err(NewError::Core("not a Polar or lattice Source".into())),
    };
    let old = &design.source;
    let breaks: Vec<(Pivot, Break)> =
        old.breaks().map(|m| m.iter().map(|(p, b)| (*p, *b)).collect()).unwrap_or_default();
    let masks: Vec<Cell> = super::ops::source_masks_of(old).map(|m| m.iter().copied().collect()).unwrap_or_default();
    let mut probe = Design { source: next.clone(), ..design.clone() };
    for c in masks {
        if probe.source.check_cell(c).is_ok() {
            let _ = probe.set_mask(c, true);
        }
    }
    for (p, b) in breaks {
        if probe.source.check_pivot(p).is_ok() {
            let _ = probe.set_break(p, b);
        }
    }
    next = probe.source.clone();
    probe.weave().map_err(|e| NewError::Core(e.to_string()))?;
    Ok(Op::SetSource { before: Box::new(old.clone()), after: Box::new(next) })
}

/// The k values a Polar Source of `sectors` offers for `PolarRot(k)`
/// symmetry (divisors ≥ 2, at most `sectors`).
pub fn polar_rotations(sectors: u32) -> Vec<u32> {
    (2..=sectors).filter(|k| sectors.is_multiple_of(*k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_build_and_refuse() {
        let ok = [
            NewSpec::default(),
            NewSpec::Polar { kind: PolarChoice::Annulus, sectors: 5, rings: Half(3), k: 3 },
            NewSpec::Polar { kind: PolarChoice::Disc, sectors: 8, rings: Half::int(3), k: 3 },
            NewSpec::Polar { kind: PolarChoice::Rosette, sectors: 12, rings: Half::int(3), k: 4 },
            NewSpec::Lattice { kind: LatticeChoice::Triangle, a: 5, b: 0 },
            NewSpec::Lattice { kind: LatticeChoice::Hexagon, a: 2, b: 0 },
            NewSpec::Lattice { kind: LatticeChoice::Tilted, a: 4, b: 3 },
            NewSpec::Wrapped { wrap: WrapChoice::Torus, cols: 6, rows: 4 },
            NewSpec::Wrapped { wrap: WrapChoice::CylinderAround, cols: 8, rows: 2 },
            NewSpec::Wrapped { wrap: WrapChoice::CylinderUp, cols: 3, rows: 5 },
        ];
        for s in ok {
            let d = s.document().unwrap_or_else(|e| panic!("{s:?}: {e:?}"));
            assert!(!d.design.source.user_pivots().is_empty(), "{s:?}");
        }
        let bad = |s: NewSpec| s.design().unwrap_err();
        assert_eq!(
            bad(NewSpec::Polar { kind: PolarChoice::Annulus, sectors: 2, rings: Half::int(2), k: 3 }),
            NewError::Range
        );
        assert_eq!(
            bad(NewSpec::Polar { kind: PolarChoice::Disc, sectors: 6, rings: Half(5), k: 3 }),
            NewError::WholeRings
        );
        assert_eq!(
            bad(NewSpec::Polar { kind: PolarChoice::Rosette, sectors: 10, rings: Half::int(2), k: 4 }),
            NewError::RosetteK
        );
        assert_eq!(bad(NewSpec::Lattice { kind: LatticeChoice::Tilted, a: 0, b: 3 }), NewError::Range);
        assert_eq!(polar_rotations(12), vec![2, 3, 4, 6, 12]);
        for e in [NewError::Range, NewError::WholeRings, NewError::RosetteK, NewError::Core(String::new())] {
            assert!(e.message_id().starts_with("new-err-"));
        }
    }
}

#[cfg(test)]
mod resize_tests {
    use super::*;
    use knotwork_format::Document;

    #[test]
    fn polar_and_lattice_sources_resize_keeping_what_fits() {
        let mut d = Design::polar(PolarSource::annulus(8, Half::int(3)));
        d.set_break(Pivot::new(1, 2), Break::Vertical).unwrap();
        d.set_break(Pivot::new(15, 4), Break::Horizontal).unwrap();
        let mut doc = Document::new(d.clone(), Style::default());
        let op = resize_op(&d, 6, Half::half_more(2)).unwrap();
        op.apply(&mut doc).unwrap();
        let p = doc.design.as_polar().unwrap();
        assert_eq!((p.sectors, p.rings), (6, Half::half_more(2)));
        assert_eq!(p.breaks.len(), 1, "the Break in sector 8 is dropped");
        op.invert().apply(&mut doc).unwrap();
        assert_eq!(doc.design, d, "undo restores it");
        assert_eq!(source_size(&d.source), Some((8, Half::int(3), true)));
        // Refusals: too few sectors, half rings on a disc, k not dividing.
        assert_eq!(resize_op(&d, 2, Half::int(2)).unwrap_err(), NewError::Range);
        let disc = Design::polar(PolarSource::disc(6, 2));
        assert_eq!(resize_op(&disc, 6, Half(5)).unwrap_err(), NewError::WholeRings);
        let rosette = Design::polar(PolarSource::rosette(12, 2, 4));
        assert_eq!(resize_op(&rosette, 10, Half::int(2)).unwrap_err(), NewError::RosetteK);
        // Lattices.
        for (l, a, b) in [
            (LatticeSource::triangle(5), 7, Half::int(1)),
            (LatticeSource::hexagon(2), 3, Half::int(1)),
            (LatticeSource::tilted(4, 3), 6, Half::int(5)),
            (LatticeSource::wrapped(8, 2, Wrap::Torus), 6, Half::int(3)),
        ] {
            let d = Design::lattice(l);
            let mut doc = Document::new(d.clone(), Style::default());
            resize_op(&d, a, b).unwrap().apply(&mut doc).unwrap();
            assert_eq!(source_size(&doc.design.source).map(|s| s.0), Some(a));
        }
        assert!(resize_op(&Design::lattice(LatticeSource::triangle(5)), 0, Half::int(1)).is_err());
    }
}
