//! UI strings through Fluent. Every user-visible string goes through
//! [`t`] / [`tf`] (or the [`t!`](crate::t) macro) with a Fluent id; the
//! messages live in `locales/<lang>/*.ftl` (one file per area, [`AREAS`]),
//! embedded at compile time and parsed once into one `fluent-bundle` per
//! language.
//!
//! * An id `msg.attr` selects attribute `attr` of message `msg`
//!   (`tool-break.tooltip`).
//! * Plurals are Fluent selectors on a numeric argument, resolved with the
//!   CLDR categories of the bundle's language (`intl_pluralrules`): `en`,
//!   `de`, `it`, `es` one/other; `fr` one (0 and 1)/other; `hu` one/other
//!   (Hungarian takes the singular after a numeral); `cy` zero, one, two,
//!   few, many, other — every Welsh selector names all six.
//! * Integer arguments are formatted by the bundle's number formatter, which
//!   is [`format_num`] in the UI's [`NumLocale`] (thousands grouping, decimal
//!   separator), so every number in a message follows the UI language.
//! * Lookups fall back `<lang> → en → the id itself`.
//! * Every language but English is a **draft** until `locales/STATUS.md`
//!   records a native reviewer ([`Lang::is_draft`], [`REVIEWED`]); the
//!   UI and worksheet language choices and automatic selection expose only
//!   reviewed languages.
//!
//! The current language is process-wide ([`set_lang`]); tests can override it
//! per thread with [`with_lang`]. The UI layer installs an [`set_observer`]
//! hook so that a component rendering a string subscribes to language changes
//! and re-renders without a reload.

use std::cell::Cell;
use std::fmt;
use std::sync::LazyLock;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

use crate::core::quantity::{NumLocale, format_num};

/// A UI language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum Lang {
    /// English (source language).
    #[default]
    En,
    /// Hungarian.
    Hu,
    /// Welsh.
    Cy,
    /// Spanish.
    Es,
    /// Italian.
    It,
    /// French.
    Fr,
    /// German.
    De,
}

/// The languages whose strings a native speaker has reviewed — the
/// `reviewed` rows of `locales/STATUS.md` (a test keeps the two in step).
/// Only these languages are offered in the UI and selected automatically.
pub const REVIEWED: &[Lang] = &[Lang::En];

/// The message areas: `locales/<lang>/<area>.ftl`.
pub const AREAS: [&str; 15] = [
    "main",
    "a11y",
    "explain",
    "appearance",
    "doc",
    "fab",
    "free",
    "touch",
    "border",
    "edu",
    "art",
    "ux-style",
    "ux-workspace",
    "ux-appearance",
    "ux-creation",
];

/// The embedded `.ftl` sources of a locale folder, in [`AREAS`] order.
macro_rules! locale_sources {
    ($l:literal) => {
        [
            include_str!(concat!("../locales/", $l, "/main.ftl")),
            include_str!(concat!("../locales/", $l, "/a11y.ftl")),
            include_str!(concat!("../locales/", $l, "/explain.ftl")),
            include_str!(concat!("../locales/", $l, "/appearance.ftl")),
            include_str!(concat!("../locales/", $l, "/doc.ftl")),
            include_str!(concat!("../locales/", $l, "/fab.ftl")),
            include_str!(concat!("../locales/", $l, "/free.ftl")),
            include_str!(concat!("../locales/", $l, "/touch.ftl")),
            include_str!(concat!("../locales/", $l, "/border.ftl")),
            include_str!(concat!("../locales/", $l, "/edu.ftl")),
            include_str!(concat!("../locales/", $l, "/art.ftl")),
            include_str!(concat!("../locales/", $l, "/ux-style.ftl")),
            include_str!(concat!("../locales/", $l, "/ux-workspace.ftl")),
            include_str!(concat!("../locales/", $l, "/ux-appearance.ftl")),
            include_str!(concat!("../locales/", $l, "/ux-creation.ftl")),
        ]
    };
}

static EN: [&str; AREAS.len()] = locale_sources!("en");
static HU: [&str; AREAS.len()] = locale_sources!("hu");
static CY: [&str; AREAS.len()] = locale_sources!("cy");
static ES: [&str; AREAS.len()] = locale_sources!("es");
static IT: [&str; AREAS.len()] = locale_sources!("it");
static FR: [&str; AREAS.len()] = locale_sources!("fr");
static DE: [&str; AREAS.len()] = locale_sources!("de");

