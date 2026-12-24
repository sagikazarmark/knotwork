//! Lengths typed on the command line: `--size`, `--cell`, `--grid`.

use std::fmt;

/// A unit-carrying length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Millimetres (from mm, cm or in).
    Mm(f64),
    /// Pixels at the render `--dpi` (png only).
    Px(f64),
}

impl Length {
    /// The length in mm at `dpi`.
    pub fn mm(self, dpi: f64) -> f64 {
        match self {
            Length::Mm(v) => v,
            Length::Px(v) => v / dpi * 25.4,
        }
    }
}

/// `--size`: a longest side, or a box to fit inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeSpec {
    /// The Design's longest side.
    Longest(Length),
    /// Fit inside `W × H`, preserving aspect.
    Fit(Length, Length),
}

impl SizeSpec {
    /// True when given in pixels.
    pub fn is_px(self) -> bool {
        matches!(self, SizeSpec::Longest(Length::Px(_)) | SizeSpec::Fit(Length::Px(_), _))
    }
}

impl fmt::Display for SizeSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let one = |l: &Length| match l {
            Length::Mm(v) => format!("{v}mm"),
            Length::Px(v) => format!("{v}px"),
        };
        match self {
            SizeSpec::Longest(l) => f.write_str(&one(l)),
            SizeSpec::Fit(w, h) => write!(f, "{}x{}", one(w), one(h)),
        }
    }
}

fn split_unit(s: &str) -> (&str, &str) {
    let i = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    (&s[..i], &s[i..])
}

fn number(s: &str, whole: &str) -> Result<f64, String> {
    let v: f64 = s.trim().parse().map_err(|_| format!("{whole:?} is not a size (try 89mm, 3.5in or 89x60mm)"))?;
    if v.is_finite() && v > 0.0 { Ok(v) } else { Err(format!("{whole:?}: a size must be positive")) }
}

fn with_unit(v: f64, unit: &str, whole: &str) -> Result<Length, String> {
    match unit.to_ascii_lowercase().as_str() {
        "mm" => Ok(Length::Mm(v)),
        "cm" => Ok(Length::Mm(v * 10.0)),
        "in" => Ok(Length::Mm(v * 25.4)),
        "px" => Ok(Length::Px(v)),
        "" => Err(format!(
            "{whole:?} has no unit; --size is physical (89mm, 3.5in, 9cm, 512px). Use --cell <mm> for the cell \
             pitch and `knotwork random --grid CxR` for cell counts"
        )),
        u => Err(format!("unknown unit {u:?} in {whole:?} (mm, cm, in or px)")),
    }
}

/// Parses `89mm`, `3.5in`, `9cm`, `512px`, `89x60mm`, `89mmx60mm`.
pub fn parse_size(s: &str) -> Result<SizeSpec, String> {
    let t = s.trim();
    // `x` separates W and H only when a number follows (so `512px` is one length).
    let sep = t.char_indices().find(|&(i, c)| {
        matches!(c, 'x' | 'X' | '×')
            && t[i + c.len_utf8()..].trim_start().starts_with(|d: char| d.is_ascii_digit() || d == '.')
    });
    if let Some((i, c)) = sep {
        let (a, b) = (&t[..i], &t[i + c.len_utf8()..]);
        let (bn, bu) = split_unit(b.trim());
        let (an, au) = split_unit(a.trim());
        let au = if au.is_empty() { bu } else { au };
        let w = with_unit(number(an, s)?, au, s)?;
        let h = with_unit(number(bn, s)?, bu, s)?;
        if matches!(w, Length::Px(_)) != matches!(h, Length::Px(_)) {
            return Err(format!("{s:?} mixes pixels and physical units"));
        }
        return Ok(SizeSpec::Fit(w, h));
    }
    let (n, u) = split_unit(t);
    Ok(SizeSpec::Longest(with_unit(number(n, s)?, u, s)?))
}

/// Most sizes one `--sizes` may expand to.
pub const MAX_SIZES: usize = 1000;

/// One `--sizes` item: the size and its spelling (for `{size}`).
#[derive(Clone, Debug, PartialEq)]
pub struct SizeItem {
    /// As typed (`3.5in`), or as expanded from a range (`70mm`).
    pub typed: String,
    /// The size.
    pub spec: SizeSpec,
}

