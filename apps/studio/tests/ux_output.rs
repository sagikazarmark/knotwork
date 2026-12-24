//! Output UX contracts exercised without a browser or desktop renderer.
use std::{cell::RefCell, rc::Rc};

use dioxus::core::{ElementId, Mutation, Mutations, NoOpMutations};
use dioxus::prelude::*;
use knotwork_studio::core::{fab_export::FabState, quantity::NumLocale, state::Session};
use knotwork_studio::ui::{
    ctl::Ctl,
    export::{OutputCtl, OutputFrame, use_output},
    fab_export::{FabExport, FabFields, ForceApproval, OptMm, parse_optional_mm},
    print::{MmField, PrintBody, PrintFields, parse_mm_draft},
};

// The no-default-features build has no serialized HTML event converter.
// Pass real typed event data through the same production listeners instead.
struct Converter;
macro_rules! converter {
    (enum Event { $(#[convert = $convert:ident] #[events = [$($(#[$attr:meta])* $name:ident => $raw:ident,)*]] $(#[raw = [$($extra:ident),* $(,)?]])? $group:ident($data:ident),)* }) => {
        impl dioxus::html::HtmlEventConverter for Converter {
            $(fn $convert(&self, e: &dioxus::html::PlatformEventData) -> dioxus::html::$data {
                e.downcast::<RefCell<Option<dioxus::html::$data>>>().unwrap().borrow_mut().take().unwrap()
            })*
        }
    };
}
dioxus::html::with_html_event_groups!(converter);

struct TypedForm(String);
impl dioxus::html::HasFileData for TypedForm {
    fn files(&self) -> Vec<dioxus::html::FileData> {
        vec![]
    }
}
impl dioxus::html::HasFormData for TypedForm {
    fn value(&self) -> String {
        self.0.clone()
    }
    fn valid(&self) -> bool {
        true
    }
    fn values(&self) -> Vec<(String, dioxus::html::FormValue)> {
        vec![]
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

struct Click;
impl dioxus::html::InteractionLocation for Click {
    fn client_coordinates(&self) -> dioxus::html::geometry::ClientPoint {
        Default::default()
    }
    fn screen_coordinates(&self) -> dioxus::html::geometry::ScreenPoint {
        Default::default()
    }
    fn page_coordinates(&self) -> dioxus::html::geometry::PagePoint {
        Default::default()
    }
}
impl dioxus::html::InteractionElementOffset for Click {
    fn element_coordinates(&self) -> dioxus::html::geometry::ElementPoint {
        Default::default()
    }
}
impl dioxus::html::ModifiersInteraction for Click {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}
impl dioxus::html::PointerInteraction for Click {
    fn trigger_button(&self) -> Option<dioxus::html::input_data::MouseButton> {
        None
    }
    fn held_buttons(&self) -> dioxus::html::input_data::MouseButtonSet {
        Default::default()
    }
}
impl dioxus::html::HasMouseData for Click {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn click(dom: &mut VirtualDom, id: ElementId) {
    dioxus::html::set_event_converter(Box::new(Converter));
    let data = dioxus::html::MouseData::new(Click);
    #[allow(deprecated)]
    dom.handle_event(
        "click",
        Rc::new(dioxus::html::PlatformEventData::new(Box::new(RefCell::new(Some(data))))),
        id,
        true,
    );
    flush(dom);
}

fn input(dom: &mut VirtualDom, id: ElementId, text: &str) {
    dioxus::html::set_event_converter(Box::new(Converter));
    let data = dioxus::html::FormData::new(TypedForm(text.into()));
    #[allow(deprecated)]
    dom.handle_event(
        "input",
        Rc::new(dioxus::html::PlatformEventData::new(Box::new(RefCell::new(Some(data))))),
        id,
        true,
    );
    flush(dom);
}

fn flush(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.process_events();
        dom.render_immediate(&mut NoOpMutations);
    }
}

/// Resolve listener-bearing elements by their actual mounted ID, including
/// literal attributes stored in templates rather than SetAttribute mutations.
fn target(dom: &VirtualDom, name: &str) -> ElementId {
    use dioxus::core::{AttributeValue, DynamicNode, TemplateAttribute, TemplateNode, VNode};
    fn visit(dom: &VirtualDom, vnode: &VNode, name: &str) -> Option<ElementId> {
        for (index, path) in vnode.template.attr_paths.iter().enumerate() {
            let mut node = &vnode.template.roots[usize::from(path[0])];
            for child in &path[1..] {
                let TemplateNode::Element { children, .. } = node else { unreachable!() };
                node = &children[usize::from(*child)];
            }
            let TemplateNode::Element { attrs, .. } = node else { continue };
            let named = attrs.iter().any(|attr| match attr {
                TemplateAttribute::Static { name: "id", value, .. } => *value == name,
                TemplateAttribute::Dynamic { id } => vnode.dynamic_attrs[*id].iter().any(|attr| {
                    attr.name == "id" && matches!(&attr.value, AttributeValue::Text(value) if value == name)
                }),
                _ => false,
            });
            if named {
                return vnode.mounted_dynamic_attribute(index, dom);
            }
        }
        for (index, node) in vnode.dynamic_nodes.iter().enumerate() {
            let found = match node {
                DynamicNode::Component(component) => {
                    component.mounted_scope(index, vnode, dom).and_then(|scope| visit(dom, scope.root_node(), name))
                }
                DynamicNode::Fragment(nodes) => nodes.iter().find_map(|node| visit(dom, node, name)),
                _ => None,
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }
    visit(dom, dom.base_scope().root_node(), name).unwrap_or_else(|| panic!("missing mounted element #{name}"))
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap()
}

#[derive(Clone, Copy)]
struct FieldState {
    value: Signal<f64>,
    shown: Signal<bool>,
    fields: PrintFields,
}
#[derive(Clone)]
struct Seed(Rc<RefCell<Option<FieldState>>>);
fn field_root(seed: Seed) -> Element {
    let mut value = use_signal(|| 100.0);
    let shown = use_signal(|| true);
    let fields = use_context_provider(|| PrintFields(Signal::new(Default::default())));
    *seed.0.borrow_mut() = Some(FieldState { value, shown, fields });
    rsx! {
        if shown() {
            MmField { id: "paper-w", label_id: "print-custom-w", value: value(), min: 50.0, on_change: move |v| value.set(v) }
        }
    }
}

#[test]
fn invalid_drafts_survive_renders_and_unregister_with_conditional_fields() {
    let state = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(field_root, Seed(state.clone()));
    let mut mutations = Mutations::default();
    dom.rebuild(&mut mutations);
    let id = mutations
        .edits
        .iter()
        .find_map(|m| match m {
            Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
            _ => None,
        })
        .unwrap();
    flush(&mut dom);
    let mut state = state.borrow().unwrap();
    input(&mut dom, id, "unfinished");
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("value=\"unfinished\""));
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("aria-describedby=\"paper-w-error\""));
    assert!(html.contains("id=\"paper-w-error\"") && html.contains("at least 50 mm"));
    dom.in_runtime(|| {
        assert_eq!(*state.value.peek(), 100.0);
        assert!(state.fields.0.peek().contains("paper-w"));
    });
    input(&mut dom, id, "49");
    assert!(dioxus_ssr::render(&dom).contains("value=\"49\""));
    input(&mut dom, id, "2.50 in");
    dom.in_runtime(|| {
        assert_eq!(*state.value.peek(), 63.5);
        assert!(state.fields.0.peek().is_empty());
    });
    assert!(dioxus_ssr::render(&dom).contains("value=\"2.50 in\""));
    input(&mut dom, id, "bad");
    dom.in_runtime(|| state.value.set(80.0));
    flush(&mut dom);
    assert!(dioxus_ssr::render(&dom).contains("value=\"80\""));
    input(&mut dom, id, "bad again");
    dom.in_runtime(|| state.shown.set(false));
    flush(&mut dom);
    dom.in_runtime(|| assert!(state.fields.0.peek().is_empty(), "unmounted fields must not block output"));
    dom.in_runtime(|| state.shown.set(true));
    flush(&mut dom);
    assert!(dioxus_ssr::render(&dom).contains("aria-invalid=\"false\""));
}

#[test]
fn print_minima_accept_zero_and_convert_localized_units() {
    assert_eq!(parse_mm_draft("0", 0.0, NumLocale::Point), Ok(0.0));
    assert_eq!(parse_mm_draft("2,5 in", 50.0, NumLocale::CommaSpace), Ok(63.5));
    for (text, min) in [("-1", 0.0), ("49.9", 50.0), ("1.9", 2.0), ("NaN", 0.0), ("", 0.0)] {
        assert!(parse_mm_draft(text, min, NumLocale::Point).is_err(), "{text}");
    }
}

#[derive(Clone, Routable, PartialEq)]
enum TestRoute {
    #[route("/")]
    OutputPage {},
}
#[component]
fn OutputPage() -> Element {
    use_context_provider(|| Ctl::new(Session::default()));
    let printer = use_context::<Rc<knotwork_platform::memory::MemoryPrinter>>();
    use_context_provider(|| knotwork_platform::Platform { printer, ..knotwork_platform::Platform::memory() });
    rsx! {
        OutputFrame { title: "Print", onclose: |_| {},
            PrintBody { onclose: |_| {} }
        }
    }
}
#[derive(Clone)]
struct PrintSeed(Rc<knotwork_platform::memory::MemoryPrinter>);
fn output_root(seed: PrintSeed) -> Element {
    use_context_provider(|| seed.0.clone());
    rsx! { Router::<TestRoute> {} }
}

fn wait_for_print_ready(dom: &mut VirtualDom, runtime: &tokio::runtime::Runtime) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        flush(dom);
        let html = dioxus_ssr::render(dom);
        let footer = html.split("knot-output-footer").nth(1).unwrap();
        if !footer.contains("disabled") {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "Print preview did not become ready: {footer}");
        runtime.block_on(tokio::time::sleep(std::time::Duration::from_millis(10)));
    }
}

#[test]
fn print_buttons_follow_active_validity_and_footer_dom_order() {
    let runtime = runtime();
    let _runtime = runtime.enter();
    let printer = Rc::new(knotwork_platform::memory::MemoryPrinter::default());
    let mut dom = VirtualDom::new_with_props(output_root, PrintSeed(printer.clone()));
    let mut mutations = Mutations::default();
    dom.rebuild(&mut mutations);
    let id = mutations
        .edits
        .iter()
        .find_map(|m| match m {
            Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
            _ => None,
        })
        .unwrap();
    // Panel components mount after the frame; Print is the panel's last action.
    let print = mutations
        .edits
        .iter()
        .rev()
        .filter_map(|m| match m {
            Mutation::NewEventListener { name, id } if name == "click" => Some(*id),
            _ => None,
        })
        .next()
        .unwrap();
    wait_for_print_ready(&mut dom, &runtime);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("knot-output-header") && html.contains("data-testid=\"close\""));
    let footer = html.split("knot-output-footer").nth(1).unwrap();
    assert!(footer.find("Download PDF").unwrap() < footer.find("Close").unwrap());
    assert!(footer.find("Close").unwrap() < footer.find("id=\"print-do\"").unwrap());
    assert!(!footer.contains("disabled"));
    input(&mut dom, id, "unfinished");
    let html = dioxus_ssr::render(&dom);
    let footer = html.split("knot-output-footer").nth(1).unwrap();
    assert_eq!(footer.matches("disabled").count(), 2, "both output actions are gated");
    // Dispatch directly even though the button is disabled: the handler must also gate it.
    click(&mut dom, print);
    assert!(printer.printed().is_empty());
    input(&mut dom, id, "0");
    // Both initial and changed previews complete through the production debounce.
    wait_for_print_ready(&mut dom, &runtime);
    assert!(!dioxus_ssr::render(&dom).split("knot-output-footer").nth(1).unwrap().contains("disabled"));
    click(&mut dom, print);
    assert_eq!(printer.printed().len(), 1, "the same handler submits a valid draft");
}

#[test]
fn force_approval_tracks_validation_inputs_but_not_the_filename() {
    let mut state = FabState::default();
    let approval = ForceApproval::new(state.clone(), (1, 1));
    state.filename = Some("renamed.svg".into());
    assert!(approval.matches(&state, (1, 1)));
    assert!(!approval.matches(&state, (2, 1)));
    assert!(!approval.matches(&state, (1, 2)));
    state.stencil.frame_margin_mm += 1.0;
    assert!(!approval.matches(&state, (1, 1)));
}

struct RefusingPrefs;
impl knotwork_platform::Prefs for RefusingPrefs {
    fn get(&self, _: &str) -> Option<String> {
        None
    }
    fn set(&self, _: &str, _: &str) -> knotwork_platform::Result<()> {
        Err(knotwork_platform::Error::Quota)
    }
    fn remove(&self, _: &str) -> knotwork_platform::Result<()> {
        Err(knotwork_platform::Error::Quota)
    }
}
#[derive(Clone)]
struct OutputSeed(Rc<RefCell<Option<OutputCtl>>>);
fn prefs_root(seed: OutputSeed) -> Element {
    *seed.0.borrow_mut() = Some(use_output());
    rsx! {}
}

#[test]
fn fabrication_persistence_reports_failure_to_callers() {
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(prefs_root, OutputSeed(out.clone()));
    dom.rebuild_in_place();
    let out = out.borrow().unwrap();
    let mut platform = knotwork_platform::Platform::memory();
    dom.in_runtime(|| assert!(out.save_fab(&platform).is_ok()));
    platform.prefs = Rc::new(RefusingPrefs);
    dom.in_runtime(|| assert!(out.save_fab(&platform).is_err()));
}

#[test]
fn output_settings_roundtrip_and_adoption_replace_previous_document() {
    use knotwork_fab::*;
    use knotwork_studio::core::fab_export::PurposeChoice;
    use knotwork_studio::core::print::{ConstructionInk, SheetKind};
    use serde_json::json;
    let out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(prefs_root, OutputSeed(out.clone()));
    dom.rebuild_in_place();
    let mut out = out.borrow().unwrap();
    dom.in_runtime(|| {
        let platform = knotwork_platform::Platform::memory();
        let mut session = Session::default();
        out.sync_document(&platform, &mut session);
        assert!(!session.is_dirty(), "restoring defaults must not modify a Document");
        out.fab.write().set_purpose(PurposeChoice::Laser);
        {
            let mut f = out.fab.write();
            f.set_profile("lightburn");
            f.stencil.frame_margin_mm = 21.125;
            f.stencil.pencil_offset_mm = Some(0.42);
            f.stencil.tool = TracingTool::Fineliner04;
            f.stencil.bridge_k = Some(0.3);
            f.stencil.max_bridge_length_mm = Some(9.0);
            f.stencil.repeat_mm = Some(55.5);
            f.stencil.simplify_mm = Some(0.08);
            f.stencil.cut_order = Some(CutOrder::SmallFirst);
            f.stencil.registration = RegistrationKind::CrosshairSlots { arm_mm: 7.25, slot_mm: Some(1.1) };
            f.stencil.registration_pair = true;
            f.stencil.asymmetry_notch = false;
            f.stencil.flip_set = true;
            f.stencil.two_layer = Some(TwoLayerSpec { overlap_mm: 0.9, shared_marks: false });
            f.stencil.mat_tiling = Some(MatTiling { mat: shipped_bed("cricut_12x24").cloned(), tabs: false });
            f.stencil.edits = vec![
                StencilEdit::AddBridge { from: [1.0, 2.0], to: [3.0, 4.0], width_mm: 1.3 },
                StencilEdit::MergeIsland { at: [5.0, 6.0] },
            ];
            f.edits_for = Some(knotwork_studio::core::fab_export::stencil_edit_identity((1, 1)));
            f.laser.bed = shipped_bed("glowforge_perf").cloned();
            f.laser.kerf = Some(KerfMode::Baked);
            f.laser.kerf_mm = Some(0.17);
            f.laser.score_under_gaps = false;
            f.laser.score = ScoreLines::Edges;
            f.laser.engrave_regions = true;
            f.laser.engrave_parity = RegionParity::B;
            f.laser.engrave_ribbons = true;
            f.laser.stencil = true;
            f.laser.shading =
                Some(Shading { pattern: HatchPattern::CrossHatch, spacing_mm: 0.8, angle_deg: 23.0, inset_mm: 0.2 });
            f.laser.layers = LayerSelection { cut: false, score: true, engrave: true, registration: false };
            f.laser.cut_order = Some(CutOrder::AsIs);
            f.plotter.mat = shipped_bed("cameo_12x12").cloned();
            f.plotter.mode = PlotterMode::Draw;
            f.plotter.order = PathOrder::InnerFirst;
            f.plotter.under_gap = PenGap::Mm(0.6);
            f.plotter.pen_width_mm = 0.5;
        }
        {
            let mut p = out.print.write();
            p.sheet = SheetKind::Transfer;
            p.paper = "custom".into();
            p.custom_mm = (321.25, 456.5);
            p.orientation = Orientation::Landscape;
            p.margin_mm = 6.25;
            p.tiling = true;
            p.overlap_mm = 12.5;
            p.crop_marks = false;
            p.registration = false;
            p.scale_bar = false;
            p.mirror = true;
            p.view = knotwork_studio::core::derive::ViewChoice::XRay;
            p.view.opts.xray_translucent_pct = Some(47);
            p.view.opts.skeleton_width_um = 650;
            p.ink = ConstructionInk::NonPhotoBlue;
            p.lines = TransferLines::Both;
            p.line = LineWeight::W025;
            p.ticks = false;
            p.caption = false;
            p.dot_pitch_mm = Some(8.5);
        }
        out.export.write().opts.background =
            knotwork_studio::core::export::BackgroundChoice::Colour(knotwork_geom::Rgba(1, 2, 3, 123));
        out.export.write().opts.dpi = 600.0;
        let expected_fab = out.fab.peek().clone();
        let expected_print = out.print.peek().clone();
        let expected_screen = out.export.peek().clone();
        let revs = (session.doc.design_rev, session.doc.style_rev);
        out.sync_document(&platform, &mut session);
        assert!(session.is_dirty());
        assert_eq!(revs, (session.doc.design_rev, session.doc.style_rev));
        let mut dto = session.doc.document.fabrication.clone().unwrap();
        dto.ext.insert("future".into(), json!({"keep": true}));
        dto.specs.insert("solid".into(), json!({"thickness": 7}));
        dto.paper.as_mut().unwrap()["future_paper"] = json!(123);
        knotwork_studio::core::fab_export::merge_output_spec(&mut dto, "laser", json!({"future_laser": 456}));
        session.doc.document.fabrication = Some(dto);
        let bytes = knotwork_format::write(&session.doc.document, knotwork_format::Layout::Canonical).unwrap();
        let document = knotwork_format::parse(&bytes).unwrap().document;
        out.adopt_document(&platform, &document, 2, (9, 10));
        let restored = out.fab.peek();
        assert_eq!(restored.stencil, expected_fab.stencil);
        assert_eq!(restored.laser, expected_fab.laser);
        assert_eq!(restored.plotter, expected_fab.plotter);
        assert_eq!(restored.edits_for, Some(knotwork_studio::core::fab_export::stencil_edit_identity((9, 10))));
        drop(restored);
        assert_eq!(*out.print.peek(), expected_print);
        assert_eq!(*out.export.peek(), expected_screen);
        let dto = out.document_settings(document.fabrication.clone(), (9, 10));
        assert_eq!(dto.ext["future"], json!({"keep": true}));
        assert_eq!(dto.specs.get("solid").unwrap()["thickness"], 7);
        assert_eq!(dto.paper.unwrap()["future_paper"], 123);
        assert_eq!(dto.specs.get("laser").unwrap()["future_laser"], 456);
        out.export.write().filename = Some("old-name.svg".into());
        let clean = Session::default().doc.document;
        out.adopt_document(&platform, &clean, 3, (11, 12));
        assert_eq!(*out.print.peek(), Default::default());
        assert_eq!(*out.export.peek(), Default::default());
        assert_eq!(out.fab.peek().stencil, StencilSpec::default());
        assert_eq!(out.fab.peek().purpose, PurposeChoice::Screen);
    });
}

#[test]
fn screen_preview_key_ignores_filename_dpi_and_embed_but_tracks_geometry() {
    use knotwork_studio::ui::export::{ExportUi, SizeMode, screen_preview_options};
    let mut ui = ExportUi::default();
    let key = screen_preview_options(&ui, NumLocale::Point).unwrap();
    ui.filename = Some("another.png".into());
    ui.opts.dpi = 1200.0;
    ui.opts.embed = false;
    assert_eq!(key, screen_preview_options(&ui, NumLocale::Point).unwrap());
    ui.size_mode = SizeMode::Cell;
    ui.set_size_text("20 mm".into(), NumLocale::Point);
    assert_ne!(key, screen_preview_options(&ui, NumLocale::Point).unwrap());
    ui.set_size_text("unfinished".into(), NumLocale::Point);
    assert!(screen_preview_options(&ui, NumLocale::Point).is_err());
}

#[derive(Clone, Copy)]
struct OptionalState {
    value: Signal<Option<f64>>,
    shown: Signal<bool>,
    fields: FabFields,
}
#[derive(Clone)]
struct OptionalSeed(Rc<RefCell<Option<OptionalState>>>);
fn optional_root(seed: OptionalSeed) -> Element {
    let mut value = use_signal(|| Some(0.3));
    let shown = use_signal(|| true);
    let fields = use_context_provider(|| FabFields(Signal::new(Default::default())));
    *seed.0.borrow_mut() = Some(OptionalState { value, shown, fields });
    rsx! { if shown() { OptMm { id: "offset", label_id: "export-pencil-offset", value: value(), placeholder: "0.3", min: 0.0, decimals: 2, on_change: move |v| value.set(v) } } }
}

#[test]
fn optional_invalid_drafts_are_retained_and_unregister() {
    let state = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(optional_root, OptionalSeed(state.clone()));
    let mut m = Mutations::default();
    dom.rebuild(&mut m);
    let id = m
        .edits
        .iter()
        .find_map(|m| match m {
            Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
            _ => None,
        })
        .unwrap();
    let mut state = state.borrow().unwrap();
    input(&mut dom, id, "bad draft");
    assert!(dioxus_ssr::render(&dom).contains("value=\"bad draft\""));
    dom.in_runtime(|| {
        assert_eq!(*state.value.peek(), Some(0.3));
        assert!(state.fields.0.peek().contains("offset"));
    });
    input(&mut dom, id, "0.025 in");
    dom.in_runtime(|| {
        assert_eq!(*state.value.peek(), Some(0.635));
        assert!(state.fields.0.peek().is_empty());
    });
    input(&mut dom, id, "");
    dom.in_runtime(|| assert_eq!(*state.value.peek(), None));
    input(&mut dom, id, "bad again");
    dom.in_runtime(|| state.shown.set(false));
    flush(&mut dom);
    dom.in_runtime(|| assert!(state.fields.0.peek().is_empty()));
    for text in ["NaN", "inf", "-0.1", "mm"] {
        assert!(parse_optional_mm(text, 0.0, NumLocale::Point).is_err());
    }
}

#[derive(Clone)]
struct FabSeed(Rc<knotwork_platform::memory::MemoryStore>);
fn fab_root(seed: FabSeed) -> Element {
    let ctl = use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_platform::Platform {
        store: seed.0.clone(),
        ..knotwork_platform::Platform::memory()
    });
    let mut out = use_output();
    let initial = use_hook(move || {
        use knotwork_studio::core::fab_export::{FabRun, PurposeChoice};
        out.fab.write().set_purpose(PurposeChoice::CutStencil);
        let doc = ctl.session.peek().doc.document.clone();
        let knot = doc.design.weave().unwrap();
        knotwork_studio::ui::canvas::Shared(Rc::new(
            FabRun::new(&knot, &doc, &out.fab.peek(), (1, 1), None).finish().unwrap(),
        ))
    });
    rsx! { FabExport { initial } }
}

