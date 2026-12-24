//! Chart Purpose: a Grid Knot rasterised to a stitch,
//! knit or bead grid with symbols, a thread legend, backstitch outlines,
//! fabric sizes and page splits. `no_std + alloc`; the PDF emitter is
//! [`crate::chart_pdf`] (feature `pdf`), the SVG one [`chart_svg`].
//!
//! **Geometry.** The Chart is built from the Grid Source and its Knot, not
//! from a Scene. Every Strand becomes a polyline in millimetres on the
//! physical grid: a cell is `cell_st` stitches wide; a Pass through a Crossing
//! is the straight diagonal through the Pivot; a turn around a side with no
//! neighbour (border, Mask) goes round it with the ribbon's outer edge on the
//! cell boundary; a Wall-across Edge state turns the strand back short of the
//! wall and a Wall-along one runs it alongside, both `w/2 + g/2` from the wall.
//!
//! **Raster rule.** A sample (stitch, knit stitch or bead centre) belongs to a
//! polyline segment when it lies in the segment's band: for a steep segment
//! (`|dy| ≥ |dx|`) the sample's row crosses it inside the segment's
//! half-open y-range and the sample is within `[x_c − w/2, x_c + w/2)` of the
//! crossing point `x_c`; shallow segments the same with x and y swapped. So a
//! diagonal ribbon is exactly `ribbon_st` stitches wide in every row. At a
//! Crossing the under Pass loses every sample within the over Pass's band
//! widened by the Gap (`w/2 + g`) near the Pivot, so the over Strand reads
//! continuous and the under Strand stops `gap_st` stitches short.

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::f64::consts::{FRAC_PI_2, TAU};
use core::ops::Range;

use knotwork_core::{EdgeState, GridSource, HalfPass, Hand, Knot, Scaffold, VertexKey};
use knotwork_geom::Rgba;

use crate::Error;
use crate::beads::{BeadKind, BeadSpec};
use crate::material::Material;
use crate::paper::Paper;
use crate::report::{CheckCode, Issue, Param, Severity, ValidationReport};
use crate::validate::{issue, params};

// ── Spec ────────────────────────────────────────────────────────────────────

/// A knitting gauge: stitches and rows per 10 cm (knitting mode).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gauge {
    /// Stitches per 10 cm.
    pub stitches_per_10cm: f64,
    /// Rows per 10 cm.
    pub rows_per_10cm: f64,
}

impl Gauge {
    /// A gauge of `st` stitches × `rows` rows per 10 cm.
    pub const fn new(st: f64, rows: f64) -> Gauge {
        Gauge { stitches_per_10cm: st, rows_per_10cm: rows }
    }
    /// Stitch width and row height in mm.
    pub fn stitch_mm(&self) -> [f64; 2] {
        [100.0 / self.stitches_per_10cm, 100.0 / self.rows_per_10cm]
    }
}

/// What the Chart is worked in.
#[derive(Clone, Debug, PartialEq)]
pub enum ChartMode {
    /// Counted cross stitch on Aida (square stitches at the fabric count).
    Cross,
    /// Stranded knitting at a gauge: non-square stitches, every stitch worked
    /// (the background is the main colour).
    Knit(Gauge),
    /// Beadwork (peyote, brick or loom): every bead placed.
    Bead(BeadSpec),
}

impl ChartMode {
    /// `cross`, `knit`, `bead-peyote`, `bead-brick` or `bead-loom`.
    pub fn name(&self) -> &'static str {
        match self {
            ChartMode::Cross => "cross",
            ChartMode::Knit(_) => "knit",
            ChartMode::Bead(b) => match b.kind {
                BeadKind::Peyote => "bead-peyote",
                BeadKind::Brick => "bead-brick",
                BeadKind::Loom => "bead-loom",
            },
        }
    }

    /// True when every grid position is worked (knitting, beads).
    pub fn fills_background(&self) -> bool {
        !matches!(self, ChartMode::Cross)
    }
}

/// How samples sit on the chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellLayout {
    /// Rows and columns aligned (cross stitch, knitting, loom).
    Grid,
    /// Odd columns shifted down by half a bead (peyote).
    ColumnOffset,
    /// Odd rows shifted right by half a bead (brick stitch).
    RowOffset,
}

/// Chart settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSpec {
    /// Stitches (or beads) per Grid cell across (default 6).
    pub cell_st: u32,
    /// Ribbon width in stitches (default 2).
    pub ribbon_st: u32,
    /// Gap at under-crossings in stitches (default 1).
    pub gap_st: u32,
    /// Cross stitch, knitting or beads.
    pub mode: ChartMode,
    /// Colour per Strand (Strand order); missing entries take the default
    /// thread cycle ([`DEFAULT_THREADS`]).
    pub colours: Vec<Rgba>,
    /// Background colour for knitting (main colour) and beads; default cream.
    pub background: Option<Rgba>,
    /// Bold grid line every n stitches (default 10).
    pub bold_every: u32,
    /// Centre arrows on all four edges.
    pub centre_arrows: bool,
    /// Backstitch outlines along the ribbon edges (cross stitch only).
    pub backstitch: bool,
    /// Paper for the PDF pages.
    pub paper: Paper,
    /// Rows/columns repeated on neighbouring pages (default 1).
    pub page_overlap: u32,
    /// Fabric margin around the design on each side, inches (default 3).
    pub margin_in: f64,
    /// Drawn width of one stitch on the page, mm (default 3).
    pub cell_mm: f64,
    /// Title on the pages and in the PDF Info.
    pub title: Option<String>,
    /// PDF Info `/Creator`.
    pub generator: Option<String>,
}

impl Default for ChartSpec {
    fn default() -> Self {
        ChartSpec {
            cell_st: 6,
            ribbon_st: 2,
            gap_st: 1,
            mode: ChartMode::Cross,
            colours: Vec::new(),
            background: None,
            bold_every: 10,
            centre_arrows: true,
            backstitch: true,
            paper: Paper::a4(),
            page_overlap: 1,
            margin_in: 3.0,
            cell_mm: 3.0,
            title: None,
            generator: Some(format!("Knotwork {}", env!("CARGO_PKG_VERSION"))),
        }
    }
}

impl ChartSpec {
    /// The defaults with the Grid's own stitch parameters, when it has them.
    pub fn for_grid(g: &GridSource) -> ChartSpec {
        let mut s = ChartSpec::default();
        if let Some(p) = g.stitch {
            s.cell_st = p.cell_stitches;
            s.ribbon_st = p.width_stitches;
            s.gap_st = p.gap_stitches;
        }
        s
    }
}

// ── Threads and symbols ─────────────────────────────────────────────────────

/// A stranded-cotton thread from the shipped colour table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thread {
    /// Brand (`"DMC"`).
    pub brand: &'static str,
    /// Colour code (`"820"`).
    pub code: &'static str,
    /// Colour name.
    pub name: &'static str,
    /// Approximate sRGB of the colour.
    pub rgb: [u8; 3],
}

const fn dmc(code: &'static str, name: &'static str, r: u8, g: u8, b: u8) -> Thread {
    Thread { brand: "DMC", code, name, rgb: [r, g, b] }
}

