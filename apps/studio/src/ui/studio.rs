//! Production Studio composition. Session owns navigation; each Document-load
//! generation owns the inspector's drafts. The Canvas never changes identity.

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_core::{Break, SymmetryOp, Validity};

use super::Route;
use super::a11y::shortcut_label;
use super::ctl::{Ctl, use_ctl};
use super::editor::{ExplainList, HistoryPanel, mode_color};
use super::icons::{KnotLogo, icon_props, tool_icon};
use crate::components::button::{Button, ButtonColor, ButtonSize};
use crate::components::toggle::{Toggle, ToggleSize};
use crate::core::borders::BorderAction;
use crate::core::capsules::CapsuleAction;
use crate::core::cursor::pivot_row_col;
use crate::core::derive::Stage;
use crate::core::explain::{break_id, validity_id};
use crate::core::free::{self, FreeHit};
use crate::core::free_tool::Hit;
use crate::core::grid_tool::{Mods, Tool};
use crate::core::playback::PlaybackAction;
use crate::core::sandbox::CutKind;
use crate::core::state::{Action, FreeAction, Hover, InspectorCategory, KeyName};
use crate::i18n::{t, tf};

/// Shared by explicit navigation and the canvas Strand-colour command.
pub(super) fn open_inspector(ctl: Ctl, learn: Option<super::learn::LearnCtl>, category: InspectorCategory) {
    let locked = learn.is_some_and(|l| l.lesson.peek().is_some() || l.exercise.peek().is_some());
    ctl.act(Action::OpenInspector(if locked && category == InspectorCategory::Style {
        InspectorCategory::Learn
    } else {
        category
    }));
}

/// Reveal a specific section only for a targeted request; ordinary navigation
/// deliberately does not scroll or reopen native disclosures.
pub(super) fn reveal_control(id: &'static str) {
    spawn(async move {
        super::ctl::yield_frame().await;
        let id = serde_json::Value::String(id.into());
        let _ = document::eval(&format!(
            "const target = document.getElementById({id}); if (target && !target.closest('[hidden]')) {{ for (let p = target; p; p = p.parentElement) if (p.tagName === 'DETAILS') p.open = true; const control = target.matches('input,button,select,summary') ? target : target.querySelector('summary,input,button,select'); target.scrollIntoView({{block:'nearest'}}); control?.focus({{preventScroll:true}}); }} return true;"
        ));
    });
}

#[component]
pub fn EditorShell() -> Element {
    let ctl = use_ctl();
    use_context_provider(super::wizards::FitCtl::new);
    let inspector_width = use_signal(|| 288.0_f64);
    let mut inspector_max = use_signal(|| 480.0_f64);
    let mut touch = use_signal(|| None::<bool>);
    use_effect(move || {
        spawn(async move {
            if let Ok(coarse) = document::eval("return matchMedia('(pointer: coarse)').matches;").join::<bool>().await
                && touch.peek().is_none()
            {
                touch.set(Some(coarse));
            }
        });
    });
    super::playback::use_reduced_motion_sync();
    // Keep the production browser-title workaround for route-split builds.
    #[cfg(target_arch = "wasm32")]
    {
        let doc = try_use_context::<super::lifecycle::DocCtl>();
        let dirty = ctl.dirty;
        use_effect(move || {
            let _ = dirty();
            if let Some(d) = doc {
                let _ = d.life.read();
            }
            let mut suffix = String::from(" — ");
            suffix.push_str(&t("app-name"));
            let suffix = serde_json::Value::String(suffix);
            spawn(async move {
                super::ctl::yield_frame().await;
                let _ = document::eval(&format!(
                    "document.title = ((document.querySelector('[data-testid=doc-title]') || {{}}).textContent || '').trim() + {suffix}; return true;"
                ));
            });
        });
    }
    let learn = try_use_context::<super::learn::LearnCtl>();
    // Also normalize legacy/programmatic Style requests after a revealed lesson
    // or an exercise, where the core counts-hidden guard is intentionally off.
    use_effect(move || {
        let locked = learn.is_some_and(|l| l.lesson.read().is_some() || l.exercise.read().is_some());
        let category = ctl.session.read().ui.inspector;
        if locked && category == InspectorCategory::Style {
            ctl.act(Action::OpenInspector(InspectorCategory::Learn));
        }
    });
    let shell = use_memo(move || {
        let s = ctl.session.read();
        (s.ui.coarse, s.ui.inspector_open(), s.editor.edu.counts_hidden, s.editor.playback.open, s.loads)
    });
    let (coarse, open, counts_hidden, playback_open, loads) = shell();
    let class = if coarse { "shell studio coarse" } else { "shell studio" };
    rsx! {
        div {
            class, "data-testid": "shell", style: "--knot-studio-inspector: {inspector_width}px",
            onpointerdown: move |e| {
                let finger = e.pointer_type() != "mouse";
                if *touch.peek() != Some(finger) { touch.set(Some(finger)); }
            },
            onresize: move |e| {
                if let Ok(sz) = e.get_border_box_size() {
                    ctl.act(Action::ShellWidth(sz.width));
                    inspector_max.set(inspector_width_limit(sz.width));
                }
            },
            onkeydown: move |e| {
                let m = e.modifiers();
                if (m.ctrl() || m.meta())
                    // Canvas owns zoom keys; elsewhere web browser zoom remains native.
                    && let Some(k @ KeyName::Char('z' | 'y' | '1' | 'n' | 'o' | 's' | 'l')) = super::canvas::key_name(&e.key())
                    && ctl.key(k, Mods { shift: m.shift(), alt: m.alt(), ctrl: true })
                {
                    e.prevent_default();
                } else if (m.ctrl() || m.meta())
                    && let Some(KeyName::Char(c @ ('e' | 'p'))) = super::canvas::key_name(&e.key())
                {
                    e.prevent_default();
                    navigator().push(if c == 'e' { Route::Export {} } else { Route::Print {} });
                }
            },
            StudioHeader {}
            div { class: "studio-work", "data-inspector-open": if open { "true" } else { "false" },
                ToolRail {}
                div { class: "studio-stage",
                    ContextStrip { touch }
                    super::canvas::Canvas {}
                    // PlaybackData builds full geometry synchronously. A closed
                    // player must not subscribe to edits and rebuild it. Its
                    // controller (step, speed, maths) is retained in Session.
                    for generation in [loads] {
                        div { key: "{generation}", class: "studio-playback-host contents", hidden: counts_hidden,
                            if playback_open && !counts_hidden { super::playback::PlaybackPanel {} }
                        }
                    }
                }
                InspectorResize { width: inspector_width, maximum: inspector_max }
                Inspector {}
                InspectorNav {}
            }
            StudioStatus {}
        }
        super::wizards::FitDialogs {}
    }
}

