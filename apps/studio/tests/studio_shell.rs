//! Full production Studio composition (SSR): command homes, Source capability
//! filtering, persistent inspector navigation and learning restrictions.
//! Browser-only focus, scroll and native disclosure retention live in e2e.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use knotwork_core::{Design, Half, PolarSource};
use knotwork_format::Document;
use knotwork_studio::core::borders::{BorderSpec, PathKind};
use knotwork_studio::core::lesson::{Guess, LessonRun, find_flow};
use knotwork_studio::core::state::{Action, InspectorCategory, Session};
use knotwork_studio::ui::ctl::Ctl;
use knotwork_studio::ui::{learn, lifecycle, packs};

// Prefs and packs update the process-wide language/bundles.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Clone, Copy, PartialEq)]
enum Learning {
    None,
    Lesson { revealed: bool },
    Exercise,
}

#[derive(Clone)]
struct Seed {
    session: Session,
    learning: Learning,
    category: InspectorCategory,
}

#[derive(Clone, Routable, PartialEq)]
enum TestRoute {
    #[route("/")]
    Surface {},
}

fn root(seed: Seed) -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| knotwork_studio::ui::prefs::PrefsCtl::load(Some(platform.clone())));
    use_context_provider(|| packs::PacksCtl::load(platform.clone()));
    use_context_provider(|| Ctl::new(seed.session.clone()));
    use_context_provider(|| learn::LearnCtl::new(None, None));
    use_context_provider(|| (seed.learning, seed.category));
    rsx! { lifecycle::DocHost { Router::<TestRoute> {} } }
}

#[component]
fn Surface() -> Element {
    let ctl = knotwork_studio::ui::ctl::use_ctl();
    let doc = lifecycle::use_doc();
    let learning = learn::use_learn();
    let packs = packs::use_packs();
    let (mode, category) = use_context::<(Learning, InspectorCategory)>();
    use_hook(move || {
        let set = packs.set.peek().clone();
        match mode {
            Learning::None => {}
            Learning::Lesson { revealed } => {
                let flow = find_flow(&set, "default-six-step").unwrap().clone();
                learn::start(ctl, doc, &set, LessonRun::new(flow, 0));
                assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Learn);
                assert!(ctl.session.peek().ui.inspector_open());
                learn::answer(learning, 0, Guess::Value(1));
                if revealed {
                    learn::reveal(ctl, learning, &set);
                    assert!(!ctl.session.peek().editor.edu.counts_hidden);
                }
                ctl.act(Action::OpenInspector(category));
            }
            Learning::Exercise => {
                knotwork_studio::ui::exercise::start_exercise(ctl, doc, learning, "knot.exercise.tailor-4x4", &set);
                assert_eq!(ctl.session.peek().ui.inspector, InspectorCategory::Learn);
                assert!(ctl.session.peek().ui.inspector_open());
                ctl.act(Action::OpenInspector(category));
            }
        }
    });
    rsx! { knotwork_studio::ui::studio::EditorShell {} }
}

fn render(session: Session, learning: Learning, category: InspectorCategory) -> String {
    let _guard = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut dom = VirtualDom::new_with_props(root, Seed { session, learning, category });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// Start tag of the element with this exact attribute (not a substring of
/// data-testid or aria-controls). Handles quoted and unquoted SSR booleans.
fn tag<'a>(html: &'a str, attr: &str, value: &str) -> &'a str {
    let at = html.find(&format!(" {attr}=\"{value}\"")).unwrap_or_else(|| panic!("missing {attr}={value}"));
    let start = html[..at].rfind('<').unwrap();
    let end = at + html[at..].find('>').unwrap() + 1;
    &html[start..end]
}

fn boolean(tag: &str, attr: &str) -> bool {
    tag.split_ascii_whitespace().any(|part| {
        let part = part.trim_end_matches('>');
        part == attr || part == format!("{attr}=true") || part == format!("{attr}=\"true\"")
    })
}

fn section<'a>(html: &'a str, id: &str) -> &'a str {
    let start = html.find(tag(html, "id", id)).unwrap();
    let mut depth = 0;
    for (offset, _) in html[start..].match_indices('<') {
        let rest = &html[start + offset..];
        if rest.starts_with("<section ") || rest.starts_with("<section>") {
            depth += 1;
        } else if rest.starts_with("</section>") {
            depth -= 1;
            if depth == 0 {
                return &html[start..start + offset];
            }
        }
    }
    panic!("section closing tag: {id}");
}

