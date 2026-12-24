//! Education data of Pattern packs: lesson flows,
//! exercises and historical corpus entries, plus the answer computations that
//! give a prediction or an exercise its value through `knotwork-core`.
//!
//! Data only: the lesson runner, exercise checker and corpus browser live in the
//! app; text is never stored here — every `*_id` is a Fluent message id
//! resolved in the pack's `i18n/<lang>/*.ftl`.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{Break, Design, Pivot, StrandFingerprint, SymmetryOp, Validity};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Document;
use crate::dto::{Map, is_false};

/// A Fluent message id.
pub type MsgId = String;

fn is_zero(v: &u32) -> bool {
    *v == 0
}

// ───────────────────────────── lesson flows ─────────────────────────────

/// A lesson flow: a sequence of steps over locked Templates with
/// predict-then-reveal prompts and local checkpoints. File
/// `lessons/*.lesson.json`; this struct *is* the file shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct LessonFlow {
    /// Stable lesson flow id (`vendor.name`), used to resume a saved checkpoint.
    pub id: String,
    /// Title message id.
    pub title_id: MsgId,
    /// Free-text curriculum tags (e.g. `"CfW numeracy: number"`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curriculum_tags: Vec<String>,
    /// The steps, in order.
    pub steps: Vec<LessonStep>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// One step of a [`LessonFlow`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct LessonStep {
    /// Title message id.
    pub title_id: MsgId,
    /// Instruction message id.
    pub instruction_id: MsgId,
    /// The Design the step opens: a Template id, or `corpus:<id>` for a corpus
    /// entry's Design (see [`TemplateRef`]).
    pub design_template: String,
    /// The pupil may not change the grid size or Source.
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    /// The pupil may not change the Breaks either.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lock_breaks: bool,
    /// Symmetry ops switched on while the step runs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symmetry: Vec<LessonSymmetry>,
    /// Predictions asked before the reveal, in order. Step 2 of the default flow asks two.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub predict: Vec<Prediction>,
    /// What the reveal shows, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reveal: Vec<RevealKind>,
    /// Explain facts the step surfaces ([`FACT_KINDS`]); empty = the default order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts_shown: Vec<String>,
    /// Progress is saved (on the device only) when the step completes.
    #[serde(default, skip_serializing_if = "is_false")]
    pub checkpoint: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A predict-then-reveal question.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Prediction {
    /// The question's message id.
    pub ask_id: MsgId,
    /// Where the answer comes from.
    pub answer_from: AnswerSource,
    /// Accepted distance from the answer (0 = exact).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tolerance: u32,
    /// The Template the question is about, when not the step's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A Break state as written in pack files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum BreakName {
    /// No Break.
    None,
    /// A horizontal Break.
    Horizontal,
    /// A vertical Break.
    Vertical,
}

impl From<BreakName> for Break {
    fn from(b: BreakName) -> Break {
        match b {
            BreakName::None => Break::None,
            BreakName::Horizontal => Break::Horizontal,
            BreakName::Vertical => Break::Vertical,
        }
    }
}

/// Where a [`Prediction`]'s answer comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AnswerSource {
    /// The Strand count of the Design.
    StrandCount,
    /// The Crossing count.
    CrossingCount,
    /// The Region count.
    RegionCount,
    /// The change in Strand count (−1, 0, +1) of setting `pivot` to `to`.
    BreakDelta {
        /// The Pivot in doubled coordinates `[x, y]`.
        pivot: [i32; 2],
        /// The Break written there.
        to: BreakName,
    },
    /// The Validity (a choice: see [`ValidityKind`]).
    Validity,
    /// `gcd(p, q)`, no Design needed.
    Gcd {
        /// Columns.
        p: u32,
        /// Rows.
        q: u32,
    },
}

/// A Validity without its details: the choices of a Validity prediction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ValidityKind {
    /// Every Strand alternates.
    Alternating,
    /// Some Crossing breaks alternation.
    NonAlternating,
    /// Alternating, with open Strands.
    Open,
    /// Both.
    NonAlternatingOpen,
}

