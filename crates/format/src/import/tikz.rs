//! TikZ `celtic` library (Andrew Stacey, CTAN `celtic` 1.1, LPPL; read from
//! `celtic.dtx` and `celtic_doc.tex`).
//!
//! `\CelticDrawPath{<keys>}` traces Strands diagonally through the points `(x, y)`,
//! `0 ≤ x ≤ W`, `0 ≤ y ≤ H` (TikZ y grows upwards), bouncing off the rectangle and
//! off *walls* placed at crossing points (`x + y` odd): `|` a vertical wall from
//! `(x, y−1)` to `(x, y+1)`, `-` a horizontal one. That lattice is Knotwork's doubled
//! coordinates with `W = 2·cols`, `H = 2·rows` and `y_knot = H − y`, so a wall is a
//! Break of the same orientation at Pivot `(x, H − y)`.
//!
//! Over/under: the tracer starts every path at a free crossing *under*, heading
//! `(dx, +1)` with `dx = +1` for odd `x` and `−1` for even `x` (negated by `flip`).
//! Seen on the page, the `/` diagonal is therefore over at even `x` — the opposite
//! of Knotwork's default (`\` over at even `x`), so an unflipped TikZ knot is a Design
//! with Global flip on, and `flip` turns it off.
//!
//! `ignore crossings` removes points from the tracer's *start* set: a Strand all of
//! whose under-crossings are ignored is not drawn. Knotwork has no hidden Strands; a
//! Grid cell whose interior side Pivots are all ignored becomes a Mask, which is
//! exact when the ignored region is fenced by walls along its boundary (the shape
//! [`crate::export::tikz_celtic`] writes) and approximate otherwise.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use knotwork_core::{Break, Cell, Design, GridSource, Pivot};
use knotwork_geom::Style;

use super::{ImportError, ImportReport, Imported, Loss};
use crate::{Document, limits};

/// The control sequence of the library's one command.
const COMMAND: &str = "\\CelticDrawPath";

/// Most points a single range may expand to before it is clipped to the rectangle.
const MAX_RANGE: i64 = 4 * limits::MAX_GRID as i64 + 8;

fn syntax(message: impl Into<String>) -> ImportError {
    ImportError::Syntax { line: 0, col: 0, message: message.into() }
}

/// Removes TeX comments (`%` to the end of the line, unless escaped).
fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.lines() {
        let mut escaped = false;
        let mut end = line.len();
        for (i, c) in line.char_indices() {
            if c == '%' && !escaped {
                end = i;
                break;
            }
            escaped = c == '\\' && !escaped;
        }
        out.push_str(&line[..end]);
        out.push('\n');
    }
    out
}

/// The text inside a balanced group starting at `s[0]` (`open`), and what follows.
fn group(s: &str, open: char, close: char) -> Result<(&str, &str), ImportError> {
    let mut depth = 0usize;
    for (i, c) in s.char_indices() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Ok((&s[open.len_utf8()..i], &s[i + close.len_utf8()..]));
            }
        }
    }
    Err(syntax(format!("unbalanced {open}…{close}")))
}

/// Splits at `sep` outside braces.
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0usize, 0);
    for (i, c) in s.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// Trims and removes one pair of braces around the whole value.
fn unbrace(s: &str) -> &str {
    let t = s.trim();
    if t.starts_with('{')
        && let Ok((inner, rest)) = group(t, '{', '}')
        && rest.trim().is_empty()
    {
        return inner.trim();
    }
    t
}

