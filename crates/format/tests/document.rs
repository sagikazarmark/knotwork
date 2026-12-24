//! S4: Document parse/write round trips, unknown-field preservation, versions and limits.

use std::collections::{BTreeMap, BTreeSet};

use knotwork_core::{
    Border, Break, Cell, DartRef, Design, EdgeEnd, EdgeRef, EdgeState, FreeEdge, FreeEdgeId, FreeSource, FreeVertex,
    FreeVertexId, GridSource, Half, Hand, Pivot, SideSet, StitchParams, StrandFingerprint, StrandOverride, Termination,
    TerminationKind, WeaveMode,
};
use knotwork_format::{Document, Error, Layout, Notice, canonical_crc32, parse, write};
use knotwork_geom::{
    AlParams, BiarcParams, Colouring, ConstructionStyle, CurveFamily, Cusp, Deformation, Ease, Envelope, FlowField,
    Kerb, MetaOffset, Paint, Palette, Quantity, Rgb, Rgba, StrokeStyle, Style, Swell, Taper, TbParams, Unit,
    VariableWidth, WidthProfile, WidthStop,
};
use knotwork_geom::{Bevel, Depth, Effects, FillPattern, Ornament, PatternKind, Ring};
use proptest::prelude::*;
use serde_json::{Value, json};

fn plait(cols: u32, rows: u32) -> Document {
    Document::new(Design::grid(GridSource::new(cols, rows)), Style::default())
}

fn round_trip(doc: &Document) -> Document {
    for layout in [Layout::Pretty, Layout::Canonical] {
        let bytes = write(doc, layout).unwrap();
        let back = parse(&bytes).unwrap().document;
        assert_eq!(write(&back, layout).unwrap(), bytes, "write(parse(write(d))) != write(d)");
    }
    parse(&write(doc, Layout::Pretty).unwrap()).unwrap().document
}

fn edit(doc: &Document, f: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut v = knotwork_format::to_value(doc).unwrap();
    f(&mut v);
    serde_json::to_vec(&v).unwrap()
}

// ───────────────────────────── generators ─────────────────────────────

/// A value with at most 3 decimals (survives the 6-decimal rounding exactly).
fn milli(lo: i32, hi: i32) -> impl Strategy<Value = f64> {
    (lo..=hi).prop_map(|v| f64::from(v) / 1000.0)
}

fn rgba() -> impl Strategy<Value = Rgba> {
    (any::<u8>(), any::<u8>(), any::<u8>(), prop_oneof![Just(255u8), any::<u8>()])
        .prop_map(|(r, g, b, a)| Rgba(r, g, b, a))
}

fn unit() -> impl Strategy<Value = Unit> {
    prop_oneof![
        Just(Unit::Mm),
        Just(Unit::In),
        Just(Unit::Pt),
        (1..=1200i32).prop_map(|d| Unit::Px { dpi: f64::from(d) }),
        Just(Unit::CellRatio),
        Just(Unit::WidthRatio),
        Just(Unit::Stitch),
    ]
}

fn quantity() -> impl Strategy<Value = Quantity> {
    (milli(-50_000, 50_000), unit()).prop_map(|(value, unit)| Quantity { value, unit })
}

fn kerb() -> impl Strategy<Value = Kerb> {
    let paint = prop_oneof![rgba().prop_map(Paint::Colour), Just(Paint::Background), Just(Paint::Strand)];
    (quantity(), paint).prop_map(|(width, colour)| Kerb { width, colour })
}

fn fingerprint() -> impl Strategy<Value = StrandFingerprint> {
    (0..500u32, any::<u64>()).prop_map(|(crossings, hash)| StrandFingerprint { crossings, hash })
}

fn effects() -> impl Strategy<Value = Effects> {
    let pattern = || {
        (0..4u8, 0..4u8, milli(1, 5000), milli(1, 1000), rgba()).prop_map(|(k, a, s, w, ink)| FillPattern {
            kind: [PatternKind::Hatch, PatternKind::CrossHatch, PatternKind::Dots, PatternKind::Checker][k as usize],
            angle_deg: 45.0 * f64::from(a),
            spacing: Quantity::mm(s),
            weight: Quantity::width(w),
            ink,
        })
    };
    (
        proptest::option::of(pattern()),
        proptest::option::of(pattern()),
        proptest::option::of((milli(0, 1000), 1..=8u8).prop_map(|(depth, steps)| Bevel { depth, steps })),
        proptest::option::of((milli(0, 1000), milli(0, 1000), 1..=8u8).prop_map(|(shadow, highlight, levels)| Depth {
            shadow,
            highlight,
            levels,
        })),
    )
        .prop_map(|(ribbon_pattern, region_pattern, bevel, depth)| Effects {
            ribbon_pattern,
            region_pattern,
            bevel,
            depth,
        })
}

