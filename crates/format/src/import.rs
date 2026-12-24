//! One-way importers from other tools' formats. Each returns a Document
//! plus an [`ImportReport`] that says honestly what was lost or assumed. The
//! Document's `meta.notes` records the source; clear it to opt out.
//!
//! | importer | input | Source |
//! |---|---|---|
//! | [`celtic_knot_maker_url`] | celtic-knot-maker link | Grid |
//! | [`ascii`] | rspencer-style ASCII map | Grid |
//! | [`tikz_celtic`] | TikZ `celtic` `\CelticDrawPath{…}` or a bare key list | Grid |
//! | [`font_tiles`] | KNOTS Zoo ligatures / PUA, or ClanBadge keys ([`Keymap`]) | Grid |
//! | [`knotter`] | Knotter `.knot` XML (format versions 2–4) | Free graph |
//!
//! [`outline_from_svg`] and [`outline_from_json`] read closed outlines (mm) for
//! `knotwork_core::shape_fill`.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::Style;

use crate::Document;

mod font;
mod knotter;
mod outline;
mod tikz;
mod xml;

pub use knotter::MM_PER_PX as KNOTTER_MM_PER_PX;
pub use outline::{SvgOutline, outline_from_json, outline_from_svg, svg_outline};

/// The character-to-cell mapping of a font-tile text ([`font_tiles`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keymap {
    /// KNOTS Zoo (Ben Griffin): HIBOX 4-letter ligatures (`XOXO`, …), sides clockwise
    /// from the top, or the generator's Private Use encoding (U+E100–U+E370).
    KnotsZoo,
    /// ClanBadge Celtic Knot Font: the 3×3 key block `q w e / a s d / z x c`; a
    /// space is an empty cell.
    ClanBadge,
}

/// Something an import or export could not carry over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loss {
    /// Appearance not representable (defaults used).
    Style(String),
    /// A feature with no equivalent.
    Unsupported(String),
    /// Approximated.
    Approximate(String),
    /// Present in the input but ignored.
    Ignored(String),
}

impl fmt::Display for Loss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Loss::Style(s) => write!(f, "style not imported: {s}"),
            Loss::Unsupported(s) => write!(f, "unsupported: {s}"),
            Loss::Approximate(s) => write!(f, "approximated: {s}"),
            Loss::Ignored(s) => write!(f, "ignored: {s}"),
        }
    }
}

/// What an importer lost and assumed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportReport {
    /// Importer id (`celtic-knot-maker`, `ascii`, …).
    pub source: &'static str,
    /// Losses.
    pub losses: Vec<Loss>,
    /// Assumptions the importer made.
    pub assumptions: Vec<String>,
}

/// An imported Document and its report.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    /// The Document.
    pub document: Document,
    /// The report.
    pub report: ImportReport,
}

/// An importer error.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportError {
    /// A required parameter is missing.
    Missing(&'static str),
    /// A malformed character or token (1-based line and column; 0 when not applicable).
    Syntax {
        /// Line.
        line: usize,
        /// Column.
        col: usize,
        /// What is wrong.
        message: String,
    },
    /// The header disagrees with the body, or a size is out of range.
    Dimensions(String),
    /// The Break letters have the wrong length.
    Length {
        /// Expected letters.
        expected: usize,
        /// Found letters.
        found: usize,
    },
    /// The resulting Design is invalid (or the input is not of the expected kind).
    Invalid(String),
    /// A TikZ `celtic` size that is not even (the library requires even sizes).
    OddSize {
        /// Width in crossings.
        width: i64,
        /// Height in crossings.
        height: i64,
    },
    /// Valid input this build cannot read (e.g. font glyphs without a known table).
    Unsupported(String),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Missing(p) => write!(f, "missing parameter {p:?}"),
            ImportError::Syntax { line, col, message } => write!(f, "{line}:{col}: {message}"),
            ImportError::Dimensions(m) => write!(f, "dimensions: {m}"),
            ImportError::Length { expected, found } => write!(f, "expected {expected} letters, found {found}"),
            ImportError::Invalid(m) => write!(f, "invalid input: {m}"),
            ImportError::OddSize { width, height } => {
                write!(f, "size {{{width},{height}}} must be even in both directions")
            }
            ImportError::Unsupported(m) => write!(f, "unsupported: {m}"),
        }
    }
}

impl core::error::Error for ImportError {}

impl From<ImportError> for crate::Error {
    fn from(e: ImportError) -> crate::Error {
        crate::Error::Import(e)
    }
}

fn grid_size(cols: u32, rows: u32) -> Result<(), ImportError> {
    if cols == 0 || rows == 0 || cols > crate::limits::MAX_GRID || rows > crate::limits::MAX_GRID {
        return Err(ImportError::Dimensions(format!("{cols}×{rows} outside 1..={}", crate::limits::MAX_GRID)));
    }
    Ok(())
}