/// The shipped DMC table for nearest-colour matching. The sRGB values are the
/// widely circulated approximations (confidence U: screen colours of dyed
/// thread vary by dye lot and display); codes and names are DMC's.
pub static THREADS: [Thread; 39] = [
    dmc("B5200", "Snow White", 255, 255, 255),
    dmc("Blanc", "White", 252, 251, 248),
    dmc("Ecru", "Ecru", 240, 234, 218),
    dmc("310", "Black", 0, 0, 0),
    dmc("317", "Pewter Grey", 108, 108, 108),
    dmc("318", "Light Steel Grey", 171, 171, 171),
    dmc("414", "Dark Steel Grey", 140, 140, 140),
    dmc("415", "Pearl Grey", 211, 211, 214),
    dmc("321", "Red", 199, 43, 59),
    dmc("349", "Dark Coral", 210, 16, 53),
    dmc("666", "Bright Red", 227, 29, 66),
    dmc("815", "Medium Garnet", 135, 7, 31),
    dmc("602", "Medium Cranberry", 226, 72, 116),
    dmc("3607", "Light Plum", 197, 73, 137),
    dmc("550", "Very Dark Violet", 92, 24, 78),
    dmc("552", "Medium Violet", 128, 58, 107),
    dmc("208", "Very Dark Lavender", 131, 91, 139),
    dmc("820", "Very Dark Royal Blue", 14, 54, 92),
    dmc("796", "Dark Royal Blue", 17, 65, 109),
    dmc("798", "Dark Delft Blue", 70, 106, 142),
    dmc("799", "Medium Delft Blue", 116, 142, 182),
    dmc("3843", "Electric Blue", 20, 170, 208),
    dmc("995", "Dark Electric Blue", 38, 150, 182),
    dmc("996", "Medium Electric Blue", 48, 194, 236),
    dmc("517", "Dark Wedgwood", 59, 118, 143),
    dmc("909", "Very Dark Emerald Green", 21, 111, 73),
    dmc("911", "Medium Emerald Green", 24, 144, 101),
    dmc("699", "Green", 5, 101, 23),
    dmc("701", "Light Green", 63, 143, 41),
    dmc("703", "Chartreuse", 123, 181, 71),
    dmc("3346", "Hunter Green", 64, 106, 58),
    dmc("973", "Bright Canary", 255, 227, 0),
    dmc("444", "Dark Lemon", 255, 214, 0),
    dmc("783", "Medium Topaz", 206, 145, 36),
    dmc("740", "Tangerine", 255, 139, 0),
    dmc("947", "Burnt Orange", 255, 123, 77),
    dmc("433", "Medium Brown", 122, 69, 31),
    dmc("434", "Light Brown", 152, 94, 51),
    dmc("898", "Very Dark Coffee Brown", 73, 42, 19),
];

/// The default Strand colours, as DMC codes, in Strand order: chosen to be
/// far apart in hue and lightness.
pub const DEFAULT_THREADS: [&str; 16] =
    ["820", "321", "699", "973", "552", "740", "3843", "433", "310", "602", "911", "783", "3607", "995", "208", "3346"];

/// The backstitch thread (DMC 310 Black).
pub fn backstitch_thread() -> Thread {
    thread_by_code("310").unwrap_or(THREADS[3])
}

/// A thread by DMC code.
pub fn thread_by_code(code: &str) -> Option<Thread> {
    THREADS.iter().find(|t| t.code == code).copied()
}

/// The nearest thread to an sRGB colour ("redmean" weighted distance; ties
/// go to the earlier table entry).
pub fn nearest_thread(c: Rgba) -> Thread {
    let mut best = (f64::INFINITY, THREADS[0]);
    for t in &THREADS {
        let rm = (f64::from(c.0) + f64::from(t.rgb[0])) / 2.0;
        let dr = f64::from(c.0) - f64::from(t.rgb[0]);
        let dg = f64::from(c.1) - f64::from(t.rgb[1]);
        let db = f64::from(c.2) - f64::from(t.rgb[2]);
        let d = (2.0 + rm / 256.0) * dr * dr + 4.0 * dg * dg + (2.0 + (255.0 - rm) / 256.0) * db * db;
        if d < best.0 {
            best = (d, *t);
        }
    }
    best.1
}

/// Number of distinct symbols (at least 24).
pub const SYMBOL_COUNT: u8 = 24;

/// A symbol's geometry in a unit square (x right, y down): filled polygons
/// and stroked polylines (stroke width `SYMBOL_STROKE` of the cell).
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// Filled polygons.
    pub fills: Vec<Vec<[f64; 2]>>,
    /// Stroked polylines; `true` = closed.
    pub strokes: Vec<(Vec<[f64; 2]>, bool)>,
}

/// Symbol stroke width as a fraction of the cell.
pub const SYMBOL_STROKE: f64 = 0.1;

/// Symbol names, for the legend and tests.
pub const SYMBOL_NAMES: [&str; SYMBOL_COUNT as usize] = [
    "filled square",
    "hollow square",
    "filled circle",
    "hollow circle",
    "filled triangle",
    "hollow triangle",
    "cross",
    "plus",
    "filled diamond",
    "hollow diamond",
    "vertical bar",
    "horizontal bar",
    "slash",
    "backslash",
    "asterisk",
    "filled triangle down",
    "hollow triangle down",
    "dot",
    "ring with dot",
    "half-filled square",
    "hourglass",
    "bow tie",
    "tee",
    "boxed cross",
];

fn circle(cx: f64, cy: f64, r: f64) -> Vec<[f64; 2]> {
    (0..20)
        .map(|k| {
            let a = TAU * f64::from(k) / 20.0;
            [cx + r * libm::cos(a), cy + r * libm::sin(a)]
        })
        .collect()
}

/// The glyph of a symbol (`symbol % SYMBOL_COUNT`). Every glyph differs in
/// shape, never only in colour, so charts read in greyscale.
pub fn glyph(symbol: u8) -> Glyph {
    let (lo, hi) = (0.2, 0.8);
    let sq = vec![[lo, lo], [hi, lo], [hi, hi], [lo, hi]];
    let tri_up = vec![[0.5, 0.18], [0.84, 0.8], [0.16, 0.8]];
    let tri_down = vec![[0.16, 0.2], [0.84, 0.2], [0.5, 0.82]];
    let diamond = vec![[0.5, 0.14], [0.86, 0.5], [0.5, 0.86], [0.14, 0.5]];
    let x1 = (vec![[lo, lo], [hi, hi]], false);
    let x2 = (vec![[hi, lo], [lo, hi]], false);
    let v = (vec![[0.5, 0.15], [0.5, 0.85]], false);
    let h = (vec![[0.15, 0.5], [0.85, 0.5]], false);
    let (f, s): (Vec<Vec<[f64; 2]>>, Vec<(Vec<[f64; 2]>, bool)>) = match symbol % SYMBOL_COUNT {
        0 => (vec![sq], vec![]),
        1 => (vec![], vec![(sq, true)]),
        2 => (vec![circle(0.5, 0.5, 0.32)], vec![]),
        3 => (vec![], vec![(circle(0.5, 0.5, 0.3), true)]),
        4 => (vec![tri_up], vec![]),
        5 => (vec![], vec![(tri_up, true)]),
        6 => (vec![], vec![x1, x2]),
        7 => (vec![], vec![v, h]),
        8 => (vec![diamond], vec![]),
        9 => (vec![], vec![(diamond, true)]),
        10 => (vec![vec![[0.4, 0.12], [0.6, 0.12], [0.6, 0.88], [0.4, 0.88]]], vec![]),
        11 => (vec![vec![[0.12, 0.4], [0.88, 0.4], [0.88, 0.6], [0.12, 0.6]]], vec![]),
        12 => (vec![], vec![(vec![[0.8, 0.15], [0.2, 0.85]], false)]),
        13 => (vec![], vec![(vec![[0.2, 0.15], [0.8, 0.85]], false)]),
        14 => (vec![], vec![x1, x2, v, h]),
        15 => (vec![tri_down], vec![]),
        16 => (vec![], vec![(tri_down, true)]),
        17 => (vec![circle(0.5, 0.5, 0.15)], vec![]),
        18 => (vec![circle(0.5, 0.5, 0.1)], vec![(circle(0.5, 0.5, 0.32), true)]),
        19 => (vec![vec![[lo, lo], [0.5, lo], [0.5, hi], [lo, hi]]], vec![(sq, true)]),
        20 => (vec![vec![[0.2, 0.15], [0.8, 0.15], [0.5, 0.5]], vec![[0.5, 0.5], [0.8, 0.85], [0.2, 0.85]]], vec![]),
        21 => (vec![vec![[0.15, 0.2], [0.5, 0.5], [0.15, 0.8]], vec![[0.85, 0.2], [0.85, 0.8], [0.5, 0.5]]], vec![]),
        22 => (vec![], vec![(vec![[0.15, 0.2], [0.85, 0.2]], false), (vec![[0.5, 0.2], [0.5, 0.85]], false)]),
        _ => (vec![], vec![(sq, true), x1, x2]),
    };
    Glyph { fills: f, strokes: s }
}