impl Lang {
    /// Every bundled language, including drafts (English, then by endonym).
    pub const ALL: [Lang; 7] = [Lang::En, Lang::Cy, Lang::De, Lang::Es, Lang::Fr, Lang::It, Lang::Hu];

    /// The BCP 47 tag (`en`, `hu`, `cy`, …), also the `ui.lang` pref value.
    pub const fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Hu => "hu",
            Lang::Cy => "cy",
            Lang::Es => "es",
            Lang::It => "it",
            Lang::Fr => "fr",
            Lang::De => "de",
        }
    }

    /// The language's own name (endonym), shown untranslated in the picker.
    pub const fn endonym(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Hu => "Magyar",
            Lang::Cy => "Cymraeg",
            Lang::Es => "Español",
            Lang::It => "Italiano",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
        }
    }

    /// The shipped language of a BCP 47 tag (`hu-HU` → Hu), if any:
    /// Negotiate one language request without a default.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        Lang::negotiate(&[tag], None, &Lang::ALL)
    }

    /// Prefs → platform locales (`Clock::locales()`, most preferred
    /// first) → `en`, considering only reviewed languages.
    pub fn resolve(pref: Option<&str>, platform: &[impl AsRef<str>]) -> Lang {
        pref.and_then(|tag| Lang::negotiate(&[tag], None, REVIEWED))
            .unwrap_or_else(|| Lang::negotiate(platform, Some(Lang::En), REVIEWED).unwrap_or_default())
    }

    /// BCP 47 negotiation (`fluent-langneg`, filtering) of the requested tags
    /// — most preferred first; a POSIX `hu_HU` is read as `hu-HU`, case and
    /// region as the standard says, an unparsable tag skipped — against the
    /// available languages; `default` when nothing matches.
    fn negotiate(requested: &[impl AsRef<str>], default: Option<Lang>, available: &[Lang]) -> Option<Lang> {
        use fluent_langneg::{NegotiationStrategy, negotiate_languages};
        use unic_langid::LanguageIdentifier;
        let available_ids: Vec<LanguageIdentifier> =
            available.iter().map(|l| l.tag().parse().expect("a shipped tag parses")).collect();
        let requested: Vec<LanguageIdentifier> = requested
            .iter()
            .filter_map(|t| t.as_ref().trim().replace('_', "-").parse::<LanguageIdentifier>().ok())
            .collect();
        let default_id = default.and_then(|l| available.iter().position(|x| *x == l).map(|i| &available_ids[i]));
        let picked = negotiate_languages(&requested, &available_ids, default_id, NegotiationStrategy::Filtering);
        let first = picked.first()?;
        available.iter().copied().find(|l| l.tag() == first.language.as_str())
    }

    /// The number convention of the language: a decimal point in
    /// `en` and `cy`; a comma with `.` groups in `de` and `it` (`es` from
    /// five digits), with narrow no-break spaces in `fr`, with no-break
    /// spaces from five digits in `hu`.
    pub fn num_locale(self) -> NumLocale {
        NumLocale::for_tag(self.tag())
    }

    /// Whether the strings are an unreviewed draft (not in [`REVIEWED`]).
    pub fn is_draft(self) -> bool {
        !REVIEWED.contains(&self)
    }

    /// The picker label: the endonym, and for a draft `ui-language-draft`
    /// rendered in the language itself (`Cymraeg (drafft)`).
    pub fn picker_label(self) -> String {
        if self.is_draft() {
            with_lang(self, || tf("ui-language-draft", &[("name", Arg::from(self.endonym()))]))
        } else {
            self.endonym().to_owned()
        }
    }

    /// The position in [`Lang::ALL`] (bundle slots, the process-wide language).
    const fn index(self) -> usize {
        let mut i = 0;
        while i < Lang::ALL.len() {
            if Lang::ALL[i] as u8 == self as u8 {
                return i;
            }
            i += 1;
        }
        0
    }

    fn from_index(i: u8) -> Lang {
        Lang::ALL.get(usize::from(i)).copied().unwrap_or_default()
    }

    /// The embedded `.ftl` sources, in [`AREAS`] order.
    fn ftl(self) -> &'static [&'static str; AREAS.len()] {
        match self {
            Lang::En => &EN,
            Lang::Hu => &HU,
            Lang::Cy => &CY,
            Lang::Es => &ES,
            Lang::It => &IT,
            Lang::Fr => &FR,
            Lang::De => &DE,
        }
    }
}

