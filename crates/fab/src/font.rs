//! Page labels in a single-stroke font. Digits and `. % × -` come from
//! `knotwork_render::stroke_text` so numbers look identical everywhere;
//! letters (upper and lower case, with the common Latin diacritics) and
//! punctuation are added here on the same 4 × 6 grid (cap line at 0, x-height
//! at 2, baseline at 6, descenders to 8), so a page never needs a font.
//!
//! Three [`Face`]s share the outlines: [`Face::Caps`] (the print labels:
//! upper case only), [`Face::Sans`] (mixed case; worksheets) and
//! [`Face::Readable`] (the Dyslexia preset: mixed case, `b d p q` drawn as
//! distinct shapes rather than mirror images, wider letter and word spacing,
//! heavier stroke). Everything is integer-grid polylines, so the
//! output is deterministic.

use alloc::string::String;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, Point};

type Glyph = &'static [&'static [(f64, f64)]];

/// A face of the single-stroke font.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Face {
    /// Upper case only (lower case is drawn upper case); the print labels.
    #[default]
    Caps,
    /// Mixed case.
    Sans,
    /// Mixed case for readers with dyslexia: distinct `b d p q`, letter
    /// advance 7.2 units instead of 6, word space 9 units, stroke `h/7`.
    Readable,
}

impl Face {
    /// Advance of one character in grid units (cap height = 6).
    pub(crate) const fn advance(self) -> f64 {
        match self {
            Face::Caps | Face::Sans => 6.0,
            Face::Readable => 7.2,
        }
    }

    /// Advance of a space in grid units.
    const fn space(self) -> f64 {
        match self {
            Face::Caps | Face::Sans => 6.0,
            Face::Readable => 9.0,
        }
    }

    /// Stroke width for cap height `h` (mm).
    pub fn stroke_mm(self, h: f64) -> f64 {
        match self {
            Face::Caps | Face::Sans => (h / 10.0).max(0.2),
            Face::Readable => (h / 7.0).max(0.25),
        }
    }
}

