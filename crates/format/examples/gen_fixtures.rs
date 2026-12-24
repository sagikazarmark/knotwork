//! Regenerates the fixture corpus `docs/spec/fixtures/1.0.0/` (and `1.1.0/` for
//! Polar and lattice Sources) and the bundled
//! Style presets from code, so both are reproducible:
//!
//! ```text
//! cargo run -p knotwork-format --example gen_fixtures
//! ```
//!
//! Every fixture directory gets `fixture.knot` (Pretty), `fixture.canonical.json`,
//! `fixture.compact.txt` (Grid Designs with whole rows) and `fixture.expect.json`
//! (the S1 summary from `knotwork-core`, when the Design can be woven).

#[path = "shared/allen.rs"]
mod allen;

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_core::{
    Border, Break, Cell, ChaCha8Rng, DartRef, Design, EdgeEnd, EdgeRef, FreeSource, GridSource, Half, Hand,
    LatticeSource, Pivot, PolarSource, RandomSpec, SeedableRng, Side, SideSet, StitchParams, Termination,
    TerminationKind, Wrap, random,
};
use knotwork_format::presets::{Preset, write_style};
use knotwork_format::{Document, FabricationDto, InlinePreset, Layout, write, write_value};
use knotwork_geom::{Colouring, Kerb, Paint, Quantity, Rgba, StrokeStyle, Style, Unit};
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures")
}

/// The S1 summary of a Design (`None` when it cannot be woven).
pub fn expect(doc: &Document) -> Option<Value> {
    let design = doc.design().ok()?;
    let knot = design.weave().ok()?;
    let c = knot.counts();
    let validity = match knot.validity() {
        knotwork_core::Validity::Alternating => "alternating",
        knotwork_core::Validity::NonAlternating { .. } => "non_alternating",
        knotwork_core::Validity::Open { .. } => "open",
        knotwork_core::Validity::NonAlternatingOpen { .. } => "non_alternating_open",
    };
    Some(json!({
        "strands": c.strands,
        "open_strands": c.open_strands,
        "crossings": c.crossings,
        "regions": c.regions,
        "validity": validity,
    }))
}

fn save(name: &str, doc: &Document) {
    // Documents live under the smallest format version that holds them (1.1.0: Polar, lattice).
    let dir = root().join(knotwork_format::required_version(&doc.design).to_string()).join(name);
    fs::create_dir_all(&dir).unwrap();
    for f in ["fixture.compact.txt", "fixture.expect.json"] {
        let _ = fs::remove_file(dir.join(f));
    }
    fs::write(dir.join("fixture.knot"), write(doc, Layout::Pretty).unwrap()).unwrap();
    fs::write(dir.join("fixture.canonical.json"), write(doc, Layout::Canonical).unwrap()).unwrap();
    if doc.design().is_ok()
        && let Some(m) = doc.design.compact_model()
    {
        let code = knotwork_format::compact::encode(&m).unwrap();
        fs::write(dir.join("fixture.compact.txt"), code + "\n").unwrap();
    }
    if let Some(e) = expect(doc) {
        fs::write(dir.join("fixture.expect.json"), write_value(&e, Layout::Pretty).unwrap()).unwrap();
    }
    println!("wrote {name}");
}

/// Saves a Document after a JSON-level edit (used for unknown fields and kinds).
fn save_edited(name: &str, doc: &Document, edit: impl FnOnce(&mut Value)) {
    let mut v = knotwork_format::to_value(doc).unwrap();
    edit(&mut v);
    let parsed = knotwork_format::parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    save(name, &parsed.document);
}

fn grid(cols: u32, rows: u32) -> GridSource {
    GridSource::new(cols, rows)
}

fn doc(design: Design) -> Document {
    Document::new(design, Style::default())
}

fn with_breaks(mut g: GridSource, breaks: &[(i32, i32, Break)]) -> GridSource {
    for (x, y, b) in breaks {
        g.breaks.insert(Pivot::new(*x, *y), *b);
    }
    g
}

