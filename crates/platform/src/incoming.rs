//! Deciding what an opened or dropped file is: a `.knot` Document,
//! an SVG/PNG carrying an embedded Document, an underlay image, or nothing usable.

use knotwork_format::embed::{Extracted, extract_png, extract_svg};
use knotwork_format::{Document, Notice};

use crate::types::{Opened, extension};

/// What a file turned out to be.
#[derive(Clone, Debug, PartialEq)]
pub enum Incoming {
    /// A `.knot` Document.
    Document {
        /// The Document.
        document: Box<Document>,
        /// Migration and other notices.
        notices: Vec<Notice>,
    },
    /// An SVG or PNG with an embedded Document.
    Embedded(Box<Extracted>),
    /// An image without an embedded Document: offer it as an underlay.
    Underlay {
        /// `image/svg+xml`, `image/png` or `image/jpeg`.
        mime: &'static str,
    },
    /// Not something Knotwork can use.
    Rejected {
        /// Why, for the message shown to the user.
        reason: String,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Knot,
    Svg,
    Png,
    Jpeg,
    Unknown,
}

fn sniff(bytes: &[u8]) -> Kind {
    let head = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let trimmed = head.trim_ascii_start();
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Kind::Png
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Kind::Jpeg
    } else if trimmed.starts_with(b"{") {
        Kind::Knot
    } else if trimmed.starts_with(b"<") && trimmed.windows(4).take(4096).any(|w| w == b"<svg") {
        Kind::Svg
    } else {
        Kind::Unknown
    }
}

fn declared(name: &str, mime: Option<&str>) -> Kind {
    let by_mime = match mime.map(|m| m.split(';').next().unwrap_or("").trim().to_ascii_lowercase()) {
        Some(m) if m == crate::types::KNOT_MIME || m == "application/json" => Kind::Knot,
        Some(m) if m == "image/svg+xml" => Kind::Svg,
        Some(m) if m == "image/png" => Kind::Png,
        Some(m) if m == "image/jpeg" => Kind::Jpeg,
        _ => Kind::Unknown,
    };
    if by_mime != Kind::Unknown {
        return by_mime;
    }
    match extension(name).map(str::to_ascii_lowercase).as_deref() {
        Some("knot" | "json") => Kind::Knot,
        Some("svg") => Kind::Svg,
        Some("png") => Kind::Png,
        Some("jpg" | "jpeg") => Kind::Jpeg,
        _ => Kind::Unknown,
    }
}

/// Classifies file contents by name/MIME, falling back to sniffing the bytes.
pub fn classify(name: &str, mime: Option<&str>, bytes: &[u8]) -> Incoming {
    let kind = match declared(name, mime) {
        Kind::Unknown => sniff(bytes),
        k => k,
    };
    match kind {
        Kind::Knot => match knotwork_format::parse(bytes) {
            Ok(p) => Incoming::Document { document: Box::new(p.document), notices: p.notices },
            Err(e) => Incoming::Rejected { reason: e.to_string() },
        },
        Kind::Svg => match extract_svg(bytes) {
            Ok(Some(x)) => Incoming::Embedded(Box::new(x)),
            Ok(None) => Incoming::Underlay { mime: "image/svg+xml" },
            Err(e) => {
                tracing::warn!(error = %e, "embedded Document unreadable; offering the SVG as an underlay");
                Incoming::Underlay { mime: "image/svg+xml" }
            }
        },
        Kind::Png => match extract_png(bytes) {
            Ok(Some(x)) => Incoming::Embedded(Box::new(x)),
            Ok(None) => Incoming::Underlay { mime: "image/png" },
            Err(knotwork_format::embed::EmbedError::BadPng(m)) => {
                Incoming::Rejected { reason: format!("bad PNG: {m}") }
            }
            Err(e) => {
                tracing::warn!(error = %e, "embedded Document unreadable; offering the PNG as an underlay");
                Incoming::Underlay { mime: "image/png" }
            }
        },
        Kind::Jpeg => Incoming::Underlay { mime: "image/jpeg" },
        Kind::Unknown => Incoming::Rejected { reason: format!("{name}: not a Knotwork document or image") },
    }
}

impl Opened {
    /// [`classify`] for an opened file.
    pub fn classify(&self) -> Incoming {
        classify(&self.name, self.mime.as_deref(), &self.bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Design, GridSource};
    use knotwork_format::{Layout, write};

    fn doc() -> Document {
        Document::new(Design::grid(GridSource::new(2, 3)), knotwork_geom::Style::default())
    }

    #[test]
    fn knot_documents() {
        let bytes = write(&doc(), Layout::Pretty).unwrap();
        assert!(matches!(classify("a.knot", None, &bytes), Incoming::Document { .. }));
        assert!(matches!(classify("noext", None, &bytes), Incoming::Document { .. }), "sniffed");
        assert!(matches!(classify("a.knot", None, b"{\"x\":1}"), Incoming::Rejected { .. }));
    }

    #[test]
    fn images() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>"#;
        assert_eq!(classify("u.svg", None, svg), Incoming::Underlay { mime: "image/svg+xml" });
        assert_eq!(classify("drop", None, svg), Incoming::Underlay { mime: "image/svg+xml" });
        assert_eq!(classify("p.jpg", None, &[0xFF, 0xD8, 0xFF, 0]), Incoming::Underlay { mime: "image/jpeg" });
        assert!(matches!(classify("x.bin", None, b"\0\0"), Incoming::Rejected { .. }));
    }

    #[test]
    fn embedded_svg() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>"#;
        let payload = knotwork_format::embed::svg_payload(&doc(), None, svg, &Default::default()).unwrap();
        let svg = knotwork_format::embed::inject_svg(svg, &payload);
        match classify("e.svg", Some("image/svg+xml"), svg.as_bytes()) {
            Incoming::Embedded(x) => assert_eq!(x.document, doc()),
            other => panic!("{other:?}"),
        }
    }
}
