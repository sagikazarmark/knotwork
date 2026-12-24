//! The worksheet generator: pupil pages at levels L1–L3
//! with Bain's construction steps pre-drawn, an optional answer-key
//! page, a header and footer in one or two languages, the 10 mm check bar and
//! the Dyslexia preset. Pure (`no_std + alloc`): [`worksheet_layout`] builds a
//! page model — every drawn path with its `worksheet/*` layer, and every text
//! run *before* it is turned into strokes, so tests (and the app's preview)
//! can read the header order — and the PDF emitter (`worksheet`,
//! `worksheet_set`, feature `pdf`) only draws it.
//!
//! Fab never formats user-facing text itself: the caller passes one
//! [`WorksheetText`] per language (primary first). [`EnglishText`] is the
//! built-in English; the app adapts its Fluent bundle (its single `format_counts`
//! feeds [`WorksheetText::counts`]).
//!
//! **Bain's steps on the Grid**, in the Fisher & Mellor
//! picture the Grid uses — every cell's inscribed diamond joins its edge
//! midpoints (the Pivots), Crossings sit on interior Pivots:
//!
//! | step | layer | drawn |
//! |---|---|---|
//! | 1 dots | `worksheet/dots` | primary dots at live cell corners, secondary dots at live cell centres |
//! | 2 diagonals | `worksheet/construction` | diamond sides joining two interior Pivots (the 45° runs between Crossings) |
//! | 3 extend | `worksheet/construction` | diamond sides reaching a perimeter Pivot: the diagonals carried to the panel edge, where pairs meet in points |
//! | 4 arches | `worksheet/construction` | the Plait's band outlines (Arc-line, Width 0.3 cell, pointed corners), unwoven |
//!
//! Steps 5–8 (erase, weave, clean, break) are the pupil's work and are never
//! pre-drawn; the answer key shows their result.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{Break, Cell, Design, Fact, GridSource, Knot, Pivot, Theorem};
use knotwork_geom::kurbo::{BezPath, Circle, ParamCurveArclen, Point, Rect, Shape, Size, Vec2};
use knotwork_geom::{
    AlParams, Colouring, CurveFamily, GeometryMode, LayoutOptions, Quantity, Rgba, Role, Scene, Style, layout,
};
use knotwork_render::{FillRule, LineCap, LineJoin, ResolvedPaint, View};

use crate::font::{Face, has_stroke_glyph, stroke_text_face, text_width, wrap_by};
use crate::paper::Paper;
use crate::report::{CheckCode, Issue, Location, Measure, Param, Params, Severity, ValidationReport};
use crate::sheet::{CHECK_BAR_MM, SHEET_FOOTER_MM, SHEET_HEADER_MM, SHEET_MARGIN_MM};
use crate::spec::PrintSpec;
use crate::typeface::{DYSLEXIA_LETTER_EM, DYSLEXIA_WORD_EM, EmbeddedFont, Typeface};
use crate::{Error, Purpose};

/// Smallest dot pitch of a worksheet, mm.
pub const MIN_PITCH_MM: f64 = 5.0;
/// Largest dot pitch of a worksheet, mm.
pub const MAX_PITCH_MM: f64 = 25.0;
/// Off-white background of the Dyslexia preset (cream, `#FAF6E6`).
pub const CREAM: Rgba = Rgba(0xfa, 0xf6, 0xe6, 0xff);

/// Cap height of body text, mm (≥ 12 pt at a cap-height ratio of 0.7).
const BODY_MM: f64 = 3.2;
/// Cap height of the title, mm.
const TITLE_MM: f64 = 6.0;
/// Cap height of footer text, mm.
const SMALL_MM: f64 = 2.5;
/// The second language: this fraction of the primary's height, in grey.
const SECOND_SCALE: f64 = 0.8;
/// Grey of the second language, %K.
const SECOND_GREY_K: f64 = 60.0;
const RULE_MM: f64 = 0.25;

/// Worksheet level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Level {
    /// Dots only: the pupil joins the dots and draws the plait.
    L1,
    /// Dots and diagonals: the pupil extends, arches, weaves and writes the gcd.
    L2,
    /// The plait's construction and half the Breaks: the pupil adds the rest.
    L3,
}

impl Level {
    /// All levels, in order.
    pub const ALL: [Level; 3] = [Level::L1, Level::L2, Level::L3];

    /// 1, 2 or 3.
    pub const fn number(self) -> u8 {
        match self {
            Level::L1 => 1,
            Level::L2 => 2,
            Level::L3 => 3,
        }
    }

    /// The most Bain steps this level pre-draws.
    pub const fn max_steps(self) -> u8 {
        match self {
            Level::L1 => 1,
            Level::L2 => 3,
            Level::L3 => 4,
        }
    }

    /// The steps pre-drawn by default: 1, 2 and 4.
    pub const fn default_steps(self) -> u8 {
        match self {
            Level::L1 => 1,
            Level::L2 => 2,
            Level::L3 => 4,
        }
    }
}

/// Accessibility preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum A11yPreset {
    /// Mixed-case [`Face::Sans`], white paper, line spacing 1.2.
    #[default]
    Default,
    /// [`Face::Readable`] (distinct `b d p q`, wider spacing, heavier
    /// stroke), cream background, line spacing 1.5. Text stays left-aligned
    /// and the same size.
    Dyslexia,
}

impl A11yPreset {
    /// The text face.
    pub const fn face(self) -> Face {
        match self {
            A11yPreset::Default => Face::Sans,
            A11yPreset::Dyslexia => Face::Readable,
        }
    }

    /// The page background.
    pub const fn background(self) -> Rgba {
        match self {
            A11yPreset::Default => Rgba::WHITE,
            A11yPreset::Dyslexia => CREAM,
        }
    }

    /// Line spacing as a multiple of the em (cap height / 0.7).
    pub const fn line_spacing(self) -> f64 {
        match self {
            A11yPreset::Default => 1.2,
            A11yPreset::Dyslexia => 1.5,
        }
    }

    /// Letter spacing added between the glyphs of an embedded typeface, em
    /// (the Dyslexia preset's "wider spacing", which [`Face::Readable`]
    /// has built in).
    pub const fn letter_em(self) -> f64 {
        match self {
            A11yPreset::Default => 0.0,
            A11yPreset::Dyslexia => DYSLEXIA_LETTER_EM,
        }
    }

    /// Word spacing added at every space of an embedded typeface, em.
    pub const fn word_em(self) -> f64 {
        match self {
            A11yPreset::Default => 0.0,
            A11yPreset::Dyslexia => DYSLEXIA_WORD_EM,
        }
    }
}

/// Which header fields a worksheet carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorksheetHeader {
    /// Title override; `None` uses [`WorksheetText::title`] (in every language).
    pub title: Option<String>,
    /// The Name rule.
    pub name: bool,
    /// The Class rule.
    pub class: bool,
    /// The Date rule.
    pub date: bool,
}

impl Default for WorksheetHeader {
    fn default() -> Self {
        WorksheetHeader { title: None, name: true, class: true, date: true }
    }
}

/// A worksheet. The Design (whose Breaks L3 marks)
/// and the languages are arguments of [`worksheet_layout`], not fields: the
/// languages are the [`WorksheetText`]s the caller passes.
#[derive(Clone, Debug, PartialEq)]
pub struct WorksheetSpec {
    /// Paper (A4 or Letter in the UI; any [`Paper`] works). The margin is at
    /// least [`SHEET_MARGIN_MM`].
    pub paper: Paper,
    /// Dot pitch = cell size, mm, `5.0 ..= 25.0` (default 10).
    pub pitch_mm: f64,
    /// Cells across, ≥ 1 (taken from the Design when one is given).
    pub cols: u32,
    /// Cells down, ≥ 1 (taken from the Design when one is given).
    pub rows: u32,
    /// Bain steps pre-drawn, clamped to `1 ..= level.max_steps()`.
    pub steps_shown: u8,
    /// Level.
    pub level: Level,
    /// Add the answer-key page.
    pub answer_key: bool,
    /// The 10 mm check bar in the footer (default on).
    pub check_bar: bool,
    /// Header fields.
    pub header: WorksheetHeader,
    /// Accessibility preset.
    pub a11y: A11yPreset,
    /// Grey of the construction lines in %K (default 15).
    pub construction_grey_k: u8,
    /// Fraction of the Design's Breaks marked at L3, in canonical Pivot order
    /// (default 0.5; the count is rounded half away from zero).
    pub partial_breaks: f64,
    /// PDF Info `/Creator`; default `"Knotwork {version}"`.
    pub generator: Option<String>,
    /// The typeface of the text: the stroke font as paths
    /// (default), or an embedded font set as PDF text. Strand numbers on the
    /// answer key are stroke glyphs either way (they are part of the drawing).
    pub typeface: Typeface,
}

