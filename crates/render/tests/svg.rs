//! SVG structure, golden snapshots, determinism, size budgets and fabrication
//! mode.

mod common;

use std::collections::BTreeSet;

use common::*;
use knotwork_geom::kurbo::{BezPath, Rect, Shape};
use knotwork_geom::{
    GeometryMode, Layer, PassKind, Provenance, Purpose, Rgb, Rgba, Role, Scene, SceneItem, StrokeStyle, Style,
};
use knotwork_render::{
    DisplayListBuilder, DrawMode, Error, Flavour, Hidden, LayerColourMap, LayerPaint, SvgBackground, SvgOptions,
    UnderGap, View, display_list, to_svg, write_svg,
};

fn painted_view() -> View {
    View::Finished { mode: DrawMode::Painted }
}

fn true_view() -> View {
    View::Finished { mode: DrawMode::True }
}

#[test]
fn painted_reuse_can_be_activated_or_replaced_after_any_step() {
    use knotwork_render::RenderReuse;
    let scene = painted(&plait(3, 4));
    let style = Style::default();
    let view = painted_view();
    let opts = opts();
    let expected = display_list(&scene, &view, &style, &opts).unwrap();
    let svg = write_svg(&expected, &opts);
    let cache = RenderReuse::default();

    // The reported failure: one Crossing already has an uncached extension.
    let mut partial = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap();
    while partial.work_label() != "Painted extend" {
        assert!(!partial.step(1).is_finished());
    }
    partial.step(1);
    let actual = partial.with_reuse(cache.clone()).finish().unwrap();
    assert_eq!(actual, expected, "activation after first extended Crossing");
    assert_eq!(write_svg(&actual, &opts), svg);

    // Every reachable single-unit boundary, including queued formatting,
    // redraw emission and completion. Replacement keeps existing preparation.
    for initially_enabled in [false, true] {
        let mut stages = BTreeSet::new();
        for steps in 0..1000 {
            let mut partial = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap();
            if initially_enabled {
                partial = partial.with_reuse(RenderReuse::default());
            }
            let mut done = false;
            for _ in 0..steps {
                done = partial.step(1).is_finished();
            }
            stages.insert(partial.work_label());
            let actual = partial.with_reuse(cache.clone()).finish().unwrap();
            assert_eq!(actual, expected, "enabled={initially_enabled}, steps={steps}");
            assert_eq!(write_svg(&actual, &opts), svg);
            if done {
                break;
            }
            assert!(steps < 999, "all work must complete within the test bound");
        }
        for stage in ["Painted extend", "Painted halo", "Painted redraw", "format paths", "finish"] {
            assert!(stages.contains(stage), "missing {stage}, enabled={initially_enabled}");
        }
    }
}

#[test]
fn painted_reuse_preserves_bytes_and_current_metadata_across_edits() {
    use knotwork_render::RenderReuse;
    let reuse = RenderReuse::default();
    let mut design = plait(12, 13);
    let view = painted_view();
    let opts = opts();
    for edit in 0..6 {
        if edit == 1 {
            design.set_break(knotwork_core::Pivot::new(4, 3), knotwork_core::Break::Horizontal).unwrap();
        }
        let mut scene = painted(&design);
        let mut style = Style::default();
        match edit {
            2 => style.colouring = knotwork_geom::Colouring::Single(Rgba(40, 100, 160, 255)),
            3 => scene.bounds.x0 -= 0.125,
            4 => scene.outline_mm.iter_mut().for_each(|x| *x *= 1.5),
            5 => {
                // Same lookup position, different path: hashes/IDs cannot
                // authorize reuse. Neighbour endpoints also change budgets.
                let i = scene.items.iter().position(|i| i.role == Role::OverSegment).unwrap();
                scene.items[i].path.apply_affine(knotwork_geom::kurbo::Affine::translate((0.01, 0.0)));
            }
            _ => {}
        }
        let expected = display_list(&scene, &view, &style, &opts).unwrap();
        let mut b = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap().with_reuse(reuse.clone());
        while !b.step(7).is_finished() {}
        let actual = b.finish().unwrap();
        assert_eq!(actual, expected, "edit {edit}");
        assert_eq!(write_svg(&actual, &opts), write_svg(&expected, &opts), "edit {edit}");
    }
    assert!(reuse.stats().hits > 100, "unchanged local geometry must avoid preparation");
    assert!(reuse.stats().misses > 0);
    // Cancel partway through preparation. Its pure entries remain safe to use
    // with an unrelated Scene; no partially emitted list can be installed.
    {
        let scene = painted(&plait(7, 8));
        let style = Style::default();
        let before = reuse.stats();
        let mut partial = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap().with_reuse(reuse.clone());
        while partial.work_label() != "Painted extend" {
            assert!(!partial.step(1).is_finished());
        }
        assert!(!partial.step(7).is_finished());
        assert!(reuse.stats().misses > before.misses, "cancel after cache mutation, not before preparation");
    }
    let before_failure = reuse.stats();
    let mut invalid = painted(&design);
    invalid.items.clear();
    assert!(matches!(DisplayListBuilder::new(&invalid, &view, &Style::default(), &opts), Err(Error::EmptyScene)));
    assert_eq!(reuse.stats(), before_failure, "failed validation cannot install output/cache data");
    for purpose in [Purpose::Screen, Purpose::Print, Purpose::TransferSheet] {
        let scene = scene_with(&design, &Style::default(), purpose, Some(GeometryMode::Painted));
        let actual = DisplayListBuilder::new(&scene, &view, &Style::default(), &opts)
            .unwrap()
            .with_reuse(reuse.clone())
            .finish()
            .unwrap();
        assert_eq!(actual, display_list(&scene, &view, &Style::default(), &opts).unwrap());
    }
    // Sharing a cache across Purposes/Views never changes forcing/fabrication.
    let scene = trued(&design);
    for view in [true_view(), View::skeleton(UnderGap::None), View::xray()] {
        let actual = DisplayListBuilder::new(&scene, &view, &Style::default(), &opts)
            .unwrap()
            .with_reuse(reuse.clone())
            .finish()
            .unwrap();
        assert_eq!(actual, display_list(&scene, &view, &Style::default(), &opts).unwrap());
    }
}

