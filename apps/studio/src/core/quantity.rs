//! Locale-aware quantity input: parses `0,3`,
//! `0.3`, `3/10`, `¼`, `1½`, `0,3 cell`, `2 mm`, `¼ in`, `0,5 ×w` with the UI
//! locale's decimal separator, and formats values back the same way. Pure.

use core::fmt;

use knotwork_geom::{Quantity, Unit, UnitContext, format_number, resolve};

/// The decimal separator of the UI locale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumLocale {
    /// `0.3` with `1,000` groups (en, cy, …).
    #[default]
    Point,
    /// `0,3` with `1.000` groups (de, it, …).
    Comma,
    /// `0,3` with `.` groups from five digits: `1000`, `10.000` (es; CLDR
    /// `minimumGroupingDigits` 2).
    CommaMinGroup2,
    /// `0,3` with `10 000` groups but `1000` (hu, pl, …; CLDR no-break space,
    /// `minimumGroupingDigits` 2).
    CommaSpace,
    /// `0,3` with `1 000` groups in a narrow no-break space U+202F (fr; CLDR).
    CommaNarrowSpace,
}

impl NumLocale {
    /// The convention of a BCP 47 language tag (`hu-HU` → CommaSpace).
    pub fn for_tag(tag: &str) -> NumLocale {
        let lang = tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
        match lang.as_str() {
            "fr" => NumLocale::CommaNarrowSpace,
            "es" => NumLocale::CommaMinGroup2,
            "hu" | "pl" | "cs" | "sk" | "ru" | "uk" | "sv" | "nb" | "nn" | "no" | "fi" | "et" | "lv" | "lt" | "bg" => {
                NumLocale::CommaSpace
            }
            "de" | "it" | "pt" | "nl" | "sl" | "hr" | "ro" | "da" | "tr" | "el" | "ca" | "gl" | "eu" | "id" | "vi" => {
                NumLocale::Comma
            }
            _ => NumLocale::Point,
        }
    }

    /// The decimal separator.
    pub const fn decimal(self) -> char {
        match self {
            NumLocale::Point => '.',
            NumLocale::Comma | NumLocale::CommaMinGroup2 | NumLocale::CommaSpace | NumLocale::CommaNarrowSpace => ',',
        }
    }

    /// The grouping separator.
    pub const fn grouping(self) -> char {
        match self {
            NumLocale::Point => ',',
            NumLocale::Comma | NumLocale::CommaMinGroup2 => '.',
            NumLocale::CommaSpace => '\u{a0}',
            NumLocale::CommaNarrowSpace => '\u{202f}',
        }
    }

    /// Whether the groups are separated by a space (typed groups may use any space).
    const fn space_grouped(self) -> bool {
        matches!(self, NumLocale::CommaSpace | NumLocale::CommaNarrowSpace)
    }

    /// The fewest integer digits that get grouped (CLDR `minimumGroupingDigits`
    /// + 3): `1,000` in en, `10 000` but `1000` in hu and `10.000` but `1000` in es.
    const fn min_grouped_digits(self) -> usize {
        match self {
            NumLocale::CommaSpace | NumLocale::CommaMinGroup2 => 5,
            _ => 4,
        }
    }
}

/// A unit offered by the input (CONTEXT "Width", "Gap").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitChoice {
    /// Millimetres.
    Mm,
    /// Centimetres (typed only; stored as mm).
    Cm,
    /// Inches.
    In,
    /// Ratio of the cell pitch.
    Cell,
    /// Ratio of the ribbon Width.
    Width,
    /// Stitches.
    Stitch,
}

impl UnitChoice {
    /// The knotwork-geom unit and the factor applied to the typed number.
    pub fn to_unit(self) -> (Unit, f64) {
        match self {
            UnitChoice::Mm => (Unit::Mm, 1.0),
            UnitChoice::Cm => (Unit::Mm, 10.0),
            UnitChoice::In => (Unit::In, 1.0),
            UnitChoice::Cell => (Unit::CellRatio, 1.0),
            UnitChoice::Width => (Unit::WidthRatio, 1.0),
            UnitChoice::Stitch => (Unit::Stitch, 1.0),
        }
    }

