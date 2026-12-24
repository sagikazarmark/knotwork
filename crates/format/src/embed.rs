//! Embedding the Document in SVG and PNG.
//!
//! **Envelope.** `write(doc, Canonical)` → optional raw deflate (level 6) →
//! standard base64 (`+/`, never base64url because `--` may not appear in an XML
//! comment). Header line:
//!
//! ```text
//! knot-document v=1.0.0 enc=deflate+base64 crc=<8 hex> geo=<8 hex> scene=<16 hex>
//! ```
//!
//! `crc` is [`crate::canonical_crc32`]; `geo` is [`geometry_crc32`] of the host SVG
//! (absent for PNG); `scene` is `knotwork_geom::scene_fingerprint` when a Scene was given.
//!
//! **SVG.** Right after the root start tag: a comment carrying the header line and
//! the base64 wrapped at 76 columns, then `<metadata>` as the first child holding a
//! `<knot:document>` element with the same data as attributes. Read order: a
//! verifying `<metadata>` wins; else a verifying comment; if both verify but differ,
//! `<metadata>` wins with [`Notice::EmbedConflict`].
//!
//! **PNG.** A `tEXt` chunk with keyword `knot:document` and text = header line, LF,
//! unwrapped base64, spliced before `IEND`. `iTXt` (compressed or not) is accepted
//! on read.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use knotwork_geom::Scene;

use crate::{Document, Layout, Notice, parse, write};

/// XML namespace of the `<knot:document>` element.
pub const NAMESPACE: &str = "https://knotwork.cc/ns/1";
/// PNG text keyword.
pub const PNG_KEYWORD: &str = "knot:document";
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
/// Inflated payloads larger than this are refused (the Document parse limit).
const MAX_INFLATED: usize = crate::limits::MAX_FILE;

/// Embedding options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbedOptions {
    /// Embed at all (false: emit nothing).
    pub embed_source: bool,
    /// Deflate before base64.
    pub deflate: bool,
    /// Put plain canonical JSON (XML-escaped) in `<metadata>`; the comment stays encoded.
    pub readable_metadata: bool,
    /// Largest encoded payload; larger payloads are skipped.
    pub max_payload: usize,
}

impl Default for EmbedOptions {
    fn default() -> Self {
        EmbedOptions { embed_source: true, deflate: true, readable_metadata: false, max_payload: 4 * 1024 * 1024 }
    }
}

/// The two SVG carriers, ready for [`inject_svg`]. Both empty when embedding is off.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct EmbedPayload {
    /// `<metadata><knot:document …>…</knot:document></metadata>`.
    pub metadata_xml: String,
    /// `<!-- knot-document … -->`.
    pub comment_block: String,
}

impl EmbedPayload {
    /// True when there is nothing to inject.
    pub fn is_empty(&self) -> bool {
        self.metadata_xml.is_empty() && self.comment_block.is_empty()
    }
}

/// An embedding error.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EmbedError {
    /// The encoded payload exceeds [`EmbedOptions::max_payload`]; the caller writes
    /// the file without it and reports [`Notice::EmbedSkipped`].
    TooLarge {
        /// Encoded size.
        size: usize,
        /// The cap.
        max: usize,
    },
    /// The Document cannot be written or the embedded one cannot be parsed.
    Document(String),
    /// The input is not UTF-8 SVG.
    NotUtf8,
    /// The input is not a PNG or its chunk structure is broken.
    BadPng(String),
    /// Carriers are present but none decodes.
    Corrupt(String),
}

impl fmt::Display for EmbedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EmbedError::TooLarge { size, max } => write!(f, "payload of {size} bytes exceeds {max}"),
            EmbedError::Document(m) => write!(f, "document: {m}"),
            EmbedError::NotUtf8 => f.write_str("SVG is not UTF-8"),
            EmbedError::BadPng(m) => write!(f, "bad PNG: {m}"),
            EmbedError::Corrupt(m) => write!(f, "embedded payload corrupt: {m}"),
        }
    }
}

impl core::error::Error for EmbedError {}

impl From<EmbedError> for crate::Error {
    fn from(e: EmbedError) -> crate::Error {
        crate::Error::Embed(e)
    }
}

/// Where an extracted Document came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbedSourceKind {
    /// The SVG `<metadata>` element.
    Metadata,
    /// The SVG comment block.
    Comment,
    /// A PNG `tEXt`/`iTXt` chunk.
    PngText,
}

