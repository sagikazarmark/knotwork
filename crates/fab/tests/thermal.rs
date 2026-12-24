//! Thermal-transfer preset: 1-bit PNG pieces at the
//! printer dpi, mirror, rotation along the feed, splitting, validation, the
//! `thermal_transfer` Profile through `export`, and the PDF.
#![cfg(all(feature = "raster", feature = "pdf"))]

mod common;

use common::*;
use knotwork_fab::{
    CheckCode, Error, ExportSettings, Format, Purpose, Severity, ThermalMedia, ThermalRotate, ThermalSpec, export,
    shipped_profile, thermal_plan, thermal_png,
};

fn decode(png_bytes: &[u8]) -> (png::OutputInfo, Vec<u8>, Option<png::PixelDimensions>) {
    let dec = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut r = dec.read_info().unwrap();
    let dims = r.info().pixel_dims;
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    (info, buf, dims)
}

/// Black pixels of a 1-bit image as a bool grid (row-major).
fn black(info: &png::OutputInfo, buf: &[u8]) -> Vec<bool> {
    let (w, h) = (info.width as usize, info.height as usize);
    let stride = info.line_size;
    let mut out = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            out[y * w + x] = buf[y * stride + x / 8] & (0x80 >> (x % 8)) == 0;
        }
    }
    out
}

fn px(mm: f64, dpi: u32) -> u32 {
    (mm / 25.4 * f64::from(dpi)).round() as u32
}

#[test]
fn one_bit_png_at_the_printer_dpi_on_the_roll_width() {
    let s = transfer_scene(&breaks_5x7());
    for dpi in [300, 203] {
        let spec = ThermalSpec { dpi, ..ThermalSpec::default() }.transfer();
        let (pngs, plan) = thermal_png(&s, &spec).unwrap();
        assert_eq!(pngs.len(), 1);
        assert!(!plan.rotated);
        assert!(plan.report.ok(), "{:?}", plan.report.issues);
        assert!(plan.report.notes.iter().any(|n| n == "fab-note-mirrored"));
        let (info, buf, dims) = decode(&pngs[0]);
        assert_eq!(info.color_type, png::ColorType::Grayscale);
        assert_eq!(info.bit_depth, png::BitDepth::One);
        assert_eq!(info.width, px(208.6, dpi), "the printable width of the 8.5 in roll");
        let along = plan.design_mm.height + 12.0;
        assert_eq!(info.height, px(along, dpi));
        let d = dims.unwrap();
        assert_eq!(d.unit, png::Unit::Meter);
        assert_eq!(d.xppu, (f64::from(dpi) / 0.0254).round() as u32);
        let b = black(&info, &buf);
        let n = b.iter().filter(|v| **v).count();
        assert!(n > 1000, "lines are drawn: {n} black pixels");
        assert!(n < b.len() / 4, "only lines: {n} of {}", b.len());
    }
}

#[test]
fn mirror_flips_the_image_left_to_right() {
    let s = transfer_scene(&breaks_5x7());
    let on = thermal_png(&s, &ThermalSpec::default().transfer()).unwrap().0;
    let off = thermal_png(&s, &ThermalSpec { mirror: false, ..ThermalSpec::default() }.transfer()).unwrap().0;
    let (ia, ba, _) = decode(&on[0]);
    let (ib, bb, _) = decode(&off[0]);
    assert_eq!((ia.width, ia.height), (ib.width, ib.height));
    let (a, b) = (black(&ia, &ba), black(&ib, &bb));
    let w = ia.width as usize;
    let mut same = 0usize;
    let mut total = 0usize;
    for y in 0..ia.height as usize {
        for x in 0..w {
            let (p, q) = (a[y * w + x], b[y * w + (w - 1 - x)]);
            if p || q {
                total += 1;
                same += usize::from(p == q);
            }
        }
    }
    assert!(same as f64 / total as f64 > 0.97, "{same} of {total} ink pixels match the flip");
    assert_ne!(on[0], off[0]);
}

#[test]
fn line_weight_in_pixels_follows_the_mm_setting() {
    // A horizontal run of ink across a ribbon edge is about line_mm wide.
    let s = transfer_scene(&plait(2, 2));
    for (line, dpi) in [(0.35, 300), (0.5, 300), (0.4, 203)] {
        let spec = ThermalSpec { line_mm: line, dpi, mirror: false, ..ThermalSpec::default() }.transfer();
        let (pngs, _) = thermal_png(&s, &spec).unwrap();
        let (info, buf, _) = decode(&pngs[0]);
        let b = black(&info, &buf);
        let w = info.width as usize;
        // The widest vertical-ish stroke: the median run length over rows.
        let mut runs = Vec::new();
        for y in 0..info.height as usize {
            let mut run = 0;
            for x in 0..w {
                if b[y * w + x] {
                    run += 1;
                } else if run > 0 {
                    runs.push(run);
                    run = 0;
                }
            }
        }
        runs.sort_unstable();
        let median = runs[runs.len() / 2] as f64;
        let expect = line / 25.4 * f64::from(dpi);
        assert!(median >= expect - 1.0 && median <= 1.6 * expect + 1.5, "{line} mm at {dpi}: median run {median}");
    }
}