#[component]
fn StudioHeader() -> Element {
    let ctl = use_ctl();
    let lifecycle = try_use_context::<super::lifecycle::DocCtl>();
    let s = ctl.session.read();
    let undo = s.history.can_undo();
    let redo = s.history.can_redo();
    let sandbox = s.editor.sandbox;
    let playback = s.editor.playback.open;
    let playback_disabled = s.doc.grid().is_none() || s.editor.edu.counts_hidden;
    drop(s);
    rsx! {
        header { class: "studio-header", "data-f6": "menubar",
            details { class: "studio-dropdown", "data-studio-menu": "true",
                summary { class: "btn btn-sm btn-ghost studio-brand", aria_label: format!("{} · {}", t("app-name"), t("studio-application-menu")), aria_haspopup: "menu", aria_controls: "studio-application-menu",
                    KnotLogo {} span { {t("app-name")} } lucide::ChevronDown { ..icon_props() }
                }
                ul { id: "studio-application-menu", class: "knot-popover menu bg-base-100 rounded-box shadow-lg", role: "menu", "data-testid": "popover",
                    li { role: "none", Link { to: Route::Learn {}, {t("studio-learn")} } }
                    li { role: "none", Link { to: Route::Packs {}, {t("route-packs")} } }
                    li { role: "none", Link { to: Route::Settings {}, {t("route-settings")} } }
                    li { role: "none", Link { to: Route::Help {}, {t("route-help")} } }
                    if lifecycle.is_some_and(|d| !d.ui.read().recovery.is_empty()) {
                        li { role: "none", button { role: "menuitem", onclick: move |_| {
                            if let Some(d) = lifecycle { let mut ui = d.ui; ui.write().show_recovery = true; }
                        }, {t("doc-recover-title")} } }
                    }
                }
            }
            super::lifecycle::FileMenu {}
            details { class: "studio-dropdown studio-tools-menu", "data-studio-menu": "true",
                summary { class: "btn btn-sm btn-ghost", aria_haspopup: "menu", aria_controls: "studio-tools-menu", {t("studio-tools-menu")} lucide::ChevronDown { ..icon_props() } }
                ul { id: "studio-tools-menu", class: "knot-popover menu bg-base-100 rounded-box shadow-lg", role: "menu", "data-testid": "popover",
                    li { role: "none", button { id: "toolbar-sandbox", role: "menuitemcheckbox", aria_checked: sandbox, onclick: move |_| ctl.act(Action::SetSandbox(!sandbox)),
                        {t("sandbox")} if sandbox { lucide::Check { ..icon_props() } }
                    } }
                    li { role: "none", button { role: "menuitemcheckbox", aria_checked: playback, disabled: playback_disabled, "data-playback-toggle": "true",
                        onclick: move |_| ctl.act(Action::Playback(if playback { PlaybackAction::Close } else { PlaybackAction::Open })),
                        {t("playback-open")} if playback { lucide::Check { ..icon_props() } }
                    } }
                }
            }
            div { class: "studio-document",
                super::lifecycle::DocTitle {}
            }
            div { class: "studio-history",
                button { r#type: "button", class: "btn btn-sm btn-ghost btn-square", disabled: !undo, aria_label: t("ui-undo"), title: "{t(\"ui-undo\")} ({shortcut_label(\"Mod+Z\")})", onclick: move |_| ctl.act(Action::Undo), lucide::Undo2 { ..icon_props() } }
                button { r#type: "button", class: "btn btn-sm btn-ghost btn-square", disabled: !redo, aria_label: t("ui-redo"), title: "{t(\"ui-redo\")} ({shortcut_label(\"Mod+Shift+Z\")})", onclick: move |_| ctl.act(Action::Redo), lucide::Redo2 { ..icon_props() } }
            }
            div { class: "studio-header-actions",
                div { class: "studio-document-actions", super::lifecycle::HeaderDocActions {} }
                details { class: "studio-dropdown", "data-studio-menu": "true",
                    summary { class: "btn btn-sm btn-primary", aria_haspopup: "menu", aria_controls: "studio-export-menu", {t("route-export")} lucide::ChevronDown { ..icon_props() } }
                    ul { id: "studio-export-menu", class: "knot-popover menu bg-base-100 rounded-box shadow-lg", role: "menu", "data-testid": "popover",
                        li { role: "none", Link { to: Route::Export {}, lucide::Upload { ..icon_props() } {t("route-export")} } }
                        li { role: "none", Link { to: Route::Print {}, lucide::Printer { ..icon_props() } {t("route-print")} } }
                    }
                }
            }
        }
    }
}

#[component]
fn ToolRail() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let current = s.editor.tool;
    let phone = s.ui.phone;
    let tools: Vec<_> =
        super::free::tools_for(s.is_free(), s.editor.sandbox).into_iter().filter(|t| s.tool_available(*t)).collect();
    drop(s);
    rsx! {
        section { class: "studio-rail", "data-testid": "toolbar-region", aria_label: t("toolbar-aria"),
            div { class: "studio-tools", role: "toolbar", "data-testid": "toolbar", "data-f6": "toolbar", aria_label: t("toolbar-aria"), aria_orientation: if phone { "horizontal" } else { "vertical" },
                for tool in tools {
                    button { key: "{tool.label_id()}", r#type: "button", class: if current == tool { "studio-tool btn btn-sm btn-primary" } else { "studio-tool btn btn-sm btn-ghost" }, "data-tool": tool.class(), "data-tool-kind": tool.label_id(), aria_pressed: current == tool,
                        title: t(&format!("{}.tooltip", tool.label_id())), onclick: move |_| ctl.act(Action::SetTool(tool)),
                        {tool_icon(tool)} span { {t(tool.label_id())} }
                    }
                }
            }
        }
    }
}

#[component]
fn ContextStrip(touch: Signal<Option<bool>>) -> Element {
    let ctl = use_ctl();
    let learn = try_use_context::<super::learn::LearnCtl>();
    let locked = learn.is_some_and(|l| l.lesson.read().is_some() || l.exercise.read().is_some());
    let loc = super::style_panel::use_num_locale();
    let s = ctl.session.read();
    let tool = s.editor.tool;
    let no_counts = s.editor.edu.counts_hidden;
    let sym = s
        .editor
        .symmetry
        .iter()
        .map(|op| match op {
            SymmetryOp::MirrorH => {
                t(if s.doc.design().as_polar().is_some() { "sym-polar-mirror" } else { "sym-mirror-h" })
            }
            SymmetryOp::MirrorV => t("sym-mirror-v"),
            SymmetryOp::MirrorHV => format!("{} · {}", t("sym-mirror-h"), t("sym-mirror-v")),
            SymmetryOp::Rot2 => t("sym-rot2"),
            SymmetryOp::Rot4 => t("sym-rot4"),
            SymmetryOp::PolarRot(k) => crate::t!("sym-polar-rot", k = *k),
            SymmetryOp::Translate { .. } => t("ui-symmetry"),
        })
        .collect::<Vec<_>>()
        .join(" · ");
    let sym = if sym.is_empty() { t("studio-symmetry-off") } else { format!("{}: {sym}", t("ui-symmetry")) };
    let symmetry_supported = !s.is_free() && !crate::core::borders::is_border(s.doc.design());
    let sel = &s.editor.selection;
    let selected = tool == Tool::Select && !no_counts;
    let selection = if selected { selection_text(sel) } else { String::new() };
    let has_pivots = selected && !sel.pivots.is_empty();
    let ignore_breaks = s.editor.flood_ignore_breaks;
    let what_if = if s.editor.edu.no_what_if() {
        None
    } else {
        s.editor
            .what_if
            .as_ref()
            .map(|w| tf("status-whatif", &[("strands", crate::t!("status-strands", n = w.strands_after).into())]))
    };
    let offer = s.editor.flip_offer.is_some();
    let chain = s.editor.chain.is_some();
    let drawing = s.editor.path_draw.as_ref().map(|d| d.points.len());
    let placing = s.editor.placing.clone();
    let measure = s.editor.measure.map(|m| crate::core::guides::measure_label(&m, crate::i18n::length_unit(), loc));
    let grid_break = tool == Tool::Break && s.doc.grid().is_some();
    let break_zoom = s.break_zoom();
    let viewport = s.editor.viewport;
    let dot_break = grid_break || (tool == Tool::Break && s.doc.design().as_polar().is_some());
    let finger = touch().unwrap_or(s.ui.coarse || s.ui.phone);
    let hint = if dot_break && finger {
        t("hint-break-touch")
    } else if dot_break {
        t("hint-break-grid")
    } else if tool == Tool::Select && finger {
        t("hint-select-touch")
    } else if tool == Tool::MaskFlood && finger {
        t("hint-flood-touch")
    } else if finger && (tool.is_free() || tool.is_sandbox() || tool == Tool::Pan) {
        t(&format!("{}.touch", tool.label_id()))
    } else {
        t(&format!("{}.tooltip", tool.label_id()))
    };
    drop(s);
    rsx! {
        section { class: "studio-context", aria_label: t("studio-tool-options"),
            strong { {t(tool.label_id())} }
            if !selection.is_empty() {
                div { class: "studio-selection",
                    span { role: "status", "{selection}" }
                    if has_pivots {
                        for (value, label) in [(Break::Horizontal, "selection-horizontal"), (Break::Vertical, "selection-vertical"), (Break::None, "selection-clear")] {
                            button { key: "{label}", class: "btn btn-sm", onclick: move |_| ctl.act(Action::SelectionBreak(value)), {t(label)} }
                        }
                    }
                }
            } else if let Some(zoom) = break_zoom {
                if zoom > viewport.zoom {
                    button { class: "btn btn-sm btn-outline studio-zoom-edit",
                        onclick: move |_| ctl.act(Action::ZoomAbout(
                            crate::core::geometry::P2::new(viewport.size_px.x/2.0, viewport.size_px.y/2.0), zoom)),
                        {t("zoom-to-edit")}
                    }
                } else {
                    span { class: "text-sm", {t("a11y-canvas-help")} }
                }
            } else {
                // Forecasts occupy the hint's box without changing its intrinsic
                // size. Reflow here moves the Pivot out from under the pointer.
                span { class: "studio-tool-hint", title: "{hint}",
                    span { class: "studio-instruction", "{hint}" }
                    if let Some(w) = what_if {
                        span { class: "studio-forecast absolute inset-0 flex items-center pointer-events-none text-primary font-semibold", "data-testid": "whatif", "{w}" }
                    }
                }
            }
            if grid_break {
                details { class: "studio-dropdown studio-break-guide", "data-testid": "popover",
                    summary { class: "btn btn-sm btn-ghost studio-break-help", aria_label: t("hint-break-help"), title: t("hint-break-help"),
                        lucide::CircleQuestionMark { ..icon_props() } span { {t("hint-break-help")} }
                    }
                    div { class: "knot-popover bg-base-100 rounded-box shadow-lg p-3",
                        strong { {t("hint-break-help")} }
                        p { class: "my-2", {t("creation-help-break")} }
                        if !no_counts { p { {t("break-consequence")} } }
                        Link { class: "link link-primary", to: Route::Help {}, {t("route-help")} }
                    }
                }
            }
            if tool == Tool::MaskFlood {
                label { class: "label gap-2 cursor-pointer",
                    input { class: "checkbox checkbox-sm", r#type: "checkbox", checked: ignore_breaks,
                        onchange: move |e| ctl.act(Action::FloodIgnoreBreaks(e.checked())) }
                    {t("flood-ignore")}
                }
            }
            button { r#type: "button", class: "btn btn-sm btn-ghost", disabled: !symmetry_supported, "data-inspector-open": "design-panel", aria_controls: "design-panel", title: t("ui-symmetry"),
                onclick: move |_| { ctl.act(Action::OpenInspector(InspectorCategory::Design)); reveal_control("studio-symmetry-section"); },
                "{sym}"
            }
            span { class: "studio-scope", {if locked { t("studio-style-locked") } else { t("studio-style-scope") }} }
            super::views::ViewSwitcher {}
            if tool == Tool::Cut { ActiveCutSettings {} }
            if chain { button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::Free(FreeAction::EndChain)), {t("free-end-chain")} } }
            if let Some(n) = drawing {
                span { {tf("border-drawing", &[("n", n.into())])} }
                button { r#type: "button", class: "btn btn-sm btn-primary", onclick: move |_| ctl.act(Action::Border(BorderAction::FinishPath)), {t("border-path-finish")} }
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::Border(BorderAction::UndoPoint)), {t("border-path-undo")} }
                button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| ctl.act(Action::Border(BorderAction::CancelPath)), {t("border-path-cancel")} }
            }
            if let Some(d) = placing {
                span { {tf("capsule-placing", &[("id", d.capsule.into())])} }
                Button { r#type: "button", size: ButtonSize::Sm, onclick: move |_| ctl.act(Action::Capsule(CapsuleAction::TurnDraft)), {t("capsule-turn")} }
                Toggle { size: ToggleSize::Sm, pressed: Some(d.mirror), color: mode_color(d.mirror),
                    on_pressed_change: move |_| ctl.act(Action::Capsule(CapsuleAction::MirrorDraft)), {t("capsule-mirror")}
                }
                Button { r#type: "button", size: ButtonSize::Sm, class: "btn-ghost", onclick: move |_| ctl.act(Action::Capsule(CapsuleAction::CancelPlace)), {t("border-path-cancel")} }
            }
            if let Some(m) = measure {
                span { {tf("measure-readout", &[("m", m.into())])} }
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::ClearMeasure), {t("measure-clear")} }
            }
            if offer {
                span { class: "flex flex-wrap items-center gap-2 [inline-size:100%]", "data-testid": "offer", role: "group",
                    {t("symmetry-flip-offer")}
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| ctl.act(Action::AcceptFlipOffer), {t("ui-flip")} }
                    button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| ctl.act(Action::DismissFlipOffer), {t("ui-not-now")} }
                }
            }
        }
    }
}