impl ValidityKind {
    /// The kind of a Validity.
    pub fn of(v: &Validity) -> ValidityKind {
        match v {
            Validity::Alternating => ValidityKind::Alternating,
            Validity::NonAlternating { .. } => ValidityKind::NonAlternating,
            Validity::Open { .. } => ValidityKind::Open,
            Validity::NonAlternatingOpen { .. } => ValidityKind::NonAlternatingOpen,
        }
    }

    /// The choice index stored in a [`Checkpoint`] (0 Alternating, 1
    /// Non-alternating, 2 Open, 3 both).
    pub const fn index(self) -> i64 {
        match self {
            ValidityKind::Alternating => 0,
            ValidityKind::NonAlternating => 1,
            ValidityKind::Open => 2,
            ValidityKind::NonAlternatingOpen => 3,
        }
    }
}

/// The value of an [`AnswerSource`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerValue {
    /// A count or a delta.
    Count(i64),
    /// A Validity choice.
    Validity(ValidityKind),
}

impl AnswerValue {
    /// The number stored in a [`Checkpoint`].
    pub const fn as_i64(self) -> i64 {
        match self {
            AnswerValue::Count(n) => n,
            AnswerValue::Validity(v) => v.index(),
        }
    }

    /// True when `guess` is within `tolerance` of the answer.
    pub fn accepts(self, guess: i64, tolerance: u32) -> bool {
        match self {
            AnswerValue::Count(n) => n.abs_diff(guess) <= u64::from(tolerance),
            AnswerValue::Validity(v) => v.index() == guess,
        }
    }
}

impl AnswerSource {
    /// Computes the answer on `design` through `knotwork-core`: Strand, Crossing and
    /// Region counts and the Validity from the woven Knot; a Break delta from
    /// `Design::toggle_break`; `gcd` directly.
    pub fn compute(&self, design: &Design) -> Result<AnswerValue, knotwork_core::Error> {
        if let AnswerSource::Gcd { p, q } = self {
            return Ok(AnswerValue::Count(knotwork_core::gcd(u64::from(*p), u64::from(*q)) as i64));
        }
        let knot = design.weave()?;
        let c = knot.counts();
        Ok(match self {
            AnswerSource::StrandCount => AnswerValue::Count(c.strands as i64),
            AnswerSource::CrossingCount => AnswerValue::Count(c.crossings as i64),
            AnswerSource::RegionCount => AnswerValue::Count(c.regions as i64),
            AnswerSource::Validity => AnswerValue::Validity(ValidityKind::of(knot.validity())),
            AnswerSource::BreakDelta { pivot, to } => {
                let e = design.toggle_break(&knot, Pivot::new(pivot[0], pivot[1]), (*to).into())?;
                AnswerValue::Count(i64::from(e.delta))
            }
            AnswerSource::Gcd { .. } => unreachable!("handled above"),
        })
    }
}

/// A symmetry op as written in lesson steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum LessonSymmetry {
    /// Mirror left ↔ right.
    MirrorH,
    /// Mirror top ↔ bottom.
    MirrorV,
    /// Both mirrors.
    MirrorHv,
    /// Half-turn.
    Rot2,
    /// Quarter-turn (square Grids).
    Rot4,
}

impl From<LessonSymmetry> for SymmetryOp {
    fn from(s: LessonSymmetry) -> SymmetryOp {
        match s {
            LessonSymmetry::MirrorH => SymmetryOp::MirrorH,
            LessonSymmetry::MirrorV => SymmetryOp::MirrorV,
            LessonSymmetry::MirrorHv => SymmetryOp::MirrorHV,
            LessonSymmetry::Rot2 => SymmetryOp::Rot2,
            LessonSymmetry::Rot4 => SymmetryOp::Rot4,
        }
    }
}