impl Default for WorksheetSpec {
    fn default() -> Self {
        WorksheetSpec::new(5, 7, Level::L1)
    }
}

impl WorksheetSpec {
    /// A `cols × rows` worksheet at `level` on A4 at 10 mm, with the level's
    /// default steps.
    pub fn new(cols: u32, rows: u32, level: Level) -> WorksheetSpec {
        WorksheetSpec {
            paper: Paper::a4(),
            pitch_mm: 10.0,
            cols,
            rows,
            steps_shown: level.default_steps(),
            level,
            answer_key: false,
            check_bar: true,
            header: WorksheetHeader::default(),
            a11y: A11yPreset::Default,
            construction_grey_k: 15,
            partial_breaks: 0.5,
            generator: Some(format!("Knotwork {}", env!("CARGO_PKG_VERSION"))),
            typeface: Typeface::Stroke,
        }
    }

    /// The same spec at another level with that level's default steps.
    pub fn at_level(&self, level: Level) -> WorksheetSpec {
        WorksheetSpec { level, steps_shown: level.default_steps(), ..self.clone() }
    }

    /// A set: the three levels, differing only in `level` and its
    /// default `steps_shown`.
    pub fn set(&self) -> [WorksheetSpec; 3] {
        Level::ALL.map(|l| self.at_level(l))
    }

    /// The steps actually drawn: `steps_shown` clamped to `1 ..= max`.
    pub fn steps(&self) -> u8 {
        self.steps_shown.clamp(1, self.level.max_steps())
    }
}

/// What the answer key states (the inputs of [`WorksheetText::answer`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorksheetAnswer {
    /// Level of the page.
    pub level: Level,
    /// Cells across.
    pub cols: u32,
    /// Cells down.
    pub rows: u32,
    /// Strands of the answer Design (the plait at L1/L2, the Design at L3).
    pub strands: u32,
    /// Strands of the plait.
    pub plait_strands: u32,
    /// `gcd(cols, rows)`.
    pub gcd: u32,
    /// Active Breaks of the answer Design.
    pub breaks: u32,
    /// `strands ≡ gcd + Breaks (mod 2)` when the parity law applies.
    pub parity: Option<bool>,
}

/// The localised text of a worksheet in one language (message ids in brackets).
/// Fab substitutes nothing: every string is final.
pub trait WorksheetText {
    /// `worksheet-title`.
    fn title(&self) -> String;
    /// `worksheet-answer-key`, appended to the title on the answer page.
    fn answer_key(&self) -> String;
    /// `worksheet-name`.
    fn name(&self) -> String;
    /// `worksheet-class`.
    fn class(&self) -> String;
    /// `worksheet-date`.
    fn date(&self) -> String;
    /// `worksheet-prompt-l{1,2,3}`; `target` is the strand count of the
    /// Design L3 asks for.
    fn prompt(&self, level: Level, target: u32) -> String;
    /// `worksheet-level-N`.
    fn level(&self, level: Level) -> String;
    /// The grid size (`{cols} × {rows} cells`).
    fn grid_size(&self, cols: u32, rows: u32) -> String;
    /// `worksheet-check-bar`.
    fn check_bar(&self) -> String;
    /// `worksheet-alt-grid`.
    fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String;
    /// `format_counts` for the answer Design: the same lines as the
    /// Counts panel.
    fn counts(&self, design: &Design, knot: &Knot) -> Vec<String>;
    /// The prompt's answer, printed in a box.
    fn answer(&self, a: &WorksheetAnswer) -> String;
    /// `worksheet-alt-answer` (the strands sentence).
    fn alt_answer(&self, a: &WorksheetAnswer) -> String;
    /// The BCP 47 tag of the language (`en`, `cy`, `hu-HU`), for the PDF's
    /// `/Lang`; `None` leaves the document untagged.
    fn lang(&self) -> Option<String> {
        None
    }
}

/// Formats a pitch in mm: up to 2 decimals, no trailing zeros.
pub fn format_mm(v: f64) -> String {
    knotwork_geom::format_number(v, 2)
}

fn plural(n: u32, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The built-in English text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnglishText;

impl WorksheetText for EnglishText {
    fn lang(&self) -> Option<String> {
        Some("en".into())
    }
    fn title(&self) -> String {
        "Celtic knot: count the strands".into()
    }
    fn answer_key(&self) -> String {
        "answer key".into()
    }
    fn name(&self) -> String {
        "Name".into()
    }
    fn class(&self) -> String {
        "Class".into()
    }
    fn date(&self) -> String {
        "Date".into()
    }
    fn prompt(&self, level: Level, target: u32) -> String {
        match level {
            Level::L1 => "Join the dots with diagonals and finish the plait. How many strands?".into(),
            Level::L2 => "Finish the arches and weave over-under. Count the strands and write gcd(p,\u{a0}q).".into(),
            Level::L3 => format!(
                "Half the Breaks are marked. Add the rest so the knot has {}. Check: strands ≡ gcd + Breaks (mod\u{a0}2).",
                plural(target, "strand", "strands")
            ),
        }
    }
    fn level(&self, level: Level) -> String {
        format!("Level {}", level.number())
    }
    fn grid_size(&self, cols: u32, rows: u32) -> String {
        format!("{cols} × {rows} cells")
    }
    fn check_bar(&self) -> String {
        "10 mm - measure to check the print is true size".into()
    }
    fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String {
        format!("A dot grid of {cols} by {rows} cells at {} mm.", format_mm(pitch_mm))
    }
    fn counts(&self, design: &Design, knot: &Knot) -> Vec<String> {
        english_counts(design, knot)
    }
    fn answer(&self, a: &WorksheetAnswer) -> String {
        let s = plural(a.strands, "strand", "strands");
        match a.level {
            Level::L1 => format!("Answer: {s}."),
            Level::L2 => format!("Answer: {s}; gcd({},\u{a0}{})\u{a0}=\u{a0}{}.", a.cols, a.rows, a.gcd),
            Level::L3 => match a.parity {
                Some(_) => format!(
                    "Answer: {s}; {}\u{a0}≡\u{a0}{}\u{a0}+\u{a0}{}\u{a0}(mod\u{a0}2).",
                    a.strands, a.gcd, a.breaks
                ),
                None => format!("Answer: {s}."),
            },
        }
    }
    fn alt_answer(&self, a: &WorksheetAnswer) -> String {
        format!("The finished knot has {}, numbered on the drawing.", plural(a.strands, "strand", "strands"))
    }
}

/// English `format_counts`: the grid size, the counts line of the
/// construction-sheet caption (the app's `counts_caption` wording) and the
/// theorem or parity line.
pub fn english_counts(design: &Design, knot: &Knot) -> Vec<String> {
    let e = knot.explain(design);
    let mut out = Vec::new();
    for f in &e.facts {
        if let Fact::GridSize { cols, rows, .. } = f {
            out.push(format!("{cols} × {rows} cells"));
        }
    }
    let c = knot.counts();
    out.push(format!(
        "{}, {}, {}",
        plural(c.strands as u32, "Strand", "Strands"),
        plural(c.crossings as u32, "Crossing", "Crossings"),
        plural(c.regions as u32, "Region", "Regions")
    ));
    for f in &e.facts {
        match f {
            Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p, q, value, .. } => {
                out.push(format!("Plait: strands = gcd({p},\u{a0}{q})\u{a0}=\u{a0}{value}"));
            }
            Fact::Parity { applies: true, strands, gcd, breaks, .. } if *breaks > 0 => {
                out.push(format!(
                    "Parity: {strands}\u{a0}≡\u{a0}{gcd}\u{a0}+\u{a0}{breaks}\u{a0}(mod\u{a0}2), {}",
                    plural(*breaks, "Break", "Breaks")
                ));
            }
            _ => {}
        }
    }
    out
}