pub(super) fn selection_text(sel: &crate::core::state::Selection) -> String {
    [
        ("selection-pivots", sel.pivots.len()),
        ("selection-cells", sel.cells.len()),
        ("selection-strands", sel.strands.len()),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(id, n)| tf(id, &[("n", n.into())]))
    .collect::<Vec<_>>()
    .join(" · ")
}

/// Active tool settings shared with other shell compositions. IDs are distinct
/// from the retained Design inspector so radio groups cannot interfere.
#[component]
pub fn ActiveCutSettings() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let kind = s.editor.cut_kind;
    let glyph = s.editor.zoomorph_glyph.clone();
    let pending = s.editor.merge_first.is_some();
    drop(s);
    rsx! {
        div { class: "studio-cut-settings", role: "group", aria_label: t("workspace-cut-settings"),
            label { class: "label", r#for: "workspace-cut-kind", {t("cut-kind")} }
            select { id: "workspace-cut-kind", class: "select select-sm",
                onchange: move |e| {
                    if let Some(kind) = CutKind::ALL.into_iter().find(|k| k.key() == e.value()) {
                        ctl.act(Action::SetCutKind(kind));
                    }
                },
                for k in CutKind::ALL {
                    option { value: k.key(), selected: kind == k, {t(crate::core::borders::end_label_id(k.key()))} }
                }
            }
            if kind == CutKind::Zoomorph {
                label { class: "label", r#for: "workspace-cut-glyph", {t("termination-glyph")} }
                super::art::GlyphPicker { id: "workspace-cut-glyph", value: glyph, on_change: move |g| ctl.act(Action::SetZoomorphGlyph(g)) }
            }
            if kind == CutKind::Merge {
                span { role: "status", {t(if pending { "cut-merge-second" } else { "cut-merge-first" })} }
            }
        }
    }
}

/// Reserve most of the workspace for the canvas, including at desktop zoom.
fn inspector_width_limit(shell_width: f64) -> f64 {
    (shell_width * 0.4).clamp(260.0, 480.0)
}

fn category_info(category: InspectorCategory) -> (&'static str, &'static str) {
    match category {
        InspectorCategory::Design => ("design-panel", "panel-design"),
        InspectorCategory::Style => ("style-panel", "panel-style"),
        InspectorCategory::Analysis => ("studio-analysis-panel", "studio-analysis"),
        InspectorCategory::History => ("studio-history-panel", "panel-history"),
        InspectorCategory::Learn => ("studio-learn-panel", "studio-learn"),
    }
}

#[component]
fn InspectorNav() -> Element {
    let ctl = use_ctl();
    let learn = try_use_context::<super::learn::LearnCtl>();
    let locked = learn.is_some_and(|l| l.lesson.read().is_some() || l.exercise.read().is_some());
    let s = ctl.session.read();
    let selected = s.ui.inspector;
    let open = s.ui.inspector_open();
    let counts_hidden = s.editor.edu.counts_hidden;
    drop(s);
    let mut categories = vec![
        InspectorCategory::Design,
        InspectorCategory::Style,
        InspectorCategory::Analysis,
        InspectorCategory::History,
    ];
    if locked {
        categories.push(InspectorCategory::Learn);
    }
    rsx! {
        nav { class: "studio-inspector-nav", aria_label: t("studio-inspector"),
            for category in categories {
                {
                    let (id, label) = category_info(category);
                    let disabled = (category == InspectorCategory::Style && locked) || (category == InspectorCategory::Analysis && counts_hidden);
                    rsx! {
                        button { key: "{id}", r#type: "button", class: "btn btn-ghost studio-destination", disabled,
                            "data-auxiliary": matches!(category, InspectorCategory::Analysis | InspectorCategory::History),
                            aria_pressed: open && selected == category, aria_controls: id, "data-inspector-open": id,
                             title: if category == InspectorCategory::Style && locked { t("studio-style-locked") } else { format!("{}: {}", t("studio-open-inspector"), t(label)) },
                            onclick: move |_| open_inspector(ctl, learn, category),
                            match category {
                                InspectorCategory::Design => rsx! { lucide::Grid2x2 { ..icon_props() } },
                                InspectorCategory::Style => rsx! { lucide::Palette { ..icon_props() } },
                                InspectorCategory::Analysis => rsx! { lucide::ChartNoAxesCombined { ..icon_props() } },
                                InspectorCategory::History => rsx! { lucide::History { ..icon_props() } },
                                InspectorCategory::Learn => rsx! { lucide::BookOpen { ..icon_props() } },
                            }
                            span { {t(label)} }
                        }
                    }
                }
            }
            button { class: "btn btn-ghost studio-destination studio-collapse", aria_controls: "studio-inspector", aria_expanded: open,
                "data-inspector-close": open.then(|| "true".to_string()),
                "data-inspector-open": (!open).then(|| category_info(selected).0.to_string()),
                aria_label: if open { t("studio-close-inspector") } else { t("studio-open-inspector") },
                title: if open { t("studio-close-inspector") } else { t("studio-open-inspector") },
                onclick: move |_| if open { ctl.act(Action::CloseInspector); } else { open_inspector(ctl, learn, selected); },
                if open {
                    lucide::PanelRightClose { ..icon_props() }
                } else {
                    lucide::PanelRightOpen { ..icon_props() }
                }
            }
        }
    }
}

#[component]
fn InspectorResize(mut width: Signal<f64>, maximum: Signal<f64>) -> Element {
    let ctl = use_ctl();
    let mut drag = use_signal(|| None::<(f64, f64)>);
    let hidden = !ctl.session.read().ui.inspector_open() || ctl.session.read().ui.narrow;
    use_effect(move || {
        let clamped = width().clamp(260.0, maximum());
        if clamped != width() {
            width.set(clamped);
        }
    });
    rsx! {
        div { id: "studio-resize", class: "studio-inspector-resize", hidden, role: "separator", tabindex: "0",
            aria_orientation: "vertical", aria_label: t("studio-resize-inspector"), aria_controls: "studio-inspector",
            aria_valuemin: "260", aria_valuemax: maximum(), aria_valuenow: width(),
            title: t("studio-resize-inspector"),
            onpointerdown: move |e| {
                e.prevent_default(); drag.set(Some((e.client_coordinates().x, width())));
                let id = e.pointer_id();
                let _ = document::eval(&format!("document.getElementById('studio-resize')?.setPointerCapture({id}); return true;"));
            },
            onpointermove: move |e| if let Some((x, start)) = drag() { width.set((start + x - e.client_coordinates().x).clamp(260.0, maximum())); },
            onpointerup: move |_| drag.set(None),
            onpointercancel: move |_| drag.set(None),
            ondoubleclick: move |_| width.set(288.0_f64.min(maximum())),
            onkeydown: move |e| {
                let next = match e.key() { Key::ArrowLeft => Some(width() + 16.0), Key::ArrowRight => Some(width() - 16.0), Key::Home => Some(260.0), Key::End => Some(maximum()), _ => None };
                if let Some(next) = next { e.prevent_default(); e.stop_propagation(); width.set(next.clamp(260.0, maximum())); }
            },
        }
    }
}

#[component]
fn Inspector() -> Element {
    let ctl = use_ctl();
    let mut expanded = use_signal(|| false);
    use_effect(move || {
        let s = ctl.session.read();
        if (!s.ui.narrow || !s.ui.inspector_open() || s.editor.playback.open) && *expanded.peek() {
            expanded.set(false);
        }
    });
    let learn = try_use_context::<super::learn::LearnCtl>();
    let lesson = learn.is_some_and(|l| l.lesson.read().is_some());
    let exercise = learn.is_some_and(|l| l.exercise.read().is_some());
    let s = ctl.session.read();
    let open = s.ui.inspector_open();
    let narrow = s.ui.narrow;
    let category = s.ui.inspector;
    let loads = s.loads;
    let counts_hidden = s.editor.edu.counts_hidden;
    drop(s);
    let analysis_active = open && category == InspectorCategory::Analysis && !counts_hidden;
    let style_active = open && category == InspectorCategory::Style && !lesson && !exercise;
    rsx! {
        aside { id: "studio-inspector", class: "studio-inspector", hidden: !open, aria_label: t("studio-inspector"), "data-f6": "inspector", "data-expanded": expanded(),
            div { class: "studio-inspector-heading",
                h2 { {t(category_info(category).1)} }
                button { class: "btn btn-sm btn-ghost studio-expand", hidden: !narrow, aria_controls: "studio-inspector", aria_pressed: expanded(),
                    aria_label: t(if expanded() { "inspector-restore" } else { "inspector-expand" }),
                    title: t(if expanded() { "inspector-restore" } else { "inspector-expand" }),
                    onclick: move |_| expanded.toggle(),
                    if expanded() {
                        lucide::Minimize2 { ..icon_props() }
                    } else {
                        lucide::Maximize2 { ..icon_props() }
                    }
                }
                button { r#type: "button", class: "btn btn-sm btn-ghost", "data-inspector-close": "true", aria_label: t("studio-close-inspector"), title: t("studio-close-inspector"), onclick: move |_| ctl.act(Action::CloseInspector), lucide::X { ..icon_props() } }
            }
            // A keyed list makes adoption invalidate local fields even in split
            // builds; category switches only change hidden on the stable bodies.
            for generation in [loads] {
                div { key: "{generation}", class: "studio-inspector-panels",
                    section { id: "design-panel", class: "studio-inspector-body", hidden: category != InspectorCategory::Design, aria_label: t("panel-design"),
                        super::design_panel::DesignContents {}
                    }
                    section { id: "style-panel", class: "studio-inspector-body", hidden: category != InspectorCategory::Style || lesson || exercise, aria_label: t("panel-style"),
                        super::style_panel::StyleContents { active: style_active }
                    }
                    section { id: "studio-analysis-panel", class: "studio-inspector-body", hidden: category != InspectorCategory::Analysis || counts_hidden, aria_label: t("studio-analysis"),
                        AnalysisContents { active: analysis_active }
                    }
                    section { id: "studio-history-panel", class: "studio-inspector-body", hidden: category != InspectorCategory::History, aria_label: t("panel-history"), HistoryPanel {} }
                    section { id: "studio-learn-panel", class: "studio-inspector-body", hidden: category != InspectorCategory::Learn || (!lesson && !exercise), aria_label: t("studio-learn"),
                        if learn.is_some() {
                            div { hidden: !lesson, super::lesson::LessonRunner {} }
                            div { hidden: !exercise, aria_label: t("exercise-panel"), super::exercise::ExerciseRunner {} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AnalysisContents(active: bool) -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let grid = s.doc.grid().is_some();
    let playback_open = s.editor.playback.open;
    let counts_hidden = s.editor.edu.counts_hidden;
    drop(s);
    rsx! {
        div { hidden: counts_hidden,
            section { aria_label: t("panel-validity"),
                super::validity::ValidityPanel { active, dimensions: rsx! {
                    super::design_panel::PendingSize {}
                    DesignDimensions { analysis: true }
                    super::fab_export::LastJob {}
                } }
            }
            // Opening transfers focus to the player. A Toggle would refocus its own button.
            Button { r#type: "button", id: "toolbar-playback", "data-playback-toggle": "true", size: ButtonSize::Sm,
                color: if playback_open { ButtonColor::Primary } else { ButtonColor::Default },
                aria_pressed: playback_open, disabled: !grid || counts_hidden,
                title: if !grid { t("playback-grid-only") } else { t("playback-open.tooltip") },
                onclick: move |_| ctl.act(Action::Playback(if playback_open { PlaybackAction::Close } else { PlaybackAction::Open })), {t("playback-open")}
            }
            ExplainList { active }
        }
    }
}

#[component]
pub(super) fn DesignDimensions(analysis: bool) -> Element {
    let ctl = use_ctl();
    let loc = super::style_panel::use_num_locale();
    let s = ctl.session.read();
    let category = if analysis { InspectorCategory::Analysis } else { InspectorCategory::Design };
    if !s.ui.inspector_open() || s.ui.inspector != category {
        return rsx! {};
    }
    let d = ctl.derived.read();
    let grid = crate::core::export::grid_extent_mm(&s.doc.document);
    if !d.scene_complete
        || d.stage != Stage::Idle
        || d.scene_for != crate::core::derive::scene_key(&s.doc, s.editor.view)
    {
        return rsx! {};
    }
    let Some(artwork) = d.artwork_mm else { return rsx! {} };
    let length = |v| crate::core::guides::length_text(v, crate::i18n::length_unit(), loc);
    rsx! {
        section { class: "studio-dimensions",
            dl {
                for (id, (w, h)) in grid.map(|g| ("size-grid", g)).into_iter().chain([("size-ribbon", artwork)]) {
                    dt { {t(id)} }
                    dd { "{length(w)} × {length(h)}" }
                }
            }
            if analysis {
                div { class: "flex flex-wrap gap-3",
                    Link { class: "link link-primary", to: Route::Print {}, {t("route-print")} }
                    Link { class: "link link-primary", to: Route::Export {}, {t("dimensions-proof")} }
                }
            }
        }
    }
}

#[component]
fn StudioStatus() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let d = ctl.derived.read();
    let (strands, crossings, regions) = d.knot.as_ref().map_or((0, 0, 0), |k| {
        let c = k.counts();
        (c.strands, c.crossings, c.regions)
    });
    let current = d.knot_for == s.doc.design_rev;
    let (badge_class, vtext) = if current && d.no_weave() {
        ("badge badge-outline", t("studio-no-weave"))
    } else if let Some(knot) = d.knot.as_ref().filter(|_| current) {
        let validity = knot.validity();
        let class = match validity {
            Validity::Alternating => "badge badge-outline badge-success",
            Validity::Open { .. } => "badge badge-outline badge-info",
            _ => "badge badge-outline badge-warning",
        };
        (class, t(validity_id(validity)))
    } else {
        ("badge badge-outline", t("canvas-updating"))
    };
    let position = match (free::free(s.doc.design()), s.editor.hit_hover, s.editor.hover) {
        (Some(g), Some(Hit::Free(FreeHit::Vertex(v))), _) => tf(
            "status-free-vertex",
            &[("n", (v.0 + 1).into()), ("pinned", g.vertices.get(&v).is_some_and(|x| x.pinned).into())],
        ),
        (Some(g), Some(Hit::Free(FreeHit::Edge(e))), _) => tf(
            "status-free-edge",
            &[("n", (e.0 + 1).into()), ("state", g.edges.get(&e).map_or("cross", |x| free::state_key(x.state)).into())],
        ),
        (Some(g), _, _) => tf("free-counts", &[("vertices", g.vertices.len().into()), ("edges", g.edges.len().into())]),
        (None, _, Hover::Pivot(p)) => {
            let (row, col) = pivot_row_col(p);
            tf(
                "status-pivot-break",
                &[("row", row.into()), ("col", col.into()), ("brk", t(break_id(s.break_of(p))).into())],
            )
        }
        (None, _, Hover::Cell(c)) => tf("status-cell", &[("row", (c.row + 1).into()), ("col", (c.col + 1).into())]),
        (None, _, Hover::None) => {
            let (row, col) = pivot_row_col(s.editor.cursor.pivot);
            tf("status-pivot", &[("row", row.into()), ("col", col.into())])
        }
    };
    let progress = match d.stage {
        Stage::Idle => None,
        Stage::Weaving { done, total } => Some(("stage-weaving", done * 100 / total.max(1))),
        Stage::LayingOut { done, total } => Some(("stage-laying-out", done * 100 / total.max(1))),
        Stage::Listing { done, total } => Some(("stage-listing", done * 100 / total.max(1))),
    };
    let counts_hidden = s.editor.edu.counts_hidden;
    let analysis_open = s.ui.inspector_open() && s.ui.inspector == InspectorCategory::Analysis;
    let pct = s.editor.viewport.percent();
    let manual = s.editor.navigated;
    let notice = s.ui.notice.clone();
    let diagnostic = d.timings.diagnostic_json();
    let fallback = d
        .lists
        .as_ref()
        .filter(|l| l.fallback)
        .map(|_| tf("hint-view-fallback", &[("view", t(s.editor.view.label_id()).into())]));
    drop(s);
    drop(d);
    rsx! {
        footer { class: "studio-status", "data-testid": "statusbar", "data-derive-timings": diagnostic, aria_label: t("status-aria"), "data-f6": "status",
            if counts_hidden {
                span { class: "text-knot-muted", {t("edu-counts-after-reveal")} }
            } else {
                button { r#type: "button", class: "btn btn-sm btn-ghost", "data-testid": "strand-count", aria_live: "polite", aria_atomic: "true", "data-inspector-open": "studio-analysis-panel", aria_controls: "studio-analysis-panel", aria_expanded: analysis_open,
                    onclick: move |_| ctl.act(Action::OpenInspector(InspectorCategory::Analysis)), {crate::t!("status-strands", n = strands)}
                }
                button { r#type: "button", class: badge_class, "data-testid": "badge", "data-inspector-open": "validity-heading", aria_controls: "studio-analysis-panel", aria_expanded: analysis_open,
                    aria_label: tf("validity-aria", &[("validity", vtext.clone().into())]), onclick: move |_| ctl.act(Action::OpenInspector(InspectorCategory::Analysis)), "{vtext}"
                }
                span { class: "studio-counts", {crate::t!("status-crossings-regions", c = crossings, r = regions)} }
                span { class: "studio-position text-knot-muted", title: "{position}", "{position}" }
                details { class: "studio-dropdown studio-more-status",
                    summary { class: "btn btn-sm btn-ghost", aria_label: t("status-aria"), title: t("status-aria"), lucide::Info { ..icon_props() } }
                    div { class: "knot-popover bg-base-100 rounded-box shadow-lg p-3",
                        p { {crate::t!("status-crossings-regions", c = crossings, r = regions)} }
                        p { "{position}" }
                        p { {t(crate::i18n::length_unit().label_id())} }
                        p { class: "text-knot-muted", {concat!("v", env!("CARGO_PKG_VERSION"))} }
                    }
                }
            }
            div { class: "studio-display",
                div { class: "studio-zoom",
                    if manual {
                        button { class: "btn btn-sm", onclick: move |_| ctl.act(Action::ZoomFit), {t("ui-zoom-fit")} }
                    }
                    button { r#type: "button", class: "btn btn-sm btn-ghost", aria_label: t("ui-zoom-out"), title: t("ui-zoom-out"), onclick: move |_| ctl.act(Action::ZoomOut), lucide::Minus { ..icon_props() } }
                    details { class: "studio-dropdown", "data-studio-menu": "true",
                        summary { class: "btn btn-sm btn-ghost", aria_haspopup: "menu", "data-testid": "zoom-label", title: t("studio-zoom"), "{crate::i18n::num(pct as f64, 0)} %" lucide::ChevronDown { ..icon_props() } }
                        ul { class: "knot-popover menu bg-base-100 rounded-box shadow-lg", role: "menu", "data-testid": "popover",
                            li { role: "none", button { role: "menuitem", onclick: move |_| ctl.act(Action::ZoomFit), {t("ui-zoom-fit")} } }
                            li { role: "none", button { role: "menuitem", onclick: move |_| ctl.act(Action::Zoom100), {t("ui-zoom-100")} } }
                        }
                    }
                    button { r#type: "button", class: "btn btn-sm btn-ghost", aria_label: t("ui-zoom-in"), title: t("ui-zoom-in"), onclick: move |_| ctl.act(Action::ZoomIn), lucide::Plus { ..icon_props() } }
                }
                span { class: "text-knot-muted", {t(crate::i18n::length_unit().label_id())} }
                super::lifecycle::SaveStatus {}
                super::settings::ThemeSwitcher {}
            }
            span { class: "studio-version text-knot-muted", {concat!("v", env!("CARGO_PKG_VERSION"))} }
            if let Some(n) = notice { span { class: "studio-notice text-error", "data-testid": "notice", "{n}" } }
            if let Some(f) = fallback { span { class: "studio-notice text-error", "data-testid": "notice", "{f}" } }
            if let Some((id, p)) = progress { span { {tf("status-progress", &[("stage", t(id).into()), ("pct", p.into())])} } }
        }
    }
}