/// Whether the host geometry still matches what was embedded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    /// Same `<path d>` data.
    Same,
    /// Edited since export.
    Changed,
    /// No geometry checksum (PNG, or not recorded).
    Unknown,
}

/// Integrity checks of an extracted payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checks {
    /// The payload's `crc` verified.
    pub doc_ok: bool,
    /// Geometry comparison.
    pub geometry: Match,
    /// The recorded Scene fingerprint, for renderer-drift detection.
    pub scene_fingerprint: Option<u64>,
}

/// An extracted Document.
#[derive(Clone, Debug, PartialEq)]
pub struct Extracted {
    /// The Document.
    pub document: Document,
    /// Integrity checks.
    pub checks: Checks,
    /// The carrier used.
    pub from: EmbedSourceKind,
    /// Notices (embed conflict, plus those from parsing the Document).
    pub notices: Vec<Notice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Enc {
    DeflateBase64,
    Base64,
    Json,
}

impl Enc {
    fn as_str(self) -> &'static str {
        match self {
            Enc::DeflateBase64 => "deflate+base64",
            Enc::Base64 => "base64",
            Enc::Json => "json",
        }
    }
    fn parse(s: &str) -> Option<Enc> {
        match s {
            "deflate+base64" => Some(Enc::DeflateBase64),
            "base64" => Some(Enc::Base64),
            "json" => Some(Enc::Json),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Header {
    version: String,
    enc: Enc,
    crc: u32,
    geo: Option<u32>,
    scene: Option<u64>,
}

impl Header {
    fn line(&self) -> String {
        let mut s = format!("knot-document v={} enc={} crc={:08x}", self.version, self.enc.as_str(), self.crc);
        if let Some(g) = self.geo {
            s.push_str(&format!(" geo={g:08x}"));
        }
        if let Some(f) = self.scene {
            s.push_str(&format!(" scene={f:016x}"));
        }
        s
    }

    fn attrs(&self) -> String {
        let mut s = format!(
            "xmlns:knot=\"{NAMESPACE}\" version=\"{}\" encoding=\"{}\" crc=\"{:08x}\"",
            self.version,
            self.enc.as_str(),
            self.crc
        );
        if let Some(g) = self.geo {
            s.push_str(&format!(" geo=\"{g:08x}\""));
        }
        if let Some(f) = self.scene {
            s.push_str(&format!(" scene=\"{f:016x}\""));
        }
        s
    }

    fn from_pairs<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> Option<Header> {
        let (mut version, mut enc, mut crc, mut geo, mut scene) = (None, None, None, None, None);
        for (k, v) in pairs {
            match k {
                "v" | "version" => version = Some(v.to_owned()),
                "enc" | "encoding" => enc = Enc::parse(v),
                "crc" => crc = u32::from_str_radix(v, 16).ok(),
                "geo" => geo = u32::from_str_radix(v, 16).ok(),
                "scene" => scene = u64::from_str_radix(v, 16).ok(),
                _ => {}
            }
        }
        Some(Header { version: version?, enc: enc?, crc: crc?, geo, scene })
    }

    fn parse_line(line: &str) -> Option<Header> {
        let rest = line.trim().strip_prefix("knot-document")?;
        Header::from_pairs(rest.split_whitespace().filter_map(|kv| kv.split_once('=')))
    }
}

struct Encoded {
    canonical: Vec<u8>,
    b64: String,
    header: Header,
}

fn encode(doc: &Document, scene: Option<&Scene>, deflate: bool, max: usize) -> Result<Encoded, EmbedError> {
    let canonical = write(doc, Layout::Canonical).map_err(|e| EmbedError::Document(e.to_string()))?;
    let body = if deflate { miniz_oxide::deflate::compress_to_vec(&canonical, 6) } else { canonical.clone() };
    let b64 = STANDARD.encode(&body);
    if b64.len() > max {
        return Err(EmbedError::TooLarge { size: b64.len(), max });
    }
    let version = crate::version::written_version(doc);
    let header = Header {
        version: version.to_string(),
        enc: if deflate { Enc::DeflateBase64 } else { Enc::Base64 },
        crc: crc32fast::hash(&canonical),
        geo: None,
        scene: scene.map(knotwork_geom::scene_fingerprint),
    };
    Ok(Encoded { canonical, b64, header })
}

fn wrap76(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + s.len() / 76 + 1);
    for (i, chunk) in s.as_bytes().chunks(76).enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(core::str::from_utf8(chunk).unwrap_or_default());
    }
    out
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    out
}

fn xml_unescape(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let end = rest[i..].find(';')? + i;
        let ent = &rest[i + 1..end];
        let c = match ent {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let n = if let Some(h) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")) {
                    u32::from_str_radix(h, 16).ok()?
                } else {
                    ent.strip_prefix('#')?.parse().ok()?
                };
                char::from_u32(n)?
            }
        };
        out.push(c);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// Builds both SVG carriers for `doc`. `svg` is the host SVG (for the geometry