    /// The choice for a knotwork-geom unit (`None` for pt/px).
    pub fn of(unit: Unit) -> Option<UnitChoice> {
        Some(match unit {
            Unit::Mm => UnitChoice::Mm,
            Unit::In => UnitChoice::In,
            Unit::CellRatio => UnitChoice::Cell,
            Unit::WidthRatio => UnitChoice::Width,
            Unit::Stitch => UnitChoice::Stitch,
            Unit::Pt | Unit::Px { .. } => return None,
        })
    }

    /// The suffix written after a number (`mm`, `in`, `cell`, `×w`, `st`).
    pub const fn suffix(self) -> &'static str {
        match self {
            UnitChoice::Mm => "mm",
            UnitChoice::Cm => "cm",
            UnitChoice::In => "in",
            UnitChoice::Cell => "cell",
            UnitChoice::Width => "×w",
            UnitChoice::Stitch => "st",
        }
    }

    /// The suffix in the UI language (`unit-sfx-*`: `cell` / `cella`, `×w` / `×sz`);
    /// `parse_token` reads every language's suffixes.
    pub fn local_suffix(self) -> String {
        crate::i18n::t(self.local_suffix_id())
    }

    /// The `unit-sfx-*` message id of the suffix.
    pub const fn local_suffix_id(self) -> &'static str {
        match self {
            UnitChoice::Mm => "unit-sfx-mm",
            UnitChoice::Cm => "unit-sfx-cm",
            UnitChoice::In => "unit-sfx-in",
            UnitChoice::Cell => "unit-sfx-cell",
            UnitChoice::Width => "unit-sfx-width",
            UnitChoice::Stitch => "unit-sfx-stitch",
        }
    }

    /// The unit's name in pickers (`unit-*`).
    pub const fn label_id(self) -> &'static str {
        match self {
            UnitChoice::Mm => "unit-mm",
            UnitChoice::Cm => "unit-cm",
            UnitChoice::In => "unit-in",
            UnitChoice::Cell => "unit-cell",
            UnitChoice::Width => "unit-width",
            UnitChoice::Stitch => "unit-stitch",
        }
    }

    /// Stable key for `<select>` values.
    pub const fn key(self) -> &'static str {
        match self {
            UnitChoice::Mm => "mm",
            UnitChoice::Cm => "cm",
            UnitChoice::In => "in",
            UnitChoice::Cell => "cell",
            UnitChoice::Width => "width",
            UnitChoice::Stitch => "stitch",
        }
    }

    /// Inverse of [`Self::key`].
    pub fn from_key(k: &str) -> Option<UnitChoice> {
        [UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In, UnitChoice::Cell, UnitChoice::Width, UnitChoice::Stitch]
            .into_iter()
            .find(|u| u.key() == k)
    }

    fn parse_token(t: &str) -> Option<UnitChoice> {
        let t = t.trim().trim_end_matches('.').to_lowercase();
        Some(match t.as_str() {
            "mm" | "millimetre" | "millimetres" | "millimeter" | "millimeters" => UnitChoice::Mm,
            "cm" => UnitChoice::Cm,
            "in" | "inch" | "inches" | "\"" | "″" | "hüvelyk" => UnitChoice::In,
            "cell" | "cells" | "c" | "cella" | "×cell" | "xcell" | "× cell" => UnitChoice::Cell,
            "w" | "×w" | "xw" | "× w" | "x w" | "width" | "×width" | "x width" | "× width" | "xwidth" | "sz"
            | "×sz" | "xsz" | "× sz" | "szélesség" | "×szélesség" => UnitChoice::Width,
            "st" | "stitch" | "stitches" | "öltés" => UnitChoice::Stitch,
            _ => return UnitChoice::parse_local(&t),
        })
    }

    /// Every language's `unit-sfx-*` and `unit-*` words (`×ll`, `Zoll`,
    /// `cellule`, …); for ×Width also without the sign or with `x`.
    fn parse_local(t: &str) -> Option<UnitChoice> {
        let all =
            [UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In, UnitChoice::Cell, UnitChoice::Width, UnitChoice::Stitch];
        let bare = |s: &str| s.trim_start_matches(['×', 'x']).trim().to_owned();
        crate::i18n::Lang::ALL.into_iter().find_map(|l| {
            all.into_iter().find(|u| {
                let sfx = u.local_suffix_id();
                [sfx, u.label_id()].into_iter().filter_map(|id| crate::i18n::message_in(l, id)).any(|s| {
                    let s = s.trim().trim_end_matches('.').to_lowercase();
                    s == t || (*u == UnitChoice::Width && !bare(&s).is_empty() && bare(&s) == bare(t))
                })
            })
        })
    }
}

