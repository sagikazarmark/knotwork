//! Share: the Compact code of the current Grid
//! Design, grouped for reading aloud, its losses, the `#k=` fragment on web
//! start, and the "Paste a code" path (a code, a share link or a
//! celtic-knot-maker link). Pure.

use knotwork_core::Design;
use knotwork_format::Document;
use knotwork_format::compact::{self, CompactError};
use knotwork_geom::Style;

use crate::i18n::{Msg, t};

/// Characters per group in the displayed code.
pub const GROUP: usize = 4;

/// A shareable code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareCode {
    /// The code as encoded (`K1…`), used in links.
    pub code: String,
    /// The code in hyphenated groups of four (decoding ignores hyphens).
    pub grouped: String,
    /// What the code leaves out (from `Design::compact_losses`) plus the
    /// Style, which a code never carries.
    pub losses: Vec<String>,
}

/// Why a Design cannot be shared as a code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareBlocked {
    /// Not a Grid Source.
    NotGrid,
    /// Half-integer rows.
    HalfRows,
    /// Larger than a v1 code carries (64 × 64).
    TooLarge,
    /// The encoder refused (unexpected).
    Encode(String),
}

impl ShareBlocked {
    /// The explanation shown instead of the code.
    pub fn message(&self) -> String {
        match self {
            ShareBlocked::NotGrid => t("share-grid-only"),
            ShareBlocked::HalfRows => t("share-half-rows"),
            ShareBlocked::TooLarge => {
                Msg::new("share-too-large").arg("max", knotwork_format::compact::MAX_SIDE).render()
            }
            ShareBlocked::Encode(m) => m.clone(),
        }
    }
}

/// Groups `code` in hyphen-separated runs of [`GROUP`] characters.
pub fn group(code: &str) -> String {
    let chars: Vec<char> = code.chars().filter(|c| *c != '-' && !c.is_whitespace()).collect();
    chars.chunks(GROUP).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
}

fn loss_id(loss: &str) -> Option<&'static str> {
    Some(match loss {
        "stitch parameters" => "share-loss-stitch",
        "per-crossing flips" => "share-loss-flips",
        "terminations" => "share-loss-terminations",
        "strand overrides" => "share-loss-overrides",
        _ => return None,
    })
}

/// The Compact code of a Design, or why there is none (non-Grid, half rows,
/// too large).
pub fn share_code(design: &Design) -> Result<ShareCode, ShareBlocked> {
    let Some(g) = design.as_grid() else { return Err(ShareBlocked::NotGrid) };
    if !g.rows.is_integer() {
        return Err(ShareBlocked::HalfRows);
    }
    let model = design.compact_model().ok_or(ShareBlocked::NotGrid)?;
    let code = compact::encode(&model).map_err(|e| match e {
        CompactError::SizeOutOfRange => ShareBlocked::TooLarge,
        e => ShareBlocked::Encode(e.to_string()),
    })?;
    let mut losses: Vec<String> =
        design.compact_losses().into_iter().map(|l| loss_id(l).map_or_else(|| l.to_owned(), t)).collect();
    losses.push(t("share-loss-style"));
    Ok(ShareCode { grouped: group(&code), code, losses })
}

/// A code that failed to decode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeError {
    /// The character position in the text as given, when the decoder knows it.
    pub index: Option<usize>,
    /// The decoder's message.
    pub message: String,
}

impl CodeError {
    /// `Character 7: …` or the message alone.
    pub fn render(&self) -> String {
        match self.index {
            Some(i) => Msg::new("share-code-error-at").arg("index", i + 1).arg("msg", self.message.clone()).render(),
            None => Msg::new("share-code-error").arg("msg", self.message.clone()).render(),
        }
    }
}

fn code_error(e: CompactError) -> CodeError {
    let index = match &e {
        CompactError::BadChar { index, .. } | CompactError::InvalidBody { index } => Some(*index),
        CompactError::BadMagic => Some(0),
        CompactError::UnsupportedVersion(_) => Some(1),
        _ => None,
    };
    CodeError { index, message: e.to_string() }
}

/// Decodes a code (hyphens, spaces and case ignored) into a Grid Design.
pub fn decode_design(code: &str) -> Result<Design, CodeError> {
    let model = compact::decode(code).map_err(code_error)?;
    Design::from_compact(&model).map_err(|e| CodeError { index: None, message: e.to_string() })
}

/// A new Untitled Document (default Style) holding a decoded code.
pub fn document_from_code(code: &str) -> Result<Document, CodeError> {
    Ok(Document::new(decode_design(code)?, Style::default()))
}

/// The code in a location hash (`#k=CODE`, possibly among other `&`
/// parameters; `%XX` decoded, as pasted links may carry it).
pub fn code_from_hash(hash: &str) -> Option<String> {
    let frag = hash.strip_prefix('#').unwrap_or(hash);
    form_urlencoded::parse(frag.as_bytes())
        .find(|(k, _)| k == "k")
        .map(|(_, v)| v.into_owned())
        .filter(|c| !c.is_empty())
}