#[test]
fn shared_scene_index_matches_fresh_lists_across_views_and_styles() {
    use knotwork_render::{SceneIndex, SceneIndexBuilder};
    let opts = opts();
    for scene in [painted(&plait(9, 10)), trued(&plait(9, 10))] {
        let index = SceneIndex::new(&scene);
        let mut preparation = SceneIndexBuilder::new(&scene);
        assert!(!preparation.step(1), "index sizing and Scene traversal must yield");
        while !preparation.step(7) {}
        let stepped_index = preparation.finish();
        for view in [
            View::skeleton(UnderGap::None),
            View::skeleton(UnderGap::Break),
            View::construction(),
            View::finished(),
            View::xray(),
        ] {
            for style in [Style::default(), Style { background: None, ..Style::default() }] {
                let expected = display_list(&scene, &view, &style, &opts).unwrap();
                let mut builder = DisplayListBuilder::with_index(index.clone(), &view, &style, &opts).unwrap();
                while !builder.step(7).is_finished() {}
                let actual = builder.finish().unwrap();
                assert_eq!(actual, expected);
                assert_eq!(write_svg(&actual, &opts), write_svg(&expected, &opts));
                let stepped = DisplayListBuilder::with_index(stepped_index.clone(), &view, &style, &opts)
                    .unwrap()
                    .finish()
                    .unwrap();
                assert_eq!(stepped, expected);
            }
        }
    }
}

#[test]
fn construction_cell_lines_yield_before_consuming_a_large_grid() {
    let scene = painted(&plait(29, 30));
    let style = Style::default();
    let opts = opts();
    let view = View::Construction { dots: true, breaks: true, bands: false, cell_lines: true, grey_k: 15 };
    let mut builder = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap();
    builder.step(1);
    assert_eq!(
        builder.work_label(),
        "cell lines",
        "cell generation must yield, rather than build and queue the entire path"
    );
    while !builder.step(7).is_finished() {}
    assert_eq!(builder.finish().unwrap(), display_list(&scene, &view, &style, &opts).unwrap());
}

/// Every (scene, view) combination the structure tests run over.
fn matrix() -> Vec<(String, Scene, View)> {
    let mut v = Vec::new();
    for (name, d) in fixtures() {
        let p = painted(&d);
        let t = trued(&d);
        v.push((format!("{name} painted"), p.clone(), painted_view()));
        v.push((format!("{name} true"), t.clone(), true_view()));
        v.push((format!("{name} true-from-painted"), p.clone(), true_view()));
        v.push((format!("{name} skeleton-none"), p.clone(), View::skeleton(UnderGap::None)));
        v.push((format!("{name} skeleton-break"), p.clone(), View::skeleton(UnderGap::Break)));
        v.push((format!("{name} xray"), t.clone(), View::xray()));
        if p.construction.is_some() {
            v.push((format!("{name} construction"), p.clone(), View::construction()));
        }
    }
    v
}

#[test]
fn golden_plait_2x3() {
    let d = plait(2, 3);
    let (p, t) = (painted(&d), trued(&d));
    let style = Style::default();
    let cases = [
        ("finished_painted", &p, painted_view()),
        ("finished_true", &t, true_view()),
        ("skeleton_none", &p, View::skeleton(UnderGap::None)),
        ("skeleton_break", &p, View::skeleton(UnderGap::Break)),
        ("construction", &p, View::construction()),
        ("xray", &t, View::xray()),
    ];
    for (name, scene, view) in cases {
        let svg = to_svg(scene, &view, &style, &opts()).unwrap();
        insta::assert_snapshot!(format!("plait_2x3_{name}"), svg);
    }
}

