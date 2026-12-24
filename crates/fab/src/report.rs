//! The Validation report.
//!
//! Fab only builds the report and derives `Serialize`/`Deserialize` (feature
//! `serde`); `knotwork-format` and the CLI write it as `knot-report` JSON. Messages
//! are Fluent ids plus named parameters — there is no English in a report.

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Purpose;
use crate::paper::Orientation;

/// The `format` key of a serialised report.
pub const REPORT_FORMAT: &str = "knot-report";
/// The `format_version` key of a serialised report.
pub const REPORT_FORMAT_VERSION: &str = "1.0.0";

/// How serious an [`Issue`] is. Only errors block an export (unless forced).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Severity {
    /// Blocks the export unless forced.
    Error,
    /// Reported, never blocks.
    Warning,
    /// Information, never blocks.
    Note,
}

/// The check vocabulary (C01–C15, S-codes and the Purpose-local T01, N01, M01).
/// Serialised as the code string (`"C05"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[allow(missing_docs)]
pub enum CheckCode {
    C01,
    C02,
    S03,
    C03,
    C04,
    S05,
    S06,
    S07,
    C05,
    C06,
    C07,
    C08,
    C09,
    C10,
    C11,
    C12,
    S09,
    C13,
    C14,
    C15,
    T01,
    N01,
    M01,
    /// Tool constraints: width, gap and inside radius vs a [`crate::Tool`].
    K01,
    S12,
}

impl CheckCode {
    /// The code string, e.g. `"C05"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            CheckCode::C01 => "C01",
            CheckCode::C02 => "C02",
            CheckCode::S03 => "S03",
            CheckCode::C03 => "C03",
            CheckCode::C04 => "C04",
            CheckCode::S05 => "S05",
            CheckCode::S06 => "S06",
            CheckCode::S07 => "S07",
            CheckCode::C05 => "C05",
            CheckCode::C06 => "C06",
            CheckCode::C07 => "C07",
            CheckCode::C08 => "C08",
            CheckCode::C09 => "C09",
            CheckCode::C10 => "C10",
            CheckCode::C11 => "C11",
            CheckCode::C12 => "C12",
            CheckCode::S09 => "S09",
            CheckCode::C13 => "C13",
            CheckCode::C14 => "C14",
            CheckCode::C15 => "C15",
            CheckCode::T01 => "T01",
            CheckCode::N01 => "N01",
            CheckCode::M01 => "M01",
            CheckCode::K01 => "K01",
            CheckCode::S12 => "S12",
        }
    }
}

/// A measured quantity with its unit (`{ "value": 1.5, "unit": "mm" }`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Measure {
    /// The number.
    pub value: f64,
    /// The unit symbol (`"mm"`, `"pt"`, `"pages"`).
    pub unit: Cow<'static, str>,
}

impl Measure {
    /// A length in millimetres, rounded to 3 decimals.
    pub fn mm(value: f64) -> Measure {
        Measure { value: round3(value), unit: Cow::Borrowed("mm") }
    }

    /// A plain count.
    pub fn count(value: u32, unit: &'static str) -> Measure {
        Measure { value: f64::from(value), unit: Cow::Borrowed(unit) }
    }
}

/// A named message or fix parameter.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum Param {
    /// An integer.
    Int(i64),
    /// A number.
    Number(f64),
    /// A quantity with a unit.
    Quantity(Measure),
    /// Text (ids, names; never English prose).
    Text(String),
}

/// Named parameters, in canonical (sorted) order.
pub type Params = BTreeMap<Cow<'static, str>, Param>;