fn ornament() -> impl Strategy<Value = Option<Ornament>> {
    let positive = || (milli(1, 50_000), unit()).prop_map(|(value, unit)| Quantity { value, unit });
    let ring = (proptest::option::of(positive()), positive(), proptest::option::of(rgba()))
        .prop_map(|(radius, width, colour)| Ornament::Ring(Ring { radius, width, colour }));
    proptest::option::of(ring)
}

fn deformation() -> impl Strategy<Value = Option<Deformation>> {
    fn p() -> impl Strategy<Value = [f64; 2]> {
        (milli(-500, 1500), milli(-500, 1500)).prop_map(|(a, b)| [a, b])
    }
    let env = (proptest::array::uniform4(p()), proptest::array::uniform4(proptest::array::uniform2(p()))).prop_map(
        |(corners, [top, right, bottom, left])| Deformation::Envelope(Envelope { corners, top, right, bottom, left }),
    );
    let arc = milli(-300_000, 300_000).prop_map(|bend_deg| Deformation::Arc { bend_deg });
    let flow = (2u32..5, 2u32..5)
        .prop_flat_map(|(c, r)| (Just(c), Just(r), proptest::collection::vec(p(), (c * r) as usize)))
        .prop_map(|(cols, rows, displacement_mm)| Deformation::Flow(FlowField { cols, rows, displacement_mm }));
    proptest::option::of(prop_oneof![env, arc, flow])
}

fn variable_width() -> impl Strategy<Value = VariableWidth> {
    let ease = prop_oneof![Just(Ease::Linear), Just(Ease::Smooth)];
    let taper =
        (milli(0, 50_000), milli(50, 1000), ease.clone(), any::<bool>()).prop_map(|(l, tip, ease, run_offs)| Taper {
            length: Quantity { value: l, unit: Unit::CellRatio },
            tip,
            ease,
            run_offs,
        });
    let swell = milli(-600, 600).prop_map(|amount| Swell { amount });
    let profile =
        (proptest::collection::vec((milli(0, 1000), milli(50, 3000)), 0..4), ease).prop_map(|(mut s, ease)| {
            s.sort_by(|a, b| a.0.total_cmp(&b.0));
            WidthProfile { stops: s.into_iter().map(|(t, factor)| WidthStop { t, factor }).collect(), ease }
        });
    let strands = proptest::collection::btree_map(
        (1u32..20, any::<u64>()).prop_map(|(c, h)| format!("{c}:{h:016x}")),
        profile,
        0..3,
    );
    (proptest::option::of(taper), proptest::option::of(swell), strands)
        .prop_map(|(taper, swell, strands)| VariableWidth { taper, swell, strands })
}

fn style() -> impl Strategy<Value = Style> {
    let family = prop_oneof![
        Just(None),
        (
            milli(5000, 15000),
            any::<bool>(),
            milli(0, 1000),
            prop_oneof![
                Just(MetaOffset::Auto),
                milli(0, 9000).prop_map(MetaOffset::Mm),
                milli(0, 450).prop_map(MetaOffset::Ratio)
            ]
        )
            .prop_map(|(user_scale, blend, blend_weight, meta_offset)| Some(CurveFamily::TangentBezier(
                TbParams { user_scale, blend, blend_weight, meta_offset }
            ))),
        (quantity(), any::<bool>()).prop_map(|(turn_radius, pointed_corners)| Some(CurveFamily::ArcLine(AlParams {
            turn_radius,
            pointed_corners
        }))),
        prop_oneof![
            Just(MetaOffset::Auto),
            milli(0, 9000).prop_map(MetaOffset::Mm),
            milli(0, 450).prop_map(MetaOffset::Ratio)
        ]
        .prop_map(|meta_offset| Some(CurveFamily::Biarc(BiarcParams { meta_offset }))),
    ];
    let cusp = prop_oneof![
        Just(Cusp::Pointed),
        Just(Cusp::Ogee),
        quantity().prop_map(|r| Cusp::Round { r }),
        (1..=12u8).prop_map(|n| Cusp::Polygonal { n }),
    ];
    let stroke = prop_oneof![
        proptest::option::of(kerb()).prop_map(|outline| StrokeStyle::Ribbon { outline }),
        (kerb(), proptest::option::of(kerb()))
            .prop_map(|(kerb, separator)| StrokeStyle::DoubleLine { kerb, separator }),
        proptest::collection::vec(kerb(), 0..=4).prop_map(|outlines| StrokeStyle::Stacked { outlines }),
        milli(1, 5000).prop_map(|width_mm| StrokeStyle::Centreline { width_mm }),
    ];
    let fp_map = || proptest::collection::btree_map(fingerprint().prop_map(|f| f.to_string()), rgba(), 0..4);
    let colouring = prop_oneof![
        rgba().prop_map(Colouring::Single),
        fp_map().prop_map(|overrides| Colouring::PerStrand { overrides }),
        Just(Colouring::PerBraid),
        (rgba(), rgba(), rgba()).prop_map(|(a, b, strands)| Colouring::Region { a, b, strands }),
        (fp_map(), rgba()).prop_map(|(map, fallback)| Colouring::Custom { map, fallback }),
    ];
    let palette = prop_oneof![
        Just(Palette::OkabeIto),
        Just(Palette::TolBright),
        Just(Palette::HighContrast),
        Just(Palette::Greys),
        proptest::collection::vec((any::<u8>(), any::<u8>(), any::<u8>()).prop_map(|(r, g, b)| Rgb(r, g, b)), 0..6)
            .prop_map(Palette::Custom),
    ];
    let construction = (0..=100u8, any::<[bool; 4]>()).prop_map(|(grey_k, b)| ConstructionStyle {
        grey_k,
        dots: b[0],
        breaks: b[1],
        bands: b[2],
        cell_lines: b[3],
    });
    // Boxed in groups: one flat tuple of every strategy overflows the debug stack.
    let shape =
        (family, quantity(), quantity(), quantity(), cusp, milli(30_000, 60_000), milli(0, 1000), any::<bool>())
            .boxed();
    let look = (colouring, stroke, palette, proptest::option::of(rgba()), construction).boxed();
    let art = (variable_width(), deformation(), effects(), ornament()).boxed();
    (shape, look, art).prop_map(
        |(
            (family, width, gap, cell, cusp, crossing_angle_deg, slide, sharpen_corners),
            (colouring, stroke, palette, background, construction),
            (variable_width, deformation, effects, ornament),
        )| {
            Style {
                family,
                width,
                gap,
                cell,
                cusp,
                crossing_angle_deg,
                slide,
                sharpen_corners,
                colouring,
                stroke,
                palette,
                background,
                construction,
                variable_width,
                deformation,
                effects,
                ornament,
            }
        },
    )
}

