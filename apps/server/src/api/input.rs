//! Document inputs accepted by the render and storage endpoints.

use knotwork_core::Design;
use knotwork_format::embed::{Extracted, extract_png, extract_svg};
use knotwork_format::{Document, Layout, compact, write};
use knotwork_geom::Style;

use super::error::{self, Error, Result};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// A Document read from any supported input, migrated to the current format.
#[derive(Clone, Debug)]
pub struct Loaded {
    /// The Document.
    pub doc: Document,
    /// What it was read from: `knot`, `svg`, `png`, `compact` or `ckm-url`.
    pub origin: &'static str,
    /// Things the caller should know (migration, newer minor, unknown kinds,
    /// an embedded Document whose drawing was edited), English.
    pub notices: Vec<String>,
}

impl Loaded {
    /// The buildable Design (an `unbuildable_design` input error when the
    /// Document uses kinds this build does not know).
    pub fn design(&self) -> Result<&Design> {
        self.doc.design().map_err(|e| Error::input("unbuildable_design", e.to_string()))
    }

    /// The Compact code for a share link, if the Design has one.
    pub fn compact_code(&self) -> Option<String> {
        compact::encode(&self.design().ok()?.compact_model()?).ok()
    }
}

/// Reads a Document from bytes: `.knot` JSON, an SVG or PNG with an
/// embedded Document, a Compact code (`K…`, optionally `compact:K…`), a
/// share link (`…#k=K…`) or a celtic-knot-maker link. Older formats are
/// migrated (with a notice).
pub fn load(input: &[u8]) -> Result<Loaded> {
    if input.starts_with(PNG_SIGNATURE) {
        let ex = extract_png(input).map_err(|e| Error::input("embed_corrupt", format!("png: {e}")))?;
        return extracted(ex, "png");
    }
    let body = input.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(input);
    let start = body.iter().position(|b| !b.is_ascii_whitespace()).map_or(&[][..], |i| &body[i..]);
    match start.first() {
        Some(b'{') => {
            let parsed = knotwork_format::parse(input).map_err(|e| error::format("document", &e))?;
            Ok(Loaded {
                doc: parsed.document,
                origin: "knot",
                notices: parsed.notices.iter().map(ToString::to_string).collect(),
            })
        }
        Some(b'<') => {
            let ex = extract_svg(input).map_err(|e| Error::input("embed_corrupt", format!("svg: {e}")))?;
            extracted(ex, "svg")
        }
        Some(_) => {
            let text = std::str::from_utf8(start)
                .map_err(|_| Error::input("unrecognised_input", "not a Knotwork Document (not UTF-8 text)"))?;
            from_text(text.trim())
        }
        None => Err(Error::input("empty_input", "the input is empty")),
    }
}

fn extracted(ex: Option<Extracted>, origin: &'static str) -> Result<Loaded> {
    let Some(ex) = ex else {
        return Err(Error::input("no_embedded_document", format!("the {origin} has no embedded Knotwork Document")));
    };
    let mut notices: Vec<String> = Vec::new();
    if !ex.checks.doc_ok {
        notices.push("the embedded Document's checksum does not verify".into());
    }
    if ex.checks.geometry == knotwork_format::embed::Match::Changed {
        notices.push("the drawing was edited after export; using the embedded Document".into());
    }
    notices.extend(ex.notices.iter().map(ToString::to_string));
    Ok(Loaded { doc: ex.document, origin, notices })
}

fn from_text(text: &str) -> Result<Loaded> {
    let text = text.strip_prefix("compact:").unwrap_or(text);
    if let Some(code) = compact::from_url(text) {
        return from_compact(code);
    }
    if text.starts_with(['K', 'k']) && !text.contains(['/', '?', '=']) {
        return from_compact(text);
    }
    if text.contains("cols=") && text.contains("k=") {
        let imp = knotwork_format::import::celtic_knot_maker_url(text)
            .map_err(|e| Error::input("bad_url", format!("celtic-knot-maker link: {e}")))?;
        return Ok(Loaded { doc: imp.document, origin: "ckm-url", notices: Vec::new() });
    }
    Err(Error::input(
        "unrecognised_input",
        "not a .knot Document, an SVG/PNG with an embedded Document, a Compact code or a share link",
    ))
}

fn from_compact(code: &str) -> Result<Loaded> {
    let code = code.trim();
    let m =
        compact::decode(code).map_err(|e| Error::input("bad_compact_code", format!("compact code {code:?}: {e}")))?;
    let design =
        Design::from_compact(&m).map_err(|e| Error::input("bad_compact_code", format!("compact code: {e}")))?;
    Ok(Loaded { doc: Document::new(design, Style::default()), origin: "compact", notices: Vec::new() })
}

/// Writes a Document as `.knot` bytes (pretty, the CLI's default layout).
pub fn write_pretty(doc: &Document) -> Result<Vec<u8>> {
    write(doc, Layout::Pretty).map_err(|e| Error::internal("write_failed", format!("cannot write: {e}")))
}