#[test]
fn strand_and_crossing_ids() {
    let style = Style::default();
    for (name, scene, view) in matrix() {
        let svg = to_svg(&scene, &view, &style, &opts()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let strands = ids_with(&svg, "strand-");
        assert_eq!(strands.len(), scene.strands.len(), "{name}: strand groups");
        let expected: BTreeSet<String> = (0..scene.strands.len()).map(|i| format!("strand-{i}")).collect();
        assert_eq!(strands.iter().cloned().collect::<BTreeSet<_>>(), expected, "{name}");
        let crossings = ids_with(&svg, "crossing-");
        if matches!(view, View::Finished { mode: DrawMode::Painted }) {
            assert_eq!(crossings.len(), scene.crossings.len(), "{name}: crossing ids");
        }
        // Ids are unique.
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let all: Vec<&str> = doc.descendants().filter_map(|n| n.attribute("id")).collect();
        let set: BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(all.len(), set.len(), "{name}: duplicate ids");
    }
}

#[test]
fn svg_conventions() {
    let style = Style::default();
    for (name, scene, view) in matrix() {
        let svg = to_svg(&scene, &view, &style, &opts()).unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let root = doc.root_element();
        let vb = root.attribute("viewBox").unwrap();
        assert!(vb.starts_with("0 0 "), "{name}: viewBox {vb}");
        let (w, h) = (root.attribute("width").unwrap(), root.attribute("height").unwrap());
        assert!(w.ends_with("mm") && h.ends_with("mm"), "{name}");
        assert_eq!(format!("0 0 {} {}", &w[..w.len() - 2], &h[..h.len() - 2]), vb);
        for n in doc.descendants().filter(|n| n.is_element()) {
            assert!(n.attribute("transform").is_none(), "{name}: transform on {:?}", n.tag_name());
            for a in n.attributes() {
                if matches!(a.name(), "fill" | "stroke") && a.value() != "none" {
                    let v = a.value();
                    assert!(
                        v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()),
                        "{name}: colour {v}"
                    );
                    assert_eq!(v, v.to_lowercase());
                }
            }
            // Paths carry only id, d and paint that differs from their group.
            if n.tag_name().name() == "path" {
                assert!(n.attribute("d").is_some());
            }
        }
        // The root start tag stands on its own line, followed by a newline.
        let start = svg.find("<svg").unwrap();
        assert!(start == 0 || svg.as_bytes()[start - 1] == b'\n', "{name}");
        let end = start + svg[start..].find('>').unwrap();
        assert_eq!(svg.as_bytes()[end + 1], b'\n', "{name}");
        assert!(!svg.contains("<metadata") && !svg.contains("<!--"), "{name}");
        assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg"));
    }
}

#[test]
fn skeleton_none_one_path_per_strand() {
    let style = Style::default();
    for (name, d) in fixtures() {
        let scene = painted(&d);
        let svg = to_svg(&scene, &View::skeleton(UnderGap::None), &style, &opts()).unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let paths = doc.descendants().filter(|n| n.has_tag_name("path")).count();
        assert_eq!(paths, scene.strands.len(), "{name}");
        // Break: still one path per strand, with sub-path breaks at under-gaps.
        let svg = to_svg(&scene, &View::skeleton(UnderGap::Break), &style, &opts()).unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let paths: Vec<&str> =
            doc.descendants().filter(|n| n.has_tag_name("path")).filter_map(|n| n.attribute("d")).collect();
        assert_eq!(paths.len(), scene.strands.len(), "{name}");
        let moves: usize = paths.iter().map(|d| d.matches('M').count()).sum();
        let unders = scene.crossings.len();
        assert!(moves >= unders, "{name}: {moves} sub-paths for {unders} under-gaps");
    }
}

#[test]
fn a11y_titles_and_lang() {
    let scene = painted(&plait(2, 3));
    let style = Style::default();
    let o = SvgOptions { lang: Some("hu".into()), ..opts() };
    let svg = to_svg(&scene, &painted_view(), &style, &o).unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let root = doc.root_element();
    assert_eq!(root.attribute(("http://www.w3.org/XML/1998/namespace", "lang")), Some("hu"));
    let kids: Vec<_> = root.children().filter(|n| n.is_element()).collect();
    assert_eq!(kids[0].tag_name().name(), "title");
    assert_eq!(kids[0].text(), Some("Celtic knot — 2×3 grid, 1 strand, 7 crossings"));
    assert_eq!(kids[1].tag_name().name(), "desc");
    assert_eq!(kids[1].text(), Some("alternating; width 3 mm, gap 1.5 mm; view finished, painted"));
    let g = doc.descendants().find(|n| n.attribute("id") == Some("strand-0")).unwrap();
    let first = g.children().find(|n| n.is_element()).unwrap();
    assert_eq!((first.tag_name().name(), first.text()), ("title", Some("Strand 1")));

    let o = SvgOptions { a11y: false, ..opts() };
    let svg = to_svg(&scene, &painted_view(), &style, &o).unwrap();
    assert!(!svg.contains("<title") && !svg.contains("<desc"));
    assert!(!svg.contains("xml:lang"));

    let o = SvgOptions { generator: Some("Knotwork test".into()), ..opts() };
    let svg = to_svg(&scene, &painted_view(), &style, &o).unwrap();
    assert!(svg.contains("view finished, painted; Knotwork test</desc>"));

    // Open strands are titled as such.
    let open = painted(&open_border());
    let svg = to_svg(&open, &painted_view(), &style, &opts()).unwrap();
    assert!(svg.contains("(open)</title>"));
}

