//! SSR checks of the touch, Capsule and underlay surfaces and the Polar and lattice
//! Sources in the editor: the site overlay, the Source panel, Layers with the
//! underlay, the Strand inspector, Edit and the context menu.

use dioxus::prelude::*;
use knotwork_core::{Design, GridSource, Half, LatticeSource, PolarSource};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::geometry::{P2, RectMm};
use knotwork_studio::core::state::{ContextMenu, Session};
use knotwork_studio::core::underlay::{self, Underlay};
use knotwork_studio::ui::ctl::Ctl;

fn render(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn polar() -> Document {
    Document::new(Design::polar(PolarSource::annulus(6, Half::int(2))), Style::default())
}

#[component]
fn PolarRoot() -> Element {
    use_context_provider(|| Ctl::new(Session::new(polar())));
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost {
            knotwork_studio::ui::canvas::Canvas {}
            knotwork_studio::ui::sources::SourcePanel {}
            knotwork_studio::ui::layers::EditFieldset {}
            knotwork_studio::ui::layers::LayersPanel {}
            knotwork_studio::ui::layers::StrandInspector {}
        }
    }
}

#[test]
fn polar_design_draws_its_pivots_and_panel() {
    let html = render(PolarRoot);
    let pivots = polar().design.source.user_pivots().len();
    assert_eq!(html.matches("class=\"pivot-dot\"").count(), pivots, "one dot per Polar Pivot");
    assert!(html.contains("class=\"overlay sites\""));
    assert!(html.contains("Annulus, 6 sectors × 2 rings"), "Source label");
    assert!(html.contains("Annulus, 6 sectors × 2 rings; 2 Strands"), "canvas summary: {html:.0}");
    assert!(html.contains("2-fold rotation") && html.contains("6-fold rotation"), "PolarRot(k) choices");
    assert!(html.contains("Mirror across a radius"));
    assert!(html.contains("Compact codes exist for Grid Designs only"), "Share n/a");
    assert!(html.contains("Construction playback needs a Grid Design."), "playback n/a");
    assert!(html.contains(">Layers<") && html.contains("data-layer-row=\"underlay\""));
    assert!(html.contains("id=\"underlay-import\""), "Import underlay…");
    assert!(html.contains("id=\"edit-copy\"") && html.contains("id=\"edit-paste\""));
    assert!(html.contains("Select a Strand to change its colour."), "inspector hint");
    assert!(!html.contains("{ $"), "no unfilled placeholders");
}

#[component]
fn LatticeRoot() -> Element {
    let doc = Document::new(Design::lattice(LatticeSource::triangle(4)), Style::default());
    use_context_provider(|| Ctl::new(Session::new(doc)));
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        knotwork_studio::ui::canvas::Canvas {}
        knotwork_studio::ui::sources::SourcePanel {}
    }
}

#[test]
fn triangular_lattice_explains_its_breaks() {
    let html = render(LatticeRoot);
    assert!(html.contains("Triangular lattice, 4 points a side"));
    assert!(html.contains("A Horizontal Break runs along its edge"));
    assert!(html.contains("No symmetry tools on this lattice yet."));
    assert!(html.matches("class=\"pivot-dot\"").count() > 0);
}

fn with_underlay() -> Document {
    let mut d = Document::new(Design::grid(GridSource::new(3, 3)), Style::default());
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(40u32.to_be_bytes());
    png.extend(20u32.to_be_bytes());
    let u =
        Underlay::from_bytes("sketch.png", "image/png", &png, RectMm { x0: 0.0, y0: 0.0, x1: 30.0, y1: 30.0 }).unwrap();
    underlay::write(&mut d, Some(&u));
    d
}

#[component]
fn UnderlayRoot() -> Element {
    use_context_provider(|| {
        let mut s = Session::new(with_underlay());
        s.editor.selection.strands.insert(0);
        s.editor.context =
            Some(ContextMenu { px: P2::new(10.0, 20.0), mm: P2::new(5.0, 5.0), strand: Some(0), pivot: None });
        s.editor.underlay_edit = true;
        Ctl::new(s)
    });
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost {
            knotwork_studio::ui::canvas::Canvas {}
            knotwork_studio::ui::layers::LayersPanel {}
            knotwork_studio::ui::layers::StrandInspector {}
        }
    }
}

#[test]
fn underlay_inspector_and_context_menu_render() {
    let html = render(UnderlayRoot);
    assert!(html.contains("class=\"underlay\""), "the underlay group");
    assert!(html.contains("href=\"data:image/png;base64,iVBORw0KGgo"), "a data: URL (CSP img-src data:)");
    // Under the knot: the underlay group comes before the strands.
    let (u, s) = (html.find("class=\"underlay\"").unwrap(), html.find("class=\"strands\"").unwrap());
    assert!(u < s, "beneath the Strands");
    assert!(html.contains("class=\"underlay-handles\""), "handles while adjusting");
    assert!(html.contains("Kept in the .knot file."), "storage note");
    assert!(html.contains("id=\"underlay-opacity\"") && html.contains("value=\"50\""));
    assert!(html.contains("never leaves this device"));
    assert!(html.contains("type=\"color\"") && html.contains("Strand 1,"), "Strand inspector");
    assert!(
        html.contains("data-testid=\"context-menu\"") && html.contains("Strand colour…") && html.contains("Paste here")
    );
    assert!(!html.contains("{ $"), "no unfilled placeholders");
}