/// Drawing layers of a worksheet page, in drawing order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorksheetLayer {
    /// The page background (Dyslexia preset only).
    Background,
    /// Title, field rules and the prompt.
    Header,
    /// Pre-drawn construction (Bain steps 2–4) at `construction_grey_k`.
    Construction,
    /// Primary and secondary dots.
    Dots,
    /// Break marks (L3).
    Breaks,
    /// The finished knot and its strand numbers (answer key).
    Answer,
    /// Level, grid size and alt-text caption.
    Footer,
    /// The check bar (one path, exactly 10 mm, with end ticks) and its label.
    CheckBar,
}

impl WorksheetLayer {
    /// The layer name, `worksheet/…`.
    pub const fn name(self) -> &'static str {
        match self {
            WorksheetLayer::Background => "worksheet/background",
            WorksheetLayer::Header => "worksheet/header",
            WorksheetLayer::Construction => "worksheet/construction",
            WorksheetLayer::Dots => "worksheet/dots",
            WorksheetLayer::Breaks => "worksheet/breaks",
            WorksheetLayer::Answer => "worksheet/answer",
            WorksheetLayer::Footer => "worksheet/footer",
            WorksheetLayer::CheckBar => "worksheet/checkbar",
        }
    }
}

/// What a text run says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextRole {
    /// The title (with the answer-key suffix on the answer page).
    Title,
    /// The Name label.
    Name,
    /// The Class label.
    Class,
    /// The Date label.
    Date,
    /// The level's prompt.
    Prompt,
    /// Level and grid size.
    Level,
    /// The alt text printed as a caption.
    Alt,
    /// The check-bar label.
    CheckBar,
    /// A `format_counts` line.
    Counts,
    /// The prompt's answer.
    Answer,
    /// A Strand number on the answer key.
    StrandNumber,
}

/// One line of text before it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// What it is.
    pub role: TextRole,
    /// Index of the language ([`WorksheetText`]) it came from; 0 = primary.
    pub lang: usize,
    /// The text.
    pub text: String,
    /// Left end of the baseline, page mm.
    pub at: Point,
    /// Cap height, mm.
    pub height_mm: f64,
    /// Face.
    pub face: Face,
    /// Ink.
    pub colour: Rgba,
    /// Layer it is drawn on.
    pub layer: WorksheetLayer,
    /// Width of the run, mm, in the typeface it is set in.
    pub width_mm: f64,
    /// Set as PDF text in the embedded typeface — then it is not
    /// among the page's `items`; false for a run drawn as stroke paths.
    pub text_object: bool,
}

impl TextRun {
    /// Width of the run, mm.
    pub fn width(&self) -> f64 {
        self.width_mm
    }
}

/// One drawn path of a worksheet page, in page mm.
#[derive(Clone, Debug, PartialEq)]
pub struct WorksheetItem {
    /// Layer.
    pub layer: WorksheetLayer,
    /// Geometry, page mm.
    pub path: BezPath,
    /// Paint (widths in mm).
    pub paint: ResolvedPaint,
}

/// What a page is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageKind {
    /// The pupil's page.
    Pupil(Level),
    /// The answer key of that level.
    AnswerKey(Level),
}

/// One planned worksheet page (page mm, origin top-left, +y down).
#[derive(Clone, Debug, PartialEq)]
pub struct WorksheetPage {
    /// Pupil page or answer key.
    pub kind: PageKind,
    /// Page size.
    pub size_mm: Size,
    /// Page background.
    pub background: Rgba,
    /// Line spacing used (multiple of the em).
    pub line_spacing: f64,
    /// Letter spacing of an embedded typeface, em ([`A11yPreset::letter_em`]).
    pub letter_em: f64,
    /// Word spacing of an embedded typeface, em ([`A11yPreset::word_em`]).
    pub word_em: f64,
    /// Header band (printable width, at least [`SHEET_HEADER_MM`] tall).
    pub header: Rect,
    /// Footer band (at least [`SHEET_FOOTER_MM`] tall).
    pub footer: Rect,
    /// The grid field between them.
    pub field: Rect,
    /// The grid: primary dot `(0, 0)` to `(cols, rows)`, true scale.
    pub grid: Rect,
    /// Every text run, in reading order.
    pub texts: Vec<TextRun>,
    /// Every path, in drawing order (texts included, as strokes — except
    /// runs with [`TextRun::text_object`], which the PDF writer sets as text).
    pub items: Vec<WorksheetItem>,
    /// Characters of the page's text that neither the embedded typeface nor
    /// the stroke font can draw (`fab-warn-glyph-missing`), each once.
    pub glyphs_missing: Vec<char>,
}

impl WorksheetPage {
    /// The items of one layer.
    pub fn layer(&self, l: WorksheetLayer) -> impl Iterator<Item = &WorksheetItem> {
        self.items.iter().filter(move |i| i.layer == l)
    }

    /// Number of dots drawn.
    pub fn dot_count(&self) -> usize {
        self.layer(WorksheetLayer::Dots).count()
    }

    /// Length of the check bar (its first segment), mm.
    pub fn check_bar_mm(&self) -> Option<f64> {
        let bar = self.layer(WorksheetLayer::CheckBar).next()?;
        bar.path.segments().next().map(|s| s.arclen(1e-9))
    }

    /// The texts of a role, in order.
    pub fn texts_of(&self, role: TextRole) -> impl Iterator<Item = &TextRun> {
        self.texts.iter().filter(move |t| t.role == role)
    }
}

/// A planned worksheet (or set): pages in print order and the report.
#[derive(Clone, Debug, PartialEq)]
pub struct WorksheetLayout {
    /// Pupil pages first, then answer keys.
    pub pages: Vec<WorksheetPage>,
    /// The Validation report (`Purpose::Print`, Profile `worksheet`).
    pub report: ValidationReport,
    /// PDF title (the primary title).
    pub title: String,
    /// The typeface the text is set in.
    pub typeface: Typeface,
    /// BCP 47 tag of the primary language, for the PDF's `/Lang`, when the
    /// caller's [`WorksheetText`] gives one.
    pub lang: Option<String>,
}

// ── geometry helpers ───────────────────────────────────────────────────────

fn stroke_paint(c: Rgba, w: f64, cap: LineCap) -> ResolvedPaint {
    ResolvedPaint { linejoin: LineJoin::Round, ..ResolvedPaint::stroke(c, w, cap) }
}

fn grey(k: f64) -> Rgba {
    knotwork_render::grey_k(k).opaque()
}

fn line(a: Point, b: Point) -> BezPath {
    let mut p = BezPath::new();
    p.move_to(a);
    p.line_to(b);
    p
}

/// The check bar path: `M x0 y L x0+10 y` plus 3 mm end ticks centred on it.
fn check_bar_path(origin: Point) -> BezPath {
    let mut p = line(origin, origin + Vec2::new(CHECK_BAR_MM, 0.0));
    for x in [0.0, CHECK_BAR_MM] {
        p.move_to(origin + Vec2::new(x, -1.5));
        p.line_to(origin + Vec2::new(x, 1.5));
    }
    p
}