/// Upper-case letters and punctuation on the 4 × 6 grid (x right, y down from
/// the cap line, baseline at 6).
fn glyph(c: char) -> Glyph {
    match c {
        'A' => &[&[(0.0, 6.0), (2.0, 0.0), (4.0, 6.0)], &[(0.67, 4.0), (3.33, 4.0)]],
        'B' => &[
            &[(0.0, 3.0), (3.0, 3.0), (4.0, 3.8), (4.0, 5.2), (3.0, 6.0), (0.0, 6.0), (0.0, 0.0), (3.0, 0.0)],
            &[(3.0, 0.0), (4.0, 0.8), (4.0, 2.2), (3.0, 3.0)],
        ],
        'C' => &[&[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0), (4.0, 6.0)]],
        'D' => &[&[(0.0, 0.0), (0.0, 6.0), (2.8, 6.0), (4.0, 4.8), (4.0, 1.2), (2.8, 0.0), (0.0, 0.0)]],
        'E' => &[&[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0), (4.0, 6.0)], &[(0.0, 3.0), (3.0, 3.0)]],
        'F' => &[&[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0)], &[(0.0, 3.0), (3.0, 3.0)]],
        'G' => &[&[(4.0, 0.0), (0.0, 0.0), (0.0, 6.0), (4.0, 6.0), (4.0, 3.0), (2.0, 3.0)]],
        'H' => &[&[(0.0, 0.0), (0.0, 6.0)], &[(4.0, 0.0), (4.0, 6.0)], &[(0.0, 3.0), (4.0, 3.0)]],
        'I' => &[&[(1.0, 0.0), (3.0, 0.0)], &[(2.0, 0.0), (2.0, 6.0)], &[(1.0, 6.0), (3.0, 6.0)]],
        'J' => &[&[(4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 4.0)]],
        'K' => &[&[(0.0, 0.0), (0.0, 6.0)], &[(4.0, 0.0), (0.0, 4.0)], &[(1.5, 2.5), (4.0, 6.0)]],
        'L' => &[&[(0.0, 0.0), (0.0, 6.0), (4.0, 6.0)]],
        'M' => &[&[(0.0, 6.0), (0.0, 0.0), (2.0, 3.0), (4.0, 0.0), (4.0, 6.0)]],
        'N' => &[&[(0.0, 6.0), (0.0, 0.0), (4.0, 6.0), (4.0, 0.0)]],
        'O' => &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 0.0)]],
        'P' => &[&[(0.0, 6.0), (0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)]],
        'Q' => &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 0.0)], &[(2.5, 4.5), (4.0, 6.5)]],
        'R' => &[&[(0.0, 6.0), (0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)], &[(1.5, 3.0), (4.0, 6.0)]],
        'S' => &[&[(4.0, 1.0), (4.0, 0.0), (0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (4.0, 6.0), (0.0, 6.0), (0.0, 5.0)]],
        'T' => &[&[(0.0, 0.0), (4.0, 0.0)], &[(2.0, 0.0), (2.0, 6.0)]],
        'U' => &[&[(0.0, 0.0), (0.0, 6.0), (4.0, 6.0), (4.0, 0.0)]],
        'V' => &[&[(0.0, 0.0), (2.0, 6.0), (4.0, 0.0)]],
        'W' => &[&[(0.0, 0.0), (1.0, 6.0), (2.0, 2.0), (3.0, 6.0), (4.0, 0.0)]],
        'X' => &[&[(0.0, 0.0), (4.0, 6.0)], &[(4.0, 0.0), (0.0, 6.0)]],
        'Y' => &[&[(0.0, 0.0), (2.0, 3.0), (4.0, 0.0)], &[(2.0, 3.0), (2.0, 6.0)]],
        'Z' => &[&[(0.0, 0.0), (4.0, 0.0), (0.0, 6.0), (4.0, 6.0)]],
        '/' => &[&[(0.5, 6.0), (3.5, 0.0)]],
        ':' => &[&[(2.0, 1.4), (2.0, 2.0)], &[(2.0, 5.4), (2.0, 6.0)]],
        ';' => &[&[(2.0, 1.4), (2.0, 2.0)], &[(2.0, 5.4), (1.4, 7.0)]],
        ',' => &[&[(2.0, 5.4), (1.4, 7.0)]],
        '\'' => &[&[(2.0, 0.0), (2.0, 1.5)]],
        '"' => &[&[(1.2, 0.0), (1.2, 1.5)], &[(2.8, 0.0), (2.8, 1.5)]],
        '(' => &[&[(3.0, -0.5), (1.5, 1.0), (1.5, 5.0), (3.0, 6.5)]],
        ')' => &[&[(1.0, -0.5), (2.5, 1.0), (2.5, 5.0), (1.0, 6.5)]],
        '+' => &[&[(0.5, 3.0), (3.5, 3.0)], &[(2.0, 1.5), (2.0, 4.5)]],
        '=' => &[&[(0.5, 2.2), (3.5, 2.2)], &[(0.5, 3.8), (3.5, 3.8)]],
        '≡' => &[&[(0.5, 1.6), (3.5, 1.6)], &[(0.5, 3.0), (3.5, 3.0)], &[(0.5, 4.4), (3.5, 4.4)]],
        '✓' => &[&[(0.3, 3.4), (1.5, 5.2), (3.8, 1.0)]],
        '✗' => &[&[(0.5, 1.2), (3.5, 5.0)], &[(3.5, 1.2), (0.5, 5.0)]],
        '!' => &[&[(2.0, 0.0), (2.0, 4.2)], &[(2.0, 5.4), (2.0, 6.0)]],
        '?' => &[
            &[(0.0, 1.0), (1.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 2.0), (2.0, 3.4), (2.0, 4.2)],
            &[(2.0, 5.4), (2.0, 6.0)],
        ],
        '·' => &[&[(2.0, 3.0), (2.0, 3.6)]],
        _ => &[],
    }
}

