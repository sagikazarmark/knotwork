//! Chart PDF: a key page — size, fabric table,
//! legend with thread codes, counts and skeins, backstitch, page map — then
//! the chart pages, each a block of stitches with one row/column of overlap,
//! bold lines every 10 counted from the chart's top-left, numbers every 10
//! and centre arrows. Vector paths only; text in the single-stroke font.
//! Charts are not true-scale, so there is no scale bar.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

use knotwork_geom::Rgba;
use knotwork_geom::kurbo::{BezPath, Point, Size};
use knotwork_render::{FillRule, LineCap, ResolvedPaint};

use crate::chart::{
    BACKSTITCH_MM, CellLayout, ChartMode, ChartModel, PAGE_FOOTER_MM, PAGE_GUTTER_MM, PAGE_HEADER_MM,
    SKEIN_BACKSTITCH_M, SYMBOL_STROKE, backstitch_thread, chart_report, dark_ink, glyph, grid_lines_in, nearest_thread,
    tint,
};
use crate::font::{Face, stroke_text_face, text_width};
use crate::material::Material;
use crate::pdf::{RawGroup, write_raw};
use crate::{Artifact, Error, Format};

const BLACK: Rgba = Rgba(0, 0, 0, 255);
const GREY: Rgba = Rgba(110, 110, 110, 255);

type Items = Vec<(BezPath, ResolvedPaint)>;

fn text(items: &mut Items, x: f64, y: f64, h: f64, s: &str, colour: Rgba) {
    let p = stroke_text_face(Point::new(x, y), s, h, Face::Sans);
    if !p.elements().is_empty() {
        items.push((p, ResolvedPaint::stroke(colour, Face::Sans.stroke_mm(h).min(0.3), LineCap::Round)));
    }
}

fn text_centred(items: &mut Items, cx: f64, y: f64, h: f64, s: &str) {
    text(items, cx - text_width(s, h, Face::Sans) / 2.0, y, h, s, BLACK);
}

fn text_right(items: &mut Items, rx: f64, y: f64, h: f64, s: &str) {
    text(items, rx - text_width(s, h, Face::Sans), y, h, s, BLACK);
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((x, y));
    p.line_to((x + w, y));
    p.line_to((x + w, y + h));
    p.line_to((x, y + h));
    p.close_path();
    p
}

fn poly(pts: &[[f64; 2]], closed: bool, x: f64, y: f64, s: f64) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in pts.iter().enumerate() {
        let pt = (x + q[0] * s, y + q[1] * s);
        if i == 0 { p.move_to(pt) } else { p.line_to(pt) }
    }
    if closed {
        p.close_path();
    }
    p
}

/// A tinted cell with its symbol (or the plain background colour).
fn cell(items: &mut Items, model: &ChartModel, k: u8, x: f64, y: f64) {
    let [w, h] = model.draw_mm;
    let r = &model.legend[k as usize];
    let fill = if r.background { r.colour } else { tint(r.colour) };
    items.push((rect(x, y, w, h), ResolvedPaint::fill(fill, FillRule::NonZero)));
    if let Some(sym) = r.symbol {
        symbol(items, sym, x, y, w, h, if dark_ink(fill) { BLACK } else { Rgba(255, 255, 255, 255) });
    }
}

fn symbol(items: &mut Items, sym: u8, x: f64, y: f64, w: f64, h: f64, ink: Rgba) {
    let g = glyph(sym);
    let s = w.min(h);
    let (ox, oy) = (x + (w - s) / 2.0, y + (h - s) / 2.0);
    for f in &g.fills {
        items.push((poly(f, true, ox, oy, s), ResolvedPaint::fill(ink, FillRule::NonZero)));
    }
    for (l, closed) in &g.strokes {
        items.push((poly(l, *closed, ox, oy, s), ResolvedPaint::stroke(ink, SYMBOL_STROKE * s, LineCap::Round)));
    }
}

