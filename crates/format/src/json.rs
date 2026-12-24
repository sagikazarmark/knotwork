//! The deterministic JSON emitter.
//!
//! `serde_json` parses; this module writes. Object keys are emitted in the order
//! they appear in the [`Value`] (the DTO layer inserts known keys in declaration
//! order, then preserved unknown keys sorted bytewise), so the emitter itself never
//! reorders anything.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use serde_json::Value;

use crate::Error;

/// Whitespace layout of written JSON. Both layouts are deterministic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Layout {
    /// No whitespace at all, no trailing newline (checksums, embedding).
    Canonical,
    /// Diff-friendly: 2-space indent, objects multi-line, scalar-only arrays on one
    /// line, LF line ends, one trailing LF (files).
    #[default]
    Pretty,
}

/// Largest magnitude a non-integer number may have.
const MAX_FLOAT: f64 = 1e15;

/// Writes any JSON value with the canonical number and string rules.
///
/// Errors on non-finite numbers and on floats of magnitude ≥ 1e15.
pub fn write_value(value: &Value, layout: Layout) -> Result<Vec<u8>, Error> {
    let mut out = String::new();
    emit(&mut out, value, layout, 0)?;
    if layout == Layout::Pretty {
        out.push('\n');
    }
    Ok(out.into_bytes())
}

fn is_scalar(v: &Value) -> bool {
    !matches!(v, Value::Array(_) | Value::Object(_))
}

fn indent(out: &mut String, n: usize) {
    for _ in 0..n {
        out.push_str("  ");
    }
}

fn emit(out: &mut String, v: &Value, layout: Layout, depth: usize) -> Result<(), Error> {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                let _ = write!(out, "{u}");
            } else if let Some(i) = n.as_i64() {
                let _ = write!(out, "{i}");
            } else {
                let f = n.as_f64().ok_or_else(|| Error::Write("unrepresentable number".into()))?;
                out.push_str(&format_f64(f)?);
            }
        }
        Value::String(s) => write_string(out, s),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
            } else if layout == Layout::Canonical {
                out.push('[');
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    emit(out, it, layout, depth + 1)?;
                }
                out.push(']');
            } else if items.iter().all(is_scalar) {
                out.push('[');
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    emit(out, it, layout, depth + 1)?;
                }
                out.push(']');
            } else {
                out.push_str("[\n");
                for (i, it) in items.iter().enumerate() {
                    indent(out, depth + 1);
                    emit(out, it, layout, depth + 1)?;
                    if i + 1 < items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                indent(out, depth);
                out.push(']');
            }
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
            } else if layout == Layout::Canonical {
                out.push('{');
                for (i, (k, val)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(out, k);
                    out.push(':');
                    emit(out, val, layout, depth + 1)?;
                }
                out.push('}');
            } else {
                out.push_str("{\n");
                let n = map.len();
                for (i, (k, val)) in map.iter().enumerate() {
                    indent(out, depth + 1);
                    write_string(out, k);
                    out.push_str(": ");
                    emit(out, val, layout, depth + 1)?;
                    if i + 1 < n {
                        out.push(',');
                    }
                    out.push('\n');
                }
                indent(out, depth);
                out.push('}');
            }
        }
    }
    Ok(())
}

/// Escapes only `"`, `\` and U+0000–U+001F; everything else is emitted raw.
fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A decimal number `0.d₁d₂… × 10^point` with no leading or trailing zero digits.
struct Decimal {
    neg: bool,
    digits: Vec<u8>,
    point: i32,
}

impl Decimal {
    /// Parses `ryu` output (`"1.5"`, `"1e-7"`, `"1.5e20"`, `"-0.0"`).
    fn from_ryu(s: &str) -> Decimal {
        let (neg, s) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };
        let (mant, exp) = match s.split_once(['e', 'E']) {
            Some((m, e)) => (m, e.parse::<i32>().unwrap_or(0)),
            None => (s, 0),
        };
        let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
        let mut digits: Vec<u8> = int.bytes().chain(frac.bytes()).map(|b| b - b'0').collect();
        let mut point = int.len() as i32 + exp;
        while digits.first() == Some(&0) {
            digits.remove(0);
            point -= 1;
        }
        while digits.last() == Some(&0) {
            digits.pop();
        }
        if digits.is_empty() {
            point = 0;
        }
        Decimal { neg, digits, point }
    }

    /// Rounds half-to-even to `places` fractional digits.
    fn round(&mut self, places: i32) {
        let keep = self.point + places;
        if (self.digits.len() as i32) <= keep {
            return;
        }
        if keep < 0 {
            self.digits.clear();
            self.point = 0;
            return;
        }
        let keep = keep as usize;
        let rest = &self.digits[keep..];
        let first = rest[0];
        let up = match first.cmp(&5) {
            core::cmp::Ordering::Greater => true,
            core::cmp::Ordering::Less => false,
            core::cmp::Ordering::Equal => {
                rest[1..].iter().any(|d| *d != 0) || (keep > 0 && self.digits[keep - 1] % 2 == 1)
            }
        };
        self.digits.truncate(keep);
        if up {
            let mut i = keep;
            loop {
                if i == 0 {
                    self.digits.insert(0, 1);
                    self.point += 1;
                    break;
                }
                i -= 1;
                if self.digits[i] == 9 {
                    self.digits[i] = 0;
                } else {
                    self.digits[i] += 1;
                    break;
                }
            }
        }
        while self.digits.last() == Some(&0) {
            self.digits.pop();
        }
        if self.digits.is_empty() {
            self.point = 0;
        }
    }

    fn render_plain(&self) -> String {
        if self.digits.is_empty() {
            return String::from("0");
        }
        let mut s = String::new();
        if self.neg {
            s.push('-');
        }
        let len = self.digits.len() as i32;
        let d = |s: &mut String, ds: &[u8]| ds.iter().for_each(|x| s.push((b'0' + x) as char));
        if self.point <= 0 {
            s.push_str("0.");
            for _ in 0..-self.point {
                s.push('0');
            }
            d(&mut s, &self.digits);
        } else if self.point >= len {
            d(&mut s, &self.digits);
            for _ in 0..self.point - len {
                s.push('0');
            }
        } else {
            let p = self.point as usize;
            d(&mut s, &self.digits[..p]);
            s.push('.');
            d(&mut s, &self.digits[p..]);
        }
        s
    }
}