#[test]
fn flavours_and_ids_option() {
    let scene = painted(&plait(2, 3));
    let style = Style::default();
    let ink = to_svg(&scene, &painted_view(), &style, &opts()).unwrap();
    assert!(ink.contains("xmlns:inkscape=") && ink.contains("inkscape:groupmode=\"layer\""));
    let plain = to_svg(&scene, &painted_view(), &style, &SvgOptions { flavour: Flavour::Plain, ..opts() }).unwrap();
    assert!(!plain.contains("inkscape"));
    assert_eq!(all_d(&ink), all_d(&plain));
    let no_ids = to_svg(&scene, &painted_view(), &style, &SvgOptions { ids: false, ..opts() }).unwrap();
    assert!(ids_with(&no_ids, "strand-").is_empty() && ids_with(&no_ids, "crossing-").is_empty());
    assert!(no_ids.contains("id=\"layer-strands\""));
    let no_decl = to_svg(&scene, &painted_view(), &style, &SvgOptions { xml_decl: false, ..opts() }).unwrap();
    assert!(no_decl.starts_with("<svg "));
}

#[test]
fn pretty_and_compact_parse_identically() {
    let style = Style::default();
    for (name, scene, view) in matrix() {
        let pretty = to_svg(&scene, &view, &style, &opts()).unwrap();
        let compact = to_svg(&scene, &view, &style, &SvgOptions { pretty: false, ..opts() }).unwrap();
        assert_ne!(pretty, compact, "{name}");
        assert_eq!(tree(&pretty), tree(&compact), "{name}");
        assert_eq!(all_d(&pretty), all_d(&compact), "{name}");
        // Compact: one element per line, no indentation.
        assert!(compact.lines().all(|l| !l.starts_with(' ')), "{name}");
    }
}

#[test]
fn display_list_and_writer_agree() {
    let style = Style::default();
    for (name, scene, view) in matrix() {
        let list = display_list(&scene, &view, &style, &opts()).unwrap();
        let svg = write_svg(&list, &opts());
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let ds: Vec<&str> = doc.descendants().filter_map(|n| n.attribute("d")).collect();
        let items: Vec<&str> = list.items.iter().map(|i| i.d.as_str()).collect();
        assert_eq!(ds, items, "{name}: writer must copy the builder's d strings");
        // z ascending, layers in fixed order, every item inside its group.
        assert!(list.items.windows(2).all(|w| w[0].z < w[1].z && w[0].layer <= w[1].layer), "{name}");
        let size = list.size;
        for it in &list.items {
            assert!(it.group.is_some());
            let b = it.bbox;
            assert!(b.x0 > -2.0 && b.y0 > -2.0 && b.x1 < size.width + 2.0 && b.y1 < size.height + 2.0, "{name} {b:?}");
        }
        // The incremental builder yields the same list, whatever the budget.
        let o = opts();
        for budget in [1, 7, 1000, usize::MAX] {
            let mut b = DisplayListBuilder::new(&scene, &view, &style, &o).unwrap();
            let mut last = 0;
            let mut steps = 0;
            loop {
                let p = b.step(budget);
                assert!(p.done >= last && p.done <= p.total, "{name}: {p:?}");
                last = p.done;
                steps += 1;
                if p.is_finished() {
                    break;
                }
            }
            if budget == 1 {
                assert!(steps > list.items.len(), "{name}: budget 1 takes a step per item at least");
            }
            assert_eq!(b.finish().unwrap(), list, "{name} (budget {budget})");
        }
    }
}

/// Paths longer than a formatting slice are formatted and bounded across
/// steps exactly as in one go (a 40×39 plait is one Strand of 3 041 Crossings,
/// whose paths have thousands of elements).
#[test]
fn long_paths_step_identically() {
    let style = Style::default();
    let p = painted(&plait(40, 39));
    let t = trued(&plait(40, 39));
    for (scene, view) in [
        (&p, painted_view()),
        (&p, View::construction()),
        (&p, View::skeleton(UnderGap::Break)),
        (&t, View::xray()),
        (&t, true_view()),
    ] {
        let list = display_list(scene, &view, &style, &opts()).unwrap();
        let commands = |d: &str| d.chars().filter(|c| "MLQCZ".contains(*c)).count();
        let long = list.items.iter().any(|i| commands(&i.d) > 4096);
        assert!(long || matches!(view, View::Finished { mode: DrawMode::Painted }), "{view:?}: needs a long path");
        let o = opts();
        let mut b = DisplayListBuilder::new(scene, &view, &style, &o).unwrap();
        while !b.step(3).is_finished() {}
        assert_eq!(b.finish().unwrap(), list, "{view:?}");
        let svg = write_svg(&list, &o);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let ds: Vec<&str> = doc.descendants().filter_map(|n| n.attribute("d")).collect();
        assert_eq!(ds.len(), list.items.len());
    }
}