/// Rounded capitals and digits of the mixed-case faces (the Caps face keeps
/// the original outlines so print labels do not change).
fn rounded(c: char) -> Glyph {
    match c {
        'C' => &[&[(4.0, 1.0), (3.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0)]],
        'G' => &[&[
            (4.0, 1.0),
            (3.0, 0.0),
            (1.0, 0.0),
            (0.0, 1.0),
            (0.0, 5.0),
            (1.0, 6.0),
            (3.0, 6.0),
            (4.0, 5.0),
            (4.0, 3.0),
            (2.0, 3.0),
        ]],
        'J' => &[&[(4.0, 0.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0), (0.0, 4.0)]],
        'O' => &[&[
            (1.0, 0.0),
            (3.0, 0.0),
            (4.0, 1.0),
            (4.0, 5.0),
            (3.0, 6.0),
            (1.0, 6.0),
            (0.0, 5.0),
            (0.0, 1.0),
            (1.0, 0.0),
        ]],
        'Q' => &[
            &[
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 5.0),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
                (0.0, 1.0),
                (1.0, 0.0),
            ],
            &[(2.5, 4.5), (4.0, 6.5)],
        ],
        'S' => &[&[
            (4.0, 1.0),
            (3.0, 0.0),
            (1.0, 0.0),
            (0.0, 1.0),
            (0.0, 2.0),
            (1.0, 3.0),
            (3.0, 3.0),
            (4.0, 4.0),
            (4.0, 5.0),
            (3.0, 6.0),
            (1.0, 6.0),
            (0.0, 5.0),
        ]],
        'U' => &[&[(0.0, 0.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0), (4.0, 0.0)]],
        '0' => &[&[
            (1.3, 0.0),
            (2.7, 0.0),
            (3.6, 1.0),
            (3.6, 5.0),
            (2.7, 6.0),
            (1.3, 6.0),
            (0.4, 5.0),
            (0.4, 1.0),
            (1.3, 0.0),
        ]],
        '1' => &[&[(1.0, 1.0), (2.0, 0.0), (2.0, 6.0)], &[(1.0, 6.0), (3.0, 6.0)]],
        '2' => &[&[(0.0, 1.0), (1.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 2.0), (0.0, 6.0), (4.0, 6.0)]],
        '3' => &[
            &[
                (0.0, 1.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 2.0),
                (3.0, 3.0),
                (4.0, 4.0),
                (4.0, 5.0),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
            ],
            &[(1.5, 3.0), (3.0, 3.0)],
        ],
        '4' => &[&[(3.0, 6.0), (3.0, 0.0), (0.0, 4.0), (4.0, 4.0)]],
        '5' => &[&[
            (4.0, 0.0),
            (0.4, 0.0),
            (0.0, 2.8),
            (3.0, 2.8),
            (4.0, 3.8),
            (4.0, 5.0),
            (3.0, 6.0),
            (1.0, 6.0),
            (0.0, 5.0),
        ]],
        '6' => &[&[
            (3.5, 0.0),
            (2.0, 0.0),
            (0.0, 2.5),
            (0.0, 5.0),
            (1.0, 6.0),
            (3.0, 6.0),
            (4.0, 5.0),
            (4.0, 4.0),
            (3.0, 3.0),
            (1.0, 3.0),
            (0.0, 4.0),
        ]],
        '7' => &[&[(0.0, 0.0), (4.0, 0.0), (1.5, 6.0)]],
        '8' => &[&[
            (1.0, 3.0),
            (0.0, 2.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (3.0, 0.0),
            (4.0, 1.0),
            (4.0, 2.0),
            (3.0, 3.0),
            (1.0, 3.0),
            (0.0, 4.0),
            (0.0, 5.0),
            (1.0, 6.0),
            (3.0, 6.0),
            (4.0, 5.0),
            (4.0, 4.0),
            (3.0, 3.0),
        ]],
        '9' => &[&[
            (0.5, 6.0),
            (2.0, 6.0),
            (4.0, 3.5),
            (4.0, 1.0),
            (3.0, 0.0),
            (1.0, 0.0),
            (0.0, 1.0),
            (0.0, 2.0),
            (1.0, 3.0),
            (3.0, 3.0),
            (4.0, 2.0),
        ]],
        _ => &[],
    }
}

