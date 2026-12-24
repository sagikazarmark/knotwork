//! Physical quantities and their conversion to millimetres.

use crate::Error;

/// The unit of a [`Quantity`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Unit {
    /// Millimetres.
    Mm,
    /// Inches (25.4 mm).
    In,
    /// PostScript points (1/72 in).
    Pt,
    /// Pixels at a resolution.
    Px {
        /// Dots per inch.
        dpi: f64,
    },
    /// A ratio of the cell pitch.
    CellRatio,
    /// A ratio of the ribbon Width.
    WidthRatio,
    /// Stitches (needs a stitch pitch).
    Stitch,
}

/// A value with a unit. Scene and Artifact geometry is always in mm; Source and
/// Style may hold other units, converted by [`resolve`] with a [`UnitContext`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Quantity {
    /// The number.
    pub value: f64,
    /// Its unit.
    pub unit: Unit,
}

impl Quantity {
    /// `value` millimetres.
    pub const fn mm(value: f64) -> Quantity {
        Quantity { value, unit: Unit::Mm }
    }
    /// `value` inches.
    pub const fn inches(value: f64) -> Quantity {
        Quantity { value, unit: Unit::In }
    }
    /// `value` × the cell pitch.
    pub const fn cell(value: f64) -> Quantity {
        Quantity { value, unit: Unit::CellRatio }
    }
    /// `value` × the ribbon Width.
    pub const fn width(value: f64) -> Quantity {
        Quantity { value, unit: Unit::WidthRatio }
    }
    /// `value` stitches.
    pub const fn stitches(value: f64) -> Quantity {
        Quantity { value, unit: Unit::Stitch }
    }
}

/// What relative units resolve against.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct UnitContext {
    /// Cell pitch in mm.
    pub cell_mm: f64,
    /// Ribbon Width in mm, once known.
    pub width_mm: Option<f64>,
    /// Stitch pitch in mm.
    pub stitch_mm: Option<f64>,
}

/// Converts a Quantity to millimetres.
pub fn resolve(q: Quantity, ctx: &UnitContext) -> Result<f64, Error> {
    let mm = match q.unit {
        Unit::Mm => q.value,
        Unit::In => q.value * 25.4,
        Unit::Pt => q.value * 25.4 / 72.0,
        Unit::Px { dpi } => {
            if dpi.is_nan() || dpi <= 0.0 {
                return Err(Error::MissingContext("dpi"));
            }
            q.value * 25.4 / dpi
        }
        Unit::CellRatio => q.value * ctx.cell_mm,
        Unit::WidthRatio => q.value * ctx.width_mm.ok_or(Error::MissingContext("width"))?,
        Unit::Stitch => q.value * ctx.stitch_mm.ok_or(Error::MissingContext("stitch pitch"))?,
    };
    if mm.is_finite() { Ok(mm) } else { Err(Error::NonFinite) }
}
