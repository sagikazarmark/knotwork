//! App-level preferences that are not Editor settings: UI
//! language, decimal separator, length units, appearance, high contrast, reduced
//! motion, dyslexia preset and UI scale. Stored as `knotwork-platform` Prefs
//! keys (never in the Document); this module loads, saves and applies them
//! (i18n state, `<html lang>`, `data-theme` and classes). Pure.

use crate::core::quantity::NumLocale;
use crate::i18n::{self, Lang, LengthUnit};

/// The Prefs keys.
pub mod keys {
    /// `en` / `hu`; absent = follow the platform locale.
    pub const LANG: &str = "ui.lang";
    /// `point` / `comma`; absent = follow the language.
    pub const DECIMAL: &str = "ui.decimal";
    /// `mm` / `in`.
    pub const UNITS: &str = "ui.units";
    /// `light` / `dark`; absent = follow `prefers-color-scheme`.
    pub const APPEARANCE: &str = "ui.appearance";
    /// `true` / `false`.
    pub const HIGH_CONTRAST: &str = "ui.high_contrast";
    /// `reduce` / `full`; absent = follow `prefers-reduced-motion`.
    pub const MOTION: &str = "ui.reduced_motion";
    /// `true` / `false`.
    pub const DYSLEXIA: &str = "ui.dyslexia";
    /// UI scale in percent, 100–200.
    pub const SCALE: &str = "ui.scale";
}

/// The decimal separator choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Decimal {
    /// The language's convention.
    #[default]
    Follow,
    /// `1,234.5`.
    Point,
    /// `1 234,5`.
    Comma,
}

impl Decimal {
    /// Pref / `<select>` value.
    pub const fn key(self) -> &'static str {
        match self {
            Decimal::Follow => "follow",
            Decimal::Point => "point",
            Decimal::Comma => "comma",
        }
    }

    /// Inverse of [`Self::key`] (unknown → Follow).
    pub fn from_key(k: &str) -> Decimal {
        match k {
            "point" => Decimal::Point,
            "comma" => Decimal::Comma,
            _ => Decimal::Follow,
        }
    }
}

/// UI appearance, independent of Document colours and the high-contrast override.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Appearance {
    /// Follow the system, including changes while the app is open.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl Appearance {
    /// Pref / `<select>` value.
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Inverse of [`Self::key`] (unknown → System).
    pub fn from_key(key: &str) -> Self {
        match key {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }
}

/// Reduced motion: follow the system media query, or force.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Motion {
    /// `prefers-reduced-motion` decides.
    #[default]
    Follow,
    /// Always reduced.
    Reduce,
    /// Never reduced.
    Full,
}

impl Motion {
    /// Pref / `<select>` value.
    pub const fn key(self) -> &'static str {
        match self {
            Motion::Follow => "follow",
            Motion::Reduce => "reduce",
            Motion::Full => "full",
        }
    }

    /// Inverse of [`Self::key`] (unknown → Follow).
    pub fn from_key(k: &str) -> Motion {
        match k {
            "reduce" => Motion::Reduce,
            "full" => Motion::Full,
            _ => Motion::Follow,
        }
    }
}

/// UI scale steps offered in Settings (percent).
pub const SCALES: [u16; 5] = [100, 125, 150, 175, 200];

/// The app-level preferences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiPrefs {
    /// The chosen language; `None` follows the platform locale.
    pub lang: Option<Lang>,
    /// Decimal separator.
    pub decimal: Decimal,
    /// Length display unit.
    pub units: LengthUnit,
    /// UI appearance; never changes the Document's Style.
    pub appearance: Appearance,
    /// High-contrast UI theme.
    pub high_contrast: bool,
    /// Reduced motion.
    pub motion: Motion,
    /// Dyslexia preset.
    pub dyslexia: bool,
    /// UI scale, percent.
    pub scale: u16,
}

impl Default for UiPrefs {
    fn default() -> Self {
        UiPrefs {
            lang: None,
            decimal: Decimal::Follow,
            units: LengthUnit::Mm,
            appearance: Appearance::System,
            high_contrast: false,
            motion: Motion::Follow,
            dyslexia: false,
            scale: 100,
        }
    }
}

impl UiPrefs {
    /// Reads the keys through `get`; unknown or missing values keep the default.
    pub fn load(get: impl Fn(&str) -> Option<String>) -> UiPrefs {
        let d = UiPrefs::default();
        let flag = |k: &str| get(k).map(|v| v == "true");
        UiPrefs {
            lang: get(keys::LANG).as_deref().and_then(Lang::from_tag),
            decimal: get(keys::DECIMAL).as_deref().map_or(d.decimal, Decimal::from_key),
            units: get(keys::UNITS).as_deref().and_then(LengthUnit::from_key).unwrap_or(d.units),
            appearance: get(keys::APPEARANCE).as_deref().map_or(d.appearance, Appearance::from_key),
            high_contrast: flag(keys::HIGH_CONTRAST).unwrap_or(d.high_contrast),
            motion: get(keys::MOTION).as_deref().map_or(d.motion, Motion::from_key),
            dyslexia: flag(keys::DYSLEXIA).unwrap_or(d.dyslexia),
            scale: get(keys::SCALE)
                .and_then(|v| v.parse::<u16>().ok())
                .filter(|s| (100..=200).contains(s))
                .unwrap_or(d.scale),
        }
    }