/// Where an [`Issue`] is (`{ "kind": … }`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Location {
    /// The whole design or export.
    Global,
    /// A point in Scene coordinates, mm.
    Point {
        /// `[x, y]` in mm.
        at: [f64; 2],
    },
    /// A Strand by index.
    Strand {
        /// Strand index.
        id: u32,
    },
    /// A Crossing by index.
    Crossing {
        /// Crossing index.
        id: u32,
    },
    /// A page of the Artifact (1-based).
    Page {
        /// Page number.
        page: u32,
    },
    /// An Island of a Cut stencil (index into `Scene.islands.nodes`) and its
    /// centroid in mm.
    Island {
        /// Island (material piece) index.
        id: u32,
        /// Centroid `[x, y]` in mm.
        at: [f64; 2],
    },
    /// A Bridge at a Crossing, located at the Crossing point in mm.
    Bridge {
        /// Crossing index.
        crossing: u32,
        /// Crossing point `[x, y]` in mm.
        at: [f64; 2],
    },
    /// A prepared output path (`layer` is `"cut"`, `"score"`, `"engrave"` or
    /// `"registration"`; `index` counts all prepared paths in order).
    Path {
        /// Operation layer.
        layer: Cow<'static, str>,
        /// Path index.
        index: u32,
    },
    /// An operation layer as a whole.
    Layer {
        /// Operation layer.
        layer: Cow<'static, str>,
    },
}

/// What applying a [`Fix`] does. Settings changes are
/// applied by the caller; design edits (scale, Gap) go upstream.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "action", rename_all = "snake_case"))]
#[non_exhaustive]
pub enum FixAction {
    /// Turn the page (Portrait ↔ Landscape).
    RotateToFit {
        /// The orientation that fits.
        orientation: Orientation,
    },
    /// Turn tiling on.
    EnableTiling,
    /// Switch to another shipped paper.
    ChoosePaper {
        /// Paper id (`"a3"`).
        paper: Cow<'static, str>,
        /// Orientation that fits.
        orientation: Orientation,
    },
    /// Split the export into more pages / parts (mat tiling for stencils).
    SplitPages,
    /// Accept the finding.
    Ignore,
    /// Scale the whole design by `s` (> 1) — "enlarge, don't thin". A design edit
    /// the caller applies upstream.
    ScaleToLegal {
        /// Factor.
        s: f64,
        /// Overall size `[w, h]` after scaling, mm.
        new_size_mm: [f64; 2],
    },
    /// Widen the Gap at one Crossing to `to_mm` (per side).
    WidenGap {
        /// Crossing index.
        crossing: u32,
        /// New Gap, mm.
        to_mm: f64,
    },
    /// Widen the Gap everywhere to `to_mm` (offered when more than a quarter
    /// of the Bridges fail).
    WidenGapAll {
        /// New Gap, mm.
        to_mm: f64,
    },
    /// Add a Bridge of `width_mm` from an Island to the nearest material.
    AddBridge {
        /// Island index.
        island: u32,
        /// Where, mm.
        at: [f64; 2],
        /// Bridge width, mm.
        width_mm: f64,
    },
    /// Cut an Island away deliberately (it becomes a filled Region).
    MergeIsland {
        /// Island index.
        island: u32,
    },
    /// Simplify paths at `tol_mm`.
    SimplifyPaths {
        /// Tolerance, mm.
        tol_mm: f64,
    },
    /// Close open paths whose ends are within `tol_mm`.
    AutoClose {
        /// Tolerance, mm.
        tol_mm: f64,
    },
    /// Remove a forbidden construct (`"stroke_as_geometry"`, …).
    RemoveConstruct {
        /// The construct's preset-file spelling.
        construct: Cow<'static, str>,
    },
    /// Remove the duplicate of a segment from a path.
    RemoveDuplicate {
        /// Prepared path index.
        path: u32,
    },
    /// Use another Profile.
    SwitchProfile {
        /// Profile id.
        profile: Cow<'static, str>,
    },
    /// Use another Material.
    SwitchMaterial {
        /// Material id.
        material: Cow<'static, str>,
    },
    /// Set the pencil offset.
    SetPencilOffset {
        /// Offset, mm.
        mm: f64,
    },
    /// Set the kerf mode (`"baked"`, `"cam"`, `"none"`).
    SetKerfMode {
        /// Mode.
        mode: Cow<'static, str>,
    },
    /// Use a wider V-bit.
    ReduceDepth {
        /// Bit angle, degrees.
        bit_deg: f64,
    },
    /// Set the stencil Frame margin.
    SetFrameMargin {
        /// Margin, mm.
        mm: f64,
    },
    /// Make the Strand section thicker or wider (Solid; the caller changes
    /// the Width or the cross-section).
    ThickenStrand {
        /// Target, mm.
        to_mm: f64,
    },
}