fn triangle(items: &mut Items, tip: [f64; 2], dir: [f64; 2], size: f64) {
    let n = [-dir[1], dir[0]];
    let base = [tip[0] - dir[0] * size, tip[1] - dir[1] * size];
    let mut p = BezPath::new();
    p.move_to((tip[0], tip[1]));
    p.line_to((base[0] + n[0] * size * 0.6, base[1] + n[1] * size * 0.6));
    p.line_to((base[0] - n[0] * size * 0.6, base[1] - n[1] * size * 0.6));
    p.close_path();
    items.push((p, ResolvedPaint::fill(BLACK, FillRule::NonZero)));
}

/// Millimetres as centimetres with one decimal.
fn cm1(v_mm: f64) -> String {
    format!("{:.1}", v_mm / 10.0)
}

/// One chart page: the block `cols × rows` at `(x0, y0)`.
fn chart_page(model: &ChartModel, cols: Range<u32>, rows: Range<u32>, x0: f64, y0: f64) -> Items {
    let mut items = Items::new();
    let [dw, dh] = model.draw_mm;
    let [bx, by] = model.draw_origin(cols.start, rows.start);
    let shift = [
        if model.layout == CellLayout::RowOffset && rows.start % 2 == 1 { dw / 2.0 } else { 0.0 },
        if model.layout == CellLayout::ColumnOffset && cols.start % 2 == 1 { dh / 2.0 } else { 0.0 },
    ];
    let place = |c: u32, r: u32| {
        let [x, y] = model.draw_origin(c, r);
        (x0 + x - bx + shift[0], y0 + y - by + shift[1])
    };
    for r in rows.clone() {
        for c in cols.clone() {
            if let Some(k) = model.cell(c, r) {
                let (x, y) = place(c, r);
                cell(&mut items, model, k, x, y);
            }
        }
    }
    for (lines, width, colour) in grid_lines_in(model, cols.clone(), rows.clone()) {
        let mut p = BezPath::new();
        for (a, b) in lines {
            p.move_to((x0 + a[0], y0 + a[1]));
            p.line_to((x0 + b[0], y0 + b[1]));
        }
        let c = if colour == "#000000" { BLACK } else { Rgba(154, 154, 154, 255) };
        items.push((p, ResolvedPaint::stroke(c, width, LineCap::Butt)));
    }
    // Backstitch, clipped to the block.
    if !model.backstitch.is_empty() {
        let mut p = BezPath::new();
        for s in &model.backstitch {
            let (mut a, mut b) = (s.a, s.b);
            if a[1] == b[1] {
                if a[1] < rows.start || a[1] > rows.end {
                    continue;
                }
                a[0] = a[0].max(cols.start);
                b[0] = b[0].min(cols.end);
            } else {
                if a[0] < cols.start || a[0] > cols.end {
                    continue;
                }
                a[1] = a[1].max(rows.start);
                b[1] = b[1].min(rows.end);
            }
            if a >= b {
                continue;
            }
            let q = |v: [u32; 2]| (x0 + f64::from(v[0] - cols.start) * dw, y0 + f64::from(v[1] - rows.start) * dh);
            p.move_to(q(a));
            p.line_to(q(b));
        }
        items.push((p, ResolvedPaint::stroke(BLACK, BACKSTITCH_MM, LineCap::Round)));
    }
    // Numbers every 10 (at the bold lines) on all four sides.
    let w = f64::from(cols.end - cols.start) * dw
        + shift[0].max(if model.layout == CellLayout::RowOffset { dw / 2.0 } else { 0.0 });
    let h = f64::from(rows.end - rows.start) * dh
        + shift[1].max(if model.layout == CellLayout::ColumnOffset { dh / 2.0 } else { 0.0 });
    let th = 2.2;
    for c in cols.start..=cols.end {
        let l = model.col_label(c);
        if l.is_multiple_of(model.bold_every) && l > 0 {
            let x = x0 + f64::from(c - cols.start) * dw;
            text_centred(&mut items, x, y0 - 3.6, th, &format!("{l}"));
            text_centred(&mut items, x, y0 + h + 3.4 + th, th, &format!("{l}"));
        }
    }
    for r in rows.start..=rows.end {
        let l = model.row_label(r);
        if l.is_multiple_of(model.bold_every) && l > 0 {
            let y = y0 + f64::from(r - rows.start) * dh + th / 2.0;
            text_right(&mut items, x0 - 3.4, y, th, &format!("{l}"));
            text(&mut items, x0 + w + 3.4, y, th, &format!("{l}"), BLACK);
        }
    }
    // Centre arrows, outside the grid on all four edges.
    if model.centre_arrows {
        let cx = f64::from(model.cols_st) / 2.0;
        if cx >= f64::from(cols.start) && cx <= f64::from(cols.end) {
            let x = x0 + (cx - f64::from(cols.start)) * dw;
            triangle(&mut items, [x, y0 - 0.4], [0.0, 1.0], 2.4);
            triangle(&mut items, [x, y0 + h + 0.4], [0.0, -1.0], 2.4);
        }
        let cy = f64::from(model.rows_st) / 2.0;
        if cy >= f64::from(rows.start) && cy <= f64::from(rows.end) {
            let y = y0 + (cy - f64::from(rows.start)) * dh;
            triangle(&mut items, [x0 - 0.4, y], [1.0, 0.0], 2.4);
            triangle(&mut items, [x0 + w + 0.4, y], [-1.0, 0.0], 2.4);
        }
    }
    items
}

