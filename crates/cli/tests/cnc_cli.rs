//! End-to-end tests of `knotwork render --purpose cnc`, laser
//! engrave shading and `knotwork nest`.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> String {
    root().join("docs/spec/fixtures/1.0.0").join(name).join("fixture.knot").display().to_string()
}

fn knot() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root());
    c
}

fn json_of(args: &[&str]) -> Value {
    let out = knot().arg("--json").args(args).assert().success().get_output().stdout.clone();
    serde_json::from_slice(&out).expect("stdout is one JSON document")
}

fn group_ids(svg: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(svg).unwrap();
    doc.root_element()
        .children()
        .filter(|n| n.has_tag_name("g"))
        .filter_map(|g| g.attribute("id"))
        .map(String::from)
        .collect()
}

/// `--profile carbide_create --bit 90`, 6 mm ribbon → depth 3.0 mm, the
/// SVG has OUTLINE and VCARVE, the stock warning at 3.5 mm stock.
#[test]
fn cnc_svg_with_depth_report() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("sign.svg");
    let o = out.to_str().unwrap();
    let j = json_of(&["render", &fixture("frame-5x7-breaks"), "--profile", "carbide_create", "--bit", "60", "-o", o]);
    let body = &j["body"];
    assert_eq!(body["purpose"], "cnc");
    assert_eq!(body["profile"], "carbide_create");
    assert_eq!(body["bit_deg"], 60.0);
    let w = body["width_mm"].as_f64().unwrap();
    let depths = body["depths"].as_array().unwrap();
    let sel: Vec<&Value> = depths.iter().filter(|d| d["selected"] == true).collect();
    assert_eq!(sel.len(), 1);
    assert!((sel[0]["depth_mm"].as_f64().unwrap() - (0.866 * w * 1000.0).round() / 1000.0).abs() < 2e-3);
    assert!(body["layers"]["outline"].as_u64().unwrap() > 0 && body["layers"]["vcarve"].as_u64().unwrap() > 0);
    let svg = std::fs::read_to_string(&out).unwrap();
    assert_eq!(group_ids(&svg), ["OUTLINE", "VCARVE"]);
    assert!(svg.contains("width=\"") && svg.contains("mm\""));

    // Stock too thin: N01 warns (exit 0), --strict refuses (exit 2).
    let a = knot()
        .args(["render", &fixture("frame-5x7-breaks"), "--purpose", "cnc", "--stock", "2", "-o", o])
        .assert()
        .success();
    let stderr = String::from_utf8(a.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains("N01 fab-n01-depth-stock"), "{stderr}");
    knot()
        .args(["render", &fixture("frame-5x7-breaks"), "--purpose", "cnc", "--stock", "2", "--strict", "-o", o])
        .assert()
        .code(2);
}

/// DXF 2000 with the four layers; the inlay plug beside the pocket.
#[test]
fn cnc_dxf_with_inlay() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("inlay.dxf");
    let o = out.to_str().unwrap();
    let j =
        json_of(&["render", &fixture("plait-2x3"), "--profile", "vcarve", "--inlay", "0.08", "--stop", "0.5", "-o", o]);
    let body = &j["body"];
    assert_eq!(body["inlay"]["glue_gap_mm"], 0.08);
    assert!(body["layers"]["inlay_m"].as_u64().unwrap() > 0);
    assert_eq!(body["layers"]["outline"], 0);
    let dxf = std::fs::read_to_string(&out).unwrap();
    assert!(dxf.contains("AC1015"));
    for l in ["OUTLINE", "VCARVE", "INLAY_F", "INLAY_M"] {
        assert!(dxf.contains(&format!("\n{l}\n")), "layer {l}");
    }
    // The job includes the plug: wider than twice the design.
    let size = body["size_mm"].as_array().unwrap();
    assert!(size[0].as_f64().unwrap() > 2.0 * size[1].as_f64().unwrap() * 20.0 / 30.0);
}

/// `--format png --heightmap` writes a 16-bit greyscale PNG with pHYs;
/// `--grey-bits 8`; a Profile without PNG is a usage error; with svg
/// `--heightmap` is ignored.
#[test]
fn cnc_heightmap_png() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("relief.png");
    let o = out.to_str().unwrap();
    let j = json_of(&[
        "render",
        &fixture("plait-2x3"),
        "--profile",
        "carbide_create",
        "--format",
        "png",
        "--heightmap",
        "--px-per-mm",
        "5",
        "--rounded",
        "-o",
        o,
    ]);
    let hm = &j["body"]["heightmap"];
    assert_eq!(hm["bits"], 16);
    assert_eq!(hm["profile"], "rounded");
    let bytes = std::fs::read(&out).unwrap();
    let r = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
    assert_eq!(r.info().bit_depth, png::BitDepth::Sixteen);
    assert_eq!(r.info().pixel_dims.unwrap().xppu, 5000);
    let size = hm["size_px"].as_array().unwrap();
    assert_eq!(u64::from(r.info().width), size[0].as_u64().unwrap());
    knot()
        .args(["render", &fixture("plait-2x3"), "--purpose", "cnc", "--format", "png", "--heightmap"])
        .args(["--grey-bits", "8", "-o", o])
        .assert()
        .success();
    let r = png::Decoder::new(std::io::Cursor::new(std::fs::read(&out).unwrap())).read_info().unwrap();
    assert_eq!(r.info().bit_depth, png::BitDepth::Eight);
    knot()
        .args(["render", &fixture("plait-2x3"), "--profile", "vcarve", "--format", "png", "--heightmap", "-o", o])
        .assert()
        .code(1);
    // With svg, --heightmap is ignored (a batch may mix svg and png): the layers, a warning.
    let svg = dir.path().join("relief.svg");
    let a = knot()
        .args(["render", &fixture("plait-2x3"), "--purpose", "cnc", "--heightmap", "-o", svg.to_str().unwrap()])
        .assert()
        .success();
    assert!(String::from_utf8(a.get_output().stderr.clone()).unwrap().contains("--heightmap applies to png output"));
    assert_eq!(group_ids(&std::fs::read_to_string(&svg).unwrap()), ["OUTLINE", "VCARVE"]);
}

