//! Construction playback: Bain's eight steps drawn as
//! layers over the plait (steps 1–7) and the Design (step 8), with play /
//! pause, step back and forward, a scrubber, speed, loop, "show the maths"
//! and keyboard control. With reduced motion the steps change on demand
//! only. Announcements go through the polite live region.

use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_geom::format_number;

use super::ctl::use_ctl;
use super::icons::icon_props;
use crate::core::explain_text::fact_text;
use crate::core::playback::{PlaybackAction, PlaybackData, Speed, step};
use crate::core::state::Action;
use crate::core::ui_prefs::Motion;
use crate::i18n::{t, tf};

fn num(v: f64) -> String {
    format_number(v, 3)
}

/// One media-query subscription per mounted shell; disposed on route teardown.
pub const REDUCED_MOTION_JS: &str = r#"
window.__knotMotionDispose?.();
const query = window.matchMedia('(prefers-reduced-motion: reduce)');
let active = true;
const update = () => { if (active) dioxus.send(query.matches); };
query.addEventListener('change', update);
window.__knotMotionDispose = () => { active = false; query.removeEventListener('change', update); };
update();
"#;

/// Keeps the Session's reduced-motion flag in step with Settings and, when
/// they follow the system, `prefers-reduced-motion`.
pub fn use_reduced_motion_sync() {
    let ctl = use_ctl();
    let prefs = try_use_context::<super::prefs::PrefsCtl>();
    let mut system_reduced = use_signal(|| None);
    use_future(move || async move {
        let mut eval = document::eval(REDUCED_MOTION_JS);
        while let Ok(value) = eval.recv::<bool>().await {
            if *system_reduced.peek() != Some(value) {
                system_reduced.set(Some(value));
            }
        }
    });
    use_drop(|| {
        let _ = document::eval("window.__knotMotionDispose?.(); delete window.__knotMotionDispose; return true;");
    });
    use_effect(move || {
        let motion = prefs.map_or(Motion::Follow, |p| p.prefs.read().motion);
        let reduced = match motion {
            Motion::Reduce => true,
            Motion::Full => false,
            Motion::Follow => match system_reduced() {
                Some(reduced) => reduced,
                None => return,
            },
        };
        // Ctl::act reads workspace presence reactively before writing Session.
        // Dispatch outside this effect's tracking context, for both the initial
        // preference and subsequent OS changes, and skip unchanged state.
        spawn(async move {
            let changed = ctl.has_document() && ctl.session.peek().ui.reduced_motion != reduced;
            if changed {
                ctl.act(Action::SetReducedMotion(reduced));
            }
        });
    });
}