fn size_lines(model: &ChartModel) -> Vec<String> {
    let [w, h] = model.finished_mm;
    match &model.mode {
        ChartMode::Cross => {
            let count = model.count_per_in.unwrap_or(14.0);
            let [cw, ch] = model.fabric_cut_mm;
            let margin = (cw - w) / 2.0 / 25.4;
            alloc::vec![
                format!(
                    "{} × {} stitches. Finished size {} × {} cm on {}-count Aida.",
                    model.cols_st,
                    model.rows_st,
                    cm1(w),
                    cm1(h),
                    libm::round(count)
                ),
                format!(
                    "Cut the fabric {} × {} cm ({} in margins on every side).",
                    cm1(cw),
                    cm1(ch),
                    libm::round(margin * 10.0) / 10.0
                ),
            ]
        }
        ChartMode::Knit(g) => alloc::vec![
            format!(
                "{} stitches × {} rows at {} stitches and {} rows per 10 cm.",
                model.cols_st, model.rows_st, g.stitches_per_10cm, g.rows_per_10cm
            ),
            format!(
                "Finished size {} × {} cm. Row 1 is the bottom row: read right-side rows right to left.",
                cm1(w),
                cm1(h)
            ),
        ],
        ChartMode::Bead(b) => alloc::vec![
            format!(
                "{} stitch, {} × {} beads ({} × {} mm beads).",
                match b.kind {
                    crate::beads::BeadKind::Peyote => "Peyote",
                    crate::beads::BeadKind::Brick => "Brick",
                    crate::beads::BeadKind::Loom => "Loom",
                },
                model.cols_st,
                model.rows_st,
                b.diameter_mm,
                b.length_mm
            ),
            format!("Finished size {} × {} cm.", cm1(w), cm1(h)),
        ],
    }
}