/// The key list of the first `\CelticDrawPath`, or the whole text as a bare key
/// list, and the number of further commands.
fn key_list(src: &str) -> Result<(String, usize), ImportError> {
    let Some(i) = src.find(COMMAND) else {
        return Ok((src.to_owned(), 0));
    };
    let further = src[i + COMMAND.len()..].matches(COMMAND).count();
    let mut rest = src[i + COMMAND.len()..].trim_start();
    let mut keys = String::new();
    // The library takes one mandatory `{keys}`; a `[keys]` optional form (as some
    // documents write it) is accepted too.
    if rest.starts_with('[') {
        let (inner, after) = group(rest, '[', ']')?;
        keys.push_str(inner);
        rest = after.trim_start();
    }
    if rest.starts_with('{') {
        let (inner, _) = group(rest, '{', '}')?;
        if !keys.is_empty() && !inner.trim().is_empty() {
            keys.push(',');
        }
        keys.push_str(inner);
    } else if keys.is_empty() {
        return Err(syntax("\\CelticDrawPath must be followed by {keys}"));
    }
    Ok((keys, further))
}

/// Evaluates an integer expression as `\int_eval:n` does (`+ - * /` and
/// parentheses; `/` rounds half away from zero).
fn int_expr(s: &str) -> Result<i64, ImportError> {
    struct P<'a> {
        b: &'a [u8],
        i: usize,
        depth: usize,
    }
    impl P<'_> {
        fn ws(&mut self) {
            while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
        }
        fn peek(&mut self) -> Option<u8> {
            self.ws();
            self.b.get(self.i).copied()
        }
        fn expr(&mut self) -> Option<i64> {
            let mut v = self.term()?;
            while let Some(op @ (b'+' | b'-')) = self.peek() {
                self.i += 1;
                let r = self.term()?;
                v = if op == b'+' { v.checked_add(r)? } else { v.checked_sub(r)? };
            }
            Some(v)
        }
        fn term(&mut self) -> Option<i64> {
            let mut v = self.unary()?;
            while let Some(op @ (b'*' | b'/')) = self.peek() {
                self.i += 1;
                let r = self.unary()?;
                v = if op == b'*' {
                    v.checked_mul(r)?
                } else {
                    if r == 0 {
                        return None;
                    }
                    let (q, rem) = (v / r, v % r);
                    if 2 * rem.abs() >= r.abs() { q + if (v < 0) == (r < 0) { 1 } else { -1 } } else { q }
                };
            }
            Some(v)
        }
        fn unary(&mut self) -> Option<i64> {
            self.depth += 1;
            if self.depth > 64 {
                return None;
            }
            let v = match self.peek()? {
                b'-' => {
                    self.i += 1;
                    self.unary()?.checked_neg()
                }
                b'+' => {
                    self.i += 1;
                    self.unary()
                }
                b'(' => {
                    self.i += 1;
                    let v = self.expr()?;
                    (self.peek()? == b')').then(|| self.i += 1)?;
                    Some(v)
                }
                c if c.is_ascii_digit() => {
                    let start = self.i;
                    while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                        self.i += 1;
                    }
                    core::str::from_utf8(&self.b[start..self.i]).ok()?.parse().ok()
                }
                _ => None,
            };
            self.depth -= 1;
            v
        }
    }
    let t = unbrace(s);
    let mut p = P { b: t.as_bytes(), i: 0, depth: 0 };
    match p.expr() {
        Some(v) if p.peek().is_none() && v.unsigned_abs() <= 1 << 40 => Ok(v),
        _ => Err(syntax(format!("{t:?} is not an integer"))),
    }
}

/// A coordinate: an integer, or a range `a:b` stepping by 2 from `a` to at most `b`.
/// Values are clipped to `lo..=hi` (anything outside the rectangle is never used).
fn coords(s: &str, lo: i64, hi: i64) -> Result<Vec<i64>, ImportError> {
    let s = unbrace(s);
    match s.split_once(':') {
        None => Ok(vec![int_expr(s)?]),
        Some((a, b)) => {
            let (a, b) = (int_expr(a)?, int_expr(b)?);
            let mut start = a;
            if start < lo {
                start += (lo - start + 1) / 2 * 2;
            }
            let end = b.min(hi);
            let n = if end < start { 0 } else { (end - start) / 2 + 1 };
            Ok((0..n.min(MAX_RANGE)).map(|k| start + 2 * k).collect())
        }
    }
}

