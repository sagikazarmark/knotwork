//! Print and Transfer-sheet settings and caller-supplied labels.

use alloc::string::String;

use knotwork_render::View;

use crate::paper::Paper;

/// Poster tiling.
#[derive(Clone, Debug, PartialEq)]
pub struct TilingSpec {
    /// Tile when the design does not fit one page (otherwise C05 is an error).
    pub enabled: bool,
    /// Overlap between neighbouring tiles in mm (default 10).
    pub overlap_mm: f64,
    /// Crop marks at the trim corners.
    pub crop_marks: bool,
    /// Registration crosses on the overlap strips.
    pub registration: bool,
    /// `"row-col"` and `"i / N"` numbering plus neighbour arrows.
    pub numbering: bool,
    /// A page map as page 1 when there is more than one tile.
    pub page_map: bool,
}

impl Default for TilingSpec {
    fn default() -> Self {
        TilingSpec {
            enabled: false,
            overlap_mm: 10.0,
            crop_marks: true,
            registration: true,
            numbering: true,
            page_map: true,
        }
    }
}

impl TilingSpec {
    /// The defaults with tiling switched on.
    pub fn on() -> TilingSpec {
        TilingSpec { enabled: true, ..TilingSpec::default() }
    }
}

/// Settings of the Print Purpose.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintSpec {
    /// Paper, orientation and margin.
    pub paper: Paper,
    /// Tiling.
    pub tiling: TilingSpec,
    /// A 100 mm scale bar (50 mm on narrow pages) on every page.
    pub scale_bar: bool,
    /// Mirror the design (iron-on transfer); marks are never mirrored.
    pub mirror: bool,
    /// The "Print at 100 %" instruction on every page.
    pub instruction: bool,
    /// Grey of the Construction-sheet bands in %K (default 15); overrides the
    /// View's own value.
    pub grey_k: u8,
    /// Draw Construction greys in non-photo blue `#A4DDED` instead.
    pub non_photo_blue: bool,
    /// The View drawn (default Finished).
    pub view: View,
    /// PDF Info `/Title`; `None` uses [`Labels::title`].
    pub title: Option<String>,
    /// PDF Info `/Creator`; default `"Knotwork {version}"`.
    pub generator: Option<String>,
    /// Emit even when validation reports errors.
    pub force: bool,
    /// V-bit depth annotations beside each Strand or Crossing;
    /// the Transfer sheet reads them from its `print`.
    pub depth_annotations: Option<DepthAnnotations>,
    /// Lay the design out around a box instead of on
    /// plain pages.
    pub box_wrap: Option<BoxWrap>,
}

impl Default for PrintSpec {
    fn default() -> Self {
        PrintSpec {
            paper: Paper::a4(),
            tiling: TilingSpec::default(),
            scale_bar: true,
            mirror: false,
            instruction: true,
            grey_k: 15,
            non_photo_blue: false,
            view: View::finished(),
            title: None,
            generator: Some(alloc::format!("Knotwork {}", env!("CARGO_PKG_VERSION"))),
            force: false,
            depth_annotations: None,
            box_wrap: None,
        }
    }
}

/// Where depth annotations go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum DepthPer {
    /// Once per Strand, beside its longest straight piece.
    #[default]
    Strand,
    /// Beside every Crossing.
    Crossing,
}

/// V-bit depth annotations: the text
/// `"d = {vbit_depth(width, bit_deg):.2} mm"` in the single-stroke font at
/// 2.5 mm, offset `w/2 + 2 mm` from the Ribbon, stroked at 0.25 mm.
#[derive(Clone, Debug, PartialEq)]
pub struct DepthAnnotations {
    /// Included angle of the V-bit in degrees (e.g. 60, 90).
    pub bit_deg: f64,
    /// Per Strand or per Crossing.
    pub per: DepthPer,
    /// The text; `{d}` is the depth in mm with two decimals.
    pub label: String,
}

impl DepthAnnotations {
    /// Annotations for a `bit_deg` V-bit with the English label `"d = {d} mm"`.
    pub fn new(bit_deg: f64, per: DepthPer) -> DepthAnnotations {
        DepthAnnotations { bit_deg, per, label: String::from("d = {d} mm") }
    }
}

/// How a box wrap is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum BoxLayout {
    /// The box net: the lid in the middle, the four sides folded out around
    /// it (front below, right, back above, left), fold lines dashed along
    /// the lid's edges, the cut outline solid.
    #[default]
    Net,
    /// Four strips — front,
    /// right, back, left — one under the other, cut outline solid, corner
    /// marks at both ends of every strip.
    Strips,
}