fn dart(p: Pivot) -> impl Strategy<Value = DartRef> {
    (any::<bool>(), any::<bool>()).prop_map(move |(a, l)| DartRef {
        edge: EdgeRef::Pivot(p),
        end: if a { EdgeEnd::A } else { EdgeEnd::B },
        hand: if l { Hand::Left } else { Hand::Right },
    })
}

/// A random Grid Design: size, Masks, Breaks on live Pivots, border, flags, Flips,
/// Terminations and strand overrides (not necessarily weavable — the Document does
/// not care).
fn grid_design() -> impl Strategy<Value = Design> {
    (1..=24u32, 1..=48u32, any::<u64>(), 0..16u8, any::<bool>(), 0..3u8)
        .prop_flat_map(|(cols, half_rows, seed, border, flip, weave)| {
            let rows = Half(half_rows);
            let cells = cols * rows.ceil();
            let masks = proptest::collection::btree_set(0..cells, 0..(cells as usize / 3 + 1));
            (Just((cols, rows, seed, border, flip, weave)), masks, proptest::collection::vec(any::<u8>(), 64))
        })
        .prop_flat_map(|((cols, rows, _seed, border, flip, weave), masks, picks)| {
            let mut g = GridSource::with_rows(cols, rows);
            g.border = if border == 0 { Border::Closed } else { Border::Open { sides: SideSet(border & 15) } };
            if border == 3 {
                g.stitch = Some(StitchParams { cell_stitches: 6, width_stitches: 2, gap_stitches: 1 });
            }
            for m in masks {
                g.masks.insert(Cell::new(m % cols, m / cols));
            }
            let pivots: Vec<Pivot> = g.user_pivots().collect();
            for (i, p) in pivots.iter().enumerate() {
                match picks[i % picks.len()].wrapping_add(i as u8) % 5 {
                    0 => {
                        g.breaks.insert(*p, Break::Horizontal);
                    }
                    1 => {
                        g.breaks.insert(*p, Break::Vertical);
                    }
                    _ => {}
                }
            }
            let flip_pivots: BTreeSet<EdgeRef> = pivots
                .iter()
                .enumerate()
                .filter(|(i, _)| picks[(i * 7) % 64] < 30)
                .map(|(_, p)| EdgeRef::Pivot(*p))
                .collect();
            let term_at: Vec<Pivot> = pivots.iter().copied().take(3).collect();
            let terms = term_at.into_iter().map(dart).collect::<Vec<_>>();
            let kinds = proptest::collection::vec(0..4u8, terms.len());
            let overrides =
                proptest::collection::btree_map(fingerprint(), proptest::option::of(any::<[u8; 4]>()), 0..3);
            (Just((g, flip, weave, flip_pivots)), terms, kinds, overrides)
        })
        .prop_map(|((g, flip, weave, flips), darts, kinds, overrides)| {
            let mut d = Design::grid(g);
            d.global_flip = flip;
            d.weave = match weave {
                0 => WeaveMode::Plain,
                1 => WeaveMode::Free,
                _ => WeaveMode::Twill { over: 2, under: 2 },
            };
            d.flips = flips;
            let mut terms: BTreeMap<DartRef, TerminationKind> = BTreeMap::new();
            for (at, k) in darts.into_iter().zip(kinds) {
                let kind = match k {
                    0 => TerminationKind::Point,
                    1 => TerminationKind::Loop,
                    2 => TerminationKind::Merge { with: at },
                    _ => TerminationKind::Zoomorph { glyph: "knot.heads.hound".into() },
                };
                terms.insert(at, kind);
            }
            d.terminations = terms.into_iter().map(|(at, kind)| Termination { at, kind }).collect();
            d.strand_overrides = overrides.into_iter().map(|(k, colour)| (k, StrandOverride { colour })).collect();
            d
        })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..ProptestConfig::default() })]

    #[test]
    fn grid_documents_round_trip(design in grid_design(), style in style()) {
        let doc = Document::new(design, style);
        let back = round_trip(&doc);
        prop_assert_eq!(&back, &doc);
        #[cfg(feature = "schemars")]
        {
            let v = knotwork_format::to_value(&doc).unwrap();
            let issues = knotwork_format::schema::validate_against_schema(&v);
            prop_assert!(issues.is_empty(), "{:#?}", issues);
        }
    }
}