/// The embedded resources of a language: `(area, source)`.
pub fn sources(lang: Lang) -> Vec<(&'static str, &'static str)> {
    AREAS.into_iter().zip(lang.ftl().iter().copied()).collect()
}

// ── current language and number convention ────────────────────────────

static LANG: AtomicU8 = AtomicU8::new(0);
/// 0 = follow the language, 1 = point, 2 = comma.
static DECIMAL: AtomicU8 = AtomicU8::new(0);
static OBSERVER: OnceLock<fn()> = OnceLock::new();

thread_local! {
    static OVERRIDE: Cell<Option<Lang>> = const { Cell::new(None) };
}

/// The UI language.
pub fn lang() -> Lang {
    OVERRIDE.with(Cell::get).unwrap_or_else(|| Lang::from_index(LANG.load(Ordering::Relaxed)))
}

/// Sets the UI language (the UI layer also bumps its signal so components re-render).
pub fn set_lang(l: Lang) {
    LANG.store(l.index() as u8, Ordering::Relaxed);
}

/// Runs `f` with `l` as this thread's language (tests).
pub fn with_lang<R>(l: Lang, f: impl FnOnce() -> R) -> R {
    let prev = OVERRIDE.with(|o| o.replace(Some(l)));
    let r = f();
    OVERRIDE.with(|o| o.set(prev));
    r
}

/// Overrides the decimal separator; `None` follows the language.
pub fn set_decimal_override(d: Option<NumLocale>) {
    DECIMAL.store(
        match d {
            None => 0,
            Some(NumLocale::Point) => 1,
            Some(_) => 2,
        },
        Ordering::Relaxed,
    );
}

/// The decimal-separator override, if any.
pub fn decimal_override() -> Option<NumLocale> {
    match DECIMAL.load(Ordering::Relaxed) {
        1 => Some(NumLocale::Point),
        2 => Some(NumLocale::CommaSpace),
        _ => None,
    }
}

/// The number convention of the UI: the override, or the language's.
pub fn num_locale() -> NumLocale {
    let l = lang().num_locale();
    match decimal_override() {
        None => l,
        Some(NumLocale::Point) => NumLocale::Point,
        // A comma chosen in an English UI groups with spaces (ISO 31-0).
        Some(_) if l == NumLocale::Point => NumLocale::CommaSpace,
        Some(_) => l,
    }
}

/// Installs the hook called on every lookup (the UI subscribes the rendering
/// component to language changes there). First call wins.
pub fn set_observer(f: fn()) {
    let _ = OBSERVER.set(f);
}

fn observe() {
    if let Some(f) = OBSERVER.get() {
        f();
    }
}

// ── bundles ────────────────────────────────────────────────────────────

type Bundle = FluentBundle<FluentResource>;

/// Formats Fluent numbers with [`format_num`] in the UI's convention.
fn number_formatter<M>(v: &FluentValue, _: &M) -> Option<String> {
    match v {
        FluentValue::Number(n) if n.options.minimum_fraction_digits.is_none() => {
            let decimals = if n.value.fract() == 0.0 { 0 } else { 3 };
            Some(format_num(n.value, decimals, num_locale()))
        }
        _ => None,
    }
}

/// Builds the bundle of a language; resource errors are reported, not fatal
/// (the tests in this module assert there are none).
pub fn build_bundle(lang: Lang) -> (Bundle, Vec<String>) {
    let id: unic_langid::LanguageIdentifier = lang.tag().parse().unwrap_or_default();
    let mut b = Bundle::new_concurrent(vec![id]);
    b.set_use_isolating(false);
    b.set_formatter(Some(number_formatter));
    let mut errors = Vec::new();
    for (area, src) in sources(lang) {
        let res = match FluentResource::try_new(src.to_string()) {
            Ok(r) => r,
            Err((r, errs)) => {
                errors.extend(errs.iter().map(|e| format!("{}/{area}.ftl: {e:?}", lang.tag())));
                r
            }
        };
        if let Err(errs) = b.add_resource(res) {
            errors.extend(errs.iter().map(|e| format!("{}/{area}.ftl: {e:?}", lang.tag())));
        }
    }
    (b, errors)
}

static BUNDLES: LazyLock<Vec<Bundle>> = LazyLock::new(|| Lang::ALL.iter().map(|l| build_bundle(*l).0).collect());

fn bundle(l: Lang) -> &'static Bundle {
    &BUNDLES[l.index()]
}

// ── Pattern-pack messages ───────────────────────────────

