//! The typeface of a PDF for reading: [`Typeface::Stroke`] draws
//! every string with the single-stroke font of [`crate::font`] (today's
//! bytes, byte for byte); [`Typeface::Embedded`] sets text as PDF text in an
//! embedded, subsetted font whose bytes the caller supplies — `knotwork-fab`
//! ships no font and reads no filesystem.
//!
//! The `no_std` page layout measures text through [`TextMetrics`], a trait
//! object the font comes with, so it stays font-free and testable with a
//! stub; under the `pdf` feature [`EmbeddedFont::parse`] builds the metrics
//! from the font program with `skrifa` (krilla's own font parser, so one copy
//! is linked).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

/// What the page layout needs to know about an embedded face.
pub trait TextMetrics: Send + Sync {
    /// The glyph id of `c`; `None` when the face has no glyph for it.
    fn glyph(&self, c: char) -> Option<u32>;
    /// Horizontal advance of `c` in em (font units over units per em), at
    /// the regular weight or, with `light`, at the lighter one the second
    /// language uses (the regular again when the face has no weight axis).
    fn advance_em(&self, c: char, light: bool) -> f64;
    /// Cap height in em.
    fn cap_height_em(&self) -> f64;
    /// Whether the face has a lighter weight (a variable `wght` axis).
    fn has_light(&self) -> bool;
}

/// Letter spacing the Dyslexia preset adds between glyphs, em (the UI's `letter-spacing: 0.05em`).
pub const DYSLEXIA_LETTER_EM: f64 = 0.05;
/// Word spacing the Dyslexia preset adds at every space, em (the UI's
/// `word-spacing: 0.12em`).
pub const DYSLEXIA_WORD_EM: f64 = 0.12;
/// The `wght` of the second language's lighter weight, where the
/// face has the axis.
pub const LIGHT_WGHT: f32 = 300.0;

/// A font program with its metrics.
pub struct EmbeddedFont {
    bytes: Arc<Vec<u8>>,
    metrics: Arc<dyn TextMetrics>,
}

impl EmbeddedFont {
    /// A font from its bytes and metrics the caller provides (tests without a
    /// font; a binding with its own parser).
    pub fn with_metrics(bytes: Arc<Vec<u8>>, metrics: Arc<dyn TextMetrics>) -> EmbeddedFont {
        EmbeddedFont { bytes, metrics }
    }

    /// A font from its program, metrics read with `skrifa`; `None` when the
    /// bytes are not a font `skrifa` can read.
    #[cfg(feature = "pdf")]
    pub fn parse(bytes: Arc<Vec<u8>>) -> Option<EmbeddedFont> {
        let metrics = skrifa_metrics::SkrifaMetrics::parse(&bytes)?;
        Some(EmbeddedFont { bytes, metrics: Arc::new(metrics) })
    }

    /// The font program.
    pub fn bytes(&self) -> &Arc<Vec<u8>> {
        &self.bytes
    }

    /// The metrics.
    pub fn metrics(&self) -> &dyn TextMetrics {
        self.metrics.as_ref()
    }
}

impl fmt::Debug for EmbeddedFont {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmbeddedFont").field("bytes", &self.bytes.len()).finish_non_exhaustive()
    }
}

impl PartialEq for EmbeddedFont {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.bytes, &other.bytes) || self.bytes == other.bytes
    }
}

/// The typeface of a PDF for reading.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Typeface {
    /// The single-stroke font, as paths: today's output.
    #[default]
    Stroke,
    /// PDF text in this embedded font; a character it lacks falls back to a
    /// stroke glyph.
    Embedded(Arc<EmbeddedFont>),
}

impl Typeface {
    /// The embedded font, if any.
    pub fn embedded(&self) -> Option<&EmbeddedFont> {
        match self {
            Typeface::Stroke => None,
            Typeface::Embedded(f) => Some(f.as_ref()),
        }
    }
}

#[cfg(feature = "pdf")]
mod skrifa_metrics {
    use alloc::collections::BTreeMap;

    use skrifa::instance::{LocationRef, Size};
    use skrifa::raw::FontRef;
    use skrifa::{MetadataProvider, Tag};

    use super::{LIGHT_WGHT, TextMetrics};

    /// Metrics read once from the font program: every mapped character with
    /// its glyph id and its advances at the regular and the light weight.
    pub(super) struct SkrifaMetrics {
        map: BTreeMap<char, (u32, f64, f64)>,
        cap_height_em: f64,
        has_light: bool,
    }

    impl SkrifaMetrics {
        pub(super) fn parse(bytes: &[u8]) -> Option<SkrifaMetrics> {
            let font = FontRef::new(bytes).ok()?;
            let axes = font.axes();
            let has_light = axes.iter().any(|a| a.tag() == Tag::new(b"wght"));
            let light = axes.location([(Tag::new(b"wght"), LIGHT_WGHT)]);
            let regular = font.glyph_metrics(Size::unscaled(), LocationRef::default());
            let lighter = font.glyph_metrics(Size::unscaled(), &light);
            let m = font.metrics(Size::unscaled(), LocationRef::default());
            let upem = f64::from(m.units_per_em);
            if upem <= 0.0 {
                return None;
            }
            let cap_height_em = m.cap_height.map_or(0.7, |c| f64::from(c) / upem);
            let mut map = BTreeMap::new();
            for (cp, gid) in font.charmap().mappings() {
                let Some(c) = char::from_u32(cp) else { continue };
                let a = regular.advance_width(gid).map_or(0.0, |w| f64::from(w) / upem);
                let l = if has_light { lighter.advance_width(gid).map_or(a, |w| f64::from(w) / upem) } else { a };
                map.insert(c, (gid.to_u32(), a, l));
            }
            Some(SkrifaMetrics { map, cap_height_em, has_light })
        }
    }

    impl TextMetrics for SkrifaMetrics {
        fn glyph(&self, c: char) -> Option<u32> {
            self.map.get(&c).map(|g| g.0)
        }

        fn advance_em(&self, c: char, light: bool) -> f64 {
            self.map.get(&c).map_or(0.0, |g| if light { g.2 } else { g.1 })
        }

        fn cap_height_em(&self) -> f64 {
            self.cap_height_em
        }

        fn has_light(&self) -> bool {
            self.has_light
        }
    }
}