/// Parses `--sizes`: a comma list of sizes (`76mm,89mm,102mm`, `3in,3.5in`,
/// `89x60mm`) whose items may be ranges `FROM-TO<unit>:STEP` (`60-100mm:10`,
/// inclusive).
pub fn parse_sizes(s: &str) -> Result<crate::cli::SizeList, String> {
    let mut out = Vec::new();
    for item in s.split(',').map(str::trim) {
        if item.is_empty() {
            return Err(format!("{s:?}: empty item in the size list"));
        }
        if item.contains(':') || is_range(item) {
            out.extend(parse_range(item)?);
        } else {
            out.push(SizeItem { typed: item.to_string(), spec: parse_size(item)? });
        }
        if out.len() > MAX_SIZES {
            return Err(format!("{s:?} expands to more than {MAX_SIZES} sizes"));
        }
    }
    Ok(crate::cli::SizeList(out))
}

/// `60-100mm`: a `-` after a digit.
fn is_range(s: &str) -> bool {
    s.char_indices().any(|(i, c)| c == '-' && i > 0 && s[..i].ends_with(|d: char| d.is_ascii_alphanumeric()))
}

fn parse_range(item: &str) -> Result<Vec<SizeItem>, String> {
    let bad = || format!("{item:?} is not a size range FROM-TO<unit>:STEP (e.g. 60-100mm:10)");
    let (range, step) =
        item.split_once(':').ok_or_else(|| format!("{item:?}: a size range needs :STEP (60-100mm:10)"))?;
    let (from, to) = range.split_once('-').ok_or_else(bad)?;
    let (fv, fu) = split_unit(from.trim());
    let (tv, tu) = split_unit(to.trim());
    let (sv, su) = split_unit(step.trim());
    let unit = if tu.is_empty() { fu } else { tu };
    if unit.is_empty() {
        return Err(format!("{item:?} has no unit; sizes are physical (60-100mm:10)"));
    }
    if [fu, tu, su].iter().any(|u| !u.is_empty() && !u.eq_ignore_ascii_case(unit)) {
        return Err(format!("{item:?} mixes units"));
    }
    let num = |v: &str| v.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0).ok_or_else(bad);
    let (a, b, st) = (num(fv)?, num(tv)?, num(sv)?);
    if b < a {
        return Err(format!("{item:?}: the range must go up (FROM ≤ TO)"));
    }
    let n = ((b - a) / st + 1e-9).floor();
    if n + 1.0 > MAX_SIZES as f64 {
        return Err(format!("{item:?} expands to more than {MAX_SIZES} sizes"));
    }
    (0..=n as usize)
        .map(|i| {
            let v = ((a + i as f64 * st) * 1e9).round() / 1e9;
            let typed = format!("{}{unit}", num_str(v));
            parse_size(&typed).map(|spec| SizeItem { typed, spec })
        })
        .collect()
}

fn num_str(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Parses `--ring SYS:FROM-TO[:STEP]` (`ISO:50-66:2`, `US:4-13:0.5`, `UK:J-Z`,
/// `DE:15.9-21.0:0.3`).
pub fn parse_ring(s: &str) -> Result<crate::cli::RingArg, String> {
    use knotwork_fab::{RingRunSpec, RingSystem};
    let bad = || format!("{s:?} is not SYS:FROM-TO[:STEP] (ISO:50-66:2, US:4-13:0.5, UK:J-Z, DE:15.9-21.0:0.3)");
    let mut parts = s.split(':');
    let system = parts.next().and_then(RingSystem::parse).ok_or_else(bad)?;
    let range = parts.next().ok_or_else(bad)?;
    let step = match parts.next() {
        Some(st) => st.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0).ok_or_else(bad)?,
        None => system.default_step(),
    };
    if parts.next().is_some() {
        return Err(bad());
    }
    let (from, to) = range.split_once('-').ok_or_else(bad)?;
    let from = system.parse_value(from).ok_or_else(bad)?;
    let to = system.parse_value(to).ok_or_else(bad)?;
    if to < from {
        return Err(format!("{s:?}: the range must go up (FROM ≤ TO)"));
    }
    let spec = RingRunSpec { system, from, to, step };
    let n = knotwork_fab::ring::size_run(&spec).len();
    if n == 0 || n >= knotwork_fab::ring::MAX_RING_RUN {
        return Err(format!("{s:?} expands to {n} sizes"));
    }
    Ok(crate::cli::RingArg(spec))
}

/// Parses a positive length in mm (`10` or `10mm`).
pub fn parse_positive_mm(s: &str) -> Result<f64, String> {
    let v: f64 = s.trim().trim_end_matches("mm").parse().map_err(|_| format!("{s:?} is not a length in mm"))?;
    if v.is_finite() && v > 0.0 { Ok(v) } else { Err(format!("{s:?}: must be positive")) }
}

/// `--grid CxR`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridSize {
    /// Columns.
    pub cols: u32,
    /// Rows.
    pub rows: u32,
}

