//! Batch helpers: size runs over
//! Source parameters and filename templates. Numbers only — fab does not
//! depend on `knotwork-format`; the CLI and the app rewrite the Document's Source
//! and Style from each [`SizeStep`] and expand a [`FilenameTemplate`] per
//! output.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::f64::consts::PI;
use core::fmt;

use knotwork_geom::kurbo::Size;

/// Which Style length a size run holds in millimetres (the CLI's `--keep gap|width|cells`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Keep {
    /// The Gap stays at its base mm; the cell and the ribbon Width scale.
    #[default]
    Gap,
    /// The Width stays at its base mm; the cell and the Gap scale.
    Width,
    /// Cell counts and ratios stay; everything scales with the cell.
    Cells,
}

impl Keep {
    /// The CLI spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Keep::Gap => "gap",
            Keep::Width => "width",
            Keep::Cells => "cells",
        }
    }
}

/// A requested physical size (the CLI's `--sizes` items, in mm).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum SizeTarget {
    /// The Design's longest side (for a surface: the surface diameter).
    Longest {
        /// mm.
        mm: f64,
    },
    /// Fit inside a box, preserving aspect.
    Fit {
        /// Box width, mm.
        w_mm: f64,
        /// Box height, mm.
        h_mm: f64,
    },
}

/// The base a size run scales from: the Document's own numbers.
///
/// `cols`/`rows` are the Design's extent in cells: Grid columns and rows
/// (rows may be half-integer), or a Free graph's bounding box divided by
/// its cell.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SizeBase {
    /// Cell pitch, mm.
    pub cell_mm: f64,
    /// Extent across, cells (around, for a surface).
    pub cols: f64,
    /// Extent down, cells.
    pub rows: f64,
    /// Ribbon Width, mm.
    pub width_mm: f64,
    /// Gap per side, mm.
    pub gap_mm: f64,
    /// Diameter of the surface the band wraps (cylinder/ring, at the section
    /// centroid radius `2·r_c`); `None` for flat Designs.
    pub surface_dia_mm: Option<f64>,
}

impl SizeBase {
    fn valid(&self) -> bool {
        let pos = |v: f64| v.is_finite() && v > 0.0;
        pos(self.cell_mm)
            && pos(self.cols)
            && pos(self.rows)
            && pos(self.width_mm)
            && self.gap_mm.is_finite()
            && self.gap_mm >= 0.0
            && self.surface_dia_mm.is_none_or(pos)
    }
}

/// One size of a run.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SizeStep {
    /// What was asked for.
    pub requested: SizeTarget,
    /// Cell pitch, mm.
    pub cell_mm: f64,
    /// Extent across in cells (recomputed for surfaces under `Keep::Gap|Width`).
    pub cols: f64,
    /// Extent down in cells.
    pub rows: f64,
    /// Ribbon Width, mm.
    pub width_mm: f64,
    /// Gap per side, mm.
    pub gap_mm: f64,
    /// The Design's resulting extent `(cols, rows) × cell`, mm (around ×
    /// height for a surface).
    pub resulting_mm: Size,
    /// `cell_mm / base.cell_mm`.
    pub scale: f64,
}

fn step(base: &SizeBase, requested: SizeTarget, cols: f64, cell_mm: f64, keep: Keep) -> SizeStep {
    let k = cell_mm / base.cell_mm;
    let (width_mm, gap_mm) = match keep {
        Keep::Gap => (base.width_mm * k, base.gap_mm),
        Keep::Width => (base.width_mm, base.gap_mm * k),
        Keep::Cells => (base.width_mm * k, base.gap_mm * k),
    };
    SizeStep {
        requested,
        cell_mm,
        cols,
        rows: base.rows,
        width_mm,
        gap_mm,
        resulting_mm: Size::new(cols * cell_mm, base.rows * cell_mm),
        scale: k,
    }
}

