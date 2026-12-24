//! Document & sharing UI: the shortcuts queue
//! [`DocAction`]s for the platform-aware layer, and the whole app renders the
//! Document menu, the capability-driven Save label, the document title and the
//! sharing tools (dioxus-ssr, native capabilities).

use dioxus::prelude::*;
use knotwork_studio::core::grid_tool::Mods;
use knotwork_studio::core::lifecycle::DocAction;
use knotwork_studio::core::state::{Action, KeyName, Session};

fn ctrl(shift: bool) -> Mods {
    Mods { shift, alt: false, ctrl: true }
}

#[test]
fn shortcuts_queue_document_requests() {
    let cases = [
        ('n', false, DocAction::New),
        ('o', false, DocAction::Open),
        ('s', false, DocAction::Save),
        ('s', true, DocAction::SaveAs),
        ('l', true, DocAction::Share),
    ];
    for (key, shift, want) in cases {
        let mut s = Session::default();
        let rev = s.doc.design_rev;
        s.key(KeyName::Char(key), ctrl(shift), None, 0.0);
        assert_eq!(s.ui.doc_request, Some(want), "Mod+{}{key}", if shift { "Shift+" } else { "" });
        assert_eq!(s.doc.design_rev, rev, "a request does not edit the Design");
        assert!(!s.history.can_undo(), "nor enter the undo log");
    }
    // Menus dispatch the same Action.
    let mut s = Session::default();
    s.act(Action::Doc(DocAction::Random), None, 0.0);
    assert_eq!(s.ui.doc_request, Some(DocAction::Random));
    // Without Mod, N still clears a Break, it is not New.
    let mut s = Session::default();
    s.key(KeyName::Char('n'), Mods::default(), None, 0.0);
    assert_eq!(s.ui.doc_request, None);
}

#[test]
fn app_starts_on_home_without_a_document_or_editor_commands() {
    let mut dom = VirtualDom::new(knotwork_studio::ui::App);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("data-testid=\"document-home\""));
    assert!(html.contains("New Document"));
    assert!(html.contains("Start from a Template"));
    assert!(html.contains("Open…"));
    assert!(!html.contains("data-testid=\"canvas-wrap\""));
    assert!(!html.contains("data-testid=\"doc-title\""));
    assert!(!html.contains(">Save<"));
    // Nothing modal on start without recovery slots.
    assert!(!html.contains("doc-modal"), "no prompt on a clean start");
}

#[test]
fn modal_footer_is_opt_in_and_preserves_legacy_children() {
    use knotwork_studio::ui::lifecycle::Modal;
    fn legacy() -> Element {
        rsx! { Modal { title: "Legacy", onclose: |_| {}, form { id: "legacy-body", "Body" } } }
    }
    fn with_footer() -> Element {
        rsx! {
            Modal { title: "Import", onclose: |_| {},
                footer: rsx! { button { "Cancel" } button { "Open" } },
                p { "Draft" }
            }
        }
    }
    let mut dom = VirtualDom::new(legacy);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(!html.contains("modal-body"), "full-height legacy forms remain direct flex children");
    assert!(html.contains("legacy-body"));

    let mut dom = VirtualDom::new(with_footer);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("overflow-y-auto"));
    assert!(html.find("modal-header").unwrap() < html.find("modal-body").unwrap());
    assert!(html.find("Draft").unwrap() < html.find("modal-footer").unwrap());
    assert!(html.find(">Cancel<").unwrap() < html.find(">Open<").unwrap());
}
