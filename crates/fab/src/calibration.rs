//! Calibration results: the bridge tear
//! test. The pencil-offset wizard's arithmetic is
//! [`calibrate_pencil_offset`](crate::calibrate_pencil_offset) and storing a
//! result is [`record_test`](crate::record_test).

use alloc::vec::Vec;

/// One Bridge of a tear-test coupon and whether it survived the protocol
/// (20 trace cycles, 20 roller passes, 5 wipes).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TearBridge {
    /// Bridge width, mm (0.5–3.0 on the shipped coupon).
    pub width_mm: f64,
    /// Bridge length, mm (5–40 on the shipped coupon).
    pub length_mm: f64,
    /// Still intact after the protocol.
    pub survived: bool,
}

/// What a tear test recorded: every Bridge of the coupon.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TearRecord {
    /// The coupon's Bridges, in any order.
    pub bridges: Vec<TearBridge>,
}

/// The Material limits a tear test supports.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TearOutcome {
    /// The narrowest width at which any Bridge survived, mm.
    pub smallest_surviving_mm: f64,
    /// `1.25 ×` the smallest surviving width: the Material's minimum Bridge.
    pub min_bridge_mm: f64,
    /// The longest surviving Bridge at that width: the Material's maximum
    /// Bridge length.
    pub max_bridge_length_mm: f64,
}

/// Safety factor on the smallest surviving Bridge width.
pub const TEAR_SAFETY_FACTOR: f64 = 1.25;

/// Reads a tear test: `min_bridge = 1.25 × smallest surviving
/// width`, `max_bridge_length` = the longest surviving Bridge at that width.
/// `None` when no Bridge survived (or none has finite, positive dimensions).
/// Store the results with [`record_test`](crate::record_test) using
/// [`GradedField::MinBridge`](crate::GradedField::MinBridge) and
/// [`GradedField::MaxBridgeLength`](crate::GradedField::MaxBridgeLength) and
/// [`Protocol::TearTest`](crate::Protocol::TearTest).
pub fn tear_test_result(record: &TearRecord) -> Option<TearOutcome> {
    let ok = |b: &&TearBridge| {
        b.survived && b.width_mm.is_finite() && b.length_mm.is_finite() && b.width_mm > 0.0 && b.length_mm > 0.0
    };
    let smallest = record.bridges.iter().filter(ok).map(|b| b.width_mm).min_by(f64::total_cmp)?;
    let longest = record
        .bridges
        .iter()
        .filter(ok)
        .filter(|b| (b.width_mm - smallest).abs() <= 1e-9)
        .map(|b| b.length_mm)
        .max_by(f64::total_cmp)?;
    Some(TearOutcome {
        smallest_surviving_mm: smallest,
        min_bridge_mm: TEAR_SAFETY_FACTOR * smallest,
        max_bridge_length_mm: longest,
    })
}
