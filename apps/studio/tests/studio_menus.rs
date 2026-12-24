//! Production component contracts for the Studio menu/header/View integration.

use dioxus::prelude::*;
use knotwork_studio::core::derive::ViewKind;
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::ctl::Ctl;
use knotwork_studio::ui::lifecycle::{DocHost, DocTitle, FileMenu, HeaderDocActions};
use knotwork_studio::ui::views::ViewSwitcher;

#[derive(Clone)]
struct Seed(ViewKind);

#[derive(Clone, Routable, PartialEq)]
enum TestRoute {
    #[route("/")]
    Surface {},
}

fn root(seed: Seed) -> Element {
    use_context_provider(|| {
        let mut session = Session::default();
        session.editor.view.kind = seed.0;
        Ctl::new(session)
    });
    use_context_provider(knotwork_platform::Platform::memory);
    rsx! { Router::<TestRoute> {} }
}

#[component]
fn Surface() -> Element {
    rsx! {
        DocHost {
            section { id: "header-actions", HeaderDocActions {} }
            DocTitle {}
            FileMenu {}
            ViewSwitcher {}
        }
    }
}

fn render(view: ViewKind) -> String {
    let mut dom = VirtualDom::new_with_props(root, Seed(view));
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn document_menu_is_native_and_header_has_only_save_and_share() {
    let html = render(ViewKind::Finished);
    let header = html.split("id=\"header-actions\"").nth(1).unwrap().split("</section>").next().unwrap();
    assert_eq!(header.matches("<button").count(), 2, "{header}");
    assert!(header.contains("Save") && header.contains("Share"));
    assert!(!header.contains("Random") && !header.contains("Import"));
    let menu = html
        .split('>')
        .find(|tag| tag.contains("<details ") && tag.contains("data-testid=\"file-menu\""))
        .expect("Document menu uses native details");
    assert!(menu.contains("studio-dropdown") && menu.contains("data-studio-menu=\"true\""));
    assert!(html.contains("aria-controls=\"document-menu\""));
    let trigger = html.split("aria-controls=\"document-menu\"").nth(1).unwrap().split("</summary>").next().unwrap();
    assert!(trigger.contains(">Document"), "the native summary names the Document menu");
    assert!(html.contains("data-testid=\"doc-title\""));
    assert!(html.contains("Random") && html.contains("Import") && html.contains("Recent"));
}

#[test]
fn compact_view_retains_all_views_and_conditional_option_forms() {
    for kind in ViewKind::ALL {
        let html = render(kind);
        let view = html.split("class=\"studio-view ").nth(1).unwrap();
        assert!(view.contains("id=\"view-select\""));
        assert_eq!(view.matches("<option").count(), 4);
        assert!(view.contains(&format!("value=\"{}\" selected", kind.key())), "{view}");
        assert!(
            html.contains("<details class=\"studio-view studio-dropdown\"") && view.contains("data-testid=\"popover\"")
        );
        assert!(view.contains("Show on canvas") && view.contains("Rulers"));
        assert!(view.contains("id=\"view-options\""));
        assert!(!view.contains("role=\"menu\"") && !view.contains("role=\"dialog\""));
        let expected = match kind {
            ViewKind::Finished => vec!["Painted"],
            ViewKind::Skeleton => vec!["Break at under-gaps", "Line width"],
            ViewKind::XRay => vec!["id=\"xray-dashed\"", "id=\"xray-translucent\""],
            ViewKind::Construction => vec!["Dots", "Break marks", "Ribbons", "Cell lines"],
        };
        for label in expected {
            assert!(view.contains(label), "{kind:?}: missing {label}: {view}");
        }
    }
}