/// The inner Pivots of a `cols × rows` Grid in row-major (Y outer) doubled coordinates.
fn inner_pivots(cols: u32, rows: u32) -> impl Iterator<Item = Pivot> {
    let (w, h) = (2 * cols as i32, 2 * rows as i32);
    (1..h).flat_map(move |y| (1..w).filter(move |x| (x + y) % 2 == 1).map(move |x| Pivot::new(x, y)))
}

/// Imports a celtic-knot-maker link: fragment (or query)
/// `cols=<n>&rows=<n>&k=<letters>`, letters `a..z_` = 0..26, each three trits
/// `v/9, (v/3)%3, v%3` over the inner crossings in row-major order (0 none,
/// 1 Horizontal, 2 Vertical). Over/under follows our default chirality.
pub fn celtic_knot_maker_url(url: &str) -> Result<Imported, ImportError> {
    let params = match url.split_once('#') {
        Some((_, f)) => f,
        None => url.split_once('?').map_or(url, |(_, q)| q),
    };
    let (mut cols, mut rows, mut letters) = (None, None, None);
    let mut losses = Vec::new();
    for kv in params.split('&').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        let num = |name: &'static str| {
            v.parse::<u32>().map_err(|_| ImportError::Syntax { line: 0, col: 0, message: format!("{name}={v:?}") })
        };
        match k {
            "cols" => cols = Some(num("cols")?),
            "rows" => rows = Some(num("rows")?),
            "k" => letters = Some(v),
            _ => losses.push(Loss::Ignored(format!("parameter {k:?}"))),
        }
    }
    let cols = cols.ok_or(ImportError::Missing("cols"))?;
    let rows = rows.ok_or(ImportError::Missing("rows"))?;
    let letters = letters.ok_or(ImportError::Missing("k"))?;
    grid_size(cols, rows)?;
    let n = (2 * cols * rows - cols - rows) as usize;
    let expected = n.div_ceil(3);
    let found = letters.chars().count();
    if found != expected {
        return Err(ImportError::Length { expected, found });
    }
    let mut trits = Vec::with_capacity(expected * 3);
    for (i, c) in letters.chars().enumerate() {
        let v = match c {
            'a'..='z' => c as u32 - 'a' as u32,
            '_' => 26,
            _ => {
                return Err(ImportError::Syntax { line: 0, col: i + 1, message: format!("letter {c:?} not in a..z_") });
            }
        };
        trits.extend([v / 9, (v / 3) % 3, v % 3]);
    }
    let mut g = GridSource::new(cols, rows);
    for (p, t) in inner_pivots(cols, rows).zip(trits) {
        match t {
            1 => g.breaks.insert(p, Break::Horizontal),
            2 => g.breaks.insert(p, Break::Vertical),
            _ => None,
        };
    }
    g.validate().map_err(|e| ImportError::Invalid(e.to_string()))?;
    let mut assumptions =
        alloc::vec!["crossing enumeration is row-major (Y outer), as in the published source".to_owned()];
    if !(2..=16).contains(&cols) || !(2..=12).contains(&rows) {
        assumptions.push(format!("{cols}×{rows} is outside celtic-knot-maker's 2..16 × 2..12 range"));
    }
    losses.insert(0, Loss::Style("band style, width and colour scheme are not imported; Style defaults used".into()));
    let mut doc = Document::new(Design::grid(g), Style::default());
    doc.meta.notes = Some(format!("Imported from celtic-knot-maker: {url}"));
    Ok(Imported { document: doc, report: ImportReport { source: "celtic-knot-maker", losses, assumptions } })
}

