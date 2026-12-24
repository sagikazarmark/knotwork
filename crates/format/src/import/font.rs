//! Font-tile text: KNOTS Zoo ligature strings (Ben Griffin's `Knot` generator,
//! GPL-3/OFL; read from its README and `knot/tool/cut.py`, `knot/space/…`) and the
//! ClanBadge Celtic Knot Font keymap (vendor description only).
//!
//! **KNOTS Zoo.** One line per row of cells, top row first; each cell is a 4-letter
//! ligature giving its sides clockwise from the top (N, E, S, W): `X` twisted (a
//! crossing at that side's Pivot), `I` straight (strands pass without crossing:
//! Wall-along, the Break perpendicular to the side), `O` unconnected (strands turn
//! back: Wall-across, the Break along the side), `H`/`B` a head/beak facing a beak/head
//! across a twisted side. Letters are case-insensitive. The generator's `E000`
//! encoding — one Private Use character per cell, `U+E100 + Σ 5^k·code` with
//! `O 0, X 1, I 2, H 3, B 4` and `k = 3, 2, 1, 0` for N, E, S, W — is decoded too.
//!
//! **ClanBadge.** One character per cell from the 3×3 key block `q w e / a s d /
//! z x c`; each key carries a Break along its block position's outer sides (`q` top
//! and left, `w` top, …, `s` none). A space is an empty (masked) cell.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{Border, Break, Cell, Design, GridSource, Pivot, Side, SideSet};
use knotwork_geom::Style;

use super::{ImportError, ImportReport, Imported, Keymap, Loss};
use crate::{Document, limits};

/// A KNOTS Zoo side code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Code {
    O,
    X,
    I,
    H,
    B,
}

impl Code {
    fn from_letter(c: char) -> Option<Code> {
        Some(match c.to_ascii_uppercase() {
            'O' => Code::O,
            'X' => Code::X,
            'I' => Code::I,
            'H' => Code::H,
            'B' => Code::B,
            _ => return None,
        })
    }

    /// What the neighbour across the side must show (`cut.py`: H faces B).
    fn opposite(self) -> Code {
        match self {
            Code::H => Code::B,
            Code::B => Code::H,
            c => c,
        }
    }

    fn zoomorph(self) -> bool {
        matches!(self, Code::H | Code::B)
    }

    /// The Break at the side's Pivot; `along` is the Break lying along the side.
    fn brk(self, along: Break) -> Break {
        match self {
            Code::X => Break::None,
            Code::I => along.rotated(),
            Code::O | Code::H | Code::B => along,
        }
    }
}

/// First PUA cell of the generator's `E000` encoding (`cell.py`: `0xE100 + Σ`).
const PUA_BASE: u32 = 0xE100;
/// Last one: all four sides `B` (4·125 + 4·25 + 4·5 + 4).
const PUA_LAST: u32 = PUA_BASE + 624;

fn decode_pua(c: char) -> Option<[Code; 4]> {
    let v = (c as u32).checked_sub(PUA_BASE).filter(|_| c as u32 <= PUA_LAST)?;
    let digit = |d: u32| [Code::O, Code::X, Code::I, Code::H, Code::B][d as usize % 5];
    Some([digit(v / 125), digit(v / 25 % 5), digit(v / 5 % 5), digit(v % 5)])
}

/// A cell: `None` is masked, else the four side codes N, E, S, W.
type ZooCell = Option<[Code; 4]>;