/// The key page(s): title, sizes, fabric table, legend, backstitch, page map.
fn key_pages(model: &ChartModel, size: Size, margin: f64) -> Vec<Items> {
    let mut pages = Vec::new();
    let mut items = Items::new();
    let left = margin + 5.0;
    let right = size.width - margin - 5.0;
    let mut y = margin + 10.0;
    text(&mut items, left, y, 6.0, &model.title, BLACK);
    y += 9.0;
    for l in size_lines(model) {
        text(&mut items, left, y, 3.2, &l, BLACK);
        y += 5.5;
    }
    if !model.fabric_table.is_empty() {
        y += 3.0;
        let c1 = left + text_width("18-count Aida", 3.0, Face::Sans) + 8.0;
        let c2 = c1 + text_width("Finished size", 3.0, Face::Sans) + 10.0;
        let cols = [left, c1, c2];
        text(&mut items, cols[0], y, 3.2, "Fabric", BLACK);
        text(&mut items, cols[1], y, 3.2, "Finished size", BLACK);
        text(&mut items, cols[2], y, 3.2, "Fabric to cut", BLACK);
        y += 1.5;
        let mut p = BezPath::new();
        p.move_to((left, y));
        p.line_to((c2 + text_width("Fabric to cut", 3.0, Face::Sans) + 4.0, y));
        items.push((p, ResolvedPaint::stroke(BLACK, 0.25, LineCap::Butt)));
        y += 5.0;
        for r in &model.fabric_table {
            text(&mut items, cols[0], y, 3.0, &format!("{}-count Aida", r.count), BLACK);
            text(
                &mut items,
                cols[1],
                y,
                3.0,
                &format!("{} × {} cm", cm1(r.finished_mm[0]), cm1(r.finished_mm[1])),
                BLACK,
            );
            text(&mut items, cols[2], y, 3.0, &format!("{} × {} cm", cm1(r.cut_mm[0]), cm1(r.cut_mm[1])), BLACK);
            y += 5.0;
        }
    }
    y += 5.0;
    text(&mut items, left, y, 4.0, "Key", BLACK);
    y += 4.0;
    let sw = 7.0;
    let bottom = size.height - margin - PAGE_FOOTER_MM;
    for r in &model.legend {
        if y + sw + 2.0 > bottom {
            pages.push(core::mem::take(&mut items));
            y = margin + 10.0;
        }
        let fill = if r.background { r.colour } else { tint(r.colour) };
        items.push((rect(left, y, sw, sw), ResolvedPaint::fill(fill, FillRule::NonZero)));
        items.push((rect(left, y, sw, sw), ResolvedPaint::stroke(BLACK, 0.2, LineCap::Butt)));
        if let Some(s) = r.symbol {
            symbol(&mut items, s, left, y, sw, sw, if dark_ink(fill) { BLACK } else { Rgba(255, 255, 255, 255) });
        }
        let base = y + 3.0;
        text(&mut items, left + sw + 3.0, y + sw / 2.0 + 1.5, 3.0, &format!("{}", r.key), BLACK);
        let what = match (&r.thread, r.background) {
            (_, true) => format!(
                "{}: {}",
                if matches!(model.mode, ChartMode::Knit(_)) { "Main colour" } else { "Background" },
                nearest_thread(r.colour).name
            ),
            (Some(t), _) => format!("{} {} {}", t.brand, t.code, t.name),
            (None, _) => format!("Colour: {}", nearest_thread(r.colour).name),
        };
        text(&mut items, left + sw + 9.0, base, 3.0, &what, BLACK);
        let mut detail = Vec::new();
        if !r.strands.is_empty() {
            let s: Vec<String> = r.strands.iter().map(|s| format!("{}", s + 1)).collect();
            let label = if s.len() == 1 { "strand" } else { "strands" };
            detail.push(format!("{label} {}", s.join(", ")));
        }
        let unit = match model.mode {
            ChartMode::Cross => "stitches",
            ChartMode::Knit(_) => "stitches",
            ChartMode::Bead(_) => "beads",
        };
        detail.push(format!("{} {unit}", r.count));
        if let Some(k) = r.skeins {
            detail.push(format!("{k} skein{}", if k == 1 { "" } else { "s" }));
        }
        text(&mut items, left + sw + 9.0, base + 3.6, 2.5, &detail.join(", "), GREY);
        y += sw + 2.5;
    }
    if !model.backstitch.is_empty() {
        let t = backstitch_thread();
        let mut p = BezPath::new();
        p.move_to((left, y + sw / 2.0));
        p.line_to((left + sw, y + sw / 2.0));
        items.push((p, ResolvedPaint::stroke(BLACK, BACKSTITCH_MM, LineCap::Round)));
        let skeins = (libm::ceil(model.backstitch_m / SKEIN_BACKSTITCH_M) as u32).max(1);
        text(
            &mut items,
            left + sw + 9.0,
            y + sw / 2.0 + 1.5,
            3.0,
            &format!(
                "Backstitch: {} {} {}, 1 strand, {} m ({skeins} skein)",
                t.brand,
                t.code,
                t.name,
                libm::round(model.backstitch_m * 10.0) / 10.0
            ),
            BLACK,
        );
        y += sw + 2.5;
    }
    // Page map.
    let map_top = y + 8.0;
    let avail = [right - left, bottom - map_top - 6.0];
    if avail[1] > 25.0 {
        text(&mut items, left, map_top, 4.0, "Page map", BLACK);
        let [cw, ch] = model.draw_size();
        let s = (avail[0] / cw).min((avail[1] - 4.0) / ch).min(1.0).min(90.0 / ch.max(1.0));
        let (mx, my) = (left, map_top + 4.0);
        items.push((rect(mx, my, cw * s, ch * s), ResolvedPaint::stroke(GREY, 0.3, LineCap::Butt)));
        let [dw, dh] = model.draw_mm;
        for pg in &model.pages {
            let (x, y) = (mx + f64::from(pg.cols.start) * dw * s, my + f64::from(pg.rows.start) * dh * s);
            let (w, h) =
                (f64::from(pg.cols.end - pg.cols.start) * dw * s, f64::from(pg.rows.end - pg.rows.start) * dh * s);
            items.push((rect(x, y, w, h), ResolvedPaint::stroke(BLACK, 0.35, LineCap::Butt)));
            let th = (h.min(w) / 3.0).clamp(2.0, 6.0);
            text_centred(&mut items, x + w / 2.0, y + h / 2.0 + th / 2.0, th, &format!("{}", pg.number + 1));
        }
    }
    pages.push(items);
    pages
}