#[test]
fn deterministic_bytes() {
    let style = Style::default();
    for (name, scene, view) in matrix() {
        let a = to_svg(&scene, &view, &style, &opts()).unwrap();
        let b = to_svg(&scene, &view, &style, &opts()).unwrap();
        let c = to_svg(&scene.clone(), &view, &style, &opts()).unwrap();
        assert!(a == b && b == c, "{name}");
    }
}

#[test]
fn draw_mode_forcing() {
    let d = plait(2, 3);
    let style = Style::default();
    let p = painted(&d);
    let auto = display_list(&p, &View::finished(), &style, &opts()).unwrap();
    assert_eq!(auto.mode, DrawMode::Painted);
    assert!(auto.warnings.is_empty(), "{:?}", auto.warnings);
    // Transparent background: Auto → True silently, explicit Painted → True with a warning.
    let clear = SvgOptions { background: SvgBackground::Transparent, ..opts() };
    let l = display_list(&p, &View::finished(), &style, &clear).unwrap();
    assert_eq!(l.mode, DrawMode::True);
    assert!(l.warnings.is_empty());
    let l = display_list(&p, &painted_view(), &style, &clear).unwrap();
    assert_eq!(l.mode, DrawMode::True);
    assert!(matches!(&l.warnings[..], [knotwork_render::Warning::ModeForced { .. }]));
    assert!(!l.background_rect);
    // A True Scene, a fabrication Purpose and translucent colours force True too.
    let t = trued(&d);
    assert_eq!(display_list(&t, &View::finished(), &style, &opts()).unwrap().mode, DrawMode::True);
    let laser = scene_with(&d, &style, Purpose::Laser, None);
    assert_eq!(display_list(&laser, &View::finished(), &style, &opts()).unwrap().mode, DrawMode::True);
    let see_through = Style { colouring: knotwork_geom::Colouring::Single(Rgba(200, 0, 0, 128)), ..Style::default() };
    assert_eq!(display_list(&p, &View::finished(), &see_through, &opts()).unwrap().mode, DrawMode::True);
    // No halo is ever painted in True mode.
    let svg = to_svg(&p, &painted_view(), &style, &clear).unwrap();
    assert!(!svg.contains("pass-over-halo") && !svg.contains("id=\"background\""));
}

#[test]
fn painted_order_and_widths() {
    let scene = painted(&plait(2, 3));
    let style = Style::default();
    let list = display_list(&scene, &painted_view(), &style, &opts()).unwrap();
    let groups: Vec<&str> =
        list.groups.iter().filter(|g| g.kind == knotwork_render::GroupKind::Pass).map(|g| g.id.as_str()).collect();
    assert_eq!(groups, ["pass-kerb-1", "pass-body", "pass-over-halo", "pass-over-kerb-1", "pass-over-body"]);
    let (w, g, o) = (scene.width_mm, scene.gap_mm, scene.outline_mm.iter().sum::<f64>());
    let width_of = |id: &str| {
        let gi = list.groups.iter().position(|x| x.id == id).unwrap();
        list.items
            .iter()
            .find(|i| {
                i.group.as_deref() == Some(id) || {
                    list.groups
                        .iter()
                        .position(|x| Some(x.id.as_str()) == i.group.as_deref())
                        .is_some_and(|p| list.groups[p].parent == Some(gi))
                }
            })
            .unwrap()
            .paint
            .stroke_width
    };
    assert!((width_of("pass-kerb-1") - (w + 2.0 * o)).abs() < 1e-9);
    assert!((width_of("pass-body") - w).abs() < 1e-9);
    assert!((width_of("pass-over-halo") - (w + 2.0 * o + 2.0 * g)).abs() < 1e-9);
    assert!((width_of("pass-over-body") - w).abs() < 1e-9);

    // Stacked kerbs: outermost first, cumulative widths.
    let mut stacked = Style::default();
    let k = |mm: f64| knotwork_geom::Kerb {
        width: knotwork_geom::Quantity::mm(mm),
        colour: knotwork_geom::Paint::Colour(Rgba::BLACK),
    };
    stacked.stroke = StrokeStyle::Stacked { outlines: vec![k(0.2), k(0.3), k(0.4)] };
    let s = scene_with(&plait(2, 3), &stacked, Purpose::Screen, None);
    let list = display_list(&s, &painted_view(), &stacked, &opts()).unwrap();
    let ids: Vec<&str> = list.groups.iter().map(|g| g.id.as_str()).collect();
    let pos = |id: &str| ids.iter().position(|x| *x == id).unwrap();
    assert!(pos("pass-kerb-3") < pos("pass-kerb-2") && pos("pass-kerb-2") < pos("pass-kerb-1"));
    assert!(pos("pass-over-kerb-3") < pos("pass-over-kerb-1"));
    let halo = list.items.iter().find(|i| i.group.as_deref() == Some("pass-over-halo")).unwrap();
    assert!((halo.paint.stroke_width - (s.width_mm + 2.0 * 0.9 + 2.0 * s.gap_mm)).abs() < 1e-9);
}

