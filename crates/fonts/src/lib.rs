#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use skrifa::MetadataProvider;
use skrifa::raw::FontRef;

/// Atkinson Hyperlegible Next, variable `wght` 200–800 (TrueType, 114 552 bytes).
pub const ATKINSON_HYPERLEGIBLE_NEXT: &[u8] = include_bytes!("../fonts/AtkinsonHyperlegibleNext[wght].ttf");

/// The font's licence notice (SIL OFL 1.1 with the copyright line), to be
/// shown wherever the bytes ship: `knotwork licences`, Help ▸ About.
pub const OFL: &str = include_str!("../fonts/OFL.txt");

/// SHA-256 of [`ATKINSON_HYPERLEGIBLE_NEXT`]; a test pins the bytes to it.
pub const SHA256: &str = "5a455d1cfa099b601ab70751bb9673e8fe1854dc4500c80e1a220d0d75e31745";

/// Where the file came from: repository, commit and path.
pub const SOURCE: &str = "google/fonts@95f4904fc8bcf26d3420fe315560c96417c6dec7 ofl/atkinsonhyperlegiblenext";

/// The characters a stroke glyph stands in for because the font lacks them: `≡`,
/// the L3 prompt's congruence sign. Kept to a handful; a
/// fourth entry is the trigger to decide the typeface again.
pub const FALLBACK: &[char] = &['≡'];

/// The font's `name`-table family name.
pub const FAMILY: &str = "Atkinson Hyperlegible Next";

/// True when the font has a glyph for `c`.
pub fn covered(c: char) -> bool {
    let Ok(font) = FontRef::new(ATKINSON_HYPERLEGIBLE_NEXT) else { return false };
    font.charmap().map(c).is_some()
}

/// The characters of `text` the font has no glyph for — control characters
/// excepted — each once, in order of first appearance. Empty means every
/// character sets in the font; the string owners' coverage tests assert that
/// nothing outside [`FALLBACK`] comes back.
pub fn uncovered(text: &str) -> Vec<char> {
    let Ok(font) = FontRef::new(ATKINSON_HYPERLEGIBLE_NEXT) else { return text.chars().collect() };
    let map = font.charmap();
    let mut out: Vec<char> = Vec::new();
    for c in text.chars() {
        if !c.is_control() && map.map(c).is_none() && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn sha256(bytes: &[u8]) -> String {
        Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn the_file_is_the_pinned_one() {
        let pin: serde_json::Value = serde_json::from_str(include_str!("../google-fonts.json")).unwrap();
        let field = |key: &str| pin[key].as_str().unwrap();
        assert_eq!(SOURCE, format!("{}@{} {}", field("repository"), field("revision"), field("directory")));
        assert_eq!(pin["files"]["AtkinsonHyperlegibleNext[wght].ttf"], SHA256);
        assert_eq!(sha256(ATKINSON_HYPERLEGIBLE_NEXT), SHA256);
        assert_eq!(pin["files"]["OFL.txt"], sha256(OFL.as_bytes()));
        assert_eq!(ATKINSON_HYPERLEGIBLE_NEXT.len(), 114_552);
        let font = FontRef::new(ATKINSON_HYPERLEGIBLE_NEXT).unwrap();
        assert!(font.axes().iter().any(|a| a.tag() == skrifa::Tag::new(b"wght")), "a variable weight axis");
    }

    #[test]
    fn the_notice_is_the_ofl_with_the_copyright_line_and_no_reserved_name() {
        assert!(OFL.starts_with("Copyright 2020-2024 The Atkinson Hyperlegible Next Project Authors"));
        assert!(OFL.contains("SIL Open Font License, Version 1.1"));
        // The only mention of a Reserved Font Name is the licence's own definition.
        assert_eq!(OFL.matches("Reserved Font Name").count(), 1);
    }

    #[test]
    fn coverage_of_the_seven_languages_and_the_fallbacks() {
        // Welsh circumflex and grave letters, Hungarian double acutes, and the
        // characters the 2020 Atkinson Hyperlegible lacked.
        assert_eq!(
            uncovered("tŷ dŵr Ŵŵ Ŷŷ Ẁẁ Ẃẃ Ẅẅ Ỳỳ ő ű Ő Ű ß ç œ ¿ ¡ « » – — ’ × ½ ¼ 0123456789 .,;:!?()[]"),
            Vec::<char>::new()
        );
        assert_eq!(uncovered("x ≡ 1 (mod 2)"), vec!['≡']);
        assert_eq!(uncovered("✓ ✗ → ≡\n"), vec!['✓', '✗', '→', '≡']);
        for c in FALLBACK {
            assert!(!covered(*c), "{c} is a fallback because the font lacks it");
        }
        assert!(covered('a') && covered('\u{a0}') && covered('\u{2009}') && !covered('\u{202f}'));
    }
}