/// The player, over the canvas while open.
#[component]
pub fn PlaybackPanel() -> Element {
    let ctl = use_ctl();
    let glyph_revision = super::ctl::use_glyph_revision();
    // Float over the canvas on wide screens; dock below it on compact screens.
    let pb = use_memo(move || ctl.session.read().editor.playback);
    let reduced = use_memo(move || ctl.session.read().ui.reduced_motion);
    let counts_hidden = use_memo(move || ctl.session.read().editor.edu.counts_hidden);
    let revs = use_memo(move || {
        let s = ctl.session.read();
        (s.doc.design_rev, s.doc.style_rev)
    });
    let data = use_memo(move || {
        let _ = revs();
        let _ = glyph_revision();
        let s = ctl.session.peek();
        Rc::new(PlaybackData::build(s.doc.design(), &s.doc.document.style))
    });
    // The timer: one Tick per step interval while playing.
    use_future(move || async move {
        loop {
            let ms = ctl.session.peek().editor.playback.speed.interval_ms();
            super::lifecycle::sleep_ms(ms).await;
            let p = ctl.session.peek().editor.playback;
            if p.open && p.playing {
                ctl.act(Action::Playback(PlaybackAction::Tick));
            }
        }
    });
    let p = pb();
    if !p.open {
        return rsx! {};
    }
    let act = move |a: PlaybackAction| ctl.act(Action::Playback(a));
    let n = p.step;
    let play_label = t(if p.playing { "playback-pause" } else { "playback-play" });
    let st = step(n);
    let title = t(st.title_id);
    let caption = t(st.caption_id);
    let data = data();
    let keys = move |e: KeyboardEvent| {
        let a = match e.key() {
            Key::ArrowRight | Key::ArrowDown => Some(PlaybackAction::Next),
            Key::ArrowLeft | Key::ArrowUp => Some(PlaybackAction::Prev),
            Key::Home => Some(PlaybackAction::Seek(1)),
            Key::End => Some(PlaybackAction::Seek(8)),
            Key::Character(c) if c == " " || c == "k" => Some(if ctl.session.peek().editor.playback.playing {
                PlaybackAction::Pause
            } else {
                PlaybackAction::Play
            }),
            Key::Escape => Some(PlaybackAction::Close),
            _ => None,
        };
        if let Some(a) = a {
            e.prevent_default();
            e.stop_propagation();
            act(a);
        }
    };
    rsx! {
        section {
            class: "playback static min-[1024px]:absolute card card-border border-knot-border bg-base-100 shadow-lg p-3 overflow-auto",
            "data-testid": "playback",
            role: "region",
            aria_labelledby: "playback-title",
            "data-step": "{n}",
            onkeydown: move |e| {
                if e.key() == Key::Escape {
                    e.stop_propagation();
                    act(PlaybackAction::Close);
                }
            },
            header { class: "sticky top-0 z-10 flex items-center gap-2 mb-2 bg-base-100",
                h2 { id: "playback-title", class: "text-base font-semibold m-0 flex-1", {t("playback-title")} }
                button { r#type: "button", class: "btn btn-sm btn-circle btn-ghost", aria_label: t("ui-close"), onclick: move |_| act(PlaybackAction::Close), lucide::X { ..icon_props() } }
            }
            match data.as_ref() {
                Ok(d) => {
                    let vb = d.view_box;
                    let layers = d.step(n);
                    let facts: Vec<(&'static str, String)> = if p.maths && !counts_hidden() { d.facts(n).iter().map(|f| (f.id(), fact_text(f))).collect() } else { Vec::new() };
                    rsx! {
                        div {
                            class: "playback-stage border border-knot-border rounded-box bg-base-100",
                            "data-testid": "playback-stage",
                            tabindex: "0",
                            role: "group",
                            aria_roledescription: t("playback-stage-aria"),
                            aria_label: tf("playback-step-of", &[("n", n.into()), ("title", title.clone().into())]),
                            onkeydown: keys,
                            svg {
                                xmlns: "http://www.w3.org/2000/svg",
                                view_box: "{num(vb.x0)} {num(vb.y0)} {num(vb.width())} {num(vb.height())}",
                                role: "img",
                                "aria-label": "{title}",
                                rect { x: num(vb.x0), y: num(vb.y0), width: num(vb.width()), height: num(vb.height()), fill: "#ffffff" }
                                for l in layers {
                                    g {
                                        key: "{l.layer.key()}",
                                        "data-layer": l.layer.key(),
                                        transform: "translate({num(l.shift.x)} {num(l.shift.y)})",
                                        for (i, it) in l.items.iter().enumerate() {
                                            path {
                                                key: "{i}",
                                                d: "{it.d}",
                                                ..it.attrs.iter().map(|(k, v)| Attribute::new(k, v.clone(), None, false)).collect::<Vec<_>>(),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "playback-transport flex flex-wrap items-center gap-2 mt-2", role: "group", aria_label: t("playback-controls"),
                            button { r#type: "button", class: "btn btn-sm", disabled: n <= 1, aria_label: t("playback-prev"), title: t("playback-prev"), onclick: move |_| act(PlaybackAction::Prev), lucide::SkipBack { ..icon_props() } }
                            button {
                                r#type: "button", class: "btn btn-sm text-sm", id: "playback-play", disabled: reduced() && !p.playing,
                                title: if reduced() { t("playback-reduced") } else { play_label.clone() },
                                aria_label: "{play_label}",
                                onclick: move |_| act(if p.playing { PlaybackAction::Pause } else { PlaybackAction::Play }),
                                if p.playing {
                                    lucide::Pause { ..icon_props() }
                                } else {
                                    lucide::Play { ..icon_props() }
                                }
                                "{play_label}"
                            }
                            button { r#type: "button", class: "btn btn-sm", disabled: n >= 8, aria_label: t("playback-next"), title: t("playback-next"), onclick: move |_| act(PlaybackAction::Next), lucide::SkipForward { ..icon_props() } }
                        }
                        h3 { class: "text-base font-semibold mt-2 mb-1", {tf("playback-step-of", &[("n", n.into()), ("title", title.clone().into())])} }
                        p { class: "text-sm text-pretty mt-0 mb-2", "{caption}" }
                        if !facts.is_empty() {
                            ul { class: "list-disc ps-4 m-0 text-sm",
                                for (i, (id, text)) in facts.into_iter().enumerate() {
                                    li { key: "{i}", class: "mb-1 leading-snug", "data-fact": id, "{text}" }
                                }
                            }
                        }
                    }
                }
                Err(e) => rsx! { p { class: "text-error", {tf("err-derive", &[("msg", e.clone().into())])} } },
            }
            // Mixed native fields retain normal Tab and arrow-key behaviour.
            div { class: "flex flex-wrap items-center gap-2 mt-2",
                input {
                    r#type: "range", class: "range range-sm w-32", min: "1", max: "8", step: "1", value: "{n}",
                    aria_label: t("playback-scrub"),
                    aria_valuetext: tf("playback-step-of", &[("n", n.into()), ("title", title.clone().into())]),
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<u8>() {
                            act(PlaybackAction::Seek(v));
                        }
                    },
                }
                select {
                    class: "select select-sm w-auto",
                    aria_label: t("playback-speed"),
                    onchange: move |e| {
                        let s = Speed::ALL.into_iter().find(|s| s.key() == e.value()).unwrap_or_default();
                        act(PlaybackAction::SetSpeed(s));
                    },
                    for s in Speed::ALL {
                        option { key: "{s.key()}", value: s.key(), selected: p.speed == s, "{s.key()}×" }
                    }
                }
                label { class: "label cursor-pointer gap-2 text-sm",
                    input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: p.looping, onchange: move |e| act(PlaybackAction::SetLoop(e.checked())) }
                    {t("playback-loop")}
                }
                if !counts_hidden() {
                    label { class: "label cursor-pointer gap-2 text-sm",
                        input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: p.maths, onchange: move |e| act(PlaybackAction::SetMaths(e.checked())) }
                        {t("explain-show-maths")}
                    }
                }
            }
            if reduced() {
                p { class: "text-sm text-knot-muted", {t("playback-reduced")} }
            }
        }
    }
}
