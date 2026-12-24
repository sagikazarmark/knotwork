//! `/settings` for the app-level preferences, and
//! the language picker of the menu bar. Every control writes its Prefs key
//! at once; a language change re-renders the whole UI without a reload.
//! The route is a dialog over the Editor (a leaf of `ui::EditorLayout`), so
//! what a control changes — language, UI scale, contrast, the dyslexia
//! preset — is seen on the editor behind it as it is set.

use dioxus::prelude::*;
use dioxus_icons::lucide;

use super::Route;
use super::icons::icon_props;
use super::lifecycle::{Modal, ModalSize};
use super::prefs::use_prefs;
use crate::core::ui_prefs::{Appearance, Decimal, Motion, SCALES, UiPrefs};
use crate::i18n::{Lang, LengthUnit, REVIEWED, num, t, tf};

const APPEARANCES: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

fn theme_label(choice: Option<Appearance>) -> &'static str {
    match choice {
        Some(Appearance::System) => "settings-appearance-system",
        Some(Appearance::Light) => "settings-appearance-light",
        Some(Appearance::Dark) => "settings-appearance-dark",
        None => "settings-high-contrast",
    }
}

fn theme_icon(choice: Option<Appearance>) -> Element {
    match choice {
        Some(Appearance::System) => rsx! { lucide::SunMoon { ..icon_props() } },
        Some(Appearance::Light) => rsx! { lucide::Sun { ..icon_props() } },
        Some(Appearance::Dark) => rsx! { lucide::Moon { ..icon_props() } },
        None => rsx! { lucide::Contrast { ..icon_props() } },
    }
}

/// Quick access on Home and in the editor. High contrast overrides the stored
/// appearance, just as in Settings; choosing a regular theme clears the override.
#[component]
pub fn ThemeSwitcher() -> Element {
    let prefs = use_prefs();
    let p = prefs.prefs.read();
    let current = (!p.high_contrast).then_some(p.appearance);
    let title = format!("{}: {}", t("settings-appearance"), t(theme_label(current)));
    rsx! {
        details { class: "studio-dropdown theme-switcher", "data-studio-menu": "true",
            summary {
                class: "btn btn-sm btn-square btn-ghost", title: "{title}", aria_label: "{title}",
                aria_haspopup: "menu", aria_controls: "theme-menu",
                {theme_icon(current)}
            }
            ul { id: "theme-menu", class: "knot-popover menu bg-base-100 rounded-box shadow-lg",
                role: "menu", aria_label: t("settings-appearance"), "data-testid": "popover",
                for choice in APPEARANCES.into_iter().map(Some).chain([None]) {
                    li { role: "none",
                        button {
                            r#type: "button", role: "menuitemradio", aria_checked: current == choice,
                            onclick: move |_| prefs.update(|p| {
                                p.high_contrast = choice.is_none();
                                if let Some(a) = choice { p.appearance = a; }
                            }),
                            {theme_icon(choice)}
                            span { {t(theme_label(choice))} }
                            if current == choice { lucide::Check { ..icon_props() } }
                        }
                    }
                }
            }
        }
    }
}

/// The language `<select>` (menu bar and Settings), offering only reviewed
/// translations (`locales/STATUS.md`). `ghost` (the default) is the borderless
/// look of the menu bars; Settings shows it as an ordinary select.
#[component]
pub fn LanguagePicker(id: String, #[props(default = true)] ghost: bool) -> Element {
    let prefs = use_prefs();
    let lang = prefs.lang();
    rsx! {
        select {
            id: "{id}",
            class: if ghost { "select select-sm select-ghost w-auto" } else { "select select-sm w-auto" },
            aria_label: t("ui-language"),
            onchange: move |e| {
                if let Some(l) = Lang::from_tag(&e.value()).filter(|l| !l.is_draft()) {
                    prefs.update(|p| p.lang = Some(l));
                }
            },
            for l in REVIEWED.iter().copied() {
                option { key: "{l.tag()}", value: l.tag(), lang: l.tag(), selected: l == lang, "{l.picker_label()}" }
            }
        }
    }
}

/// One settings row: a label (or switch) and its control, a note wrapping
/// below (`basis-full` on the note).
const ROW: &str = "flex flex-wrap items-center gap-2 my-2";
/// The row's leading label, so the controls line up.
const ROW_LABEL: &str = "label min-w-48 text-base-content";
/// A section heading.
const H2: &str = "text-lg font-semibold mt-4 mb-2";
/// A note below a control.
const NOTE: &str = "basis-full text-sm text-knot-muted m-0";

