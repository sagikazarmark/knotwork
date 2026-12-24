//! Home and the unified, transactional New Document chooser. Drafts and pack
//! installation live above routes; only successful adoption closes the chooser.

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_core::{Design, GridSource, Half};
use knotwork_format::Document;
use knotwork_geom::Style;

use super::Route;
use super::ctl::use_ctl;
use super::icons::{KnotLogo, icon_props};
use super::lifecycle::{Dialog, Modal, ModalSize, use_doc};
use crate::core::borders::{BorderAction, BorderSpec, PathKind};
use crate::core::new_source::{LatticeChoice, MAX_SIDE, NewSpec, PolarChoice, SizeRule, WrapChoice};
use crate::core::state::Action;
use crate::core::templates;
use crate::i18n::t;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Constructor {
    Grid,
    Free,
    Polar,
    Lattice,
    Wrapped,
    Border,
}
impl Constructor {
    fn description(self) -> &'static str {
        match self {
            Self::Grid => "new-source-grid-note",
            Self::Free => "new-source-free-note",
            Self::Polar => "new-source-polar-note",
            Self::Lattice => "new-source-lattice-note",
            Self::Wrapped => "new-source-wrapped-note",
            Self::Border => "new-source-border-note",
        }
    }
    fn command_label(self) -> &'static str {
        match self {
            Self::Free => "doc-new-free",
            Self::Border => "doc-new-border",
            Self::Polar | Self::Lattice | Self::Wrapped => "doc-new-source",
            Self::Grid => "doc-new",
        }
    }
    const ALL: [Self; 6] = [Self::Grid, Self::Free, Self::Polar, Self::Lattice, Self::Wrapped, Self::Border];
    fn label(self) -> &'static str {
        match self {
            Self::Grid => "new-grid",
            Self::Free => "free-panel",
            Self::Polar => "new-polar",
            Self::Lattice => "new-lattice",
            Self::Wrapped => "new-wrapped",
            Self::Border => "new-border",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreationDraft {
    constructor: Constructor,
    cols: String,
    rows: String,
    polar: PolarChoice,
    sectors: String,
    rings: String,
    corners: String,
    lattice: LatticeChoice,
    side: String,
    height: String,
    wrap: WrapChoice,
    wrap_cols: String,
    wrap_rows: String,
    border: Result<BorderSpec, String>,
    query: String,
    pack: String,
    selected: Option<String>,
}

/// Source diagrams are domain marks, drawn consistently rather than relying
/// on platform-dependent Unicode glyphs.
#[component]
fn SourceIcon(constructor: Constructor) -> Element {
    let path = match constructor {
        Constructor::Grid => "M4 4h16v16H4zM4 9h16M4 15h16M9 4v16M15 4v16",
        Constructor::Free => "m12 3 9 9-9 9-9-9Z",
        Constructor::Polar => "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
        Constructor::Lattice => "m12 3 8 4.5v9L12 21l-8-4.5v-9Z",
        Constructor::Wrapped => "M5 7a8 8 0 1 1-1 9M5 2v5h5",
        Constructor::Border => "m7 6 14 0-5 12H2Z",
    };
    rsx! { svg { class: "creation-source-icon", width: "24", height: "24", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false", path { d: path } } }
}
impl Default for CreationDraft {
    fn default() -> Self {
        Self {
            constructor: Constructor::Grid,
            cols: "8".into(),
            rows: "8".into(),
            polar: PolarChoice::Annulus,
            sectors: "12".into(),
            rings: "3".into(),
            corners: "3".into(),
            lattice: LatticeChoice::Triangle,
            side: "5".into(),
            height: "5".into(),
            wrap: WrapChoice::CylinderAround,
            wrap_cols: "12".into(),
            wrap_rows: "3".into(),
            border: Ok(BorderSpec::default()),
            query: String::new(),
            pack: String::new(),
            selected: None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Cols,
    Rows,
    Sectors,
    Rings,
    Corners,
    Side,
    Height,
    WrapCols,
    WrapRows,
}
impl Field {
    fn id(self) -> &'static str {
        match self {
            Self::Cols => "creation-cols",
            Self::Rows => "creation-rows",
            Self::Sectors => "creation-sectors",
            Self::Rings => "creation-rings",
            Self::Corners => "creation-corners",
            Self::Side => "creation-side",
            Self::Height => "creation-height",
            Self::WrapCols => "creation-wrap-cols",
            Self::WrapRows => "creation-wrap-rows",
        }
    }
}
impl CreationDraft {
    fn field(&self, field: Field) -> (&str, &'static str, SizeRule) {
        use Field::*;
        let whole = SizeRule::whole(1, MAX_SIDE);
        match field {
            Cols => (&self.cols, "new-cols-cells", whole),
            Rows => (&self.rows, "new-rows-cells", whole),
            Sectors => (&self.sectors, "new-sectors", SizeRule::whole(3, MAX_SIDE)),
            Rings => {
                (&self.rings, "new-rings", if self.polar == PolarChoice::Annulus { SizeRule::ANNULUS } else { whole })
            }
            Corners => (&self.corners, "new-k", SizeRule::whole(3, MAX_SIDE)),
            Side => (&self.side, if self.lattice == LatticeChoice::Hexagon { "new-radius" } else { "new-side" }, whole),
            Height => (&self.height, "new-rows-cells", whole),
            WrapCols => (&self.wrap_cols, "new-cols-cells", whole),
            WrapRows => (&self.wrap_rows, "new-rows-cells", whole),
        }
    }

    fn validated(&self, field: Field) -> Result<Half, String> {
        let (value, label, rule) = self.field(field);
        let n = rule.parse(value, label).map_err(|e| e.render())?;
        if field == Field::Corners
            && self.polar == PolarChoice::Rosette
            && let Ok(sectors) = self.validated(Field::Sectors)
            && !sectors.ceil().is_multiple_of(n.ceil())
        {
            return Err(t("creation-corners-divide"));
        }
        Ok(n)
    }

    fn summary(&self) -> String {
        let size = match self.constructor {
            Constructor::Grid => format!("{} × {}", self.cols, self.rows),
            Constructor::Free => String::new(),
            Constructor::Polar => format!("{} × {}", self.sectors, self.rings),
            Constructor::Lattice if self.lattice == LatticeChoice::Tilted => format!("{} × {}", self.side, self.height),
            Constructor::Lattice => self.side.clone(),
            Constructor::Wrapped => format!("{} × {}", self.wrap_cols, self.wrap_rows),
            Constructor::Border => self.border.as_ref().map(|s| t(s.kind.label_id())).unwrap_or_default(),
        };
        format!("{} {}", t(self.constructor.label()), size).trim().to_owned()
    }
    pub fn document(&self) -> Result<Document, String> {
        use Field::*;
        let spec = match self.constructor {
            Constructor::Grid => {
                return Ok(Document::new(
                    Design::grid(GridSource::new(self.validated(Cols)?.ceil(), self.validated(Rows)?.ceil())),
                    Style::default(),
                ));
            }
            Constructor::Free => return Ok(crate::core::free::new_document()),
            Constructor::Polar => NewSpec::Polar {
                kind: self.polar,
                sectors: self.validated(Sectors)?.ceil(),
                rings: self.validated(Rings)?,
                k: if self.polar == PolarChoice::Rosette { self.validated(Corners)?.ceil() } else { 3 },
            },
            Constructor::Lattice => NewSpec::Lattice {
                kind: self.lattice,
                a: self.validated(Side)?.ceil(),
                b: if self.lattice == LatticeChoice::Tilted { self.validated(Height)?.ceil() } else { 1 },
            },
            Constructor::Wrapped => NewSpec::Wrapped {
                wrap: self.wrap,
                cols: self.validated(WrapCols)?.ceil(),
                rows: self.validated(WrapRows)?.ceil(),
            },
            Constructor::Border => {
                return self
                    .border
                    .as_ref()
                    .map_err(Clone::clone)?
                    .document()
                    .map_err(|e| crate::core::borders::error_text(&e));
            }
        };
        spec.validated_design().map(|design| Document::new(design, Style::default())).map_err(|e| t(e.message_id()))
    }
}

#[derive(Clone, Copy)]
struct CreationCtl {
    draft: Signal<CreationDraft>,
    packs: Signal<bool>,
    border: super::border::BorderForm,
}
pub fn use_creation_provider() {
    let border = super::border::use_border_form();
    let mut creation = use_context_provider(|| CreationCtl {
        draft: Signal::new(CreationDraft::default()),
        packs: Signal::new(false),
        border,
    });
    use_effect(move || {
        creation.draft.write().border = border.spec();
    });
}

/// Document commands also originate outside the Router (native shortcuts).
#[component]
pub fn CreationRouteBridge() -> Element {
    let doc = use_doc();
    let nav = use_navigator();
    let mut creation = use_context::<CreationCtl>();
    use_effect(move || {
        if doc.ui.read().dialog != Some(Dialog::NewDocument) {
            return;
        }
        creation.packs.set(false);
        let mut ui = doc.ui;
        ui.write().dialog = None;
        nav.push(Route::NewDocument {});
    });
    rsx! {}
}

#[derive(Clone, PartialEq)]
struct TemplateEntry {
    id: String,
    title: String,
    note: String,
    pack: String,
    pack_name: String,
    licence: String,
    category: Option<crate::core::packs::PackCategory>,
    unverified: bool,
    repeat: Option<u32>,
    document: Document,
}
fn catalogue(set: &crate::core::packs::PackSet) -> Vec<TemplateEntry> {
    let mut entries: Vec<_> = templates::TEMPLATES
        .iter()
        .filter_map(|tpl| {
            Some(TemplateEntry {
                id: format!("builtin:{}", tpl.id),
                title: tpl.title.into(),
                note: tpl.note.into(),
                pack: "builtin".into(),
                pack_name: t("new-builtin"),
                licence: templates::LICENCE.into(),
                category: None,
                unverified: false,
                repeat: None,
                document: templates::instantiate(tpl).ok()?,
            })
        })
        .collect();
    entries.extend(set.templates().into_iter().map(|(pack, tpl)| {
        let mut document = tpl.document.clone();
        document.meta.template = false;
        document.meta.ext.insert("template_id".into(), tpl.id.clone().into());
        TemplateEntry {
            id: format!("{}:{}", pack.id(), tpl.id),
            title: tpl
                .entry
                .title_id
                .as_deref()
                .map(t)
                .or_else(|| tpl.entry.title.clone())
                .unwrap_or_else(|| tpl.id.clone()),
            note: tpl.entry.description_id.as_deref().map(t).unwrap_or_default(),
            pack: pack.id().into(),
            pack_name: pack.manifest.name.clone(),
            licence: pack.manifest.licence.clone().unwrap_or_default(),
            category: Some(crate::core::packs::PackCategory::of(tpl)),
            unverified: tpl.entry.unverified,
            repeat: tpl.entry.repeat,
            document,
        }
    }));
    entries
}

#[component]
pub fn Home() -> Element {
    let doc = use_doc();
    let ctl = use_ctl();
    let nav = use_navigator();
    let mut creation = use_context::<CreationCtl>();
    let busy = doc.ui.read().busy;
    let recent = doc.ui.read().recent.clone();
    let has_recent = !recent.is_empty();
    rsx! {
        document::Title { {t("app-name")} }
        main { class: "document-home", "data-testid": "document-home",
            onkeydown: move |e| { if e.modifiers().ctrl() || e.modifiers().meta() {
                match e.key() {
                    Key::Character(c) if c.eq_ignore_ascii_case("n") => { e.prevent_default(); nav.push(Route::NewDocument {}); }
                    Key::Character(c) if c.eq_ignore_ascii_case("o") => { e.prevent_default(); doc.request(ctl, crate::core::lifecycle::DocAction::Open); }
                    _ => {}
                }
            } },
            header { class: "home-header",
                strong { class: "home-brand", KnotLogo {} {t("app-name")} }
                span { class: "home-label text-sm text-knot-muted", {t("new-home-label")} }
                div { class: "home-preferences",
                    super::settings::ThemeSwitcher {}
                    Link { class: "home-settings btn btn-sm btn-square btn-ghost", to: Route::Settings {}, aria_label: t("route-settings"), title: t("route-settings"), lucide::Settings { ..icon_props() } }
                }
                nav { aria_label: t("studio-application-menu"),
                    Link { class: "btn btn-sm btn-primary", to: Route::NewDocument {}, {t("new-document-title")} }
                    button { class: "btn btn-sm btn-ghost", disabled: busy, onclick: move |_| doc.request(ctl, crate::core::lifecycle::DocAction::Open), {t("doc-open")} }
                    Link { class: "btn btn-sm btn-ghost", to: Route::Packs {}, {t("packs-title")} }
                    Link { class: "btn btn-sm btn-ghost", to: Route::Learn {}, {t("studio-learn")} }
                }
            }
            section { class: "home-start",
                h1 { {t("new-home-title")} } p { class: "home-lede", {t("new-home-note")} }
                div { class: "home-choices",
                    Link { class: "home-choice", to: Route::NewDocument {},
                        span { class: "home-choice-work", aria_hidden: "true",
                            TemplateImage { document: Document::new(Design::grid(GridSource::new(5, 5)), Style::default()), title: t("new-grid"), construction: true }
                        }
                        h2 { {t("new-home-create-title")} } p { {t("new-home-create")} }
                        span { class: "home-choice-link", {t("new-choose-source")} lucide::ArrowRight { ..icon_props() } }
                    }
                    Link { class: "home-choice", to: Route::Templates {},
                        span { class: "home-choice-work", aria_hidden: "true",
                            if let Ok(document) = templates::instantiate(&templates::TEMPLATES[11]) {
                                TemplateImage { document, title: templates::TEMPLATES[11].title.to_string() }
                            }
                        }
                        h2 { {t("new-home-template-title")} } p { {t("new-home-template-note")} }
                        span { class: "home-choice-link", {t("new-browse-templates")} lucide::ArrowRight { ..icon_props() } }
                    }
                }
                div { class: "home-bottom",
                    section { aria_labelledby: "home-inspiration-title",
                        h2 { id: "home-inspiration-title", {t("new-inspiration")} }
                        div { class: "home-inspiration",
                            for index in [0usize,4,5] {
                                button { key: "{index}", class: "home-example", onclick: move |_| {
                                    let mut d = creation.draft.write(); d.query.clear(); d.pack.clear(); d.selected = Some(format!("builtin:{}", templates::TEMPLATES[index].id)); drop(d);
                                    nav.push(Route::Templates {});
                                },
                                    div { class: "home-example-preview", TemplateImage { document: templates::instantiate(&templates::TEMPLATES[index]).unwrap(), title: templates::TEMPLATES[index].title.to_string() } }
                                    span { "{templates::TEMPLATES[index].title}" }
                                }
                            }
                        }
                    }
                    section { class: "home-continue", "data-recent": has_recent, aria_labelledby: "home-continue-title",
                        h2 { id: "home-continue-title", {t("new-continue")} }
                        if recent.is_empty() { p { class: "text-sm text-knot-muted", {t("doc-recent-empty")} } }
                        for entry in recent {
                            button { class: "home-recent", disabled: busy || entry.missing,
                                onclick: move |_| doc.guard(ctl, super::lifecycle::Pending::OpenRecent(entry.clone())),
                                strong { "{entry.name}" }
                                if let Some(hint) = entry.location_hint.clone() { span { class: "text-sm text-knot-muted", "{hint}" } }
                            }
                        }
                        button { class: "btn btn-sm btn-outline", disabled: busy, onclick: move |_| doc.request(ctl, crate::core::lifecycle::DocAction::Open), {t("doc-open")} }
                        if !doc.ui.read().recovery.is_empty() {
                            button { class: "btn btn-sm btn-outline", disabled: busy, onclick: move |_| { let mut ui = doc.ui; ui.write().show_recovery = true; }, {t("doc-recover-title")} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TemplateImage(document: Document, title: String, #[props(default)] construction: bool) -> Element {
    let glyph_revision = super::ctl::use_glyph_revision();
    // The editor's scheduler handles large Scenes after adoption. Never run
    // an unbounded synchronous SVG layout from a parameter keystroke.
    // A conservative constant-time bound: enumerating user_pivots just to
    // decide whether to show a preview is itself expensive on large lattices.
    let large = match &document.design.source {
        knotwork_core::Source::Grid(g) => u64::from(g.cols) * u64::from(g.cell_rows()) > 128,
        knotwork_core::Source::Polar(p) => u64::from(p.sectors) * u64::from(p.rings.ceil()) > 128,
        knotwork_core::Source::Lattice(l) => match l.extent {
            knotwork_core::LatticeExtent::Hexagon { radius } => radius > 5,
            knotwork_core::LatticeExtent::Triangle { side } => side > 16,
            knotwork_core::LatticeExtent::Rect { cols, rows } => u64::from(cols) * u64::from(rows) > 128,
            knotwork_core::LatticeExtent::Parallelogram { a, b } => u64::from(a) * u64::from(b) > 128,
        },
        _ => crate::core::derive::pivot_count(&crate::core::doc::DocState::new(document.clone())) > 256,
    };
    let src = use_resource(use_reactive(
        (&document, &large, &construction),
        move |(document, large, construction)| async move {
            let _ = glyph_revision();
            super::lifecycle::sleep_ms(150).await;
            if large {
                return None;
            }
            let view = if construction {
                knotwork_render::View::Construction {
                    dots: true,
                    breaks: true,
                    bands: true,
                    cell_lines: true,
                    grey_k: 25,
                }
            } else {
                knotwork_render::View::finished()
            };
            templates::thumbnail_for_view(&document, &view).ok().map(|svg| templates::svg_data_url(&svg))
        },
    ));
    rsx! {
        if large { p { class: "text-knot-muted", {t("new-preview-large")} } }
        else if let Some(Some(src)) = src.read().as_ref() { img { src: src.clone(), alt: crate::i18n::tf("templates-thumb-alt", &[("title", title.into())]), loading: "lazy", width: "160", height: "120" } }
    }
}

#[component]
pub fn NewDocumentDialog(templates: bool) -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let nav = use_navigator();
    let mut creation = use_context::<CreationCtl>();
    let initial_id = use_hook(|| doc.life.peek().doc_id.clone());
    let packs = super::packs::use_packs();
    let entries = use_memo(move || catalogue(&packs.set.read()));
    let draft = creation.draft.read().clone();
    let built = use_memo(use_reactive(&templates, move |templates| {
        if templates { Err(t("new-select-template")) } else { creation.draft.read().document() }
    }));
    let selected = entries().into_iter().find(|e| draft.selected.as_ref() == Some(&e.id));
    let matches = |e: &TemplateEntry| {
        (draft.pack.is_empty() || draft.pack == e.pack)
            && format!("{} {}", e.title, e.note).to_lowercase().contains(&draft.query.to_lowercase())
    };
    let selection_visible = selected.as_ref().is_some_and(matches);
    let candidate = if templates {
        selected.as_ref().map(|e| Ok(e.document.clone())).unwrap_or_else(|| Err(t("new-select-template")))
    } else {
        built()
    };
    let busy = doc.ui.read().busy || doc.ui.read().confirm.is_some();
    let packs_open = (creation.packs)();
    use_effect(use_reactive((&templates, &packs_open), move |(templates, packs_open)| {
        let selector = if packs_open {
            "#creation-back"
        } else if templates {
            "#creation-search"
        } else {
            ".creation-source[aria-pressed=true]"
        };
        spawn(async move {
            super::ctl::yield_frame().await;
            let _ = document::eval(&format!(
                "requestAnimationFrame(() => {{
                    const el = document.querySelector('{selector}');
                    el?.focus({{preventScroll:true}});
                    el?.scrollIntoView({{block:'nearest'}});
                }}); return true;"
            ));
        });
    }));
    use_effect(move || {
        if doc.life.read().doc_id != initial_id {
            nav.replace(Route::Editor {});
        }
    });
    let mut close = move |_: ()| {
        if !doc.ui.peek().busy && doc.ui.peek().confirm.is_none() {
            creation.packs.set(false);
            nav.push(Route::Editor {});
        }
    };
    let valid = candidate.is_ok() && (!templates || selection_visible) && !busy;
    let summary = if templates {
        selected.as_ref().map(|entry| entry.title.clone()).unwrap_or_else(|| t("new-select-template"))
    } else {
        draft.summary()
    };
    let create = EventHandler::new(move |_: ()| {
        if !valid {
            return;
        }
        if let Ok(document) = candidate.clone() {
            if !templates
                && draft.constructor == Constructor::Border
                && let Ok(border) = &draft.border
                && border.kind.drawn()
            {
                let mut ui = doc.ui;
                ui.write().after_load = Some(Action::Border(BorderAction::DrawPath(border.kind == PathKind::Closed)));
            }
            doc.open_untitled(ctl, document, vec![]);
        }
    });
    rsx! {
        div { class: "creation-host",
        Modal { title: t("new-document-title"), size: ModalSize::Large,
            class: "creation-dialog max-[800px]:w-full! max-[800px]:max-w-full! max-[800px]:h-dvh! max-[800px]:max-h-dvh! max-[800px]:rounded-none!", onclose: close,
            if (creation.packs)() {
                div { class: "creation-scroll",
                    button { id: "creation-back", class: "btn btn-outline", disabled: busy, onclick: move |_| creation.packs.set(false), {t("new-back")} }
                    super::pack_manager::ImportPanel {} super::pack_manager::PackManager {}
                }
            } else {
                div { class: "creation-tabs", role: "group", aria_label: t("new-document-title"),
                    Link { class: "creation-tab", aria_current: if !templates { "page" }, to: Route::NewDocument {}, {t("new-create-tab")} }
                    Link { class: "creation-tab", aria_current: if templates { "page" }, to: Route::Templates {}, {t("new-from-template")} }
                    span { class: "creation-context text-sm text-knot-muted", {t(if ctl.has_document() { "new-keep-current-note" } else { "new-no-document-note" })} }
                }
                form { class: "flex flex-col flex-1 min-h-0", novalidate: true, onsubmit: move |e| { e.prevent_default(); create.call(()); },
                    div { class: "creation-scroll creation-body", "data-templates": templates,
                        section { class: "creation-choices",
                            if templates { TemplateBrowser { entries: entries() } }
                            else {
                                p { class: "text-sm text-knot-muted", {t("new-choose-source-note")} }
                                div { class: "creation-sources",
                                     for c in Constructor::ALL { button { r#type: "button", title: t(c.command_label()), class: "creation-source", "data-testid": "creation-source", aria_pressed: draft.constructor == c,
                                        onclick: move |_| {
                                            creation.draft.write().constructor = c;
                                            spawn(async move {
                                                super::ctl::yield_frame().await;
                                                let _ = document::eval("const group = document.querySelector('.creation-detail');
                                                    const control = group?.querySelector('input,select,button') ?? group;
                                                    group?.scrollIntoView({block:'start'});
                                                    control?.focus({preventScroll:true});
                                                    control?.scrollIntoView({block:'nearest'}); return true;");
                                            });
                                        },
                                        SourceIcon { constructor: c }
                                        span { strong { {t(c.label())} } small { {t(c.description())} } }
                                    } }
                                }
                            }
                        }
                        section { class: "creation-detail", tabindex: "-1",
                            if templates {
                                if let Some(entry) = selected {
                                    h2 { id: "creation-preview-title", tabindex: "-1", "{entry.title}" } p { "{entry.note}" }
                                    p { class: "text-sm text-knot-muted", "{entry.pack_name} · {entry.licence}" }
                                    TemplateMetadata { category: entry.category, unverified: entry.unverified, repeat: entry.repeat }
                                    div { class: "creation-preview", TemplateImage { document: entry.document, title: entry.title } }
                                }
                                else { div { class: "creation-preview creation-empty", lucide::Sparkles { ..icon_props() } p { {t("new-select-template")} } } }
                                p { class: "text-sm text-knot-muted", {t("new-template-copy-note")} }
                                if !selection_visible && draft.selected.is_some() { p { role: "status", {t("new-select-template")} } }
                            } else {
                                 h2 { {t(draft.constructor.label())} }
                                 p { id: "creation-source-guidance", class: "creation-source-guidance text-sm text-knot-muted", {t(draft.constructor.description())} }
                                ConstructorFields {}
                                if draft.constructor != Constructor::Free { p { class: "text-sm text-knot-muted", {t(if draft.constructor == Constructor::Grid { "new-grid-units-note" } else { "new-source-note" })} } }
                                if let Ok(document) = built() {
                                    if draft.constructor == Constructor::Free {
                                        div { class: "creation-preview creation-empty", lucide::Plus { ..icon_props() } strong { {t("free-panel")} } p { {t("new-free-note")} } }
                                    }
                                    else { div { class: "creation-preview", TemplateImage { document, title: t("new-preview-label") } } }
                                } else if let Err(error) = built() { p { class: "text-error", role: "status", "{error}" } }
                                if draft.constructor != Constructor::Grid { p { class: "text-sm text-knot-muted", {t("new-default-style-note")} } }
                            }
                        }
                    }
                    footer { class: "creation-footer",
                        span { class: "creation-footer-title", "{summary}" }
                        button { r#type: "button", class: "btn btn-outline", disabled: busy, onclick: move |_| close(()),
                            {t(if ctl.has_document() { "new-cancel-document" } else { "new-cancel-home" })}
                        }
                        button { r#type: "submit", class: "btn btn-primary", id: "new-create", disabled: !valid,
                            if templates { {t("new-create-copy")} } else { {t("new-create-document")} }
                        }
                    }
                }
            }
        }
        }
    }
}

#[component]
fn TemplateBrowser(entries: Vec<TemplateEntry>) -> Element {
    let mut creation = use_context::<CreationCtl>();
    let d = creation.draft.read().clone();
    let mut pack_names = std::collections::BTreeMap::new();
    for e in &entries {
        pack_names.insert(e.pack.clone(), e.pack_name.clone());
    }
    let shown: Vec<_> = entries
        .into_iter()
        .filter(|e| {
            (d.pack.is_empty() || d.pack == e.pack)
                && format!("{} {}", e.title, e.note).to_lowercase().contains(&d.query.to_lowercase())
        })
        .collect();
    rsx! {
        div { class: "creation-filters",
        label { class: "creation-field", {t("new-search")} input { id: "creation-search", class: "input", r#type: "search", value: "{d.query}", oninput: move |e| creation.draft.write().query = e.value() } }
        label { class: "creation-field", {t("packs-title")} select { class: "select", value: "{d.pack}", onchange: move |e| creation.draft.write().pack = e.value(),
            option { value: "", {t("templates-all")} }
            for (id,name) in pack_names { option { value: id, "{name}" } }
        } }
        }
        button { r#type: "button", class: "btn btn-sm btn-outline", onclick: move |_| creation.packs.set(true), {t("new-import-packs")} }
        if shown.is_empty() { p { {t("new-no-templates")} } }
        if !d.query.is_empty() || !d.pack.is_empty() { button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| { let mut d = creation.draft.write(); d.query.clear(); d.pack.clear(); }, {t("templates-all")} } }
        div { class: "creation-templates",
            for entry in shown {
                button { key: "{entry.id}", r#type: "button", class: "creation-template", "data-template": entry.id.clone(), aria_pressed: d.selected.as_ref() == Some(&entry.id),
                    onclick: move |_| {
                        creation.draft.write().selected = Some(entry.id.clone());
                        let _ = document::eval("requestAnimationFrame(() => { const title = document.querySelector('#creation-preview-title'); title?.focus(); title?.scrollIntoView({block:'nearest'}); }); return true;");
                    },
                    div { class: "creation-template-preview", TemplateImage { document: entry.document, title: entry.title.clone() } }
                    strong { "{entry.title}" } small { "{entry.pack_name}" }
                    if entry.unverified { span { class: "badge badge-sm badge-outline badge-warning", "data-testid": "template-unverified", title: t("templates-unverified.tooltip"), {t("templates-unverified")} } }
                }
            }
        }
    }
}

#[component]
fn TemplateMetadata(
    category: Option<crate::core::packs::PackCategory>,
    unverified: bool,
    repeat: Option<u32>,
) -> Element {
    rsx! {
        if let Some(category) = category {
            p { class: "text-sm text-knot-muted", {t(category.label_id())} }
            if category == crate::core::packs::PackCategory::Allen { p { class: "text-sm text-knot-muted", {t("templates-allen-note")} } }
        }
        if let Some(n) = repeat { p { class: "text-sm text-knot-muted", {crate::t!("templates-repeat", n = n)} } }
        if unverified { p { class: "text-sm text-warning", {t("templates-unverified")} " — " {t("templates-unverified.tooltip")} } }
    }
}

#[component]
fn ConstructorFields() -> Element {
    use Field::*;
    let mut creation = use_context::<CreationCtl>();
    let d = creation.draft.read().clone();
    let field = |which: Field| {
        let (value, label, rule) = d.field(which);
        let error = d.validated(which).err();
        let id = which.id();
        let hint = if d.constructor == Constructor::Grid { "creation-grid-hint".into() } else { format!("{id}-hint") };
        let described = format!("{hint} {id}-error");
        rsx! {
            div { class: "creation-field",
                label { r#for: id, {t(label)} }
                input { id, class: "input", r#type: "text", inputmode: "decimal", value: value.to_owned(),
                    aria_invalid: if error.is_some() { "true" } else { "false" }, aria_describedby: described,
                    onkeydown: move |e| { if e.key() == Key::Enter {
                        e.prevent_default();
                        let _ = document::eval("document.querySelector('#new-create:not(:disabled)')?.click(); return true;");
                    } },
                    oninput: move |e| { let mut d = creation.draft.write(); *match which {
                        Cols => &mut d.cols, Rows => &mut d.rows, Sectors => &mut d.sectors, Rings => &mut d.rings,
                        Corners => &mut d.corners, Side => &mut d.side, Height => &mut d.height, WrapCols => &mut d.wrap_cols, WrapRows => &mut d.wrap_rows,
                    } = e.value(); }
                }
                if d.constructor != Constructor::Grid {
                    small { id: "{id}-hint", class: "text-sm text-knot-muted",
                        {crate::t!(if rule.half { "creation-half-hint" } else { "creation-whole-hint" }, min = rule.min.to_string(), max = rule.max)}
                    }
                }
                small { id: "{id}-error", class: "text-error", aria_live: "polite", {error.clone().unwrap_or_default()} }
            }
        }
    };
    rsx! {
        match d.constructor {
            Constructor::Grid => rsx! {
                div { class: "creation-dimensions", {field(Cols)} {field(Rows)} }
                small { class: "text-sm text-knot-muted", id: "creation-grid-hint", {crate::t!("creation-whole-hint", min = "1", max = MAX_SIDE)} }
            },
            Constructor::Free => rsx! {},
            Constructor::Polar => rsx! {
                div { class: "creation-kinds", for (kind,id) in [(PolarChoice::Annulus,"new-annulus"),(PolarChoice::Disc,"new-disc"),(PolarChoice::Rosette,"new-rosette")] {
                    button { r#type: "button", class: "btn btn-sm", aria_pressed: d.polar == kind, onclick: move |_| creation.draft.write().polar = kind, {t(id)} }
                } }
                div { class: "creation-dimensions", {field(Sectors)} {field(Rings)} }
                if d.polar == PolarChoice::Rosette { {field(Corners)} }
            },
            Constructor::Lattice => rsx! {
                div { class: "creation-kinds", for (kind,id) in [(LatticeChoice::Triangle,"new-triangle"),(LatticeChoice::Hexagon,"new-hexagon"),(LatticeChoice::Tilted,"new-tilted")] {
                    button { r#type: "button", class: "btn btn-sm", aria_pressed: d.lattice == kind, onclick: move |_| creation.draft.write().lattice = kind, {t(id)} }
                } }
                div { class: "creation-dimensions",
                    {field(Side)}
                    if d.lattice == LatticeChoice::Tilted { {field(Height)} }
                }
            },
            Constructor::Wrapped => rsx! {
                div { class: "creation-kinds", for (kind,id) in [(WrapChoice::CylinderAround,"new-cylinder-around"),(WrapChoice::CylinderUp,"new-cylinder-up"),(WrapChoice::Torus,"new-torus")] {
                    button { r#type: "button", class: "btn btn-sm", aria_pressed: d.wrap == kind, onclick: move |_| creation.draft.write().wrap = kind, {t(id)} }
                } }
                div { class: "creation-dimensions", {field(WrapCols)} {field(WrapRows)} }
            },
            Constructor::Border => rsx! { BorderFields {} },
        }
    }
}

#[component]
fn BorderFields() -> Element {
    super::border::new_border_fields(use_context::<CreationCtl>().border)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooser_preserves_pack_attribution_repeat_and_unverified_metadata() {
        fn root() -> Element {
            use_creation_provider();
            let packs = super::super::packs::PacksCtl::load(knotwork_platform::Platform::memory());
            let entries = catalogue(&packs.set.read());
            let allen: Vec<_> =
                entries.iter().filter(|e| e.category == Some(crate::core::packs::PackCategory::Allen)).collect();
            assert_eq!(allen.len(), 8);
            assert_eq!(allen.iter().filter(|e| e.unverified).count(), 6);
            assert!(allen.iter().any(|e| e.repeat == Some(3)));
            assert!(allen.iter().any(|e| e.repeat == Some(2)));
            for entry in &entries {
                assert!(!entry.document.meta.template, "chooser adopts an editable copy");
                assert!(!entry.licence.is_empty());
            }
            let selected = allen.iter().find(|e| e.unverified && e.repeat == Some(3)).unwrap();
            rsx! {
                TemplateMetadata { category: selected.category, unverified: selected.unverified, repeat: selected.repeat }
                TemplateBrowser { entries }
            }
        }
        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(&t("templates-cat-allen")));
        assert!(html.contains(&t("templates-unverified.tooltip")));
        assert!(html.contains("repeat 3 cells"));
        assert_eq!(html.matches("data-template=\"knot.default:knot.allen.").count(), 8);
        assert_eq!(html.matches("data-testid=\"template-unverified\"").count(), 6);
        assert!(html.contains("data-template=\"knot.default:knot.plait.5x7\""));
    }

    #[test]
    fn border_constructor_renders_path_and_corner_fields_for_a_valid_candidate() {
        fn root() -> Element {
            use_creation_provider();
            let mut creation = use_context::<CreationCtl>();
            use_hook(move || creation.draft.write().constructor = Constructor::Border);
            let candidate = creation.draft.read().document().unwrap();
            assert!(matches!(candidate.design.source, knotwork_core::Source::Border(_)));
            rsx! { ConstructorFields {} }
        }
        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for id in ["new-border-rectangle", "new-border-closed", "new-border-corner"] {
            assert!(html.contains(&format!("id=\"{id}\"")), "missing {id}");
        }
    }

    #[test]
    fn invalid_border_form_blocks_creation_without_blocking_other_sources() {
        let mut draft = CreationDraft { constructor: Constructor::Border, ..CreationDraft::default() };
        assert!(draft.document().is_ok());
        draft.border = Err(t("creation-required"));
        assert_eq!(draft.document().unwrap_err(), t("creation-required"));
        draft.constructor = Constructor::Grid;
        assert!(draft.document().is_ok());
        draft.constructor = Constructor::Border;
        assert!(draft.document().is_err(), "switching Sources retains the Border error");
        draft.border = Ok(BorderSpec::default());
        assert!(draft.document().is_ok());
    }

    #[test]
    fn creation_ranges_and_field_errors_retain_the_exact_draft() {
        let mut d = CreationDraft::default();
        for (value, id) in [
            ("", "creation-required"),
            ("abc", "creation-number"),
            ("2.5", "creation-whole"),
            ("121", "creation-range"),
        ] {
            d.cols = value.into();
            let before = d.clone();
            assert_eq!(
                d.document().unwrap_err(),
                SizeRule::whole(1, MAX_SIDE).parse(value, "new-cols-cells").unwrap_err().render()
            );
            assert_eq!(SizeRule::whole(1, MAX_SIDE).parse(value, "new-cols-cells").unwrap_err().id, id);
            assert_eq!(d, before, "validation never repairs a draft");
        }
        d.cols = "120".into();
        assert_eq!(d.document().unwrap().design.as_grid().unwrap().cols, 120);
        d.constructor = Constructor::Polar;
        d.sectors = "2".into();
        assert!(d.validated(Field::Sectors).is_err());
        d.sectors = "3".into();
        d.rings = "0,5".into();
        assert_eq!(d.document().unwrap().design.as_polar().unwrap().rings, Half(1));
        for kind in [PolarChoice::Disc, PolarChoice::Rosette] {
            d.polar = kind;
            assert!(d.validated(Field::Rings).is_err());
            assert_eq!(d.rings, "0,5");
            d.rings = "1".into();
            assert!(d.document().is_ok());
            d.rings = "0,5".into();
        }
        d.polar = PolarChoice::Rosette;
        d.sectors = "12".into();
        d.rings = "2".into();
        d.corners = "5".into();
        assert_eq!(d.validated(Field::Corners).unwrap_err(), t("creation-corners-divide"));
        d.corners = "4".into();
        assert!(d.document().is_ok());
    }

    #[test]
    fn constructor_fields_associate_errors_and_accept_correction() {
        use std::{cell::RefCell, rc::Rc};
        #[derive(Clone)]
        struct Seed(Rc<RefCell<Option<Signal<CreationDraft>>>>);
        fn root(seed: Seed) -> Element {
            use_creation_provider();
            let creation = use_context::<CreationCtl>();
            use_hook(move || {
                *seed.0.borrow_mut() = Some(creation.draft);
            });
            rsx! { ConstructorFields {} }
        }
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Seed(out.clone()));
        dom.rebuild_in_place();
        let mut draft = out.borrow().unwrap();
        for value in ["4.25", "", "9"] {
            dom.in_runtime(|| draft.write().cols = value.into());
            for _ in 0..3 {
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
            }
            let html = dioxus_ssr::render(&dom);
            let field = html.split("id=\"creation-cols\"").nth(1).unwrap().split('>').next().unwrap();
            assert!(field.contains("aria-describedby=\"creation-grid-hint creation-cols-error\""));
            assert!(html.contains("aria-describedby=\"creation-grid-hint creation-rows-error\""));
            assert_eq!(html.matches("id=\"creation-grid-hint\"").count(), 1);
            assert!(field.contains(&format!("value=\"{value}\"")));
            let valid = value == "9";
            assert!(field.contains(&format!("aria-invalid=\"{}\"", !valid)));
            assert_eq!(dom.in_runtime(|| draft.peek().document().is_ok()), valid);
            assert_eq!(dom.in_runtime(|| draft.peek().cols.clone()), value);
        }
    }

    #[test]
    fn source_parameters_are_validated_only_when_relevant() {
        let mut d = CreationDraft { constructor: Constructor::Lattice, ..CreationDraft::default() };
        d.height.clear();
        assert!(d.document().is_ok(), "Triangle does not use Rows");
        d.lattice = LatticeChoice::Tilted;
        assert!(d.document().is_err());
        d.height = "6".into();
        assert!(d.document().is_ok());
        d.constructor = Constructor::Polar;
        d.rings = "2.5".into();
        assert!(d.document().is_ok());
        d.polar = PolarChoice::Disc;
        assert!(d.document().is_err());
        d.rings = "2.25".into();
        d.polar = PolarChoice::Annulus;
        assert!(d.document().is_err(), "never silently round rings");
        d.constructor = Constructor::Free;
        assert_eq!(d.document().unwrap(), crate::core::free::new_document());
    }

    #[test]
    fn independent_constructor_drafts_preserve_grid_dimensions() {
        let mut d = CreationDraft {
            cols: "12".into(),
            rows: "6".into(),
            constructor: Constructor::Polar,
            ..CreationDraft::default()
        };
        assert!(d.document().is_ok());
        d.constructor = Constructor::Grid;
        let doc = d.document().unwrap();
        assert_eq!(doc.design.as_grid().unwrap().cols, 12);
        assert_eq!(doc.design.as_grid().unwrap().cell_rows(), 6);
    }
}
