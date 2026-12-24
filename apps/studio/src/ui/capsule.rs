//! Capsules in the editor: the Design panel's Capsule library (Make
//! Capsule from selection, thumbnails, rename, delete, Place) and placement
//! list (turn, mirror, move, port joins, delete), and the canvas overlay of
//! placed Capsules and of the one being placed.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};

use dioxus::prelude::*;
use knotwork_core::{Capsule, PortJoin};
use knotwork_geom::format_number;

use super::ctl::use_ctl;
use super::editor::mode_color;
use crate::components::button::{Button, ButtonColor, ButtonSize};
use crate::components::toggle::{Toggle, ToggleSize};
use crate::core::capsules::{CapsuleAction, placed_box, placed_ports};
use crate::core::geometry::P2;
use crate::core::state::Action;
use crate::i18n::{t, tf};

fn num(v: f64) -> String {
    format_number(v, 3)
}

thread_local! {
    /// Bounded LRU, verified by Design equality (no debug-string allocation or
    /// hash-collision risk). Large Designs do not generate inline thumbnails.
    static THUMBS: RefCell<VecDeque<(knotwork_core::Design, u64, Option<String>, usize)>> = const { RefCell::new(VecDeque::new()) };
}

const THUMB_PAGE: usize = 12;
const THUMB_BYTES: usize = 2 * 1024 * 1024;

/// A thumbnail of a Capsule (its Design drawn with the default Style).
fn thumbnail(c: &Capsule) -> Option<String> {
    if crate::core::derive::work_estimate(&c.design) > crate::core::derive::FAST_PATH_PIVOTS {
        return None;
    }
    let revision = crate::core::packs::glyph_revision();
    let design_bytes = crate::core::ops::design_approx_bytes(&c.design);
    if design_bytes > THUMB_BYTES {
        return None;
    }
    THUMBS.with(|m| {
        let mut cache = m.borrow_mut();
        cache.retain(|(_, glyph, _, _)| *glyph == revision);
        if let Some(i) = cache.iter().position(|(d, _, _, _)| d == c.design.as_ref()) {
            let entry = cache.remove(i).unwrap();
            let src = entry.2.clone();
            cache.push_back(entry);
            return src;
        }
        let doc = knotwork_format::Document::new((*c.design).clone(), knotwork_geom::Style::default());
        let src = crate::core::export::export(
            &doc,
            &crate::core::export::ExportOptions { embed: false, ..Default::default() },
            None,
        )
        .ok()
        .and_then(|a| a.svg().map(crate::core::templates::svg_data_url));
        let bytes = design_bytes + src.as_ref().map_or(0, String::capacity);
        if bytes > THUMB_BYTES {
            return None;
        }
        while cache.len() >= THUMB_PAGE || cache.iter().map(|e| e.3).sum::<usize>() + bytes > THUMB_BYTES {
            cache.pop_front();
        }
        cache.push_back(((*c.design).clone(), revision, src.clone(), bytes));
        src
    })
}

fn cap(ctl: super::ctl::Ctl, a: CapsuleAction) {
    ctl.act(Action::Capsule(a));
}

/// The Capsule fieldset of a Grid Design: Make from selection, the library
/// and the placements.
#[component]
pub fn CapsulePanel() -> Element {
    let ctl = use_ctl();
    let (cells, placing, grid) = {
        let s = ctl.session.read();
        (s.editor.selection.cells.len(), s.editor.placing.clone(), s.doc.grid().is_some())
    };
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm min-w-0", id: "capsule-panel",
            legend { class: "fieldset-legend", {t("capsule-title")} }
            if grid {
                div { class: "flex flex-wrap items-center gap-2",
                    Button {
                        r#type: "button", size: ButtonSize::Sm, id: "capsule-make", disabled: cells == 0,
                        title: t("capsule-make.tooltip"),
                        onclick: move |_| cap(ctl, CapsuleAction::MakeFromSelection),
                        {t("capsule-make")}
                    }
                }
                if cells == 0 {
                    p { class: "text-sm text-knot-muted", {t("capsule-make-help")} }
                }
            }
            if let Some(d) = placing {
                div { class: "flex flex-wrap items-center gap-2 bg-knot-accent-bg rounded-box p-1", "data-testid": "placing", role: "status",
                    span { {tf("capsule-placing", &[("id", d.capsule.clone().into())])} }
                    Button { r#type: "button", size: ButtonSize::Xs, id: "capsule-draft-turn", onclick: move |_| cap(ctl, CapsuleAction::TurnDraft), "↻ " {t("capsule-turn")} }
                    Toggle { id: "capsule-draft-mirror", size: ToggleSize::Xs, color: mode_color(d.mirror),
                        pressed: Some(d.mirror), on_pressed_change: move |_| cap(ctl, CapsuleAction::MirrorDraft), "⇋ " {t("capsule-mirror")}
                    }
                    Button { r#type: "button", size: ButtonSize::Xs, class: "btn-ghost", onclick: move |_| cap(ctl, CapsuleAction::CancelPlace), {t("border-path-cancel")} }
                }
                p { class: "text-sm text-knot-muted", {t("capsule-placing-help")} }
            }
            CapsuleLibrary { place: grid }
            if grid {
                CapsulePlacements {}
            }
        }
    }
}