// ── Model ───────────────────────────────────────────────────────────────────

/// One legend row: a thread (cross stitch) or colour (knitting, beads).
#[derive(Clone, Debug, PartialEq)]
pub struct LegendRow {
    /// Key letter used in word charts (`A`, `B`, …; background first).
    pub key: char,
    /// Symbol index ([`glyph`]); `None` for the background.
    pub symbol: Option<u8>,
    /// The Strands drawn in this colour (empty for the background).
    pub strands: Vec<u32>,
    /// True for the knitting main colour or bead background.
    pub background: bool,
    /// Colour drawn on the chart.
    pub colour: Rgba,
    /// Nearest DMC thread (cross stitch).
    pub thread: Option<Thread>,
    /// Stitches (or beads) in this colour.
    pub count: u32,
    /// Skein estimate (cross stitch, 2 strands).
    pub skeins: Option<u32>,
}

/// A backstitch segment along stitch-grid lines (corner coordinates).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Segment {
    /// Start corner `[x, y]`.
    pub a: [u32; 2],
    /// End corner `[x, y]` (same row or column, `a < b`).
    pub b: [u32; 2],
}

impl Segment {
    /// Length in stitches.
    pub fn len(&self) -> u32 {
        (self.b[0] - self.a[0]) + (self.b[1] - self.a[1])
    }
    /// True for a zero-length segment (never produced).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Finished and cut size on one fabric count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FabricRow {
    /// Stitches per inch.
    pub count: u32,
    /// Finished design size, mm.
    pub finished_mm: [f64; 2],
    /// Fabric to cut, mm (finished + 2 × margin).
    pub cut_mm: [f64; 2],
}

/// One chart page: a block of columns and rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartPage {
    /// 1-based chart page number (the PDF puts the key page first).
    pub number: u32,
    /// Page-grid position `[col, row]`, 0-based.
    pub at: [u32; 2],
    /// Stitch columns shown.
    pub cols: Range<u32>,
    /// Stitch rows shown.
    pub rows: Range<u32>,
}

/// Skein estimate constants (U): thread lengths per stitch at 2
/// strands and the usable length of a skein at 2 strands, m (8 m × 3).
pub const THREAD_PER_STITCH: f64 = 4.5;
/// Usable 2-strand metres per skein.
pub const SKEIN_M: f64 = 24.0;
/// Single-strand metres per skein for backstitch (8 m × 6).
pub const SKEIN_BACKSTITCH_M: f64 = 48.0;

/// The Chart.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartModel {
    /// Mode it was built for.
    pub mode: ChartMode,
    /// Sample layout.
    pub layout: CellLayout,
    /// Columns (stitches or beads across).
    pub cols_st: u32,
    /// Rows.
    pub rows_st: u32,
    /// Physical pitch of one stitch/bead `[x, y]`, mm.
    pub pitch_mm: [f64; 2],
    /// Legend index per sample, row-major; `None` = unstitched fabric.
    pub cells: Vec<Option<u8>>,
    /// The Strand drawn at each sample (row-major), `None` for background.
    pub strand_at: Vec<Option<u32>>,
    /// Backstitch segments (cross stitch with backstitch on), merged runs.
    pub backstitch: Vec<Segment>,
    /// Backstitch length, m (0 without backstitch).
    pub backstitch_m: f64,
    /// Legend rows: background first (knitting, beads), then threads.
    pub legend: Vec<LegendRow>,
    /// Finished size, mm.
    pub finished_mm: [f64; 2],
    /// Fabric to cut, mm (cross stitch: + 2 × `margin_in`; otherwise the finished size).
    pub fabric_cut_mm: [f64; 2],
    /// Fabric count (cross stitch).
    pub count_per_in: Option<f64>,
    /// Finished and cut sizes on 11/14/16/18 count (cross stitch).
    pub fabric_table: Vec<FabricRow>,
    /// Chart pages in reading order.
    pub pages: Vec<ChartPage>,
    /// Pages across and down.
    pub page_grid: [u32; 2],
    /// Drawn cell size on the page `[w, h]`, mm.
    pub draw_mm: [f64; 2],
    /// Bold line every n.
    pub bold_every: u32,
    /// Centre arrows drawn.
    pub centre_arrows: bool,
    /// Title.
    pub title: String,
    /// PDF creator.
    pub generator: Option<String>,
    /// Paper of the PDF pages.
    pub paper: Paper,
    /// Overlap between pages.
    pub page_overlap: u32,
    /// Fluent ids of notes (`fab-chart-note-open-ends`, …).
    pub notes: Vec<Cow<'static, str>>,
}

impl ChartModel {
    /// Legend index at `(col, row)`.
    pub fn cell(&self, col: u32, row: u32) -> Option<u8> {
        self.cells[(row * self.cols_st + col) as usize]
    }

    /// Centre of sample `(col, row)` in physical mm, with the layout's offsets.
    pub fn centre_mm(&self, col: u32, row: u32) -> [f64; 2] {
        sample_centre(self.layout, self.pitch_mm, col, row)
    }

    /// Drawn top-left of sample `(col, row)` in chart units of `draw_mm`
    /// (offsets included).
    pub fn draw_origin(&self, col: u32, row: u32) -> [f64; 2] {
        let [w, h] = self.draw_mm;
        let (mut x, mut y) = (f64::from(col) * w, f64::from(row) * h);
        match self.layout {
            CellLayout::ColumnOffset if col % 2 == 1 => y += h / 2.0,
            CellLayout::RowOffset if row % 2 == 1 => x += w / 2.0,
            _ => {}
        }
        [x, y]
    }

    /// Drawn chart size `[w, h]` in mm (offsets included).
    pub fn draw_size(&self) -> [f64; 2] {
        let [w, h] = self.draw_mm;
        let extra = match self.layout {
            CellLayout::ColumnOffset => [0.0, h / 2.0],
            CellLayout::RowOffset => [w / 2.0, 0.0],
            CellLayout::Grid => [0.0, 0.0],
        };
        [f64::from(self.cols_st) * w + extra[0], f64::from(self.rows_st) * h + extra[1]]
    }

    /// The count a grid line at column boundary `c` is labelled with: from
    /// the left, or for knitting from the right edge (charts are read right to
    /// left from the bottom).
    pub fn col_label(&self, c: u32) -> u32 {
        if matches!(self.mode, ChartMode::Knit(_)) { self.cols_st - c } else { c }
    }