fn mask(g: &mut GridSource, cols: std::ops::Range<u32>, rows: std::ops::Range<u32>) {
    for r in rows {
        for c in cols.clone() {
            g.masks.insert(Cell::new(c, r));
        }
    }
}

fn bundled() -> Vec<(String, Preset<Style>)> {
    let base = |id: &str, name: &str, description: &str, values: Style| Preset {
        id: id.into(),
        name: name.into(),
        version: "1.0.0".into(),
        description: Some(description.into()),
        author: None,
        licence: Some("CC0-1.0".into()),
        tested_by: Vec::new(),
        values,
        ext: Default::default(),
        values_ext: Default::default(),
    };
    let classic = Style::default();
    let bold = Style {
        width: Quantity::cell(0.4),
        stroke: StrokeStyle::Ribbon {
            outline: Some(Kerb {
                width: Quantity { value: 0.2, unit: Unit::WidthRatio },
                colour: Paint::Colour(Rgba::BLACK),
            }),
        },
        ..Style::default()
    };
    let line_art = Style {
        stroke: StrokeStyle::Centreline { width_mm: 0.5 },
        colouring: Colouring::Single(Rgba::BLACK),
        ..Style::default()
    };
    vec![
        (
            "knot.classic.style.json".into(),
            base("knot.classic", "Classic", "The default Style: 0.3-cell ribbons, black outline.", classic),
        ),
        (
            "knot.bold.style.json".into(),
            base("knot.bold", "Bold", "Wide 0.4-cell ribbons with a heavier outline.", bold),
        ),
        (
            "knot.line_art.style.json".into(),
            base("knot.line_art", "Line art", "Centrelines only, 0.5 mm black lines.", line_art),
        ),
    ]
}