/// Bowl of `b`/`p` (stem on the left) between the x-height and the baseline.
const BOWL_R: &[(f64, f64)] =
    &[(0.0, 3.0), (1.0, 2.0), (3.0, 2.0), (4.0, 3.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0)];
/// Bowl of `a`/`d`/`g`/`q` (stem on the right).
const BOWL_L: &[(f64, f64)] =
    &[(4.0, 3.0), (3.0, 2.0), (1.0, 2.0), (0.0, 3.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0)];

/// Lower-case letters (x-height 2, baseline 6, descender 8). `readable`
/// selects the distinct `b d p q` of [`Face::Readable`].
fn lower(c: char, readable: bool) -> Glyph {
    match (c, readable) {
        ('a', _) => &[&[(4.0, 2.0), (4.0, 6.0)], BOWL_L],
        ('b', false) => &[&[(0.0, 0.0), (0.0, 6.0)], BOWL_R],
        // A flag on the ascender.
        ('b', true) => &[&[(-0.9, 0.7), (0.0, 0.0), (0.0, 6.0)], BOWL_R],
        ('c', _) => {
            &[&[(4.0, 3.0), (3.0, 2.0), (1.0, 2.0), (0.0, 3.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0)]]
        }
        ('d', false) => &[&[(4.0, 0.0), (4.0, 6.0)], BOWL_L],
        // A foot turning right off the stem.
        ('d', true) => &[&[(4.0, 0.0), (4.0, 5.2), (4.8, 6.0)], BOWL_L],
        ('e', _) => &[&[
            (0.0, 4.0),
            (4.0, 4.0),
            (4.0, 3.0),
            (3.0, 2.0),
            (1.0, 2.0),
            (0.0, 3.0),
            (0.0, 5.0),
            (1.0, 6.0),
            (3.0, 6.0),
            (4.0, 5.4),
        ]],
        ('f', _) => &[&[(3.5, 0.6), (3.0, 0.0), (2.0, 0.0), (1.5, 0.6), (1.5, 6.0)], &[(0.0, 2.0), (3.0, 2.0)]],
        ('g', _) => &[&[(4.0, 2.0), (4.0, 7.0), (3.0, 8.0), (1.0, 8.0), (0.0, 7.4)], BOWL_L],
        ('h', _) => &[&[(0.0, 0.0), (0.0, 6.0)], &[(0.0, 3.0), (1.0, 2.0), (3.0, 2.0), (4.0, 3.0), (4.0, 6.0)]],
        ('i', _) => &[&[(2.0, 2.0), (2.0, 6.0)], &[(2.0, 0.4), (2.0, 0.9)]],
        ('ı', _) => &[&[(2.0, 2.0), (2.0, 6.0)]],
        ('j', _) => &[&[(2.5, 2.0), (2.5, 7.0), (1.5, 8.0), (0.5, 8.0)], &[(2.5, 0.4), (2.5, 0.9)]],
        ('k', _) => &[&[(0.0, 0.0), (0.0, 6.0)], &[(3.5, 2.0), (0.0, 4.5)], &[(1.4, 3.5), (3.8, 6.0)]],
        ('l', _) => &[&[(1.5, 0.0), (1.5, 5.2), (2.3, 6.0), (3.0, 6.0)]],
        ('m', _) => &[
            &[(0.0, 2.0), (0.0, 6.0)],
            &[(0.0, 3.0), (0.7, 2.0), (1.3, 2.0), (2.0, 3.0), (2.0, 6.0)],
            &[(2.0, 3.0), (2.7, 2.0), (3.3, 2.0), (4.0, 3.0), (4.0, 6.0)],
        ],
        ('n', _) => &[&[(0.0, 2.0), (0.0, 6.0)], &[(0.0, 3.0), (1.0, 2.0), (3.0, 2.0), (4.0, 3.0), (4.0, 6.0)]],
        ('o', _) => &[&[
            (1.0, 2.0),
            (3.0, 2.0),
            (4.0, 3.0),
            (4.0, 5.0),
            (3.0, 6.0),
            (1.0, 6.0),
            (0.0, 5.0),
            (0.0, 3.0),
            (1.0, 2.0),
        ]],
        ('p', false) => &[&[(0.0, 2.0), (0.0, 8.0)], BOWL_R],
        // A foot bar across the descender.
        ('p', true) => &[&[(0.0, 2.0), (0.0, 8.0)], &[(-0.8, 8.0), (0.8, 8.0)], BOWL_R],
        ('q', false) => &[&[(4.0, 2.0), (4.0, 8.0)], BOWL_L],
        // A tail kicking up to the right.
        ('q', true) => &[&[(4.0, 2.0), (4.0, 8.0), (4.9, 7.2)], BOWL_L],
        ('r', _) => &[&[(0.0, 2.0), (0.0, 6.0)], &[(0.0, 3.4), (1.2, 2.0), (3.0, 2.0), (3.8, 2.6)]],
        ('s', _) => &[&[
            (4.0, 2.6),
            (3.4, 2.0),
            (0.8, 2.0),
            (0.0, 2.8),
            (0.0, 3.4),
            (0.8, 4.0),
            (3.2, 4.0),
            (4.0, 4.6),
            (4.0, 5.2),
            (3.2, 6.0),
            (0.6, 6.0),
            (0.0, 5.4),
        ]],
        ('t', _) => &[&[(1.5, 0.5), (1.5, 5.2), (2.3, 6.0), (3.5, 6.0)], &[(0.0, 2.0), (3.5, 2.0)]],
        ('u', _) => &[&[(0.0, 2.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0)], &[(4.0, 2.0), (4.0, 6.0)]],
        ('v', _) => &[&[(0.0, 2.0), (2.0, 6.0), (4.0, 2.0)]],
        ('w', _) => &[&[(0.0, 2.0), (1.0, 6.0), (2.0, 3.0), (3.0, 6.0), (4.0, 2.0)]],
        ('x', _) => &[&[(0.0, 2.0), (4.0, 6.0)], &[(4.0, 2.0), (0.0, 6.0)]],
        ('y', _) => &[&[(0.0, 2.0), (2.0, 6.0)], &[(4.0, 2.0), (2.0, 6.0), (1.2, 8.0)]],
        ('z', _) => &[&[(0.0, 2.0), (4.0, 2.0), (0.0, 6.0), (4.0, 6.0)]],
        _ => &[],
    }
}