// ───────────────────────────── targeted ─────────────────────────────

#[test]
fn free_graph_round_trips() {
    let mut f = FreeSource::new();
    f.vertices.insert(FreeVertexId(0), FreeVertex { pos: [0.0, 0.0], pinned: false });
    f.vertices.insert(FreeVertexId(3), FreeVertex { pos: [20.5, -7.125], pinned: true });
    f.vertices.insert(FreeVertexId(10), FreeVertex { pos: [1e-9, 123_456.789], pinned: false });
    f.edges
        .insert(FreeEdgeId(0), FreeEdge { a: FreeVertexId(0), b: FreeVertexId(3), state: EdgeState::Cross, bend: 0 });
    f.edges.insert(FreeEdgeId(1), FreeEdge { a: FreeVertexId(3), b: FreeVertexId(0), state: EdgeState::Flip, bend: 1 });
    f.edges.insert(
        FreeEdgeId(7),
        FreeEdge { a: FreeVertexId(10), b: FreeVertexId(10), state: EdgeState::WallAlong, bend: -1 },
    );
    f.edges.insert(
        FreeEdgeId(8),
        FreeEdge { a: FreeVertexId(0), b: FreeVertexId(10), state: EdgeState::WallAcross, bend: 0 },
    );
    let mut d = Design::free(f);
    d.flips.insert(EdgeRef::Free(FreeEdgeId(7)));
    d.terminations.push(Termination {
        at: DartRef { edge: EdgeRef::Free(FreeEdgeId(8)), end: EdgeEnd::B, hand: Hand::Right },
        kind: TerminationKind::Loop,
    });
    let doc = Document::new(d, Style::default());
    let back = round_trip(&doc);
    // 1e-9 rounds to 0 at 6 decimals.
    let mut expected = doc.clone();
    if let knotwork_core::Source::Free(f) = &mut expected.design.source {
        f.vertices.get_mut(&FreeVertexId(10)).unwrap().pos[0] = 0.0;
    }
    assert_eq!(back, expected);
    let text = String::from_utf8(write(&doc, Layout::Pretty).unwrap()).unwrap();
    assert!(text.contains("\"id\": \"v10\""));
    assert!(text.contains("\"pinned\": true"));
    assert!(text.contains("\"bend\": -1"));
    assert!(text.contains("\"state\": \"wall_across\""));
    assert!(text.contains("\"at\": \"e7\""));
}

#[test]
fn layout_and_key_order() {
    let mut doc = plait(8, 8);
    for (x, y, b) in [(5, 4, Break::Horizontal), (4, 5, Break::Vertical), (3, 2, Break::Vertical)] {
        doc.design.set_break(Pivot::new(x, y), b).unwrap();
    }
    for c in [(2, 2), (3, 2), (2, 3), (3, 3), (7, 7)] {
        doc.design.set_mask(Cell::new(c.0, c.1), true).unwrap();
    }
    let text = String::from_utf8(write(&doc, Layout::Pretty).unwrap()).unwrap();
    assert!(text.starts_with("{\n  \"format\": \"knot\",\n  \"format_version\": \"1.0.0\",\n  \"design\": {"));
    assert!(text.ends_with("}\n") && !text.ends_with("}\n\n"));
    // Breaks next to masked cells are kept (inactive), sorted by (y, x).
    assert!(
        text.contains(
            "      \"breaks\": [\n        [3, 2, \"v\"],\n        [5, 4, \"h\"],\n        [4, 5, \"v\"]\n      ],"
        ),
        "{text}"
    );
    assert!(text.contains("      \"masks\": [\n        [2, 2, 2, 2],\n        [7, 7, 1, 1]\n      ]"), "{text}");
    let d = text.find("\"design\"").unwrap();
    let s = text.find("\"style\"").unwrap();
    assert!(d < s, "design precedes style");
    let canon = write(&doc, Layout::Canonical).unwrap();
    assert!(!canon.iter().any(|b| b.is_ascii_whitespace()));
    assert_eq!(canonical_crc32(&doc).unwrap(), crc32fast::hash(&canon));
}