/// The bundled pack's Fluent sources (`i18n/<lang>/*.ftl`), straight from the
/// embedded files (no pack parse).
pub fn default_pack_messages() -> Vec<(Lang, String)> {
    crate::core::default_pack_files::FILES
        .iter()
        .filter_map(|(path, bytes)| {
            let rest = path.strip_prefix("i18n/")?;
            let (lang, file) = rest.split_once('/')?;
            if !file.ends_with(".ftl") {
                return None;
            }
            Some((Lang::from_tag(lang)?, String::from_utf8_lossy(bytes).into_owned()))
        })
        .collect()
}

/// Builds the pack bundles from sources in load order: a later source's
/// message replaces an earlier one with the same id (later packs shadow).
pub fn build_pack_bundles(sources: &[(Lang, String)]) -> (Vec<Bundle>, Vec<String>) {
    let mut errors = Vec::new();
    let bundles = Lang::ALL.map(|lang| {
        let id: unic_langid::LanguageIdentifier = lang.tag().parse().unwrap_or_default();
        let mut b = Bundle::new_concurrent(vec![id]);
        b.set_use_isolating(false);
        b.set_formatter(Some(number_formatter));
        for (l, src) in sources {
            if *l != lang {
                continue;
            }
            let res = match FluentResource::try_new(src.clone()) {
                Ok(r) => r,
                Err((r, errs)) => {
                    errors.extend(errs.iter().map(|e| format!("pack {}: {e:?}", lang.tag())));
                    r
                }
            };
            b.add_resource_overriding(res);
        }
        b
    });
    (bundles.into_iter().collect(), errors)
}

static PACK_BUNDLES: LazyLock<std::sync::RwLock<Vec<Bundle>>> =
    LazyLock::new(|| std::sync::RwLock::new(build_pack_bundles(&default_pack_messages()).0));

/// Replaces the Pattern-pack messages (the bundled pack's plus user packs',
/// in load order); the UI bumps its i18n signal so strings re-render.
pub fn set_pack_messages(sources: &[(Lang, String)]) {
    let (b, _) = build_pack_bundles(sources);
    if let Ok(mut w) = PACK_BUNDLES.write() {
        *w = b;
    }
}

fn pack_lookup(l: Lang, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    let r = PACK_BUNDLES.read().ok()?;
    lookup_in(&r[l.index()], id, args)
}

/// Whether a pack message exists in a language.
pub fn has_pack_message(l: Lang, id: &str) -> bool {
    PACK_BUNDLES.read().is_ok_and(|r| r[l.index()].get_message(id).is_some_and(|m| m.value().is_some()))
}

fn lookup(l: Lang, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    lookup_in(bundle(l), id, args).or_else(|| pack_lookup(l, id, args))
}

fn lookup_in(b: &Bundle, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    let (mid, attr) = match id.split_once('.') {
        Some((m, a)) => (m, Some(a)),
        None => (id, None),
    };
    let msg = b.get_message(mid)?;
    let pattern = match attr {
        Some(a) => msg.get_attribute(a)?.value(),
        None => msg.value()?,
    };
    let mut errors = Vec::new();
    Some(b.format_pattern(pattern, args, &mut errors).into_owned())
}

/// A message without arguments in a given language, without subscribing the
/// caller to language changes (parsers reading every language's words).
pub fn message_in(l: Lang, id: &str) -> Option<String> {
    lookup_in(bundle(l), id, None)
}

/// Whether a message (or `msg.attr`) exists in a language.
pub fn has_message(l: Lang, id: &str) -> bool {
    let b = bundle(l);
    let (mid, attr) = match id.split_once('.') {
        Some((m, a)) => (m, Some(a)),
        None => (id, None),
    };
    b.get_message(mid).is_some_and(|m| match attr {
        Some(a) => m.get_attribute(a).is_some(),
        None => m.value().is_some(),
    })
}

// ── public lookup API ──────────────────────────────────────────────────

/// A message argument.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// An integer (selects plurals; formatted with grouping).
    Num(i64),
    /// Text, already localised by the caller (or a selector key).
    Str(String),
}

impl fmt::Display for Arg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Arg::Num(n) => write!(f, "{n}"),
            Arg::Str(s) => f.write_str(s),
        }
    }
}

macro_rules! arg_from_int {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg {
            fn from(v: $t) -> Arg {
                Arg::Num(v as i64)
            }
        }
    )*};
}
arg_from_int!(i8, i32, i64, u8, u16, u32, u64, usize);

impl From<&str> for Arg {
    fn from(v: &str) -> Arg {
        Arg::Str(v.to_string())
    }
}