/// One step of a flat size run: the cell counts stay, the cell
/// becomes `target / longest side` (or the largest cell inside a `Fit` box),
/// and `keep` decides which of Width and Gap keeps its base mm. A base with a
/// surface delegates to [`ring_run_cells`] with the target's longest length
/// as the surface diameter. `None` when the base or the target is not
/// positive and finite.
pub fn size_run_cells(base: &SizeBase, target: SizeTarget, keep: Keep) -> Option<SizeStep> {
    if !base.valid() {
        return None;
    }
    let pos = |v: f64| v.is_finite() && v > 0.0;
    if base.surface_dia_mm.is_some() {
        let d = match target {
            SizeTarget::Longest { mm } => mm,
            SizeTarget::Fit { w_mm, .. } => w_mm,
        };
        return ring_run_cells(base, d, keep).map(|s| SizeStep { requested: target, ..s });
    }
    let cell = match target {
        SizeTarget::Longest { mm } if pos(mm) => mm / base.cols.max(base.rows),
        SizeTarget::Fit { w_mm, h_mm } if pos(w_mm) && pos(h_mm) => (w_mm / base.cols).min(h_mm / base.rows),
        _ => return None,
    };
    pos(cell).then(|| step(base, target, base.cols, cell, keep))
}

/// One step of a ring/cylinder run: the band
/// circumference `π · surface_dia_mm` is exact. `Keep::Gap|Width` hold the
/// base cell as nearly as possible, keep both the Width and the Gap in mm, and
/// recompute the repeat `cols = round(π·d / cell)` (≥ 1; the strand count is
/// re-derived upstream);
/// `Keep::Cells` keeps the base column count and scales the cell. The
/// surface diameter itself is never scaled.
pub fn ring_run_cells(base: &SizeBase, surface_dia_mm: f64, keep: Keep) -> Option<SizeStep> {
    if !base.valid() || !(surface_dia_mm.is_finite() && surface_dia_mm > 0.0) {
        return None;
    }
    let circ = PI * surface_dia_mm;
    let cols = match keep {
        Keep::Gap | Keep::Width => libm::round(circ / base.cell_mm).max(1.0),
        Keep::Cells => libm::round(base.cols).max(1.0),
    };
    let s = step(base, SizeTarget::Longest { mm: surface_dia_mm }, cols, circ / cols, keep);
    // Size runs: Keep::Gap and Keep::Width both hold the Style's mm
    // values on a ring (only the cell moves, by less than half a cell over the
    // circumference); Keep::Cells scales them with the cell.
    let (width_mm, gap_mm) = match keep {
        Keep::Gap | Keep::Width => (base.width_mm, base.gap_mm),
        Keep::Cells => (s.width_mm, s.gap_mm),
    };
    Some(SizeStep { resulting_mm: Size::new(circ, s.resulting_mm.height), width_mm, gap_mm, ..s })
}

/// A size run: one [`SizeStep`] per requested size, in order. `None` if any step
/// is degenerate (see [`size_run_cells`]).
///
/// ```
/// use knotwork_fab::batch::{Keep, SizeBase, SizeTarget, size_run};
/// let base = SizeBase { cell_mm: 10.0, cols: 4.0, rows: 4.0, width_mm: 3.0, gap_mm: 2.0, surface_dia_mm: None };
/// let run = size_run(&base, &[SizeTarget::Longest { mm: 80.0 }, SizeTarget::Longest { mm: 120.0 }], Keep::Gap).unwrap();
/// assert_eq!((run[0].cell_mm, run[0].width_mm, run[0].gap_mm), (20.0, 6.0, 2.0));
/// assert_eq!((run[1].cell_mm, run[1].width_mm, run[1].gap_mm), (30.0, 9.0, 2.0));
/// ```
pub fn size_run(base: &SizeBase, sizes: &[SizeTarget], keep: Keep) -> Option<Vec<SizeStep>> {
    sizes.iter().map(|&t| size_run_cells(base, t, keep)).collect()
}

// ───────────────────────────── filename templates ─────────────────────────────

/// A filename template token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Token {
    /// Document title, else the input file stem.
    Design,
    /// Profile id.
    Profile,
    /// Purpose (CLI spelling).
    Purpose,
    /// Material id.
    Material,
    /// View.
    View,
    /// Format name (`svg`, `3mf`).
    Format,
    /// File extension without the dot.
    Ext,
    /// The requested size as typed (`89mm`, `3.5in`).
    Size,
    /// Resulting width, mm, one decimal.
    W,
    /// Resulting height, mm, one decimal.
    H,
    /// Cell pitch, mm.
    Cell,
    /// Ring-size system (`ISO`).
    System,
    /// Ring size (`52`, `J½`).
    Ring,
    /// Generation seed.
    Seed,
    /// Output index in the run (1-based).
    Index,
    /// Strand count.
    Strands,
    /// `YYYYMMDD`, supplied by the caller (fab has no clock).
    Date,
}