#[test]
fn half_rows_are_numbers() {
    let doc = Document::new(Design::grid(GridSource::with_rows(3, Half::half_more(2))), Style::default());
    let text = String::from_utf8(write(&doc, Layout::Canonical).unwrap()).unwrap();
    assert!(text.contains("\"rows\":2.5"));
    assert_eq!(round_trip(&doc), doc);
}

#[test]
fn mask_rectangles() {
    let set = |cells: &[(u32, u32)]| cells.iter().map(|(c, r)| Cell::new(*c, *r)).collect::<BTreeSet<_>>();
    // L-shape: two rows of 3, then a column of 1.
    let m = set(&[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (0, 2), (0, 3)]);
    assert_eq!(knotwork_format::mask_rects(&m), vec![[0, 0, 3, 2], [0, 2, 1, 2]]);
    // A frame's hole.
    let mut hole = BTreeSet::new();
    for r in 2..6 {
        for c in 2..6 {
            hole.insert(Cell::new(c, r));
        }
    }
    assert_eq!(knotwork_format::mask_rects(&hole), vec![[2, 2, 4, 4]]);
    // Non-adjacent rows never merge.
    assert_eq!(knotwork_format::mask_rects(&set(&[(1, 0), (1, 2)])), vec![[1, 0, 1, 1], [1, 2, 1, 1]]);
}