fn main() {
    // Bundled Style presets.
    let presets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("presets");
    for (file, p) in bundled() {
        fs::write(presets_dir.join(&file), write_style(&p).unwrap()).unwrap();
        println!("wrote presets/{file}");
    }

    let plait_2x3 = doc(Design::grid(grid(2, 3)));
    save("plait-2x3", &plait_2x3);
    save("solomon-2x2", &doc(Design::grid(grid(2, 2))));

    // 8×8 with the inner 4×4 masked and the sixteen Breaks around the hole.
    // The Breaks sit on Pivots next to masked cells: they are stored but inactive,
    // so the Knot equals the bare frame's (F&M Thm 3: 4 Strands).
    let mut g = grid(8, 8);
    mask(&mut g, 2..6, 2..6);
    for (x, y, b) in [
        (5, 4, Break::Horizontal),
        (7, 4, Break::Horizontal),
        (9, 4, Break::Horizontal),
        (11, 4, Break::Horizontal),
        (4, 5, Break::Vertical),
        (12, 5, Break::Vertical),
        (4, 7, Break::Vertical),
        (12, 7, Break::Vertical),
        (4, 9, Break::Vertical),
        (12, 9, Break::Vertical),
        (4, 11, Break::Vertical),
        (12, 11, Break::Vertical),
        (5, 12, Break::Horizontal),
        (7, 12, Break::Horizontal),
        (9, 12, Break::Horizontal),
        (11, 12, Break::Horizontal),
    ] {
        g.breaks.insert(Pivot::new(x, y), b);
    }
    save("frame-8x8-n2", &doc(Design::grid(g)));

    // Fisher & Mellor L of width 2 in a 6×6 box.
    let mut g = grid(6, 6);
    mask(&mut g, 2..6, 2..6);
    save("l-shape-6x6-n2", &doc(Design::grid(g)));

    // An arbitrary L: the top-right 4×3 block masked.
    let mut g = grid(6, 6);
    mask(&mut g, 2..6, 0..3);
    save("masked-L-6x6", &doc(Design::grid(g)));

    let mut g = grid(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    save("open-border-4x4", &doc(Design::grid(g)));

    let mut d = Design::grid(grid(6, 2));
    d.terminations.push(Termination {
        at: DartRef { edge: EdgeRef::Pivot(Pivot::new(2, 1)), end: EdgeEnd::A, hand: Hand::Left },
        kind: TerminationKind::Point,
    });
    save("with-terminations-pair", &doc(d));

    let mut d = Design::grid(grid(2, 3));
    d.flips.insert(EdgeRef::Pivot(Pivot::new(2, 3)));
    save("flip-one-crossing", &doc(d));

    let g = with_breaks(
        grid(4, 4),
        &[
            (2, 1, Break::Vertical),
            (6, 1, Break::Vertical),
            (1, 4, Break::Horizontal),
            (7, 4, Break::Horizontal),
            (4, 3, Break::Vertical),
        ],
    );
    save("mirror-4x4", &doc(Design::grid(g)));

    let spec = RandomSpec { density: 0.3, ..RandomSpec::new(12, 8) };
    let d = random(&spec, &mut ChaCha8Rng::seed_from_u64(42)).unwrap();
    save("random-seed-42-12x8", &doc(d));

    save("plait-20x20", &doc(Design::grid(grid(20, 20))));

    let g = with_breaks(
        grid(5, 7),
        &[
            (3, 2, Break::Horizontal),
            (6, 5, Break::Vertical),
            (2, 9, Break::Vertical),
            (7, 10, Break::Horizontal),
            (5, 12, Break::Horizontal),
        ],
    );
    save("frame-5x7-breaks", &doc(Design::grid(g)));

    // Polar and lattice Sources (format 1.1).
    save("annulus-1x3-trefoil", &doc(Design::polar(PolarSource::annulus(3, Half::int(1)))));
    save("annulus-1.5x3-borromean", &doc(Design::polar(PolarSource::annulus(3, Half::half_more(1)))));
    save("triangle-4", &doc(Design::lattice(LatticeSource::triangle(4))));
    save("hex-2", &doc(Design::lattice(LatticeSource::hexagon(2))));
    save("tilted-4x4", &doc(Design::lattice(LatticeSource::tilted(4, 4))));
    save("torus-4x4", &doc(Design::lattice(LatticeSource::wrapped(4, 4, Wrap::Torus))));

    // Borders, Capsules and the Terminations library (format 1.2).
    border_fixtures();

    let mut f = FreeSource::polygon(3, 20.0);
    for v in f.vertices.values_mut() {
        v.pos = v.pos.map(|c| (c * 1000.0).round() / 1000.0 + 0.0);
    }
    save("free-triangle-trefoil", &doc(Design::free(f)));

    // Inline preset snapshots and fabrication settings.
    let mut d = plait_2x3.clone();
    d.meta.title = Some("Plait with presets".into());
    d.style_preset = Some("knot.classic".into());
    let style_values = knotwork_format::to_value(&plait_2x3).unwrap()["style"].clone();
    d.presets_inline.styles.insert(
        "knot.classic".into(),
        InlinePreset { version: "1.0.0".into(), values: style_values, ext: Default::default() },
    );
    d.presets_inline.materials.insert(
        "pet_190".into(),
        InlinePreset {
            version: "1.1.0".into(),
            values: json!({ "thickness": { "value": 0.19, "unit": "mm" }, "min_bridge": { "value": 1.5, "unit": "mm" },
                        "kerf": { "value": 0.1, "unit": "mm" } }),
            ext: Default::default(),
        },
    );
    d.presets_inline.profiles.insert(
        "cricut_12x12".into(),
        InlinePreset {
            version: "1.0.0".into(),
            values: json!({ "format": "svg", "path_budget": 5000, "mat": { "value": 12, "unit": "in" } }),
            ext: Default::default(),
        },
    );
    let mut fab = FabricationDto {
        purpose: Some("cut_stencil".into()),
        profile: Some("cricut_12x12".into()),
        material: Some("pet_190".into()),
        paper: Some(json!({ "size": "a4", "orientation": "portrait", "margin": { "value": 5, "unit": "mm" } })),
        ..Default::default()
    };
    fab.specs.insert(
        "cut_stencil".into(),
        json!({ "bridge_k": 0.25, "repeat_mm": null, "cut_order": "inner_first", "simplify_mm": 0.05,
                "pencil_offset": { "value": 0.3, "unit": "mm" }, "frame_margin": { "value": 15, "unit": "mm" },
                "registration": "crosshair", "two_layer": false }),
    );
    fab.specs.insert(
        "print".into(),
        json!({ "tile_overlap": { "value": 10, "unit": "mm" }, "crop_marks": true, "scale_bar": true, "mirror": false }),
    );
    d.fabrication = Some(fab);
    save("with-presets-inline", &d);

    // Cut stencils: a 4×4 plait at the default Style (10 mm cells,
    // 3 mm Width, 1.5 mm Gap) for a Silhouette with 0.19 mm PET, and the same for a
    // Cricut with 0.36 mm PET (a different Bridge minimum).
    for (name, profile, material) in [
        ("stencil-plait-4x4-pet190", "silhouette_svg", "pet_190"),
        ("stencil-plait-4x4-pet360", "cricut_12x12", "pet_360"),
    ] {
        let mut d = doc(Design::grid(grid(4, 4)));
        d.meta.title = Some(format!("Stencil plait 4×4 ({material})"));
        let mut fab = FabricationDto {
            purpose: Some("cut_stencil".into()),
            profile: Some(profile.into()),
            material: Some(material.into()),
            ..Default::default()
        };
        fab.specs.insert(
            "cut_stencil".into(),
            json!({ "frame_margin": { "value": 15, "unit": "mm" }, "pencil_offset": { "value": 0.3, "unit": "mm" },
                    "registration": "crosshair", "repeat_mm": null, "cut_order": "inner_first", "two_layer": false }),
        );
        d.fabrication = Some(fab);
        save(name, &d);
    }

    // Stitch chart: a 3 × 12 bookmark at 6 stitches per cell,
    // ribbon 2, Gap 1 on 14-count Aida. `fixture.chart.json` holds the expected
    // results for knotwork-fab's chart tests and knotwork-cli.
    let mut g = grid(3, 12);
    g.stitch = Some(StitchParams { cell_stitches: 6, width_stitches: 2, gap_stitches: 1 });
    let mut d = doc(Design::grid(g));
    d.meta.title = Some("Bookmark 3×12 on 14-count Aida".into());
    d.fabrication = Some(FabricationDto {
        purpose: Some("chart".into()),
        profile: Some("chart_pdf".into()),
        material: Some("aida_14".into()),
        ..Default::default()
    });
    save("chart-14ct-bookmark", &d);
    let chart = json!({
        "cols_st": 18, "rows_st": 72, "count_per_in": 14,
        "finished_mm": [32.657, 130.629], "finished_cm": "3.3 × 13.1",
        "fabric_cut_mm": [185.057, 283.029],
        "centre_arrows": [9, 36], "bold_every": 10, "legend_rows": 3, "pages": 1,
    });
    fs::write(
        root().join("1.0.0/chart-14ct-bookmark/fixture.chart.json"),
        write_value(&chart, Layout::Pretty).unwrap(),
    )
    .unwrap();

    ring_fixture();

    // x_ keys at several levels and an unknown curve-family kind (the Knot still builds).
    save_edited("unknown-fields", &plait_2x3, |v| {
        v["x_root"] = json!({ "tool": "acme-gen", "rev": 3 });
        v["meta"] = json!({ "title": "Unknown fields", "x_meta": true });
        v["design"]["x_design"] = json!([1, 2, 3]);
        v["design"]["source"]["x_source"] = json!("grid-extra");
        v["design"]["overrides"] = json!({ "x_overrides": { "note": "kept" } });
        v["style"]["x_style"] = json!(1.5);
        v["style"]["width"]["x_quantity"] = json!("kept");
        v["style"]["stroke"]["x_stroke"] = json!(null);
        v["style"]["curve_family"] = json!({ "kind": "hobby", "tension": 1.0, "omega": 0 });
        v["view"] = json!({ "kind": "finished", "x_view": { "layers": ["a", "b"] } });
    });

    // An unknown Source kind: the Document opens and saves; the Design cannot be built.
    // (This used `"lattice"` until that kind became known in format 1.1; a kind
    // starting `x_` is reserved for third parties and never claimed by the schema.)
    save_edited("unknown-source-kind", &plait_2x3, |v| {
        v["design"]["source"] = json!({ "kind": "x_lattice", "lattice": "triangular", "size": [6, 4],
                                        "breaks": [[3, 2, "h"]] });
    });

    // Stamped with a newer minor version and carrying fields that version would add.
    save_edited("newer-minor", &plait_2x3, |v| {
        v["format_version"] = json!("1.9.0");
        v["animation"] = json!({ "kind": "draw_on", "seconds": 4 });
        v["style"]["hatching"] = json!({ "angle_deg": 45, "spacing": { "value": 0.5, "unit": "mm" } });
    });
}

/// Border, Capsule and Termination fixtures.
fn border_fixtures() {
    use knotwork_core::{BorderPath, BorderSource, Capsule, CapsulePlacement, CornerStyle, UnitRef};
    use knotwork_geom::Quantity;

    // A straight Border of 12 Units, fitted to 300 mm. Units are 2 cells of
    // Allen's knot No. 6 (a Horizontal Break in the middle of a 4-cord plait, one
    // crossing point apart; earlier notes called it No. 3, which repeats every 3 cells); the
    // Style's 12.5 mm cell makes the 24-cell path 300 mm and a Unit 25 mm.
    let unit = with_breaks(grid(2, 2), &[(1, 2, Break::Horizontal)]);
    let b = BorderSource::new(BorderPath::Straight { length_units: 24.0 }, unit);
    let mut d = doc(Design::border(b));
    d.style.cell = Quantity::mm(12.5);
    d.meta.title = Some("Straight border, 12 Units (300 mm)".into());
    save("border-straight-12u", &d);

    // Example: a 32 × 22 rectangle with dedicated Corner units.
    let unit = with_breaks(grid(3, 2), &[(3, 2, Break::Horizontal)]);
    let corner = with_breaks(grid(2, 2), &[(2, 1, Break::Vertical), (1, 2, Break::Horizontal)]);
    let b = BorderSource {
        corner: CornerStyle::Unit(UnitRef::Grid(corner)),
        ..BorderSource::new(BorderPath::Rectangle { w: 32.0, h: 22.0 }, unit)
    };
    save("border-rect-corners", &doc(Design::border(b)));

    // A knotted end Capsule placed twice into a 4 × 4 Grid, the west copy mirrored.
    let mut host = grid(4, 4);
    host.border = Border::Open { sides: SideSet::of(&[Side::E, Side::W]) };
    host.breaks.insert(Pivot::new(4, 3), Break::Vertical);
    host.breaks.insert(Pivot::new(4, 5), Break::Vertical);
    let mut cg =
        with_breaks(grid(3, 4), &[(3, 2, Break::Horizontal), (3, 6, Break::Horizontal), (4, 3, Break::Vertical)]);
    cg.border = Border::Open { sides: SideSet::of(&[Side::W]) };
    let mut cap = Capsule::new("knot.capsules.end-knot", Design::grid(cg));
    for r in 0..4 {
        cap = cap.with_port(format!("w{r}"), Pivot::new(0, 2 * r + 1));
    }
    let mut d = Design::grid(host);
    d.capsule_library.push(cap);
    let mut east = CapsulePlacement::new("knot.capsules.end-knot", Pivot::new(8, 0));
    let mut west = CapsulePlacement::new("knot.capsules.end-knot", Pivot::new(-6, 0));
    west.at.mirror = true;
    for r in 0..4 {
        east = east.link(format!("w{r}"), Pivot::new(8, 2 * r + 1));
        west = west.link(format!("w{r}"), Pivot::new(0, 2 * r + 1));
    }
    d.capsules = vec![east, west];
    save("capsule-placed", &doc(d));

    // J. Romilly Allen's elementary knots Nos. 3 and 6 as 2-row strips,
    // the same Designs as the default pack's Templates `knot.allen.3` and `knot.allen.6`.
    for n in [3, 6] {
        let a = allen::allen(n);
        let mut d = doc(a.design.clone());
        d.meta.title = Some(format!("Allen's knot No. {n}"));
        d.meta.citation = Some(allen::citation(&a));
        save(&format!("allen-{n}"), &d);
    }

    // A Loop and a Point cut, and the two east run-offs joined by a Merge (format 1.0).
    let at = |x: i32, y: i32, end: EdgeEnd| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand: Hand::Left };
    let mut g = grid(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    g.breaks.insert(Pivot::new(6, 1), Break::Vertical);
    let mut d = Design::grid(g);
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A), kind: TerminationKind::Loop });
    d.terminations.push(Termination { at: at(1, 2, EdgeEnd::B), kind: TerminationKind::Point });
    d.terminations
        .push(Termination { at: at(12, 1, EdgeEnd::B), kind: TerminationKind::Merge { with: at(12, 3, EdgeEnd::B) } });
    save("terminations-loop-merge", &doc(d));
}