/// Text placement state: runs go to `texts`, their strokes to `items` — or,
/// in an embedded typeface, the run alone (the PDF writer sets it as text).
struct Pen<'a> {
    face: Face,
    spacing: f64,
    typeface: &'a Typeface,
    letter_em: f64,
    word_em: f64,
    texts: &'a mut Vec<TextRun>,
    items: &'a mut Vec<WorksheetItem>,
    /// Characters neither the embedded face nor the stroke font can draw.
    missing: &'a mut Vec<char>,
}

impl Pen<'_> {
    /// Baseline-to-baseline advance for cap height `h`.
    fn advance(&self, h: f64) -> f64 {
        h / 0.7 * self.spacing
    }

    /// Strand numbers are part of the drawing and stay stroke glyphs.
    fn as_text(&self, role: TextRole) -> bool {
        self.typeface.embedded().is_some() && role != TextRole::StrandNumber
    }

    /// Width of `text` at cap height `h` in the typeface a run of `role` and
    /// `lang` is set in.
    fn measure(&self, role: TextRole, lang: usize, text: &str, h: f64) -> f64 {
        match self.typeface.embedded() {
            Some(f) if self.as_text(role) => {
                embedded_width(f.metrics(), text, h, lang > 0, self.letter_em, self.word_em, self.face)
            }
            _ => text_width(text, h, self.face),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, role: TextRole, lang: usize, text: String, at: Point, h: f64, layer: WorksheetLayer) {
        let second = lang > 0;
        let text_object = self.as_text(role);
        let width_mm = self.measure(role, lang, &text, h);
        // A lighter weight sets the second language where the face has one;
        // the stroke font (and a face without the axis) greys it instead.
        let light_weight = text_object && self.typeface.embedded().is_some_and(|f| f.metrics().has_light());
        let colour = if second && !light_weight { grey(SECOND_GREY_K) } else { Rgba::BLACK };
        if text_object {
            let metrics = self.typeface.embedded().map(EmbeddedFont::metrics).expect("an embedded face");
            for c in text.chars() {
                if !c.is_whitespace()
                    && metrics.glyph(c).is_none()
                    && !has_stroke_glyph(c, self.face)
                    && !self.missing.contains(&c)
                {
                    self.missing.push(c);
                }
            }
        } else {
            let path = stroke_text_face(at, &text, h, self.face);
            let mut w = self.face.stroke_mm(h);
            if second {
                w *= 0.75;
            }
            if !path.elements().is_empty() {
                self.items.push(WorksheetItem { layer, path, paint: stroke_paint(colour, w, LineCap::Round) });
            }
        }
        self.texts.push(TextRun {
            role,
            lang,
            text,
            at,
            height_mm: h,
            face: self.face,
            colour,
            layer,
            width_mm,
            text_object,
        });
    }

    /// Wrapped paragraph from baseline `y`; returns the next baseline.
    #[allow(clippy::too_many_arguments)]
    fn para(
        &mut self,
        role: TextRole,
        lang: usize,
        text: &str,
        x: f64,
        y: f64,
        h: f64,
        max_w: f64,
        layer: WorksheetLayer,
    ) -> f64 {
        let mut y = y;
        let lines = wrap_by(text, max_w, |s| self.measure(role, lang, s, h));
        for l in lines {
            self.run(role, lang, l, Point::new(x, y), h, layer);
            y += self.advance(h);
        }
        y
    }
}

/// Width of `text` in an embedded face at cap height `h`: the glyph advances
/// (a character the face lacks takes the stroke font's), letter spacing
/// between glyphs and word spacing at spaces. The font size is `h` over the
/// face's cap height, so Stroke and Embedded share baselines.
pub(crate) fn embedded_width(
    m: &dyn crate::typeface::TextMetrics,
    text: &str,
    h: f64,
    light: bool,
    letter_em: f64,
    word_em: f64,
    fallback: Face,
) -> f64 {
    let em = h / m.cap_height_em().max(1e-6);
    let mut w = 0.0;
    let mut n = 0usize;
    for c in text.chars() {
        let adv = if m.glyph(c).is_some() {
            m.advance_em(c, light) * em
        } else {
            // The stroke fallback's advance on its 4 × 6 grid.
            fallback.advance() / 6.0 * h
        };
        w += adv + letter_em * em;
        if c == ' ' || c == '\u{a0}' {
            w += word_em * em;
        }
        n += 1;
    }
    if n > 0 {
        w -= letter_em * em;
    }
    w
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Cells on either side of a Pivot (doubled coordinates).
fn pivot_cells(x: i32, y: i32) -> [(i32, i32); 2] {
    if x.rem_euclid(2) == 0 {
        // On a vertical cell side: west and east neighbours.
        let r = (y - 1) / 2;
        [(x / 2 - 1, r), (x / 2, r)]
    } else {
        let c = (x - 1) / 2;
        [(c, y / 2 - 1), (c, y / 2)]
    }
}

fn worksheet_style(pitch: f64) -> Style {
    Style {
        family: Some(CurveFamily::ArcLine(AlParams::default())),
        cell: Quantity::mm(pitch),
        colouring: Colouring::Single(Rgba::WHITE),
        background: Some(Rgba::WHITE),
        ..Style::default()
    }
}

fn lay_out(design: &Design, pitch: f64) -> Result<(Knot, Scene, Style), Error> {
    let style = worksheet_style(pitch);
    let knot = design.weave().map_err(|_| Error::Internal("worksheet design does not weave"))?;
    let opts = LayoutOptions { mode: Some(GeometryMode::Painted), ..LayoutOptions::default() };
    let scene =
        layout(&knot, design, &style, Purpose::Print, &opts).map_err(|_| Error::Internal("worksheet layout failed"))?;
    Ok((knot, scene, style))
}

/// Scene mm → page mm: the Scene's grid origin (its top-left primary dot)
/// onto the page grid's origin.
fn scene_to_page(scene: &Scene, grid: Rect) -> Vec2 {
    let o = scene
        .construction
        .as_ref()
        .and_then(|c| c.primary_dots.iter().copied().reduce(|a, b| Point::new(a.x.min(b.x), a.y.min(b.y))))
        .unwrap_or(scene.bounds.origin());
    grid.origin() - o
}

// ── the model ──────────────────────────────────────────────────────────────

struct Grid<'a> {
    cols: u32,
    rows: u32,
    pitch: f64,
    source: Option<&'a GridSource>,
}

impl Grid<'_> {
    fn live(&self, c: i32, r: i32) -> bool {
        if c < 0 || r < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return false;
        }
        self.source.is_none_or(|g| g.is_live(Cell::new(c as u32, r as u32)))
    }

    fn at(&self, origin: Point, x: i32, y: i32) -> Point {
        origin + Vec2::new(f64::from(x) * 0.5 * self.pitch, f64::from(y) * 0.5 * self.pitch)
    }

    /// Live cells adjacent to a Pivot: 2 = interior, 1 = on the perimeter.
    fn pivot_live(&self, x: i32, y: i32) -> usize {
        pivot_cells(x, y).iter().filter(|(c, r)| self.live(*c, *r)).count()
    }

    fn dots(&self, origin: Point) -> (Vec<Point>, Vec<Point>) {
        let mut primary = Vec::new();
        for j in 0..=self.rows as i32 {
            for i in 0..=self.cols as i32 {
                if self.live(i - 1, j - 1) || self.live(i, j - 1) || self.live(i - 1, j) || self.live(i, j) {
                    primary.push(self.at(origin, 2 * i, 2 * j));
                }
            }
        }
        let mut secondary = Vec::new();
        for j in 0..self.rows as i32 {
            for i in 0..self.cols as i32 {
                if self.live(i, j) {
                    secondary.push(self.at(origin, 2 * i + 1, 2 * j + 1));
                }
            }
        }
        (primary, secondary)
    }

    /// Diamond sides of every live cell, split into (diagonals, extensions).
    fn diamonds(&self, origin: Point) -> (BezPath, BezPath) {
        let mut diag = BezPath::new();
        let mut ext = BezPath::new();
        for j in 0..self.rows as i32 {
            for i in 0..self.cols as i32 {
                if !self.live(i, j) {
                    continue;
                }
                let (cx, cy) = (2 * i + 1, 2 * j + 1);
                let mids = [(cx, cy - 1), (cx + 1, cy), (cx, cy + 1), (cx - 1, cy)];
                for k in 0..4 {
                    let (a, b) = (mids[k], mids[(k + 1) % 4]);
                    let interior = self.pivot_live(a.0, a.1) == 2 && self.pivot_live(b.0, b.1) == 2;
                    let target = if interior { &mut diag } else { &mut ext };
                    target.move_to(self.at(origin, a.0, a.1));
                    target.line_to(self.at(origin, b.0, b.1));
                }
            }
        }
        (diag, ext)
    }
}

