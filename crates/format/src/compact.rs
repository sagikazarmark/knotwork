//! Compact code v1: a short, checksummed, Crockford-base32 text form of
//! a Grid Design's size, Breaks, border, Masks and Global flip. Lossy and never
//! canonical; [`knotwork_core::CompactModel`] and the `Design ↔ CompactModel` mapping
//! live in the core.
//!
//! Layout: `K` `1` cols(2) rows(2) flags(1) body(⌈n/3⌉) [border(1)] [mask(⌈cols·rows/5⌉)] check(2).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use knotwork_core::{Border, Break, Cell, CompactModel, Pivot, SideSet};

/// The Crockford base32 alphabet (no I, L, O, U).
pub const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Largest Grid side a v1 code carries.
pub const MAX_SIDE: u32 = 64;
/// Public editor for Compact links when no deployment-specific base is supplied.
pub const DEFAULT_SHARE_BASE: &str = "https://studio.knotwork.cc/";

const FLAG_GLOBAL_FLIP: u8 = 1;
const FLAG_MASK: u8 = 2;
const FLAG_BORDER: u8 = 4;

/// A Compact-code error. Indices are character positions in the text as given
/// (separators included), so a UI can highlight the offending character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompactError {
    /// The first character is not `K`.
    BadMagic,
    /// The version character is not `1`.
    UnsupportedVersion(char),
    /// A character outside the alphabet.
    BadChar {
        /// Position.
        index: usize,
        /// The character.
        ch: char,
    },
    /// The code has the wrong number of characters (separators excluded).
    BadLength {
        /// Expected length.
        expected: usize,
        /// Actual length.
        found: usize,
    },
    /// cols or rows outside 1..=64.
    SizeOutOfRange,
    /// Reserved flag bits are set.
    ReservedFlags,
    /// A body, border or mask character has an impossible value (body ≥ 27,
    /// non-zero padding or reserved bits).
    InvalidBody {
        /// Position.
        index: usize,
    },
    /// The checksum does not match.
    Checksum {
        /// Value computed from the text (10 bits).
        expected: u16,
        /// Value carried by the code.
        found: u16,
    },
    /// The model cannot be encoded, or the decoded Breaks/Masks are inconsistent.
    InvalidModel(String),
}

impl fmt::Display for CompactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompactError::BadMagic => f.write_str("not a Knotwork code (must start with K)"),
            CompactError::UnsupportedVersion(c) => write!(f, "unsupported code version {c:?}"),
            CompactError::BadChar { index, ch } => write!(f, "character {ch:?} at {index} is not allowed"),
            CompactError::BadLength { expected, found } => {
                write!(f, "code has {found} characters, expected {expected}")
            }
            CompactError::SizeOutOfRange => write!(f, "grid size outside 1..={MAX_SIDE}"),
            CompactError::ReservedFlags => f.write_str("reserved flag bits set"),
            CompactError::InvalidBody { index } => write!(f, "impossible value at character {index}"),
            CompactError::Checksum { .. } => f.write_str("checksum mismatch (a character was probably mistyped)"),
            CompactError::InvalidModel(m) => write!(f, "invalid grid: {m}"),
        }
    }
}

impl core::error::Error for CompactError {}

fn ch(v: u32) -> char {
    ALPHABET[v as usize] as char
}

fn value_of(c: u8) -> Option<u32> {
    ALPHABET.iter().position(|a| *a == c).map(|p| p as u32)
}

/// The inner Pivots of a `cols × rows` rectangle in row-major doubled coordinates.
fn inner_pivots(cols: u32, rows: u32) -> impl Iterator<Item = Pivot> {
    let (w, h) = (2 * cols as i32, 2 * rows as i32);
    (1..h).flat_map(move |y| (1..w).filter(move |x| (x + y) % 2 == 1).map(move |x| Pivot::new(x, y)))
}

fn checksum(ascii: &[u8]) -> u32 {
    crc32fast::hash(ascii) & 0x3FF
}