impl Token {
    /// Every token, in grammar order.
    pub const ALL: [Token; 17] = [
        Token::Design,
        Token::Profile,
        Token::Purpose,
        Token::Material,
        Token::View,
        Token::Format,
        Token::Ext,
        Token::Size,
        Token::W,
        Token::H,
        Token::Cell,
        Token::System,
        Token::Ring,
        Token::Seed,
        Token::Index,
        Token::Strands,
        Token::Date,
    ];

    /// The spelling inside braces.
    pub const fn as_str(self) -> &'static str {
        match self {
            Token::Design => "design",
            Token::Profile => "profile",
            Token::Purpose => "purpose",
            Token::Material => "material",
            Token::View => "view",
            Token::Format => "format",
            Token::Ext => "ext",
            Token::Size => "size",
            Token::W => "w",
            Token::H => "h",
            Token::Cell => "cell",
            Token::System => "system",
            Token::Ring => "ring",
            Token::Seed => "seed",
            Token::Index => "index",
            Token::Strands => "strands",
            Token::Date => "date",
        }
    }

    /// Parses a token name.
    pub fn parse(s: &str) -> Option<Token> {
        Token::ALL.into_iter().find(|t| t.as_str() == s)
    }

    /// True for the integer tokens that accept a zero-padding width.
    pub const fn is_integer(self) -> bool {
        matches!(self, Token::Index | Token::Strands | Token::Seed)
    }
}

/// Why a template does not parse (a usage error, exit 1, in the CLI).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TemplateError {
    /// The template is empty.
    Empty,
    /// `{name}` with an unknown name.
    UnknownToken {
        /// The name.
        token: String,
    },
    /// A `{` without its `}`.
    Unclosed {
        /// Byte offset of the `{`.
        at: usize,
    },
    /// A lone `}` (write `}}` for a literal brace).
    UnmatchedClose {
        /// Byte offset.
        at: usize,
    },
    /// A width that is not 1–20 digits, or on a non-integer token.
    BadWidth {
        /// The token.
        token: String,
        /// The width as written.
        width: String,
    },
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateError::Empty => f.write_str("the filename template is empty"),
            TemplateError::UnknownToken { token } => {
                write!(f, "unknown template token {{{token}}} (known: ")?;
                for (i, t) in Token::ALL.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    f.write_str(t.as_str())?;
                }
                f.write_str(")")
            }
            TemplateError::Unclosed { at } => write!(f, "unclosed {{ at byte {at} of the filename template"),
            TemplateError::UnmatchedClose { at } => {
                write!(f, "unmatched }} at byte {at} of the filename template (write }}}} for a literal brace)")
            }
            TemplateError::BadWidth { token, width } => write!(
                f,
                "bad width {width:?} for {{{token}}}: widths are 1-20 digits and apply to index, strands and seed"
            ),
        }
    }
}

impl core::error::Error for TemplateError {}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Literal(String),
    Token { token: Token, width: Option<usize> },
}

/// A parsed filename template:
///
/// ```text
/// template := ( literal | "{" token [":" width] "}" )*
/// width    := digits     // zero-padded integers: {index:03}
/// ```
///
/// `{{` and `}}` are literal braces. Expanded names are sanitised: `/ \ : *
/// ? " < > |` and control characters become `-`.
///
/// ```
/// use knotwork_fab::batch::{FilenameTemplate, NameContext};
/// let t = FilenameTemplate::parse("{design}_{size}_{index:03}.{ext}").unwrap();
/// let ctx = NameContext { design: "coaster".into(), size: Some("3.5in".into()), index: Some(7),
///     ext: Some("svg".into()), ..NameContext::default() };
/// assert_eq!(t.expand(&ctx), "coaster_3.5in_007.svg");
/// assert!(FilenameTemplate::parse("{colour}.svg").is_err());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilenameTemplate {
    source: String,
    pieces: Vec<Piece>,
}

/// What a run produces, for [`FilenameTemplate::default_for`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    /// One render per input.
    Single,
    /// A `--sizes` run.
    Sizes,
    /// A `--ring` run.
    Rings,
}