/// Active Breaks of a Grid in canonical Pivot order.
fn active_breaks(g: &GridSource) -> Vec<(Pivot, Break)> {
    g.breaks.iter().filter(|(p, b)| **b != Break::None && g.is_active_pivot(**p)).map(|(p, b)| (*p, *b)).collect()
}

fn too_large(spec: &WorksheetSpec, cols: u32, rows: u32, field: Rect) -> ValidationReport {
    let pitch = spec.pitch_mm;
    let max = |len: f64| if pitch > 0.0 { libm::floor(len / pitch + 1e-9).max(0.0) as i64 } else { 0 };
    let (w, h) = (f64::from(cols) * pitch, f64::from(rows) * pitch);
    let mut r = ValidationReport::new(Purpose::Print, "worksheet", [w, h]);
    let mut params = Params::new();
    params.insert(Cow::Borrowed("max_cols"), Param::Int(max(field.width())));
    params.insert(Cow::Borrowed("max_rows"), Param::Int(max(field.height())));
    params.insert(Cow::Borrowed("pitch"), Param::Quantity(Measure::mm(pitch)));
    let overflow_w = w / field.width().max(1e-9) >= h / field.height().max(1e-9);
    r.issues.push(Issue {
        code: CheckCode::C05,
        severity: Severity::Error,
        message_id: Cow::Borrowed("worksheet-grid-too-large"),
        params,
        location: Location::Global,
        measured: Some(Measure::mm(if overflow_w { w } else { h })),
        limit: Some(Measure::mm(if overflow_w { field.width() } else { field.height() })),
        fixes: Vec::new(),
    });
    r.finish();
    r
}

fn refuse(id: &'static str, params: Params, size: [f64; 2]) -> Error {
    let mut r = ValidationReport::new(Purpose::Print, "worksheet", size);
    r.issues.push(Issue {
        code: CheckCode::C05,
        severity: Severity::Error,
        message_id: Cow::Borrowed(id),
        params,
        location: Location::Global,
        measured: None,
        limit: None,
        fixes: Vec::new(),
    });
    r.finish();
    Error::Blocked(Box::new(r))
}

/// Header and footer content of one page, laid out from the printable area.
struct Frame {
    header: Rect,
    footer: Rect,
    field: Rect,
}

/// The footer, bottom-up: level and grid size, the alt-text caption, the
/// check bar with its label (languages joined by `" / "`). Returns its height.
fn footer_rows(
    pen: &mut Pen<'_>,
    p: Rect,
    spec: &WorksheetSpec,
    texts: &[&dyn WorksheetText],
    level_line: &[String],
    alt: &[String],
) -> f64 {
    let adv = pen.advance(SMALL_MM);
    let bar_base = p.y1 - 1.0;
    let fits = |s: &str, w: f64| pen.measure(TextRole::Level, 0, s, SMALL_MM) <= w;
    // Languages share a line (" / ") when it fits, else one line each.
    let mut lines: Vec<(TextRole, usize, String, WorksheetLayer)> = Vec::new();
    for (role, parts) in [(TextRole::Level, level_line), (TextRole::Alt, alt)] {
        let joined = parts.join(" / ");
        if fits(&joined, p.width()) {
            lines.push((role, 0, joined, WorksheetLayer::Footer));
        } else {
            lines.extend(parts.iter().enumerate().map(|(k, s)| (role, k, s.clone(), WorksheetLayer::Footer)));
        }
    }
    let mut bar_label: Vec<(usize, String)> = Vec::new();
    if spec.check_bar {
        let label: Vec<String> = texts.iter().map(|t| t.check_bar()).collect();
        let joined = label.join(" / ");
        if fits(&joined, p.width() - CHECK_BAR_MM - 4.0) {
            bar_label.push((0, joined));
        } else {
            // The primary beside the bar, the others on the lines above it.
            for (k, s) in label.into_iter().enumerate().skip(1) {
                lines.push((TextRole::CheckBar, k, s, WorksheetLayer::CheckBar));
            }
            bar_label.push((0, texts[0].check_bar()));
        }
    }
    let rows = lines.len() + usize::from(spec.check_bar);
    let mut y = bar_base - adv * (rows as f64 - 1.0);
    let top = y - SMALL_MM - 2.0;
    // The bar first, so it is the first item of its layer.
    if spec.check_bar {
        let bar_y = bar_base - 0.5 * SMALL_MM;
        pen.items.push(WorksheetItem {
            layer: WorksheetLayer::CheckBar,
            path: check_bar_path(Point::new(p.x0, bar_y)),
            paint: stroke_paint(Rgba::BLACK, RULE_MM, LineCap::Butt),
        });
    }
    for (role, k, s, layer) in lines {
        pen.run(role, k, s, Point::new(p.x0, y), SMALL_MM, layer);
        y += adv;
    }
    for (k, s) in bar_label {
        let at = Point::new(p.x0 + CHECK_BAR_MM + 4.0, bar_base);
        pen.run(TextRole::CheckBar, k, s, at, SMALL_MM, WorksheetLayer::CheckBar);
    }
    p.y1 - top
}

fn title_lines(spec: &WorksheetSpec, texts: &[&dyn WorksheetText], answer: bool) -> Vec<String> {
    texts
        .iter()
        .map(|t| {
            let base = spec.header.title.clone().unwrap_or_else(|| t.title());
            if answer { format!("{base} - {}", t.answer_key()) } else { base }
        })
        .collect()
}

/// Draws the titles from the printable top; returns the next body baseline.
fn titles(pen: &mut Pen<'_>, p: Rect, lines: &[String]) -> f64 {
    let mut y = p.y0 + TITLE_MM;
    let mut first = true;
    for (k, s) in lines.iter().enumerate() {
        let h = if k == 0 { TITLE_MM } else { TITLE_MM * 0.6 };
        for l in wrap_by(s, p.width(), |t| pen.measure(TextRole::Title, k, t, h)) {
            if !first {
                y += pen.advance(h);
            }
            first = false;
            pen.run(TextRole::Title, k, l, Point::new(p.x0, y), h, WorksheetLayer::Header);
        }
    }
    y + pen.advance(BODY_MM) + 1.0
}

