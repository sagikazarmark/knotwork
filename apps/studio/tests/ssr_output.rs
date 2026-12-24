//! Renders the appearance & output components with `dioxus-ssr` (no browser,
//! no lifecycle host): the Style panel, the View switcher and the Explain
//! list, with a Session and the in-memory Platform in context.

use dioxus::prelude::*;
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::ctl::Ctl;
use knotwork_studio::ui::editor::ExplainList;
use knotwork_studio::ui::style_panel::StyleContents;
use knotwork_studio::ui::views::ViewSwitcher;

use knotwork_studio::ui::design_panel as design_body;

#[component]
fn Root() -> Element {
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        ViewSwitcher {}
        StyleContents {}
        ExplainList {}
    }
}

fn render() -> String {
    let mut dom = VirtualDom::new(Root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn style_panel_views_and_explain_render() {
    let html = render();
    // Style panel: Width and Gap as quantities with unit pickers, the choices.
    for label in
        ["Width", "Gap", "Cell size", "Curve family", "Cusp", "Colouring", "Stroke style", "Background", "Preset"]
    {
        assert!(html.contains(&format!(">{label}<")), "{label} missing");
    }
    assert!(html.contains("id=\"style-width\""), "width input");
    assert!(html.contains("value=\"0.3\""), "default Width 0.3 cell in the point locale");
    assert!(html.contains(">×Width<"), "Gap offers ×Width");
    // The turn offset: Auto ticked, the slider disabled at Auto's value.
    assert!(html.contains("id=\"style-meta-offset-auto\"") && html.contains(">Turn offset<"), "turn offset control");
    assert!(html.contains("id=\"style-meta-offset\""), "turn offset slider");
    // The crossing slide: a slider from 0.2 to 0.8 of the cell edge on a Grid, at ½.
    assert!(html.contains("id=\"style-slide\"") && html.contains(">Crossing slide<"), "crossing slide slider");
    assert!(html.contains("min=\"0.2\"") && html.contains("max=\"0.8\""), "Grid slide range");
    assert!(html.contains(">Arcs (biarc)<"), "the Biarc family is offered");
    assert!(html.contains(">Okabe–Ito<"), "palette list");
    assert!(html.contains(">Bold<") && html.contains(">Dense<"), "bundled Style presets");
    assert!(html.contains("data-testid=\"space-between-runs\""), "the space between parallel runs");
    // View switcher: four Views in the compact selector, Finished selected.
    for v in ["Finished", "Skeleton", "Construction sheet", "X-ray"] {
        assert!(html.contains(&format!(">{v}<")), "{v}");
    }
    assert!(html.contains("id=\"view-select\""));
    assert!(html.contains("selected"));
    // The basic explanation is visible; the theorem requires Show the maths.
    assert!(html.contains("2 × 3 cells (2 columns, 3 rows)"));
    assert!(!html.contains("gcd("));
    assert!(html.contains("data-fact=\"fact-grid-size\""));
    assert!(html.contains("Show the maths"));
    assert!(!html.contains("{ $"), "no unfilled placeholders");
}

#[derive(Clone)]
struct InspectorSeed {
    session: Session,
    out: std::rc::Rc<std::cell::RefCell<Option<Ctl>>>,
}

fn inspector_root(seed: InspectorSeed) -> Element {
    let ctl = use_context_provider(|| Ctl::new(seed.session.clone()));
    use_context_provider(knotwork_platform::Platform::memory);
    *seed.out.borrow_mut() = Some(ctl);
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost {
            design_body::DesignContents {}
            knotwork_studio::ui::style_panel::StyleContents {}
        }
    }
}

#[test]
fn inspector_bodies_preserve_source_controls_without_shell_landmarks() {
    use knotwork_core::{Design, Half, PolarSource};
    use knotwork_format::Document;
    use knotwork_geom::Style;
    use knotwork_studio::core::borders::{BorderSpec, PathKind};

    let cases = [
        (
            Session::default(),
            vec!["cols", "rows", "anchor", "open-fit-field", "capsule-panel", "studio-symmetry-section"],
        ),
        (Session::new(knotwork_studio::core::free::new_document()), vec!["free-relax", "free-counts"]),
        (
            Session::new(Document::new(Design::polar(PolarSource::annulus(6, Half::int(2))), Style::default())),
            vec!["source-a", "source-b", "polar-rot"],
        ),
        (
            Session::new(BorderSpec { kind: PathKind::Straight, ..BorderSpec::default() }.document().unwrap()),
            vec!["border-end-start", "border-end-end", "border-fit-auto"],
        ),
    ];
    for (session, ids) in cases {
        let out = Default::default();
        let mut dom = VirtualDom::new_with_props(inspector_root, InspectorSeed { session, out });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for id in ids.into_iter().chain([
            "sandbox-toggle",
            "style-width",
            "style-gap",
            "style-colouring",
            "style-art",
            "style-effects",
        ]) {
            assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "{id}: {html}");
        }
        assert!(html.contains("data-testid=\"layers-panel\""));
        assert!(html.contains("id=\"studio-guides-section\""));
        assert!(!html.contains("<aside") && !html.contains("data-f6") && !html.contains("side-tabpanel"));
    }
}