/// The Solid tracer fixture: a 2-row cylinder band for ISO 54
/// with a 1.0 mm round strand and a 0.5 mm Gap. The strip is the circumference
/// at the section centroid, `r_c = ID/2 + h/2 + s/2` with `h = s = w`,
/// so `cols = round(2π·r_c / 3 mm)` and `cell = 2π·r_c / cols` — what
/// `knotwork_fab::batch::ring_run_cells` gives (format may not depend on fab).
/// `fixture.solid.json` holds the expectations knotwork-fab and knotwork-cli check.
fn ring_fixture() {
    use knotwork_core::Axis;
    use knotwork_geom::Quantity;

    let (w, gap, rows, base_cell) = (1.0_f64, 0.5_f64, 2_u32, 3.0_f64);
    let id = 54.0 / std::f64::consts::PI;
    let r_c = id / 2.0 + w / 2.0 + w / 2.0;
    let circ = 2.0 * std::f64::consts::PI * r_c;
    let cols = (circ / base_cell).round();
    let cell = circ / cols;
    let lattice = LatticeSource::wrapped(cols as u32, rows, Wrap::Cylinder { axis: Axis::Y });
    let mut d = doc(Design::lattice(lattice));
    d.meta.title = Some("Ring ISO 54, 6 mm band".into());
    d.style.cell = Quantity::mm((cell * 1e9).round() / 1e9);
    d.style.width = Quantity::mm(w);
    d.style.gap = Quantity::mm(gap);
    let mut fab = FabricationDto {
        purpose: Some("solid".into()),
        profile: Some("mesh_3mf".into()),
        material: Some("silver_925".into()),
        ..Default::default()
    };
    fab.specs.insert(
        "solid".into(),
        json!({ "surface": "cylinder", "ring": "ISO:54", "cross_section": "round", "keep": "gap" }),
    );
    d.fabrication = Some(fab);
    save("ring-iso54-6mm", &d);
    let expect = json!({
        "ring": "ISO:54", "inner_dia_mm": (id * 1e3).round() / 1e3, "inner_dia_tol_mm": 0.02,
        "centroid_radius_mm": (r_c * 1e3).round() / 1e3, "circumference_mm": (circ * 1e3).round() / 1e3,
        "cols": cols, "rows": rows, "cell_mm": (cell * 1e3).round() / 1e3, "band_mm": ((rows as f64) * cell * 1e3).round() / 1e3,
        "width_mm": w, "gap_mm": gap, "strands": 4, "manifold": true, "shells": 1,
        "volume_mm3": 285.9, "weight_g_silver_925": 2.973,
    });
    fs::write(root().join("1.1.0/ring-iso54-6mm/fixture.solid.json"), write_value(&expect, Layout::Pretty).unwrap())
        .unwrap();
}