#[test]
fn views_requiring_data() {
    let style = Style::default();
    let tri = painted(&triangle());
    let e = display_list(&tri, &View::construction(), &style, &opts()).unwrap_err();
    assert!(matches!(e, Error::ViewNotApplicable { view: "construction sheet", .. }));
    let e = display_list(&tri, &View::stencil_preview(), &style, &opts()).unwrap_err();
    assert!(matches!(e, Error::ViewNotApplicable { .. }));
    let mut empty = tri.clone();
    empty.items.retain(|i| i.role != Role::UnderHidden);
    let e = display_list(&empty, &View::xray(), &style, &opts()).unwrap_err();
    assert_eq!(e, Error::MissingRole { view: "x-ray", role: Role::UnderHidden });
    empty.items.clear();
    assert_eq!(display_list(&empty, &View::finished(), &style, &opts()).unwrap_err(), Error::EmptyScene);
}

#[test]
fn construction_sheet_is_greyscale() {
    let scene = painted(&breaks_5x7());
    let style = Style::default();
    let view = View::Construction { dots: true, breaks: true, bands: true, cell_lines: true, grey_k: 15 };
    let svg = to_svg(&scene, &view, &style, &opts()).unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    for n in doc.descendants() {
        for a in ["fill", "stroke"] {
            if let Some(v) = n.attribute(a).filter(|v| *v != "none") {
                assert!(v[1..3] == v[3..5] && v[3..5] == v[5..7], "not grey: {v}");
            }
        }
    }
    assert!(svg.contains("#d9d9d9"), "bands at 15 %K");
    let list = display_list(&scene, &view, &style, &opts()).unwrap();
    let c = scene.construction.as_ref().unwrap();
    let dots: Vec<_> = list.items.iter().filter(|i| i.group.as_deref() == Some("dots")).collect();
    assert_eq!(dots[0].d.matches('M').count(), c.primary_dots.len());
    assert_eq!(dots[1].d.matches('M').count(), c.secondary_dots.len());
    let bars = list.items.iter().find(|i| i.group.as_deref() == Some("breaks")).unwrap();
    let nbreaks = c.pivots.iter().filter(|p| p.brk != knotwork_core::Break::None).count();
    assert_eq!((bars.d.matches('M').count(), nbreaks), (7, 7));
    // Bands sit under the dots.
    let z = |g: &str| list.items.iter().find(|i| i.group.as_deref() == Some(g)).map(|i| i.z);
    let band_z = list.items.iter().filter(|i| i.role != Role::Mark).map(|i| i.z).max().unwrap();
    assert!(band_z < z("dots").unwrap());
    // Without bands only the dots and breaks remain.
    let dots_only = View::Construction { dots: true, breaks: true, bands: false, cell_lines: false, grey_k: 15 };
    let svg = to_svg(&scene, &dots_only, &style, &opts()).unwrap();
    assert!(ids_with(&svg, "strand-").is_empty() && svg.contains("id=\"dots\"") && svg.contains("id=\"breaks\""));
}

#[test]
fn xray_hidden_passes() {
    let d = plait(2, 3);
    let scene = trued(&d);
    let style = Style::default();
    let list = display_list(&scene, &View::xray(), &style, &opts()).unwrap();
    let hidden: Vec<_> = list.items.iter().filter(|i| i.role == Role::UnderHidden).collect();
    assert_eq!(hidden.len(), 1);
    let w = scene.width_mm;
    // A thin dashed hidden line in the kerb colour, not a stroke of the full
    // Width (that painted blocks over the over Ribbon).
    let o = scene.outline_mm[0];
    assert_eq!(hidden[0].paint.stroke_width, (0.5 * o).clamp(0.15, 0.35));
    assert_eq!(hidden[0].paint.stroke, Some(knotwork_render::Rgba::BLACK));
    assert_eq!(hidden[0].paint.dash.as_deref(), Some(&[0.25 * w, 0.15 * w][..]));
    // Three dashed lines per hidden stretch: the centreline and both edges.
    let subpaths = hidden[0].d.matches("M ").count();
    assert_eq!(subpaths % 3, 0);
    assert!(subpaths >= 3);
    assert!(hidden[0].z > list.items.iter().filter(|i| i.role == Role::RibbonBody).map(|i| i.z).max().unwrap());
    let svg = write_svg(&list, &opts());
    assert!(svg.contains("stroke-dasharray=\"0.75 0.45\""));
    let t = display_list(&scene, &View::XRay { hidden: Hidden::Translucent(0.35) }, &style, &opts()).unwrap();
    // A True Scene: the trimmed-away bodies filled see-through — the exact
    // complement of the visible parts, so the ends meet the cuts — and
    // nothing else (no kerbs: they ended off the cut and doubled the dashes).
    let bodies: Vec<_> = t.items.iter().filter(|i| i.role == Role::UnderHiddenBody).collect();
    assert_eq!(bodies.len(), scene.items.iter().filter(|i| i.role == Role::UnderHiddenBody).count());
    assert!(!bodies.is_empty());
    assert!(bodies.iter().all(|i| i.paint.fill.is_some_and(|c| c.3 == 89) && i.paint.stroke.is_none()));
    assert!(t.items.iter().all(|i| i.role != Role::UnderHidden));
    let svg = write_svg(&t, &opts());
    assert!(svg.contains("fill-opacity=\"0.349\"") && !svg.contains("stroke-opacity") && !svg.contains("dasharray"));
    // Both: the translucent Ribbon under the dashed lines.
    let b = display_list(&scene, &View::XRay { hidden: Hidden::Both(0.35) }, &style, &opts()).unwrap();
    let both: Vec<_> = b.items.iter().filter(|i| i.role == Role::UnderHidden).collect();
    assert_eq!(both.len(), 1);
    assert!(both[0].paint.dash.is_some());
    assert!(b.items.iter().filter(|i| i.role == Role::UnderHiddenBody).all(|i| i.z <= both[0].z));
    // X-ray also works on a Painted Scene (stroked runs instead of bodies):
    // the hidden centreline stroked at the Width stands in for the bodies.
    assert!(display_list(&painted(&d), &View::xray(), &style, &opts()).is_ok());
    let pt = display_list(&painted(&d), &View::XRay { hidden: Hidden::Translucent(0.35) }, &style, &opts()).unwrap();
    let ph: Vec<_> = pt.items.iter().filter(|i| i.role == Role::UnderHidden).collect();
    assert_eq!(ph.len(), 1);
    assert_eq!(ph[0].paint.stroke_width, w);
    assert!(pt.items.iter().all(|i| i.role != Role::UnderHiddenBody));
}