/// Diacritics drawn above a base letter.
#[derive(Clone, Copy)]
enum Accent {
    Acute,
    Grave,
    DoubleAcute,
    Diaeresis,
    Circumflex,
    Tilde,
    Ring,
    Caron,
}

fn accent(a: Accent) -> Glyph {
    match a {
        Accent::Acute => &[&[(1.6, -0.6), (2.6, -1.8)]],
        Accent::Grave => &[&[(1.4, -1.8), (2.4, -0.6)]],
        Accent::DoubleAcute => &[&[(0.9, -0.6), (1.7, -1.8)], &[(2.3, -0.6), (3.1, -1.8)]],
        Accent::Diaeresis => &[&[(1.0, -1.5), (1.0, -0.8)], &[(3.0, -1.5), (3.0, -0.8)]],
        Accent::Circumflex => &[&[(1.0, -0.6), (2.0, -1.6), (3.0, -0.6)]],
        Accent::Tilde => &[&[(0.8, -0.8), (1.6, -1.5), (2.4, -0.9), (3.2, -1.6)]],
        Accent::Ring => &[&[(1.5, -0.6), (2.5, -0.6), (2.5, -1.6), (1.5, -1.6), (1.5, -0.6)]],
        Accent::Caron => &[&[(1.0, -1.6), (2.0, -0.6), (3.0, -1.6)]],
    }
}