impl FilenameTemplate {
    /// Default for single renders: `{design}.{ext}`.
    pub const SINGLE: &'static str = "{design}.{ext}";
    /// Default for size runs: `{design}_{size}.{ext}`.
    pub const SIZES: &'static str = "{design}_{size}.{ext}";
    /// Default for ring runs: `{design}_{system}{ring}.{ext}`.
    pub const RINGS: &'static str = "{design}_{system}{ring}.{ext}";
    /// Default for size runs with a Profile: `{design}_{profile}_{size}.{ext}`.
    pub const PROFILE_SIZES: &'static str = "{design}_{profile}_{size}.{ext}";

    /// Parses a template.
    pub fn parse(s: &str) -> Result<FilenameTemplate, TemplateError> {
        if s.is_empty() {
            return Err(TemplateError::Empty);
        }
        let mut pieces = Vec::new();
        let mut lit = String::new();
        let mut it = s.char_indices().peekable();
        while let Some((i, c)) = it.next() {
            match c {
                '{' if it.peek().is_some_and(|&(_, n)| n == '{') => {
                    it.next();
                    lit.push('{');
                }
                '}' if it.peek().is_some_and(|&(_, n)| n == '}') => {
                    it.next();
                    lit.push('}');
                }
                '}' => return Err(TemplateError::UnmatchedClose { at: i }),
                '{' => {
                    let rest = &s[i + 1..];
                    let end = rest.find('}').ok_or(TemplateError::Unclosed { at: i })?;
                    let inner = &rest[..end];
                    if inner.contains('{') {
                        return Err(TemplateError::Unclosed { at: i });
                    }
                    let (name, width) = match inner.split_once(':') {
                        Some((n, w)) => (n.trim(), Some(w.trim())),
                        None => (inner.trim(), None),
                    };
                    let token =
                        Token::parse(name).ok_or_else(|| TemplateError::UnknownToken { token: name.to_string() })?;
                    let width = match width {
                        None => None,
                        Some(w) => {
                            let ok = token.is_integer()
                                && (1..=20).contains(&w.len())
                                && w.bytes().all(|b| b.is_ascii_digit());
                            let n = w.parse::<usize>().ok().filter(|&n| ok && (1..=20).contains(&n));
                            Some(n.ok_or_else(|| TemplateError::BadWidth {
                                token: name.to_string(),
                                width: w.to_string(),
                            })?)
                        }
                    };
                    if !lit.is_empty() {
                        pieces.push(Piece::Literal(core::mem::take(&mut lit)));
                    }
                    pieces.push(Piece::Token { token, width });
                    // Skip the token's characters.
                    let close = i + 1 + end;
                    while it.peek().is_some_and(|&(j, _)| j <= close) {
                        it.next();
                    }
                }
                c => lit.push(c),
            }
        }
        if !lit.is_empty() {
            pieces.push(Piece::Literal(lit));
        }
        Ok(FilenameTemplate { source: s.to_string(), pieces })
    }

    /// The default template of a run: `{design}.{ext}`,
    /// `{design}_{size}.{ext}`, `{design}_{system}{ring}.{ext}`; with a
    /// Profile, `{profile}` follows `{design}`.
    pub fn default_for(run: RunKind, profile: bool) -> FilenameTemplate {
        let s = match (run, profile) {
            (RunKind::Single, false) => Self::SINGLE,
            (RunKind::Single, true) => "{design}_{profile}.{ext}",
            (RunKind::Sizes, false) => Self::SIZES,
            (RunKind::Sizes, true) => Self::PROFILE_SIZES,
            (RunKind::Rings, false) => Self::RINGS,
            (RunKind::Rings, true) => "{design}_{profile}_{system}{ring}.{ext}",
        };
        FilenameTemplate::parse(s).unwrap_or_else(|_| unreachable!("default templates parse"))
    }

    /// The template as written.
    pub fn as_str(&self) -> &str {
        &self.source
    }

    /// The tokens used, in order of appearance.
    pub fn tokens(&self) -> impl Iterator<Item = Token> + '_ {
        self.pieces.iter().filter_map(|p| match p {
            Piece::Token { token, .. } => Some(*token),
            Piece::Literal(_) => None,
        })
    }

    /// True when the template uses `token`.
    pub fn uses(&self, token: Token) -> bool {
        self.tokens().any(|t| t == token)
    }

    /// Expands the template for one output and sanitises the result
    /// ([`sanitise`]). Missing values expand to nothing.
    pub fn expand(&self, ctx: &NameContext) -> String {
        let mut out = String::new();
        for p in &self.pieces {
            match p {
                Piece::Literal(s) => out.push_str(s),
                Piece::Token { token, width } => out.push_str(&ctx.value(*token, *width)),
            }
        }
        sanitise(&out)
    }
}