#[test]
fn unknown_fields_survive_at_every_level() {
    let mut doc = Document::new(
        Design::free(FreeSource::polygon(3, 10.0)),
        Style {
            stroke: StrokeStyle::Stacked {
                outlines: vec![Kerb { width: Quantity::mm(0.2), colour: Paint::Strand }; 2],
            },
            ..Style::default()
        },
    );
    doc.design.flips.insert(EdgeRef::Free(FreeEdgeId(1)));
    doc.design
        .strand_overrides
        .insert(StrandFingerprint { crossings: 3, hash: 0xabc }, StrandOverride { colour: Some([1, 2, 3, 255]) });
    doc.design.terminations.push(Termination {
        at: DartRef { edge: EdgeRef::Free(FreeEdgeId(2)), end: EdgeEnd::A, hand: Hand::Left },
        kind: TerminationKind::Merge {
            with: DartRef { edge: EdgeRef::Free(FreeEdgeId(0)), end: EdgeEnd::B, hand: Hand::Left },
        },
    });
    let bytes = edit(&doc, |v| {
        v["x_top"] = json!(1);
        v["zz_future"] = json!({"b": 1, "a": 2});
        v["design"]["x_d"] = json!(true);
        v["design"]["source"]["x_s"] = json!(2);
        v["design"]["source"]["vertices"][1]["x_v"] = json!("v1");
        v["design"]["source"]["edges"][2]["x_e"] = json!("e2");
        v["design"]["overrides"]["edges"][0]["x_o"] = json!(3);
        v["design"]["overrides"]["strands"][0]["x_st"] = json!(4);
        v["design"]["overrides"]["vertices"] = json!([{ "at": "v0", "cusp": "round" }]);
        v["design"]["terminations"][0]["x_t"] = json!(5);
        v["design"]["terminations"][0]["at"]["x_at"] = json!(6);
        v["design"]["terminations"][0]["with"]["x_with"] = json!(7);
        v["design"]["terminations"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "id": "t9", "kind": "tassel", "at": "somewhere", "colour": "red" }));
        v["design"]["capsules"] = json!([{ "id": "c2", "ref": "acme.b" }, { "id": "c1", "ref": "acme.a" }]);
        v["style"]["stroke"]["outlines"][1]["x_k"] = json!(8);
        v["style"]["stroke"]["outlines"][1]["width"]["x_q"] = json!(9);
        v["style"]["cusp"] = json!({ "kind": "scalloped", "depth": 2 });
        v["style"]["colouring"] = json!({ "kind": "gradient", "stops": ["#000000", "#ffffff"] });
        v["style"]["palette"] = json!({ "ref": "acme.sunset", "x_p": 1 });
        v["style"]["construction"]["x_c"] = json!(10);
        v["view"] = json!({ "kind": "hologram", "camera": { "centre": [1, 2], "zoom": 1.5, "x_cam": 11 },
                            "show": { "rulers": true, "grid": false } });
        v["editor"] = json!({ "symmetry": "mirror_4", "x_ed": 12 });
        v["meta"] = json!({ "title": "T", "tags": ["a"], "x_m": 13 });
    });
    let parsed = parse(&bytes).unwrap();
    let doc2 = parsed.document;
    let kinds: Vec<(&str, &str)> = parsed
        .notices
        .iter()
        .filter_map(|n| match n {
            Notice::UnknownKind { path, kind } => Some((path.as_str(), kind.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("/design/terminations#t9", "tassel"),
            ("/design/capsules", "capsule"),
            ("/style/cusp", "scalloped"),
            ("/style/colouring", "gradient"),
            ("/style/palette", "acme.sunset"),
        ]
    );
    assert!(matches!(doc2.design(), Err(Error::Unbuildable { .. })));
    // Every unknown key and kind is re-emitted.
    let out: Value = serde_json::from_slice(&write(&doc2, Layout::Pretty).unwrap()).unwrap();
    let orig: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(out["x_top"], orig["x_top"]);
    assert_eq!(out["zz_future"], orig["zz_future"]);
    assert_eq!(out["design"]["x_d"], json!(true));
    assert_eq!(out["design"]["source"]["x_s"], json!(2));
    assert_eq!(out["design"]["source"]["vertices"][1]["x_v"], json!("v1"));
    assert_eq!(out["design"]["source"]["edges"][2]["x_e"], json!("e2"));
    assert_eq!(out["design"]["overrides"], orig["design"]["overrides"]);
    let terms = out["design"]["terminations"].as_array().unwrap();
    assert_eq!(terms.len(), 2);
    assert_eq!(terms[0]["x_t"], json!(5));
    assert_eq!(terms[0]["at"]["x_at"], json!(6));
    assert_eq!(terms[0]["with"]["x_with"], json!(7));
    assert_eq!(terms[1], orig["design"]["terminations"][1]);
    assert_eq!(out["design"]["capsules"][0]["id"], json!("c1"), "capsules sorted by id");
    assert_eq!(out["style"]["stroke"], orig["style"]["stroke"]);
    for k in ["cusp", "colouring", "palette", "construction"] {
        assert_eq!(out["style"][k], orig["style"][k], "{k}");
    }
    assert_eq!(out["view"]["kind"], json!("hologram"));
    assert_eq!(out["view"]["camera"], orig["view"]["camera"]);
    assert_eq!(out["editor"], orig["editor"]);
    assert_eq!(out["meta"], orig["meta"]);
    // Unknown keys come after known ones, sorted bytewise.
    let top: Vec<&String> = out.as_object().unwrap().keys().collect();
    assert_eq!(&top[top.len() - 2..], ["x_top", "zz_future"]);
    // And the whole thing is a fixed point.
    let again = write(&parse(&write(&doc2, Layout::Pretty).unwrap()).unwrap().document, Layout::Pretty).unwrap();
    assert_eq!(again, write(&doc2, Layout::Pretty).unwrap());
    // Clearing an unknown member lets the in-memory value through again.
    let mut doc3 = doc2.clone();
    doc3.ext.clear_unknown("/style/cusp");
    doc3.style.cusp = Cusp::Ogee;
    let out: Value = serde_json::from_slice(&write(&doc3, Layout::Canonical).unwrap()).unwrap();
    assert_eq!(out["style"]["cusp"], json!("ogee"));
}

#[test]
fn versions() {
    let doc = plait(2, 3);
    let newer_major = edit(&doc, |v| v["format_version"] = json!("2.1.0"));
    match parse(&newer_major) {
        Err(Error::UnsupportedMajor { found, supported }) => {
            assert_eq!(found.to_string(), "2.1.0");
            assert_eq!(supported, knotwork_format::FORMAT_VERSION);
        }
        other => panic!("{other:?}"),
    }
    let newer_minor = edit(&doc, |v| v["format_version"] = json!("1.7.2"));
    let p = parse(&newer_minor).unwrap();
    assert!(matches!(&p.notices[..], [Notice::NewerMinor { .. }]));
    let out: Value = serde_json::from_slice(&write(&p.document, Layout::Canonical).unwrap()).unwrap();
    assert_eq!(out["format_version"], json!("1.7.2"), "keeps the newer stamp");
    let newer_patch = edit(&doc, |v| v["format_version"] = json!("1.0.7"));
    assert!(parse(&newer_patch).unwrap().notices.is_empty());
    assert!(matches!(parse(&edit(&doc, |v| v["format_version"] = json!("one"))), Err(Error::BadVersion(_))));
    assert!(matches!(parse(&edit(&doc, |v| v["format_version"] = json!("0.3.0"))), Err(Error::Migration(_))));
    assert!(matches!(parse(&edit(&doc, |v| v["format"] = json!("svg"))), Err(Error::NotKnotDocument)));
    assert!(matches!(parse(b"{\"format\": \"knot\""), Err(Error::Json(_))));
    assert!(matches!(parse(b"[1, 2]"), Err(Error::NotKnotDocument)));
    // A UTF-8 BOM is tolerated on read.
    let mut bom = b"\xEF\xBB\xBF".to_vec();
    bom.extend(write(&doc, Layout::Pretty).unwrap());
    assert_eq!(parse(&bom).unwrap().document, doc);
}

/// A Grid whose crossings are slid off their Pivots is stamped 1.5.0 — the
/// field is as old as the format, but an older reader draws the Grid at ½;
/// at ½, and on a Free graph (which always honoured the slide), nothing changes.
#[test]
fn a_slid_grid_stamps_1_5() {
    let mut doc = plait(2, 2);
    assert_eq!(knotwork_format::document_version(&doc.design, &doc.style), knotwork_format::FORMAT_VERSION);
    doc.style.slide = 0.3;
    assert_eq!(knotwork_format::document_version(&doc.design, &doc.style), knotwork_format::FORMAT_VERSION_1_5);
    let out: Value = serde_json::from_slice(&write(&doc, Layout::Canonical).unwrap()).unwrap();
    assert_eq!(out["format_version"], json!("1.5.0"));
    assert_eq!(out["style"]["crossing_slide"], json!(0.3));
    assert_eq!(parse(&write(&doc, Layout::Canonical).unwrap()).unwrap().document.style.slide, 0.3);
    doc.style.slide = 0.5;
    assert_eq!(knotwork_format::document_version(&doc.design, &doc.style), knotwork_format::FORMAT_VERSION);
}

fn limit(bytes: &[u8]) -> &'static str {
    match parse(bytes) {
        Err(Error::Limit { what, .. }) => what,
        other => panic!("expected a limit error, got {other:?}"),
    }
}