/// Formats a float: round half-to-even to 6 decimals (on the shortest
/// decimal representation), then the shortest round-trip form of the result, never
/// in exponent form; integral values have no decimal point; `-0` is `0`.
pub fn format_f64(f: f64) -> Result<String, Error> {
    if !f.is_finite() {
        return Err(Error::Write(alloc::format!("non-finite number {f}")));
    }
    if f.abs() >= MAX_FLOAT {
        return Err(Error::Write(alloc::format!("number {f} out of range (|x| < 1e15)")));
    }
    let mut buf = ryu::Buffer::new();
    let mut dec = Decimal::from_ryu(buf.format_finite(f));
    dec.round(6);
    let rounded = dec.render_plain();
    // Second pass: the shortest form of the rounded value (it may need fewer digits).
    let r: f64 = rounded.parse().map_err(|_| Error::Write(alloc::format!("cannot format {f}")))?;
    let mut dec = Decimal::from_ryu(buf.format_finite(r));
    dec.round(6);
    Ok(dec.render_plain())
}

/// Rounds a float exactly as [`format_f64`] does, returning the value the written
/// text parses back to.
pub fn round_f64(f: f64) -> f64 {
    format_f64(f).ok().and_then(|s| s.parse().ok()).unwrap_or(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers() {
        let cases: &[(f64, &str)] = &[
            (0.0, "0"),
            (-0.0, "0"),
            (10.0, "10"),
            (0.1, "0.1"),
            (0.25, "0.25"),
            (1e-7, "0"),
            (5e-7, "0"),
            (1.5e-6, "0.000002"),
            (2.5e-6, "0.000002"),
            (1e-6, "0.000001"),
            (-1e-9, "0"),
            (17.320508075688775, "17.320508"),
            (0.1234565, "0.123456"),
            (0.1234575, "0.123458"),
            (0.9999999, "1"),
            (-2.5, "-2.5"),
            (123456789.12345679, "123456789.123457"),
            (1e14, "100000000000000"),
            (99999999999999.98, "99999999999999.98"),
        ];
        for (f, s) in cases {
            assert_eq!(format_f64(*f).unwrap(), *s, "{f}");
        }
        assert!(format_f64(f64::NAN).is_err());
        assert!(format_f64(f64::INFINITY).is_err());
        assert!(format_f64(1e15).is_err());
    }

    #[test]
    fn idempotent_numbers() {
        for f in [0.1, 1.0 / 3.0, 2.0f64.sqrt() * 1e9, 1e-6 * 7.0, 12345.678901234] {
            let s = format_f64(f).unwrap();
            let again = format_f64(s.parse().unwrap()).unwrap();
            assert_eq!(s, again);
        }
    }

    #[test]
    fn layouts() {
        let v = json!({"a": [1, 2, "h"], "b": {"c": [{"d": null}], "e": {}}, "f": [], "g": "q\"\\\n\u{1}é"});
        let pretty = String::from_utf8(write_value(&v, Layout::Pretty).unwrap()).unwrap();
        assert_eq!(
            pretty,
            "{\n  \"a\": [1, 2, \"h\"],\n  \"b\": {\n    \"c\": [\n      {\n        \"d\": null\n      }\n    ],\n    \"e\": {}\n  },\n  \"f\": [],\n  \"g\": \"q\\\"\\\\\\n\\u0001é\"\n}\n"
        );
        let canon = String::from_utf8(write_value(&v, Layout::Canonical).unwrap()).unwrap();
        assert_eq!(
            canon,
            "{\"a\":[1,2,\"h\"],\"b\":{\"c\":[{\"d\":null}],\"e\":{}},\"f\":[],\"g\":\"q\\\"\\\\\\n\\u0001é\"}"
        );
    }
}