impl fmt::Display for FilenameTemplate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.source)
    }
}

impl core::str::FromStr for FilenameTemplate {
    type Err = TemplateError;
    fn from_str(s: &str) -> Result<FilenameTemplate, TemplateError> {
        FilenameTemplate::parse(s)
    }
}

/// Makes a string safe as one file name: `/ \ : * ? " < > |` and control
/// characters become `-`; an empty result or one made only of dots becomes
/// `untitled`.
pub fn sanitise(name: &str) -> String {
    let s: String =
        name.chars()
            .map(|c| {
                if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                    '-'
                } else {
                    c
                }
            })
            .collect();
    if s.chars().all(|c| c == '.') { String::from("untitled") } else { s }
}

/// The values a [`FilenameTemplate`] expands. Strings are used as
/// given; lengths are mm.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct NameContext {
    /// `{design}`: the Document title or the input file stem.
    pub design: String,
    /// `{profile}`.
    pub profile: Option<String>,
    /// `{purpose}`.
    pub purpose: Option<String>,
    /// `{material}`.
    pub material: Option<String>,
    /// `{view}`.
    pub view: Option<String>,
    /// `{format}`.
    pub format: Option<String>,
    /// `{ext}`.
    pub ext: Option<String>,
    /// `{size}`: the requested size as typed.
    pub size: Option<String>,
    /// `{w}`: mm, written with one decimal.
    pub w_mm: Option<f64>,
    /// `{h}`: mm, written with one decimal.
    pub h_mm: Option<f64>,
    /// `{cell}`: mm, up to three decimals.
    pub cell_mm: Option<f64>,
    /// `{system}`.
    pub system: Option<String>,
    /// `{ring}`.
    pub ring: Option<String>,
    /// `{seed}`.
    pub seed: Option<u64>,
    /// `{index}`.
    pub index: Option<u64>,
    /// `{strands}`.
    pub strands: Option<u64>,
    /// `{date}`: `YYYYMMDD`.
    pub date: Option<String>,
}