/// Splits an upper-case letter into base and diacritic.
fn decompose(c: char) -> (char, Option<Accent>) {
    use Accent::*;
    let (base, acc) = match c {
        'Á' => ('A', Acute),
        'À' => ('A', Grave),
        'Â' => ('A', Circumflex),
        'Ä' => ('A', Diaeresis),
        'Ã' => ('A', Tilde),
        'Å' => ('A', Ring),
        'É' => ('E', Acute),
        'È' => ('E', Grave),
        'Ê' => ('E', Circumflex),
        'Ë' => ('E', Diaeresis),
        'Ě' => ('E', Caron),
        'Í' => ('I', Acute),
        'Ì' => ('I', Grave),
        'Î' => ('I', Circumflex),
        'Ï' => ('I', Diaeresis),
        'Ó' => ('O', Acute),
        'Ò' => ('O', Grave),
        'Ô' => ('O', Circumflex),
        'Ö' => ('O', Diaeresis),
        'Õ' => ('O', Tilde),
        'Ő' => ('O', DoubleAcute),
        'Ú' => ('U', Acute),
        'Ù' => ('U', Grave),
        'Û' => ('U', Circumflex),
        'Ü' => ('U', Diaeresis),
        'Ű' => ('U', DoubleAcute),
        'Ů' => ('U', Ring),
        'Ŵ' => ('W', Circumflex),
        'Ẁ' => ('W', Grave),
        'Ẃ' => ('W', Acute),
        'Ẅ' => ('W', Diaeresis),
        'Ý' => ('Y', Acute),
        'Ŷ' => ('Y', Circumflex),
        'Ỳ' => ('Y', Grave),
        'Ÿ' => ('Y', Diaeresis),
        'Ñ' => ('N', Tilde),
        'Ň' => ('N', Caron),
        'Č' => ('C', Caron),
        'Š' => ('S', Caron),
        'Ž' => ('Z', Caron),
        'Ř' => ('R', Caron),
        _ => return (c, None),
    };
    (base, Some(acc))
}

/// True for the characters `knotwork_render::stroke_text` draws itself.
fn render_has(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | '%' | '×' | '-')
}

/// Normalises dashes and quotes.
fn plain(c: char) -> char {
    match c {
        '—' | '–' | '‐' | '−' => '-',
        '’' | '‘' => '\'',
        '“' | '”' | '„' => '"',
        _ => c,
    }
}

/// Normalises dashes and case (Caps face).
fn normalise(c: char) -> impl Iterator<Item = char> {
    let c = plain(c);
    let keep = render_has(c);
    let upper: Vec<char> = if keep { alloc::vec![c] } else { c.to_uppercase().collect() };
    upper.into_iter()
}

fn push_glyph(p: &mut BezPath, g: Glyph, x: f64, top: f64, k: f64) {
    for line in g {
        for (i, (gx, gy)) in line.iter().enumerate() {
            let q = Point::new(x + gx * k, top + gy * k);
            if i == 0 { p.move_to(q) } else { p.line_to(q) }
        }
    }
}

/// Draws one character (already normalised) at `x`.
fn draw_char(p: &mut BezPath, c: char, x: f64, at_y: f64, h: f64, face: Face) {
    let k = h / 6.0;
    let top = at_y - h;
    if face != Face::Caps {
        let g = rounded(c);
        if !g.is_empty() {
            push_glyph(p, g, x, top, k);
            return;
        }
    }
    if render_has(c) {
        let mut buf = [0u8; 4];
        p.extend(knotwork_render::stroke_text(Point::new(x, at_y), c.encode_utf8(&mut buf), h));
        return;
    }
    if face != Face::Caps && c.is_lowercase() {
        let readable = face == Face::Readable;
        let g = lower(c, readable);
        if !g.is_empty() {
            push_glyph(p, g, x, top, k);
            return;
        }
        // An accented lower-case letter: the base and the accent at x-height.
        let up: Vec<char> = c.to_uppercase().collect();
        if let [u] = up.as_slice()
            && let (base, Some(acc)) = decompose(*u)
        {
            let b = base.to_ascii_lowercase();
            let b = if b == 'i' { 'ı' } else { b };
            push_glyph(p, lower(b, readable), x, top, k);
            push_glyph(p, accent(acc), x, top + 2.0 * k, k);
        }
        return;
    }
    let (base, acc) = decompose(c);
    let g = if face != Face::Caps && !rounded(base).is_empty() { rounded(base) } else { glyph(base) };
    push_glyph(p, g, x, top, k);
    if let Some(a) = acc {
        push_glyph(p, accent(a), x, top, k);
    }
}