    /// The keys to write: `Some(value)` sets, `None` removes (a default that
    /// follows something else is stored as absent).
    pub fn entries(&self) -> Vec<(&'static str, Option<String>)> {
        vec![
            (keys::LANG, self.lang.map(|l| l.tag().to_string())),
            (keys::DECIMAL, (self.decimal != Decimal::Follow).then(|| self.decimal.key().to_string())),
            (keys::UNITS, Some(self.units.key().to_string())),
            (keys::APPEARANCE, (self.appearance != Appearance::System).then(|| self.appearance.key().to_string())),
            (keys::HIGH_CONTRAST, Some(self.high_contrast.to_string())),
            (keys::MOTION, (self.motion != Motion::Follow).then(|| self.motion.key().to_string())),
            (keys::DYSLEXIA, Some(self.dyslexia.to_string())),
            (keys::SCALE, Some(self.scale.to_string())),
        ]
    }

    /// The language in effect (Prefs → platform locales, most
    /// preferred first → en).
    pub fn effective_lang(&self, platform_locales: &[impl AsRef<str>]) -> Lang {
        Lang::resolve(self.lang.map(Lang::tag), platform_locales)
    }

    /// Sets the process-wide i18n state (language, decimal, units).
    pub fn apply(&self, platform_locales: &[impl AsRef<str>]) {
        i18n::set_lang(self.effective_lang(platform_locales));
        i18n::set_decimal_override(match self.decimal {
            Decimal::Follow => None,
            Decimal::Point => Some(NumLocale::Point),
            Decimal::Comma => Some(NumLocale::CommaSpace),
        });
        i18n::set_length_unit(self.units);
    }