/// Most point settings a specification may expand to (ranges × reflections).
const MAX_SETTINGS: usize = 1 << 25;

/// The crossing points of a `W × H` rectangle, densely: walls and ignore marks.
struct Spec {
    w: i64,
    h: i64,
    flip: bool,
    /// Per point `(x, y)` at `y·(W+1) + x`: bits 0–1 the wall (0 none, 1 `-`, 2 `|`;
    /// the last setting wins), bit 2 ignored.
    points: Vec<u8>,
    walls_outside: usize,
    ignored_outside: usize,
    settings: usize,
    odd_types: usize,
    losses: Vec<Loss>,
}

const IGNORED: u8 = 4;

impl Spec {
    fn new(w: i64, h: i64) -> Spec {
        Spec {
            w,
            h,
            flip: false,
            points: vec![0; ((w + 1) * (h + 1)) as usize],
            walls_outside: 0,
            ignored_outside: 0,
            settings: 0,
            odd_types: 0,
            losses: Vec::new(),
        }
    }

    fn at(&self, x: i64, y: i64) -> u8 {
        self.points[(y * (self.w + 1) + x) as usize]
    }

    fn set(&mut self, x: i64, y: i64, ty: Option<bool>) {
        if !(0..=self.w).contains(&x) || !(0..=self.h).contains(&y) {
            match ty {
                Some(_) => self.walls_outside += 1,
                None => self.ignored_outside += 1,
            }
            return;
        }
        let i = (y * (self.w + 1) + x) as usize;
        self.points[i] = match ty {
            Some(vertical) => (self.points[i] & IGNORED) | if vertical { 2 } else { 1 },
            None => self.points[i] | IGNORED,
        };
    }

    /// One `x,y[,type]` entry, with the four reflections when `symmetric`.
    fn entry(&mut self, e: &str, with_type: bool, symmetric: bool) -> Result<(), ImportError> {
        let parts = split_top(e, ',');
        let (xs, ys, ty) = match (with_type, parts.as_slice()) {
            (true, [x, y, t @ ..]) if !t.is_empty() => (*x, *y, Some(t.join(","))),
            (false, [x, y]) => (*x, *y, None),
            _ => {
                let want = if with_type { "x,y,type" } else { "x,y" };
                return Err(syntax(format!("{:?} is not {want}", e.trim())));
            }
        };
        // An empty type marks the point as ignored, as in the library.
        let ty = match ty.as_deref().map(str::trim) {
            None | Some("") => None,
            Some("|") => Some(true),
            Some("-") => Some(false),
            Some(_) => {
                self.odd_types += 1;
                Some(false)
            }
        };
        // Range values beyond the rectangle's frame are never used; clip them.
        let xs = coords(xs, -1, self.w + 1)?;
        let ys = coords(ys, -1, self.h + 1)?;
        self.settings += xs.len() * ys.len() * if symmetric { 4 } else { 1 };
        if self.settings > MAX_SETTINGS {
            return Err(ImportError::Dimensions(format!(
                "the crossing lists expand to more than {MAX_SETTINGS} points"
            )));
        }
        let (w, h) = (self.w, self.h);
        for &x in &xs {
            for &y in &ys {
                self.set(x, y, ty);
                if symmetric {
                    self.set(w - x, y, ty);
                    self.set(x, h - y, ty);
                    self.set(w - x, h - y, ty);
                }
            }
        }
        Ok(())
    }

    fn list(&mut self, value: &str, with_type: bool, symmetric: bool) -> Result<(), ImportError> {
        for e in split_top(unbrace(value), ';') {
            if !e.trim().is_empty() {
                self.entry(e, with_type, symmetric)?;
            }
        }
        Ok(())
    }
}

