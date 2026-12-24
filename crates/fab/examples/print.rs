//! Writes example Print and Transfer-sheet PDFs to `<temp>/knotwork/print-*.pdf`
//! (or `$KNOTWORK_FAB_OUT`) for visual inspection:
//! `cargo run -p knotwork-fab --example print`.

use std::fs;

use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_fab::{
    BoxLayout, BoxWrap, DepthAnnotations, DepthPer, Labels, LineWeight, Paper, PrintSpec, TilingSpec, TransferLines,
    TransferSheetSpec, print_pdf, transfer_pdf,
};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Scene, Style, layout};
use knotwork_render::View;

fn plait(c: u32, r: u32) -> Design {
    Design::grid(GridSource::new(c, r))
}

fn breaks_5x7() -> Design {
    let mut d = plait(5, 7);
    for (x, y, b) in [
        (2, 1, Break::Vertical),
        (4, 3, Break::Horizontal),
        (5, 4, Break::Vertical),
        (7, 6, Break::Horizontal),
        (3, 8, Break::Vertical),
        (6, 11, Break::Horizontal),
        (8, 9, Break::Vertical),
    ] {
        d.set_break(Pivot::new(x, y), b).unwrap();
    }
    d
}

fn scene(d: &Design, style: &Style, purpose: Purpose, mode: Option<GeometryMode>) -> Scene {
    let knot = d.weave().unwrap();
    layout(&knot, d, style, purpose, &LayoutOptions { mode, ..Default::default() }).unwrap()
}

fn main() {
    let out = std::env::var_os("KNOTWORK_FAB_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    fs::create_dir_all(&out).unwrap();
    let style = Style::default();
    let labels = Labels::default();
    let write = |name: &str, bytes: &[u8]| {
        let path = out.join(format!("print-{name}.pdf"));
        fs::write(&path, bytes).unwrap();
        println!("{} ({} bytes)", path.display(), bytes.len());
    };

    // Plait 5×7 at 10 mm cells on A4.
    let s = scene(&plait(5, 7), &style, Purpose::Print, None);
    let a = print_pdf(&s, &style, &PrintSpec::default(), &labels).unwrap();
    write("plait-5x7-a4", &a.bytes);

    // The same, mirrored.
    let a = print_pdf(&s, &style, &PrintSpec { mirror: true, ..PrintSpec::default() }, &labels).unwrap();
    write("plait-5x7-a4-mirror", &a.bytes);

    // Construction sheet of a 5×7 with Breaks.
    let d = breaks_5x7();
    let s = scene(&d, &style, Purpose::Print, None);
    let spec = PrintSpec { view: View::construction(), ..PrintSpec::default() };
    let a = print_pdf(&s, &style, &spec, &labels).unwrap();
    write("construction-5x7-a4", &a.bytes);

    // 40×30 plait (400 × 300 mm) tiled on A4.
    let s = scene(&plait(40, 30), &style, Purpose::Print, None);
    let spec = PrintSpec { tiling: TilingSpec::on(), ..PrintSpec::default() };
    let a = print_pdf(&s, &style, &spec, &labels).unwrap();
    println!("tiled: {} pages, notes {:?}", a.pages.unwrap(), a.notes);
    write("plait-40x30-a4-tiled", &a.bytes);

    // Transfer sheet: edges + stop-cut ticks, from True geometry.
    let s = scene(&d, &style, Purpose::TransferSheet, Some(GeometryMode::True));
    let spec = TransferSheetSpec { line_mm: LineWeight::W035, ..TransferSheetSpec::default() };
    let a = transfer_pdf(&s, &style, &spec, &labels).unwrap();
    write("transfer-5x7-edges", &a.bytes);
    let spec = TransferSheetSpec {
        lines: TransferLines::CentrelineOnly,
        print: PrintSpec { mirror: true, paper: Paper::preset("a5").unwrap(), ..PrintSpec::default() },
        ..TransferSheetSpec::default()
    };
    let a = transfer_pdf(&s, &style, &spec, &labels).unwrap();
    write("transfer-5x7-centreline-a5-mirror", &a.bytes);

    // Depth annotations for a 60° V-bit, per Strand on the transfer sheet
    // and per Crossing on a small print.
    let s = scene(&d, &style, Purpose::TransferSheet, Some(GeometryMode::True));
    let print =
        PrintSpec { depth_annotations: Some(DepthAnnotations::new(60.0, DepthPer::Strand)), ..PrintSpec::default() };
    let spec = TransferSheetSpec { print, ..TransferSheetSpec::default() };
    write("transfer-5x7-depth", &transfer_pdf(&s, &style, &spec, &labels).unwrap().bytes);
    let solomon = scene(&plait(2, 2), &style, Purpose::Print, None);
    let spec =
        PrintSpec { depth_annotations: Some(DepthAnnotations::new(90.0, DepthPer::Crossing)), ..PrintSpec::default() };
    write("solomon-depth-crossing", &print_pdf(&solomon, &style, &spec, &labels).unwrap().bytes);

    // Box wrap: a 2-row border 40 cells long at 10 mm (400 mm) around a
    // 120 × 80 × 30 mm box (perimeter 400 mm), as a net on A3 and as strips on A4.
    let border = scene(&plait(40, 2), &style, Purpose::Print, None);
    let wrap = BoxWrap::new(120.0, 80.0, 30.0);
    let spec = PrintSpec { box_wrap: Some(wrap.clone()), paper: Paper::preset("a3").unwrap(), ..PrintSpec::default() };
    let a = print_pdf(&border, &style, &spec, &labels).unwrap();
    println!("box net: {:?}", a.report.issues.iter().map(|i| i.message_id.clone()).collect::<Vec<_>>());
    write("box-net-a3", &a.bytes);
    let spec = PrintSpec { box_wrap: Some(BoxWrap { layout: BoxLayout::Strips, ..wrap }), ..PrintSpec::default() };
    let a = print_pdf(&border, &style, &spec, &labels).unwrap();
    write("box-strips-a4", &a.bytes);
}
