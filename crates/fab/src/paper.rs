//! Paper presets.

use alloc::borrow::Cow;

use knotwork_geom::kurbo::{Rect, Size};

/// Page orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Orientation {
    /// Short side across.
    #[default]
    Portrait,
    /// Long side across.
    Landscape,
}

impl Orientation {
    /// The other orientation.
    pub const fn flipped(self) -> Orientation {
        match self {
            Orientation::Portrait => Orientation::Landscape,
            Orientation::Landscape => Orientation::Portrait,
        }
    }
}

/// A sheet of paper and its printable margin. `w_mm × h_mm` are the portrait
/// dimensions (`w ≤ h` for the shipped sizes); [`Paper::size`] applies the
/// orientation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Paper {
    /// Preset id (`"a4"`), or `"custom"`.
    pub id: Cow<'static, str>,
    /// Portrait width in mm.
    pub w_mm: f64,
    /// Portrait height in mm.
    pub h_mm: f64,
    /// Unprintable margin on every side in mm (default 5).
    pub margin_mm: f64,
    /// Orientation.
    pub orientation: Orientation,
}

/// The default printable margin in mm.
pub const DEFAULT_MARGIN_MM: f64 = 5.0;

const fn preset(id: &'static str, w_mm: f64, h_mm: f64) -> Paper {
    Paper { id: Cow::Borrowed(id), w_mm, h_mm, margin_mm: DEFAULT_MARGIN_MM, orientation: Orientation::Portrait }
}

static PAPERS: [Paper; 6] = [
    preset("a5", 148.0, 210.0),
    preset("a4", 210.0, 297.0),
    preset("a3", 297.0, 420.0),
    preset("letter", 215.9, 279.4),
    preset("legal", 215.9, 355.6),
    preset("tabloid", 279.4, 431.8),
];

/// The shipped paper presets (plus A5): A5, A4, A3, Letter, Legal,
/// Tabloid — portrait, margin 5 mm.
pub fn shipped_papers() -> &'static [Paper] {
    &PAPERS
}

impl Paper {
    /// A shipped preset by id.
    pub fn preset(id: &str) -> Option<Paper> {
        PAPERS.iter().find(|p| p.id == id).cloned()
    }

    /// ISO A4 portrait, margin 5 mm.
    pub fn a4() -> Paper {
        PAPERS[1].clone()
    }

    /// A custom size in mm (portrait dimensions as given), margin 5 mm.
    pub fn custom(w_mm: f64, h_mm: f64) -> Paper {
        Paper {
            id: Cow::Borrowed("custom"),
            w_mm,
            h_mm,
            margin_mm: DEFAULT_MARGIN_MM,
            orientation: Orientation::Portrait,
        }
    }

    /// The same paper in another orientation.
    pub fn with_orientation(mut self, orientation: Orientation) -> Paper {
        self.orientation = orientation;
        self
    }

    /// The same paper with another margin.
    pub fn with_margin(mut self, margin_mm: f64) -> Paper {
        self.margin_mm = margin_mm;
        self
    }

    /// Page size in mm with the orientation applied.
    pub fn size(&self) -> Size {
        let (a, b) = (self.w_mm.min(self.h_mm), self.w_mm.max(self.h_mm));
        match self.orientation {
            Orientation::Portrait => Size::new(a, b),
            Orientation::Landscape => Size::new(b, a),
        }
    }

    /// Page size in PDF points: `mm × 72 / 25.4` exactly.
    pub fn size_pt(&self) -> Size {
        let s = self.size();
        Size::new(mm_to_pt(s.width), mm_to_pt(s.height))
    }

    /// The printable area on the page (page mm, origin top-left).
    pub fn printable(&self) -> Rect {
        let s = self.size();
        let m = self.margin_mm.max(0.0);
        Rect::new(m, m, (s.width - m).max(m), (s.height - m).max(m))
    }
}

/// PDF points per millimetre: `72 / 25.4`.
pub const PT_PER_MM: f64 = 72.0 / 25.4;

/// Millimetres to PDF points.
pub fn mm_to_pt(mm: f64) -> f64 {
    mm * 72.0 / 25.4
}