/// Parses `12x8`.
pub fn parse_grid(s: &str) -> Result<GridSize, String> {
    let (c, r) = s.split_once(['x', 'X', '×']).ok_or_else(|| format!("{s:?} is not CxR (e.g. 12x8)"))?;
    let p = |v: &str| v.trim().parse::<u32>().ok().filter(|n| (1..=knotwork_format::limits::MAX_GRID).contains(n));
    match (p(c), p(r)) {
        (Some(cols), Some(rows)) => Ok(GridSize { cols, rows }),
        _ => Err(format!("{s:?}: cols and rows must be whole numbers in 1..={}", knotwork_format::limits::MAX_GRID)),
    }
}

/// `1 strand`, `2 strands`.
pub fn plural(n: usize, word: &str) -> String {
    if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") }
}

/// A number for humans: at most three decimals, trailing zeros trimmed.
pub fn num(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("89mm"), Ok(SizeSpec::Longest(Length::Mm(89.0))));
        assert!(matches!(parse_size("3.5in"), Ok(SizeSpec::Longest(Length::Mm(v))) if (v - 88.9).abs() < 1e-9));
        assert_eq!(parse_size("512px"), Ok(SizeSpec::Longest(Length::Px(512.0))));
        assert!(matches!(parse_size("3.5inx2in"), Ok(SizeSpec::Fit(Length::Mm(_), Length::Mm(_)))));
        assert_eq!(parse_size("512px"), Ok(SizeSpec::Longest(Length::Px(512.0))));
        assert_eq!(parse_size("89x60mm"), Ok(SizeSpec::Fit(Length::Mm(89.0), Length::Mm(60.0))));
        assert!(parse_size("89").is_err());
        assert!(parse_size("89x60").is_err());
        assert!(parse_size("-3mm").is_err());
        assert!(parse_size("3furlongs").is_err());
        assert_eq!(parse_grid("12x8"), Ok(GridSize { cols: 12, rows: 8 }));
        assert!(parse_grid("0x8").is_err());
    }

    fn typed(s: &str) -> Vec<String> {
        parse_sizes(s).unwrap().0.into_iter().map(|i| i.typed).collect()
    }

    #[test]
    fn size_lists_and_ranges() {
        assert_eq!(typed("76mm, 89mm,102mm"), ["76mm", "89mm", "102mm"]);
        assert_eq!(typed("3in,3.5in,4in"), ["3in", "3.5in", "4in"]);
        assert_eq!(typed("60-100mm:10"), ["60mm", "70mm", "80mm", "90mm", "100mm"]);
        assert_eq!(typed("60mm-75mm:10mm"), ["60mm", "70mm"]);
        assert_eq!(typed("3-4in:0.25"), ["3in", "3.25in", "3.5in", "3.75in", "4in"]);
        assert_eq!(typed("0.1-0.3cm:0.1"), ["0.1cm", "0.2cm", "0.3cm"]);
        assert_eq!(typed("50mm,60-70mm:10,89x60mm"), ["50mm", "60mm", "70mm", "89x60mm"]);
        let l = parse_sizes("3.5in").unwrap().0;
        assert!(matches!(l[0].spec, SizeSpec::Longest(Length::Mm(v)) if (v - 88.9).abs() < 1e-9));
        for bad in
            ["", "89", "60-100mm", "60-100:10", "100-60mm:10", "60-100mm:0", "60mm-100in:10", "1-100000mm:1", "a,"]
        {
            assert!(parse_sizes(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn ring_runs() {
        use knotwork_fab::RingSystem;
        let r = parse_ring("ISO:50-66:2").unwrap().0;
        assert_eq!((r.system, r.from, r.to, r.step), (RingSystem::Iso, 50.0, 66.0, 2.0));
        assert_eq!(knotwork_fab::ring::size_run(&r).len(), 9);
        let r = parse_ring("US:4-13").unwrap().0;
        assert_eq!(r.step, 0.5);
        let r = parse_ring("uk:J-Z").unwrap().0;
        assert_eq!((r.from, r.to), (9.0, 25.0));
        let r = parse_ring("DE:15.9-21.0:0.3").unwrap().0;
        assert_eq!(r.system, RingSystem::DiameterMm);
        for bad in ["ISO", "ISO:66-50", "XX:1-2", "ISO:50-66:0", "UK:J-ZZ", "ISO:50-66:2:1"] {
            assert!(parse_ring(bad).is_err(), "{bad:?} should be rejected");
        }
    }
}