#[test]
fn limits() {
    let doc = plait(2, 3);
    assert_eq!(limit(&edit(&doc, |v| v["design"]["source"]["cols"] = json!(1025))), "grid cols");
    assert_eq!(limit(&edit(&doc, |v| v["design"]["source"]["rows"] = json!(1024.5))), "grid rows");
    assert_eq!(
        limit(&edit(&doc, |v| {
            v["design"]["source"]["cols"] = json!(1);
            v["design"]["source"]["rows"] = json!(1);
            v["design"]["source"]["breaks"] = json!([[1, 0, "h"], [0, 1, "h"], [1, 2, "h"]]);
        })),
        "breaks"
    );
    assert_eq!(
        limit(&edit(&doc, |v| v["design"]["source"]["masks"] = json!(vec![[0, 0, 1, 1]; 65_537]))),
        "mask rectangles"
    );
    let mut deep = json!(1);
    for _ in 0..40 {
        deep = json!([deep]);
    }
    assert_eq!(limit(&edit(&doc, |v| v["x_deep"] = deep)), "nesting depth");
    assert_eq!(limit(&edit(&doc, |v| v["meta"] = json!({ "notes": "x".repeat(70_000) }))), "string length");
    let presets: serde_json::Map<String, Value> =
        (0..257).map(|i| (format!("acme.p{i}"), json!({ "version": "1.0.0", "values": {} }))).collect();
    assert_eq!(limit(&edit(&doc, |v| v["presets_inline"] = json!({ "materials": presets }))), "presets_inline entries");
    let mut huge = write(&doc, Layout::Pretty).unwrap();
    huge.resize(16 * 1024 * 1024 + 1, b' ');
    assert_eq!(limit(&huge), "file size");
    let verts: Vec<Value> = (0..100_001).map(|i| json!({ "id": format!("v{i}"), "at": [0, 0] })).collect();
    let free = edit(&doc, |v| v["design"]["source"] = json!({ "kind": "free", "vertices": verts, "edges": [] }));
    assert_eq!(limit(&free), "free graph vertices");
}