/// The pupil header: titles, the Name/Class/Date rules, the prompt. Returns
/// the header height.
fn pupil_header(pen: &mut Pen<'_>, p: Rect, spec: &WorksheetSpec, texts: &[&dyn WorksheetText], target: u32) -> f64 {
    let mut y = titles(pen, p, &title_lines(spec, texts, false));
    // Field rules in columns.
    let fields: Vec<(TextRole, fn(&dyn WorksheetText) -> String)> = [
        (spec.header.name, TextRole::Name, (|t: &dyn WorksheetText| t.name()) as fn(&dyn WorksheetText) -> String),
        (spec.header.class, TextRole::Class, |t: &dyn WorksheetText| t.class()),
        (spec.header.date, TextRole::Date, |t: &dyn WorksheetText| t.date()),
    ]
    .into_iter()
    .filter(|(on, _, _)| *on)
    .map(|(_, r, f)| (r, f))
    .collect();
    if !fields.is_empty() {
        // Name gets two shares of the width, the others one.
        let shares: Vec<f64> = fields.iter().map(|(r, _)| if *r == TextRole::Name { 2.0 } else { 1.0 }).collect();
        let total: f64 = shares.iter().sum();
        let gap = 5.0;
        let mut x = p.x0;
        let mut lowest = y;
        for ((role, f), share) in fields.iter().zip(&shares) {
            let col_w = (p.width() - gap * (fields.len() as f64 - 1.0)) * share / total;
            let mut label_w: f64 = 0.0;
            let mut yy = y;
            for (k, t) in texts.iter().enumerate() {
                let h = if k == 0 { BODY_MM } else { BODY_MM * SECOND_SCALE };
                let s = f(*t);
                label_w = label_w.max(pen.measure(*role, k, &s, h));
                pen.run(*role, k, s, Point::new(x, yy), h, WorksheetLayer::Header);
                yy += pen.advance(h);
            }
            let x_rule = (x + label_w + 2.0).min(x + col_w - 10.0);
            pen.items.push(WorksheetItem {
                layer: WorksheetLayer::Header,
                path: line(Point::new(x_rule, y + 0.5), Point::new(x + col_w, y + 0.5)),
                paint: stroke_paint(Rgba::BLACK, RULE_MM, LineCap::Butt),
            });
            lowest = lowest.max(yy);
            x += col_w + gap;
        }
        y = lowest + 1.0;
    }
    // The prompt.
    for (k, t) in texts.iter().enumerate() {
        let h = if k == 0 { BODY_MM } else { BODY_MM * SECOND_SCALE };
        y = pen.para(TextRole::Prompt, k, &t.prompt(spec.level, target), p.x0, y, h, p.width(), WorksheetLayer::Header);
    }
    (y - BODY_MM - p.y0 + 4.0).max(SHEET_HEADER_MM)
}

/// The answer header: titles, the counts block, then the answer in a box.
/// Returns the header height.
fn answer_header(
    pen: &mut Pen<'_>,
    p: Rect,
    spec: &WorksheetSpec,
    texts: &[&dyn WorksheetText],
    counts: &[Vec<String>],
    answer: &WorksheetAnswer,
) -> f64 {
    let mut y = titles(pen, p, &title_lines(spec, texts, true));
    for (k, lines) in counts.iter().enumerate() {
        let h = if k == 0 { BODY_MM } else { BODY_MM * SECOND_SCALE };
        for l in lines {
            y = pen.para(TextRole::Counts, k, l, p.x0, y, h, p.width(), WorksheetLayer::Header);
        }
    }
    let pad = 2.0;
    let y0 = y + pad;
    let mut yb = y0;
    for (k, t) in texts.iter().enumerate() {
        let h = if k == 0 { BODY_MM } else { BODY_MM * SECOND_SCALE };
        yb = pen.para(
            TextRole::Answer,
            k,
            &t.answer(answer),
            p.x0 + pad,
            yb,
            h,
            p.width() - 2.0 * pad,
            WorksheetLayer::Header,
        );
    }
    let box_rect = Rect::new(p.x0, y0 - BODY_MM - pad, p.x1, yb - pen.advance(BODY_MM) + pad + 1.0);
    pen.items.push(WorksheetItem {
        layer: WorksheetLayer::Header,
        path: box_rect.to_path(0.1),
        paint: stroke_paint(Rgba::BLACK, 0.35, LineCap::Butt),
    });
    (box_rect.y1 + 3.0 - p.y0).max(SHEET_HEADER_MM)
}

/// Places the grid in the field; refuses when it does not fit.
fn place(spec: &WorksheetSpec, cols: u32, rows: u32, frame: &Frame) -> Result<Rect, Error> {
    let (w, h) = (f64::from(cols) * spec.pitch_mm, f64::from(rows) * spec.pitch_mm);
    if w > frame.field.width() + 1e-3 || h > frame.field.height() + 1e-3 {
        return Err(Error::Blocked(Box::new(too_large(spec, cols, rows, frame.field))));
    }
    let c = frame.field.center();
    Ok(Rect::from_origin_size(Point::new(c.x - 0.5 * w, c.y - 0.5 * h), Size::new(w, h)))
}

struct Prepared<'a> {
    cols: u32,
    rows: u32,
    design: Design,
    grid_src: Option<&'a GridSource>,
    breaks: Vec<(Pivot, Break)>,
    plait: (Knot, Scene),
    full: (Knot, Scene),
    full_style: Style,
    plait_style: Style,
}

fn prepare<'a>(spec: &WorksheetSpec, design: Option<&'a Design>) -> Result<Prepared<'a>, Error> {
    let size = [f64::from(spec.cols) * spec.pitch_mm, f64::from(spec.rows) * spec.pitch_mm];
    if !(spec.pitch_mm.is_finite() && (MIN_PITCH_MM..=MAX_PITCH_MM).contains(&spec.pitch_mm)) {
        let mut p = Params::new();
        p.insert(Cow::Borrowed("pitch"), Param::Quantity(Measure::mm(spec.pitch_mm)));
        p.insert(Cow::Borrowed("min"), Param::Quantity(Measure::mm(MIN_PITCH_MM)));
        p.insert(Cow::Borrowed("max"), Param::Quantity(Measure::mm(MAX_PITCH_MM)));
        return Err(refuse("worksheet-pitch-range", p, size));
    }
    let (cols, rows, design, grid_src) = match design {
        Some(d) => {
            let Some(g) = d.as_grid().filter(|g| g.rows.is_integer()) else {
                return Err(refuse("worksheet-unsupported-source", Params::new(), size));
            };
            (g.cols, g.rows.floor(), d.clone(), Some(g))
        }
        None => (spec.cols, spec.rows, Design::grid(GridSource::new(spec.cols, spec.rows)), None),
    };
    if cols == 0 || rows == 0 {
        return Err(refuse("worksheet-unsupported-source", Params::new(), size));
    }
    let breaks = grid_src.map(active_breaks).unwrap_or_default();
    let plait_design = design.without_breaks();
    let (pk, ps, plait_style) = lay_out(&plait_design, spec.pitch_mm)?;
    let (fk, fs, full_style) = lay_out(&design, spec.pitch_mm)?;
    Ok(Prepared { cols, rows, design, grid_src, breaks, plait: (pk, ps), full: (fk, fs), full_style, plait_style })
}

fn answer_of(level: Level, prep: &Prepared<'_>) -> WorksheetAnswer {
    let (knot, design) = match level {
        Level::L3 => (&prep.full.0, &prep.design),
        _ => (&prep.plait.0, &prep.design),
    };
    let strands = knot.counts().strands as u32;
    let plait_strands = prep.plait.0.counts().strands as u32;
    let mut parity = None;
    let mut breaks = 0;
    if level == Level::L3 {
        breaks = prep.breaks.len() as u32;
        for f in knot.explain(design).facts {
            if let Fact::Parity { applies: true, holds, .. } = f {
                parity = Some(holds);
            }
        }
    }
    WorksheetAnswer {
        level,
        cols: prep.cols,
        rows: prep.rows,
        strands,
        plait_strands,
        gcd: gcd(prep.cols, prep.rows),
        breaks,
        parity,
    }
}

fn frame_for(p: Rect, header_h: f64, footer_h: f64) -> Frame {
    let header = Rect::new(p.x0, p.y0, p.x1, p.y0 + header_h);
    let footer = Rect::new(p.x0, (p.y1 - footer_h).max(header.y1), p.x1, p.y1);
    Frame { header, footer, field: Rect::new(p.x0, header.y1, p.x1, footer.y0) }
}

fn background_item(size: Size, bg: Rgba) -> Option<WorksheetItem> {
    (bg != Rgba::WHITE).then(|| WorksheetItem {
        layer: WorksheetLayer::Background,
        path: Rect::from_origin_size(Point::ZERO, size).to_path(0.1),
        paint: ResolvedPaint::fill(bg, FillRule::NonZero),
    })
}