fn zoo_rows(src: &str) -> Result<(Vec<Vec<ZooCell>>, bool), ImportError> {
    let mut rows = Vec::new();
    let mut pua = false;
    for (li, line) in src.lines().enumerate() {
        let mut cells = Vec::new();
        let mut pending: Vec<Code> = Vec::with_capacity(4);
        let mut col = 0;
        for (ci, ch) in line.chars().enumerate() {
            col = ci + 1;
            let err = |m: String| ImportError::Syntax { line: li + 1, col: ci + 1, message: m };
            if let Some(code) = Code::from_letter(ch) {
                pending.push(code);
                if pending.len() == 4 {
                    cells.push(Some([pending[0], pending[1], pending[2], pending[3]]));
                    pending.clear();
                }
                continue;
            }
            if !pending.is_empty() {
                return Err(err(format!("{ch:?} inside a 4-letter ligature")));
            }
            if ch.is_whitespace() || ch == '\u{feff}' {
                continue;
            }
            if let Some(cell) = decode_pua(ch) {
                pua = true;
                cells.push(Some(cell));
            } else if ('\u{e000}'..='\u{f8ff}').contains(&ch) {
                return Err(ImportError::Unsupported(format!(
                    "Private Use character U+{:04X} at {}:{} is not a KNOTS Zoo cell (U+E100–U+E370)",
                    ch as u32,
                    li + 1,
                    ci + 1
                )));
            } else if ('\u{2500}'..='\u{257f}').contains(&ch) {
                return Err(ImportError::Unsupported(format!(
                    "box-drawing character U+{:04X} at {}:{}: the font's alternates table is not available; use \
                     HIBOX ligatures",
                    ch as u32,
                    li + 1,
                    ci + 1
                )));
            } else {
                return Err(err(format!("{ch:?} is not a KNOTS Zoo letter (O, I, X, H, B)")));
            }
        }
        if !pending.is_empty() {
            return Err(ImportError::Syntax {
                line: li + 1,
                col,
                message: format!("unfinished ligature ({} of 4 letters)", pending.len()),
            });
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    Ok((rows, pua))
}

/// The Pivot on `side` of `c` and the neighbouring cell, if inside `cols × rows`.
fn side_pivot(c: Cell, side: Side, cols: u32, rows: u32) -> (Pivot, Option<Cell>) {
    let (x, y) = c.centre();
    match side {
        Side::N => (Pivot::new(x, y - 1), c.row.checked_sub(1).map(|r| Cell::new(c.col, r))),
        Side::E => (Pivot::new(x + 1, y), (c.col + 1 < cols).then(|| Cell::new(c.col + 1, c.row))),
        Side::S => (Pivot::new(x, y + 1), (c.row + 1 < rows).then(|| Cell::new(c.col, c.row + 1))),
        Side::W => (Pivot::new(x - 1, y), c.col.checked_sub(1).map(|col| Cell::new(col, c.row))),
    }
}

fn along(side: Side) -> Break {
    match side {
        Side::N | Side::S => Break::Horizontal,
        Side::E | Side::W => Break::Vertical,
    }
}

fn size_check(cols: usize, rows: usize) -> Result<(u32, u32), ImportError> {
    if cols == 0 || rows == 0 {
        return Err(ImportError::Missing("cells"));
    }
    let max = limits::MAX_GRID as usize;
    if cols > max || rows > max {
        return Err(ImportError::Dimensions(format!("{cols}×{rows} cells (at most {max}×{max})")));
    }
    Ok((cols as u32, rows as u32))
}

fn knots_zoo(src: &str) -> Result<Imported, ImportError> {
    let (mut grid, pua) = zoo_rows(src)?;
    let cols = grid.iter().map(Vec::len).max().unwrap_or(0);
    let (c32, r32) = size_check(cols, grid.len())?;
    let mut losses = Vec::new();
    let ragged = grid.iter().filter(|r| r.len() < cols).count();
    for r in &mut grid {
        r.resize(cols, None);
    }
    let mut empty = 0usize;
    for c in grid.iter_mut().flatten() {
        if *c == Some([Code::O; 4]) {
            *c = None;
            empty += 1;
        }
    }
    let at = |c: Cell| grid[c.row as usize][c.col as usize];
    let mut g = GridSource::new(c32, r32);
    let (mut mismatch, mut first_mismatch) = (0usize, None);
    let mut zoomorphs = 0usize;
    let mut open = [0usize; 4];
    let mut live_on_side = [0usize; 4];
    let mut off_grid = 0usize;
    for row in 0..r32 {
        for col in 0..c32 {
            let c = Cell::new(col, row);
            let Some(codes) = at(c) else {
                g.masks.insert(c);
                continue;
            };
            for (k, side) in Side::ALL.into_iter().enumerate() {
                let code = codes[k];
                zoomorphs += usize::from(code.zoomorph());
                let (p, n) = side_pivot(c, side, c32, r32);
                let Some(n) = n else {
                    live_on_side[k] += 1;
                    match code {
                        Code::X => open[k] += 1,
                        Code::O | Code::H | Code::B => {}
                        Code::I => off_grid += 1,
                    }
                    continue;
                };
                let theirs = at(n).map(|nc| nc[(k + 2) % 4]);
                // Each shared side is seen from both cells; the west/north one decides.
                let mine_first = matches!(side, Side::E | Side::S);
                let agree = match theirs {
                    None => code == Code::O,
                    Some(t) => t == code.opposite(),
                };
                if !agree && (mine_first || theirs.is_none()) {
                    mismatch += 1;
                    first_mismatch.get_or_insert((p.x, p.y));
                }
                if theirs.is_none() || !mine_first {
                    continue;
                }
                let b = code.brk(along(side));
                if b != Break::None {
                    g.breaks.insert(p, b);
                }
            }
        }
    }
    let mut sides = SideSet::NONE;
    for (k, side) in Side::ALL.into_iter().enumerate() {
        if open[k] > 0 && open[k] == live_on_side[k] {
            sides.insert(side);
        } else {
            off_grid += open[k];
        }
    }
    if !sides.is_empty() {
        g.border = Border::Open { sides };
    }
    if zoomorphs > 0 {
        losses.push(Loss::Unsupported(format!(
            "{zoomorphs} zoomorph side(s) (H/B) imported as closed turn-backs (zoomorph → Termination)"
        )));
    }
    if let Some((x, y)) = first_mismatch {
        losses.push(Loss::Approximate(format!(
            "{mismatch} shared side(s) disagree between neighbouring cells (first at Pivot ({x}, {y})); the west or \
             north cell wins"
        )));
    }
    if off_grid > 0 {
        losses.push(Loss::Approximate(format!(
            "{off_grid} perimeter side(s) connect off the grid on a side that is not wholly twisted; the closed \
             border turns them back"
        )));
    }
    if ragged > 0 {
        losses.push(Loss::Approximate(format!("{ragged} short row(s) padded with empty (masked) cells")));
    }
    g.validate().map_err(|e| ImportError::Invalid(e.to_string()))?;
    let mut assumptions = alloc::vec![
        "each ligature is one Grid cell, sides clockwise from the top: X crossing, I Wall-along, O Wall-across"
            .to_owned(),
        "over/under follows Knotwork's default chirality; the font's drawn weave is not read".to_owned(),
    ];
    if empty > 0 {
        assumptions.push(format!("{empty} OOOO cell(s) carry no strand and are imported as masked"));
    }
    if !sides.is_empty() {
        assumptions.push("a grid side twisted (X) in every cell is an open border side".to_owned());
    }
    if pua {
        assumptions.push(
            "Private Use cells decoded as U+E100 + 125·N + 25·E + 5·S + W with O 0, X 1, I 2, H 3, B 4, as the Knot \
             generator encodes them"
                .to_owned(),
        );
    }
    let mut doc = Document::new(Design::grid(g), Style::default());
    doc.meta.notes = Some("Imported from KNOTS Zoo font text".into());
    Ok(Imported { document: doc, report: ImportReport { source: "knots-zoo", losses, assumptions } })
}

fn clanbadge_sides(c: char) -> Option<&'static [Side]> {
    Some(match c {
        'q' => &[Side::N, Side::W],
        'w' => &[Side::N],
        'e' => &[Side::N, Side::E],
        'a' => &[Side::W],
        's' => &[],
        'd' => &[Side::E],
        'z' => &[Side::S, Side::W],
        'x' => &[Side::S],
        'c' => &[Side::S, Side::E],
        _ => return None,
    })
}

fn clanbadge(src: &str) -> Result<Imported, ImportError> {
    let mut lines: Vec<Vec<char>> =
        src.lines().map(|l| l.trim_end().chars().filter(|c| *c != '\u{feff}').collect()).collect();
    while lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    let lead = lines.iter().take_while(|l| l.is_empty()).count();
    lines.drain(..lead);
    let cols = lines.iter().map(Vec::len).max().unwrap_or(0);
    let (c32, r32) = size_check(cols, lines.len())?;
    let mut losses = Vec::new();
    let (mut unknown, mut first_unknown) = (0usize, None);
    let cell_sides = |c: Cell| -> Option<&'static [Side]> {
        let ch = lines[c.row as usize].get(c.col as usize).copied().unwrap_or(' ');
        if ch == ' ' || ch == '\t' { None } else { Some(clanbadge_sides(ch).unwrap_or(&[])) }
    };
    let mut g = GridSource::new(c32, r32);
    let mut bare_perimeter = 0usize;
    for row in 0..r32 {
        for col in 0..c32 {
            let c = Cell::new(col, row);
            let ch = lines[row as usize].get(col as usize).copied().unwrap_or(' ');
            let Some(sides) = cell_sides(c) else {
                g.masks.insert(c);
                continue;
            };
            if clanbadge_sides(ch).is_none() {
                unknown += 1;
                first_unknown.get_or_insert(ch);
            }
            for side in Side::ALL {
                let (p, n) = side_pivot(c, side, c32, r32);
                let has = sides.contains(&side);
                match n {
                    Some(n) if cell_sides(n).is_some() => {
                        if has {
                            g.breaks.insert(p, along(side));
                        }
                    }
                    _ => bare_perimeter += usize::from(!has),
                }
            }
        }
    }
    if let Some(ch) = first_unknown {
        losses.push(Loss::Unsupported(format!(
            "{unknown} glyph(s) outside the q w e / a s d / z x c block (first {ch:?}) imported as plain cells"
        )));
    }
    if bare_perimeter > 0 {
        losses.push(Loss::Approximate(format!(
            "{bare_perimeter} outer side(s) without a border piece (on the grid edge or next to an empty cell); \
             Knotwork turns strands back there"
        )));
    }
    g.validate().map_err(|e| ImportError::Invalid(e.to_string()))?;
    let assumptions = alloc::vec![
        "ClanBadge keymap: each key of the 3×3 block q w e / a s d / z x c is one cell with a Break along its \
         block position's outer sides; a space is an empty (masked) cell"
            .to_owned(),
        "coarse: the font's ~190 glyphs and its drawn over/under are not modelled; Knotwork's default chirality is used"
            .to_owned(),
    ];
    let mut doc = Document::new(Design::grid(g), Style::default());
    doc.meta.notes = Some("Imported from ClanBadge font text".into());
    Ok(Imported { document: doc, report: ImportReport { source: "clanbadge", losses, assumptions } })
}

/// Imports font-tile text with the given keymap.
pub(super) fn import(src: &str, keymap: Keymap) -> Result<Imported, ImportError> {
    if src.len() > limits::MAX_FILE {
        return Err(ImportError::Dimensions(format!("input larger than {} bytes", limits::MAX_FILE)));
    }
    match keymap {
        Keymap::KnotsZoo => knots_zoo(src),
        Keymap::ClanBadge => clanbadge(src),
    }
}