/// The library: thumbnail, id (rename), Place, Delete.
#[component]
pub fn CapsuleLibrary(place: bool) -> Element {
    let ctl = use_ctl();
    let mut page = use_signal(|| 0usize);
    let count = ctl.session.read().doc.design().capsule_library.len();
    let pages = count.div_ceil(THUMB_PAGE).max(1);
    let current = page().min(pages - 1);
    let lib: Vec<(Capsule, bool)> = {
        let s = ctl.session.read();
        let d = s.doc.design();
        d.capsule_library
            .iter()
            .skip(current * THUMB_PAGE)
            .take(THUMB_PAGE)
            .map(|c| (c.clone(), crate::core::capsules::used_by_border(d, &c.id)))
            .collect()
    };
    if lib.is_empty() {
        return rsx! { p { class: "text-sm text-knot-muted", id: "capsule-library-empty", {t("capsule-library-empty")} } };
    }
    rsx! {
        if pages > 1 {
            div { class: "flex items-center gap-2",
                button { r#type: "button", disabled: current == 0,
                    aria_label: t("playback-prev"), onclick: move |_| page.set(current.saturating_sub(1)), "←" }
                span { "{current + 1} / {pages}" }
                button { r#type: "button", disabled: current + 1 == pages,
                    aria_label: t("playback-next"), onclick: move |_| page.set((current + 1).min(pages - 1)), "→" }
            }
        }
        ul { class: "list-none p-0 m-0 flex flex-col gap-2", aria_label: t("capsule-library"),
            for (c, in_use) in lib {
                CapsuleRow { key: "{c.id}", capsule: c, in_use, place }
            }
        }
    }
}