/// What a reveal shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RevealKind {
    /// Colour each Strand (colour-blind-safe palette).
    ColourStrands,
    /// Highlight the Crossings.
    HighlightCrossings,
    /// Play Bain's construction steps up to `upto`.
    AnimateConstruction {
        /// The last step shown (1 ..= 8).
        upto: u8,
    },
    /// Show the step's Facts.
    ShowFacts,
    /// Show a corpus entry's card.
    ShowCorpusEntry {
        /// The corpus entry id.
        id: String,
    },
    /// Nothing.
    None,
}

/// The Explain facts a step may name in `facts_shown` (snake_case).
pub const FACT_KINDS: [&str; 16] = [
    "grid_size",
    "strand_count_theorem",
    "strand_count_observed",
    "crossing_count",
    "region_count",
    "parity",
    "max_strands",
    "monolinear_budget",
    "alternation_theorem",
    "pass_over_because",
    "break_mapping",
    "break_effect",
    "break_prediction",
    "validity_reason",
    "symmetry_statement",
    "known_knot",
];

/// A reference to a step's Design: a Template id, or `corpus:<id>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateRef<'a> {
    /// A Template id.
    Template(&'a str),
    /// A corpus entry id.
    Corpus(&'a str),
}

impl<'a> TemplateRef<'a> {
    /// Parses a `design_template` string.
    pub fn parse(s: &'a str) -> TemplateRef<'a> {
        match s.strip_prefix("corpus:") {
            Some(id) => TemplateRef::Corpus(id),
            None => TemplateRef::Template(s),
        }
    }
}

/// Lesson progress, saved on the device only (serialised as JSON
/// under the key `lesson/{flow}` of the platform's key–value store).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Checkpoint {
    /// The flow id.
    pub flow: String,
    /// The step to resume at (0-based).
    pub step: u32,
    /// `[step, answer, correct]` per prediction made.
    pub predictions: Vec<(u32, i64, bool)>,
    /// Local time of saving (milliseconds since the Unix epoch).
    pub saved_at_local: u64,
}

impl Checkpoint {
    /// The key–value store key.
    pub fn key(&self) -> String {
        alloc::format!("lesson/{}", self.flow)
    }

    /// The stored JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a Checkpoint always serialises")
    }

    /// Parses stored JSON.
    pub fn from_json(s: &str) -> Result<Checkpoint, crate::Error> {
        serde_json::from_str(s).map_err(|e| crate::Error::Json(e.to_string()))
    }
}

// ───────────────────────────── citations ─────────────────────────────

/// A bibliographic citation.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Citation {
    /// Author(s) or the holding institution.
    pub author: String,
    /// Title of the work or catalogue.
    pub title: String,
    /// Year (or range) of publication, as printed.
    pub year: String,
    /// Where in the work: pages, part, folio, catalogue number, page of a site.
    pub locator: String,
    /// Publisher and place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// A stable URL (a digital facsimile or catalogue record).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Citation {
    /// True when author, title, year and locator are all non-blank.
    pub fn is_complete(&self) -> bool {
        [&self.author, &self.title, &self.year, &self.locator].iter().all(|s| !s.trim().is_empty())
    }
}

// ───────────────────────────── exercises ─────────────────────────────

/// An exercise: a starting Design, a hidden answer and hints.
#[derive(Clone, Debug, PartialEq)]
pub struct ExerciseTemplate {
    /// Exercise id.
    pub id: String,
    /// Title message id.
    pub title_id: MsgId,
    /// Prompt message id.
    pub prompt_id: MsgId,
    /// The starting Document (often a Free graph whose states the learner sets).
    pub design: Document,
    /// The answer, never shown before Check or Reveal.
    pub answer: HiddenAnswer,
    /// Hints, revealed one at a time.
    pub hint_ids: Vec<MsgId>,
    /// What inspired the exercise (a courtesy citation).
    pub source: Citation,
    /// Licence and attribution note.
    pub licence_note: String,
    /// Preserved unknown keys.
    pub ext: Map,
}