#[test]
fn size_budgets_20x20() {
    let d = plait(20, 20);
    let style = Style::default();
    let p = painted(&d);
    let t = trued(&d);
    let painted_svg = to_svg(&p, &painted_view(), &style, &opts()).unwrap();
    let true_svg = to_svg(&t, &true_view(), &style, &opts()).unwrap();
    let skel = to_svg(&p, &View::skeleton(UnderGap::None), &style, &opts()).unwrap();
    eprintln!("20x20 sizes: painted {} B, true {} B, skeleton {} B", painted_svg.len(), true_svg.len(), skel.len());
    assert!(painted_svg.len() < 200_000, "painted {}", painted_svg.len());
    assert!(true_svg.len() < 400_000, "true {}", true_svg.len());
    assert!(skel.len() < 40_000, "skeleton {}", skel.len());
    // DisplayList memory stays within 3× the SVG (d strings dominate).
    let list = display_list(&p, &painted_view(), &style, &opts()).unwrap();
    let d_bytes: usize = list.items.iter().map(|i| i.d.len()).sum();
    assert!(d_bytes < painted_svg.len());
}

fn lightburn() -> LayerColourMap {
    let mut m = LayerColourMap::default();
    m.entries.insert(
        Layer::Strands,
        LayerPaint { label: "C00 Cut".into(), stroke: Some(Rgb(0, 0, 0)), stroke_width_mm: 0.1, fill: None },
    );
    m.entries.insert(
        Layer::Preview,
        LayerPaint { label: "C01 Engrave".into(), stroke: Some(Rgb(0, 0, 255)), stroke_width_mm: 0.1, fill: None },
    );
    m
}

const FORBIDDEN_ELEMENTS: [&str; 12] = [
    "use",
    "defs",
    "clipPath",
    "mask",
    "pattern",
    "text",
    "image",
    "style",
    "linearGradient",
    "radialGradient",
    "filter",
    "foreignObject",
];
const FORBIDDEN_ATTRS: [&str; 7] =
    ["transform", "opacity", "fill-opacity", "stroke-opacity", "class", "style", "stroke-dasharray"];

fn assert_fab_clean(svg: &str, map: &LayerColourMap) {
    let doc = roxmltree::Document::parse(svg).unwrap();
    for n in doc.descendants().filter(|n| n.is_element()) {
        assert!(!FORBIDDEN_ELEMENTS.contains(&n.tag_name().name()), "forbidden <{}>", n.tag_name().name());
        for a in n.attributes() {
            assert!(!FORBIDDEN_ATTRS.contains(&a.name()), "forbidden attribute {}", a.name());
        }
        if n.has_tag_name("path") {
            // The layer group with the map's paint is an ancestor; the stroke resolves to it.
            let layer = n.ancestors().find(|a| a.attribute("id").is_some_and(|id| id.starts_with("layer-"))).unwrap();
            let label = layer.attribute(("http://www.inkscape.org/namespaces/inkscape", "label")).unwrap();
            let lp = map.entries.values().find(|e| e.label == label).unwrap();
            let stroke = n.ancestors().find_map(|a| a.attribute("stroke")).unwrap();
            let s = lp.stroke.unwrap();
            assert_eq!(stroke, format!("#{:02x}{:02x}{:02x}", s.0, s.1, s.2));
            let sw = n.ancestors().find_map(|a| a.attribute("stroke-width")).unwrap();
            assert_eq!(sw, "0.1");
        }
    }
    assert!(!svg.contains("xml:lang") && !svg.contains("id=\"background\""));
}

