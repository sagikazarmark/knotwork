//! Fixed-precision number and path formatting shared by every output that is
//! hashed or compared byte-for-byte.

use alloc::string::String;

use kurbo::{BezPath, PathEl, Point, Vec2};

/// Formats `v` with at most `decimals` decimals, rounding half away from zero,
/// trimming trailing zeros and the point, mapping `-0` to `0`, never using an
/// exponent. Pure integer arithmetic after one rounding, so it is identical on
/// every target.
pub fn format_number(v: f64, decimals: u8) -> String {
    let mut s = String::new();
    push_number(&mut s, v, decimals);
    s
}

fn push_number(out: &mut String, v: f64, decimals: u8) {
    if !v.is_finite() {
        out.push('0');
        return;
    }
    let scale = 10u64.pow(u32::from(decimals.min(9)));
    let scaled = libm::round(libm::fabs(v) * scale as f64);
    if scaled == 0.0 {
        out.push('0');
        return;
    }
    let n = scaled as u64;
    if v < 0.0 {
        out.push('-');
    }
    let int = n / scale;
    let mut frac = n % scale;
    push_digits(out, int, 1);
    if frac != 0 {
        let mut digits = u32::from(decimals.min(9));
        while frac.is_multiple_of(10) {
            frac /= 10;
            digits -= 1;
        }
        out.push('.');
        push_digits(out, frac, digits as usize);
    }
}

/// Appends `n` in decimal, zero-padded to at least `width` digits (what
/// `write!(out, "{n:0width$}")` writes, without the formatting machinery).
fn push_digits(out: &mut String, mut n: u64, width: usize) {
    let mut buf = [b'0'; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let start = i.min(buf.len().saturating_sub(width));
    out.extend(buf[start..].iter().map(|b| char::from(*b)));
}

fn push_point(out: &mut String, p: Point, offset: Vec2, decimals: u8) {
    push_number(out, p.x + offset.x, decimals);
    out.push(' ');
    push_number(out, p.y + offset.y, decimals);
}

/// Appends absolute SVG path data for `path`, translated by `offset`, with explicit
/// `M L Q C Z` commands and single-space separators.
pub fn write_path_data(out: &mut String, path: &BezPath, offset: Vec2, decimals: u8) {
    write_path_elements(out, path.elements(), offset, decimals);
}

/// [`write_path_data`] for a run of path elements, which need not start with a
/// move: formatting a path's elements in consecutive runs, joined by single
/// spaces, gives exactly its path data (so long paths can be formatted a slice
/// at a time).
pub fn write_path_elements(out: &mut String, elements: &[PathEl], offset: Vec2, decimals: u8) {
    let mut first = true;
    for el in elements {
        if !first {
            out.push(' ');
        }
        first = false;
        match *el {
            PathEl::MoveTo(p) => {
                out.push_str("M ");
                push_point(out, p, offset, decimals);
            }
            PathEl::LineTo(p) => {
                out.push_str("L ");
                push_point(out, p, offset, decimals);
            }
            PathEl::QuadTo(a, b) => {
                out.push_str("Q ");
                push_point(out, a, offset, decimals);
                out.push(' ');
                push_point(out, b, offset, decimals);
            }
            PathEl::CurveTo(a, b, c) => {
                out.push_str("C ");
                push_point(out, a, offset, decimals);
                out.push(' ');
                push_point(out, b, offset, decimals);
                out.push(' ');
                push_point(out, c, offset, decimals);
            }
            PathEl::ClosePath => out.push('Z'),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(format_number(0.0, 3), "0");
        assert_eq!(format_number(-0.0004, 3), "0");
        assert_eq!(format_number(1.0, 3), "1");
        assert_eq!(format_number(1.2345, 3), "1.235");
        assert_eq!(format_number(-1.2, 3), "-1.2");
        assert_eq!(format_number(10.05, 3), "10.05");
        assert_eq!(format_number(1e7, 3), "10000000");
        assert_eq!(format_number(0.0005, 3), "0.001");
    }

    #[test]
    fn digits_match_std_formatting() {
        use core::fmt::Write;
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        for _ in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let n = x >> (x % 64);
            for width in [1, 3, 9] {
                let (mut a, mut b) = (String::new(), String::new());
                push_digits(&mut a, n, width);
                let _ = write!(b, "{n:0width$}");
                assert_eq!(a, b);
            }
        }
    }

    #[test]
    fn path() {
        let mut p = BezPath::new();
        p.move_to((0.0, 0.0));
        p.line_to((1.5, 2.0));
        p.curve_to((1.0, 1.0), (2.0, 2.0), (3.0, 3.0));
        p.close_path();
        let mut s = String::new();
        write_path_data(&mut s, &p, Vec2::new(1.0, 0.0), 3);
        assert_eq!(s, "M 1 0 L 2.5 2 C 2 1 3 2 4 3 Z");
    }
}