/// checksum); `scene` adds the renderer-drift fingerprint.
pub fn svg_payload(
    doc: &Document,
    scene: Option<&Scene>,
    svg: &str,
    o: &EmbedOptions,
) -> Result<EmbedPayload, EmbedError> {
    if !o.embed_source {
        return Ok(EmbedPayload::default());
    }
    let mut e = encode(doc, scene, o.deflate, o.max_payload)?;
    e.header.geo = Some(geometry_crc32(svg));
    let wrapped = wrap76(&e.b64);
    let comment_block = format!("<!-- {}\n{}\n-->", e.header.line(), wrapped);
    let metadata_xml = if o.readable_metadata {
        let json = core::str::from_utf8(&e.canonical).map_err(|_| EmbedError::Document("not UTF-8".into()))?;
        let h = Header { enc: Enc::Json, ..e.header.clone() };
        format!("<metadata><knot:document {}>{}</knot:document></metadata>", h.attrs(), xml_escape(json))
    } else {
        format!("<metadata><knot:document {}>\n{}\n</knot:document></metadata>", e.header.attrs(), wrapped)
    };
    Ok(EmbedPayload { metadata_xml, comment_block })
}

/// Byte range of a tag starting at `start` (`<`), honouring quoted attribute values.
/// Returns the index just past `>`.
fn tag_end(b: &[u8], start: usize) -> Option<usize> {
    let mut i = start + 1;
    let mut quote = 0u8;
    while i < b.len() {
        let c = b[i];
        if quote != 0 {
            if c == quote {
                quote = 0;
            }
        } else if c == b'"' || c == b'\'' {
            quote = c;
        } else if c == b'>' {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

fn find_from(hay: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from > hay.len() {
        return None;
    }
    hay[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// Kinds of markup token the scanner distinguishes.
enum Token<'a> {
    /// A start or empty-element tag: name, attribute text, self-closing.
    Start { name: &'a str, attrs: &'a str, empty: bool },
    /// An end tag.
    End { name: &'a str },
    /// A comment's inner text.
    Comment(&'a str),
    /// Anything else (PI, doctype, CDATA).
    Other,
}

/// A minimal, allocation-free XML token scanner (enough for SVG written by
/// renderers and editors; text content is skipped).
struct Scanner<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(s: &'a str) -> Self {
        Scanner { s, i: 0 }
    }
}

impl<'a> Iterator for Scanner<'a> {
    type Item = (usize, usize, Token<'a>);
    fn next(&mut self) -> Option<Self::Item> {
        let b = self.s.as_bytes();
        let start = find_from(b, self.i, b"<")?;
        let rest = &b[start..];
        let (end, tok) = if rest.starts_with(b"<!--") {
            let e = find_from(b, start + 4, b"-->")?;
            (e + 3, Token::Comment(&self.s[start + 4..e]))
        } else if rest.starts_with(b"<![CDATA[") {
            (find_from(b, start, b"]]>")? + 3, Token::Other)
        } else if rest.starts_with(b"<?") {
            (find_from(b, start, b"?>")? + 2, Token::Other)
        } else if rest.starts_with(b"<!") {
            // DOCTYPE, possibly with an internal subset.
            let mut depth = 0i32;
            let mut j = start + 2;
            loop {
                match b.get(j)? {
                    b'[' => depth += 1,
                    b']' => depth -= 1,
                    b'>' if depth <= 0 => break,
                    _ => {}
                }
                j += 1;
            }
            (j + 1, Token::Other)
        } else if rest.starts_with(b"</") {
            let e = tag_end(b, start)?;
            (e, Token::End { name: self.s[start + 2..e - 1].trim() })
        } else {
            let e = tag_end(b, start)?;
            let inner = &self.s[start + 1..e - 1];
            let empty = inner.ends_with('/');
            let inner = inner.strip_suffix('/').unwrap_or(inner);
            let name_end = inner.find(|c: char| c.is_ascii_whitespace()).unwrap_or(inner.len());
            (e, Token::Start { name: &inner[..name_end], attrs: &inner[name_end..], empty })
        };
        self.i = end;
        Some((start, end, tok))
    }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Attributes of a tag's attribute text as raw `(name, value)` slices.
fn attributes(attrs: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let b = attrs.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let ns = i;
        while i < b.len() && b[i] != b'=' && !b[i].is_ascii_whitespace() {
            i += 1;
        }
        let name = &attrs[ns..i];
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() || b[i] != b'=' {
            if name.is_empty() {
                break;
            }
            continue;
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let Some(&q) = b.get(i) else { break };
        if q != b'"' && q != b'\'' {
            break;
        }
        let vs = i + 1;
        let Some(ve) = b[vs..].iter().position(|c| *c == q).map(|p| p + vs) else { break };
        out.push((name, &attrs[vs..ve]));
        i = ve + 1;
    }
    out
}

/// CRC-32 over the concatenated `d` attribute values of every `<path>` element in
/// document order, bytes as written, ignoring everything inside `<metadata>` and
/// inside comments.
pub fn geometry_crc32(svg: &str) -> u32 {
    let mut h = crc32fast::Hasher::new();
    let mut in_metadata = 0usize;
    for (_, _, tok) in Scanner::new(svg) {
        match tok {
            Token::Start { name, attrs, empty } => {
                if local(name) == "metadata" {
                    if !empty {
                        in_metadata += 1;
                    }
                } else if in_metadata == 0
                    && local(name) == "path"
                    && let Some((_, d)) = attributes(attrs).into_iter().find(|(n, _)| *n == "d")
                {
                    h.update(d.as_bytes());
                }
            }
            Token::End { name } if local(name) == "metadata" => in_metadata = in_metadata.saturating_sub(1),
            _ => {}
        }
    }
    h.finalize()
}

/// Byte offset just past the root `<svg …>` start tag, if the root is a non-empty
/// element.
fn root_insertion(svg: &str) -> Option<usize> {
    for (_, end, tok) in Scanner::new(svg) {
        match tok {
            Token::Start { name, empty, .. } => return (local(name) == "svg" && !empty).then_some(end),
            Token::End { .. } => return None,
            _ => {}
        }
    }
    None
}

/// Removes existing Knotwork carriers (comment and `<metadata>` element) from an SVG.
pub fn strip_svg(svg: &str) -> String {
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut meta_start: Option<usize> = None;
    let mut meta_is_ours = false;
    for (start, end, tok) in Scanner::new(svg) {
        match tok {
            Token::Comment(c) if c.trim_start().starts_with("knot-document") => cuts.push((start, end)),
            Token::Start { name, empty: false, .. } if local(name) == "metadata" && meta_start.is_none() => {
                meta_start = Some(start);
                meta_is_ours = false;
            }
            Token::Start { name, .. } if local(name) == "document" && meta_start.is_some() => {
                meta_is_ours = name == "knot:document";
            }
            Token::End { name } if local(name) == "metadata" => {
                if let (Some(s), true) = (meta_start, meta_is_ours) {
                    cuts.push((s, end));
                }
                meta_start = None;
            }
            _ => {}
        }
    }
    let mut out = String::with_capacity(svg.len());
    let mut last = 0;
    for (s, e) in cuts {
        out.push_str(&svg[last..s]);
        last = if svg[e..].starts_with('\n') { e + 1 } else { e };
    }
    out.push_str(&svg[last..]);
    out
}

/// Inserts the carriers immediately after the root start tag (after its newline,
/// which `knotwork-render` guarantees), replacing any previous Knotwork carriers. Returns
/// the SVG unchanged when the payload is empty or no root element is found.
pub fn inject_svg(svg: &str, p: &EmbedPayload) -> String {
    if p.is_empty() {
        return svg.to_owned();
    }
    let svg = strip_svg(svg);
    let Some(mut at) = root_insertion(&svg) else { return svg };
    let mut block = String::new();
    if svg[at..].starts_with('\n') {
        at += 1;
    } else {
        block.push('\n');
    }
    for part in [&p.comment_block, &p.metadata_xml] {
        if !part.is_empty() {
            block.push_str(part);
            block.push('\n');
        }
    }
    let mut out = String::with_capacity(svg.len() + block.len());
    out.push_str(&svg[..at]);
    out.push_str(&block);
    out.push_str(&svg[at..]);
    out
}

/// A carrier found in a file, decoded as far as possible.
struct Carrier {
    header: Header,
    bytes: Option<Vec<u8>>,
}

impl Carrier {
    fn decode(header: Header, body: &str) -> Carrier {
        let bytes = match header.enc {
            Enc::Json => xml_unescape(body.trim()).map(String::into_bytes),
            Enc::Base64 | Enc::DeflateBase64 => {
                let clean: String = body.chars().filter(|c| !c.is_ascii_whitespace()).collect();
                STANDARD.decode(clean.as_bytes()).ok().and_then(|raw| {
                    if header.enc == Enc::DeflateBase64 {
                        miniz_oxide::inflate::decompress_to_vec_with_limit(&raw, MAX_INFLATED).ok()
                    } else {
                        Some(raw)
                    }
                })
            }
        };
        Carrier { header, bytes }
    }

    fn verified(&self) -> bool {
        self.bytes.as_ref().is_some_and(|b| crc32fast::hash(b) == self.header.crc)
    }
}

fn svg_carriers(svg: &str) -> (Option<Carrier>, Option<Carrier>) {
    let mut meta = None;
    let mut comment = None;
    let mut open: Option<(Header, usize)> = None;
    for (start, end, tok) in Scanner::new(svg) {
        match tok {
            Token::Comment(c) if comment.is_none() && c.trim_start().starts_with("knot-document") => {
                let c = c.trim_start();
                let (line, body) = c.split_once('\n').unwrap_or((c, ""));
                if let Some(h) = Header::parse_line(line) {
                    comment = Some(Carrier::decode(h, body));
                }
            }
            Token::Start { name: "knot:document", attrs, empty: false } if meta.is_none() => {
                let attrs = attributes(attrs);
                if let Some(h) = Header::from_pairs(attrs.into_iter()) {
                    open = Some((h, end));
                }
            }
            Token::End { name: "knot:document" } => {
                if let Some((h, body_start)) = open.take() {
                    meta = Some(Carrier::decode(h, &svg[body_start..start]));
                }
            }
            _ => {}
        }
    }
    (meta, comment)
}

fn finish(
    carrier: &Carrier,
    from: EmbedSourceKind,
    geometry: Match,
    mut notices: Vec<Notice>,
) -> Result<Extracted, EmbedError> {
    let bytes = carrier.bytes.as_ref().ok_or_else(|| EmbedError::Corrupt("undecodable payload".into()))?;
    let parsed = parse(bytes).map_err(|e| EmbedError::Document(e.to_string()))?;
    notices.extend(parsed.notices);
    Ok(Extracted {
        document: parsed.document,
        checks: Checks { doc_ok: carrier.verified(), geometry, scene_fingerprint: carrier.header.scene },
        from,
        notices,
    })
}

/// Extracts the embedded Document from an SVG, or `Ok(None)` when there is none.
pub fn extract_svg(svg: &[u8]) -> Result<Option<Extracted>, EmbedError> {
    let svg = core::str::from_utf8(svg).map_err(|_| EmbedError::NotUtf8)?;
    let (meta, comment) = svg_carriers(svg);
    let geometry = |c: &Carrier| match c.header.geo {
        Some(g) if g == geometry_crc32(svg) => Match::Same,
        Some(_) => Match::Changed,
        None => Match::Unknown,
    };
    let mut notices = Vec::new();
    let pick = match (&meta, &comment) {
        (Some(m), c) if m.verified() => {
            if let Some(c) = c.as_ref().filter(|c| c.verified())
                && c.bytes != m.bytes
            {
                notices.push(Notice::EmbedConflict);
            }
            Some((m, EmbedSourceKind::Metadata))
        }
        (_, Some(c)) if c.verified() => Some((c, EmbedSourceKind::Comment)),
        (Some(m), _) if m.bytes.is_some() => Some((m, EmbedSourceKind::Metadata)),
        (_, Some(c)) if c.bytes.is_some() => Some((c, EmbedSourceKind::Comment)),
        (None, None) => return Ok(None),
        _ => return Err(EmbedError::Corrupt("no carrier decodes".into())),
    };
    let (c, from) = pick.expect("handled above");
    finish(c, from, geometry(c), notices).map(Some)
}

// ───────────────────────────── PNG ─────────────────────────────

/// The complete `tEXt` chunk (length, type, data, CRC) carrying `doc`; empty when
/// `embed_source` is false.
pub fn png_chunk(doc: &Document, scene: Option<&Scene>, o: &EmbedOptions) -> Result<Vec<u8>, EmbedError> {
    if !o.embed_source {
        return Ok(Vec::new());
    }
    let e = encode(doc, scene, o.deflate, o.max_payload)?;
    let mut data = Vec::with_capacity(PNG_KEYWORD.len() + 1 + e.b64.len() + 120);
    data.extend_from_slice(PNG_KEYWORD.as_bytes());
    data.push(0);
    data.extend_from_slice(e.header.line().as_bytes());
    data.push(b'\n');
    data.extend_from_slice(e.b64.as_bytes());
    Ok(make_chunk(b"tEXt", &data))
}

fn make_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut c = Vec::with_capacity(data.len() + 12);
    c.extend_from_slice(&(data.len() as u32).to_be_bytes());
    c.extend_from_slice(kind);
    c.extend_from_slice(data);
    let mut h = crc32fast::Hasher::new();
    h.update(kind);
    h.update(data);
    c.extend_from_slice(&h.finalize().to_be_bytes());
    c
}

struct Chunk<'a> {
    start: usize,
    end: usize,
    kind: [u8; 4],
    data: &'a [u8],
}

fn chunks(png: &[u8]) -> Result<Vec<Chunk<'_>>, EmbedError> {
    if !png.starts_with(PNG_SIGNATURE) {
        return Err(EmbedError::BadPng("missing signature".into()));
    }
    let mut out = Vec::new();
    let mut i = 8;
    while i < png.len() {
        let head = png.get(i..i + 8).ok_or_else(|| EmbedError::BadPng("truncated chunk header".into()))?;
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let kind = [head[4], head[5], head[6], head[7]];
        let end = i.checked_add(12 + len).filter(|e| *e <= png.len());
        let end = end.ok_or_else(|| EmbedError::BadPng("truncated chunk".into()))?;
        out.push(Chunk { start: i, end, kind, data: &png[i + 8..i + 8 + len] });
        i = end;
        if &kind == b"IEND" {
            break;
        }
    }
    if out.last().map(|c| &c.kind) != Some(b"IEND") {
        return Err(EmbedError::BadPng("missing IEND".into()));
    }
    Ok(out)
}

fn is_ours(c: &Chunk<'_>) -> bool {
    (&c.kind == b"tEXt" || &c.kind == b"iTXt")
        && c.data.starts_with(PNG_KEYWORD.as_bytes())
        && c.data.get(PNG_KEYWORD.len()) == Some(&0)
}

/// Splices `chunk` before `IEND`, replacing previous Knotwork chunks.
pub fn inject_png(png: &[u8], chunk: &[u8]) -> Result<Vec<u8>, EmbedError> {
    let cs = chunks(png)?;
    let mut out = Vec::with_capacity(png.len() + chunk.len());
    out.extend_from_slice(&png[..8]);
    for c in &cs {
        if is_ours(c) {
            continue;
        }
        if &c.kind == b"IEND" {
            out.extend_from_slice(chunk);
        }
        out.extend_from_slice(&png[c.start..c.end]);
    }
    Ok(out)
}

/// The text of a Knotwork `tEXt`/`iTXt` chunk.
fn chunk_text(c: &Chunk<'_>) -> Option<String> {
    let rest = &c.data[PNG_KEYWORD.len() + 1..];
    if &c.kind == b"tEXt" {
        // Latin-1; our payload is ASCII.
        return Some(rest.iter().map(|b| *b as char).collect());
    }
    // iTXt: compression flag, method, language\0, translated keyword\0, text.
    let (&flag, rest) = rest.split_first()?;
    let (_, rest) = rest.split_first()?;
    let lang_end = rest.iter().position(|b| *b == 0)?;
    let rest = &rest[lang_end + 1..];
    let tk_end = rest.iter().position(|b| *b == 0)?;
    let text = &rest[tk_end + 1..];
    let text = if flag == 1 {
        miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(text, MAX_INFLATED).ok()?
    } else {
        text.to_vec()
    };
    String::from_utf8(text).ok()
}

/// Extracts the embedded Document from a PNG, or `Ok(None)` when there is none.
pub fn extract_png(png: &[u8]) -> Result<Option<Extracted>, EmbedError> {
    let cs = chunks(png)?;
    let Some(c) = cs.iter().find(|c| is_ours(c)) else { return Ok(None) };
    let text = chunk_text(c).ok_or_else(|| EmbedError::Corrupt("unreadable text chunk".into()))?;
    let (line, body) = text.split_once('\n').unwrap_or((&text, ""));
    let header = Header::parse_line(line).ok_or_else(|| EmbedError::Corrupt("bad header line".into()))?;
    let carrier = Carrier::decode(header, body);
    finish(&carrier, EmbedSourceKind::PngText, Match::Unknown, Vec::new()).map(Some)
}