#[test]
fn fabrication_mode() {
    let style = Style::default();
    let map = lightburn();
    let fab = SvgOptions { fabrication: true, layer_colours: Some(map.clone()), lang: Some("en".into()), ..opts() };
    for (name, d) in fixtures() {
        for scene in [scene_with(&d, &style, Purpose::Laser, None), painted(&d)] {
            for view in [View::finished(), painted_view(), View::xray(), View::skeleton(UnderGap::Break)] {
                let svg = to_svg(&scene, &view, &style, &fab).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_fab_clean(&svg, &map);
                assert!(svg.contains("<title>"), "a11y stays in fabrication mode");
            }
        }
    }
    // A present layer without an entry is an error.
    let scene = scene_with(&plait(2, 3), &style, Purpose::Laser, None);
    let mut partial = lightburn();
    partial.entries.remove(&Layer::Strands);
    let o = SvgOptions { fabrication: true, layer_colours: Some(partial), ..opts() };
    assert_eq!(to_svg(&scene, &View::finished(), &style, &o).unwrap_err(), Error::MissingLayerColour(Layer::Strands));
    let o = SvgOptions { fabrication: true, layer_colours: None, ..opts() };
    assert_eq!(to_svg(&scene, &View::finished(), &style, &o).unwrap_err(), Error::MissingLayerColour(Layer::Strands));
    // Explicit Painted is forced to True.
    let l = display_list(&painted(&plait(2, 3)), &painted_view(), &style, &fab).unwrap();
    assert_eq!(l.mode, DrawMode::True);
}

/// A synthetic stencil Scene: a Frame, one window per body piece and an Island.
fn stencil_scene() -> Scene {
    let style = Style::default();
    let mut s = scene_with(&plait(2, 2), &style, Purpose::CutStencil, Some(GeometryMode::True));
    let frame = s.bounds.inflate(5.0, 5.0);
    let mut extra = vec![SceneItem {
        path: frame.to_path(0.1),
        role: Role::Frame,
        layer: Layer::Cut,
        prov: Provenance::default(),
        z: 0,
    }];
    for it in s.items.iter().filter(|i| i.role == Role::RibbonBody) {
        extra.push(SceneItem { role: Role::Window, layer: Layer::Cut, z: 1, ..it.clone() });
    }
    let island: BezPath = Rect::new(9.0, 9.0, 11.0, 11.0).to_path(0.1);
    extra.push(SceneItem { path: island, role: Role::Island, layer: Layer::Cut, prov: Provenance::default(), z: 2 });
    let mut bridge = BezPath::new();
    bridge.move_to((4.0, 4.0));
    bridge.line_to((6.0, 6.0));
    extra.push(SceneItem {
        path: bridge,
        role: Role::Bridge,
        layer: Layer::Cut,
        prov: Provenance { crossing: Some(0), pass: Some(PassKind::Under), ..Default::default() },
        z: 3,
    });
    let bridge_idx = s.items.len() + extra.len() - 1;
    s.bridges.push(knotwork_geom::BridgeMetric {
        crossing: 0,
        min_width_mm: 0.8,
        length_mm: 2.0,
        polygon_idx: bridge_idx,
    });
    s.items.extend(extra);
    s.frame = Some(frame);
    s
}

#[test]
fn stencil_preview() {
    let s = stencil_scene();
    let style = Style::default();
    let view = View::StencilPreview {
        material: Rgb(0xd9, 0xd2, 0xc5),
        paper: Some(Rgb::WHITE),
        highlight_islands: true,
        highlight_bridges: true,
        min_bridge_mm: Some(1.5),
    };
    let list = display_list(&s, &view, &style, &opts()).unwrap();
    let svg = write_svg(&list, &opts());
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let material = doc.descendants().find(|n| n.attribute("id") == Some("material")).unwrap();
    let rule = material.ancestors().find_map(|a| a.attribute("fill-rule")).unwrap();
    assert_eq!(rule, "evenodd");
    assert_eq!(ids_with(&svg, "island-"), ["island-0"]);
    assert!(svg.contains("fill=\"#e03a3a\"") && svg.contains("fill-opacity=\"0.6\""));
    assert!(svg.contains("stroke-dasharray=\"1 0.6\""), "narrow bridge highlighted");
    let island_at = knotwork_geom::kurbo::Point::new(10.0, 10.0) + list.offset;
    assert_eq!(knotwork_render::hit_test(&list, island_at, 0.0), Some(knotwork_render::HitTarget::Island(0)));
    // Fabrication mode keeps evenodd and drops the forbidden paint.
    let fab = SvgOptions { fabrication: true, layer_colours: Some(lightburn()), ..opts() };
    let svg = to_svg(&s, &view, &style, &fab).unwrap();
    assert_fab_clean(&svg, &lightburn());
    assert!(svg.contains("fill-rule=\"evenodd\""));
}