fn navigation(html: &str) -> &str {
    html.split("class=\"studio-inspector-nav\"").nth(1).expect("inspector navigation").split("</nav>").next().unwrap()
}

fn assert_unique_ids(html: &str) {
    let mut ids = BTreeSet::new();
    for rest in html.split(" id=\"").skip(1) {
        let id = rest.split('"').next().unwrap();
        assert!(ids.insert(id), "duplicate DOM id: {id}");
    }
}

#[test]
fn full_shell_keeps_document_output_and_editing_features_in_their_command_regions() {
    let html = render(Session::default(), Learning::None, InspectorCategory::Design);
    assert_unique_ids(&html);
    assert_eq!(html.matches("data-testid=\"canvas-wrap\"").count(), 1);
    assert_eq!(html.matches("<aside").count(), 1, "one inspector landmark");
    assert!(!html.contains("role=\"dialog\""));
    let header = html.split("<header").nth(1).unwrap().split("</header>").next().unwrap();
    for route in ["learn", "packs", "settings", "help", "export", "print"] {
        assert!(header.contains(&format!("href=\"/{route}\"")), "header route: {route}");
    }
    for id in [
        "doc-new",
        "doc-new-shape-fill",
        "doc-open",
        "doc-save-as",
        "doc-import",
        "doc-import-underlay",
        "doc-random",
        "doc-share",
    ] {
        assert!(header.contains(&knotwork_studio::i18n::t(id)), "Document command: {id}");
    }
    assert!(header.contains("data-testid=\"doc-title\""));
    assert!(navigation(&html).contains("aria-controls=\"studio-history-panel\""));
    assert!(!header.contains("studio-language-options"));
    assert!(header.contains("studio-tools-menu"));

    let design = section(&html, "design-panel");
    for id in [
        "cols",
        "rows",
        "anchor",
        "open-fit-field",
        "studio-symmetry-section",
        "studio-join-section",
        "capsule-panel",
        "sandbox-toggle",
        "studio-guides-section",
        "studio-layers-section",
    ] {
        tag(design, "id", id);
    }
    let style = section(&html, "style-panel");
    for id in [
        "style-width",
        "style-gap",
        "style-cell",
        "style-family",
        "style-cusp",
        "style-colouring",
        "studio-stroke-section",
        "style-art",
        "style-effects",
        "studio-presets-section",
    ] {
        tag(style, "id", id);
    }
    tag(section(&html, "studio-analysis-panel"), "id", "toolbar-playback");
    assert!(section(&html, "studio-history-panel").contains("Opened Document"));
    let status = html.split("data-testid=\"statusbar\"").nth(1).unwrap();
    for id in ["view-select", "view-options"] {
        tag(&html, "id", id);
        assert!(!status.contains(&format!("id=\"{id}\"")), "View controls belong next to the canvas");
    }
    for testid in ["strand-count", "badge", "zoom-label"] {
        tag(status, "data-testid", testid);
    }
}

#[test]
fn rail_and_design_controls_follow_the_source_in_the_full_shell() {
    let cases = [
        (Session::default(), vec!["break", "mask", "flood", "select", "pan", "measure"], "cols"),
        (
            Session::new(knotwork_studio::core::free::new_document()),
            vec!["add-vertex", "edge-chain", "edge-state", "move", "pin", "pan", "measure"],
            "free-relax",
        ),
        (
            Session::new(Document::new(Design::polar(PolarSource::annulus(6, Half::int(2))), Default::default())),
            vec!["break", "mask", "select", "pan", "measure"],
            "polar-rot",
        ),
        (
            Session::new(BorderSpec { kind: PathKind::Straight, ..Default::default() }.document().unwrap()),
            vec!["break", "select", "pan", "measure"],
            "border-end-start",
        ),
    ];
    for (session, tools, source_control) in cases {
        for sandbox in [false, true] {
            let mut session = session.clone();
            session.act(Action::SetSandbox(sandbox), None, 0.0);
            let html = render(session, Learning::None, InspectorCategory::Design);
            assert_unique_ids(&html);
            let rail = html.split("data-testid=\"toolbar\"").nth(1).unwrap().split("</section>").next().unwrap();
            let actual: BTreeSet<_> =
                rail.split("data-tool-kind=\"tool-").skip(1).map(|s| s.split('"').next().unwrap()).collect();
            let mut expected: BTreeSet<_> = tools.iter().copied().collect();
            if sandbox {
                expected.extend(["flip", "cut"]);
            }
            assert_eq!(actual, expected, "Source control: {source_control}, sandbox: {sandbox}");
            assert!(!rail.contains("href="), "application commands do not belong in the rail");
            tag(section(&html, "design-panel"), "id", source_control);
        }
    }
}