/// Why an input was rejected; the value is kept and the message shown inline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QtyError {
    /// Nothing typed.
    Empty,
    /// The number could not be read.
    NotANumber(String),
    /// A unit is required here (like the CLI's `--size`).
    UnitRequired,
    /// The unit is not known.
    UnknownUnit(String),
    /// The unit is known but not offered for this field.
    UnitNotAllowed(UnitChoice),
    /// Zero or negative where a positive value is needed.
    NotPositive,
}

impl QtyError {
    /// Message id (rendered by the app's i18n table).
    pub fn message_id(&self) -> &'static str {
        match self {
            QtyError::Empty => "qty-err-empty",
            QtyError::NotANumber(_) => "qty-err-number",
            QtyError::UnitRequired => "qty-err-unit-required",
            QtyError::UnknownUnit(_) => "qty-err-unknown-unit",
            QtyError::UnitNotAllowed(_) => "qty-err-unit-not-allowed",
            QtyError::NotPositive => "qty-err-positive",
        }
    }
}

impl fmt::Display for QtyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QtyError::Empty => f.write_str("enter a value"),
            QtyError::NotANumber(s) => write!(f, "{s:?} is not a number"),
            QtyError::UnitRequired => f.write_str("a unit is required (mm or in)"),
            QtyError::UnknownUnit(u) => write!(f, "unknown unit {u:?}"),
            QtyError::UnitNotAllowed(u) => write!(f, "{} is not allowed here", u.suffix()),
            QtyError::NotPositive => f.write_str("the value must be positive"),
        }
    }
}

/// What a field accepts.
#[derive(Clone, Debug, PartialEq)]
pub struct QtyRule {
    /// Units that may be typed or chosen.
    pub allowed: Vec<UnitChoice>,
    /// The unit applied to a bare number; `None` makes the unit mandatory.
    pub default_unit: Option<UnitChoice>,
    /// Reject zero and negative values.
    pub positive: bool,
}

impl QtyRule {
    /// Width: cell / mm / in / stitch, bare numbers in `default`.
    pub fn width(default: UnitChoice) -> QtyRule {
        QtyRule {
            allowed: vec![UnitChoice::Cell, UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In, UnitChoice::Stitch],
            default_unit: Some(default),
            positive: true,
        }
    }

    /// Gap: ×Width / mm / in / stitch (zero allowed: no Gap).
    pub fn gap(default: UnitChoice) -> QtyRule {
        QtyRule {
            allowed: vec![UnitChoice::Width, UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In, UnitChoice::Stitch],
            default_unit: Some(default),
            positive: false,
        }
    }

    /// A physical length with a mandatory unit (export size, like the CLI).
    pub fn physical() -> QtyRule {
        QtyRule { allowed: vec![UnitChoice::Mm, UnitChoice::Cm, UnitChoice::In], default_unit: None, positive: true }
    }