    /// The classes set on `<html>` (`dyslexia`, `motion-reduce`,
    /// `motion-full`), orthogonal to the theme: the CSS keys `dyslexia` and
    /// `motion-*` off these; the theme is `data-theme` ([`Self::data_theme`]).
    pub fn root_classes(&self) -> Vec<&'static str> {
        let mut c = Vec::new();
        if self.dyslexia {
            c.push("dyslexia");
        }
        match self.motion {
            Motion::Follow => {}
            Motion::Reduce => c.push("motion-reduce"),
            Motion::Full => c.push("motion-full"),
        }
        c
    }

    /// The daisyUI theme on `<html data-theme>`. High contrast
    /// overrides appearance without replacing the user's stored choice.
    pub const fn data_theme(&self, system_dark: bool) -> &'static str {
        if self.high_contrast {
            "knot-hc"
        } else {
            match self.appearance {
                Appearance::Dark => "knot-dark",
                Appearance::System if system_dark => "knot-dark",
                _ => "knot-light",
            }
        }
    }

    /// JavaScript that applies the prefs to `<html>`: `lang`, `data-theme`,
    /// the root classes and the UI scale (a root `font-size`, every layout
    /// unit is rem). Replaces the previous media subscription on each call;
    /// a stale queued callback cannot undo a newer preference. The listener
    /// lives for the root document, so route changes need no special wiring.
    pub fn document_js(&self, lang: Lang) -> String {
        let all = ["dyslexia", "motion-reduce", "motion-full"];
        let on = self.root_classes();
        let mut js = format!("var h = document.documentElement; h.lang = '{}';", lang.tag());
        js.push_str(" if (window.__knotAppearanceCleanup) window.__knotAppearanceCleanup();");
        if self.appearance == Appearance::System && !self.high_contrast {
            js.push_str(
                r#"
                var media = typeof window.matchMedia === 'function'
                    ? window.matchMedia('(prefers-color-scheme: dark)') : null;
                var active = true;
                var applyTheme = function () {
                    if (active) h.setAttribute('data-theme', media && media.matches ? 'knot-dark' : 'knot-light');
                };
                applyTheme();
                if (media && media.addEventListener) media.addEventListener('change', applyTheme);
                else if (media && media.addListener) media.addListener(applyTheme);
                window.__knotAppearanceCleanup = function () {
                    active = false;
                    if (media && media.removeEventListener) media.removeEventListener('change', applyTheme);
                    else if (media && media.removeListener) media.removeListener(applyTheme);
                    window.__knotAppearanceCleanup = null;
                };
                "#,
            );
        } else {
            js.push_str(&format!(" h.setAttribute('data-theme', '{}');", self.data_theme(false)));
        }
        for c in all {
            js.push_str(&format!(" h.classList.toggle('{c}', {});", on.contains(&c)));
        }
        js.push_str(&format!(" h.style.fontSize = '{}px'; return true;", 14 * u32::from(self.scale) / 100));
        js
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn round_trip_through_entries() {
        let p = UiPrefs {
            lang: Some(Lang::Hu),
            decimal: Decimal::Comma,
            units: LengthUnit::In,
            appearance: Appearance::Dark,
            high_contrast: true,
            motion: Motion::Reduce,
            dyslexia: true,
            scale: 150,
        };
        let store: HashMap<&str, String> = p.entries().into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect();
        assert_eq!(UiPrefs::load(|k| store.get(k).cloned()), p);
        // Defaults store "follow" choices as absent keys.
        let d = UiPrefs::default();
        let absent: Vec<&str> = d.entries().into_iter().filter(|(_, v)| v.is_none()).map(|(k, _)| k).collect();
        assert_eq!(absent, vec![keys::LANG, keys::DECIMAL, keys::APPEARANCE, keys::MOTION]);
        assert_eq!(UiPrefs::load(|_| None), d);
    }

    #[test]
    fn bad_values_keep_defaults() {
        let p = UiPrefs::load(|k| Some(if k == keys::SCALE { "900".into() } else { "nonsense".into() }));
        assert_eq!(p.scale, 100);
        assert_eq!(p.lang, None);
        assert_eq!(p.units, LengthUnit::Mm);
        assert_eq!(p.appearance, Appearance::System);
        assert!(!p.high_contrast);
    }

    #[test]
    fn language_selection_excludes_drafts() {
        let mut p = UiPrefs::default();
        assert_eq!(p.effective_lang(&["hu-HU"]), Lang::En);
        assert_eq!(p.effective_lang(&["pt-PT"]), Lang::En);
        assert_eq!(p.effective_lang(&["pt-PT", "es-MX", "en"]), Lang::En);
        assert_eq!(p.effective_lang(&["fr-CA"]), Lang::En);
        p.lang = Some(Lang::Hu);
        assert_eq!(p.effective_lang(&["hu-HU"]), Lang::En);
        p.lang = Some(Lang::En);
        assert_eq!(p.effective_lang(&["hu-HU"]), Lang::En);
    }

    #[test]
    fn document_js_sets_lang_theme_classes_and_scale() {
        let p = UiPrefs { high_contrast: true, motion: Motion::Reduce, scale: 200, ..UiPrefs::default() };
        let js = p.document_js(Lang::Hu);
        assert!(js.contains("h.lang = 'hu'"));
        assert!(js.contains("h.setAttribute('data-theme', 'knot-hc')"));
        assert!(js.contains("toggle('dyslexia', false)"));
        assert!(js.contains("toggle('motion-reduce', true)"));
        assert!(js.contains("'28px'"));
        // The theme is the attribute alone; no class mirrors it.
        assert!(!js.contains("theme-hc"));
        assert_eq!(p.root_classes(), ["motion-reduce"]);
    }

    #[test]
    fn appearance_follows_system_with_independent_high_contrast_override() {
        let p = UiPrefs::default();
        assert_eq!(p.data_theme(false), "knot-light");
        assert_eq!(p.data_theme(true), "knot-dark");
        assert!(p.root_classes().is_empty());
        for appearance in [Appearance::System, Appearance::Light, Appearance::Dark] {
            let mut p = UiPrefs { appearance, ..UiPrefs::default() };
            for dark in [false, true] {
                let theme = p.data_theme(dark);
                p.high_contrast = true;
                assert_eq!(p.data_theme(dark), "knot-hc");
                p.high_contrast = false;
                assert_eq!(p.data_theme(dark), theme);
                assert_eq!(p.appearance, appearance);
            }
        }
    }

    #[test]
    fn appearance_round_trips_and_old_prefs_keep_their_overrides() {
        for appearance in [Appearance::System, Appearance::Light, Appearance::Dark] {
            let p = UiPrefs { appearance, ..UiPrefs::default() };
            let store: HashMap<_, _> = p.entries().into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect();
            assert_eq!(UiPrefs::load(|k| store.get(k).cloned()), p);
        }
        let old = UiPrefs::load(|k| match k {
            keys::HIGH_CONTRAST | keys::DYSLEXIA => Some("true".into()),
            keys::SCALE => Some("150".into()),
            _ => None,
        });
        assert_eq!(old.appearance, Appearance::System);
        assert_eq!(old.data_theme(true), "knot-hc");
        assert!(old.dyslexia);
        assert_eq!(old.scale, 150);
    }
}
