//! Ring sizes. Inner diameters are hard constraints: a size run never scales
//! them.

use alloc::string::String;
use alloc::vec::Vec;
use core::f64::consts::PI;

/// A ring-size system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RingSystem {
    /// ISO 8653: the size is the inner circumference in mm.
    Iso,
    /// US/Canada: `ID = 0.8128 · s + 11.63` mm.
    Us,
    /// UK/Australia letters: `A = 0 … Z = 25`, half sizes `+ 0.5`;
    /// circumference `40 + 1.25 · n` mm.
    Uk,
    /// The inner diameter in mm (German sizes; the CLI spells it `DE`).
    DiameterMm,
}

impl RingSystem {
    /// Every system.
    pub const ALL: [RingSystem; 4] = [RingSystem::Iso, RingSystem::Us, RingSystem::Uk, RingSystem::DiameterMm];

    /// The CLI and filename spelling: `ISO`, `US`, `UK`, `DE`.
    pub const fn as_str(self) -> &'static str {
        match self {
            RingSystem::Iso => "ISO",
            RingSystem::Us => "US",
            RingSystem::Uk => "UK",
            RingSystem::DiameterMm => "DE",
        }
    }

    /// Parses `ISO`, `US`, `UK`, `DE` (or `MM`), case-insensitively.
    pub fn parse(s: &str) -> Option<RingSystem> {
        Some(match s.trim().to_ascii_uppercase().as_str() {
            "ISO" => RingSystem::Iso,
            "US" | "CA" => RingSystem::Us,
            "UK" | "AU" => RingSystem::Uk,
            "DE" | "MM" | "DIA" => RingSystem::DiameterMm,
            _ => return None,
        })
    }

    /// The default step of a run (`--ring SYS:FROM-TO` without `:STEP`):
    /// half sizes for US, whole sizes (letters, mm) otherwise.
    pub const fn default_step(self) -> f64 {
        match self {
            RingSystem::Us => 0.5,
            _ => 1.0,
        }
    }

    /// Parses a size value in this system: a number, or for UK a letter
    /// `A`–`Z` with an optional half (`J½`, `J1/2`, `J.5`).
    pub fn parse_value(self, s: &str) -> Option<f64> {
        let t = s.trim();
        let v = if self == RingSystem::Uk {
            let mut chars = t.chars();
            let c = chars.next()?.to_ascii_uppercase();
            if !c.is_ascii_uppercase() {
                return None;
            }
            let n = f64::from(c as u8 - b'A');
            match chars.as_str().trim() {
                "" => n,
                "½" | "1/2" | ".5" | "+" => n + 0.5,
                _ => return None,
            }
        } else {
            t.parse::<f64>().ok()?
        };
        (v.is_finite() && v >= 0.0).then_some(v)
    }

    /// Formats a value: `52`, `6.5`, `16.5`; UK letters `J`, `J½`.
    pub fn format_value(self, v: f64) -> String {
        if self == RingSystem::Uk {
            let n = libm::floor(v + 1e-9);
            let mut s = String::new();
            if (0.0..26.0).contains(&n) {
                s.push(char::from(b'A' + n as u8));
                if v - n > 0.25 {
                    s.push('½');
                }
                return s;
            }
        }
        trim_number(v)
    }
}

fn trim_number(v: f64) -> String {
    let s = alloc::format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// A ring size in a system (UK: `A = 0 … Z = 25`, half sizes `+ 0.5`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RingSize {
    /// The system.
    pub system: RingSystem,
    /// The value in the system's own unit.
    pub value: f64,
}

impl RingSize {
    /// The size as written (`52`, `6.5`, `J½`).
    pub fn label(&self) -> String {
        self.system.format_value(self.value)
    }

    /// Inner diameter, mm ([`ring_inner_diameter`]).
    pub fn inner_diameter_mm(&self) -> f64 {
        ring_inner_diameter(*self)
    }
}

/// A run of ring sizes: `from..=to` by `step` in the system's own unit
/// (`RingRunSpec`; the CLI's `--ring ISO:50-66:2`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RingRunSpec {
    /// The system.
    pub system: RingSystem,
    /// First size.
    pub from: f64,
    /// Last size (inclusive).
    pub to: f64,
    /// Step, `> 0`.
    pub step: f64,
}