/// An exercise's answer.
#[derive(Clone, Debug, PartialEq)]
pub enum HiddenAnswer {
    /// The learner's Design must have this many Strands.
    StrandCount(u32),
    /// … this many Crossings.
    CrossingCount(u32),
    /// … equal this Design (canonical serialisation of the Design).
    Design(Box<Document>),
    /// … have exactly these Strand fingerprints.
    FingerprintSet(BTreeSet<StrandFingerprint>),
}

impl HiddenAnswer {
    /// Checks a learner's Design against the answer.
    pub fn check(&self, design: &Design) -> Result<bool, crate::Error> {
        let weave = |d: &Design| d.weave().map_err(|e| crate::Error::invalid("/design", e.to_string()));
        Ok(match self {
            HiddenAnswer::StrandCount(n) => weave(design)?.counts().strands == *n as usize,
            HiddenAnswer::CrossingCount(n) => weave(design)?.counts().crossings == *n as usize,
            HiddenAnswer::Design(answer) => design_value(design)? == design_value(&answer.design)?,
            HiddenAnswer::FingerprintSet(set) => {
                let k = weave(design)?;
                k.strands().iter().map(|s| s.fingerprint).collect::<BTreeSet<_>>() == *set
            }
        })
    }
}

/// The canonical `design` object of a Design (for answer comparison).
fn design_value(d: &Design) -> Result<Value, crate::Error> {
    let doc = Document::new(d.clone(), knotwork_geom::Style::default());
    Ok(crate::to_value(&doc)?.get("design").cloned().unwrap_or(Value::Null))
}

/// The `exercises/*.exercise.json` file shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Exercise"))]
pub struct ExerciseDto {
    /// Exercise id.
    pub id: String,
    /// Title message id.
    pub title_id: MsgId,
    /// Prompt message id.
    pub prompt_id: MsgId,
    /// The starting Document, embedded (the `knot-1` Document shape).
    pub design: Value,
    /// The hidden answer.
    pub answer: HiddenAnswerDto,
    /// Hint message ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hint_ids: Vec<MsgId>,
    /// Courtesy citation of the inspiration.
    pub source: Citation,
    /// Licence and attribution note.
    pub licence_note: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// The file shape of a [`HiddenAnswer`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "HiddenAnswer"))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HiddenAnswerDto {
    /// A Strand count.
    StrandCount {
        /// The count.
        value: u32,
    },
    /// A Crossing count.
    CrossingCount {
        /// The count.
        value: u32,
    },
    /// A Design, as an embedded Document.
    Design {
        /// The Document.
        document: Value,
    },
    /// Strand fingerprints `"<passes>:<16 hex>"`.
    Fingerprints {
        /// The set, sorted.
        set: Vec<String>,
    },
}

fn embedded(v: &Value, path: &str) -> Result<Document, crate::Error> {
    crate::parse_value(v.clone()).map(|p| p.document).map_err(|e| match e {
        crate::Error::Invalid { path: p, message } => {
            crate::Error::Invalid { path: alloc::format!("{path}{p}"), message }
        }
        e => e,
    })
}

impl ExerciseDto {
    /// Builds the exercise, parsing the embedded Documents.
    pub fn into_exercise(self) -> Result<ExerciseTemplate, crate::Error> {
        let answer = match self.answer {
            HiddenAnswerDto::StrandCount { value } => HiddenAnswer::StrandCount(value),
            HiddenAnswerDto::CrossingCount { value } => HiddenAnswer::CrossingCount(value),
            HiddenAnswerDto::Design { document } => {
                HiddenAnswer::Design(Box::new(embedded(&document, "/answer/document")?))
            }
            HiddenAnswerDto::Fingerprints { set } => HiddenAnswer::FingerprintSet(
                set.iter()
                    .map(|s| {
                        s.parse::<StrandFingerprint>()
                            .map_err(|_| crate::Error::invalid("/answer/set", alloc::format!("bad fingerprint {s:?}")))
                    })
                    .collect::<Result<_, _>>()?,
            ),
        };
        Ok(ExerciseTemplate {
            id: self.id,
            title_id: self.title_id,
            prompt_id: self.prompt_id,
            design: embedded(&self.design, "/design")?,
            answer,
            hint_ids: self.hint_ids,
            source: self.source,
            licence_note: self.licence_note,
            ext: self.ext,
        })
    }

