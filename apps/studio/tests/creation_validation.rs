//! Numeric acceptance boundaries and production inspector draft transactions.

use knotwork_core::Half;
use knotwork_studio::core::new_source::{MAX_SIDE, SizeRule};

#[test]
fn numeric_rules_reject_nonfinite_fractional_and_out_of_bounds_values() {
    let grid = SizeRule::whole(1, MAX_SIDE);
    for (value, id) in [
        ("", "creation-required"),
        ("   ", "creation-required"),
        ("no", "creation-number"),
        ("NaN", "creation-number"),
        ("inf", "creation-number"),
        ("1e999", "creation-number"),
        ("1.5", "creation-whole"),
        ("1,25", "creation-whole"),
        ("0", "creation-range"),
        ("-1", "creation-range"),
        ("121", "creation-range"),
    ] {
        let error = grid.parse(value, "new-cols-cells").unwrap_err();
        assert_eq!(error.id, id, "{value}");
        assert!(error.args.iter().any(|(name, _)| *name == "field"));
    }
    for (value, expected) in [("1", 1), ("120", 120), (" 12 ", 12), ("12.0", 12)] {
        assert_eq!(grid.parse(value, "new-cols-cells"), Ok(Half::int(expected)));
    }
    for (value, expected) in [("0.5", Half(1)), ("2,5", Half(5)), ("120", Half(240))] {
        assert_eq!(SizeRule::ANNULUS.parse(value, "new-rings"), Ok(expected));
    }
    for value in ["0", "0.25", "120.5", "NaN"] {
        assert!(SizeRule::ANNULUS.parse(value, "new-rings").is_err());
    }
    assert!(SizeRule::whole(3, MAX_SIDE).parse("2", "new-sectors").is_err());
    assert!(SizeRule::whole(3, MAX_SIDE).parse("3", "new-sectors").is_ok());
}

#[test]
fn creation_resources_parse_and_hungarian_covers_every_english_message() {
    use fluent_syntax::{ast::Entry, parser};
    use std::collections::BTreeSet;
    let ids = |source: &str| {
        let resource = parser::parse(source).expect("valid Fluent resource");
        resource
            .body
            .into_iter()
            .filter_map(|entry| match entry {
                Entry::Message(message) => Some(message.id.name.to_string()),
                _ => None,
            })
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(ids(include_str!("../locales/en/ux-creation.ftl")), ids(include_str!("../locales/hu/ux-creation.ftl")),);
}

#[test]
fn grid_resize_bounds_match_the_inspector_and_preserve_undo() {
    use knotwork_studio::core::state::{Action, Session};
    let rule = SizeRule::whole(1, 200);
    let mut session = Session::default();
    let before = session.doc.document.clone();
    for value in ["", "bad", "3.5", "0", "201"] {
        assert!(rule.parse(value, "ui-cols").is_err());
    }
    assert_eq!(rule.parse("200", "ui-cols").unwrap(), Half::int(200));
    let cols = rule.parse("4", "ui-cols").unwrap().ceil();
    let rows = rule.parse("7", "ui-rows").unwrap().ceil();
    session.act(Action::Resize(cols, rows), None, 0.0);
    assert_eq!((session.grid().unwrap().cols, session.grid().unwrap().cell_rows()), (4, 7));
    session.act(Action::Undo, None, 1.0);
    assert_eq!(session.doc.document, before);
}

#[test]
fn grid_inspector_explains_numeric_limits_and_disabled_quarter_turn() {
    use dioxus::prelude::*;
    fn root() -> Element {
        use_context_provider(knotwork_platform::Platform::memory);
        use_context_provider(|| knotwork_studio::ui::ctl::Ctl::new(knotwork_studio::core::state::Session::default()));
        rsx! { knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::design_panel::DesignContents {} } }
    }
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for field in ["cols", "rows"] {
        let tag = html.split(&format!("id=\"{field}\"")).nth(1).unwrap().split('>').next().unwrap();
        assert!(tag.contains("aria-invalid=\"false\""));
        assert!(tag.contains(&format!("aria-describedby=\"resize-hint resize-{field}-error\"")));
        assert!(html.contains(&format!("id=\"resize-{field}-error\"")));
    }
    let quarter = html.split("aria-describedby=\"symmetry-edit-note symmetry-square-note\"").next().unwrap();
    assert!(quarter.rsplit('<').next().unwrap().contains("disabled"));
    assert!(html.contains("id=\"symmetry-square-note\""));
}