/// A box to wrap a Border around. The design is one
/// continuous band: its left end starts at the front-left corner and it runs
/// front (`width`), right (`depth`), back, left, closing where it began, so
/// it should be `2·(width + depth)` long. Every side shows the stretch of
/// the band that falls on it, at true scale, centred on the side's height.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxWrap {
    /// Front and back length, mm.
    pub width_mm: f64,
    /// Left and right length, mm.
    pub depth_mm: f64,
    /// Side height, mm.
    pub height_mm: f64,
    /// Net or strips.
    pub layout: BoxLayout,
    /// Scale the design uniformly so its length equals the perimeter (the
    /// Ribbon Width scales with it); off = true scale, with a C05 Warning when
    /// the lengths differ by more than 0.5 mm.
    pub scale_to_fit: bool,
}

impl BoxWrap {
    /// A box of `w × d × h` mm, laid out as a net at true scale.
    pub fn new(width_mm: f64, depth_mm: f64, height_mm: f64) -> BoxWrap {
        BoxWrap { width_mm, depth_mm, height_mm, layout: BoxLayout::Net, scale_to_fit: false }
    }

    /// `2·(width + depth)`.
    pub fn perimeter_mm(&self) -> f64 {
        2.0 * (self.width_mm + self.depth_mm)
    }
}

/// Transfer-sheet line weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum LineWeight {
    /// 0.25 mm.
    W025,
    /// 0.35 mm.
    #[default]
    W035,
    /// 0.50 mm.
    W050,
}

impl LineWeight {
    /// The weight in mm.
    pub const fn mm(self) -> f64 {
        match self {
            LineWeight::W025 => 0.25,
            LineWeight::W035 => 0.35,
            LineWeight::W050 => 0.5,
        }
    }

    /// Every allowed weight.
    pub const ALL: [LineWeight; 3] = [LineWeight::W025, LineWeight::W035, LineWeight::W050];
}

/// Which lines a transfer sheet carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TransferLines {
    /// Ribbon edges (needs a True-geometry Scene so under passes are trimmed).
    #[default]
    EdgesOnly,
    /// Centrelines broken at the under-gaps.
    CentrelineOnly,
    /// Both.
    Both,
}

/// Colour of transfer lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Ink {
    /// Black (DeviceGray 0).
    #[default]
    Black,
    /// A K-only grey, in %K.
    Grey(u8),
    /// Non-photo blue `#A4DDED`.
    NonPhotoBlue,
}

/// Settings of the Transfer sheet Purpose.
#[derive(Clone, Debug, PartialEq)]
pub struct TransferSheetSpec {
    /// Page, tiling, marks and mirror (the View is ignored).
    pub print: PrintSpec,
    /// Line weight.
    pub line_mm: LineWeight,
    /// Edges, centreline or both.
    pub lines: TransferLines,
    /// Stop-cut ticks at every Gap boundary of the under Strand.
    pub stop_cut_ticks: bool,
    /// Tick length in mm (default 2.0).
    pub tick_mm: f64,
    /// Line colour.
    pub ink: Ink,
    /// Thermal-transfer printing: the line weight, mirror and
    /// media of a [`ThermalSpec`](crate::ThermalSpec) replace `line_mm`, `ink` (black) and the
    /// paper; output is a 1-bit PNG per piece or a PDF of the pieces.
    pub thermal: Option<crate::thermal::ThermalSpec>,
}

impl Default for TransferSheetSpec {
    fn default() -> Self {
        TransferSheetSpec {
            print: PrintSpec::default(),
            line_mm: LineWeight::default(),
            lines: TransferLines::default(),
            stop_cut_ticks: true,
            tick_mm: 2.0,
            ink: Ink::default(),
            thermal: None,
        }
    }
}

/// Caller-supplied strings drawn on pages (English defaults; the app passes
/// translations). Drawn in the single-stroke font, which has upper-case
/// letters only, so text is upper-cased.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// The instruction beside the scale bar; `" / "` separates its two lines.
    pub print_at_100: String,
    /// Scale-bar label; `{n}` is the length in mm.
    pub scale_bar: String,
    /// Tile label; `{row}` and `{col}` are 1-based.
    pub tile: String,
    /// Page-count label; `{i}` and `{n}` are 1-based tile numbers.
    pub page_of: String,
    /// Heading of the page map.
    pub page_map: String,
    /// PDF title when [`PrintSpec::title`] is `None`; `{source}` is the
    /// Scene's source label.
    pub title: String,
    /// Box-wrap panel names: front, right, back, left, lid.
    pub box_sides: [String; 5],
}

impl Default for Labels {
    fn default() -> Self {
        Labels {
            print_at_100: String::from("Print at 100 % / Actual size — do not fit to page"),
            scale_bar: String::from("{n} mm"),
            tile: String::from("{row}-{col}"),
            page_of: String::from("{i} / {n}"),
            page_map: String::from("Page map"),
            title: String::from("Celtic knot — {source}"),
            box_sides: [
                String::from("Front"),
                String::from("Right"),
                String::from("Back"),
                String::from("Left"),
                String::from("Lid"),
            ],
        }
    }
}