fn pupil_page(spec: &WorksheetSpec, prep: &Prepared<'_>, texts: &[&dyn WorksheetText]) -> Result<WorksheetPage, Error> {
    let paper = spec.paper.clone().with_margin(spec.paper.margin_mm.max(SHEET_MARGIN_MM));
    let size = paper.size();
    let p = paper.printable();
    let (mut tx, mut items, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    let mut pen = Pen {
        face: spec.a11y.face(),
        spacing: spec.a11y.line_spacing(),
        typeface: &spec.typeface,
        letter_em: spec.a11y.letter_em(),
        word_em: spec.a11y.word_em(),
        texts: &mut tx,
        items: &mut items,
        missing: &mut missing,
    };
    let target = prep.full.0.counts().strands as u32;
    let header_h = pupil_header(&mut pen, p, spec, texts, target);
    let level_line: Vec<String> =
        texts.iter().map(|t| format!("{} · {}", t.level(spec.level), t.grid_size(prep.cols, prep.rows))).collect();
    let alt: Vec<String> = texts.iter().map(|t| t.alt_grid(prep.cols, prep.rows, spec.pitch_mm)).collect();
    let footer_h = footer_rows(&mut pen, p, spec, texts, &level_line, &alt).max(SHEET_FOOTER_MM);
    let frame = frame_for(p, header_h, footer_h);
    let grid = place(spec, prep.cols, prep.rows, &frame)?;
    let g = Grid { cols: prep.cols, rows: prep.rows, pitch: spec.pitch_mm, source: prep.grid_src };
    let steps = spec.steps();
    let cons = stroke_paint(grey(f64::from(spec.construction_grey_k.min(100))), 0.3, LineCap::Round);
    let mut drawn = Vec::new();
    if steps >= 2 {
        let (diag, ext) = g.diamonds(grid.origin());
        drawn.push(WorksheetItem { layer: WorksheetLayer::Construction, path: diag, paint: cons.clone() });
        if steps >= 3 {
            drawn.push(WorksheetItem { layer: WorksheetLayer::Construction, path: ext, paint: cons.clone() });
        }
    }
    if steps >= 4 {
        let scene = &prep.plait.1;
        let shift = scene_to_page(scene, grid);
        let mut bands = BezPath::new();
        for it in scene.items.iter().filter(|i| i.role == Role::RibbonEdge) {
            let mut path = it.path.clone();
            path.apply_affine(knotwork_geom::kurbo::Affine::translate(shift));
            bands.extend(path);
        }
        drawn.push(WorksheetItem { layer: WorksheetLayer::Construction, path: bands, paint: cons.clone() });
    }
    drawn.retain(|i| !i.path.elements().is_empty());
    // Dots over the construction.
    let (primary, secondary) = g.dots(grid.origin());
    let pr = (0.06 * spec.pitch_mm).clamp(0.35, 1.0);
    let sr = 0.7 * pr;
    let black = ResolvedPaint::fill(Rgba::BLACK, FillRule::NonZero);
    let sec = ResolvedPaint::fill(grey(50.0), FillRule::NonZero);
    for c in &primary {
        drawn.push(WorksheetItem {
            layer: WorksheetLayer::Dots,
            path: Circle::new(*c, pr).to_path(0.01),
            paint: black.clone(),
        });
    }
    for c in &secondary {
        drawn.push(WorksheetItem {
            layer: WorksheetLayer::Dots,
            path: Circle::new(*c, sr).to_path(0.01),
            paint: sec.clone(),
        });
    }
    // Break marks at L3.
    if spec.level == Level::L3 && !prep.breaks.is_empty() {
        let n = libm::round(prep.breaks.len() as f64 * spec.partial_breaks.clamp(0.0, 1.0)) as usize;
        let half = 0.5 * spec.pitch_mm;
        let mark = stroke_paint(Rgba::BLACK, 0.6, LineCap::Round);
        for (pv, b) in prep.breaks.iter().take(n) {
            let c = g.at(grid.origin(), pv.x, pv.y);
            let d = if *b == Break::Horizontal { Vec2::new(half, 0.0) } else { Vec2::new(0.0, half) };
            drawn.push(WorksheetItem { layer: WorksheetLayer::Breaks, path: line(c - d, c + d), paint: mark.clone() });
        }
    }
    let mut all: Vec<WorksheetItem> = background_item(size, spec.a11y.background()).into_iter().collect();
    all.extend(drawn);
    all.extend(items);
    all.sort_by_key(|i| i.layer);
    Ok(WorksheetPage {
        kind: PageKind::Pupil(spec.level),
        size_mm: size,
        background: spec.a11y.background(),
        line_spacing: spec.a11y.line_spacing(),
        letter_em: spec.a11y.letter_em(),
        word_em: spec.a11y.word_em(),
        header: frame.header,
        footer: frame.footer,
        field: frame.field,
        grid,
        texts: tx,
        items: all,
        glyphs_missing: missing,
    })
}

/// A point inside each Strand's ribbon, far from every Crossing, on a
/// straight stretch: where its number goes.
fn number_points(scene: &Scene) -> Vec<(u32, Point)> {
    let mut out = Vec::new();
    for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
        let Some(k) = it.prov.strand else { continue };
        let mut pts: Vec<Point> = Vec::new();
        knotwork_geom::kurbo::flatten(it.path.iter(), 0.02, |el| match el {
            knotwork_geom::kurbo::PathEl::MoveTo(p) | knotwork_geom::kurbo::PathEl::LineTo(p) => pts.push(p),
            _ => {}
        });
        // Resample every 0.25 mm along the polyline.
        let mut samples: Vec<(Point, Vec2)> = Vec::new();
        for w in pts.windows(2) {
            let d = w[1] - w[0];
            let len = d.hypot();
            if len < 1e-9 {
                continue;
            }
            let n = libm::ceil(len / 0.25) as usize;
            for s in 0..n {
                samples.push((w[0] + d * (s as f64 / n as f64), d / len));
            }
        }
        let straight = |i: usize| {
            let (a, b) = (samples[i.saturating_sub(6)].1, samples[(i + 6).min(samples.len() - 1)].1);
            a.dot(b) > 0.999
        };
        let mut best: Option<(f64, Point)> = None;
        for (i, (p, _)) in samples.iter().enumerate() {
            if !straight(i) {
                continue;
            }
            let clear = scene.crossings.iter().map(|c| (c.at - *p).hypot()).fold(f64::INFINITY, f64::min);
            if best.is_none_or(|(b, _)| clear > b + 1e-6) {
                best = Some((clear, *p));
            }
        }
        if let Some((_, p)) = best.or_else(|| samples.first().map(|s| (0.0, s.0))) {
            out.push((k, p));
        }
    }
    out.sort_by_key(|(k, _)| *k);
    out.dedup_by_key(|(k, _)| *k);
    out
}