impl NameContext {
    fn value(&self, token: Token, width: Option<usize>) -> String {
        let s = |v: &Option<String>| v.clone().unwrap_or_default();
        let int = |v: Option<u64>| match (v, width) {
            (Some(n), Some(w)) => alloc::format!("{n:0w$}"),
            (Some(n), None) => n.to_string(),
            (None, _) => String::new(),
        };
        let tenth = |v: Option<f64>| v.filter(|v| v.is_finite()).map(|v| alloc::format!("{v:.1}")).unwrap_or_default();
        match token {
            Token::Design => self.design.clone(),
            Token::Profile => s(&self.profile),
            Token::Purpose => s(&self.purpose),
            Token::Material => s(&self.material),
            Token::View => s(&self.view),
            Token::Format => s(&self.format),
            Token::Ext => s(&self.ext),
            Token::Size => s(&self.size),
            Token::W => tenth(self.w_mm),
            Token::H => tenth(self.h_mm),
            Token::Cell => self
                .cell_mm
                .filter(|v| v.is_finite())
                .map(|v| {
                    let t = alloc::format!("{v:.3}");
                    t.trim_end_matches('0').trim_end_matches('.').to_string()
                })
                .unwrap_or_default(),
            Token::System => s(&self.system),
            Token::Ring => s(&self.ring),
            Token::Seed => int(self.seed),
            Token::Index => int(self.index),
            Token::Strands => int(self.strands),
            Token::Date => s(&self.date),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> SizeBase {
        SizeBase { cell_mm: 10.0, cols: 4.0, rows: 3.0, width_mm: 3.0, gap_mm: 1.5, surface_dia_mm: None }
    }

    #[test]
    fn keep_holds_its_length() {
        let t = SizeTarget::Longest { mm: 80.0 };
        let g = size_run_cells(&base(), t, Keep::Gap).unwrap();
        assert_eq!((g.cell_mm, g.width_mm, g.gap_mm, g.scale), (20.0, 6.0, 1.5, 2.0));
        assert_eq!(g.resulting_mm, Size::new(80.0, 60.0));
        let w = size_run_cells(&base(), t, Keep::Width).unwrap();
        assert_eq!((w.width_mm, w.gap_mm), (3.0, 3.0));
        let c = size_run_cells(&base(), t, Keep::Cells).unwrap();
        assert_eq!((c.cols, c.rows, c.width_mm, c.gap_mm), (4.0, 3.0, 6.0, 3.0));
        let fit = size_run_cells(&base(), SizeTarget::Fit { w_mm: 100.0, h_mm: 45.0 }, Keep::Gap).unwrap();
        assert_eq!(fit.cell_mm, 15.0);
        assert!(size_run_cells(&base(), SizeTarget::Longest { mm: -1.0 }, Keep::Gap).is_none());
    }

    #[test]
    fn ring_circumference_is_exact() {
        let b = SizeBase { surface_dia_mm: Some(18.0), cols: 6.0, ..base() };
        let d = 19.099;
        let s = ring_run_cells(&b, d, Keep::Gap).unwrap();
        assert!((s.cols * s.cell_mm - PI * d).abs() < 1e-9);
        assert_eq!(s.cols, libm::round(PI * d / 10.0));
        assert_eq!(s.gap_mm, 1.5);
        let c = ring_run_cells(&b, d, Keep::Cells).unwrap();
        assert_eq!(c.cols, 6.0);
        assert!((c.cell_mm - PI * d / 6.0).abs() < 1e-12);
    }

    #[test]
    fn template_grammar() {
        let ctx = NameContext {
            design: "coaster".into(),
            profile: Some("lightburn".into()),
            size: Some("3.5in".into()),
            ext: Some("svg".into()),
            w_mm: Some(88.9),
            h_mm: Some(88.94),
            cell_mm: Some(22.225),
            index: Some(3),
            strands: Some(2),
            date: Some("20261026".into()),
            ..NameContext::default()
        };
        let t = FilenameTemplate::parse("{design}_{profile}_{size}_{w}x{h}_{cell}_{index:03}_{strands:2}_{date}.{ext}")
            .unwrap();
        assert_eq!(t.expand(&ctx), "coaster_lightburn_3.5in_88.9x88.9_22.225_003_02_20261026.svg");
        assert_eq!(FilenameTemplate::parse("{{{design}}}.txt").unwrap().expand(&ctx), "{coaster}.txt");
        assert!(FilenameTemplate::parse("{ design : }").unwrap_err().to_string().contains("bad width"));
        assert!(matches!(FilenameTemplate::parse("{nope}"), Err(TemplateError::UnknownToken { .. })));
        assert!(matches!(FilenameTemplate::parse("{design"), Err(TemplateError::Unclosed { at: 0 })));
        assert!(matches!(FilenameTemplate::parse("a}b"), Err(TemplateError::UnmatchedClose { at: 1 })));
        assert!(matches!(FilenameTemplate::parse("{design:03}"), Err(TemplateError::BadWidth { .. })));
        assert!(matches!(FilenameTemplate::parse("{index:x}"), Err(TemplateError::BadWidth { .. })));
        assert!(matches!(FilenameTemplate::parse(""), Err(TemplateError::Empty)));
        assert_eq!(FilenameTemplate::parse("{index:3}").unwrap().expand(&NameContext::default()), "untitled");
    }

    #[test]
    fn sanitises_names() {
        let ctx = NameContext { design: "a/b\\c:d*e?f\"g<h>i|j\tk".into(), ..NameContext::default() };
        assert_eq!(FilenameTemplate::parse("{design}").unwrap().expand(&ctx), "a-b-c-d-e-f-g-h-i-j-k");
        assert_eq!(sanitise(".."), "untitled");
        assert_eq!(sanitise("Coaster №1 ½"), "Coaster №1 ½");
    }

    #[test]
    fn defaults() {
        assert_eq!(FilenameTemplate::default_for(RunKind::Sizes, false).as_str(), "{design}_{size}.{ext}");
        assert_eq!(FilenameTemplate::default_for(RunKind::Sizes, true).as_str(), "{design}_{profile}_{size}.{ext}");
        assert_eq!(FilenameTemplate::default_for(RunKind::Rings, false).as_str(), "{design}_{system}{ring}.{ext}");
        assert_eq!(FilenameTemplate::default_for(RunKind::Single, false).as_str(), "{design}.{ext}");
    }
}