/// Imports an rspencer-style ASCII map: line 1 `W H` (cells), then `2H+1` lines of
/// `2W+1` characters in doubled coordinates — `x`/`X`/`o` grid points, `-` a
/// Horizontal Break at a Pivot, `|` a Vertical Break, space or `.` nothing. Short
/// lines are right-padded; Breaks on the outer boundary are redundant (closed
/// border) and dropped with [`Loss::Ignored`].
pub fn ascii(src: &str) -> Result<Imported, ImportError> {
    let mut lines = src.lines();
    let header = lines.next().ok_or(ImportError::Missing("header line \"W H\""))?;
    let mut it = header.split_whitespace();
    let mut dim = |name: &str| {
        it.next().and_then(|s| s.parse::<u32>().ok()).ok_or_else(|| ImportError::Syntax {
            line: 1,
            col: 1,
            message: format!("expected \"W H\", missing {name}"),
        })
    };
    let (cols, rows) = (dim("W")?, dim("H")?);
    grid_size(cols, rows)?;
    let (w, h) = (2 * cols as usize, 2 * rows as usize);
    let body: Vec<&str> = lines.collect();
    let used = body.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |i| i + 1);
    if used > h + 1 {
        return Err(ImportError::Dimensions(format!("{used} map lines for H = {rows} (want {})", h + 1)));
    }
    let mut g = GridSource::new(cols, rows);
    let mut losses = Vec::new();
    for (y, line) in body.iter().take(h + 1).enumerate() {
        let chars: Vec<char> = line.trim_end().chars().collect();
        if chars.len() > w + 1 {
            return Err(ImportError::Dimensions(format!(
                "line {} has {} characters (want {})",
                y + 2,
                chars.len(),
                w + 1
            )));
        }
        for (x, c) in chars.into_iter().enumerate() {
            let pivot = (x + y) % 2 == 1;
            let err = |m: &str| ImportError::Syntax { line: y + 2, col: x + 1, message: format!("{c:?} {m}") };
            let brk = match (c, pivot) {
                (' ' | '.', _) => None,
                ('x' | 'X' | 'o', false) => None,
                ('-', true) => Some(Break::Horizontal),
                ('|', true) => Some(Break::Vertical),
                ('x' | 'X' | 'o', true) => return Err(err("is a grid point at a Pivot position")),
                ('-' | '|', false) => return Err(err("is a Break at a grid-point position")),
                _ => return Err(err("is not allowed")),
            };
            let Some(brk) = brk else { continue };
            let (xi, yi) = (x as i32, y as i32);
            if x == 0 || y == 0 || x == w || y == h {
                losses.push(Loss::Ignored(format!("Break on the outer boundary at ({xi}, {yi})")));
                continue;
            }
            g.breaks.insert(Pivot::new(xi, yi), brk);
        }
    }
    g.validate().map_err(|e| ImportError::Invalid(e.to_string()))?;
    let mut doc = Document::new(Design::grid(g), Style::default());
    doc.meta.notes = Some("Imported from an ASCII map".into());
    Ok(Imported { document: doc, report: ImportReport { source: "ascii", losses, assumptions: Vec::new() } })
}

/// Imports a TikZ `celtic` specification (Andrew Stacey's CTAN library): a
/// `\CelticDrawPath{…}` command — the first in the text; a surrounding
/// `tikzpicture` or document and TeX comments are fine — or a bare key list.
///
/// `size={W,H}` (or `width`/`height`, even, in crossings) gives a
/// `W/2 × H/2` Grid; `crossings` and `symmetric crossings` (`x,y,|` or `x,y,-`, with
/// ranges `a:b` stepping by 2) become Breaks at Pivot `(x, H − y)` (TikZ y grows
/// upwards); `ignore crossings` that cover every side of a cell become Masks
/// (reported when not exact); `flip` turns Global flip *off*, because the library's
/// default over/under is the mirror of Knotwork's. `style` is a [`Loss::Style`];
/// `max steps`, `at`, `inner clip`, `outer clip` and unknown keys are
/// [`Loss::Ignored`]. An odd size is [`ImportError::OddSize`].
pub fn tikz_celtic(src: &str) -> Result<Imported, ImportError> {
    tikz::import(src)
}

/// Imports font-tile text as a Grid, one character or ligature per cell, rows top
/// to bottom ([`Keymap`]).
///
/// *KNOTS Zoo*: sides `X` → no Break, `O` → Break along the side, `I` → Break across
/// it, `H`/`B` → as `O` with [`Loss::Unsupported`] (zoomorph → Termination); when two
/// neighbours disagree (a head must face a beak) the west/north cell wins
/// ([`Loss::Approximate`]); `OOOO`
/// cells are masked; a grid side twisted in every cell is an open border side.
/// Private Use cells U+E100–U+E370 are decoded as the Knot generator encodes them;
/// other Private Use or box-drawing characters are [`ImportError::Unsupported`].
///
/// *ClanBadge*: each key carries Breaks along its 3×3 block position's outer sides
/// (`q` top+left, `w` top, `e` top+right, `a` left, `s` none, `d` right, `z`/`x`/`c`
/// the bottom row); a space is a masked cell; other glyphs are plain cells with
/// [`Loss::Unsupported`].
pub fn font_tiles(src: &str, keymap: Keymap) -> Result<Imported, ImportError> {
    font::import(src, keymap)
}

/// Imports a Knotter `.knot` file (XML, format versions 2–4, Knotter 0.8–0.9.6) as a
/// Free graph: nodes → vertices (positions scaled by [`KNOTTER_MM_PER_PX`]), edges
/// with their types `regular`/`inverted`/`wall`/`hole` → Cross/Flip/Wall-along/
/// Wall-across. The graph's stroke width, gap, slide and default cusp shape become
/// the Style; per-node cusp shapes become `overrides.vertices`; colours, borders,
/// handle lengths and per-edge styles are [`Loss::Style`].
pub fn knotter(bytes: &[u8]) -> Result<Imported, ImportError> {
    knotter::import(bytes)
}