    /// A physical length where a bare number means `default`.
    pub fn length(default: UnitChoice) -> QtyRule {
        QtyRule { default_unit: Some(default), ..QtyRule::physical() }
    }
}

fn vulgar(c: char) -> Option<f64> {
    Some(match c {
        '½' => 0.5,
        '¼' => 0.25,
        '¾' => 0.75,
        '⅛' => 0.125,
        '⅜' => 0.375,
        '⅝' => 0.625,
        '⅞' => 0.875,
        '⅓' => 1.0 / 3.0,
        '⅔' => 2.0 / 3.0,
        '⅕' => 0.2,
        '⅖' => 0.4,
        '⅗' => 0.6,
        '⅘' => 0.8,
        _ => return None,
    })
}

/// Parses a plain decimal in the locale (grouping separators allowed only in
/// well-formed groups of three, so `0,3` is never a thousands group).
fn decimal(s: &str, loc: NumLocale) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let (neg, body) = match s.strip_prefix(['-', '−']) {
        Some(b) => (true, b.trim_start()),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let dec = loc.decimal();
    let grp = loc.grouping();
    // Space-grouping locales accept any space as the group separator.
    let spaced;
    let body = if loc.space_grouped() {
        spaced = body.replace([' ', '\u{a0}', '\u{202f}'], &grp.to_string());
        spaced.as_str()
    } else {
        body
    };
    let mut norm = String::with_capacity(body.len());
    if body.contains(dec) && body.contains(grp) {
        // Both: the locale decides, groups must be well formed.
        let (int, frac) = body.rsplit_once(dec)?;
        if !well_grouped(int, grp) {
            return None;
        }
        norm.push_str(&int.replace(grp, ""));
        norm.push('.');
        norm.push_str(frac);
    } else if body.contains(grp) && well_grouped(body, grp) && !body.starts_with('0') {
        // `1,000` in en / `1.000` in hu: a thousands group.
        norm.push_str(&body.replace(grp, ""));
    } else {
        // One separator kind: either is a decimal separator (accepts `0,3` and `0.3`).
        let n = body.matches([',', '.']).count();
        if n > 1 {
            return None;
        }
        norm.push_str(&body.replace(',', "."));
    }
    if !norm.chars().all(|c| c.is_ascii_digit() || c == '.') || !norm.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: f64 = norm.parse().ok()?;
    Some(if neg { -v } else { v })
}

fn well_grouped(s: &str, grp: char) -> bool {
    let parts: Vec<&str> = s.split(grp).collect();
    parts.len() > 1
        && !parts[0].is_empty()
        && parts[0].len() <= 3
        && parts[0].chars().all(|c| c.is_ascii_digit())
        && parts[1..].iter().all(|p| p.len() == 3 && p.chars().all(|c| c.is_ascii_digit()))
}

/// Parses a number: decimal, `a/b`, a vulgar fraction, or a mixed number
/// (`1½`, `1 1/2`).
pub fn parse_number(s: &str, loc: NumLocale) -> Option<f64> {
    let s = s.trim();
    if let Some(last) = s.chars().last()
        && let Some(f) = vulgar(last)
    {
        let head = s[..s.len() - last.len_utf8()].trim();
        if head.is_empty() {
            return Some(f);
        }
        let w = decimal(head, loc)?;
        return Some(if w < 0.0 { w - f } else { w + f });
    }
    if let Some((a, b)) = s.split_once('/') {
        let b = decimal(b, loc)?;
        if b == 0.0 {
            return None;
        }
        // Mixed: `1 1/2`.
        let a = a.trim();
        if let Some((w, n)) = a.rsplit_once(char::is_whitespace) {
            let w = decimal(w, loc)?;
            let f = decimal(n, loc)? / b;
            return Some(if w < 0.0 { w - f } else { w + f });
        }
        return Some(decimal(a, loc)? / b);
    }
    decimal(s, loc)
}