    /// The count a grid line at row boundary `r` is labelled with: from the
    /// top, or for knitting from the bottom edge.
    pub fn row_label(&self, r: u32) -> u32 {
        if matches!(self.mode, ChartMode::Knit(_)) { self.rows_st - r } else { r }
    }

    /// Worked samples per legend row (equals [`LegendRow::count`]).
    pub fn counts(&self) -> Vec<u32> {
        let mut c = vec![0u32; self.legend.len()];
        for k in self.cells.iter().flatten() {
            c[*k as usize] += 1;
        }
        c
    }
}

fn sample_centre(layout: CellLayout, pitch: [f64; 2], col: u32, row: u32) -> [f64; 2] {
    let mut x = (f64::from(col) + 0.5) * pitch[0];
    let mut y = (f64::from(row) + 0.5) * pitch[1];
    match layout {
        CellLayout::ColumnOffset if col % 2 == 1 => y += pitch[1] / 2.0,
        CellLayout::RowOffset if row % 2 == 1 => x += pitch[0] / 2.0,
        _ => {}
    }
    [x, y]
}

// ── Strand geometry ─────────────────────────────────────────────────────────

const EPS: f64 = 1e-9;

#[derive(Clone, Copy, Debug)]
struct Seg {
    a: [f64; 2],
    b: [f64; 2],
    strand: u32,
    /// Crossing indices where this segment's endpoint `a` / `b` is an under Pass.
    under: [Option<u32>; 2],
    /// Crossing indices where this segment's endpoint `a` / `b` is an over Pass.
    over: [Option<u32>; 2],
}

#[derive(Clone, Copy, Debug)]
struct Cut {
    p: [f64; 2],
    over: [Option<usize>; 2],
}

struct Geometry {
    segs: Vec<Seg>,
    cuts: Vec<Cut>,
    open: bool,
}

/// Physical frame: cell size and ribbon half-width.
#[derive(Clone, Copy)]
struct Frame {
    cell: f64,
    h: f64,
    g: f64,
}

impl Frame {
    fn pos(&self, sc: &Scaffold, v: VertexKey) -> [f64; 2] {
        let p = sc.vertex_pos(v);
        [p[0] / 2.0 * self.cell, p[1] / 2.0 * self.cell]
    }
    fn mid(&self, sc: &Scaffold, d: knotwork_core::DartKey) -> [f64; 2] {
        let a = self.pos(sc, sc.dart_vertex(d));
        let b = self.pos(sc, sc.dart_vertex(d.twin()));
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    }
    /// Unit direction of a dart from its vertex towards its Pivot.
    fn dir(&self, sc: &Scaffold, d: knotwork_core::DartKey) -> [f64; 2] {
        let o = self.pos(sc, sc.dart_vertex(d));
        let m = self.mid(sc, d);
        let (dx, dy) = (m[0] - o[0], m[1] - o[1]);
        let l = libm::hypot(dx, dy).max(EPS);
        [dx / l, dy / l]
    }
}

/// Screen counter-clockwise angle in [0, 2π).
fn angle(u: [f64; 2]) -> f64 {
    let a = libm::atan2(-u[1], u[0]);
    if a < 0.0 { a + TAU } else { a }
}

fn unit_at(theta: f64) -> [f64; 2] {
    [libm::round(libm::cos(theta)), -libm::round(libm::sin(theta))]
}

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// The two points that take a ribbon round the missing side `phi` of a cell
/// centred at `o`, travelling counter-clockwise (`ccw`) or clockwise.
fn round_side(o: [f64; 2], phi: f64, ccw: bool, f: Frame) -> [[f64; 2]; 2] {
    let a = f.cell / 2.0 - f.h;
    let base = add(o, unit_at(phi), a);
    let before = add(base, unit_at(phi - FRAC_PI_2), f.h);
    let after = add(base, unit_at(phi + FRAC_PI_2), f.h);
    if ccw { [before, after] } else { [after, before] }
}

/// The detour round the sides missing between arriving along dart `x` and
/// leaving along `d2` at their vertex.
fn detour(sc: &Scaffold, f: Frame, x: knotwork_core::DartKey, d2: knotwork_core::DartKey, ccw: bool) -> Vec<[f64; 2]> {
    let o = f.pos(sc, sc.dart_vertex(x));
    let tx = angle(f.dir(sc, x));
    let t2 = angle(f.dir(sc, d2));
    let mut sweep = if ccw { t2 - tx } else { tx - t2 };
    while sweep <= EPS {
        sweep += TAU;
    }
    let mut out = Vec::new();
    let mut k = 1.0;
    while k * FRAC_PI_2 < sweep - 1e-6 {
        let phi = if ccw { tx + k * FRAC_PI_2 } else { tx - k * FRAC_PI_2 };
        out.extend(round_side(o, phi, ccw, f));
        k += 1.0;
    }
    out
}

/// The points a half-pass contributes at its Pivot.
fn port(sc: &Scaffold, f: Frame, h: HalfPass) -> Vec<[f64; 2]> {
    let p = f.mid(sc, h.dart);
    let u = f.dir(sc, h.dart);
    let left = [u[1], -u[0]];
    let n = if h.hand == Hand::Left { left } else { [-left[0], -left[1]] };
    let m = f.h + f.g / 2.0;
    match sc.edge_state(h.dart.edge()) {
        EdgeState::Cross | EdgeState::Flip => vec![p],
        EdgeState::WallAlong => vec![add(add(p, u, -m), n, m), add(add(p, u, m), n, m)],
        EdgeState::WallAcross => vec![add(add(p, u, -m), n, m), add(add(p, u, -m), n, -m)],
    }
}

/// Where the strand goes after a half-pass: the arrival dart at the next
/// vertex and whether it turns counter-clockwise there.
fn arrival(sc: &Scaffold, h: HalfPass) -> (knotwork_core::DartKey, bool) {
    let left = h.hand == Hand::Left;
    let (x, left2) = match sc.edge_state(h.dart.edge()) {
        EdgeState::Cross | EdgeState::Flip => (h.dart.twin(), !left),
        EdgeState::WallAlong => (h.dart.twin(), left),
        EdgeState::WallAcross => (h.dart, left),
    };
    (x, !left2)
}

fn push(pts: &mut Vec<[f64; 2]>, p: [f64; 2]) -> usize {
    if let Some(last) = pts.last()
        && (last[0] - p[0]).abs() < EPS
        && (last[1] - p[1]).abs() < EPS
    {
        return pts.len() - 1;
    }
    pts.push(p);
    pts.len() - 1
}