    /// The file shape of an exercise.
    pub fn from_exercise(e: &ExerciseTemplate) -> Result<ExerciseDto, crate::Error> {
        let mut ext = e.ext.clone();
        ext.sort_keys();
        Ok(ExerciseDto {
            id: e.id.clone(),
            title_id: e.title_id.clone(),
            prompt_id: e.prompt_id.clone(),
            design: crate::to_value(&e.design)?,
            answer: match &e.answer {
                HiddenAnswer::StrandCount(value) => HiddenAnswerDto::StrandCount { value: *value },
                HiddenAnswer::CrossingCount(value) => HiddenAnswerDto::CrossingCount { value: *value },
                HiddenAnswer::Design(d) => HiddenAnswerDto::Design { document: crate::to_value(d)? },
                HiddenAnswer::FingerprintSet(set) => {
                    HiddenAnswerDto::Fingerprints { set: set.iter().map(ToString::to_string).collect() }
                }
            },
            hint_ids: e.hint_ids.clone(),
            source: e.source.clone(),
            licence_note: e.licence_note.clone(),
            ext,
        })
    }
}

// ───────────────────────────── corpus ─────────────────────────────

/// The cultural region of a corpus entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum CorpusRegion {
    /// Irish.
    Irish,
    /// Northumbrian.
    Northumbrian,
    /// Welsh.
    Welsh,
    /// Pictish.
    Pictish,
    /// Scottish (non-Pictish, e.g. Strathclyde).
    Scottish,
    /// Anything else.
    Other,
}

/// What kind of object a corpus entry reconstructs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ObjectKind {
    /// A manuscript page.
    ManuscriptFolio {
        /// Holding library and shelfmark.
        shelfmark: String,
        /// Folio (`26v`).
        folio: String,
    },
    /// A carved stone.
    Stone {
        /// Catalogue number or the stone's catalogued name.
        catalogue_no: String,
        /// Where it is now.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        location: Option<String>,
    },
    /// Metalwork.
    Metalwork {
        /// Museum number.
        museum_no: String,
    },
}

/// How closely a corpus Design follows the object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Strand count and Break set checked against the cited image by a named
    /// reviewer (`reviewed_by`).
    Exact,
    /// Close, not reviewed.
    Close,
    /// Schematic: the kind of knotwork, not the carved or painted one.
    Schematic,
}

/// A historical corpus entry: a reconstruction as a grid file, never a
/// photograph. File `corpus/*.corpus.json`; `design` names the `.knot` file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct CorpusEntry {
    /// Entry id (`vendor.corpus.object-locator-element`).
    pub id: String,
    /// Title message id (one message per language).
    pub title_id: MsgId,
    /// Place, as catalogued.
    pub place: String,
    /// Region.
    pub region: CorpusRegion,
    /// Years CE, inclusive, as catalogued (approximate).
    pub date_range: [i32; 2],
    /// The object.
    pub object: ObjectKind,
    /// The primary citation: a published catalogue or facsimile.
    pub citation: Citation,
    /// Further citations (commentary, the analysis the entry illustrates).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub see_also: Vec<Citation>,
    /// States that no image is included and where a licensed one may be seen.
    pub image_licence_note: String,
    /// What was simplified, what is uncertain.
    pub reconstruction_notes: String,
    /// Exact, Close or Schematic.
    pub reconstruction_confidence: Confidence,
    /// The reviewer who checked an `Exact` entry against the cited image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_by: Option<String>,
    /// Path of the `.knot` Design, relative to the pack root.
    pub design: String,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}