#[test]
fn an_armband_runs_along_the_roll() {
    // 36 × 6 cells of 10 mm: 360 mm wide, more than the 208.6 mm printable width.
    let s = transfer_scene(&plait(36, 6));
    let (_, plan) = thermal_plan(&s, &ThermalSpec::default().transfer()).unwrap();
    assert!(plan.rotated);
    assert!(plan.design_mm.width < 208.6 && plan.design_mm.height > 350.0, "{:?}", plan.design_mm);
    assert!(plan.report.notes.iter().any(|n| n == "fab-note-thermal-rotated"));
    assert!(plan.report.ok());
    // Never turned: it does not fit across.
    let spec = ThermalSpec { rotate: ThermalRotate::Never, ..ThermalSpec::default() }.transfer();
    let (_, plan) = thermal_plan(&s, &spec).unwrap();
    let c05: Vec<_> = plan.report.with_code(CheckCode::C05).collect();
    assert_eq!(c05.len(), 1);
    assert_eq!(c05[0].severity, Severity::Error);
    assert_eq!(c05[0].message_id, "fab-c05-thermal-width");
    assert!(matches!(thermal_png(&s, &spec), Err(Error::Blocked(_))));
}

#[test]
fn long_designs_split_into_overlapping_pieces() {
    let s = transfer_scene(&plait(36, 6));
    let spec = ThermalSpec { media: ThermalMedia::letter(), dpi: 203, ..ThermalSpec::default() }.transfer();
    let (pngs, plan) = thermal_png(&s, &spec).unwrap();
    assert_eq!(pngs.len(), 2);
    assert_eq!(plan.report.summary.pages, 2);
    assert!(plan.report.notes.iter().any(|n| n == "fab-note-thermal-split"));
    for p in &pngs {
        let (info, _, _) = decode(p);
        assert_eq!((info.width, info.height), (px(215.9, 203), px(279.4, 203)), "a full Letter sheet");
    }
    // Pieces cover the design with the overlap: 2 pieces of ≤ 279.4 − 12 mm.
    let pages = &plan.plan.pages;
    let (a, b) = (pages[0].clip.unwrap(), pages[1].clip.unwrap());
    assert!((a.height() - b.height()).abs() < 1e-9);
    assert!(2.0 * a.height() - 10.0 >= plan.design_mm.height - 1e-6);
    // Registration ticks and the k/n label on both pieces.
    assert_eq!(pages[0].marks.len(), 2);
    assert_eq!(pages[1].marks.len(), 2);
}

#[test]
fn thin_lines_warn() {
    let s = transfer_scene(&breaks_5x7());
    let spec = ThermalSpec { line_mm: 0.2, ..ThermalSpec::default() }.transfer();
    let (_, plan) = thermal_plan(&s, &spec).unwrap();
    let t01: Vec<_> = plan.report.with_code(CheckCode::T01).collect();
    assert_eq!(t01.len(), 1);
    assert_eq!(t01[0].severity, Severity::Warning);
    assert_eq!(t01[0].message_id, "fab-t01-thermal-thin");
    // 0.3 mm at 203 dpi is 2.4 px: fine.
    let spec = ThermalSpec { line_mm: 0.3, dpi: 203, ..ThermalSpec::default() }.transfer();
    assert!(thermal_plan(&s, &spec).unwrap().1.report.with_code(CheckCode::T01).next().is_none());
}

#[test]
fn deterministic() {
    let s = transfer_scene(&breaks_5x7());
    let spec = ThermalSpec::default().transfer();
    assert_eq!(thermal_png(&s, &spec).unwrap().0, thermal_png(&s, &spec).unwrap().0);
}

#[test]
fn the_thermal_profile_exports_png_and_pdf() {
    let s = transfer_scene(&breaks_5x7());
    let profile = shipped_profile("thermal_transfer").unwrap();
    assert_eq!(profile.implied_purpose(), Some(Purpose::TransferSheet));
    assert_eq!(profile.format, Format::Png);
    let settings = ExportSettings { format: Some(Format::Png), ..ExportSettings::default() };
    let png_art = export(&s, Purpose::TransferSheet, profile, None, &settings).unwrap();
    assert_eq!(png_art.format, Format::Png);
    assert_eq!(png_art.pages, Some(1));
    assert!(png_art.notes.iter().any(|n| n == "fab-note-mirrored"), "{:?}", png_art.notes);
    let (info, _, _) = decode(&png_art.bytes);
    assert_eq!(info.bit_depth, png::BitDepth::One);
    assert_eq!(info.width, px(208.6, 300));

    let settings = ExportSettings { format: Some(Format::Pdf), ..ExportSettings::default() };
    let pdf_art = export(&s, Purpose::TransferSheet, profile, None, &settings).unwrap();
    assert_eq!(pdf_art.pages, Some(1));
    let pdf = Pdf::load(&pdf_art.bytes);
    let mb = pdf.media_box(0);
    assert!((mb[2] - 208.6 * 72.0 / 25.4).abs() < 0.01, "{mb:?}");
    let ops = pdf.ops(0);
    assert!(!ops.iter().any(|o| FILL_OPS.contains(&o.operator.as_str())));
    assert!(ops.iter().any(|o| o.operator == "w" && (num(&o.operands[0]) - 0.35).abs() < 1e-6));
}