#[test]
fn fabrication_invalid_draft_blocks_button_and_direct_submit() {
    let runtime = runtime();
    let _runtime = runtime.enter();
    let store = Rc::new(knotwork_platform::memory::MemoryStore::downloading());
    let mut dom = VirtualDom::new_with_props(fab_root, FabSeed(store.clone()));
    dom.rebuild_in_place();
    let field = target(&dom, "st-margin");
    let submit = target(&dom, "fab-export");
    flush(&mut dom);
    let html = dioxus_ssr::render(&dom);
    assert!(!html.split("id=\"fab-export\"").nth(1).unwrap().split('>').next().unwrap().contains("disabled"));
    input(&mut dom, field, "unfinished");
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("value=\"unfinished\""));
    assert!(!html.contains("✓ No issues"));
    assert!(html.split("id=\"fab-export\"").nth(1).unwrap().split('>').next().unwrap().contains("disabled"));
    click(&mut dom, submit);
    assert!(store.downloads().is_empty(), "direct dispatch must not export the last valid value");
}

#[test]
fn glyph_change_before_rerender_blocks_direct_fabrication_submit() {
    let runtime = runtime();
    let _runtime = runtime.enter();
    use knotwork_studio::core::packs;
    struct Restore(packs::PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    packs::install_glyphs(&packs::PackSet::bundled());
    let store = Rc::new(knotwork_platform::memory::MemoryStore::downloading());
    let mut dom = VirtualDom::new_with_props(fab_root, FabSeed(store.clone()));
    dom.rebuild_in_place();
    let submit = target(&dom, "fab-export");
    flush(&mut dom);
    let html = dioxus_ssr::render(&dom);
    assert!(!html.split("id=\"fab-export\"").nth(1).unwrap().split('>').next().unwrap().contains("disabled"));
    let mut glyph = knotwork_geom::GlyphLibrary::builtin().get("knot.heads.hound").unwrap().clone();
    glyph.id = "acme.heads.output".into();
    let mut pack = (*packs::default_pack()).clone();
    pack.manifest.id = "acme.output".into();
    pack.glyphs = vec![knotwork_format::pack::PackGlyph {
        file: "heads/output.json".into(),
        dto: knotwork_format::glyph::glyph_to_dto(&glyph),
        glyph,
    }];
    packs::install_glyphs(&packs::PackSet::bundled().with_user(packs::UserPack {
        pack: Rc::new(pack),
        zip: Rc::new(Vec::new()),
        enabled: true,
        integrity: knotwork_format::pack::Integrity::Unsealed { hash: String::new() },
    }));
    // No render/effect has observed the changed library yet. The listener must
    // reject its retained validation result using the core revision directly.
    click(&mut dom, submit);
    assert!(store.downloads().is_empty());
}
