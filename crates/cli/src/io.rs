//! Inputs (`path | - | compact:<CODE> | URL`) and outputs (`path | -`).

use std::fs;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use knotwork_core::Design;
use knotwork_format::embed::{Extracted, extract_png, extract_svg};
use knotwork_format::{Document, Error as FormatError, Notice, compact};
use knotwork_geom::Style;
use serde_json::json;

use crate::ctx::Ctx;
use crate::error::{CliError, CliResult};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Where an input comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// `-`.
    Stdin,
    /// A file.
    Path(PathBuf),
    /// `compact:<CODE>`.
    Compact(String),
    /// An `http(s)://` share link (parsed locally; never fetched).
    Url(String),
}

impl Input {
    /// Classifies a command-line input.
    pub fn parse(s: &str) -> Input {
        if s == "-" {
            Input::Stdin
        } else if let Some(code) = s.strip_prefix("compact:") {
            Input::Compact(code.to_string())
        } else if s.starts_with("https://") || s.starts_with("http://") {
            Input::Url(s.to_string())
        } else {
            Input::Path(PathBuf::from(s))
        }
    }

    /// Display label.
    pub fn label(&self) -> String {
        match self {
            Input::Stdin => "<stdin>".into(),
            Input::Path(p) => p.display().to_string(),
            Input::Compact(c) => format!("compact:{c}"),
            Input::Url(u) => u.clone(),
        }
    }
}

/// What the Document was loaded from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// `.knot` JSON.
    Knot,
    /// Embedded in an SVG.
    Svg,
    /// Embedded in a PNG.
    Png,
    /// A Compact code or share link.
    Compact,
    /// A celtic-knot-maker link.
    CkmUrl,
}

impl Origin {
    /// Name used in reports.
    pub const fn name(self) -> &'static str {
        match self {
            Origin::Knot => "knot",
            Origin::Svg => "svg",
            Origin::Png => "png",
            Origin::Compact => "compact",
            Origin::CkmUrl => "ckm-url",
        }
    }
}

/// A loaded Document.
#[derive(Clone, Debug)]
pub struct Loaded {
    /// The Document (migrated to the current format).
    pub doc: Document,
    /// Where it came from.
    pub origin: Origin,
}

/// Reads all bytes of an input file or stdin.
pub fn read_bytes(input: &Input) -> CliResult<Vec<u8>> {
    match input {
        Input::Stdin => {
            let mut buf = Vec::new();
            std::io::stdin()
                .lock()
                .read_to_end(&mut buf)
                .map_err(|e| CliError::io("read_failed", format!("cannot read stdin: {e}")))?;
            Ok(buf)
        }
        Input::Path(p) => fs::read(p).map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::NotFound { "input_not_found" } else { "read_failed" };
            CliError::io(code, format!("cannot read {}: {e}", p.display()))
                .with_details(json!({ "path": p.display().to_string() }))
        }),
        Input::Compact(c) | Input::Url(c) => Ok(c.clone().into_bytes()),
    }
}

/// Loads a Document from any supported input.
pub fn load(ctx: &Ctx, spec: &str) -> CliResult<Loaded> {
    let input = Input::parse(spec);
    ctx.debug(format!("input {}", input.label()));
    let loaded = match &input {
        Input::Compact(code) => from_compact_text(code)?,
        Input::Url(url) => from_text(url)?,
        _ => {
            let bytes = read_bytes(&input)?;
            from_bytes(ctx, &bytes, &input.label())?
        }
    };
    ctx.info(format!("loaded {} ({})", input.label(), loaded.origin.name()));
    Ok(loaded)
}

