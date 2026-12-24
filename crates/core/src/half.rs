use core::fmt;

/// A non-negative quantity in half steps: `Half(2·n)` is `n`, `Half(2·n + 1)` is `n + ½`.
///
/// Used for Grid rows and Polar rings, which may be half-integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Half(pub u32);

impl Half {
    /// The integer `n` as a `Half`.
    pub const fn int(n: u32) -> Half {
        Half(2 * n)
    }

    /// `n + ½`.
    pub const fn half_more(n: u32) -> Half {
        Half(2 * n + 1)
    }

    /// True when the value is a whole number.
    pub const fn is_integer(self) -> bool {
        self.0.is_multiple_of(2)
    }

    /// The whole part (`⌊value⌋`).
    pub const fn floor(self) -> u32 {
        self.0 / 2
    }

    /// `⌈value⌉`.
    pub const fn ceil(self) -> u32 {
        self.0.div_ceil(2)
    }

    /// The value as a float.
    pub fn to_f64(self) -> f64 {
        f64::from(self.0) / 2.0
    }

    /// Parses a float that is a whole or half number.
    pub fn from_f64(v: f64) -> Option<Half> {
        let d = v * 2.0;
        if !(0.0..=f64::from(u32::MAX)).contains(&d) || libm::round(d) != d {
            return None;
        }
        Some(Half(d as u32))
    }
}

impl From<u32> for Half {
    fn from(n: u32) -> Half {
        Half::int(n)
    }
}

impl fmt::Display for Half {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_integer() { write!(f, "{}", self.floor()) } else { write!(f, "{}.5", self.floor()) }
    }
}