/// Encodes a Compact model.
pub fn encode(m: &CompactModel) -> Result<String, CompactError> {
    if !(1..=MAX_SIDE).contains(&m.cols) || !(1..=MAX_SIDE).contains(&m.rows) {
        return Err(CompactError::SizeOutOfRange);
    }
    let (w, h) = (2 * m.cols as i32, 2 * m.rows as i32);
    let mut states = alloc::collections::BTreeMap::new();
    for (p, b) in &m.breaks {
        if p.x <= 0 || p.y <= 0 || p.x >= w || p.y >= h || !p.has_pivot_parity() {
            return Err(CompactError::InvalidModel(alloc::format!(
                "Break at ({}, {}) is not an inner Pivot",
                p.x,
                p.y
            )));
        }
        if *b != Break::None {
            states.insert(*p, *b);
        }
    }
    for c in &m.masks {
        if c.col >= m.cols || c.row >= m.rows {
            return Err(CompactError::InvalidModel(alloc::format!("masked cell ({}, {}) outside", c.col, c.row)));
        }
    }
    let open = match m.border {
        Border::Closed => None,
        Border::Open { sides } => Some(sides.0 & 15),
    };
    let mut flags = 0u8;
    if m.global_flip {
        flags |= FLAG_GLOBAL_FLIP;
    }
    if !m.masks.is_empty() {
        flags |= FLAG_MASK;
    }
    if open.is_some() {
        flags |= FLAG_BORDER;
    }
    let mut s = String::from("K1");
    for v in [m.cols / 32, m.cols % 32, m.rows / 32, m.rows % 32, u32::from(flags)] {
        s.push(ch(v));
    }
    let trits: Vec<u32> = inner_pivots(m.cols, m.rows)
        .map(|p| match states.get(&p) {
            None | Some(Break::None) => 0,
            Some(Break::Horizontal) => 1,
            Some(Break::Vertical) => 2,
        })
        .collect();
    for g in trits.chunks(3) {
        let t = |i: usize| g.get(i).copied().unwrap_or(0);
        s.push(ch(t(0) * 9 + t(1) * 3 + t(2)));
    }
    if let Some(bits) = open {
        s.push(ch(u32::from(bits)));
    }
    if !m.masks.is_empty() {
        let masked: alloc::collections::BTreeSet<Cell> = m.masks.iter().copied().collect();
        let cells: Vec<bool> =
            (0..m.rows).flat_map(|r| (0..m.cols).map(move |c| Cell::new(c, r))).map(|c| masked.contains(&c)).collect();
        for g in cells.chunks(5) {
            let v = (0..5).fold(0u32, |acc, i| (acc << 1) | u32::from(g.get(i).copied().unwrap_or(false)));
            s.push(ch(v));
        }
    }
    let c = checksum(s.as_bytes());
    s.push(ch(c >> 5));
    s.push(ch(c & 31));
    Ok(s)
}