fn geometry(knot: &Knot, f: Frame) -> Geometry {
    let sc = knot.scaffold();
    let mut segs = Vec::new();
    // (strand, route index) → segment indices before/after the Pivot point.
    let mut at_pass: Vec<Vec<[Option<usize>; 2]>> = Vec::new();
    let mut open = false;
    for s in knot.strands() {
        let mut pts: Vec<[f64; 2]> = Vec::new();
        let mut pivot_idx = vec![None; s.route.len()];
        if let Some(v) = s.around {
            let o = f.pos(sc, v);
            for k in 0..4 {
                for q in round_side(o, f64::from(k) * FRAC_PI_2, true, f) {
                    push(&mut pts, q);
                }
            }
        } else {
            let n = s.route.len();
            for (i, h) in s.route.iter().enumerate() {
                let port_pts = port(sc, f, *h);
                let single = port_pts.len() == 1;
                for q in port_pts {
                    let k = push(&mut pts, q);
                    if single {
                        pivot_idx[i] = Some(k);
                    }
                }
                if i + 1 < n || s.closed {
                    let next = s.route[(i + 1) % n];
                    let (x, ccw) = arrival(sc, *h);
                    for q in detour(sc, f, x, next.dart, ccw) {
                        push(&mut pts, q);
                    }
                }
            }
        }
        let closed = s.closed;
        if !closed {
            open = true;
        }
        if closed && pts.len() > 1 {
            let (a, b) = (pts[0], pts[pts.len() - 1]);
            if (a[0] - b[0]).abs() < EPS && (a[1] - b[1]).abs() < EPS {
                pts.pop();
                for p in pivot_idx.iter_mut().flatten() {
                    if *p == pts.len() {
                        *p = 0;
                    }
                }
            }
        }
        let np = pts.len();
        let nseg = if closed { np } else { np.saturating_sub(1) };
        let base = segs.len();
        for k in 0..nseg {
            segs.push(Seg { a: pts[k], b: pts[(k + 1) % np], strand: s.id.0, under: [None, None], over: [None, None] });
        }
        let mut sides = vec![[None, None]; s.route.len()];
        for (i, pi) in pivot_idx.iter().enumerate() {
            if let Some(k) = *pi {
                let before = if k > 0 {
                    Some(k - 1)
                } else if closed && nseg > 0 {
                    Some(nseg - 1)
                } else {
                    None
                };
                let after = (k < nseg).then_some(k);
                sides[i] = [before.map(|j| base + j), after.map(|j| base + j)];
            }
        }
        at_pass.push(sides);
    }
    let mut cuts = Vec::with_capacity(knot.crossings().len());
    for (ci, c) in knot.crossings().iter().enumerate() {
        let ci = ci as u32;
        let po = knot.pass(c.over);
        let pu = knot.pass(c.under);
        let os = at_pass[c.over.strand.0 as usize][po.route_index as usize];
        let us = at_pass[c.under.strand.0 as usize][pu.route_index as usize];
        // Mark the segment ends that sit on this Pivot.
        if let Some(j) = os[0] {
            segs[j].over[1] = Some(ci);
        }
        if let Some(j) = os[1] {
            segs[j].over[0] = Some(ci);
        }
        if let Some(j) = us[0] {
            segs[j].under[1] = Some(ci);
        }
        if let Some(j) = us[1] {
            segs[j].under[0] = Some(ci);
        }
        cuts.push(Cut { p: f.mid(sc, c.edge.dart(knotwork_core::EdgeEnd::A)), over: os });
    }
    Geometry { segs, cuts, open }
}

/// The band rule (module docs): does segment `a → b` with half-width `h`
/// cover sample `p`?
fn band(a: [f64; 2], b: [f64; 2], p: [f64; 2], h: f64) -> bool {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    if dx.abs() < EPS && dy.abs() < EPS {
        return false;
    }
    let (along, across, a0, a1, d_along, d_across, base_across) = // 45° diagonals are steep (a tolerance keeps rounding from flipping them).
    if dy.abs() >= dx.abs() * (1.0 - 1e-9) {
        (p[1], p[0], a[1], b[1], dy, dx, a[0])
    } else {
        (p[0], p[1], a[0], b[0], dx, dy, a[1])
    };
    let (lo, hi) = if a0 <= a1 { (a0, a1) } else { (a1, a0) };
    if !(along >= lo - EPS && along < hi - EPS) {
        return false;
    }
    let c = base_across + (along - a0) * d_across / d_along;
    across >= c - h - EPS && across < c + h - EPS
}

struct Buckets {
    size: f64,
    nx: usize,
    ny: usize,
    lists: Vec<Vec<u32>>,
}

impl Buckets {
    fn new(segs: &[Seg], size: f64, w: f64, h: f64, pad: f64) -> Buckets {
        let nx = (libm::ceil(w / size) as usize).max(1) + 2;
        let ny = (libm::ceil(h / size) as usize).max(1) + 2;
        let mut lists = vec![Vec::new(); nx * ny];
        let idx = |v: f64, n: usize| (libm::floor(v / size) as i64 + 1).clamp(0, n as i64 - 1) as usize;
        for (i, s) in segs.iter().enumerate() {
            let (x0, x1) = (s.a[0].min(s.b[0]) - pad, s.a[0].max(s.b[0]) + pad);
            let (y0, y1) = (s.a[1].min(s.b[1]) - pad, s.a[1].max(s.b[1]) + pad);
            for by in idx(y0, ny)..=idx(y1, ny) {
                for bx in idx(x0, nx)..=idx(x1, nx) {
                    lists[by * nx + bx].push(i as u32);
                }
            }
        }
        Buckets { size, nx, ny, lists }
    }
    fn at(&self, p: [f64; 2]) -> &[u32] {
        let ix = (libm::floor(p[0] / self.size) as i64 + 1).clamp(0, self.nx as i64 - 1) as usize;
        let iy = (libm::floor(p[1] / self.size) as i64 + 1).clamp(0, self.ny as i64 - 1) as usize;
        &self.lists[iy * self.nx + ix]
    }
}

/// The Strand covering a sample, after the under-crossing cuts.
fn strand_at(g: &Geometry, b: &Buckets, f: Frame, p: [f64; 2]) -> Option<u32> {
    let mut best: Option<(u8, u32)> = None;
    for &si in b.at(p) {
        let s = &g.segs[si as usize];
        if !band(s.a, s.b, p, f.h) {
            continue;
        }
        let cut = s.under.iter().flatten().any(|c| {
            let cut = &g.cuts[*c as usize];
            let near = (p[0] - cut.p[0]).abs() <= f.cell / 2.0 + f.h + EPS
                && (p[1] - cut.p[1]).abs() <= f.cell / 2.0 + f.h + EPS;
            near && cut.over.iter().flatten().any(|o| {
                let os = &g.segs[*o];
                band(os.a, os.b, p, f.h + f.g)
            })
        });
        if cut {
            continue;
        }
        // Over Passes win ties at their Crossing; then the lower Strand.
        let rank = if s.over.iter().any(Option::is_some) { 0 } else { 1 };
        if best.is_none_or(|(r, st)| (rank, s.strand) < (r, st)) {
            best = Some((rank, s.strand));
        }
    }
    best.map(|(_, s)| s)
}

// ── Building the model ──────────────────────────────────────────────────────

const CREAM: Rgba = Rgba(245, 240, 225, 255);

fn key_char(i: usize) -> char {
    const KEYS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    KEYS.get(i).map_or('?', |c| char::from(*c))
}

/// Splits `n` rows (or columns) into page ranges of at most `cap` that
/// overlap by `overlap`.
pub fn split_pages(n: u32, cap: u32, overlap: u32) -> Vec<Range<u32>> {
    let cap = cap.max(1);
    if n <= cap {
        return core::iter::once(0..n).collect();
    }
    let step = cap.saturating_sub(overlap).max(1);
    let mut out = Vec::new();
    let mut s = 0;
    loop {
        let e = (s + cap).min(n);
        out.push(s..e);
        if e >= n {
            break;
        }
        s += step;
    }
    out
}

/// Space a chart page keeps for its header, footer and number gutters, mm.
pub const PAGE_HEADER_MM: f64 = 14.0;
/// Footer height, mm.
pub const PAGE_FOOTER_MM: f64 = 8.0;
/// Gutter for row/column numbers and arrows on every side, mm.
pub const PAGE_GUTTER_MM: f64 = 8.0;