/// The JavaScript that removes the fragment without a reload, so a
/// reload does not reopen the code over later edits.
pub const STRIP_HASH_JS: &str =
    "if (location.hash) { history.replaceState(null, '', location.pathname + location.search); } return true;";

/// The JavaScript that reads the fragment. The web router rewrites the URL to
/// the parsed Route before the app's first task runs, which drops the
/// fragment, so the navigation entry's URL (the address the page was opened
/// with) is the fallback.
pub const READ_HASH_JS: &str = "if (window.location.hash) { return window.location.hash; } \
     const n = (performance.getEntriesByType && performance.getEntriesByType('navigation')[0]) || null; \
     const u = n ? String(n.name) : ''; const i = u.indexOf('#'); return i >= 0 ? u.slice(i) : '';";

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, Cell, GridSource, Half, Pivot};

    fn grid(cols: u32, rows: u32) -> GridSource {
        GridSource::new(cols, rows)
    }

    #[test]
    fn grouping_round_trips_through_the_decoder() {
        let mut g = grid(5, 7);
        g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
        g.breaks.insert(Pivot::new(6, 5), Break::Vertical);
        g.masks.insert(Cell::new(0, 0));
        let d = Design::grid(g);
        let s = share_code(&d).unwrap();
        assert!(s.code.starts_with("K1"));
        assert!(s.grouped.split('-').all(|p| !p.is_empty() && p.len() <= GROUP));
        assert!(s.grouped.split('-').rev().skip(1).all(|p| p.len() == GROUP));
        assert_eq!(s.grouped.replace('-', ""), s.code);
        assert_eq!(decode_design(&s.grouped).unwrap(), d);
        assert_eq!(decode_design(&s.grouped.to_lowercase()).unwrap(), d);
        assert_eq!(s.losses, vec![t("share-loss-style")]);
        assert_eq!(group("K1020300009"), "K102-0300-009");
        assert_eq!(group("K102-0300 009"), "K102-0300-009");
    }

    #[test]
    fn non_grid_and_half_rows_are_blocked() {
        let free = knotwork_format::parse(
            include_str!("../../../../docs/spec/fixtures/1.0.0/free-triangle-trefoil/fixture.knot").as_bytes(),
        )
        .unwrap()
        .document;
        assert_eq!(share_code(&free.design), Err(ShareBlocked::NotGrid));
        let half = Design::grid(GridSource::with_rows(4, Half::half_more(2)));
        assert_eq!(share_code(&half), Err(ShareBlocked::HalfRows));
        assert_eq!(share_code(&Design::grid(grid(65, 2))), Err(ShareBlocked::TooLarge));
        assert!(ShareBlocked::NotGrid.message().contains("Grid"));
    }

    #[test]
    fn flips_are_reported_as_losses() {
        let doc = knotwork_format::parse(
            include_str!("../../../../docs/spec/fixtures/1.0.0/flip-one-crossing/fixture.knot").as_bytes(),
        )
        .unwrap()
        .document;
        let s = share_code(&doc.design).unwrap();
        assert!(s.losses.contains(&t("share-loss-flips")), "{:?}", s.losses);
    }

    #[test]
    fn hash_parsing() {
        assert_eq!(code_from_hash("#k=K102-0300"), Some("K102-0300".into()));
        assert_eq!(code_from_hash("#x=1&k=K1AB"), Some("K1AB".into()));
        assert_eq!(code_from_hash("k=K1%2DAB"), Some("K1-AB".into()));
        // An escape at the very end decodes too.
        assert_eq!(code_from_hash("#k=K1AB%2D"), Some("K1AB-".into()));
        assert_eq!(code_from_hash("#k="), None);
        assert_eq!(code_from_hash(""), None);
        assert_eq!(code_from_hash("#top"), None);
    }

    #[test]
    fn bad_codes_report_the_character() {
        let d = Design::grid(grid(2, 3));
        let s = share_code(&d).unwrap();
        // Mistype the 6th character of the grouped form with a letter outside the alphabet.
        let mut bad: Vec<char> = s.grouped.chars().collect();
        bad[5] = 'U';
        let e = decode_design(&bad.iter().collect::<String>()).unwrap_err();
        assert_eq!(e.index, Some(5));
        assert!(e.render().starts_with("Character 6"), "{}", e.render());
        let e = decode_design("X1").unwrap_err();
        assert_eq!(e.index, Some(0));
        // A checksum error has no position.
        let mut swapped = s.code.clone().into_bytes();
        let last = swapped.len() - 1;
        swapped[last] = if swapped[last] == b'0' { b'1' } else { b'0' };
        let e = decode_design(std::str::from_utf8(&swapped).unwrap()).unwrap_err();
        assert_eq!(e.index, None);
        let doc = document_from_code(&s.code).unwrap();
        assert_eq!(doc.design, d);
    }
}