/// Detects and loads `.knot`, SVG, PNG or a bare Compact code / link.
pub fn from_bytes(ctx: &Ctx, bytes: &[u8], label: &str) -> CliResult<Loaded> {
    if bytes.starts_with(PNG_SIGNATURE) {
        let ex = extract_png(bytes).map_err(|e| CliError::io("embed_corrupt", format!("{label}: {e}")))?;
        return extracted(ctx, ex, label, Origin::Png);
    }
    let body = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let start = body.iter().position(|b| !b.is_ascii_whitespace()).map_or(&[][..], |i| &body[i..]);
    match start.first() {
        Some(b'{') => {
            let parsed = knotwork_format::parse(bytes).map_err(|e| document_error(label, &e))?;
            notices(ctx, &parsed.notices);
            Ok(Loaded { doc: parsed.document, origin: Origin::Knot })
        }
        Some(b'<') => {
            if looks_like_knotter(start) {
                return Err(CliError::io(
                    "unrecognised_input",
                    format!("{label}: a Knotter file, not a Knotwork Document; use `knotwork import --from knotter`"),
                ));
            }
            let ex = extract_svg(bytes).map_err(|e| CliError::io("embed_corrupt", format!("{label}: {e}")))?;
            extracted(ctx, ex, label, Origin::Svg)
        }
        Some(_) => {
            let text = std::str::from_utf8(start)
                .map_err(|_| CliError::io("unrecognised_input", format!("{label}: not a Knotwork Document")))?;
            from_text(text.trim()).map_err(|e| {
                if e.code == "unrecognised_input" {
                    CliError::io(
                        "unrecognised_input",
                        format!("{label}: not a .knot Document, an SVG/PNG, a Compact code or a share link"),
                    )
                } else {
                    e
                }
            })
        }
        None => Err(CliError::io("empty_input", format!("{label} is empty"))),
    }
}

/// True for XML whose root element is `<knot …>` (Knotter's `.knot`, which shares
/// our extension).
fn looks_like_knotter(xml: &[u8]) -> bool {
    let head = &xml[..xml.len().min(4096)];
    let head = String::from_utf8_lossy(head);
    let mut rest = head.as_ref();
    // Skip the XML declaration, comments and a DOCTYPE.
    loop {
        rest = rest.trim_start();
        let end = if rest.starts_with("<?") {
            rest.find("?>").map(|i| i + 2)
        } else if rest.starts_with("<!--") {
            rest.find("-->").map(|i| i + 3)
        } else if rest.starts_with("<!") {
            rest.find('>').map(|i| i + 1)
        } else {
            break;
        };
        let Some(end) = end else { return false };
        rest = &rest[end..];
    }
    rest.strip_prefix("<knot").is_some_and(|r| r.starts_with([' ', '>', '/', '\n', '\r', '\t']))
}

fn extracted(ctx: &Ctx, ex: Option<Extracted>, label: &str, origin: Origin) -> CliResult<Loaded> {
    let Some(ex) = ex else {
        return Err(CliError::io("no_embedded_document", format!("{label} has no embedded Knotwork Document")));
    };
    if !ex.checks.doc_ok {
        ctx.warn(format!("{label}: the embedded Document's checksum does not verify"));
    }
    if ex.checks.geometry == knotwork_format::embed::Match::Changed {
        ctx.warn(format!("{label}: the drawing was edited after export; using the embedded Document"));
    }
    notices(ctx, &ex.notices);
    Ok(Loaded { doc: ex.document, origin })
}

/// A Compact code, a share link (`…#k=CODE`) or a celtic-knot-maker link.
pub fn from_text(text: &str) -> CliResult<Loaded> {
    if let Some(code) = compact::from_url(text) {
        return from_compact_text(code);
    }
    if text.starts_with(['K', 'k']) && !text.contains(['/', '?', '=']) {
        return from_compact_text(text);
    }
    if text.contains("cols=") && text.contains("k=") {
        let imp = knotwork_format::import::celtic_knot_maker_url(text)
            .map_err(|e| CliError::io("bad_url", format!("celtic-knot-maker link: {e}")))?;
        return Ok(Loaded { doc: imp.document, origin: Origin::CkmUrl });
    }
    Err(CliError::io("unrecognised_input", format!("{text:?} is not a Compact code or share link")))
}