fn chars(text: &str, face: Face) -> Vec<char> {
    match face {
        Face::Caps => text.chars().flat_map(normalise).collect(),
        _ => text.chars().map(plain).collect(),
    }
}

/// A space or a no-break space (which [`wrap_text`] never breaks at).
fn is_space(c: char) -> bool {
    c == ' ' || c == '\u{a0}'
}

/// `text` in `face` with cap height `height_mm` and the baseline's left end
/// at `at`. Stroke it at [`Face::stroke_mm`].
pub fn stroke_text_face(at: Point, text: &str, height_mm: f64, face: Face) -> BezPath {
    let k = height_mm / 6.0;
    let mut p = BezPath::new();
    let mut x = at.x;
    for c in chars(text, face) {
        if is_space(c) {
            x += face.space() * k;
            continue;
        }
        draw_char(&mut p, c, x, at.y, height_mm, face);
        x += face.advance() * k;
    }
    p
}

/// Width of [`stroke_text_face`]'s text in mm (without the trailing letter
/// spacing).
pub fn text_width(text: &str, height_mm: f64, face: Face) -> f64 {
    let k = height_mm / 6.0;
    let cs = chars(text, face);
    if cs.is_empty() {
        return 0.0;
    }
    let w: f64 = cs.iter().map(|c| if is_space(*c) { face.space() } else { face.advance() }).sum();
    // The last character has 4 units of ink, not a full advance.
    let last = if cs.last().is_some_and(|c| is_space(*c)) { face.space() } else { face.advance() } - 4.0;
    (w - last) * k
}

/// Breaks `text` into lines no wider than `max_w` at cap height `h`, at
/// spaces (a word longer than a line is kept whole).
pub fn wrap_text(text: &str, h: f64, face: Face, max_w: f64) -> Vec<String> {
    wrap_by(text, max_w, |s| text_width(s, h, face))
}

/// True when the stroke font draws something for `c` in `face` (what
/// [`stroke_text_face`] would draw; a space counts).
pub(crate) fn has_stroke_glyph(c: char, face: Face) -> bool {
    let cs = chars(c.encode_utf8(&mut [0u8; 4]), face);
    cs.iter().all(|&c| {
        if is_space(c) || render_has(c) {
            return true;
        }
        if face != Face::Caps && !rounded(c).is_empty() {
            return true;
        }
        if face != Face::Caps && c.is_lowercase() {
            if !lower(c, face == Face::Readable).is_empty() {
                return true;
            }
            let up: Vec<char> = c.to_uppercase().collect();
            return matches!(up.as_slice(), [u] if matches!(decompose(*u), (_, Some(_))));
        }
        let (base, _) = decompose(c);
        !glyph(base).is_empty() || (face != Face::Caps && !rounded(base).is_empty())
    })
}

