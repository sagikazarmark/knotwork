//! Small text exporters: the ASCII map, TikZ `celtic`, and PD code text
//! (KnotTheory`, SnapPy, raw) with a SageMath snippet.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use knotwork_core::{Border, Break, Cell, Design, PdCode, Pivot, Source, Validity, WeaveMode};

pub use crate::import::Loss;

/// An exporter error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    /// The Design cannot be expressed at all (non-Grid Source, half rows, …).
    Unsupported(String),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::Unsupported(m) => write!(f, "cannot export: {m}"),
        }
    }
}

impl core::error::Error for ExportError {}

/// Exports a Grid Design as the ASCII map read by [`crate::import::ascii`]:
/// `W H`, then `2H+1` lines with `x` at primary dots, `-`/`|` at Horizontal/Vertical
/// Breaks, trailing spaces trimmed. Masks, open borders, Flips, Global flip,
/// Terminations and overrides are reported as losses.
pub fn ascii(d: &Design) -> Result<(String, Vec<Loss>), ExportError> {
    let Source::Grid(g) = &d.source else {
        return Err(ExportError::Unsupported("only Grid Sources have an ASCII map".into()));
    };
    if !g.rows.is_integer() {
        return Err(ExportError::Unsupported("half-integer rows".into()));
    }
    let (cols, rows) = (g.cols as i32, g.rows.floor() as i32);
    let mut out = format!("{cols} {rows}\n");
    for y in 0..=2 * rows {
        let mut line = String::with_capacity(2 * cols as usize + 1);
        for x in 0..=2 * cols {
            let c = if x % 2 == 0 && y % 2 == 0 {
                'x'
            } else {
                match g.break_at(Pivot::new(x, y)) {
                    Break::Horizontal => '-',
                    Break::Vertical => '|',
                    Break::None => ' ',
                }
            };
            line.push(c);
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    let mut losses = Vec::new();
    if !g.masks.is_empty() {
        losses.push(Loss::Unsupported(format!("{} masked cell(s)", g.masks.len())));
    }
    if let Border::Open { .. } = g.border {
        losses.push(Loss::Unsupported("open border".into()));
    }
    if g.stitch.is_some() {
        losses.push(Loss::Unsupported("stitch parameters".into()));
    }
    if d.global_flip {
        losses.push(Loss::Unsupported("Global flip".into()));
    }
    if !d.flips.is_empty() {
        losses.push(Loss::Unsupported(format!("{} per-crossing Flip(s)", d.flips.len())));
    }
    if !d.terminations.is_empty() {
        losses.push(Loss::Unsupported(format!("{} Termination(s)", d.terminations.len())));
    }
    if !d.strand_overrides.is_empty() {
        losses.push(Loss::Style("per-strand overrides".into()));
    }
    Ok((out, losses))
}

/// Exports a Grid Design as a TikZ `celtic` picture (Andrew Stacey's CTAN library,
/// `\usetikzlibrary{celtic}`), read back by [`crate::import::tikz_celtic`]:
///
/// ```text
/// \begin{tikzpicture}
/// \CelticDrawPath{
///   size={2·cols,2·rows},
///   crossings={x,H−y,|; …},
///   ignore crossings={…},
///   flip
/// }
/// \end{tikzpicture}
/// ```
///
/// Breaks become walls at `(x, H − y)` (TikZ y grows upwards). Masks become walls
/// along every side between a masked and a live cell plus `ignore crossings` on
/// every side of a masked cell, so the library traces the same Strands and hides
/// the ones inside ([`Loss::Approximate`]: the walls are drawn as bars). `flip` is
/// written when Global flip is *off*, because the library's default over/under is
/// the mirror of Knotwork's; `max steps` is raised when the knot may need more than the
/// library's default 20. Per-crossing Flips, Terminations, open borders, non-plain
/// weaves, stitch parameters, strand colours and inactive Breaks next to masked
/// cells are reported as losses. Non-Grid Sources and half rows are
/// [`ExportError::Unsupported`].
pub fn tikz_celtic(d: &Design) -> Result<(String, Vec<Loss>), ExportError> {
    let Source::Grid(g) = &d.source else {
        return Err(ExportError::Unsupported("only Grid Sources have a TikZ celtic form".into()));
    };
    if !g.rows.is_integer() {
        return Err(ExportError::Unsupported("half-integer rows".into()));
    }
    let (w, h) = (2 * g.cols as i32, 2 * g.rows.floor() as i32);
    let mut losses = Vec::new();
    let inner = |p: &Pivot| 0 < p.x && p.x < w && 0 < p.y && p.y < h;
    let neighbour = |c: Cell, k: usize| -> Option<Cell> {
        let (x, y) = c.centre();
        let (nx, ny) = [(x + 2, y), (x, y - 2), (x - 2, y), (x, y + 2)][k];
        (nx > 0 && ny > 0 && nx < w && ny < h).then(|| Cell::new(((nx - 1) / 2) as u32, ((ny - 1) / 2) as u32))
    };
    let mut walls: BTreeMap<Pivot, Break> =
        g.breaks.iter().filter(|(p, b)| **b != Break::None && inner(p)).map(|(p, b)| (*p, *b)).collect();
    let mut ignore = BTreeSet::new();
    let (mut replaced, mut bare) = (0usize, 0usize);
    for c in &g.masks {
        let mut any = false;
        for (k, p) in c.pivots().into_iter().enumerate() {
            if !inner(&p) {
                continue;
            }
            any = true;
            ignore.insert(p);
            if neighbour(*c, k).is_some_and(|n| !g.masks.contains(&n)) {
                let along = if p.joins_horizontal_neighbours() { Break::Vertical } else { Break::Horizontal };
                if walls.insert(p, along).is_some() {
                    replaced += 1;
                }
            }
        }
        bare += usize::from(!any);
    }
    // A live cell whose every inner side touches a mask would be masked on import.
    let enclosed = (0..g.cell_rows())
        .flat_map(|r| (0..g.cols).map(move |c| Cell::new(c, r)))
        .filter(|c| !g.masks.contains(c))
        .filter(|c| {
            let mut sides = (0..4).filter_map(|k| neighbour(*c, k)).peekable();
            sides.peek().is_some() && sides.all(|n| g.masks.contains(&n))
        })
        .count();
    if !g.masks.is_empty() {
        losses.push(Loss::Approximate(format!(
            "{} masked cell(s) written as walls around them and `ignore crossings` inside (the walls are drawn)",
            g.masks.len()
        )));
    }
    if replaced > 0 {
        losses.push(Loss::Ignored(format!(
            "{replaced} inactive Break(s) on a masked cell's edge: the edge is written as walls, which read back as \
             the Mask alone"
        )));
    }
    if bare > 0 {
        losses.push(Loss::Unsupported(format!("{bare} masked cell(s) without an inner side")));
    }
    if enclosed > 0 {
        losses.push(Loss::Unsupported(format!("{enclosed} live cell(s) enclosed by masked cells")));
    }
    if let Border::Open { .. } = g.border {
        losses.push(Loss::Unsupported("open border".into()));
    }
    if g.stitch.is_some() {
        losses.push(Loss::Ignored("stitch parameters".into()));
    }
    if d.weave != WeaveMode::Plain {
        losses.push(Loss::Unsupported("non-plain weave mode".into()));
    }
    if !d.flips.is_empty() {
        losses.push(Loss::Unsupported(format!("{} per-crossing Flip(s)", d.flips.len())));
    }
    if !d.terminations.is_empty() {
        losses.push(Loss::Unsupported(format!("{} Termination(s)", d.terminations.len())));
    }
    if !d.strand_overrides.is_empty() {
        losses.push(Loss::Style("per-strand overrides".into()));
    }
    let point = |p: &Pivot| format!("{},{}", p.x, h - p.y);
    // TikZ order: bottom row first, left to right.
    let order = |set: &mut Vec<Pivot>| set.sort_by_key(|p| (h - p.y, p.x));
    let mut wall_list: Vec<Pivot> = walls.keys().copied().collect();
    order(&mut wall_list);
    let mut ignore_list: Vec<Pivot> = ignore.into_iter().collect();
    order(&mut ignore_list);
    // Each path segment ends at an under-crossing, so a component never needs more
    // segments than there are crossings.
    let crossings = g.active_pivots().filter(|p| walls.get(p).is_none_or(|b| *b == Break::None)).count();
    let mut keys = vec![format!("  size={{{w},{h}}}")];
    if !wall_list.is_empty() {
        let mut s = String::from("  crossings={\n");
        for p in &wall_list {
            let t = if walls[p] == Break::Vertical { '|' } else { '-' };
            s.push_str(&format!("    {},{t};\n", point(p)));
        }
        s.push_str("  }");
        keys.push(s);
    }
    if !ignore_list.is_empty() {
        let mut s = String::from("  ignore crossings={\n");
        for p in &ignore_list {
            s.push_str(&format!("    {};\n", point(p)));
        }
        s.push_str("  }");
        keys.push(s);
    }
    if crossings >= 20 {
        keys.push(format!("  max steps={}", crossings + 1));
    }
    if !d.global_flip {
        keys.push("  flip".into());
    }
    let mut out =
        String::from("% TikZ `celtic` library: \\usetikzlibrary{celtic}\n\\begin{tikzpicture}\n\\CelticDrawPath{\n");
    out.push_str(&keys.join(",\n"));
    out.push_str("\n}\n\\end{tikzpicture}\n");
    Ok((out, losses))
}

/// The text shape of a PD code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdDialect {
    /// Mathematica's KnotTheory package: `PD[X[1,5,2,4],…]`, comments as `(* … *)`.
    KnotTheory,
    /// SnapPy / spherogram (`snappy.Link(…)`): `[[1,5,2,4],…]`, comments as `# …`.
    SnapPy,
    /// The bare list `[[1,5,2,4],…]` with no comments.
    Raw,
}

/// The comment lines of a PD export: the Validity when it is not alternating
/// (the code still encodes the actual over/under) and the crossing-free
/// components that a PD code cannot express.
fn pd_comments(pd: &PdCode) -> Vec<String> {
    let mut out = Vec::new();
    if matches!(pd.validity, Validity::NonAlternating { .. } | Validity::NonAlternatingOpen { .. }) {
        out.push("Validity: Non-alternating (the code encodes the actual over/under)".into());
    }
    if !pd.omitted.is_empty() {
        out.push(format!(
            "{} crossing-free unknotted component(s) omitted (a PD code cannot express them)",
            pd.omitted.len()
        ));
    }
    out
}

fn pd_list(pd: &PdCode, open: &str, close: &str) -> String {
    let items: Vec<String> = pd.crossings.iter().map(|[a, b, c, d]| format!("{open}{a},{b},{c},{d}{close}")).collect();
    items.join(",")
}

/// Prints a PD code (one entry per Crossing, in Crossing order) in a dialect;
/// a trailing newline ends the text.
pub fn pd_code(pd: &PdCode, dialect: PdDialect) -> String {
    let mut out = String::new();
    match dialect {
        PdDialect::KnotTheory => {
            for c in pd_comments(pd) {
                out.push_str(&format!("(* {c} *)\n"));
            }
            out.push_str(&format!("PD[{}]\n", pd_list(pd, "X[", "]")));
        }
        PdDialect::SnapPy => {
            for c in pd_comments(pd) {
                out.push_str(&format!("# {c}\n"));
            }
            out.push_str(&format!("[{}]\n", pd_list(pd, "[", "]")));
        }
        PdDialect::Raw => out.push_str(&format!("[{}]\n", pd_list(pd, "[", "]"))),
    }
    out
}

/// A SageMath snippet that builds the link and prints its Jones
/// polynomial and number of components, preceded by the comment lines.
pub fn sage_snippet(pd: &PdCode) -> String {
    let mut out = String::new();
    for c in pd_comments(pd) {
        out.push_str(&format!("# {c}\n"));
    }
    out.push_str(&format!(
        "L = Link([{}]); print(L.jones_polynomial()); print(L.number_of_components())\n",
        pd_list(pd, "[", "]")
    ));
    out
}