#[component]
fn CapsuleRow(capsule: Capsule, in_use: bool, place: bool) -> Element {
    let ctl = use_ctl();
    let revision = super::ctl::use_glyph_revision();
    let id = capsule.id.clone();
    // Only the current page is mounted. Work begins after a yield and is
    // cancelled by the component scope when paging away or replacing a Design.
    let thumb = use_resource(use_reactive((&capsule,), move |(capsule,)| async move {
        let _ = revision();
        super::ctl::yield_now().await;
        thumbnail(&capsule)
    }));
    let (cols, rows) = capsule.design.as_grid().map_or((0, 0), |g| (g.cols, g.cell_rows()));
    let ports = capsule.ports.len();
    let (id_rename, id_place, id_delete) = (id.clone(), id.clone(), id.clone());
    rsx! {
        li { class: "flex items-start gap-2", "data-capsule": "{id}",
            if let Some(Some(src)) = thumb.read().as_ref() {
                img { class: "rounded-box border border-knot-border bg-base-100 shrink-0", src: "{src}", alt: tf("capsule-thumb-alt", &[("id", id.clone().into())]), width: "56", height: "56" }
            }
            div { class: "flex flex-col gap-1 min-w-0",
                input {
                    r#type: "text", class: "input input-sm w-full", size: "12", value: "{id}",
                    aria_label: tf("capsule-rename", &[("id", id.clone().into())]),
                    onchange: move |e| cap(ctl, CapsuleAction::Rename(id_rename.clone(), e.value())),
                    onkeydown: move |e| e.stop_propagation(),
                }
                span { class: "text-sm text-knot-muted", "data-testid": "capsule-size", {tf("capsule-size", &[("cols", cols.into()), ("rows", rows.into()), ("ports", ports.into())])} }
                div { class: "flex flex-wrap items-center gap-1",
                    if place {
                        Button { r#type: "button", size: ButtonSize::Xs, color: ButtonColor::Primary, "data-testid": "capsule-place", onclick: move |_| cap(ctl, CapsuleAction::Place(id_place.clone())), {t("capsule-place")} }
                    }
                    Button {
                        r#type: "button", size: ButtonSize::Xs, class: "btn-ghost", disabled: in_use,
                        title: if in_use { t("capsule-err-in-use") } else { t("capsule-delete") },
                        onclick: move |_| cap(ctl, CapsuleAction::Delete(id_delete.clone())),
                        {t("capsule-delete")}
                    }
                }
            }
        }
    }
}

/// The placements: where, turn, mirror, move, port joins, delete.
#[component]
fn CapsulePlacements() -> Element {
    let ctl = use_ctl();
    let n = ctl.session.read().doc.design().capsules.len();
    if n == 0 {
        return rsx! {};
    }
    rsx! {
        ol { class: "list-none p-0 my-2", aria_label: t("capsule-placements"), id: "capsule-placements",
            for i in 0..n {
                PlacementRow { key: "{i}", index: i }
            }
        }
    }
}

#[component]
fn PlacementRow(index: usize) -> Element {
    let ctl = use_ctl();
    let (pl, ports) = {
        let s = ctl.session.read();
        let d = s.doc.design();
        let Some(pl) = d.capsules.get(index).cloned() else { return rsx! {} };
        let ports: Vec<String> =
            d.capsule(&pl.capsule).map(|c| c.ports.iter().map(|p| p.name.clone()).collect()).unwrap_or_default();
        (pl, ports)
    };
    let i = index;
    let where_ = tf(
        "capsule-placement",
        &[
            ("id", pl.capsule.clone().into()),
            ("col", (pl.at.anchor.x / 2 + 1).into()),
            ("row", (pl.at.anchor.y / 2 + 1).into()),
            ("deg", (u32::from(pl.at.rotate % 4) * 90).into()),
            ("mirror", pl.at.mirror.into()),
        ],
    );
    let joined: Vec<(String, Option<PortJoin>)> =
        ports.iter().map(|p| (p.clone(), pl.port_map.get(p).map(|l| l.join))).collect();
    let mv = move |dx: i32, dy: i32| cap(ctl, CapsuleAction::Move(i, dx, dy));
    rsx! {
        li { class: "border-t border-knot-border py-1", "data-testid": "placement-row", "data-placement": "{i}",
            span { "{where_}" }
            div { class: "flex flex-wrap items-center gap-1 my-1",
                Button { r#type: "button", size: ButtonSize::Xs, class: "min-w-8", title: t("capsule-turn"), aria_label: t("capsule-turn"), onclick: move |_| cap(ctl, CapsuleAction::Turn(i)), "↻" }
                Toggle { size: ToggleSize::Xs, class: "min-w-8", color: mode_color(pl.at.mirror),
                    title: t("capsule-mirror"), aria_label: t("capsule-mirror"), pressed: Some(pl.at.mirror),
                    on_pressed_change: move |_| cap(ctl, CapsuleAction::Mirror(i)), "⇋"
                }
                Button { r#type: "button", size: ButtonSize::Xs, class: "min-w-8", title: t("capsule-move-left"), aria_label: t("capsule-move-left"), onclick: move |_| mv(-1, 0), "←" }
                Button { r#type: "button", size: ButtonSize::Xs, class: "min-w-8", title: t("capsule-move-up"), aria_label: t("capsule-move-up"), onclick: move |_| mv(0, -1), "↑" }
                Button { r#type: "button", size: ButtonSize::Xs, class: "min-w-8", title: t("capsule-move-down"), aria_label: t("capsule-move-down"), onclick: move |_| mv(0, 1), "↓" }
                Button { r#type: "button", size: ButtonSize::Xs, class: "min-w-8", title: t("capsule-move-right"), aria_label: t("capsule-move-right"), onclick: move |_| mv(1, 0), "→" }
                Button { r#type: "button", size: ButtonSize::Xs, class: "btn-ghost", onclick: move |_| cap(ctl, CapsuleAction::Remove(i)), {t("capsule-remove")} }
            }
            details { class: "text-sm",
                summary { class: "cursor-pointer link", {tf("capsule-ports", &[("joined", joined.iter().filter(|(_, j)| j.is_some()).count().into()), ("ports", joined.len().into())])} }
                for (name, j) in joined {
                    PortRow { key: "{name}", index: i, name: name.clone(), join: j }
                }
            }
        }
    }
}

#[component]
fn PortRow(index: usize, name: String, join: Option<PortJoin>) -> Element {
    let ctl = use_ctl();
    let n2 = name.clone();
    let key = match join {
        Some(PortJoin::Straight) => "straight",
        Some(PortJoin::Sealed) => "sealed",
        None => "open",
    };
    rsx! {
        div { class: "flex flex-wrap items-center gap-2 my-1",
            span { class: "font-mono min-w-10", "{name}" }
            if join.is_some() {
                select {
                    class: "select select-sm w-auto",
                    aria_label: tf("capsule-port-join", &[("port", name.clone().into())]),
                    onchange: move |e| {
                        let j = if e.value() == "sealed" { PortJoin::Sealed } else { PortJoin::Straight };
                        cap(ctl, CapsuleAction::Join(index, n2.clone(), j));
                    },
                    option { value: "straight", selected: key == "straight", {t("capsule-join-straight")} }
                    option { value: "sealed", selected: key == "sealed", {t("capsule-join-sealed")} }
                }
            } else {
                span { class: "text-sm text-knot-muted", {t("capsule-port-open")} }
            }
        }
    }
}

/// Placed Capsules (dashed outlines, ports) and the one being placed (list mm).
#[component]
pub fn CapsuleOverlay() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let Some(frame) = s.editor.frame else { return rsx! {} };
    let d = s.doc.design();
    if d.as_grid().is_none() {
        return rsx! {};
    }
    struct Drawn {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        label: String,
        ports: Vec<(P2, Option<PortJoin>)>,
    }
    let k = 1.0 / s.editor.viewport.scale();
    let draw = |c: &Capsule, at: &knotwork_core::Placement, map: Option<&BTreeMap<String, knotwork_core::PortLink>>| {
        let (a, w, h) = placed_box(c, at);
        let p0 = frame.at(a.x, a.y);
        let p1 = frame.at(a.x + w, a.y + h);
        Drawn {
            x: p0.x,
            y: p0.y,
            w: p1.x - p0.x,
            h: p1.y - p0.y,
            label: c.id.clone(),
            ports: placed_ports(c, at)
                .into_iter()
                .map(|(n, p)| (frame.pivot_mm(p), map.and_then(|m| m.get(&n)).map(|l| l.join)))
                .collect(),
        }
    };
    let placed: Vec<Drawn> = d
        .capsules
        .iter()
        .filter_map(|pl| d.capsule(&pl.capsule).map(|c| draw(c, &pl.at, Some(&pl.port_map))))
        .collect();
    let ghost = s
        .editor
        .placing
        .as_ref()
        .and_then(|g| Some((d.capsule(&g.capsule)?, g.placement()?)))
        .map(|(c, at)| draw(c, &at, None));
    drop(s);
    let r = 3.5 * k;
    rsx! {
        g { class: "capsule-overlay", pointer_events: "none", "aria-hidden": "true",
            for (i, c) in placed.iter().enumerate() {
                g { key: "p{i}", class: "placed-capsule", "data-placement": "{i}",
                    rect { x: num(c.x), y: num(c.y), width: num(c.w), height: num(c.h), fill: "none", stroke: "#0b5cad", stroke_width: "1.5", stroke_dasharray: "6 3", vector_effect: "non-scaling-stroke" }
                    text { x: num(c.x + 2.0 * k), y: num(c.y - 3.0 * k), font_size: num(11.0 * k), fill: "#0b5cad", "{c.label}" }
                    for (j, (p, join)) in c.ports.iter().enumerate() {
                        circle { key: "{j}", cx: num(p.x), cy: num(p.y), r: num(r), fill: match join { Some(PortJoin::Straight) => "#0b5cad", Some(PortJoin::Sealed) => "#1a1a1a", None => "#ffffff" }, stroke: "#0b5cad", stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
                    }
                }
            }
            if let Some(c) = ghost {
                g { class: "capsule-ghost",
                    rect { x: num(c.x), y: num(c.y), width: num(c.w), height: num(c.h), fill: "#b4006e", fill_opacity: "0.08", stroke: "#b4006e", stroke_width: "2", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
                    for (j, (p, _)) in c.ports.iter().enumerate() {
                        circle { key: "{j}", cx: num(p.x), cy: num(p.y), r: num(r), fill: "#ffffff", stroke: "#b4006e", stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
                    }
                }
            }
        }
    }
}