/// Splits `"0,3 cell"` into the number and the unit text (the unit starts at
/// the first letter or unit sign after the number).
fn split_unit(s: &str) -> (&str, &str) {
    let i =
        s.char_indices().find(|&(_, c)| c.is_alphabetic() || matches!(c, '×' | '"' | '″')).map_or(s.len(), |(i, _)| i);
    (s[..i].trim(), s[i..].trim())
}

/// Parses a typed quantity; `unit` is the unit chosen in the field's picker
/// (used when nothing is typed after the number; it falls back to the rule's
/// default, and a bare number is an error when both are `None`).
pub fn parse_quantity(
    input: &str,
    loc: NumLocale,
    rule: &QtyRule,
    unit: Option<UnitChoice>,
) -> Result<Quantity, QtyError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(QtyError::Empty);
    }
    let (num, unit_text) = split_unit(s);
    // `× 0,5`: a leading sign means ×Width.
    let (num, unit_text) = if num.is_empty() && (unit_text.starts_with('×') || unit_text.starts_with("x ")) {
        let rest = unit_text.trim_start_matches(['×', 'x']).trim();
        (rest, "×w")
    } else {
        (num, unit_text)
    };
    let v = parse_number(num, loc).ok_or_else(|| QtyError::NotANumber(num.to_string()))?;
    let choice = if unit_text.is_empty() {
        unit.or(rule.default_unit).ok_or(QtyError::UnitRequired)?
    } else {
        UnitChoice::parse_token(unit_text).ok_or_else(|| QtyError::UnknownUnit(unit_text.to_string()))?
    };
    if !rule.allowed.contains(&choice) {
        return Err(QtyError::UnitNotAllowed(choice));
    }
    if !v.is_finite() || (rule.positive && v <= 0.0) || v < 0.0 {
        return Err(QtyError::NotPositive);
    }
    let (u, k) = choice.to_unit();
    Ok(Quantity { value: v * k, unit: u })
}

/// Formats a number with at most `decimals` decimals in the locale.
/// Integer digits are grouped in thousands from `NumLocale::min_grouped_digits`.
/// This is the one number formatter of the UI (`crate::i18n::num` uses it
/// with the UI's convention, and Fluent formats numeric arguments with it).
pub fn format_num(v: f64, decimals: u8, loc: NumLocale) -> String {
    let s = format_number(v, decimals);
    let (sign, body) = match s.strip_prefix('-') {
        Some(b) => ("-", b),
        None => ("", s.as_str()),
    };
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let mut out = String::with_capacity(s.len() + 4);
    out.push_str(sign);
    if int.len() >= loc.min_grouped_digits() && int.chars().all(|c| c.is_ascii_digit()) {
        for (i, c) in int.chars().enumerate() {
            if i > 0 && (int.len() - i) % 3 == 0 {
                out.push(loc.grouping());
            }
            out.push(c);
        }
    } else {
        out.push_str(int);
    }
    if let Some(f) = frac {
        out.push(loc.decimal());
        out.push_str(f);
    }
    out
}

/// Formats a quantity as it is typed back: `0,3 cell`, `2.5 mm`, `0.5 ×w`.
pub fn format_quantity(q: Quantity, loc: NumLocale) -> String {
    match UnitChoice::of(q.unit) {
        Some(u) => format!("{} {}", format_num(q.value, 3, loc), u.local_suffix()),
        None => format_num(q.value, 3, loc),
    }
}