fn answer_page(
    spec: &WorksheetSpec,
    prep: &Prepared<'_>,
    texts: &[&dyn WorksheetText],
) -> Result<WorksheetPage, Error> {
    let paper = spec.paper.clone().with_margin(spec.paper.margin_mm.max(SHEET_MARGIN_MM));
    let size = paper.size();
    let p = paper.printable();
    let (mut tx, mut items, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    let mut pen = Pen {
        face: spec.a11y.face(),
        spacing: spec.a11y.line_spacing(),
        typeface: &spec.typeface,
        letter_em: spec.a11y.letter_em(),
        word_em: spec.a11y.word_em(),
        texts: &mut tx,
        items: &mut items,
        missing: &mut missing,
    };
    let a = answer_of(spec.level, prep);
    let (knot, scene, style, design) = match spec.level {
        Level::L3 => (&prep.full.0, &prep.full.1, &prep.full_style, prep.design.clone()),
        _ => (&prep.plait.0, &prep.plait.1, &prep.plait_style, prep.design.without_breaks()),
    };
    let counts: Vec<Vec<String>> = texts.iter().map(|t| t.counts(&design, knot)).collect();
    let header_h = answer_header(&mut pen, p, spec, texts, &counts, &a);
    let level_line: Vec<String> =
        texts.iter().map(|t| format!("{} · {}", t.level(spec.level), t.grid_size(prep.cols, prep.rows))).collect();
    let alt: Vec<String> = texts.iter().map(|t| t.alt_answer(&a)).collect();
    let footer_h = footer_rows(&mut pen, p, spec, texts, &level_line, &alt).max(SHEET_FOOTER_MM);
    let frame = frame_for(p, header_h, footer_h);
    let grid = place(spec, prep.cols, prep.rows, &frame)?;
    // The finished knot in black ink (white Ribbons, black outline); halos in
    // the page colour.
    let pspec = PrintSpec { view: View::finished(), ..PrintSpec::default() };
    let style = Style { background: Some(spec.a11y.background()), ..style.clone() };
    let content = crate::content::print_content(scene, &style, &pspec)?;
    let shift = knotwork_geom::kurbo::Affine::translate(scene_to_page(scene, grid));
    let mut drawn = Vec::new();
    for it in content.items {
        if it.layer == knotwork_geom::Layer::Regions {
            continue;
        }
        let mut path = it.path;
        path.apply_affine(shift);
        drawn.push(WorksheetItem { layer: WorksheetLayer::Answer, path, paint: it.paint });
    }
    // Strand numbers, once each, inside the Ribbon.
    let h = (0.55 * scene.width_mm).clamp(0.8, 3.0);
    let face = pen.face;
    for (k, at) in number_points(scene) {
        let s = (k + 1).to_string();
        let w = text_width(&s, h, face);
        let at = shift * at + Vec2::new(-0.5 * w, 0.5 * h);
        pen.run(TextRole::StrandNumber, 0, s, at, h, WorksheetLayer::Answer);
    }
    let mut all: Vec<WorksheetItem> = background_item(size, spec.a11y.background()).into_iter().collect();
    all.extend(drawn);
    all.extend(items);
    all.sort_by_key(|i| i.layer);
    Ok(WorksheetPage {
        kind: PageKind::AnswerKey(spec.level),
        size_mm: size,
        background: spec.a11y.background(),
        line_spacing: spec.a11y.line_spacing(),
        letter_em: spec.a11y.letter_em(),
        word_em: spec.a11y.word_em(),
        header: frame.header,
        footer: frame.footer,
        field: frame.field,
        grid,
        texts: tx,
        items: all,
        glyphs_missing: missing,
    })
}

/// Plans a worksheet: the pupil page and, with `answer_key`, the
/// answer-key page. `design` is the Grid Design whose Breaks L3 marks and
/// whose finished knot the L3 answer key shows (`None` = the plait of
/// `cols × rows`); `texts` are the languages, primary first (one or two).
///
/// Refuses ([`Error::Blocked`], Profile `worksheet`, C05) when the pitch is
/// outside `5 ..= 25` mm (`worksheet-pitch-range`), the Design is not a
/// whole-row Grid (`worksheet-unsupported-source`), or the grid does not fit
/// the field at true scale (`worksheet-grid-too-large` with `max_cols` and
/// `max_rows`) — it never rescales.
pub fn worksheet_layout(
    spec: &WorksheetSpec,
    design: Option<&Design>,
    texts: &[&dyn WorksheetText],
) -> Result<WorksheetLayout, Error> {
    worksheet_set_layout(core::slice::from_ref(spec), design, texts)
}

/// Plans a set: every spec's pupil page, then the answer keys of
/// those with `answer_key`, in the same order — so pages `1..=n` print alone.
pub fn worksheet_set_layout(
    specs: &[WorksheetSpec],
    design: Option<&Design>,
    texts: &[&dyn WorksheetText],
) -> Result<WorksheetLayout, Error> {
    let english = EnglishText;
    let default_texts: [&dyn WorksheetText; 1] = [&english];
    let texts = if texts.is_empty() { &default_texts[..] } else { texts };
    let Some(first) = specs.first() else { return Err(Error::Internal("no worksheet spec")) };
    let mut pages = Vec::new();
    let mut keys = Vec::new();
    let mut prepared: Option<Prepared<'_>> = None;
    for spec in specs {
        // Specs of a set share pitch and Design: lay out once.
        let reuse = prepared.as_ref().is_some_and(|_| spec.pitch_mm == first.pitch_mm);
        if !reuse {
            prepared = Some(prepare(spec, design)?);
        }
        let prep = prepared.as_ref().ok_or(Error::Internal("worksheet not prepared"))?;
        pages.push(pupil_page(spec, prep, texts)?);
        if spec.answer_key {
            keys.push(answer_page(spec, prep, texts)?);
        }
    }
    pages.extend(keys);
    let prep = prepared.as_ref().ok_or(Error::Internal("worksheet not prepared"))?;
    let mut report = ValidationReport::new(
        Purpose::Print,
        "worksheet",
        [f64::from(prep.cols) * first.pitch_mm, f64::from(prep.rows) * first.pitch_mm],
    );
    report.summary.pages = pages.len() as u32;
    report.summary.bed_fit = true;
    let v = &prep.full.1.summary.validity;
    if specs.iter().any(|s| s.level == Level::L3) && prep.breaks.is_empty() {
        // L3 asks the pupil to complete a Design's Breaks; a plait has none.
        report.issues.push(Issue {
            code: CheckCode::S12,
            severity: Severity::Note,
            message_id: Cow::Borrowed("worksheet-l3-no-breaks"),
            params: Params::new(),
            location: Location::Global,
            measured: None,
            limit: None,
            fixes: Vec::new(),
        });
    }
    if v != "alternating" && !v.is_empty() {
        let mut params = Params::new();
        params.insert(Cow::Borrowed("validity"), Param::Text(v.clone()));
        report.issues.push(Issue {
            code: CheckCode::S12,
            severity: Severity::Note,
            message_id: Cow::Borrowed("fab-s12-validity"),
            params,
            location: Location::Global,
            measured: None,
            limit: None,
            fixes: Vec::new(),
        });
    }
    // A PDF for reading set with the stroke font says so; a
    // character neither typeface can draw is warned about once.
    if first.typeface.embedded().is_none() {
        report.notes.push(Cow::Borrowed("fab-note-stroke-text"));
    }
    let mut missing: Vec<char> = Vec::new();
    for c in pages.iter().flat_map(|p| p.glyphs_missing.iter()) {
        if !missing.contains(c) {
            missing.push(*c);
        }
    }
    for c in missing {
        let mut params = Params::new();
        params.insert(Cow::Borrowed("char"), Param::Text(c.to_string()));
        params.insert(Cow::Borrowed("codepoint"), Param::Text(format!("U+{:04X}", u32::from(c))));
        report.issues.push(Issue {
            code: CheckCode::S12,
            severity: Severity::Warning,
            message_id: Cow::Borrowed("fab-warn-glyph-missing"),
            params,
            location: Location::Global,
            measured: None,
            limit: None,
            fixes: Vec::new(),
        });
    }
    report.finish();
    let title = first.header.title.clone().unwrap_or_else(|| texts[0].title());
    Ok(WorksheetLayout { pages, report, title, typeface: first.typeface.clone(), lang: texts[0].lang() })
}

/// The pages' paths ready for the PDF writer: `(size, [(path, paint)])`.
#[cfg_attr(not(feature = "pdf"), allow(dead_code))]
pub(crate) fn page_paths(page: &WorksheetPage) -> (Size, Vec<(BezPath, ResolvedPaint)>) {
    (page.size_mm, page.items.iter().map(|i| (i.path.clone(), i.paint.clone())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diamonds_split_into_diagonals_and_extensions() {
        let g = Grid { cols: 3, rows: 2, pitch: 10.0, source: None };
        let (d, e) = g.diamonds(Point::ZERO);
        let count =
            |p: &BezPath| p.elements().iter().filter(|e| matches!(e, knotwork_geom::kurbo::PathEl::MoveTo(_))).count();
        // 6 cells × 4 sides = 24: corner cells have 1 diagonal, the two middle cells 2.
        assert_eq!(count(&d) + count(&e), 24);
        assert_eq!(count(&e), 16);
        assert_eq!(count(&d), 8);
    }
}