/// An offered remedy.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Fix {
    /// Stable fix id (`"enable_tiling"`).
    pub id: Cow<'static, str>,
    /// Fluent id of the label (`"fab-fix-enable-tiling"`).
    pub label_id: Cow<'static, str>,
    /// Label parameters.
    pub params: Params,
    /// True when the fix can be applied without further input.
    pub auto: bool,
    /// What it does.
    pub action: FixAction,
}

/// One finding.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Issue {
    /// Check code.
    pub code: CheckCode,
    /// Severity.
    pub severity: Severity,
    /// Fluent message id (`fab-c05-page-fit`).
    pub message_id: Cow<'static, str>,
    /// Message parameters.
    pub params: Params,
    /// Where.
    pub location: Location,
    /// The measured value, if the check measures one.
    pub measured: Option<Measure>,
    /// The limit it was compared with.
    pub limit: Option<Measure>,
    /// Offered fixes, best first.
    pub fixes: Vec<Fix>,
}

/// Aggregate numbers of a report. The geometry fields are
/// filled from the prepared geometry independent of which checks ran.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Summary {
    /// Error count.
    pub errors: u32,
    /// Warning count.
    pub warnings: u32,
    /// Note count.
    pub notes: u32,
    /// Pages the export has (or would have).
    pub pages: u32,
    /// The design fits the page, bed or mat (tiled or not).
    pub bed_fit: bool,
    /// Connected pieces of material (Cut stencil; 0 when not computed).
    pub pieces: u32,
    /// Islands: pieces not connected to the Frame.
    pub islands: u32,
    /// Narrowest Bridge, mm.
    pub min_bridge_mm: Option<f64>,
    /// Smallest feature (window width, Gap), mm.
    pub min_feature_mm: Option<f64>,
    /// Output paths (top-level contours) on output layers.
    pub paths: u32,
    /// Nodes after flattening at the Profile's tolerance.
    pub nodes: u32,
    /// Open paths on closure layers.
    pub open_paths: u32,
    /// Duplicate segments.
    pub duplicate_segments: u32,
    /// Uniform scale that makes every Bridge and feature legal (S09), when > 1.
    pub scale_to_legal: Option<f64>,
}

/// The structured result of checking a Scene for a Purpose.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ValidationReport {
    /// The Purpose checked.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_purpose"))]
    pub purpose: Purpose,
    /// Profile id (`"print"`, `"transfer"`).
    pub profile: Cow<'static, str>,
    /// Material id, when one applies.
    pub material: Option<Cow<'static, str>>,
    /// Drawn size `[w, h]` in mm.
    pub size_mm: [f64; 2],
    /// Counts.
    pub summary: Summary,
    /// Findings, sorted by (severity, code).
    pub issues: Vec<Issue>,
    /// Export notes (Fluent ids), in emission order.
    pub notes: Vec<Cow<'static, str>>,
}

impl ValidationReport {
    /// An empty report.
    pub fn new(purpose: Purpose, profile: &'static str, size_mm: [f64; 2]) -> ValidationReport {
        ValidationReport {
            purpose,
            profile: Cow::Borrowed(profile),
            material: None,
            size_mm: [round3(size_mm[0]), round3(size_mm[1])],
            summary: Summary::default(),
            issues: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// True when any issue is an error.
    pub fn has_errors(&self) -> bool {
        self.issues.iter().any(|i| i.severity == Severity::Error)
    }

    /// No errors.
    pub fn ok(&self) -> bool {
        !self.has_errors()
    }

    /// Issues with this code.
    pub fn with_code(&self, code: CheckCode) -> impl Iterator<Item = &Issue> {
        self.issues.iter().filter(move |i| i.code == code)
    }

    /// Sorts the issues canonically and recounts the summary.
    pub(crate) fn finish(&mut self) {
        self.issues.sort_by_key(|i| (i.severity, i.code));
        let count = |s: Severity| self.issues.iter().filter(|i| i.severity == s).count() as u32;
        self.summary.errors = count(Severity::Error);
        self.summary.warnings = count(Severity::Warning);
        self.summary.notes = count(Severity::Note);
    }
}

/// Rounds to 3 decimals (µm), the precision of every emitted number.
pub(crate) fn round3(v: f64) -> f64 {
    libm::round(v * 1000.0) / 1000.0
}