/// `key = value` pairs, keys normalised (`max~steps`, `max  steps` → `max steps`).
fn pairs(keys: &str) -> Vec<(String, &str)> {
    split_top(keys, ',')
        .into_iter()
        .filter(|kv| !kv.trim().is_empty())
        .map(|kv| {
            let (k, v) = match split_top(kv, '=').as_slice() {
                [k] => (*k, ""),
                [k, ..] => (*k, &kv[k.len() + 1..]),
                [] => ("", ""),
            };
            let k = k.replace('~', " ");
            (k.split_whitespace().collect::<Vec<_>>().join(" "), v)
        })
        .collect()
}

/// Imports a TikZ `celtic` specification: a `\CelticDrawPath{…}` command (the first
/// one in the text; a surrounding `tikzpicture` or document is fine) or a bare key
/// list.
pub(super) fn import(src: &str) -> Result<Imported, ImportError> {
    if src.len() > limits::MAX_FILE {
        return Err(ImportError::Dimensions(format!("input larger than {} bytes", limits::MAX_FILE)));
    }
    let text = strip_comments(src);
    let (keys, further) = key_list(&text)?;
    let pairs = pairs(&keys);
    // The library processes the size keys first, then the rest in order.
    let (mut w, mut h) = (None, None);
    for (k, v) in &pairs {
        match k.as_str() {
            "size" => match split_top(unbrace(v), ',').as_slice() {
                [a, b] => {
                    w = Some(int_expr(a)?);
                    h = Some(int_expr(b)?);
                }
                _ => return Err(syntax(format!("size={{{}}} is not {{W,H}}", unbrace(v)))),
            },
            "width" => w = Some(int_expr(v)?),
            "height" => h = Some(int_expr(v)?),
            _ => {}
        }
    }
    let w = w.ok_or(ImportError::Missing("size"))?;
    let h = h.ok_or(ImportError::Missing("size"))?;
    let max = 2 * i64::from(limits::MAX_GRID);
    if w <= 0 || h <= 0 || w > max || h > max {
        return Err(ImportError::Dimensions(format!("size {{{w},{h}}} outside 2..={max} (crossings)")));
    }
    if w % 2 != 0 || h % 2 != 0 {
        return Err(ImportError::OddSize { width: w, height: h });
    }
    let mut s = Spec::new(w, h);
    for (k, v) in &pairs {
        match k.as_str() {
            "size" | "width" | "height" | "" => {}
            "crossings" => s.list(v, true, false)?,
            "symmetric crossings" => s.list(v, true, true)?,
            "ignore crossings" => s.list(v, false, false)?,
            "ignore symmetric crossings" => s.list(v, false, true)?,
            "flip" => s.flip = true,
            "style" => s.losses.push(Loss::Style("style={…} (TikZ styles are not imported)".into())),
            "max steps" | "at" | "inner clip" | "outer clip" => s.losses.push(Loss::Ignored(format!("key {k:?}"))),
            _ => s.losses.push(Loss::Ignored(format!("unknown key {k:?}"))),
        }
    }
    build(s, further)
}