/// Breaks `text` into lines no wider than `max_w` by `width`, at spaces (a
/// word longer than a line is kept whole).
pub(crate) fn wrap_by(text: &str, max_w: f64, width: impl Fn(&str) -> f64) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        if line.is_empty() {
            line.push_str(word);
            continue;
        }
        let mut cand = line.clone();
        cand.push(' ');
        cand.push_str(word);
        if width(&cand) <= max_w {
            line = cand;
        } else {
            out.push(core::mem::take(&mut line));
            line.push_str(word);
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// `text` in the single-stroke font with cap height `height_mm` and the
/// baseline's left end at `at`; lower case is drawn upper case. Every
/// character advances by `height_mm`. Stroke at about `height_mm / 10`.
pub fn stroke_label(at: Point, text: &str, height_mm: f64) -> BezPath {
    let k = height_mm / 6.0;
    let mut p = BezPath::new();
    let mut x = at.x;
    for c in text.chars().flat_map(normalise) {
        draw_char(&mut p, c, x, at.y, height_mm, Face::Caps);
        x += 6.0 * k;
    }
    p
}

/// Width of [`stroke_label`]'s text in mm (advance × characters, without the
/// trailing 2-unit spacing).
pub fn label_width(text: &str, height_mm: f64) -> f64 {
    let n = text.chars().flat_map(normalise).count();
    if n == 0 { 0.0 } else { n as f64 * height_mm - height_mm / 3.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_digits() {
        let p = stroke_label(Point::new(0.0, 6.0), "Print 1", 6.0);
        assert!(!p.elements().is_empty());
        // Lower case equals upper case.
        assert_eq!(stroke_label(Point::ZERO, "ab", 3.0), stroke_label(Point::ZERO, "AB", 3.0));
        // Accents add strokes.
        let plain = stroke_label(Point::ZERO, "O", 3.0).elements().len();
        assert!(stroke_label(Point::ZERO, "ő", 3.0).elements().len() > plain);
        assert!((label_width("12", 3.0) - 5.0).abs() < 1e-12);
    }

    #[test]
    fn caps_face_is_stroke_label() {
        for s in ["Print at 100 % / Actual size", "Név: ő ű", "a-b"] {
            assert_eq!(
                stroke_text_face(Point::new(1.0, 9.0), s, 3.0, Face::Caps),
                stroke_label(Point::new(1.0, 9.0), s, 3.0)
            );
            // Spaces advance like letters in the Caps face.
            assert!((text_width(s, 3.0, Face::Caps) - label_width(s, 3.0)).abs() < 1e-9, "{s}");
        }
    }

    #[test]
    fn every_lower_case_letter_has_ink() {
        for face in [Face::Sans, Face::Readable] {
            for c in ('a'..='z').chain("áéíóöőúüűŵŷ".chars()) {
                let p = stroke_text_face(Point::ZERO, &c.to_string(), 6.0, face);
                assert!(!p.elements().is_empty(), "{c} in {face:?}");
                assert_ne!(p, stroke_text_face(Point::ZERO, &c.to_uppercase().to_string(), 6.0, face), "{c}");
            }
        }
    }

    #[test]
    fn readable_b_d_p_q_are_not_mirror_images() {
        // In Sans, d is b mirrored about x = 2; in Readable it is not.
        let mirror = |g: Glyph| -> Vec<Vec<(i64, i64)>> {
            let mut v: Vec<Vec<(i64, i64)>> = g
                .iter()
                .map(|l| {
                    let mut l: Vec<(i64, i64)> =
                        l.iter().map(|(x, y)| ((40.0 - 10.0 * x) as i64, (10.0 * y) as i64)).collect();
                    l.sort();
                    l
                })
                .collect();
            v.sort();
            v
        };
        let canon = |g: Glyph| -> Vec<Vec<(i64, i64)>> {
            let mut v: Vec<Vec<(i64, i64)>> = g
                .iter()
                .map(|l| {
                    let mut l: Vec<(i64, i64)> =
                        l.iter().map(|(x, y)| ((10.0 * x) as i64, (10.0 * y) as i64)).collect();
                    l.sort();
                    l
                })
                .collect();
            v.sort();
            v
        };
        assert_eq!(mirror(lower('b', false)), canon(lower('d', false)));
        assert_ne!(mirror(lower('b', true)), canon(lower('d', true)));
        assert_ne!(mirror(lower('p', true)), canon(lower('q', true)));
    }

    #[test]
    fn readable_is_wider_and_wrap_respects_width() {
        let s = "Join the dots with diagonals and finish the plait.";
        assert!(text_width(s, 3.0, Face::Readable) > text_width(s, 3.0, Face::Sans));
        for face in [Face::Caps, Face::Sans, Face::Readable] {
            let lines = wrap_text(s, 3.0, face, 60.0);
            assert!(lines.len() > 1);
            assert_eq!(lines.join(" "), s);
            for l in &lines {
                assert!(text_width(l, 3.0, face) <= 60.0 + 1e-9, "{l}");
            }
        }
    }
}
