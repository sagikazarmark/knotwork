//! Studio state transitions through the same command/adoption seams as the shell.

use knotwork_core::{Design, FreeSource, GridSource, Half, LatticeSource, PolarSource, Source, SymmetryOp, Wrap};
use knotwork_format::Document;
use knotwork_studio::core::borders::BorderSpec;
use knotwork_studio::core::free_tool::ClickTool;
use knotwork_studio::core::grid_tool::{GridTool, Tool};
use knotwork_studio::core::lifecycle::load_document;
use knotwork_studio::core::ops::Op;
use knotwork_studio::core::sites::SiteTool;
use knotwork_studio::core::state::{Action, InspectorCategory, RelaxAnim, Session};

fn document(design: Design) -> Document {
    Document::new(design, knotwork_geom::Style::default())
}

fn polar() -> Document {
    document(Design::polar(PolarSource::annulus(6, Half::int(2))))
}

fn free() -> Document {
    let mut design = Design::grid(GridSource::new(2, 2));
    design.source = Source::Free(FreeSource::default());
    document(design)
}

#[test]
fn inspector_selection_opens_and_width_preferences_are_independent_navigation() {
    let mut s = Session::default();
    let doc = s.doc.clone();
    let history = s.history.clone();
    let viewport = s.editor.viewport;
    assert_eq!(s.ui.inspector, InspectorCategory::Design);
    assert!(s.ui.inspector_open());
    assert!(!s.ui.inspector_compact_open);
    assert!(!s.ui.phone);
    s.act(Action::CloseInspector, None, 0.0);
    s.act(Action::ShellWidth(900.0), None, 0.0);
    assert!(s.ui.narrow && !s.ui.phone);
    assert!(!s.ui.inspector_open());
    for category in [InspectorCategory::Style, InspectorCategory::Analysis, InspectorCategory::History] {
        s.act(Action::OpenInspector(category), None, 0.0);
        s.act(Action::OpenInspector(category), None, 0.0);
        assert!(s.ui.inspector_open(), "selecting twice must not toggle closed");
        assert_eq!(s.ui.inspector, category);
    }
    s.act(Action::ShellWidth(639.0), None, 0.0);
    assert!(s.ui.phone && s.ui.inspector_open());
    s.act(Action::ShellWidth(640.0), None, 0.0);
    assert!(!s.ui.phone && s.ui.narrow && s.ui.inspector_open());
    s.act(Action::ShellWidth(1024.0), None, 0.0);
    assert!(!s.ui.narrow && !s.ui.inspector_open(), "wide closed choice survives");
    s.act(Action::OpenInspector(InspectorCategory::Design), None, 0.0);
    s.act(Action::ShellWidth(1023.0), None, 0.0);
    assert!(s.ui.inspector_open(), "compact open choice survives");
    s.act(Action::CloseInspector, None, 0.0);
    s.act(Action::ShellWidth(1440.0), None, 0.0);
    assert!(s.ui.inspector_open(), "wide open choice survives");
    assert_eq!(s.doc, doc);
    assert_eq!(s.history, history);
    assert_eq!(s.editor.viewport, viewport);
}

#[test]
fn adoption_keeps_inspector_category_and_both_visibility_preferences() {
    let mut s = Session::default();
    s.act(Action::OpenInspector(InspectorCategory::History), None, 0.0);
    s.act(Action::CloseInspector, None, 0.0);
    s.act(Action::ShellWidth(390.0), None, 0.0);
    s.act(Action::OpenInspector(InspectorCategory::Style), None, 0.0);
    load_document(&mut s, polar());
    assert_eq!(s.ui.inspector, InspectorCategory::Style);
    assert!(s.ui.narrow && s.ui.phone && s.ui.inspector_open());
    assert!(!s.ui.inspector_wide_open);
    s.act(Action::ShellWidth(1280.0), None, 0.0);
    assert!(!s.ui.inspector_open());
}

#[test]
fn inspector_navigation_does_not_finish_an_animated_edit() {
    let mut s = Session::new(free());
    s.editor.relax_anim = Some(RelaxAnim { op: Op::FreeVertices(Vec::new()), frame: 1, frames: 10 });
    let animation = s.editor.relax_anim.clone();
    let doc = s.doc.clone();
    s.act(Action::OpenInspector(InspectorCategory::History), None, 0.0);
    s.act(Action::CloseInspector, None, 0.0);
    s.act(Action::ShellWidth(900.0), None, 0.0);
    assert_eq!(s.editor.relax_anim, animation);
    assert_eq!(s.doc, doc);
    assert!(s.history.entries().is_empty());
}

