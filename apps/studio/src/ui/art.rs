//! Art hooks in the editor (light): the Style panel's variable-width,
//! deformation and Ornament ring presets, and the glyph picker of Zoomorph
//! Terminations.
//! Small components on purpose (web-release.md: one large template broke the
//! route-split build).

use dioxus::prelude::*;

use super::ctl::use_ctl;
use super::style_panel::{choice_select, use_num_locale};
use crate::core::appearance::AppearanceAction;
use crate::core::state::Action;
use crate::core::style_edit::{
    DeformChoice, PatternChoice, RingChoice, ShadeChoice, StyleEdit, SwellChoice, TaperChoice, bevel_of, deform_of,
    depth_of, region_pattern_of, ribbon_pattern_of, ring_of, swell_of, taper_of,
};
use crate::i18n::t;

/// Compact summaries show only enabled settings, with their field names so
/// repeated values such as “Soft” remain meaningful when collapsed.
fn enabled_summary(settings: &[(&str, &str, bool)]) -> String {
    let values: Vec<_> = settings
        .iter()
        .filter(|(_, _, enabled)| *enabled)
        .map(|(field, value, _)| format!("{}: {}", t(field), t(value)))
        .collect();
    if values.is_empty() { t("art-off") } else { values.join(" · ") }
}

pub(super) fn art_summary(style: &knotwork_geom::Style) -> String {
    let (taper, swell, deform, ring) = (taper_of(style), swell_of(style), deform_of(style), ring_of(style));
    enabled_summary(&[
        ("style-taper", taper.label_id(), taper != TaperChoice::Off),
        ("style-swell", swell.label_id(), swell != SwellChoice::Off),
        ("style-deformation", deform.label_id(), deform != DeformChoice::None),
        ("style-ring", ring.label_id(), ring != RingChoice::None),
    ])
}

pub(super) fn effects_summary(style: &knotwork_geom::Style) -> String {
    let (rib, reg, bev, dep) = (ribbon_pattern_of(style), region_pattern_of(style), bevel_of(style), depth_of(style));
    enabled_summary(&[
        ("style-ribbon-pattern", rib.label_id(), rib != PatternChoice::Off),
        ("style-region-pattern", reg.label_id(), reg != PatternChoice::Off),
        ("style-bevel", bev.label_id(), bev != ShadeChoice::Off),
        ("style-depth", dep.label_id(), dep != ShadeChoice::Off),
    ])
}

/// Taper, swell, deformation and Ornament ring presets
/// for the open Style.
#[component]
pub fn ArtControls() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let (taper, swell, deform, ring) = {
        let s = ctl.session.read();
        let st = &s.doc.document.style;
        (taper_of(st), swell_of(st), deform_of(st), ring_of(st))
    };
    let edit = move |e: StyleEdit| ctl.act(Action::Appearance(AppearanceAction::Style(e, loc)));
    rsx! {
        div { class: "flex flex-col gap-2 text-sm", id: "style-art", role: "group", aria_label: t("style-art"),
            {choice_select("style-taper", "style-taper", TaperChoice::ALL, taper, TaperChoice::key, TaperChoice::label_id, TaperChoice::from_key, Some(TaperChoice::Custom), move |c| edit(StyleEdit::Taper(c)))}
            {choice_select("style-swell", "style-swell", SwellChoice::ALL, swell, SwellChoice::key, SwellChoice::label_id, SwellChoice::from_key, Some(SwellChoice::Custom), move |c| edit(StyleEdit::Swell(c)))}
            {choice_select("style-deformation", "style-deformation", DeformChoice::ALL, deform, DeformChoice::key, DeformChoice::label_id, DeformChoice::from_key, Some(DeformChoice::Custom), move |c| edit(StyleEdit::Deform(c)))}
            {choice_select("style-ring", "style-ring", RingChoice::ALL, ring, RingChoice::key, RingChoice::label_id, RingChoice::from_key, Some(RingChoice::Custom), move |c| edit(StyleEdit::Ring(c)))}
        }
    }
}

/// Surface effects: Ribbon and Region patterns, bevel and
/// the 3D look, as presets.
#[component]
pub fn EffectsControls() -> Element {
    let ctl = use_ctl();
    let loc = use_num_locale();
    let (rib, reg, bev, dep) = {
        let s = ctl.session.read();
        let st = &s.doc.document.style;
        (ribbon_pattern_of(st), region_pattern_of(st), bevel_of(st), depth_of(st))
    };
    let edit = move |e: StyleEdit| ctl.act(Action::Appearance(AppearanceAction::Style(e, loc)));
    let p = PatternChoice::ALL;
    let s = ShadeChoice::ALL;
    rsx! {
        div { class: "flex flex-col gap-2 text-sm", id: "style-effects", role: "group", aria_label: t("style-effects"),
            {choice_select("style-ribbon-pattern", "style-ribbon-pattern", p, rib, PatternChoice::key, PatternChoice::label_id, PatternChoice::from_key, Some(PatternChoice::Custom), move |c| edit(StyleEdit::RibbonPattern(c)))}
            {choice_select("style-region-pattern", "style-region-pattern", p, reg, PatternChoice::key, PatternChoice::label_id, PatternChoice::from_key, Some(PatternChoice::Custom), move |c| edit(StyleEdit::RegionPattern(c)))}
            {choice_select("style-bevel", "style-bevel", s, bev, ShadeChoice::key, ShadeChoice::label_id, ShadeChoice::from_key, Some(ShadeChoice::Custom), move |c| edit(StyleEdit::Bevel(c)))}
            {choice_select("style-depth", "style-depth", s, dep, ShadeChoice::key, ShadeChoice::label_id, ShadeChoice::from_key, Some(ShadeChoice::Custom), move |c| edit(StyleEdit::Depth(c)))}
        }
    }
}

/// A Zoomorph glyph reference (`id[;mirror]`): a list of the built-in and
/// installed pack glyphs, and Mirror.
#[component]
pub fn GlyphPicker(id: String, value: String, on_change: EventHandler<String>) -> Element {
    let r = knotwork_geom::GlyphRef::parse(&value);
    let mut choices = crate::core::packs::glyph_choices();
    if !r.id.is_empty() && !choices.iter().any(|(g, _)| *g == r.id) {
        // A glyph that is not installed stays selectable (it draws as a Point).
        choices.push((r.id.clone(), r.id.clone()));
    }
    let (rid, rid2) = (r.clone(), r.clone());
    let mirror_id = format!("{id}-mirror");
    rsx! {
        select {
            id: "{id}",
            class: "select select-sm w-auto",
            aria_label: t("termination-glyph"),
            onchange: move |e| {
                let mut n = rid.clone();
                n.id = e.value();
                on_change.call(n.to_string());
            },
            for (g, title) in choices {
                option { key: "{g}", value: "{g}", selected: g == r.id, "{title}" }
            }
        }
        label { class: "label cursor-pointer gap-2",
            input {
                r#type: "checkbox",
                class: "checkbox checkbox-sm",
                id: "{mirror_id}",
                checked: r.mirror,
                onchange: move |e| {
                    let mut n = rid2.clone();
                    n.mirror = e.checked();
                    on_change.call(n.to_string());
                },
            }
            {t("glyph-mirror")}
        }
    }
}