/// `--shading crosshatch` turns the LightBurn engrave layer into
/// stroked lines; the other layers keep their palette.
#[test]
fn laser_shading() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("hatch.svg");
    let o = out.to_str().unwrap();
    knot()
        .args(["render", &fixture("frame-5x7-breaks"), "--profile", "lightburn", "--shading", "crosshatch"])
        .args(["--hatch-spacing", "0.8", "--hatch-angle", "-30", "-o", o])
        .assert()
        .success();
    let svg = std::fs::read_to_string(&out).unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let ink = "http://www.inkscape.org/namespaces/inkscape";
    let g = doc
        .descendants()
        .find(|n| n.has_tag_name("g") && n.attribute((ink, "label")) == Some("C00"))
        .expect("engrave layer");
    let paint = |k: &str| {
        g.attribute(k).or_else(|| g.descendants().filter(|n| n.has_tag_name("path")).find_map(|p| p.attribute(k)))
    };
    assert_eq!(paint("stroke"), Some("#000000"));
    let d: String = g.descendants().filter(|n| n.has_tag_name("path")).filter_map(|p| p.attribute("d")).collect();
    assert!(!d.contains('Z'), "hatch lines are open");
    // Without --shading the layer is a fill.
    knot().args(["render", &fixture("frame-5x7-breaks"), "--profile", "lightburn", "-o", o]).assert().success();
    assert!(std::fs::read_to_string(&out).unwrap().contains("fill=\"#000000\""));
}

/// `knotwork nest` — copies on a bed, one file per sheet, placements
/// inside the sheet's margin and apart by the spacing; a part too large
/// exits 2.
#[test]
fn nest_sheets() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("sheet.svg");
    let o = out.to_str().unwrap();
    let j = json_of(&[
        "nest",
        &fixture("frame-5x7-breaks"),
        &fixture("plait-2x3"),
        "--copies",
        "6",
        "--bed",
        "200x150mm",
        "--profile",
        "lightburn",
        "--spacing",
        "3",
        "-o",
        o,
    ]);
    let body = &j["body"];
    let sheets = body["sheets"].as_array().unwrap();
    assert!(sheets.len() >= 2, "{body}");
    for (i, s) in sheets.iter().enumerate() {
        let path = PathBuf::from(s["output"].as_str().unwrap());
        assert!(path.ends_with(format!("sheet_s{:02}.svg", i + 1)), "{path:?}");
        let svg = std::fs::read_to_string(&path).unwrap();
        assert!(svg.contains("width=\"200mm\"") && svg.contains("height=\"150mm\""), "the page is the sheet");
    }
    let places = body["placements"].as_array().unwrap();
    assert_eq!(places.len(), 12);
    let rect = |p: &Value| {
        let f = |k: &str| p[k].as_f64().unwrap();
        (p["sheet"].as_u64().unwrap(), f("x_mm"), f("y_mm"), f("x_mm") + f("w_mm"), f("y_mm") + f("h_mm"))
    };
    for (k, a) in places.iter().enumerate() {
        let (s, x0, y0, x1, y1) = rect(a);
        assert!(x0 >= 5.0 - 1e-6 && y0 >= 5.0 - 1e-6 && x1 <= 195.0 + 1e-6 && y1 <= 145.0 + 1e-6);
        for b in &places[k + 1..] {
            let (t, u0, v0, u1, v1) = rect(b);
            if s == t {
                assert!(
                    x1 + 3.0 <= u0 + 1e-3 || u1 + 3.0 <= x0 + 1e-3 || y1 + 3.0 <= v0 + 1e-3 || v1 + 3.0 <= y0 + 1e-3
                );
            }
        }
    }
    // DXF of one sheet with a big bed.
    let dxf = dir.path().join("one.dxf");
    knot()
        .args(["nest", &fixture("plait-2x3"), "--copies", "4", "--profile", "lightburn", "--bed", "generic_12x20"])
        .args(["--format", "dxf", "-o", dxf.to_str().unwrap()])
        .assert()
        .success();
    assert!(std::fs::read_to_string(&dxf).unwrap().contains("$INSUNITS"));
    // Too large for the sheet.
    knot().args(["nest", &fixture("frame-5x7-breaks"), "--bed", "30x30mm", "-o", o]).assert().code(2);
}