fn invalid(bytes: &[u8]) -> String {
    match parse(bytes) {
        Err(Error::Invalid { path, .. }) => path,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn invalid_documents() {
    let doc = plait(4, 4);
    let src = |f: Value| edit(&doc, |v| v["design"]["source"]["breaks"] = f);
    assert_eq!(invalid(&src(json!([[2, 2, "h"]]))), "/design/source/breaks/0", "even parity");
    assert_eq!(invalid(&src(json!([[0, 1, "h"]]))), "/design/source/breaks/0", "perimeter Pivot");
    assert_eq!(invalid(&src(json!([[2, 1, "h"], [2, 1, "v"]]))), "/design/source/breaks/1", "duplicate");
    assert_eq!(invalid(&src(json!([[2, 1, "x"]]))), "", "bad letter");
    // A Break next to a masked cell is stored but inactive.
    assert!(
        parse(&edit(&doc, |v| {
            v["design"]["source"]["masks"] = json!([[0, 0, 1, 1]]);
            v["design"]["source"]["breaks"] = json!([[2, 1, "h"]]);
        }))
        .is_ok()
    );
    assert_eq!(
        invalid(&edit(&doc, |v| v["design"]["source"]["masks"] = json!([[3, 3, 2, 1]]))),
        "/design/source/masks/0"
    );
    assert_eq!(invalid(&edit(&doc, |v| v["design"]["source"]["rows"] = json!(2.25))), "/design/source/rows");
    assert_eq!(invalid(&edit(&doc, |v| v["style"]["width"] = json!({ "value": 1, "unit": "px" }))), "/style/width");
    assert_eq!(invalid(&edit(&doc, |v| v["style"]["width"] = json!({ "value": 1, "unit": "furlong" }))), "");
    assert_eq!(invalid(&edit(&doc, |v| v["style"]["background"] = json!("#12345"))), "/style/background");
    assert_eq!(invalid(&edit(&doc, |v| v["style"]["palette"] = json!({}))), "/style/palette");
    assert_eq!(
        invalid(&edit(&doc, |v| v["design"]["overrides"] = json!({ "strands": [{ "fingerprint": "nope" }] }))),
        "/design/overrides/strands/0"
    );
    let free = |e: Value| {
        edit(&doc, |v| {
            v["design"]["source"] = json!({ "kind": "free", "vertices": [{ "id": "v0", "at": [0, 0] }], "edges": e })
        })
    };
    assert_eq!(
        invalid(&free(json!([{ "id": "e0", "from": "v0", "to": "v1", "state": "cross" }]))),
        "/design/source/edges/0"
    );
    assert_eq!(
        invalid(&free(json!([{ "id": "e01", "from": "v0", "to": "v0", "state": "cross" }]))),
        "/design/source/edges/0"
    );
}

#[test]
fn non_finite_numbers_are_write_errors() {
    let mut doc = plait(2, 2);
    doc.style.width.value = f64::NAN;
    assert!(matches!(write(&doc, Layout::Pretty), Err(Error::Write(_))));
    doc.style.width.value = f64::INFINITY;
    assert!(matches!(canonical_crc32(&doc), Err(Error::Write(_))));
    doc.style.width.value = 2e15;
    assert!(matches!(write(&doc, Layout::Canonical), Err(Error::Write(_))));
}

#[test]
fn floats_round_to_six_decimals() {
    let mut doc = plait(2, 2);
    doc.style.width = Quantity::cell(1.0 / 3.0);
    doc.style.gap = Quantity::width(-0.0);
    let v: Value = serde_json::from_slice(&write(&doc, Layout::Canonical).unwrap()).unwrap();
    assert_eq!(v["style"]["width"]["value"], json!(0.333333));
    assert_eq!(v["style"]["gap"]["value"], json!(0));
    let back = parse(&write(&doc, Layout::Canonical).unwrap()).unwrap().document;
    assert_eq!(back.style.width.value, 0.333333);
}

#[test]
fn orphaned_overrides_are_reported_not_dropped() {
    let mut doc = plait(2, 3);
    let knot = doc.design.weave().unwrap();
    let real = knot.strands()[0].fingerprint;
    let ghost = StrandFingerprint { crossings: 99, hash: 1 };
    doc.design.strand_overrides.insert(real, StrandOverride { colour: Some([1, 2, 3, 255]) });
    doc.design.strand_overrides.insert(ghost, StrandOverride { colour: None });
    let back = round_trip(&doc);
    assert_eq!(back.orphaned_overrides(&knot), vec![ghost]);
    assert_eq!(back.design.strand_overrides.len(), 2);
}

/// A 200×200 Grid with 40 % of its Pivots broken stays well under a
/// megabyte canonical and round-trips (timing is not asserted in debug builds).
#[test]
fn dense_200x200_size() {
    let mut g = GridSource::new(200, 200);
    let pivots: Vec<Pivot> = g.user_pivots().collect();
    for (i, p) in pivots.iter().enumerate() {
        match i % 5 {
            0 => g.breaks.insert(*p, Break::Horizontal),
            1 => g.breaks.insert(*p, Break::Vertical),
            _ => None,
        };
    }
    let doc = Document::new(Design::grid(g), Style::default());
    let pretty = write(&doc, Layout::Pretty).unwrap();
    let canon = write(&doc, Layout::Canonical).unwrap();
    eprintln!("dense 200×200: pretty {} B, canonical {} B", pretty.len(), canon.len());
    assert!(pretty.len() < 1_000_000 && canon.len() < 500_000);
    let t = std::time::Instant::now();
    let back = parse(&pretty).unwrap().document;
    eprintln!("parse: {:?}", t.elapsed());
    assert_eq!(back, doc);
}