/// Stitches (or beads) that fit on one chart page `[cols, rows]`.
pub fn page_capacity(paper: &Paper, draw_mm: [f64; 2], layout: CellLayout) -> [u32; 2] {
    let size = paper.size();
    let w = size.width - 2.0 * paper.margin_mm - 2.0 * PAGE_GUTTER_MM;
    let h = size.height - 2.0 * paper.margin_mm - PAGE_HEADER_MM - PAGE_FOOTER_MM - 2.0 * PAGE_GUTTER_MM;
    let (w, h) = match layout {
        CellLayout::RowOffset => (w - draw_mm[0] / 2.0, h),
        CellLayout::ColumnOffset => (w, h - draw_mm[1] / 2.0),
        CellLayout::Grid => (w, h),
    };
    [(libm::floor(w / draw_mm[0]).max(1.0)) as u32, (libm::floor(h / draw_mm[1]).max(1.0)) as u32]
}

/// Builds the Chart of a Grid Knot.
///
/// `fabric` is the ground for cross stitch (its `fabric.count_per_in`); it is
/// not used for knitting and beads.
///
/// # Errors
///
/// [`Error::InvalidSetting`] for stitch parameters that cannot be drawn
/// (`ribbon_st = 0`, `cell_st < ribbon_st + 2`, a gauge or bead size that is
/// not positive), half-integer rows and torus/cylinder Knots;
/// [`Error::MissingSetting`] for cross stitch without a fabric count.
pub fn chart(
    source: &GridSource,
    knot: &Knot,
    spec: &ChartSpec,
    fabric: Option<&Material>,
) -> Result<ChartModel, Error> {
    if spec.ribbon_st == 0 || spec.cell_st < spec.ribbon_st + 2 {
        return Err(Error::InvalidSetting("chart: need ribbon ≥ 1 stitch and cell ≥ ribbon + 2 stitches"));
    }
    if !source.rows.is_integer() {
        return Err(Error::InvalidSetting("chart: half-integer rows are not charted"));
    }
    if knot.scaffold().genus() > 0 || source.cols == 0 {
        return Err(Error::InvalidSetting("chart: not a flat Grid"));
    }
    if !(spec.cell_mm.is_finite() && spec.cell_mm > 0.0) {
        return Err(Error::InvalidSetting("chart: drawn cell size must be positive"));
    }
    let (pitch, layout, count) = match &spec.mode {
        ChartMode::Cross => {
            let c = fabric
                .and_then(|m| m.fabric.as_ref())
                .map(|f| f.count_per_in)
                .ok_or(Error::MissingSetting("chart: cross stitch needs a fabric Material (aida_14, …)"))?;
            if !(c.is_finite() && c > 0.0) {
                return Err(Error::InvalidSetting("chart: fabric count must be positive"));
            }
            ([25.4 / c, 25.4 / c], CellLayout::Grid, Some(c))
        }
        ChartMode::Knit(g) => {
            let p = g.stitch_mm();
            if !(p[0].is_finite() && p[1].is_finite() && p[0] > 0.0 && p[1] > 0.0) {
                return Err(Error::InvalidSetting("chart: gauge must be positive"));
            }
            (p, CellLayout::Grid, None)
        }
        ChartMode::Bead(b) => {
            let p = b.pitch_mm();
            if !(p[0].is_finite() && p[1].is_finite() && p[0] > 0.0 && p[1] > 0.0) {
                return Err(Error::InvalidSetting("chart: bead size must be positive"));
            }
            (p, b.kind.layout(), None)
        }
    };
    let cell_mm = f64::from(spec.cell_st) * pitch[0];
    let f =
        Frame { cell: cell_mm, h: f64::from(spec.ribbon_st) * pitch[0] / 2.0, g: f64::from(spec.gap_st) * pitch[0] };
    let rows = f64::from(source.cell_rows());
    let cols_st = source.cols * spec.cell_st;
    let rows_st = (libm::round(rows * cell_mm / pitch[1]) as u32).max(1);
    let geo = geometry(knot, f);
    let buckets = Buckets::new(&geo.segs, cell_mm, f64::from(source.cols) * cell_mm, rows * cell_mm, f.h + f.g + EPS);

    let n = (cols_st * rows_st) as usize;
    let mut strand_grid = vec![None; n];
    for row in 0..rows_st {
        for col in 0..cols_st {
            let p = sample_centre(layout, pitch, col, row);
            strand_grid[(row * cols_st + col) as usize] = strand_at(&geo, &buckets, f, p);
        }
    }

    // Legend: one row per distinct colour, in Strand order; background first.
    let mut legend: Vec<LegendRow> = Vec::new();
    let fills = spec.mode.fills_background();
    if fills {
        let c = spec.background.unwrap_or(CREAM);
        legend.push(LegendRow {
            key: 'A',
            symbol: None,
            strands: Vec::new(),
            background: true,
            colour: c,
            thread: None,
            count: 0,
            skeins: None,
        });
    }
    let mut row_of_strand = vec![0u8; knot.strands().len()];
    for s in knot.strands() {
        let i = s.id.0 as usize;
        let (colour, thread) = match spec.colours.get(i) {
            Some(c) => (*c, nearest_thread(*c)),
            None => {
                let t = thread_by_code(DEFAULT_THREADS[i % DEFAULT_THREADS.len()]).unwrap_or(THREADS[3]);
                (Rgba(t.rgb[0], t.rgb[1], t.rgb[2], 255), t)
            }
        };
        let thread_opt = matches!(spec.mode, ChartMode::Cross).then_some(thread);
        let same = |r: &LegendRow| {
            !r.background
                && match (r.thread, thread_opt) {
                    (Some(a), Some(b)) => a.code == b.code,
                    _ => r.colour == colour,
                }
        };
        let k = if let Some(k) = legend.iter().position(same) {
            legend[k].strands.push(s.id.0);
            k
        } else {
            let k = legend.len();
            let symbol = (k - usize::from(fills)) as u8 % SYMBOL_COUNT;
            let colour = thread_opt.map_or(colour, |t| Rgba(t.rgb[0], t.rgb[1], t.rgb[2], 255));
            legend.push(LegendRow {
                key: key_char(k),
                symbol: Some(symbol),
                strands: vec![s.id.0],
                background: false,
                colour,
                thread: thread_opt,
                count: 0,
                skeins: None,
            });
            k
        };
        row_of_strand[i] = k as u8;
    }
    let cells: Vec<Option<u8>> = strand_grid
        .iter()
        .map(|s| match s {
            Some(s) => Some(row_of_strand[*s as usize]),
            None if fills => Some(0),
            None => None,
        })
        .collect();
    for k in cells.iter().flatten() {
        legend[*k as usize].count += 1;
    }
    if count.is_some() {
        for r in &mut legend {
            if r.count > 0 {
                let m = f64::from(r.count) * THREAD_PER_STITCH * pitch[0] / 1000.0;
                r.skeins = Some((libm::ceil(m / SKEIN_M) as u32).max(1));
            }
        }
    }

    let backstitch = if spec.backstitch && matches!(spec.mode, ChartMode::Cross) {
        outline(&strand_grid, cols_st, rows_st)
    } else {
        Vec::new()
    };
    let backstitch_m = backstitch.iter().map(|s| f64::from(s.len())).sum::<f64>() * pitch[0] / 1000.0;

    let finished = match layout {
        CellLayout::Grid => [f64::from(cols_st) * pitch[0], f64::from(rows_st) * pitch[1]],
        CellLayout::ColumnOffset => [f64::from(cols_st) * pitch[0], (f64::from(rows_st) + 0.5) * pitch[1]],
        CellLayout::RowOffset => [(f64::from(cols_st) + 0.5) * pitch[0], f64::from(rows_st) * pitch[1]],
    };
    let margin = spec.margin_in * 25.4;
    let (cut, table) = if count.is_some() {
        let table = [11u32, 14, 16, 18]
            .iter()
            .map(|c| {
                let p = 25.4 / f64::from(*c);
                let fin = [f64::from(cols_st) * p, f64::from(rows_st) * p];
                FabricRow { count: *c, finished_mm: fin, cut_mm: [fin[0] + 2.0 * margin, fin[1] + 2.0 * margin] }
            })
            .collect();
        ([finished[0] + 2.0 * margin, finished[1] + 2.0 * margin], table)
    } else {
        (finished, Vec::new())
    };

    let draw_mm = [spec.cell_mm, spec.cell_mm * pitch[1] / pitch[0]];
    let cap = page_capacity(&spec.paper, draw_mm, layout);
    let col_pages = split_pages(cols_st, cap[0], spec.page_overlap);
    let row_pages = split_pages(rows_st, cap[1], spec.page_overlap);
    let mut pages = Vec::new();
    for (r, rows) in row_pages.iter().enumerate() {
        for (c, cols) in col_pages.iter().enumerate() {
            pages.push(ChartPage {
                number: pages.len() as u32 + 1,
                at: [c as u32, r as u32],
                cols: cols.clone(),
                rows: rows.clone(),
            });
        }
    }
    let mut notes = Vec::new();
    if geo.open {
        notes.push(Cow::Borrowed("fab-chart-note-open-ends"));
    }
    if legend.iter().filter(|r| !r.background).count() > usize::from(SYMBOL_COUNT) {
        notes.push(Cow::Borrowed("fab-chart-note-symbols-repeat"));
    }
    Ok(ChartModel {
        mode: spec.mode.clone(),
        layout,
        cols_st,
        rows_st,
        pitch_mm: pitch,
        cells,
        strand_at: strand_grid,
        backstitch,
        backstitch_m,
        legend,
        finished_mm: finished,
        fabric_cut_mm: cut,
        count_per_in: count,
        fabric_table: table,
        page_grid: [col_pages.len() as u32, row_pages.len() as u32],
        pages,
        draw_mm,
        bold_every: spec.bold_every.max(1),
        centre_arrows: spec.centre_arrows,
        title: spec.title.clone().unwrap_or_else(|| String::from("Celtic knot chart")),
        generator: spec.generator.clone(),
        paper: spec.paper.clone(),
        page_overlap: spec.page_overlap,
        notes,
    })
}