#[test]
fn every_inspector_category_retains_navigation_and_single_bodies_after_replacement() {
    let categories = [
        (InspectorCategory::Design, "design-panel"),
        (InspectorCategory::Style, "style-panel"),
        (InspectorCategory::Analysis, "studio-analysis-panel"),
        (InspectorCategory::History, "studio-history-panel"),
    ];
    for (category, selected) in categories {
        let mut session = Session::default();
        session.act(Action::OpenInspector(category), None, 0.0);
        knotwork_studio::core::lifecycle::load_document(&mut session, Session::default().doc.document);
        assert_eq!(session.ui.inspector, category);
        for closed in [false, true] {
            if closed {
                session.act(Action::CloseInspector, None, 0.0);
            }
            let html = render(session.clone(), Learning::None, category);
            assert_unique_ids(&html);
            assert_eq!(boolean(tag(&html, "id", "studio-inspector"), "hidden"), closed);
            // Closing content never removes or relocates the edge navigation.
            let nav = navigation(&html);
            assert!(!html.split("data-testid=\"statusbar\"").nth(1).unwrap().contains("studio-inspector-nav"));
            for (_, id) in categories {
                let button = tag(nav, "aria-controls", id);
                assert!(!boolean(button, "disabled"), "{id} remains reachable");
                assert_eq!(boolean(button, "aria-pressed"), !closed && id == selected);
                assert_eq!(boolean(tag(&html, "id", id), "hidden"), id != selected);
            }
        }
    }
}

#[test]
fn compact_shell_exposes_category_openers_and_source_tools_outside_the_closed_inspector() {
    for (width, orientation) in [(390.0, "horizontal"), (900.0, "vertical")] {
        let mut session = Session::default();
        session.act(Action::ShellWidth(width), None, 0.0);
        let html = render(session, Learning::None, InspectorCategory::Design);
        assert_unique_ids(&html);
        assert!(boolean(tag(&html, "id", "studio-inspector"), "hidden"));
        assert!(tag(&html, "data-testid", "toolbar").contains(&format!("aria-orientation=\"{orientation}\"")));
        let nav = navigation(&html);
        for id in ["design-panel", "style-panel", "studio-analysis-panel", "studio-history-panel"] {
            let button = tag(nav, "aria-controls", id);
            assert!(!boolean(button, "disabled"));
            assert!(!boolean(button, "aria-pressed"));
        }
    }
}

#[test]
fn lessons_and_exercises_keep_style_restricted_and_learning_reachable_from_other_categories() {
    for learning in [Learning::Lesson { revealed: false }, Learning::Lesson { revealed: true }, Learning::Exercise] {
        for category in [InspectorCategory::Learn, InspectorCategory::Design, InspectorCategory::History] {
            let html = render(Session::default(), learning, category);
            assert_unique_ids(&html);
            let nav = navigation(&html);
            assert!(boolean(tag(nav, "aria-controls", "style-panel"), "disabled"));
            assert!(boolean(tag(&html, "id", "style-panel"), "hidden"));
            for id in ["design-panel", "studio-history-panel", "studio-learn-panel"] {
                assert!(!boolean(tag(nav, "aria-controls", id), "disabled"), "{id} remains reachable");
            }
            assert_eq!(boolean(tag(&html, "id", "studio-learn-panel"), "hidden"), category != InspectorCategory::Learn);
            let runner = section(&html, "studio-learn-panel");
            tag(runner, "id", if learning == Learning::Exercise { "exercise-check" } else { "lesson-runner" });
            if learning == (Learning::Lesson { revealed: false }) {
                assert!(boolean(tag(nav, "aria-controls", "studio-analysis-panel"), "disabled"));
                assert!(boolean(tag(&html, "id", "studio-analysis-panel"), "hidden"));
                assert!(!html.contains("data-fact="));
                assert!(!html.contains("data-testid=\"whatif\""));
                assert!(!html.contains("data-testid=\"strand-count\""));
                let status = html.split("data-testid=\"statusbar\"").nth(1).unwrap();
                assert!(!status.contains("data-testid=\"badge\""), "Validity waits for Reveal too");
                assert!(html.contains("count hidden until the reveal"));
            } else {
                assert!(!boolean(tag(nav, "aria-controls", "studio-analysis-panel"), "disabled"));
                tag(&html, "data-testid", "strand-count");
            }
        }
    }
}