// Desktop supplies the timer runtime needed when driving DocHost events.
#[cfg(feature = "desktop")]
mod resize_events {
    use dioxus::core::{AttributeValue, ElementId, Mutation, Mutations};
    use dioxus::prelude::*;
    use knotwork_studio::core::state::Session;
    use knotwork_studio::ui::ctl::Ctl;
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone)]
    struct Seed(Rc<RefCell<Option<Ctl>>>);

    fn resize_root(seed: Seed) -> Element {
        use_context_provider(knotwork_platform::Platform::memory);
        let ctl = use_context_provider(|| Ctl::new(Session::default()));
        use_hook(move || {
            *seed.0.borrow_mut() = Some(ctl);
        });
        rsx! { knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::design_panel::DesignContents {} } }
    }

    fn event(dom: &mut VirtualDom, target: ElementId, name: &str, event: impl std::any::Any) {
        #[allow(deprecated)]
        dom.handle_event(name, Rc::new(dioxus::html::PlatformEventData::new(Box::new(event))), target, true);
        for _ in 0..5 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    fn edit(dom: &mut VirtualDom, target: ElementId, value: &str) {
        for name in ["input", "change"] {
            event(dom, target, name, dioxus::html::SerializedFormData::new(value.into(), vec![]));
        }
    }

    fn mount() -> (VirtualDom, Ctl, [ElementId; 2], ElementId) {
        dioxus::html::set_event_converter(Box::new(dioxus::html::SerializedHtmlEventConverter));
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(resize_root, Seed(out.clone()));
        let mut mutations = Mutations::default();
        dom.rebuild(&mut mutations);
        let mut inputs = mutations.edits.iter().filter_map(|m| match m {
            Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
            _ => None,
        });
        // The registry Button forwards its id to the native click target.
        let resize = mutations
            .edits
            .iter()
            .find_map(|m| match m {
                Mutation::SetAttribute { name: "id", value: AttributeValue::Text(value), id, .. }
                    if value == "resize-grid" =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .expect("Resize button");
        (dom, out.borrow().unwrap(), [inputs.next().unwrap(), inputs.next().unwrap()], resize)
    }

    #[test]
    fn grid_resize_retains_invalid_drafts_and_applies_only_a_valid_pair() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, [cols, rows], resize) = mount();
        let original = dom.in_runtime(|| ctl.session.peek().doc.document.clone());
        for value in ["bad", "", "3.5", "0", "201"] {
            edit(&mut dom, cols, value);
            let html = dioxus_ssr::render(&dom);
            let button =
                html.split('<').find(|tag| tag.starts_with("button ") && tag.contains("id=\"resize-grid\"")).unwrap();
            assert!(button.contains("disabled"), "{button}");
            let cols = html.split("id=\"cols\"").nth(1).unwrap().split('>').next().unwrap();
            assert!(cols.contains(&format!("value=\"{value}\"")), "{cols}");
            assert!(cols.contains("aria-invalid=\"true\""));
            assert!(cols.contains("aria-describedby=\"resize-hint resize-cols-error\""));
            assert_eq!(dom.in_runtime(|| ctl.session.peek().doc.document.clone()), original);
            assert!(!dom.in_runtime(|| ctl.session.peek().history.can_undo()));
        }
        edit(&mut dom, rows, "7");
        event(&mut dom, resize, "click", dioxus::html::SerializedMouseData::default());
        assert_eq!(
            dom.in_runtime(|| ctl.session.peek().doc.document.clone()),
            original,
            "invalid Columns block both dimensions"
        );
        edit(&mut dom, cols, "4");
        assert_eq!(dom.in_runtime(|| ctl.session.peek().doc.document.clone()), original);
        event(&mut dom, resize, "click", dioxus::html::SerializedMouseData::default());
        assert_eq!(
            dom.in_runtime(|| {
                let s = ctl.session.peek();
                let g = s.doc.grid().unwrap();
                (g.cols, g.cell_rows())
            }),
            (4, 7)
        );
        assert!(dom.in_runtime(|| ctl.session.peek().history.can_undo()));
        dom.in_runtime(|| ctl.act(knotwork_studio::core::state::Action::Undo));
        assert_eq!(dom.in_runtime(|| ctl.session.peek().doc.document.clone()), original);
    }

    #[test]
    fn paired_changes_commit_once_and_external_revision_does_not_apply_a_draft() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, [cols, rows], resize) = mount();
        let original = dom.in_runtime(|| ctl.session.peek().doc.document.clone());
        let settle = |dom: &mut VirtualDom, ms| {
            runtime.block_on(async {
                for _ in 0..ms {
                    dom.render_immediate(&mut dioxus::core::NoOpMutations);
                    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                }
            })
        };
        edit(&mut dom, cols, "20");
        assert_eq!(dom.in_runtime(|| ctl.session.peek().doc.document.clone()), original);
        edit(&mut dom, rows, "20");
        settle(&mut dom, 80);
        assert_eq!(dom.in_runtime(|| ctl.session.peek().doc.document.clone()), original);
        event(&mut dom, resize, "click", dioxus::html::SerializedMouseData::default());
        assert_eq!(
            dom.in_runtime(|| {
                let s = ctl.session.peek();
                let g = s.grid().unwrap();
                (g.cols, g.cell_rows())
            }),
            (20, 20)
        );
        dom.in_runtime(|| ctl.act(knotwork_studio::core::state::Action::Undo));
        assert_eq!(
            dom.in_runtime(|| ctl.session.peek().doc.document.clone()),
            original,
            "one Undo restores both fields"
        );
        edit(&mut dom, cols, "9");
        dom.in_runtime(|| ctl.act(knotwork_studio::core::state::Action::GlobalFlip));
        let flipped = dom.in_runtime(|| ctl.session.peek().doc.document.clone());
        settle(&mut dom, 80);
        assert_eq!(dom.in_runtime(|| ctl.session.peek().doc.document.clone()), flipped);
    }
}