/// Backstitch: every stitch edge between a Strand's stitch and anything else
/// (fabric or another Strand), merged into maximal straight runs.
fn outline(grid: &[Option<u32>], cols: u32, rows: u32) -> Vec<Segment> {
    let at = |c: i64, r: i64| -> Option<u32> {
        if c < 0 || r < 0 || c >= i64::from(cols) || r >= i64::from(rows) {
            None
        } else {
            grid[(r as u32 * cols + c as u32) as usize]
        }
    };
    // Horizontal edges: y = r (between rows r−1 and r), x from c to c+1.
    let mut out = Vec::new();
    for y in 0..=rows {
        let mut run: Option<u32> = None;
        for x in 0..=cols {
            let edge = x < cols && {
                let (a, b) = (at(i64::from(x), i64::from(y) - 1), at(i64::from(x), i64::from(y)));
                a != b && (a.is_some() || b.is_some())
            };
            match (edge, run) {
                (true, None) => run = Some(x),
                (false, Some(s)) => {
                    out.push(Segment { a: [s, y], b: [x, y] });
                    run = None;
                }
                _ => {}
            }
        }
    }
    for x in 0..=cols {
        let mut run: Option<u32> = None;
        for y in 0..=rows {
            let edge = y < rows && {
                let (a, b) = (at(i64::from(x) - 1, i64::from(y)), at(i64::from(x), i64::from(y)));
                a != b && (a.is_some() || b.is_some())
            };
            match (edge, run) {
                (true, None) => run = Some(y),
                (false, Some(s)) => {
                    out.push(Segment { a: [x, s], b: [x, y] });
                    run = None;
                }
                _ => {}
            }
        }
    }
    out.sort();
    out
}

// ── Validation ──────────────────────────────────────────────────────────────

/// C14: chart dimensions, legend capacity, page count, greyscale.
pub fn chart_issues(model: &ChartModel) -> Vec<Issue> {
    let mut out = Vec::new();
    let threads = model.legend.iter().filter(|r| !r.background).count();
    if threads > usize::from(SYMBOL_COUNT) {
        out.push(issue(
            CheckCode::C14,
            Severity::Warning,
            "fab-c14-symbols-repeat",
            params(&[("colours", Param::Int(threads as i64)), ("symbols", Param::Int(i64::from(SYMBOL_COUNT)))]),
        ));
    }
    for r in model.legend.iter().filter(|r| !r.background && r.count == 0) {
        out.push(issue(
            CheckCode::C14,
            Severity::Warning,
            "fab-c14-colour-unused",
            params(&[("key", Param::Text(String::from(r.key)))]),
        ));
    }
    if model.pages.len() > crate::plan::PAGE_LIMIT as usize {
        out.push(issue(
            CheckCode::C14,
            Severity::Error,
            "fab-c14-pages",
            params(&[
                ("pages", Param::Int(model.pages.len() as i64)),
                ("limit", Param::Int(i64::from(crate::plan::PAGE_LIMIT))),
            ]),
        ));
    }
    if model.cells.iter().all(|c| c.is_none_or(|k| model.legend[k as usize].background)) {
        out.push(issue(CheckCode::C14, Severity::Error, "fab-c14-empty", params(&[])));
    }
    out
}

/// The Validation report of a Chart: C14 plus the chart notes; `size_mm` is
/// the finished size.
pub fn chart_report(model: &ChartModel, material: Option<&Material>) -> ValidationReport {
    let mut r = ValidationReport::new(crate::Purpose::Chart, "chart_pdf", model.finished_mm);
    r.material = material.map(|m| m.id.clone());
    r.issues = chart_issues(model);
    r.summary.pages = model.pages.len() as u32 + 1;
    r.summary.bed_fit = true;
    r.notes.extend(model.notes.iter().cloned());
    r.finish();
    r
}

// ── SVG ─────────────────────────────────────────────────────────────────────

