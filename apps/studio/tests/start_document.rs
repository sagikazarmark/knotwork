//! The start Document (plait-2x3 fixture) through the derivation chain: path
//! counts, status values and the hit-testing oracle (arithmetic Pivot
//! hits agree with `knotwork_render::hit_test`).

use knotwork_core::{Pivot, Validity};
use knotwork_geom::kurbo::Point;
use knotwork_render::{HitShape, HitTarget, View, display_list, hit_test};
use knotwork_studio::core::derive::{Derived, Lod, ViewChoice, is_detail};
use knotwork_studio::core::geometry::{P2, Viewport};
use knotwork_studio::core::grid_tool::{Ctx, PointerKind, Tool};
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::canvas::visible_for;

#[test]
fn start_document_counts_and_lists() {
    let s = Session::default();
    let mut d = Derived::default();
    d.derive_sync(&s.doc, ViewChoice::Finished);
    let k = d.knot.as_deref().unwrap();
    let c = k.counts();
    assert_eq!((c.strands, c.crossings, c.regions), (1, 7, 9));
    assert_eq!(k.validity(), &Validity::Alternating);
    let l = d.lists.as_deref().unwrap();
    assert_eq!(l.shown, ViewChoice::Finished);
    // Painted Finished: kerb + body per Strand, then halo, kerb and body per Crossing.
    assert_eq!(l.main.list.len(), 2 + 3 * 7);
    assert_eq!(
        l.main
            .list
            .to_display_list()
            .items
            .iter()
            .filter(|i| i.id.as_deref().is_some_and(|x| x.starts_with("crossing-")))
            .count(),
        7
    );
    assert_eq!(l.skeleton.as_ref().unwrap().list.len(), 1, "one Skeleton path per Strand");
    let (overlay, _) = l.overlay.as_ref().unwrap();
    assert_eq!(overlay.list.len(), 1, "cell lines (no Breaks yet)");
    let f = l.frame.unwrap();
    assert_eq!((f.cols, f.rows, f.cell_mm), (2, 3, 10.0));
    // Everything visible at fit; LOD Full.
    let mut vp = Viewport { size_px: P2::new(900.0, 700.0), ..Viewport::default() };
    vp.fit(knotwork_studio::core::geometry::RectMm {
        x0: 0.0,
        y0: 0.0,
        x1: l.main.list.header().size.width,
        y1: l.main.list.header().size.height,
    });
    let v = visible_for(l, &vp, false);
    assert_eq!(v.lod, Lod::Full);
    assert!(v.bits.iter().all(|b| *b));
    // Reduced LOD drops the kerb passes only.
    let detail = (0..l.main.list.len()).filter(|i| is_detail(&l.main.list, *i)).count();
    assert_eq!(detail, 1 + 7);
}

#[test]
fn arithmetic_pivot_hits_agree_with_hit_test() {
    let s = Session::new(knotwork_format::Document::new(
        knotwork_core::Design::grid(knotwork_core::GridSource::new(5, 4)),
        knotwork_geom::Style::default(),
    ));
    let mut d = Derived::default();
    d.derive_sync(&s.doc, ViewChoice::Finished);
    let l = d.lists.as_deref().unwrap();
    let f = l.frame.unwrap();
    let scene = d.scene.as_deref().unwrap();
    let style = &s.doc.document.style;
    let opts = knotwork_studio::core::derive::list_options();
    // Pivot hits use the editing overlay, not the True ribbon bands of the
    // Construction sheet (which now requires a fresh Full Scene).
    let cons = display_list(
        scene,
        &View::Construction { dots: true, breaks: true, bands: false, cell_lines: true, grey_k: 15 },
        style,
        &opts,
    )
    .unwrap();
    // Shift from construction-list coordinates into the main list's.
    let shift = (l.main.list.header().offset.x - cons.offset.x, l.main.list.header().offset.y - cons.offset.y);
    let g = s.grid().unwrap();
    let ctx = Ctx {
        tool: Tool::Break,
        grid: g,
        frame: &f,
        px_per_mm: 4.0,
        space_held: false,
        hover_kind: knotwork_studio::core::grid_tool::PointerKind::Mouse,
    };
    let mut checked = 0;
    for h in &cons.hits {
        let (HitTarget::Pivot { x, y }, HitShape::Disc { centre, .. }) = (&h.target, &h.shape) else { continue };
        let mm = P2::new(centre.x + shift.0, centre.y + shift.1);
        // The reducer's arithmetic hit at the disc centre and slightly off it.
        for (dx, dy) in [(0.0, 0.0), (0.4, -0.3), (-0.5, 0.2)] {
            let at = P2::new(mm.x + dx, mm.y + dy);
            let ours = ctx.hit_pivot(at, PointerKind::Mouse);
            let theirs = hit_test(&cons, Point::new(at.x - shift.0, at.y - shift.1), 0.0);
            assert_eq!(ours, Some(Pivot::new(*x, *y)), "arithmetic hit at {at:?}");
            assert_eq!(theirs, Some(HitTarget::Pivot { x: *x, y: *y }), "hit_test oracle at {at:?}");
        }
        checked += 1;
    }
    assert_eq!(checked, g.user_pivots().count());
    // Strand bodies hit through hit_test on the main list.
    let eager = l.main.list.to_display_list();
    let body = eager.items.iter().find(|i| i.group.as_deref() == Some("strand-0")).unwrap();
    let mid = Point::new((body.bbox.x0 + body.bbox.x1) / 2.0, body.bbox.y0 + 1.95);
    assert!(hit_test(&eager, mid, 1.0).is_some());
}

#[test]
fn help_provides_first_edit_learning_and_reference_without_losing_licences() {
    use dioxus::history::{History, MemoryHistory, provide_history_context};
    use dioxus::prelude::*;
    use std::rc::Rc;
    fn root() -> Element {
        use_hook(|| provide_history_context(Rc::new(MemoryHistory::with_initial_path("/help")) as Rc<dyn History>));
        rsx! { knotwork_studio::ui::App {} }
    }
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for id in ["help-first-edit", "help-shortcuts", "help-glossary", "help-learning", "about-h"] {
        assert!(html.contains(&format!("aria-labelledby=\"{id}\"")), "{id}");
        assert!(html.contains(&format!("id=\"{id}\"")), "{id}");
    }
    for route in ["/new", "/learn", "/"] {
        assert!(html.contains(&format!("href=\"{route}\"")), "{route}");
    }
    assert!(html.contains("<ol"));
    assert!(html.contains("<kbd"));
    assert!(html.contains("<dl"));
    assert!(html.contains(knotwork_fonts::FAMILY));
    assert!(html.contains(knotwork_fonts::SHA256));
    assert!(html.contains("SIL OPEN FONT LICENSE Version 1.1"));
    assert!(!html.contains(&knotwork_studio::i18n::t("ui-placeholder")));
}