/// Decodes a Compact code. Case-insensitive; `i`/`l` read as `1`, `o` as `0`;
/// hyphens and whitespace are ignored.
pub fn decode(text: &str) -> Result<CompactModel, CompactError> {
    // Normalise, remembering the original character index of every kept character.
    let mut norm: Vec<u8> = Vec::with_capacity(text.len());
    let mut at: Vec<usize> = Vec::with_capacity(text.len());
    for (index, c) in text.chars().enumerate() {
        if c == '-' || c.is_whitespace() {
            continue;
        }
        let u = match c.to_ascii_uppercase() {
            'I' | 'L' => '1',
            'O' => '0',
            u => u,
        };
        if !u.is_ascii() || value_of(u as u8).is_none() {
            return Err(CompactError::BadChar { index, ch: c });
        }
        norm.push(u as u8);
        at.push(index);
    }
    let v = |i: usize| value_of(norm[i]).unwrap_or(0);
    if norm.first() != Some(&b'K') {
        return Err(CompactError::BadMagic);
    }
    match norm.get(1) {
        Some(b'1') => {}
        Some(c) => return Err(CompactError::UnsupportedVersion(*c as char)),
        None => return Err(CompactError::BadLength { expected: 9, found: norm.len() }),
    }
    if norm.len() < 9 {
        return Err(CompactError::BadLength { expected: 9, found: norm.len() });
    }
    let cols = v(2) * 32 + v(3);
    let rows = v(4) * 32 + v(5);
    if !(1..=MAX_SIDE).contains(&cols) || !(1..=MAX_SIDE).contains(&rows) {
        return Err(CompactError::SizeOutOfRange);
    }
    let flags = v(6) as u8;
    if flags & !(FLAG_GLOBAL_FLIP | FLAG_MASK | FLAG_BORDER) != 0 {
        return Err(CompactError::ReservedFlags);
    }
    let n = (2 * cols * rows - cols - rows) as usize;
    let body_len = n.div_ceil(3);
    let has_border = flags & FLAG_BORDER != 0;
    let has_mask = flags & FLAG_MASK != 0;
    let cells = (cols * rows) as usize;
    let mask_len = if has_mask { cells.div_ceil(5) } else { 0 };
    let expected = 7 + body_len + usize::from(has_border) + mask_len + 2;
    if norm.len() != expected {
        return Err(CompactError::BadLength { expected, found: norm.len() });
    }
    // Body.
    let mut trits = Vec::with_capacity(body_len * 3);
    for i in 0..body_len {
        let x = v(7 + i);
        if x >= 27 {
            return Err(CompactError::InvalidBody { index: at[7 + i] });
        }
        trits.extend([x / 9, (x / 3) % 3, x % 3]);
    }
    if trits[n..].iter().any(|t| *t != 0) {
        return Err(CompactError::InvalidBody { index: at[7 + body_len - 1] });
    }
    let mut pos = 7 + body_len;
    let border = if has_border {
        let b = v(pos);
        if b >= 16 {
            return Err(CompactError::InvalidBody { index: at[pos] });
        }
        pos += 1;
        Border::Open { sides: SideSet(b as u8) }
    } else {
        Border::Closed
    };
    let mut masks = Vec::new();
    if has_mask {
        for i in 0..mask_len {
            let x = v(pos + i);
            for b in 0..5 {
                let cell = i * 5 + b;
                let set = (x >> (4 - b)) & 1 == 1;
                if cell >= cells {
                    if set {
                        return Err(CompactError::InvalidBody { index: at[pos + i] });
                    }
                } else if set {
                    masks.push(Cell::new(cell as u32 % cols, cell as u32 / cols));
                }
            }
        }
        pos += mask_len;
    }
    let found = (v(pos) << 5 | v(pos + 1)) as u16;
    let computed = checksum(&norm[..pos]) as u16;
    if found != computed {
        return Err(CompactError::Checksum { expected: computed, found });
    }
    let breaks: Vec<(Pivot, Break)> = inner_pivots(cols, rows)
        .zip(trits)
        .filter_map(|(p, t)| match t {
            1 => Some((p, Break::Horizontal)),
            2 => Some((p, Break::Vertical)),
            _ => None,
        })
        .collect();
    // A text codec only: semantic checks belong to `Design::from_compact` (Breaks next to
    // masked cells are valid there: stored but inactive).
    Ok(CompactModel { cols, rows, border, global_flip: flags & FLAG_GLOBAL_FLIP != 0, breaks, masks })
}

/// A share link: `base + "#k=" + code` (the fragment never reaches a server).
pub fn url(code: &str, base: &str) -> String {
    let mut s = String::with_capacity(base.len() + code.len() + 3);
    s.push_str(base);
    s.push_str("#k=");
    s.push_str(code);
    s
}

/// The code carried by a share link (`…#k=<code>`, possibly among other
/// `&`-separated fragment parameters).
pub fn from_url(url: &str) -> Option<&str> {
    let (_, frag) = url.split_once('#')?;
    frag.split('&').find_map(|kv| kv.strip_prefix("k=")).filter(|c| !c.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pivot_count() {
        for (c, r) in [(1, 1), (2, 3), (8, 8), (64, 64)] {
            assert_eq!(inner_pivots(c, r).count() as u32, 2 * c * r - c - r);
        }
    }

    #[test]
    fn url_forms() {
        assert_eq!(url("K10203000093", "https://studio.knotwork.cc/"), "https://studio.knotwork.cc/#k=K10203000093");
        assert_eq!(from_url("https://studio.knotwork.cc/#k=K10203000093"), Some("K10203000093"));
        assert_eq!(from_url("https://studio.knotwork.cc/#view=x&k=K1"), Some("K1"));
        assert_eq!(from_url("https://studio.knotwork.cc/"), None);
    }
}