fn hex(c: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// The cell fill: the colour lightened halfway to white so the symbol reads.
pub fn tint(c: Rgba) -> Rgba {
    let l = |v: u8| ((u16::from(v) + 255) / 2) as u8;
    Rgba(l(c.0), l(c.1), l(c.2), 255)
}

/// True when black reads better than white on `c`.
pub fn dark_ink(c: Rgba) -> bool {
    let y = 0.2126 * f64::from(c.0) + 0.7152 * f64::from(c.1) + 0.0722 * f64::from(c.2);
    y > 110.0
}

fn num(v: f64) -> String {
    let r = libm::round(v * 1000.0) / 1000.0;
    let r = if r == 0.0 { 0.0 } else { r };
    format!("{r}")
}

fn glyph_svg(out: &mut String, symbol: u8, x: f64, y: f64, w: f64, h: f64, ink: &str) {
    let g = glyph(symbol);
    let s = w.min(h);
    let (ox, oy) = (x + (w - s) / 2.0, y + (h - s) / 2.0);
    let pt = |p: [f64; 2]| format!("{},{}", num(ox + p[0] * s), num(oy + p[1] * s));
    for poly in &g.fills {
        let pts: Vec<String> = poly.iter().map(|p| pt(*p)).collect();
        out.push_str(&format!("<polygon points=\"{}\" fill=\"{ink}\"/>", pts.join(" ")));
    }
    for (line, closed) in &g.strokes {
        let pts: Vec<String> = line.iter().map(|p| pt(*p)).collect();
        let tag = if *closed { "polygon" } else { "polyline" };
        out.push_str(&format!(
            "<{tag} points=\"{}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            pts.join(" "),
            num(SYMBOL_STROKE * s)
        ));
    }
}

/// The whole chart as one SVG (no pages): tinted cells with symbols, grid
/// lines (bold every `bold_every`), row/column numbers every 10, centre
/// arrows and backstitch. Units are drawn mm; text is single-stroke paths.
pub fn chart_svg(model: &ChartModel) -> String {
    let [dw, dh] = model.draw_mm;
    let pad = PAGE_GUTTER_MM;
    let [w, h] = model.draw_size();
    let (tw, th) = (w + 2.0 * pad, h + 2.0 * pad);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}mm\" height=\"{}mm\" viewBox=\"0 0 {} {}\">",
        num(tw),
        num(th),
        num(tw),
        num(th)
    );
    s.push_str(&format!("<rect width=\"{}\" height=\"{}\" fill=\"#ffffff\"/>", num(tw), num(th)));
    s.push_str(&format!("<g transform=\"translate({},{})\">", num(pad), num(pad)));
    for row in 0..model.rows_st {
        for col in 0..model.cols_st {
            let Some(k) = model.cell(col, row) else { continue };
            let r = &model.legend[k as usize];
            let [x, y] = model.draw_origin(col, row);
            let fill = if r.background { r.colour } else { tint(r.colour) };
            s.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                num(x),
                num(y),
                num(dw),
                num(dh),
                hex(fill)
            ));
            if let Some(sym) = r.symbol {
                glyph_svg(&mut s, sym, x, y, dw, dh, if dark_ink(tint(r.colour)) { "#000000" } else { "#ffffff" });
            }
        }
    }
    for (path, width, colour) in grid_lines(model) {
        s.push_str(&format!("<path d=\"{path}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{}\"/>", num(width)));
    }
    if !model.backstitch.is_empty() {
        let mut d = String::new();
        for seg in &model.backstitch {
            d.push_str(&format!(
                "M{} {}L{} {}",
                num(f64::from(seg.a[0]) * dw),
                num(f64::from(seg.a[1]) * dh),
                num(f64::from(seg.b[0]) * dw),
                num(f64::from(seg.b[1]) * dh)
            ));
        }
        s.push_str(&format!(
            "<path d=\"{d}\" fill=\"none\" stroke=\"#000000\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
            num(BACKSTITCH_MM)
        ));
    }
    s.push_str("</g></svg>\n");
    s
}

/// Backstitch line width on the page, mm.
pub const BACKSTITCH_MM: f64 = 0.5;
/// Thin grid line width, mm.
pub const GRID_MM: f64 = 0.1;
/// Bold grid line width, mm.
pub const BOLD_MM: f64 = 0.35;

/// Grid lines of a whole chart (square layouts) or bead outlines (offset
/// layouts): `(svg path d, width mm, colour)` in drawn mm from the chart's
/// top-left.
fn grid_lines(model: &ChartModel) -> Vec<(String, f64, &'static str)> {
    grid_lines_in(model, 0..model.cols_st, 0..model.rows_st)
        .into_iter()
        .map(|(pts, w, c)| {
            let mut d = String::new();
            for (a, b) in pts {
                d.push_str(&format!("M{} {}L{} {}", num(a[0]), num(a[1]), num(b[0]), num(b[1])));
            }
            (d, w, c)
        })
        .collect()
}

/// Grid lines over a block of the chart, in drawn mm relative to the
/// block's top-left: thin lines, then bold lines every `bold_every` counted
/// from the chart's top-left, then the block outline.
#[allow(clippy::type_complexity)]
pub fn grid_lines_in(
    model: &ChartModel,
    cols: Range<u32>,
    rows: Range<u32>,
) -> Vec<(Vec<([f64; 2], [f64; 2])>, f64, &'static str)> {
    let [dw, dh] = model.draw_mm;
    let x = |c: u32| f64::from(c - cols.start) * dw;
    let y = |r: u32| f64::from(r - rows.start) * dh;
    let mut thin = Vec::new();
    let mut bold = Vec::new();
    match model.layout {
        CellLayout::Grid => {
            for c in cols.start..=cols.end {
                let l = ([x(c), y(rows.start)], [x(c), y(rows.end)]);
                if model.col_label(c).is_multiple_of(model.bold_every) || c == 0 || c == model.cols_st {
                    bold.push(l)
                } else {
                    thin.push(l)
                }
            }
            for r in rows.start..=rows.end {
                let l = ([x(cols.start), y(r)], [x(cols.end), y(r)]);
                if model.row_label(r).is_multiple_of(model.bold_every) || r == 0 || r == model.rows_st {
                    bold.push(l)
                } else {
                    thin.push(l)
                }
            }
        }
        CellLayout::ColumnOffset | CellLayout::RowOffset => {
            for r in rows.clone() {
                for c in cols.clone() {
                    let [ox, oy] = model.draw_origin(c, r);
                    let [bx, by] = model.draw_origin(cols.start, rows.start);
                    let (ox, oy) = (
                        ox - bx
                            + if model.layout == CellLayout::RowOffset && rows.start % 2 == 1 { dw / 2.0 } else { 0.0 },
                        oy - by
                            + if model.layout == CellLayout::ColumnOffset && cols.start % 2 == 1 {
                                dh / 2.0
                            } else {
                                0.0
                            },
                    );
                    let p = [[ox, oy], [ox + dw, oy], [ox + dw, oy + dh], [ox, oy + dh]];
                    for k in 0..4 {
                        thin.push((p[k], p[(k + 1) % 4]));
                    }
                }
            }
        }
    }
    vec![(thin, GRID_MM, "#9a9a9a"), (bold, BOLD_MM, "#000000")]
}

/// The legend rows as plain text lines (for the word chart and tests).
pub fn legend_lines(model: &ChartModel) -> Vec<String> {
    model
        .legend
        .iter()
        .map(|r| {
            let what = match (&r.thread, r.background) {
                (_, true) => format!("background {} ({})", hex(r.colour), nearest_thread(r.colour).name),
                (Some(t), _) => format!("{} {} {}", t.brand, t.code, t.name),
                (None, _) => format!("colour {} ({})", hex(r.colour), nearest_thread(r.colour).name),
            };
            let strands: Vec<String> = r.strands.iter().map(|s| format!("{}", s + 1)).collect();
            let strands = if strands.is_empty() { String::new() } else { format!(", strand {}", strands.join(", ")) };
            let symbol = r.symbol.map_or(String::new(), |s| format!(" [{}]", SYMBOL_NAMES[s as usize]));
            let skeins = r.skeins.map_or(String::new(), |k| format!(", {k} skein{}", if k == 1 { "" } else { "s" }));
            format!("{} = {what}{symbol}{strands}: {}{skeins}", r.key, r.count)
        })
        .collect()
}

/// Cross-stitch text chart: the key letters in a grid (`.` = unstitched),
/// then the legend.
pub fn text_chart(model: &ChartModel) -> String {
    let mut s = format!("{}\n{} × {} stitches\n\n", model.title, model.cols_st, model.rows_st);
    for row in 0..model.rows_st {
        for col in 0..model.cols_st {
            s.push(model.cell(col, row).map_or('.', |k| model.legend[k as usize].key));
        }
        s.push('\n');
    }
    s.push('\n');
    for l in legend_lines(model) {
        s.push_str(&l);
        s.push('\n');
    }
    s
}
