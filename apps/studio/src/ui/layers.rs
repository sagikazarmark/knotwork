//! Layers, underlay, Strand inspector, clipboard and context menu: the canvas
//! pieces (the underlay image and its
//! handles, the Polar/lattice site overlay, the context menu) and the panel
//! pieces (Layers with the underlay controls, Edit, the selected Strand's
//! colour with orphaned overrides, a Free-graph vertex's Cusp).

use dioxus::prelude::*;
use knotwork_core::Pivot;
use knotwork_geom::{Rgba, format_number};

use super::a11y::shortcut_label;
use super::ctl::use_ctl;
use super::editor::mode_color;
use crate::components::button::{Button, ButtonColor, ButtonSize};
use crate::components::toggle::{Toggle, ToggleSize};
use crate::core::free::FreeHit;
use crate::core::geometry::{P2, RectMm};
use crate::core::layers::LayerId;
use crate::core::overrides;
use crate::core::sites::uses_sites;
use crate::core::state::{Action, ClipAction, Hover, LayerAction, OverrideAction, PasteAt, UnderlayAction};
use crate::i18n::{Arg, t, tf};

fn num(v: f64) -> String {
    format_number(v, 3)
}

fn hex(c: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// The underlay image beneath the knot (never exported).
#[component]
pub fn UnderlayImage() -> Element {
    let ctl = use_ctl();
    let u = use_memo(move || {
        let s = ctl.session.read();
        s.editor.underlay.clone().filter(|u| !u.hidden && u.data.is_some()).map(|u| (u, s.editor.list_offset))
    });
    let Some((u, off)) = u() else { return rsx! {} };
    let Some(data) = u.data.clone() else { return rsx! {} };
    let (w, h) = u.size_mm();
    rsx! {
        g { class: "underlay", "data-layer": "underlay", pointer_events: "none", transform: u.transform(off),
            image {
                "href": "{data}",
                x: num(-w / 2.0),
                y: num(-h / 2.0),
                width: num(w),
                height: num(h),
                opacity: num(u.opacity),
                preserve_aspect_ratio: "none",
            }
        }
    }
}

/// The underlay's outline, corner (scale) and rotate handles while adjusting.
#[component]
pub fn UnderlayHandles() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    if !s.editor.underlay_edit {
        return rsx! {};
    }
    let Some(u) = s.editor.underlay.clone() else { return rsx! {} };
    let off = s.editor.list_offset;
    let k = s.editor.viewport.scale();
    drop(s);
    let at = |p: P2| P2::new(p.x + off.x, p.y + off.y);
    let c = u.corners().map(at);
    let rot = at(u.rotate_handle(k));
    let top = P2::new((c[0].x + c[1].x) / 2.0, (c[0].y + c[1].y) / 2.0);
    let pts: Vec<String> = c.iter().map(|p| format!("{},{}", num(p.x), num(p.y))).collect();
    let r = 6.0 / k;
    rsx! {
        g { class: "underlay-handles", pointer_events: "none",
            polygon { points: pts.join(" "), fill: "none", stroke: "#0b5cad", stroke_width: "1.5", stroke_dasharray: "5 3", vector_effect: "non-scaling-stroke" }
            line { x1: num(top.x), y1: num(top.y), x2: num(rot.x), y2: num(rot.y), stroke: "#0b5cad", stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
            for (i, p) in c.iter().enumerate() {
                rect { key: "h{i}", class: "handle", x: num(p.x - r), y: num(p.y - r), width: num(2.0 * r), height: num(2.0 * r), fill: "#ffffff", stroke: "#0b5cad", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
            circle { class: "handle rotate", cx: num(rot.x), cy: num(rot.y), r: num(r * 1.1), fill: "#0b5cad", stroke: "#ffffff", stroke_width: "2", vector_effect: "non-scaling-stroke" }
        }
    }
}

fn glyph(a: P2, b: P2, key: String, ghost: bool) -> Element {
    rsx! {
        line {
            key: "{key}",
            x1: num(a.x), y1: num(a.y), x2: num(b.x), y2: num(b.y),
            stroke: if ghost { "#b4006e" } else { "#0b5cad" },
            stroke_width: "2.5",
            stroke_linecap: "round",
            stroke_dasharray: if ghost { Some("4 3") } else { None },
            vector_effect: "non-scaling-stroke",
        }
    }
}

/// The overlay of a Polar or lattice Design: Pivot dots, Break bars, masked
/// cells, hover, ghosts, selection, cursor and marquee.
#[component]
pub fn SiteOverlay() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    if !uses_sites(s.doc.design()) {
        return rsx! {};
    }
    let Some(sites) = s.editor.sites.clone() else { return rsx! {} };
    let ed = &s.editor;
    let src = &s.doc.design().source;
    let vb = ed.viewport.view_box().padded(0.05);
    let k = ed.viewport.scale();
    let cell = sites.cell_mm;
    let construction = ed.layers.visible(LayerId::Construction) && ed.prefs.grid_overlay;
    let mut dots: Vec<(i32, i32, P2)> = Vec::new();
    if construction && cell * k >= 14.0 {
        for st in sites.sites.iter().filter(|st| vb.contains(st.at)) {
            dots.push((st.pivot.x, st.pivot.y, st.at));
            if dots.len() > 4000 {
                dots.clear();
                break;
            }
        }
    }
    let mut bars: Vec<(String, P2, P2)> = Vec::new();
    if construction {
        for (p, b) in sites.breaks(s.doc.design()) {
            for (i, st) in sites.of(p).enumerate() {
                if let Some((a, z)) = sites.glyph(st, b) {
                    bars.push((format!("b{},{},{i}", p.x, p.y), a, z));
                }
            }
        }
    }
    let masked: Vec<P2> = crate::core::ops::source_masks_of(src)
        .map(|m| m.iter().filter_map(|c| sites.cell_pos(*c)).collect())
        .unwrap_or_default();
    let ring = |p: Pivot| sites.pos(p);
    let hover = match ed.hover {
        Hover::Pivot(p) => ring(p),
        _ => None,
    };
    let hover_cell = match ed.hover {
        Hover::Cell(c) => sites.cell_pos(c),
        _ => None,
    };
    let sref: &crate::core::sites::Sites = &sites;
    let ghosts: Vec<(P2, Option<(P2, P2)>)> = ed
        .ghost
        .iter()
        .chain(ed.sym_ghost.iter())
        .flat_map(|(p, b)| sref.of(*p).map(move |st| (st.at, sref.glyph(st, *b))))
        .collect();
    let selected: Vec<P2> = ed.selection.pivots.iter().filter_map(|p| ring(*p)).collect();
    let selected_cells: Vec<P2> = ed.selection.cells.iter().filter_map(|c| sites.cell_pos(*c)).collect();
    let cursor = if ed.cursor_visible { ring(ed.cursor.pivot) } else { None };
    let marquee: Option<RectMm> = ed.marquee;
    let r = 0.16 * cell;
    drop(s);
    rsx! {
        g { class: "overlay sites", pointer_events: "none",
            for (i, m) in masked.iter().enumerate() {
                circle { key: "m{i}", cx: num(m.x), cy: num(m.y), r: num(0.4 * cell), fill: "url(#mask-hatch)", stroke: "#9a9a9a", stroke_width: "1", vector_effect: "non-scaling-stroke" }
            }
            super::canvas::PivotDots { dots, r: r * 0.35 }
            for (key, a, z) in bars {
                {glyph(a, z, key, false)}
            }
            for (i, c) in selected_cells.iter().enumerate() {
                circle { key: "sc{i}", cx: num(c.x), cy: num(c.y), r: num(0.4 * cell), fill: "#0b5cad", opacity: "0.12" }
            }
            if let Some(c) = hover_cell {
                circle { cx: num(c.x), cy: num(c.y), r: num(0.4 * cell), fill: "none", stroke: "#0b5cad", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
            for (i, (c, line)) in ghosts.into_iter().enumerate() {
                g { key: "g{i}", class: "is-ghost",
                    circle { cx: num(c.x), cy: num(c.y), r: num(r), fill: "none", stroke: "#b4006e", stroke_width: "1.5", stroke_dasharray: "3 2", vector_effect: "non-scaling-stroke" }
                    if let Some((a, z)) = line { {glyph(a, z, format!("gl{i}"), true)} }
                }
            }
            for (i, c) in selected.iter().enumerate() {
                circle { key: "s{i}", class: "is-selected", cx: num(c.x), cy: num(c.y), r: num(r * 0.8), fill: "#0b5cad", opacity: "0.55" }
            }
            if let Some(c) = hover {
                circle { class: "is-hover", cx: num(c.x), cy: num(c.y), r: num(r), fill: "none", stroke: "#0b5cad", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
            if let Some(c) = cursor {
                circle { id: "pivot-cursor-ring", cx: num(c.x), cy: num(c.y), r: num(r * 1.25), fill: "none", stroke: "#ffffff", stroke_width: "5", vector_effect: "non-scaling-stroke" }
                circle { cx: num(c.x), cy: num(c.y), r: num(r * 1.25), fill: "none", stroke: "#b4006e", stroke_width: "2.5", vector_effect: "non-scaling-stroke" }
            }
            if let Some(m) = marquee {
                rect { class: "marquee", x: num(m.x0), y: num(m.y0), width: num(m.width()), height: num(m.height()), fill: "#0b5cad", fill_opacity: "0.08", stroke: "#0b5cad", stroke_width: "1", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
            }
        }
    }
}

/// Moves the keyboard focus within the open context menu: `"next"`,
/// `"prev"` (wrapping), `"first"` or `"last"`.
fn focus_menu_item(how: &str) {
    let js = format!(
        "requestAnimationFrame(() => {{ const menu = document.querySelector('[data-testid=context-menu]'); \
         const m = [...(menu?.querySelectorAll('[role=menuitem]') ?? [])]; if (m.length) {{ \
         const i = m.indexOf(document.activeElement); const how = '{how}'; let j; \
         if (how === 'first') j = 0; else if (how === 'last') j = m.length - 1; \
         else if (how === 'next') j = i < 0 ? 0 : (i + 1) % m.length; \
         else j = i < 0 ? m.length - 1 : (i - 1 + m.length) % m.length; \
         m[j].focus({{preventScroll:true}}); const r = m[j].getBoundingClientRect(), b = menu.getBoundingClientRect(); \
         if (r.top < b.top + 4) menu.scrollTop += r.top - b.top - 4; \
         else if (r.bottom > b.bottom - 4) menu.scrollTop += r.bottom - b.bottom + 4; }} }}); return true;"
    );
    let _ = document::eval(&js);
}

/// Returns the keyboard focus to the canvas (the menu closed).
fn focus_canvas() {
    let _ = document::eval("document.querySelector('[data-testid=canvas-wrap]')?.focus(); return true;");
}

/// Constrain the menu to the visible part of its containing canvas. Measure
/// actual translated/touch-sized items rather than guessing their height.
fn place_context_menu() {
    let _ = document::eval(
        r#"requestAnimationFrame(() => {
            const m = document.querySelector('[data-testid=context-menu]');
            const p = m?.offsetParent;
            if (!p) return;
            const r = p.getBoundingClientRect(), v = window.visualViewport;
            const vx = v?.offsetLeft ?? 0, vy = v?.offsetTop ?? 0;
            const left = Math.max(0, vx - r.left) + 8;
            const top = Math.max(0, vy - r.top) + 8;
            const right = Math.min(p.clientWidth, vx + (v?.width ?? innerWidth) - r.left) - 8;
            const bottom = Math.min(p.clientHeight, vy + (v?.height ?? innerHeight) - r.top) - 8;
            m.style.maxWidth = Math.max(0, right - left) + 'px';
            m.style.maxHeight = Math.max(0, bottom - top) + 'px';
            m.style.left = Math.max(left, Math.min(Number(m.dataset.x), right - m.offsetWidth)) + 'px';
            m.style.top = Math.max(top, Math.min(Number(m.dataset.y), bottom - m.offsetHeight)) + 'px';
        }); return true;"#,
    );
}

/// The canvas context menu (right-click; long press with a finger or pen;
/// Shift+F10 or the Menu key at the Pivot cursor). It takes the keyboard
/// focus: ↑/↓, Home/End move between items, Enter chooses, Esc closes and
/// gives the focus back to the canvas.
#[component]
pub fn ContextMenuView() -> Element {
    let ctl = use_ctl();
    let placement = use_memo(move || {
        let s = ctl.session.read();
        (s.editor.context, s.editor.viewport.size_px, *ctl.canvas_origin.read())
    });
    use_effect(move || {
        // Inspector changes, scrolling and rotation change the visible canvas.
        if placement().0.is_some() {
            place_context_menu();
        }
    });
    let learn = try_use_context::<super::learn::LearnCtl>();
    let learning = learn.is_some_and(|l| l.lesson.read().is_some() || l.exercise.read().is_some());
    let s = ctl.session.read();
    let Some(menu) = s.editor.context else { return rsx! {} };
    let items = crate::core::edit_session::context_items(&s);
    drop(s);
    let (x, y) = (menu.px.x.max(0.0), menu.px.y.max(0.0));
    // `context-menu` stays as the hook of knot-a11y.css's 44 px coarse targets.
    rsx! {
        ul {
            class: "context-menu menu menu-sm bg-base-100 rounded-box shadow-lg border border-knot-border absolute z-20 w-72 min-w-0 max-w-full overflow-y-auto overscroll-contain flex-nowrap",
            "data-testid": "context-menu",
            role: "menu",
            aria_label: t("ctx-title"),
            style: "left: {x}px; top: {y}px;",
            "data-x": "{x}", "data-y": "{y}",
            onmounted: move |_| { place_context_menu(); focus_menu_item("first"); },
            onresize: move |_| place_context_menu(),
            onwheel: move |e| e.stop_propagation(),
            onkeydown: move |e| {
                // Keys stay in the menu (Enter on an item must not reach the canvas).
                e.stop_propagation();
                let how = match e.key() {
                     Key::Escape => {
                         e.prevent_default();
                         ctl.act(Action::CloseContext);
                         focus_canvas();
                         return;
                     }
                     Key::Tab => {
                         // Restore the invoking context; a subsequent Tab follows
                         // the canvas's normal forward/backward navigation order.
                         e.prevent_default();
                         ctl.act(Action::CloseContext);
                         focus_canvas();
                         return;
                     }
                    Key::ArrowDown => "next",
                    Key::ArrowUp => "prev",
                    Key::Home => "first",
                    Key::End => "last",
                    _ => return,
                };
                e.prevent_default();
                focus_menu_item(how);
            },
            onpointerdown: move |e| e.stop_propagation(),
            for (id, action) in items {
                li { key: "{id}", role: "none",
                    button {
                        r#type: "button",
                         role: "menuitem",
                         tabindex: "-1",
                        "data-inspector-open": if matches!(action, Action::SelectStrand(..)) { Some(if learning { "studio-learn-panel" } else { "style-panel" }) } else { None },
                        onclick: move |_| {
                            let opens_inspector = matches!(action, Action::SelectStrand(..));
                            ctl.act(action.clone());
                            if opens_inspector {
                                super::studio::open_inspector(ctl, learn, crate::core::state::InspectorCategory::Style);
                                if !learning { super::studio::reveal_control("strand-colour"); }
                            }
                            ctl.act(Action::CloseContext);
                            if !opens_inspector {
                                focus_canvas();
                            }
                        },
                        {t(id)}
                    }
                }
            }
            li { role: "none",
                button {
                     r#type: "button", role: "menuitem", tabindex: "-1",
                    onclick: move |_| {
                        ctl.act(Action::CloseContext);
                        focus_canvas();
                    },
                    {t("ui-close")}
                }
            }
        }
    }
}

/// Edit: Copy, Cut, Paste (Mod+C, Mod+X, Mod+V).
#[component]
pub fn EditFieldset() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let any = !s.editor.selection.pivots.is_empty() || !s.editor.selection.cells.is_empty();
    let scope = super::studio::selection_text(&s.editor.selection);
    let has_pivots = s.doc.design().source.breaks().is_some();
    drop(s);
    if !has_pivots {
        return rsx! {};
    }
    rsx! {
        details { class: "studio-form-section", open: any,
            summary { class: "cursor-pointer font-semibold py-2", {t("ui-edit")} }
            p { class: "text-sm text-knot-muted",
                if any { "{scope}" } else { {crate::t!("clip-selected", n = 0)} }
            }
            div { class: "flex flex-wrap items-center gap-2",
                button { r#type: "button", class: "btn btn-sm", id: "edit-copy", disabled: !any, title: "{t(\"ui-copy\")} ({shortcut_label(\"Mod+C\")})", onclick: move |_| ctl.act(Action::Clipboard(ClipAction::Copy)), {t("ui-copy")} }
                button { r#type: "button", class: "btn btn-sm", id: "edit-cut", disabled: !any, title: "{t(\"ui-cut\")} ({shortcut_label(\"Mod+X\")})", onclick: move |_| ctl.act(Action::Clipboard(ClipAction::Cut)), {t("ui-cut")} }
                button { r#type: "button", class: "btn btn-sm", id: "edit-paste", title: "{t(\"ui-paste\")} ({shortcut_label(\"Mod+V\")})", onclick: move |_| ctl.act(Action::Clipboard(ClipAction::RequestPaste(PasteAt::Cursor))), {t("ui-paste")} }
            }
            p { class: "text-sm text-knot-muted", {shortcut_label(&t("clip-help"))} }
        }
    }
}

/// Layers (visible, locked) and the underlay's controls.
#[component]
pub fn LayersPanel() -> Element {
    let ctl = use_ctl();
    let doc = super::lifecycle::use_doc();
    let s = ctl.session.read();
    let layers = s.editor.layers;
    let u = s.editor.underlay.clone();
    let adjusting = s.editor.underlay_edit;
    drop(s);
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm", "data-testid": "layers-panel",
            legend { class: "fieldset-legend", {t("layers-title")} }
            // Tighter cells than `table-sm`'s so three columns fit the 17 rem panel.
            table { class: "table table-sm [&_th]:px-1.5 [&_td]:px-1.5",
                thead {
                    tr {
                        th { scope: "col", {t("layers-name")} }
                        th { scope: "col", {t("layers-visible")} }
                        th { scope: "col", {t("layers-locked")} }
                    }
                }
                tbody {
                    for id in LayerId::ALL.into_iter().rev() {
                        tr { key: "{id.key()}", "data-layer-row": id.key(),
                            th { scope: "row", class: "font-normal", {t(id.label_id())} }
                            td {
                                label { class: "layer-checkbox-target",
                                    input {
                                        r#type: "checkbox",
                                        class: "checkbox checkbox-sm",
                                        aria_label: tf("layers-visible-of", &[("layer", Arg::from(t(id.label_id())))]),
                                        checked: layers.visible(id),
                                        onchange: move |e| ctl.act(Action::Layer(LayerAction::Visible(id, e.checked()))),
                                    }
                                }
                            }
                            td {
                                if id.lockable() {
                                    label { class: "layer-checkbox-target",
                                        input {
                                            r#type: "checkbox",
                                            class: "checkbox checkbox-sm",
                                            aria_label: tf("layers-locked-of", &[("layer", Arg::from(t(id.label_id())))]),
                                            checked: layers.locked(id),
                                            onchange: move |e| ctl.act(Action::Layer(LayerAction::Locked(id, e.checked()))),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            h3 { class: "text-sm font-semibold text-knot-muted mt-2 mb-0", {t("layer-underlay")} }
            match u {
                None => rsx! {
                    div { class: "flex flex-wrap items-center gap-2",
                        Button { r#type: "button", size: ButtonSize::Sm, id: "underlay-import", onclick: move |_| doc.request(ctl, crate::core::lifecycle::DocAction::ImportUnderlay), {t("underlay-import")} }
                    }
                    p { class: "text-sm text-knot-muted", {t("underlay-help")} }
                },
                Some(u) => {
                    let pct = (u.opacity * 100.0).round();
                    let (w, h) = u.size_mm();
                    let status = if u.data.is_none() {
                        tf("underlay-missing", &[("name", Arg::from(u.name.clone()))])
                    } else if u.stored_inline() {
                        t("underlay-stored")
                    } else {
                        t("underlay-session-only")
                    };
                    rsx! {
                        p { class: "text-sm text-knot-muted break-words", "{u.name} · {crate::i18n::num(w, 0)} × {crate::i18n::num(h, 0)} mm" }
                        p { class: if u.data.is_some() && u.stored_inline() { "text-sm text-knot-muted" } else { "text-sm text-warning" }, "{status}" }
                        div { class: "flex flex-wrap items-center gap-2",
                            label { class: "label", r#for: "underlay-opacity", {t("underlay-opacity")} }
                            span { class: "ms-auto text-knot-muted", "{pct} %" }
                            input {
                                id: "underlay-opacity", class: "range range-sm range-primary w-full", r#type: "range", min: "0", max: "100", step: "5",
                                value: "{pct}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        ctl.act(Action::Underlay(UnderlayAction::Opacity(v / 100.0)));
                                    }
                                },
                            }
                        }
                        div { class: "flex flex-wrap items-center gap-2",
                            Toggle {
                                id: "underlay-adjust", size: ToggleSize::Sm, color: mode_color(adjusting),
                                pressed: Some(adjusting),
                                disabled: u.locked || u.hidden,
                                title: t("underlay-adjust.tooltip"),
                                on_pressed_change: move |on| ctl.act(Action::Underlay(UnderlayAction::Adjust(on))),
                                {t("underlay-adjust")}
                            }
                            Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| ctl.act(Action::Underlay(UnderlayAction::Fit)), {t("underlay-fit")} }
                            Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| ctl.act(Action::Underlay(UnderlayAction::ResetRotation)), {t("underlay-upright")} }
                        }
                        div { class: "flex flex-wrap items-center gap-2",
                            if u.data.is_none() {
                                Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| doc.request(ctl, crate::core::lifecycle::DocAction::ImportUnderlay), {t("underlay-reimport")} }
                            }
                            Button { r#type: "button", size: ButtonSize::Sm, class: "btn-outline", color: ButtonColor::Error, id: "underlay-remove", onclick: move |_| ctl.act(Action::Underlay(UnderlayAction::Remove)), {t("underlay-remove")} }
                        }
                        p { class: "text-sm text-knot-muted", {t("underlay-privacy")} }
                    }
                }
            }
        }
    }
}

/// The selected Strand's colour override and orphaned overrides.
#[component]
pub fn StrandInspector() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let d = ctl.derived.read();
    let knot = d.knot.clone().filter(|_| d.knot_for == s.doc.design_rev);
    let orphans = knot.as_ref().map(|k| overrides::orphans(&s.doc.document, k).len()).unwrap_or(0);
    let selected = (s.editor.selection.strands.len() == 1).then(|| *s.editor.selection.strands.first().unwrap_or(&0));
    let info = selected.and_then(|i| {
        let st = knot.as_ref()?.strands().get(i as usize)?;
        let own = overrides::strand_colour(&s.doc.document, st.fingerprint);
        let shown = d.lists.as_ref().and_then(|l| l.main.list.header().strands.get(i as usize)).map(|l| l.colour);
        Some((i, st.fingerprint, own, shown, st.passes.len()))
    });
    let takes = overrides::colouring_takes_overrides(&s.doc.document.style);
    let can_select = s.tool_available(crate::core::grid_tool::Tool::Select);
    drop(s);
    drop(d);
    if info.is_none() && orphans == 0 {
        return rsx! {
            p { class: "text-sm text-knot-muted m-0", {t("inspector-hint")} }
            if can_select {
                button { class: "btn btn-sm btn-outline", onclick: move |_| ctl.act(Action::SetTool(crate::core::grid_tool::Tool::Select)), {t("tool-select")} }
            }
        };
    }
    rsx! {
        section { class: "card card-border shrink-0 border-knot-border bg-base-100", aria_labelledby: "inspector-heading",
            div { class: "card-body justify-start p-3 gap-2",
                h3 { id: "inspector-heading", class: "card-title text-base m-0", {t("inspector-title")} }
                if let Some((i, fp, own, shown, crossings)) = info {
                    p { class: "text-xs text-knot-muted m-0", {t("ux-style-selected-hint")} }
                    p { class: "text-sm text-knot-muted m-0", {tf("inspector-strand", &[("n", Arg::from(i + 1)), ("crossings", Arg::from(crossings))])} }
                    div { class: "flex flex-wrap items-center gap-2",
                        label { class: "label", r#for: "strand-colour", {t("ux-style-selected-colour")} }
                        input {
                            id: "strand-colour",
                            class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                            r#type: "color",
                            value: own.or(shown).map(hex).unwrap_or_else(|| "#000000".into()),
                            onchange: move |e| {
                                if let Some(c) = Rgba::parse_hex(&e.value()) {
                                    ctl.act(Action::Override(OverrideAction::StrandColour(i, Some(Rgba(c.0, c.1, c.2, 255)))));
                                }
                            },
                        }
                        button {
                            r#type: "button", class: "btn btn-xs", disabled: own.is_none(),
                            onclick: move |_| ctl.act(Action::Override(OverrideAction::StrandColour(i, None))),
                            {t("ux-style-selected-reset")}
                        }
                    }
                    details { class: "text-sm text-knot-muted",
                        summary { class: "cursor-pointer", {t("strand-identifier")} }
                        p { {t("inspector-fingerprint.tooltip")} }
                        code { class: "break-all", "{fp}" }
                    }
                    if !takes { p { class: "text-sm text-warning m-0", {t("override-needs-per-strand")} } }
                } else {
                    p { class: "text-sm text-knot-muted m-0", {t("inspector-hint")} }
                }
                if orphans > 0 {
                    div { class: "flex flex-wrap items-center gap-2",
                        span { class: "text-sm text-warning", {crate::t!("inspector-orphans", n = orphans)} }
                        button { r#type: "button", class: "btn btn-xs", id: "drop-orphans", onclick: move |_| ctl.act(Action::Override(OverrideAction::DropOrphans)), {t("inspector-drop")} }
                    }
                }
            }
        }
    }
}

/// The Cusp override of the focused Free-graph vertex (stored in the Document;
/// knotwork-geom does not draw per-vertex Cusps yet).
#[component]
pub fn VertexCuspRow() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let Some(FreeHit::Vertex(v)) = s.editor.free_focus else { return rsx! {} };
    let cur = overrides::vertex_cusp(&s.doc.document, &format!("v{}", v.0)).unwrap_or_default();
    drop(s);
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            label { class: "label", r#for: "vertex-cusp", {t("vertex-cusp")} }
            select {
                id: "vertex-cusp",
                class: "select select-sm w-auto",
                disabled: true,
                aria_describedby: "vertex-cusp-note",
                option { value: "", selected: cur.is_empty(), {t("vertex-cusp-default")} }
                for (key, id) in [("pointed", "cusp-pointed"), ("round", "cusp-round"), ("ogee", "cusp-ogee"), ("polygonal", "cusp-polygonal")] {
                    option { key: "{key}", value: key, selected: cur == key, {t(id)} }
                }
            }
        }
        p { id: "vertex-cusp-note", class: "text-sm text-knot-muted", {t("vertex-cusp-note")} }
    }
}