/// Longest ring size run [`size_run`] expands.
pub const MAX_RING_RUN: usize = 1000;

/// Inner diameter in mm: ISO `C/π`; US `0.8128·s + 11.63`; UK
/// `(40 + 1.25·n)/π`; diameter identity. ISO 52 → 16.552, 54 → 17.189,
/// 60 → 19.099, 70 → 22.282.
pub fn ring_inner_diameter(size: RingSize) -> f64 {
    let v = size.value;
    match size.system {
        RingSystem::Iso => v / PI,
        RingSystem::Us => 0.8128 * v + 11.63,
        RingSystem::Uk => (40.0 + 1.25 * v) / PI,
        RingSystem::DiameterMm => v,
    }
}

/// The (unrounded) size in `system` of an inner diameter `d_mm`, the inverse
/// of [`ring_inner_diameter`].
pub fn ring_size_from_diameter(d_mm: f64, system: RingSystem) -> f64 {
    match system {
        RingSystem::Iso => d_mm * PI,
        RingSystem::Us => (d_mm - 11.63) / 0.8128,
        RingSystem::Uk => (d_mm * PI - 40.0) / 1.25,
        RingSystem::DiameterMm => d_mm,
    }
}

/// Expands a ring run inclusively (`from`, `from + step`, … ≤ `to`), at most
/// [`MAX_RING_RUN`] sizes. Empty when `step ≤ 0`, `to < from` or a bound is
/// not finite.
pub fn size_run(spec: &RingRunSpec) -> Vec<RingSize> {
    let mut out = Vec::new();
    let RingRunSpec { system, from, to, step } = *spec;
    if !(from.is_finite() && to.is_finite() && step.is_finite()) || step <= 0.0 || to < from {
        return out;
    }
    let n = libm::floor((to - from) / step + 1e-9);
    let mut i = 0.0;
    while i <= n && out.len() < MAX_RING_RUN {
        // Round away accumulated binary noise (0.1 steps).
        let v = libm::round((from + i * step) * 1e9) / 1e9;
        out.push(RingSize { system, value: v });
        i += 1.0;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_diameters_match_09() {
        for (size, id) in [(52.0, 16.552), (54.0, 17.189), (60.0, 19.099), (70.0, 22.282)] {
            let d = ring_inner_diameter(RingSize { system: RingSystem::Iso, value: size });
            assert!((d - id).abs() < 5e-4, "ISO {size}: {d}");
        }
    }

    #[test]
    fn inverse_round_trips() {
        for system in RingSystem::ALL {
            for v in [0.0, 4.5, 12.0, 25.0, 60.0] {
                let d = ring_inner_diameter(RingSize { system, value: v });
                assert!((ring_size_from_diameter(d, system) - v).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn us_and_uk_formulas() {
        let us7 = ring_inner_diameter(RingSize { system: RingSystem::Us, value: 7.0 });
        assert!((us7 - 17.3196).abs() < 1e-9);
        let uk = RingSystem::Uk.parse_value("J½").unwrap();
        assert_eq!(uk, 9.5);
        assert_eq!(RingSystem::Uk.format_value(uk), "J½");
        assert_eq!(RingSystem::Uk.parse_value("j"), Some(9.0));
        assert!(RingSystem::Uk.parse_value("J7").is_none());
    }

    #[test]
    fn runs_are_inclusive() {
        let iso = size_run(&RingRunSpec { system: RingSystem::Iso, from: 50.0, to: 66.0, step: 2.0 });
        assert_eq!(iso.len(), 9);
        assert_eq!(iso.last().unwrap().value, 66.0);
        let de = size_run(&RingRunSpec { system: RingSystem::DiameterMm, from: 15.9, to: 21.0, step: 0.3 });
        assert_eq!(de.len(), 18);
        assert_eq!(de[1].value, 16.2);
        assert!(size_run(&RingRunSpec { system: RingSystem::Us, from: 5.0, to: 4.0, step: 0.5 }).is_empty());
    }
}
