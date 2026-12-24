//! Visual check of the Solid pipeline: builds a ring (ISO 54,
//! 6 mm band, Width 1.0, Gap 0.5 — fixture `ring-iso54-6mm`), a flat pendant
//! from a plait and a Polar annulus pendant, writes each as 3MF and STL, and
//! renders shaded PNGs with a small z-buffer rasteriser.
//!
//! ```text
//! cargo run -p knotwork-fab --example solid_preview --release -- [OUT_DIR]
//! ```

use std::path::PathBuf;

use knotwork_core::{Axis, Design, GridSource, Half, LatticeSource, PolarSource, Source, Wrap};
use knotwork_fab::batch::{Keep, SizeBase, ring_run_cells};
use knotwork_fab::{
    CrossSection, Mesh, MeshMeta, RingSize, RingSystem, SolidSpec, Surface, blender_script, mesh_3mf, mesh_stl, solid,
};
use knotwork_geom::{LayoutOptions, Purpose, Quantity, Style, Unit, layout};

fn mm(v: f64) -> Quantity {
    Quantity { value: v, unit: Unit::Mm }
}

/// The ISO 54 ring: a 2-row cylinder whose columns and cell make the strip
/// exactly the circumference at the section centroid.
fn ring(spec: &SolidSpec, rows: u32, cell: f64, width: f64, gap: f64) -> (Design, Style) {
    let base = SizeBase {
        cell_mm: cell,
        cols: 20.0,
        rows: f64::from(rows),
        width_mm: width,
        gap_mm: gap,
        surface_dia_mm: spec.surface_diameter_mm(width),
    };
    let step = ring_run_cells(&base, spec.surface_diameter_mm(width).unwrap(), Keep::Gap).unwrap();
    let cols = step.cols as u32;
    let design = Design::new(Source::Lattice(LatticeSource::wrapped(cols, rows, Wrap::Cylinder { axis: Axis::Y })));
    let style = Style { cell: mm(step.cell_mm), width: mm(width), gap: mm(gap), ..Style::default() };
    (design, style)
}

fn main() {
    let out = std::env::args().nth(1).map_or_else(|| std::env::temp_dir().join("knotwork/solid"), PathBuf::from);
    std::fs::create_dir_all(&out).unwrap();
    let iso54 = SolidSpec::ring(RingSize { system: RingSystem::Iso, value: 54.0 });
    let banded = SolidSpec { base_band_mm: Some(0.8), cross_section: CrossSection::d(), ..iso54.clone() };
    let mut cases: Vec<(&str, Design, Style, SolidSpec, View)> = Vec::new();
    let (d, s) = ring(&iso54, 2, 3.0, 1.0, 0.5);
    cases.push(("ring-iso54-6mm", d.clone(), s.clone(), iso54.clone(), View::Ring));
    let (d2, s2) = ring(&banded, 2, 3.0, 1.0, 0.5);
    cases.push(("ring-iso54-band-d", d2, s2, banded, View::Ring));
    cases.push((
        "pendant-plait-3x3",
        Design::grid(GridSource::new(3, 3)),
        Style::default(),
        SolidSpec { cross_section: CrossSection::HalfRound, weave_height_mm: Some(1.5), ..SolidSpec::default() },
        View::Flat,
    ));
    cases.push((
        "pendant-annulus-2x12",
        Design::polar(PolarSource::annulus(12, Half::int(2))),
        Style { width: Quantity::cell(0.3), ..Style::default() },
        SolidSpec::default(),
        View::Flat,
    ));
    for (name, design, style, spec, view) in cases {
        let knot = design.weave().unwrap();
        let scene = layout(&knot, &design, &style, Purpose::Solid, &LayoutOptions::default()).unwrap();
        let t = std::time::Instant::now();
        let sol = solid(&scene, &spec).unwrap();
        let ms = t.elapsed().as_millis();
        let st = &sol.stats;
        println!(
            "{name}: {} strands, {} triangles, {} vertices, volume {:.2} mm³, manifold {:?} in {ms} ms",
            knot.strands().len(),
            sol.mesh.triangles.len(),
            sol.mesh.vertices.len(),
            sol.mesh.volume_mm3,
            sol.mesh.manifold
        );
        println!(
            "  ID {:?} (want {:?}), OD {:?}, r_c {:?}, stretch {:.2e}, size {:?}, holes {} min {:?}, overhang {:.1} %",
            st.measured_inner_dia_mm,
            match spec.surface {
                Surface::Cylinder { inner_dia_mm } => Some(inner_dia_mm),
                Surface::Flat => None,
            },
            st.outer_dia_mm,
            st.centroid_radius_mm,
            st.stretch,
            st.size_mm,
            st.holes,
            st.min_hole_mm,
            st.overhang_pct
        );
        let meta = MeshMeta { title: name.into(), ..MeshMeta::default() };
        std::fs::write(out.join(format!("{name}.3mf")), mesh_3mf(&sol.mesh, &meta, None).unwrap()).unwrap();
        std::fs::write(out.join(format!("{name}.stl")), mesh_stl(&sol.mesh)).unwrap();
        std::fs::write(out.join(format!("{name}.py")), blender_script(&scene, &spec, &meta).unwrap()).unwrap();
        for (k, (yaw, pitch, zoom, shift)) in view.angles().into_iter().enumerate() {
            let png = render(&sol.mesh, yaw, pitch, zoom, shift, 900);
            std::fs::write(out.join(format!("{name}-{k}.png")), png).unwrap();
        }
    }
    println!("wrote {}", out.display());
}