/// Converts a quantity to another unit through mm (`0.3 cell` → `3 mm` at a
/// 10 mm cell). `None` when a relative unit lacks its context.
pub fn convert(q: Quantity, to: UnitChoice, ctx: &UnitContext) -> Option<Quantity> {
    let mm = resolve(q, ctx).ok()?;
    let (unit, _) = to.to_unit();
    let one = resolve(Quantity { value: 1.0, unit }, ctx).ok()?;
    if one <= 0.0 {
        return None;
    }
    let v = mm / one;
    // Round to µm-ish precision so conversions read cleanly.
    let v = (v * 1e4).round() / 1e4;
    Some(Quantity { value: v, unit })
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: NumLocale = NumLocale::Point;
    const C: NumLocale = NumLocale::Comma;

    fn q(v: f64, unit: Unit) -> Quantity {
        Quantity { value: v, unit }
    }

    #[test]
    fn decimal_comma_and_point() {
        let r = QtyRule::width(UnitChoice::Cell);
        assert_eq!(parse_quantity("0,3", C, &r, None), Ok(q(0.3, Unit::CellRatio)));
        assert_eq!(parse_quantity("0.3", C, &r, None), Ok(q(0.3, Unit::CellRatio)));
        assert_eq!(parse_quantity("0,3", P, &r, None), Ok(q(0.3, Unit::CellRatio)));
        assert_eq!(parse_quantity("0.3 cell", P, &r, None), Ok(q(0.3, Unit::CellRatio)));
        assert_eq!(parse_quantity("2,5 mm", C, &r, None), Ok(q(2.5, Unit::Mm)));
        assert_eq!(parse_quantity("2,5mm", P, &r, None), Ok(q(2.5, Unit::Mm)));
        assert_eq!(parse_quantity("¼ in", P, &r, None), Ok(q(0.25, Unit::In)));
        assert_eq!(parse_quantity("3/10", C, &r, None), Ok(q(0.3, Unit::CellRatio)));
        assert_eq!(parse_quantity("1½ mm", C, &r, None), Ok(q(1.5, Unit::Mm)));
        assert_eq!(parse_quantity("1 1/2 mm", C, &r, None), Ok(q(1.5, Unit::Mm)));
        assert_eq!(parse_quantity("0,4 cm", C, &r, None), Ok(q(4.0, Unit::Mm)));
        // The picker's unit applies to a bare number.
        assert_eq!(parse_quantity("3", C, &r, Some(UnitChoice::Mm)), Ok(q(3.0, Unit::Mm)));
        // Grouping only in well-formed groups.
        assert_eq!(parse_number("1,000", P), Some(1000.0));
        assert_eq!(parse_number("1.000,5", C), Some(1000.5));
        assert_eq!(parse_number("0,300", P), Some(0.3));
        assert_eq!(parse_number("1,2,3", P), None);
    }

    #[test]
    fn gap_units_and_errors() {
        let g = QtyRule::gap(UnitChoice::Width);
        assert_eq!(parse_quantity("0,5", C, &g, None), Ok(q(0.5, Unit::WidthRatio)));
        assert_eq!(parse_quantity("0.5 ×w", P, &g, None), Ok(q(0.5, Unit::WidthRatio)));
        assert_eq!(parse_quantity("× 0,5", C, &g, None), Ok(q(0.5, Unit::WidthRatio)));
        assert_eq!(parse_quantity("0", P, &g, None), Ok(q(0.0, Unit::WidthRatio)));
        assert_eq!(parse_quantity("0.5 cell", P, &g, None), Err(QtyError::UnitNotAllowed(UnitChoice::Cell)));
        assert_eq!(parse_quantity("abc", P, &g, None), Err(QtyError::NotANumber(String::new())));
        assert_eq!(parse_quantity("2 parsecs", P, &g, None), Err(QtyError::UnknownUnit("parsecs".into())));
        assert_eq!(parse_quantity("-1 mm", P, &g, None), Err(QtyError::NotPositive));
        assert_eq!(parse_quantity("  ", P, &g, None), Err(QtyError::Empty));
        let w = QtyRule::width(UnitChoice::Cell);
        assert_eq!(parse_quantity("0", P, &w, None), Err(QtyError::NotPositive));
    }

    #[test]
    fn physical_size_needs_a_unit() {
        let r = QtyRule::physical();
        assert_eq!(parse_quantity("89", P, &r, None), Err(QtyError::UnitRequired));
        assert_eq!(parse_quantity("89 mm", P, &r, None), Ok(q(89.0, Unit::Mm)));
        assert_eq!(parse_quantity("3,5 in", C, &r, None), Ok(q(3.5, Unit::In)));
        assert_eq!(parse_quantity("9cm", P, &r, None), Ok(q(90.0, Unit::Mm)));
        assert_eq!(parse_quantity("0.3 cell", P, &r, None), Err(QtyError::UnitNotAllowed(UnitChoice::Cell)));
    }

    #[test]
    fn format_round_trips() {
        for (v, unit) in [(0.3, Unit::CellRatio), (2.5, Unit::Mm), (0.125, Unit::In), (0.5, Unit::WidthRatio)] {
            for loc in [P, C, NumLocale::CommaSpace] {
                let s = format_quantity(q(v, unit), loc);
                let r = QtyRule {
                    allowed: vec![UnitChoice::Cell, UnitChoice::Mm, UnitChoice::In, UnitChoice::Width],
                    default_unit: None,
                    positive: true,
                };
                assert_eq!(parse_quantity(&s, loc, &r, None), Ok(q(v, unit)), "{s}");
            }
        }
        assert_eq!(format_quantity(q(0.3, Unit::CellRatio), C), "0,3 cell");
        assert_eq!(format_quantity(q(2.5, Unit::Mm), P), "2.5 mm");
        assert_eq!(NumLocale::for_tag("hu-HU"), NumLocale::CommaSpace);
        assert_eq!(NumLocale::for_tag("de-DE"), C);
        assert_eq!(NumLocale::for_tag("en-GB"), P);
    }

    #[test]
    fn grouping_per_locale() {
        const H: NumLocale = NumLocale::CommaSpace;
        assert_eq!(format_num(1234.5, 1, P), "1,234.5");
        assert_eq!(format_num(1234.5, 1, C), "1.234,5");
        assert_eq!(format_num(1234.5, 1, H), "1234,5");
        assert_eq!(format_num(1_234_567.0, 0, H), "1\u{a0}234\u{a0}567");
        assert_eq!(format_num(-12345.25, 2, H), "-12\u{a0}345,25");
        assert_eq!(format_num(999.0, 0, P), "999");
        assert_eq!(parse_number("12 345,5", H), Some(12345.5));
        assert_eq!(parse_number("12\u{a0}345", H), Some(12345.0));
        assert_eq!(parse_number("0,3", H), Some(0.3));
        assert_eq!(parse_number("0.3", H), Some(0.3));
        for v in [0.3, 2.5, 1234.5, 98765.25] {
            for loc in [P, C, H] {
                assert_eq!(parse_number(&format_num(v, 2, loc), loc), Some(v), "{v} {loc:?}");
            }
        }
        let r = QtyRule::gap(UnitChoice::Width);
        assert_eq!(parse_quantity("0,5 ×sz", H, &r, None), Ok(q(0.5, Unit::WidthRatio)));
    }

    #[test]
    fn conversion_through_mm() {
        let ctx = UnitContext { cell_mm: 10.0, width_mm: Some(3.0), stitch_mm: None };
        assert_eq!(convert(q(0.3, Unit::CellRatio), UnitChoice::Mm, &ctx), Some(q(3.0, Unit::Mm)));
        assert_eq!(convert(q(3.0, Unit::Mm), UnitChoice::Cell, &ctx), Some(q(0.3, Unit::CellRatio)));
        assert_eq!(convert(q(1.5, Unit::Mm), UnitChoice::Width, &ctx), Some(q(0.5, Unit::WidthRatio)));
        assert_eq!(convert(q(25.4, Unit::Mm), UnitChoice::In, &ctx), Some(q(1.0, Unit::In)));
        assert_eq!(convert(q(1.0, Unit::Mm), UnitChoice::Stitch, &ctx), None);
    }
}