#[test]
#[cfg(feature = "desktop")]
fn changing_source_in_a_mounted_design_body_keeps_hook_order_stable() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    let _guard = runtime.enter();
    let out = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut dom =
        VirtualDom::new_with_props(inspector_root, InspectorSeed { session: Session::default(), out: out.clone() });
    dom.rebuild_in_place();
    let mut ctl = out.borrow().unwrap();
    for doc in [knotwork_studio::core::free::new_document(), Session::default().doc.document] {
        dom.in_runtime(|| knotwork_studio::core::lifecycle::load_document(&mut ctl.session.write(), doc));
        for _ in 0..4 {
            dom.process_events();
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(dioxus_ssr::render(&dom).contains("id=\"cols\""));
}

// The desktop feature supplies the real timer runtime and event serialization.
#[cfg(feature = "desktop")]
mod quantity_events {
    use super::*;
    use dioxus::core::ElementId;

    #[derive(Clone)]
    struct QuantitySeed {
        out: std::rc::Rc<std::cell::RefCell<Option<Ctl>>>,
        standalone: bool,
    }

    fn quantity_root(seed: QuantitySeed) -> Element {
        let ctl = use_hook(|| Ctl::new(Session::default()));
        if !seed.standalone {
            provide_context(ctl);
        }
        *seed.out.borrow_mut() = Some(ctl);
        let style = ctl.session.read().doc.document.style.clone();
        rsx! {
            knotwork_studio::ui::style_panel::QuantityField {
                id: "test-quantity",
                label_id: "style-width",
                value: style.width,
                rule: knotwork_studio::core::quantity::QtyRule::width(knotwork_studio::core::quantity::UnitChoice::Cell),
                units: vec![knotwork_studio::core::quantity::UnitChoice::Cell, knotwork_studio::core::quantity::UnitChoice::Mm],
                ctx: knotwork_studio::core::style_edit::unit_context(&style),
                on_change: move |q| ctl.act(knotwork_studio::core::state::Action::Appearance(
                    knotwork_studio::core::appearance::AppearanceAction::Style(
                        knotwork_studio::core::style_edit::StyleEdit::Width(q), knotwork_studio::core::quantity::NumLocale::Point,
                    )
                )),
            }
        }
    }

    struct QuantityHarness {
        dom: VirtualDom,
        ctl: Ctl,
        input: ElementId,
        unit: ElementId,
    }

    impl QuantityHarness {
        fn new(standalone: bool) -> Self {
            dioxus::html::set_event_converter(Box::new(dioxus::html::SerializedHtmlEventConverter));
            let out = std::rc::Rc::new(std::cell::RefCell::new(None));
            let mut dom = VirtualDom::new_with_props(quantity_root, QuantitySeed { out: out.clone(), standalone });
            let mut mutations = dioxus::core::Mutations::default();
            dom.rebuild(&mut mutations);
            let input = mutations
                .edits
                .iter()
                .find_map(|m| match m {
                    dioxus::core::Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
                    _ => None,
                })
                .expect("quantity input listener");
            let unit = mutations
                .edits
                .iter()
                .find_map(|m| match m {
                    dioxus::core::Mutation::NewEventListener { name, id } if name == "change" && *id != input => {
                        Some(*id)
                    }
                    _ => None,
                })
                .expect("quantity unit listener");
            let ctl = out.borrow().unwrap();
            let mut this = Self { dom, ctl, input, unit };
            this.flush();
            this
        }

        fn flush(&mut self) {
            for _ in 0..5 {
                self.dom.process_events();
                self.dom.render_immediate(&mut dioxus::core::NoOpMutations);
            }
        }

        fn input(&mut self, value: &str) {
            self.event("input", self.input, value);
        }

        fn event(&mut self, name: &str, target: ElementId, value: &str) {
            let event = dioxus::html::SerializedFormData::new(value.into(), vec![]);
            #[allow(deprecated)]
            self.dom.handle_event(
                name,
                std::rc::Rc::new(dioxus::html::PlatformEventData::new(Box::new(event))),
                target,
                true,
            );
            self.flush();
        }

        async fn preview(&mut self) {
            tokio::time::sleep(std::time::Duration::from_millis(70)).await;
            self.flush();
        }

        fn html(&self) -> String {
            dioxus_ssr::render(&self.dom)
        }

        fn width(&self) -> f64 {
            self.dom.in_runtime(|| self.ctl.session.peek().doc.document.style.width.value)
        }
    }

    #[test]
    fn quantities_cancel_stale_previews_and_reconcile_drafts_without_eating_typing() {
        tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
            let mut h = QuantityHarness::new(false);
            h.input("0.40");
            h.preview().await;
            assert_eq!(h.width(), 0.4);
            assert!(h.html().contains("value=\"0.40\""), "own preview preserves typed precision");

            h.input("0.5");
            h.input("invalid");
            h.preview().await;
            assert_eq!(h.width(), 0.4, "invalid draft cancels preceding valid preview");
            assert!(h.html().contains("aria-invalid=\"true\""));
            h.dom.in_runtime(|| h.ctl.act(knotwork_studio::core::state::Action::Undo));
            h.flush();
            assert!(h.html().contains("aria-invalid=\"false\""));
            assert!(!h.html().contains("value=\"invalid\""), "undo resets invalid draft");

            h.input("0.6");
            h.dom.in_runtime(|| {
                let mut s = h.ctl.session.write();
                knotwork_studio::core::lifecycle::load_document(&mut s, Session::default().doc.document);
            });
            // Let the pending callback race adoption, before a parent re-render.
            h.preview().await;
            assert_eq!(h.width(), 0.3, "pending preview cannot edit an adopted Document");
            assert!(!h.html().contains("value=\"0.6\""));

            h.input("0.7");
            h.dom.in_runtime(|| h.ctl.act(knotwork_studio::core::state::Action::GlobalFlip));
            h.preview().await;
            assert_eq!(h.width(), 0.3, "external Design revision invalidates pending preview");

            // A canceled adoption changes neither generation nor revisions.
            h.input("0.45");
            h.preview().await;
            assert_eq!(h.width(), 0.45);
            assert!(h.html().contains("value=\"0.45\""));

            h.input("unfinished");
            h.dom.in_runtime(|| h.ctl.act(knotwork_studio::core::state::Action::ToggleRulers));
            h.flush();
            assert!(h.html().contains("value=\"unfinished\""), "UI-only changes preserve drafts");
            h.dom.in_runtime(|| {
                let mut s = h.ctl.session.write();
                let doc = s.doc.document.clone();
                knotwork_studio::core::lifecycle::load_document(&mut s, doc);
            });
            h.flush();
            assert!(!h.html().contains("value=\"unfinished\""), "same-value adoption clears invalid drafts");

            h.input("0.8");
            h.event("change", h.unit, "mm");
            h.preview().await;
            assert_eq!(h.width(), 4.5, "unit selection cancels pending cell preview");
        });
    }

    #[test]
    fn standalone_quantity_reconciles_external_props_without_ctl_context() {
        tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
            let mut h = QuantityHarness::new(true);
            h.input("invalid");
            assert!(h.html().contains("aria-invalid=\"true\""));
            h.dom.in_runtime(|| {
                let mut s = h.ctl.session.write();
                s.doc.document.style.width = knotwork_geom::Quantity::cell(0.2);
            });
            h.flush();
            assert!(h.html().contains("value=\"0.2\""));
            assert!(h.html().contains("aria-invalid=\"false\""));
        });
    }
}