/// The Settings dialog; ×, Esc, Close or the browser's back button return to the Editor.
#[component]
pub fn SettingsDialog() -> Element {
    let prefs = use_prefs();
    let nav = navigator();
    let p = prefs.prefs.read().clone();
    let sample = num(1234.5, 1);
    let reset = move |_| prefs.update(|p| *p = UiPrefs::default());
    let close = move |_| {
        nav.push(Route::Editor {});
    };
    rsx! {
        Modal { title: t("route-settings"), size: ModalSize::Wide, onclose: move |_| { nav.push(Route::Editor {}); },
            footer: rsx! {
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm me-auto", onclick: reset, {t("settings-reset")} }
                    button { r#type: "button", class: "btn btn-sm btn-primary", onclick: close, {t("ui-close")} }
                }
            },
            if *prefs.persistence_failed.read() {
                div { role: "alert", class: "alert alert-error",
                    span { {t("settings-persistence-failed")} }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| prefs.retry_persistence(), {t("settings-persistence-retry")} }
                }
            } else {
                p { class: "text-sm text-knot-muted m-0", {t("settings-intro")} }
            }
            section { aria_labelledby: "settings-lang",
                h2 { id: "settings-lang", class: "{H2}", {t("settings-section-language")} }
                div { class: "{ROW}",
                    label { class: "{ROW_LABEL}", r#for: "set-lang", {t("ui-language")} }
                    LanguagePicker { id: "set-lang", ghost: false }
                }
                if prefs.lang().is_draft() {
                    p { class: "text-sm text-knot-muted", {t("settings-language-draft-note")} }
                }
                div { class: "{ROW}",
                    label { class: "{ROW_LABEL}", r#for: "set-decimal", {t("settings-decimal")} }
                    select {
                        id: "set-decimal",
                        class: "select select-sm w-auto",
                        onchange: move |e| prefs.update(|p| p.decimal = Decimal::from_key(&e.value())),
                        for (d, id) in [(Decimal::Follow, "settings-decimal-follow"), (Decimal::Point, "settings-decimal-point"), (Decimal::Comma, "settings-decimal-comma")] {
                            option { key: "{d.key()}", value: d.key(), selected: p.decimal == d, {t(id)} }
                        }
                    }
                    span { class: "text-sm text-knot-muted", {tf("settings-example", &[("sample", sample.into())])} }
                }
                div { class: "{ROW}",
                    label { class: "{ROW_LABEL}", r#for: "set-units", {t("settings-units")} }
                    select {
                        id: "set-units",
                        class: "select select-sm w-auto",
                        onchange: move |e| {
                            if let Some(u) = LengthUnit::from_key(&e.value()) {
                                prefs.update(|p| p.units = u);
                            }
                        },
                        for (u, id) in [(LengthUnit::Mm, "settings-units-mm"), (LengthUnit::In, "settings-units-in")] {
                            option { key: "{u.key()}", value: u.key(), selected: p.units == u, {t(id)} }
                        }
                    }
                }
            }
            section { aria_labelledby: "settings-display",
                h2 { id: "settings-display", class: "{H2}", {t("settings-section-display")} }
                div { class: "{ROW}",
                    label { class: "{ROW_LABEL}", r#for: "set-appearance", {t("settings-appearance")} }
                    select {
                        id: "set-appearance", class: "select select-sm w-auto",
                        aria_describedby: "set-appearance-note",
                        onchange: move |e| prefs.update(|p| p.appearance = Appearance::from_key(&e.value())),
                        for a in APPEARANCES {
                            option { key: "{a.key()}", value: a.key(), selected: p.appearance == a, {t(theme_label(Some(a)))} }
                        }
                    }
                    p { id: "set-appearance-note", class: "{NOTE}", {t("settings-appearance-note")} }
                }
                // The on/off preferences are switches (`toggle`); the choices stay selects.
                div { class: "{ROW}",
                    input {
                        id: "set-hc", r#type: "checkbox", class: "toggle toggle-sm", checked: p.high_contrast,
                        aria_describedby: "set-hc-note",
                        onchange: move |e| prefs.update(|p| p.high_contrast = e.checked()),
                    }
                    label { class: "label cursor-pointer text-base-content", r#for: "set-hc", {t("settings-high-contrast")} }
                    p { id: "set-hc-note", class: "{NOTE}", {t("settings-high-contrast.note")} }
                }
                div { class: "{ROW}",
                    label { class: "{ROW_LABEL}", r#for: "set-motion", {t("settings-reduced-motion")} }
                    select {
                        id: "set-motion",
                        class: "select select-sm w-auto",
                        onchange: move |e| prefs.update(|p| p.motion = Motion::from_key(&e.value())),
                        for (m, id) in [(Motion::Follow, "settings-motion-follow"), (Motion::Reduce, "settings-motion-on"), (Motion::Full, "settings-motion-off")] {
                            option { key: "{m.key()}", value: m.key(), selected: p.motion == m, {t(id)} }
                        }
                    }
                }
                div { class: "{ROW}",
                    input {
                        id: "set-dyslexia", r#type: "checkbox", class: "toggle toggle-sm", checked: p.dyslexia,
                        aria_describedby: "set-dyslexia-note",
                        onchange: move |e| prefs.update(|p| p.dyslexia = e.checked()),
                    }
                    label { class: "label cursor-pointer text-base-content", r#for: "set-dyslexia", {t("settings-dyslexia")} }
                    p { id: "set-dyslexia-note", class: "{NOTE}", {t("settings-dyslexia.note")} }
                }
                div { class: "{ROW}",
                    label { class: "{ROW_LABEL}", r#for: "set-scale", {t("settings-ui-scale")} }
                    select {
                        id: "set-scale",
                        class: "select select-sm w-auto",
                        onchange: move |e| {
                            if let Ok(s) = e.value().parse::<u16>() {
                                prefs.update(|p| p.scale = s);
                            }
                        },
                        for s in SCALES {
                            option { key: "{s}", value: "{s}", selected: p.scale == s, "{num(f64::from(s), 0)}%" }
                        }
                    }
                }
            }
            super::pwa::OfflineStatus {}
        }
    }
}
