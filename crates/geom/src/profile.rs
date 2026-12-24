//! Opt-in native layout diagnostics; never enabled by the app.

use std::cell::Cell;

/// Offset/flatten costs and inclusive ribbon-side cost. Clock overhead perturbs
/// these measurements; use a build without `layout-profile` for latency comparisons.
#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutProfile {
    /// Time in cubic offsets.
    pub offset_ms: f64,
    /// Cubic offset calls.
    pub offsets: usize,
    /// Time flattening paths.
    pub flatten_ms: f64,
    /// Flatten calls.
    pub flattens: usize,
    /// Time reconstructing ribbon sides, including offsets.
    pub side_ms: f64,
    /// Ribbon sides reconstructed.
    pub sides: usize,
    /// Time tracing Crossing reaches (included in crossing_ms).
    pub reach_ms: f64,
    /// Reach traces.
    pub reaches: usize,
    /// Entire Crossing calculations, including reach tracing.
    pub crossing_ms: f64,
    /// Crossings calculated.
    pub crossings: usize,
    /// Inclusive reconstruction time: CentreBuild span steps, PieceBuild
    /// whole-path steps, curved Seg lengths, interior curved inverse-arc
    /// parameters, and Ribbon build steps. Nested costs overlap. Whole-path
    /// steps include path emission and finite checks as well as length/bounds.
    pub reconstruction_ms: [f64; 5],
    /// Calls for each reconstruction timer (same order).
    pub reconstruction_calls: [usize; 5],
}

std::thread_local! {
    static PROFILE: Cell<LayoutProfile> = Cell::new(LayoutProfile::default());
}

/// Takes the current thread's counters and resets them.
pub fn take() -> LayoutProfile {
    PROFILE.with(|p| p.replace(LayoutProfile::default()))
}

pub(crate) fn record(kind: u8, start: std::time::Instant) {
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    PROFILE.with(|p| {
        let mut v = p.get();
        match kind {
            0 => {
                v.offset_ms += ms;
                v.offsets += 1;
            }
            1 => {
                v.flatten_ms += ms;
                v.flattens += 1;
            }
            2 => {
                v.side_ms += ms;
                v.sides += 1;
            }
            3 => {
                v.reach_ms += ms;
                v.reaches += 1;
            }
            4 => {
                v.crossing_ms += ms;
                v.crossings += 1;
            }
            5..=9 => {
                v.reconstruction_ms[(kind - 5) as usize] += ms;
                v.reconstruction_calls[(kind - 5) as usize] += 1;
            }
            _ => unreachable!(),
        }
        p.set(v);
    });
}

pub(crate) struct Scope(pub u8, pub std::time::Instant);

impl Drop for Scope {
    fn drop(&mut self) {
        record(self.0, self.1);
    }
}
