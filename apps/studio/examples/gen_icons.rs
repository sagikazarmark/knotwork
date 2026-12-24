//! Generate the site, Studio and desktop icons from the repository's logo.svg.
//! Run `cargo run -p knotwork-studio --no-default-features --example gen_icons`.

use std::path::Path;

use knotwork_render::{RasterOptions, svg_to_png};

const LOGO: &str = include_str!("../../../logo.svg");

// Keep the editable curve and its handles legible in tabs and toolbars.
fn small_logo() -> String {
    LOGO.replace(r#"stroke-width="5""#, r#"stroke-width="14""#)
        .replace(r#"r="11""#, r#"r="16""#)
        .replace(r#"r="12""#, r#"r="16""#)
}

// Fill the corners and scale only the foreground about the centre. Its furthest
// point is < 290 units from centre, so 70% fits the 204.8-unit maskable radius.
fn maskable_logo() -> String {
    let (tile, art) = LOGO.split_once("/>").expect("self-closing background rect");
    let tile = tile.replace(r#" rx="104""#, "");
    let art = art.trim_end().strip_suffix("</svg>").expect("closing svg");
    format!(r#"{tile}/><g transform="translate(256 256) scale(.7) translate(-256 -256)">{art}</g></svg>"#)
}

fn png(logo: &str, px: u32) -> Vec<u8> {
    let svg = logo.replacen(r#"width="512" height="512""#, &format!(r#"width="{px}" height="{px}""#), 1);
    let raster = RasterOptions { dpi: 96.0, ..RasterOptions::default() };
    let bytes = svg_to_png(&svg, &raster).expect("rasterise icon");
    assert_eq!(knotwork_studio::core::export::png_dims(&bytes), Some((px, px)), "{px} px icon");
    bytes
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let web = root.join("public/icons");
    let desktop = root.join("bundle/icons");
    std::fs::create_dir_all(&web).expect("public/icons");
    std::fs::create_dir_all(&desktop).expect("bundle/icons");
    let write = |path: &Path, bytes: &[u8]| {
        std::fs::write(path, bytes).expect("write icon");
        println!("{} ({} bytes)", path.strip_prefix(root).unwrap_or(path).display(), bytes.len());
    };
    let small = small_logo();
    write(&root.join("../../site/knot.svg"), small.replace("Knotwork Studio", "Knotwork").as_bytes());
    write(&web.join("knot-small.svg"), small.as_bytes());
    write(&web.join("knot.svg"), LOGO.as_bytes());
    for px in [180, 192, 512] {
        write(&web.join(format!("knot-{px}.png")), &png(LOGO, px));
    }
    write(&web.join("knot-maskable-512.png"), &png(&maskable_logo(), 512));
    for px in [32, 128, 256, 512, 1024] {
        write(&desktop.join(format!("knot-{px}.png")), &png(if px == 32 { &small } else { LOGO }, px));
    }
}