#[test]
fn hidden_counts_block_analysis_and_style_navigation() {
    let mut s = Session::default();
    s.editor.edu.counts_hidden = true;
    for category in [InspectorCategory::Analysis, InspectorCategory::Style] {
        s.act(Action::OpenInspector(category), None, 0.0);
        assert_eq!(s.ui.inspector, InspectorCategory::Design);
    }
}

#[test]
fn rail_capabilities_match_direct_tool_actions() {
    let tools = [
        Tool::Break,
        Tool::MaskPaint,
        Tool::MaskFlood,
        Tool::Select,
        Tool::Pan,
        Tool::Measure,
        Tool::AddVertex,
        Tool::EdgeChain,
        Tool::EdgeState,
        Tool::MoveVertex,
        Tool::Pin,
        Tool::Flip,
        Tool::Cut,
    ];
    for doc in [
        Session::default().doc.document,
        polar(),
        free(),
        BorderSpec::default().document().unwrap(),
        document(Design::lattice(LatticeSource::triangle(4))),
        document(Design::lattice(LatticeSource::wrapped(4, 4, Wrap::Torus))),
    ] {
        for sandbox in [false, true] {
            for tool in tools {
                let mut s = Session::new(doc.clone());
                s.act(Action::SetSandbox(sandbox), None, 0.0);
                let before = s.editor.tool;
                let available = s.tool_available(tool);
                s.act(Action::SetTool(tool), None, 0.0);
                assert_eq!(s.editor.tool, if available { tool } else { before });
                assert!(s.tool_available(s.editor.tool));
            }
        }
    }
}

#[test]
fn leaving_sandbox_cancels_pending_cut_and_keeps_a_visible_tool() {
    let mut s = Session::new(free());
    s.act(Action::SetSandbox(true), None, 0.0);
    s.act(Action::SetTool(Tool::Cut), None, 0.0);
    s.editor.dragging = true;
    s.act(Action::SetSandbox(false), None, 0.0);
    assert!(s.tool_available(s.editor.tool));
    assert!(!s.editor.tool.is_sandbox());
    assert_eq!(s.editor.click_tool, ClickTool::Idle);
    assert!(!s.editor.dragging);
}

#[test]
fn adoption_normalizes_flood_and_mask_and_drops_document_bound_transients() {
    let mut s = Session::default();
    s.act(Action::SetTool(Tool::MaskFlood), None, 0.0);
    s.editor.dragging = true;
    s.editor.ghost.push((knotwork_core::Pivot::new(1, 2), knotwork_core::Break::Horizontal));
    s.ui.notice = Some("old Document error".into());
    let loads = s.loads;
    load_document(&mut s, polar());
    assert_eq!(s.editor.tool, Tool::Break, "Flood is unavailable on site Sources");
    assert_eq!(s.loads, loads + 1);
    assert_eq!(s.editor.grid_tool, GridTool::Idle);
    assert_eq!(s.editor.site_tool, SiteTool::Idle);
    assert_eq!(s.editor.click_tool, ClickTool::Idle);
    assert!(!s.editor.dragging);
    assert!(s.editor.ghost.is_empty());
    assert!(s.ui.notice.is_none());

    s.act(Action::SetTool(Tool::MaskPaint), None, 0.0);
    assert_eq!(s.editor.tool, Tool::MaskPaint);
    load_document(&mut s, BorderSpec::default().document().unwrap());
    assert_eq!(s.editor.tool, Tool::Break, "Border Masks belong to Unit editors");
    s.act(Action::SetTool(Tool::MaskPaint), None, 0.0);
    assert_eq!(s.editor.tool, Tool::Break, "direct actions obey the same restriction");
}

#[test]
fn adoption_preserves_supported_tools_and_normalizes_source_specific_tools() {
    let mut s = Session::default();
    s.act(Action::SetTool(Tool::Measure), None, 0.0);
    load_document(&mut s, free());
    assert_eq!(s.editor.tool, Tool::Measure);
    s.act(Action::SetTool(Tool::EdgeChain), None, 0.0);
    load_document(&mut s, polar());
    assert_eq!(s.editor.tool, Tool::Break);
    load_document(&mut s, free());
    assert_eq!(s.editor.tool, Tool::AddVertex);
    s.act(Action::SetTool(Tool::MaskFlood), None, 0.0);
    assert_eq!(s.editor.tool, Tool::AddVertex);
    s.act(Action::SetTool(Tool::Cut), None, 0.0);
    assert_eq!(s.editor.tool, Tool::AddVertex, "sandbox must be enabled");
    s.act(Action::SetSandbox(true), None, 0.0);
    s.act(Action::SetTool(Tool::Cut), None, 0.0);
    load_document(&mut s, polar());
    assert_eq!(s.editor.tool, Tool::Cut);
}