/// Renders a Chart as a PDF: the key page, then the
/// chart pages of [`ChartModel::pages`]. The Artifact's report is
/// [`chart_report`]; the caller gates on it (this function never blocks).
pub fn chart_pdf(model: &ChartModel, material: Option<&Material>) -> Result<Artifact, Error> {
    let size = model.paper.size();
    let margin = model.paper.margin_mm;
    let mut pages: Vec<(Size, Vec<RawGroup>)> = Vec::new();
    let keys = key_pages(model, size, margin);
    let total = keys.len() + model.pages.len();
    let footer = |items: &mut Items, i: usize, extra: &str| {
        let y = size.height - margin - 2.0;
        text(items, margin + 5.0, y, 2.6, &format!("{}{extra}", model.title), GREY);
        let s = format!("Page {} / {total}", i + 1);
        text(items, size.width - margin - 5.0 - text_width(&s, 2.6, Face::Sans), y, 2.6, &s, GREY);
    };
    for (i, mut items) in keys.into_iter().enumerate() {
        footer(&mut items, i, "");
        pages.push((size, alloc::vec![RawGroup { clip: None, scale: 1.0, items }]));
    }
    let x0 = margin + PAGE_GUTTER_MM;
    let y0 = margin + PAGE_HEADER_MM + PAGE_GUTTER_MM;
    for pg in &model.pages {
        let mut items = chart_page(model, pg.cols.clone(), pg.rows.clone(), x0, y0);
        let head = format!(
            "Chart page {} of {}: columns {}-{}, rows {}-{}",
            pg.number,
            model.pages.len(),
            pg.cols.start + 1,
            pg.cols.end,
            pg.rows.start + 1,
            pg.rows.end
        );
        text(&mut items, margin + 5.0, margin + 7.0, 3.5, &head, BLACK);
        if model.pages.len() > 1 {
            text(
                &mut items,
                margin + 5.0,
                margin + 12.0,
                2.6,
                &format!("Neighbouring pages repeat {} row/column at the joins.", model.page_overlap),
                GREY,
            );
        }
        let i = pages.len();
        footer(&mut items, i, "");
        pages.push((size, alloc::vec![RawGroup { clip: None, scale: 1.0, items }]));
    }
    let bytes = write_raw(&pages, &model.title, model.generator.as_deref())?;
    let report = chart_report(model, material);
    Ok(Artifact {
        format: Format::Pdf,
        mime: Format::Pdf.mime(),
        ext: Format::Pdf.ext(),
        bytes,
        pages: Some(pages.len() as u32),
        notes: report.notes.clone(),
        report,
    })
}