fn build(mut s: Spec, further: usize) -> Result<Imported, ImportError> {
    let (w, h) = (s.w, s.h);
    let (cols, rows) = ((w / 2) as u32, (h / 2) as u32);
    let mut g = GridSource::new(cols, rows);
    let mut assumptions = vec![
        "TikZ y grows upwards: the point (x, y) is the Pivot (x, H − y)".to_owned(),
        "the library's tracer puts '/' over at even x, Knotwork puts '\\' over: Global flip is on unless the spec says flip"
            .to_owned(),
    ];
    let interior = |x: i64, y: i64| (x + y).rem_euclid(2) == 1 && 0 < x && x < w && 0 < y && y < h;
    let mut ignored = BTreeSet::new();
    for y in 0..=h {
        for x in 0..=w {
            let v = s.at(x, y);
            let (wall, ign) = (v & 3, v & IGNORED != 0);
            let yk = h - y;
            if !interior(x, yk) {
                s.walls_outside += usize::from(wall != 0);
                s.ignored_outside += usize::from(ign);
                continue;
            }
            let p = Pivot::new(x as i32, yk as i32);
            if wall != 0 {
                g.breaks.insert(p, if wall == 2 { Break::Vertical } else { Break::Horizontal });
            }
            if ign {
                ignored.insert(p);
            }
        }
    }
    let inner = |p: &Pivot| 0 < p.x && i64::from(p.x) < w && 0 < p.y && i64::from(p.y) < h;
    for row in 0..rows {
        for col in 0..cols {
            let c = Cell::new(col, row);
            let mut sides = c.pivots().into_iter().filter(inner).peekable();
            if sides.peek().is_some() && sides.all(|p| ignored.contains(&p)) {
                g.masks.insert(c);
            }
        }
    }
    // Pivots between a masked and a live cell: a wall along the cell side is what a
    // Mask boundary does anyway (dropped); anything else lets TikZ Strands cross.
    let mut leaky = 0usize;
    let mut used = BTreeSet::new();
    for c in g.masks.clone() {
        let pivots = c.pivots();
        let (x, y) = c.centre();
        let neighbours = [(x + 2, y), (x, y - 2), (x - 2, y), (x, y + 2)];
        for (p, (nx, ny)) in pivots.into_iter().zip(neighbours) {
            if !inner(&p) {
                continue;
            }
            used.insert(p);
            let n = Cell::new(((nx - 1) / 2) as u32, ((ny - 1) / 2) as u32);
            if g.masks.contains(&n) {
                continue;
            }
            let along = if p.joins_horizontal_neighbours() { Break::Vertical } else { Break::Horizontal };
            if g.break_at(p) == along {
                g.breaks.remove(&p);
            } else {
                leaky += 1;
            }
        }
    }
    let unenclosed = ignored.iter().filter(|p| !used.contains(*p)).count();
    if !g.masks.is_empty() {
        assumptions
            .push(format!("{} cell(s) whose side crossings are all ignored are imported as masked", g.masks.len()));
    }
    if leaky > 0 {
        s.losses.push(Loss::Approximate(format!(
            "{leaky} ignored crossing(s) on a masked region's edge are not walls: TikZ Strands cross there, Knotwork's \
             turn back"
        )));
    }
    if unenclosed > 0 {
        s.losses.push(Loss::Approximate(format!(
            "{unenclosed} ignored crossing(s) do not cover a whole cell; TikZ hides a Strand only when all of its \
             crossings are ignored, which a Design cannot express"
        )));
    }
    if s.walls_outside > 0 {
        s.losses.push(Loss::Ignored(format!(
            "{} wall(s) on the rectangle's edge, outside it or at an even-parity point",
            s.walls_outside
        )));
    }
    if s.ignored_outside > 0 {
        s.losses.push(Loss::Ignored(format!(
            "{} ignored point(s) on the rectangle's edge, outside it or at an even-parity point",
            s.ignored_outside
        )));
    }
    if s.odd_types > 0 {
        s.losses.push(Loss::Approximate(format!(
            "{} crossing type(s) other than '|' or '-' read as '-', as the library does",
            s.odd_types
        )));
    }
    if further > 0 {
        s.losses
            .push(Loss::Ignored(format!("{further} further \\CelticDrawPath command(s); the first one is imported")));
    }
    g.validate().map_err(|e| ImportError::Invalid(e.to_string()))?;
    let mut design = Design::grid(g);
    design.global_flip = !s.flip;
    let mut doc = Document::new(design, Style::default());
    doc.meta.notes = Some("Imported from a TikZ celtic specification (\\CelticDrawPath)".into());
    Ok(Imported { document: doc, report: ImportReport { source: "tikz-celtic", losses: s.losses, assumptions } })
}