#[test]
fn direct_symmetry_actions_reject_unsupported_ops_without_losing_valid_rotation() {
    let mut s = Session::new(polar());
    s.act(Action::SetPolarRot(Some(3)), None, 0.0);
    s.act(Action::SetPolarRot(Some(4)), None, 0.0);
    s.act(Action::SetPolarRot(Some(0)), None, 0.0);
    s.act(Action::ToggleSymmetry(SymmetryOp::MirrorV), None, 0.0);
    assert_eq!(s.editor.symmetry, [SymmetryOp::PolarRot(3)].into());
    s.act(Action::ResizeSource(8, Half::int(2)), None, 0.0);
    assert!(s.editor.symmetry.is_empty(), "resize removes unsupported rotations");
    load_document(&mut s, free());
    s.act(Action::ToggleSymmetry(SymmetryOp::MirrorH), None, 0.0);
    s.act(Action::SetPolarRot(Some(2)), None, 0.0);
    assert!(s.editor.symmetry.is_empty());
}

#[test]
fn join_still_edits_with_hidden_counts_but_announces_without_the_answer() {
    use knotwork_studio::core::derive::Derived;
    use knotwork_studio::i18n::{Lang, t, tf, with_lang};

    with_lang(Lang::En, || {
        for hidden in [true, false] {
            let mut s = Session::new(document(Design::grid(GridSource::new(6, 4))));
            s.editor.edu.counts_hidden = hidden;
            let mut derived = Derived::default();
            derived.derive_sync(&s.doc, s.editor.view);
            assert_eq!(derived.strand_count(), 2);
            assert!(s.act(Action::Join, derived.knot.as_deref(), 0.0), "Join remains allowed");
            derived.derive_sync(&s.doc, s.editor.view);
            assert_eq!(derived.strand_count(), 1);
            let expected =
                if hidden { t("ui-join") } else { tf("a11y-join", &[("before", 2.into()), ("after", 1.into())]) };
            assert_eq!(s.ui.announcement.1, expected);
            assert_eq!(s.history.entries().len(), 1);
            assert!(s.act(Action::Undo, None, 1.0));
            derived.derive_sync(&s.doc, s.editor.view);
            assert_eq!(derived.strand_count(), 2, "count-safe presentation retains normal history");
        }
    });
}

#[test]
fn join_history_announcements_hide_counts_until_reveal() {
    use knotwork_studio::core::derive::Derived;
    use knotwork_studio::i18n::{Lang, t, tf, with_lang};

    with_lang(Lang::En, || {
        let mut s = Session::new(document(Design::grid(GridSource::new(6, 4))));
        s.editor.edu.counts_hidden = true;
        let before = s.doc.document.clone();
        let mut derived = Derived::default();
        derived.derive_sync(&s.doc, s.editor.view);
        assert!(s.act(Action::Join, derived.knot.as_deref(), 0.0));
        let after = s.doc.document.clone();
        let entries = s.history.entries().to_vec();
        let numeric_label = tf("history-join", &[("before", 2.into()), ("after", 1.into())]);
        assert_eq!(entries[0].label.render(), numeric_label);

        // Reveal must restore the numeric label of the very same history entry.
        for hidden in [true, false] {
            s.editor.edu.counts_hidden = hidden;
            for (action, id, count, index, expected_doc) in
                [(Action::Undo, "a11y-undo", 2, 0, &before), (Action::Redo, "a11y-redo", 1, 1, &after)]
            {
                let announcement_id = s.ui.announcement.0;
                assert!(s.act(action, None, 1.0));
                derived.derive_sync(&s.doc, s.editor.view);
                assert_eq!(derived.strand_count(), count);
                assert_eq!(&s.doc.document, expected_doc);
                assert_eq!(s.history.index(), index);
                s.finish_announcement(derived.strand_count(), Some("alternating"));
                let label = if hidden { t("ui-join") } else { numeric_label.clone() };
                let strands = if hidden { t("edu-count-hidden") } else { tf("status-strands", &[("n", count.into())]) };
                assert_eq!(s.ui.announcement.0, announcement_id + 1);
                assert_eq!(s.ui.announcement.1, tf(id, &[("label", label.into()), ("strands", strands.into())]));
                assert!(s.ui.pending.is_none());
            }

            // Jump applies the same operations without announcing a history label.
            let announcement = s.ui.announcement.clone();
            for (index, count, expected_doc) in [(0, 2, &before), (1, 1, &after)] {
                assert!(s.act(Action::Jump(index), None, 2.0));
                derived.derive_sync(&s.doc, s.editor.view);
                assert_eq!(derived.strand_count(), count);
                assert_eq!(&s.doc.document, expected_doc);
                assert_eq!(s.history.index(), index);
                s.finish_announcement(derived.strand_count(), Some("alternating"));
                assert_eq!(s.ui.announcement, announcement);
                assert!(s.ui.pending.is_none());
            }
            assert_eq!(s.history.entries(), entries);
        }
    });
}