#[derive(Clone, Copy)]
enum View {
    Ring,
    Flat,
}

impl View {
    /// (yaw, pitch, zoom, centre shift along y as a fraction of the half extent) per image.
    fn angles(self) -> Vec<(f64, f64, f64, f64)> {
        match self {
            View::Ring => vec![
                (20.0, 55.0, 1.0, 0.0),
                (0.0, 0.0, 2.6, 0.0),
                (90.0, 89.0, 1.0, 0.0),
                (15.0, 35.0, 4.0, -0.9),
                (180.0, 20.0, 3.0, 0.75),
            ],
            View::Flat => vec![(0.0, 0.0, 1.0, 0.0), (25.0, 50.0, 1.0, 0.0), (25.0, 30.0, 3.5, 0.0)],
        }
    }
}

/// Orthographic z-buffer render, Lambert + Blinn shading, silver tint.
/// `pitch` tilts the view down from the +z axis's side (0 = looking along
/// −y at the side… for rings: along the ring's equator), `yaw` turns about z.
fn render(mesh: &Mesh, yaw_deg: f64, pitch_deg: f64, zoom: f64, shift: f64, size: usize) -> Vec<u8> {
    let (yaw, pitch) = (yaw_deg.to_radians(), pitch_deg.to_radians());
    // Camera basis: forward looks at the origin from direction d.
    let d = [pitch.cos() * yaw.sin(), -pitch.cos() * yaw.cos(), pitch.sin()];
    let f = [-d[0], -d[1], -d[2]];
    let up0 = if pitch_deg.abs() > 80.0 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let right = normalise(cross(f, up0));
    let up = cross(right, f);
    let c = [
        0.5 * (mesh.bbox[0][0] + mesh.bbox[1][0]),
        0.5 * (mesh.bbox[0][1] + mesh.bbox[1][1]) + shift * 0.5 * (mesh.bbox[1][1] - mesh.bbox[0][1]),
        0.5 * (mesh.bbox[0][2] + mesh.bbox[1][2]),
    ];
    let ext = (0..3).map(|k| mesh.bbox[1][k] - mesh.bbox[0][k]).fold(0.0, f64::max);
    let scale = zoom * 0.9 * size as f64 / ext;
    let proj = |p: [f64; 3]| {
        let q = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        (0.5 * size as f64 + scale * dot(q, right), 0.5 * size as f64 - scale * dot(q, up), dot(q, f))
    };
    let light = normalise([-0.4, 0.5, 0.75]);
    let light = [
        light[0] * right[0] + light[1] * up[0] - light[2] * f[0],
        light[0] * right[1] + light[1] * up[1] - light[2] * f[1],
        light[0] * right[2] + light[1] * up[2] - light[2] * f[2],
    ];
    let mut depth = vec![f64::INFINITY; size * size];
    let mut img = vec![[246u8, 244, 238]; size * size];
    let pts: Vec<(f64, f64, f64)> = mesh.vertices.iter().map(|&v| proj(v)).collect();
    for t in &mesh.triangles {
        let n = mesh.normal(t);
        if dot(n, f) >= 0.0 {
            continue; // back face
        }
        let diff = dot(n, light).max(0.0);
        let half = normalise([light[0] - f[0], light[1] - f[1], light[2] - f[2]]);
        let spec = dot(n, half).max(0.0).powf(40.0);
        let shade = |base: f64| ((base * (0.22 + 0.7 * diff) + 255.0 * 0.35 * spec).min(255.0)) as u8;
        let col = [shade(205.0), shade(208.0), shade(214.0)];
        let [a, b, cc] = t.map(|i| pts[i as usize]);
        let (x0, x1) = (a.0.min(b.0).min(cc.0).floor().max(0.0) as usize, a.0.max(b.0).max(cc.0).ceil() as usize);
        let (y0, y1) = (a.1.min(b.1).min(cc.1).floor().max(0.0) as usize, a.1.max(b.1).max(cc.1).ceil() as usize);
        let area = (b.0 - a.0) * (cc.1 - a.1) - (b.1 - a.1) * (cc.0 - a.0);
        if area.abs() < 1e-12 {
            continue;
        }
        for y in y0..=y1.min(size - 1) {
            for x in x0..=x1.min(size - 1) {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((b.0 - px) * (cc.1 - py) - (b.1 - py) * (cc.0 - px)) / area;
                let w1 = ((cc.0 - px) * (a.1 - py) - (cc.1 - py) * (a.0 - px)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                    continue;
                }
                let z = w0 * a.2 + w1 * b.2 + w2 * cc.2;
                let k = y * size + x;
                if z < depth[k] {
                    depth[k] = z;
                    img[k] = col;
                }
            }
        }
    }
    let mut bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut bytes, size as u32, size as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        let flat: Vec<u8> = img.iter().flatten().copied().collect();
        w.write_image_data(&flat).unwrap();
    }
    bytes
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normalise(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}