/// Decodes a Compact code into a Document with the default Style.
pub fn from_compact_text(code: &str) -> CliResult<Loaded> {
    let design = design_from_compact(code)?;
    Ok(Loaded { doc: Document::new(design, Style::default()), origin: Origin::Compact })
}

/// Decodes a Compact code into a Design.
pub fn design_from_compact(code: &str) -> CliResult<Design> {
    let m = compact::decode(code.trim())
        .map_err(|e| CliError::io("bad_compact_code", format!("compact code {:?}: {e}", code.trim())))?;
    Design::from_compact(&m).map_err(|e| CliError::io("bad_compact_code", format!("compact code: {e}")))
}

fn notices(ctx: &Ctx, ns: &[Notice]) {
    for n in ns {
        ctx.warn(n.to_string());
    }
}

/// Maps a knotwork-format parse error to exit 3.
pub fn document_error(label: &str, e: &FormatError) -> CliError {
    let code = match e {
        FormatError::UnsupportedMajor { .. } | FormatError::BadVersion(_) => "unsupported_format_version",
        FormatError::NotKnotDocument => "not_a_document",
        FormatError::Json(_) => "invalid_json",
        FormatError::Limit { .. } => "input_too_large",
        _ => "invalid_document",
    };
    CliError::io(code, format!("{label}: {e}"))
}

/// The buildable Design of a Document (exit 3 when it uses unknown kinds).
pub fn design(doc: &Document) -> CliResult<&Design> {
    doc.design().map_err(|e| CliError::io("unbuildable_design", e.to_string()))
}

/// Where an output goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Output {
    /// `-` (or no `-o`).
    Stdout,
    /// A file, written atomically.
    Path(PathBuf),
}

impl Output {
    /// From `-o`; `None` and `-` are stdout.
    pub fn parse(s: Option<&str>) -> Output {
        match s {
            None | Some("-") => Output::Stdout,
            Some(p) => Output::Path(PathBuf::from(p)),
        }
    }

    /// The file extension, lowercased.
    pub fn ext(&self) -> Option<String> {
        match self {
            Output::Stdout => None,
            Output::Path(p) => p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase),
        }
    }

    /// Display label.
    pub fn label(&self) -> String {
        match self {
            Output::Stdout => "-".into(),
            Output::Path(p) => p.display().to_string(),
        }
    }

    /// Refuses combinations that would garble stdout: binary to a terminal
    /// (without `--force-tty`) and any file to stdout together with `--json`.
    pub fn check(&self, ctx: &Ctx, binary: bool, force_tty: bool) -> CliResult<()> {
        if *self != Output::Stdout {
            return Ok(());
        }
        if ctx.json {
            return Err(CliError::usage(
                "stdout_conflict",
                "--json prints the report on stdout; write the output to a file with -o <path>",
            ));
        }
        if binary && !force_tty && std::io::stdout().is_terminal() {
            return Err(CliError::usage(
                "binary_to_tty",
                "refusing to write binary output to a terminal; use -o <file>, a pipe, or --force-tty",
            ));
        }
        Ok(())
    }

    /// Writes the bytes (atomically for files: temp file + rename).
    pub fn write(&self, bytes: &[u8]) -> CliResult<()> {
        match self {
            Output::Stdout => {
                let mut out = std::io::stdout().lock();
                out.write_all(bytes)
                    .and_then(|_| out.flush())
                    .map_err(|e| CliError::io("write_failed", format!("cannot write stdout: {e}")))
            }
            Output::Path(p) => write_atomic(p, bytes)
                .map_err(|e| CliError::io("write_failed", format!("cannot write {}: {e}", p.display()))),
        }
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let name = path.file_name().map_or_else(|| "out".into(), |n| n.to_string_lossy().into_owned());
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let res = (|| {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}