impl From<String> for Arg {
    fn from(v: String) -> Arg {
        Arg::Str(v)
    }
}

impl From<bool> for Arg {
    /// Booleans select `[true]` / `[false]` variants.
    fn from(v: bool) -> Arg {
        Arg::Str(if v { "true" } else { "false" }.to_string())
    }
}

/// A message id with arguments, rendered on demand (history labels, announcements).
#[derive(Clone, Debug, PartialEq)]
pub struct Msg {
    /// Fluent id.
    pub id: &'static str,
    /// Named arguments.
    pub args: Vec<(&'static str, Arg)>,
}

impl Msg {
    /// A message without arguments.
    pub fn new(id: &'static str) -> Msg {
        Msg { id, args: Vec::new() }
    }

    /// Adds an argument.
    pub fn arg(mut self, name: &'static str, v: impl Into<Arg>) -> Msg {
        self.args.push((name, v.into()));
        self
    }

    /// Renders in the current language.
    pub fn render(&self) -> String {
        let args: Vec<(&str, Arg)> = self.args.iter().map(|(k, v)| (*k, v.clone())).collect();
        tf(self.id, &args)
    }
}

/// Looks up a message without arguments; unknown ids render as the id itself.
pub fn t(id: &str) -> String {
    tf(id, &[])
}

/// Looks up a message with named arguments in the current language.
pub fn tf(id: &str, args: &[(&str, Arg)]) -> String {
    observe();
    let fargs = (!args.is_empty()).then(|| {
        let mut a = FluentArgs::with_capacity(args.len());
        for (k, v) in args {
            match v {
                Arg::Num(n) => a.set(*k, FluentValue::from(*n)),
                Arg::Str(s) => a.set(*k, FluentValue::from(s.clone())),
            }
        }
        a
    });
    let l = lang();
    lookup(l, id, fargs.as_ref())
        .or_else(|| if l == Lang::En { None } else { lookup(Lang::En, id, fargs.as_ref()) })
        .unwrap_or_else(|| id.to_string())
}

/// `t!("id")` or `t!("id", n = 3, kind = "Horizontal")`.
#[macro_export]
macro_rules! t {
    ($id:expr) => {
        $crate::i18n::t($id)
    };
    ($id:expr, $($k:ident = $v:expr),+ $(,)?) => {
        $crate::i18n::tf($id, &[$((stringify!($k), $crate::i18n::Arg::from($v))),+])
    };
}

/// The one function for showing a number in the UI language.
pub fn num(v: f64, decimals: u8) -> String {
    format_num(v, decimals, num_locale())
}

/// Display units for lengths (pref `ui.units`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LengthUnit {
    /// Millimetres (2 decimals).
    #[default]
    Mm,
    /// Inches (3 decimals).
    In,
}

impl LengthUnit {
    /// Pref value.
    pub const fn key(self) -> &'static str {
        match self {
            LengthUnit::Mm => "mm",
            LengthUnit::In => "in",
        }
    }

    /// Inverse of [`Self::key`].
    pub fn from_key(k: &str) -> Option<LengthUnit> {
        match k {
            "mm" => Some(LengthUnit::Mm),
            "in" => Some(LengthUnit::In),
            _ => None,
        }
    }

    /// The unit label message id.
    pub const fn label_id(self) -> &'static str {
        match self {
            LengthUnit::Mm => "unit-mm",
            LengthUnit::In => "unit-in",
        }
    }
}

static UNITS: AtomicU8 = AtomicU8::new(0);

/// Sets the display unit for lengths.
pub fn set_length_unit(u: LengthUnit) {
    UNITS.store(u as u8, Ordering::Relaxed);
}

/// The display unit for lengths.
pub fn length_unit() -> LengthUnit {
    if UNITS.load(Ordering::Relaxed) == 1 { LengthUnit::In } else { LengthUnit::Mm }
}

/// A length in mm as a number in the display unit, without the unit:
/// mm with at most `mm_decimals` decimals, inches with 3.
pub fn length_value(mm: f64, mm_decimals: u8) -> String {
    match length_unit() {
        LengthUnit::Mm => num(mm, mm_decimals),
        LengthUnit::In => num(mm / 25.4, 3),
    }
}

/// A length in mm with its unit, in the display unit (`89 mm`, `3,504 in`).
pub fn length(mm: f64, mm_decimals: u8) -> String {
    format!("{}\u{a0}{}", length_value(mm, mm_decimals), t(length_unit().label_id()))
}

#[cfg(test)]
mod tests;
