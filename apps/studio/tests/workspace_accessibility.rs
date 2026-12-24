//! Focused component contracts for active Cut settings and mixed playback controls.
use dioxus::prelude::*;
use knotwork_studio::core::grid_tool::Tool;
use knotwork_studio::core::sandbox::CutKind;
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::ctl::Ctl;

#[derive(Clone)]
struct Seed {
    kind: CutKind,
    reduced: bool,
}

fn root(seed: Seed) -> Element {
    use_context_provider(|| {
        let mut session = Session::default();
        session.editor.cut_kind = seed.kind;
        session.editor.playback.open = true;
        session.ui.reduced_motion = seed.reduced;
        Ctl::new(session)
    });
    rsx! {
        knotwork_studio::ui::studio::ActiveCutSettings {}
        knotwork_studio::ui::playback::PlaybackPanel {}
    }
}

fn render(kind: CutKind, reduced: bool) -> String {
    let mut dom = VirtualDom::new_with_props(root, Seed { kind, reduced });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn active_cut_settings_expose_every_termination_and_conditional_glyph_picker() {
    for kind in CutKind::ALL {
        let html = render(kind, false);
        let options = html.split("id=\"workspace-cut-kind\"").nth(1).unwrap().split("</select>").next().unwrap();
        assert_eq!(options.matches("<option").count(), CutKind::ALL.len());
        assert!(options.contains(&format!("value=\"{}\" selected", kind.key())));
        assert_eq!(html.contains("id=\"workspace-cut-glyph\""), kind == CutKind::Zoomorph);
        assert!(html.contains("for=\"workspace-cut-kind\""));
    }
}

#[test]
fn playback_native_fields_are_outside_roving_toolbars_even_with_reduced_motion() {
    for reduced in [false, true] {
        let html = render(CutKind::Point, reduced);
        assert!(!html.contains("role=\"toolbar\""));
        assert!(html.contains("type=\"range\"") && html.contains("type=\"checkbox\""));
        let play = html.split("id=\"playback-play\"").nth(1).unwrap().split('>').next().unwrap();
        assert_eq!(play.contains("disabled"), reduced, "{play}");
    }
}

fn sandbox_root(tool: Tool) -> Element {
    use_context_provider(|| {
        let mut session = Session::default();
        session.editor.sandbox = true;
        session.editor.tool = tool;
        session.editor.cut_kind = CutKind::Zoomorph;
        Ctl::new(session)
    });
    rsx! {
        knotwork_studio::ui::free::SandboxFieldset {}
        if tool == Tool::Cut { knotwork_studio::ui::studio::ActiveCutSettings {} }
    }
}

#[test]
fn cut_settings_have_one_home_and_keep_inspector_ids_for_other_tools() {
    for tool in [Tool::Break, Tool::Cut] {
        let mut dom = VirtualDom::new_with_props(sandbox_root, tool);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("id=\"sandbox-toggle\""));
        for id in ["cut-kind", "cut-kind-point", "cut-kind-loop", "cut-kind-merge", "cut-kind-zoomorph", "cut-glyph"] {
            assert_eq!(html.contains(&format!("id=\"{id}\"")), tool != Tool::Cut, "{id}");
        }
        assert_eq!(html.contains("id=\"workspace-cut-kind\""), tool == Tool::Cut);
        assert_eq!(html.contains("id=\"workspace-cut-glyph\""), tool == Tool::Cut);
    }
}
