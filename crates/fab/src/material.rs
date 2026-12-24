//! Materials: the physical limits of what is cut, printed or stitched.
//!
//! Every convention-grade number is a [`Graded`] value: the number, its
//! [`Confidence`] grade (verified, supported, convention, unverified)
//! and who tested it. Shipped presets carry no `tested_by`; a user's
//! calibration ([`record_test`]) or edit ([`merge_material`]) sets it.
//!
//! The data lives here as Rust constants (no JSON parsing in fab);
//! `knotwork-format` ships the same values as bundled `*.material.json` files, and
//! a `knotwork-cli` conformance test asserts they are equal.

use alloc::borrow::Cow;
use alloc::string::String;

/// How far a value can be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Confidence {
    /// **V** — a primary source agrees (vendor documentation, a standard).
    Verified,
    /// **S** — a credible manufacturer, vendor or industry source agrees; or a
    /// user calibration was recorded.
    Supported,
    /// **C** — widely practised, no authoritative source.
    Convention,
    /// **U** — unverified: owner's value, untested, or edited by a user
    /// without a test record.
    Unverified,
}

impl Confidence {
    /// The one-letter grade (`'V'`, `'S'`, `'C'`, `'U'`).
    pub const fn letter(self) -> char {
        match self {
            Confidence::Verified => 'V',
            Confidence::Supported => 'S',
            Confidence::Convention => 'C',
            Confidence::Unverified => 'U',
        }
    }

    /// The snake_case name used in preset files (`"convention"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Confidence::Verified => "verified",
            Confidence::Supported => "supported",
            Confidence::Convention => "convention",
            Confidence::Unverified => "unverified",
        }
    }
}

/// How a value was measured.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Protocol {
    /// Bridge tear test: a coupon of bridges, 20 trace cycles, 20 roller
    /// passes, 5 wipes.
    TearTest,
    /// Pencil-offset calibration: trace a 20 mm square window three times.
    PencilTrace,
    /// LightBurn's kerf vernier test (`D.E / 40`).
    KerfVernier,
    /// Anything else, described in words.
    Other(String),
}

impl Protocol {
    /// The preset-file spelling (`"tear_test"`, …; free text for `Other`).
    pub fn as_str(&self) -> &str {
        match self {
            Protocol::TearTest => "tear_test",
            Protocol::PencilTrace => "pencil_trace",
            Protocol::KerfVernier => "kerf_vernier",
            Protocol::Other(s) => s,
        }
    }

    /// Parses the preset-file spelling; unknown text becomes `Other`.
    pub fn parse(s: &str) -> Protocol {
        match s {
            "tear_test" => Protocol::TearTest,
            "pencil_trace" => Protocol::PencilTrace,
            "kerf_vernier" => Protocol::KerfVernier,
            other => Protocol::Other(other.into()),
        }
    }
}

/// Who tested a value, when, with what (the "tested by" field).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TestedBy {
    /// Person or organisation.
    pub who: String,
    /// ISO date `YYYY-MM-DD` (fab has no clock; the caller supplies it).
    pub date: String,
    /// Tool or machine (`"Cameo 4, 0.5 mm pencil"`).
    pub tool: String,
    /// The protocol followed.
    pub method: Protocol,
    /// Free notes.
    pub notes: String,
}

/// A value with its confidence grade and test record.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Graded<T> {
    /// The value.
    pub value: T,
    /// How far it can be trusted.
    pub confidence: Confidence,
    /// The test that produced it, if any.
    pub tested_by: Option<TestedBy>,
}

impl<T> Graded<T> {
    /// A shipped value: no test record.
    pub const fn new(value: T, confidence: Confidence) -> Graded<T> {
        Graded { value, confidence, tested_by: None }
    }
}

/// Graded millimetres, the common case.
pub type GradedMm = Graded<f64>;

const fn v(mm: f64) -> Option<GradedMm> {
    Some(Graded::new(mm, Confidence::Verified))
}
const fn s(mm: f64) -> Option<GradedMm> {
    Some(Graded::new(mm, Confidence::Supported))
}
const fn c(mm: f64) -> Option<GradedMm> {
    Some(Graded::new(mm, Confidence::Convention))
}
const fn u(mm: f64) -> Option<GradedMm> {
    Some(Graded::new(mm, Confidence::Unverified))
}

/// What kind of stock a Material is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MaterialClass {
    /// Plastic film (PET/Mylar).
    Film,
    /// Plastic sheet (PETG, PP, LDPE, LLDPE).
    Sheet,
    /// Rigid board (plywood, acrylic).
    Board,
    /// Adhesive vinyl (PVC).
    Vinyl,
    /// Cast metal.
    Metal,
    /// Printed polymer (SLS).
    Polymer,
    /// Printed resin (SLA).
    Resin,
    /// Textile (Aida).
    Fabric,
    /// Paper or card.
    Paper,
}

impl MaterialClass {
    /// Every class, in declaration order.
    pub const ALL: [MaterialClass; 9] = [
        MaterialClass::Film,
        MaterialClass::Sheet,
        MaterialClass::Board,
        MaterialClass::Vinyl,
        MaterialClass::Metal,
        MaterialClass::Polymer,
        MaterialClass::Resin,
        MaterialClass::Fabric,
        MaterialClass::Paper,
    ];

    /// The preset-file spelling (`"film"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            MaterialClass::Film => "film",
            MaterialClass::Sheet => "sheet",
            MaterialClass::Board => "board",
            MaterialClass::Vinyl => "vinyl",
            MaterialClass::Metal => "metal",
            MaterialClass::Polymer => "polymer",
            MaterialClass::Resin => "resin",
            MaterialClass::Fabric => "fabric",
            MaterialClass::Paper => "paper",
        }
    }
}

/// May a laser cut this Material?
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum LaserPolicy {
    /// Lasers and plotters both.
    Allowed,
    /// Laser only: plotters cannot cut it (plywood, acrylic, thick polyolefins).
    Only,
    /// Never laser it (PVC releases chlorine).
    Never,
}

impl LaserPolicy {
    /// The preset-file spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            LaserPolicy::Allowed => "allowed",
            LaserPolicy::Only => "only",
            LaserPolicy::Never => "never",
        }
    }
}

/// Printability limits of a Solid Material, mm.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Printability {
    /// Minimum wall thickness.
    pub min_wall_mm: f64,
    /// Minimum unsupported wire diameter.
    pub min_wire_mm: f64,
    /// Smallest detail.
    pub detail_mm: f64,
    /// Clearance between parts.
    pub clearance_mm: f64,
    /// Overall shrink in percent (cast metals ≈ 3 %).
    pub shrink_pct: Option<f64>,
    /// Grade of the four limits.
    pub confidence: Confidence,
}

/// A textile ground.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Fabric {
    /// Stitches per inch (Aida count).
    pub count_per_in: f64,
}

impl Fabric {
    /// Stitch pitch in mm: `25.4 / count`.
    pub fn pitch_mm(&self) -> f64 {
        25.4 / self.count_per_in
    }
}

/// The physical limits of what is being cut, printed or stitched.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Material {
    /// Bare id for shipped presets (`"pet_190"`), `vendor.name` for user ones.
    pub id: Cow<'static, str>,
    /// Display name (English; the UI may translate shipped ids).
    pub label: Cow<'static, str>,
    /// Stock class.
    pub class: MaterialClass,
    /// Thickness.
    pub thickness_mm: Option<GradedMm>,
    /// Minimum Bridge width (stencils).
    pub min_bridge_mm: Option<GradedMm>,
    /// Minimum feature / slot width and breathing room.
    pub min_feature_mm: Option<GradedMm>,
    /// Minimum free piece (laser fall-through, disintegration).
    pub min_piece_mm: Option<GradedMm>,
    /// Maximum Bridge length; `None` = check off.
    pub max_bridge_length_mm: Option<GradedMm>,
    /// `k` of `bridge ≥ max(min_bridge, k · width)` (0..0.5).
    pub bridge_k: f64,
    /// Laser kerf.
    pub kerf_mm: Option<GradedMm>,
    /// Laser compatibility.
    pub laser: LaserPolicy,
    /// Compatible cutter Profile ids (informational; the gates are
    /// [`Material::laser`] and the Profile's cutter limits).
    pub cutters: Cow<'static, [Cow<'static, str>]>,
    /// Solid printability limits.
    pub printability: Option<Printability>,
    /// Density in g/cm³ (Solid weight estimate).
    pub density_g_cm3: Option<Graded<f64>>,
    /// Chart ground.
    pub fabric: Option<Fabric>,
    /// Calibrated pencil offset (set by the calibration wizard).
    pub pencil_offset_mm: Option<GradedMm>,
    /// Hidden from pickers until tested (`pp_sheet`).
    pub hidden: bool,
    /// Fluent ids of notes shown with the Material.
    pub notes: Cow<'static, [Cow<'static, str>]>,
}

impl Material {
    /// Thickness value, if known.
    pub fn thickness(&self) -> Option<f64> {
        self.thickness_mm.as_ref().map(|g| g.value)
    }

    /// True for plastic film or sheet (PET, PETG, PP, polyolefins): the
    /// Materials that need "cut one sheet at a time" on a laser.
    pub fn is_plastic_film(&self) -> bool {
        matches!(self.class, MaterialClass::Film | MaterialClass::Sheet)
    }
}

/// A Graded field of a [`Material`], for [`record_test`] and [`MaterialPatch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GradedField {
    /// [`Material::thickness_mm`].
    Thickness,
    /// [`Material::min_bridge_mm`].
    MinBridge,
    /// [`Material::min_feature_mm`].
    MinFeature,
    /// [`Material::min_piece_mm`].
    MinPiece,
    /// [`Material::max_bridge_length_mm`].
    MaxBridgeLength,
    /// [`Material::kerf_mm`].
    Kerf,
    /// [`Material::pencil_offset_mm`].
    PencilOffset,
    /// [`Material::density_g_cm3`].
    Density,
}

impl GradedField {
    /// Every graded field.
    pub const ALL: [GradedField; 8] = [
        GradedField::Thickness,
        GradedField::MinBridge,
        GradedField::MinFeature,
        GradedField::MinPiece,
        GradedField::MaxBridgeLength,
        GradedField::Kerf,
        GradedField::PencilOffset,
        GradedField::Density,
    ];

    fn slot(self, m: &mut Material) -> &mut Option<Graded<f64>> {
        match self {
            GradedField::Thickness => &mut m.thickness_mm,
            GradedField::MinBridge => &mut m.min_bridge_mm,
            GradedField::MinFeature => &mut m.min_feature_mm,
            GradedField::MinPiece => &mut m.min_piece_mm,
            GradedField::MaxBridgeLength => &mut m.max_bridge_length_mm,
            GradedField::Kerf => &mut m.kerf_mm,
            GradedField::PencilOffset => &mut m.pencil_offset_mm,
            GradedField::Density => &mut m.density_g_cm3,
        }
    }

    /// Reads the field.
    pub fn get(self, m: &Material) -> Option<&Graded<f64>> {
        match self {
            GradedField::Thickness => m.thickness_mm.as_ref(),
            GradedField::MinBridge => m.min_bridge_mm.as_ref(),
            GradedField::MinFeature => m.min_feature_mm.as_ref(),
            GradedField::MinPiece => m.min_piece_mm.as_ref(),
            GradedField::MaxBridgeLength => m.max_bridge_length_mm.as_ref(),
            GradedField::Kerf => m.kerf_mm.as_ref(),
            GradedField::PencilOffset => m.pencil_offset_mm.as_ref(),
            GradedField::Density => m.density_g_cm3.as_ref(),
        }
    }
}

/// One edit of a graded field: `Some(value)` sets it, `None` clears it.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldEdit {
    /// Which field.
    pub field: GradedField,
    /// The new value (`None` removes the limit).
    pub value: Option<f64>,
    /// The test that produced the value; without one the value is graded
    /// [`Confidence::Unverified`].
    pub tested_by: Option<TestedBy>,
}

/// User edits over a shipped Material.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MaterialPatch {
    /// New id (a user copy gets its own `vendor.name` id).
    pub id: Option<String>,
    /// New display name.
    pub label: Option<String>,
    /// Graded field edits, applied in order.
    pub fields: alloc::vec::Vec<FieldEdit>,
    /// New `bridge_k` (clamped to 0..0.5).
    pub bridge_k: Option<f64>,
    /// New laser policy.
    pub laser: Option<LaserPolicy>,
    /// Show or hide.
    pub hidden: Option<bool>,
}

/// Applies user edits to a Material. An edited numeric field drops
/// to [`Confidence::Unverified`] unless the edit carries a `tested_by`, in
/// which case it becomes [`Confidence::Supported`] with that record. Recording
/// a test un-hides a hidden Material (`pp_sheet`).
pub fn merge_material(base: &Material, patch: &MaterialPatch) -> Material {
    let mut m = base.clone();
    if let Some(id) = &patch.id {
        m.id = Cow::Owned(id.clone());
    }
    if let Some(label) = &patch.label {
        m.label = Cow::Owned(label.clone());
    }
    for e in &patch.fields {
        let slot = e.field.slot(&mut m);
        *slot = e.value.filter(|v| v.is_finite()).map(|value| match &e.tested_by {
            Some(t) => Graded { value, confidence: Confidence::Supported, tested_by: Some(t.clone()) },
            None => Graded { value, confidence: Confidence::Unverified, tested_by: None },
        });
        if e.tested_by.is_some() {
            m.hidden = false;
        }
    }
    if let Some(k) = patch.bridge_k.filter(|k| k.is_finite()) {
        m.bridge_k = k.clamp(0.0, 0.5);
    }
    if let Some(l) = patch.laser {
        m.laser = l;
    }
    if let Some(h) = patch.hidden {
        m.hidden = h;
    }
    m
}

/// Stores a calibration result on a user's Material copy: the value becomes
/// [`Confidence::Supported`] with the test
/// record, and a hidden Material is shown.
pub fn record_test(material: &mut Material, field: GradedField, value: f64, tested_by: TestedBy) {
    *field.slot(material) = Some(Graded { value, confidence: Confidence::Supported, tested_by: Some(tested_by) });
    material.hidden = false;
}

/// The pencil offset from the 20 mm calibration square:
/// `(mean − nominal) / 2`. `None` with fewer than three readings, a
/// non-finite reading or a spread over 0.2 mm.
pub fn calibrate_pencil_offset(measured_mm: &[f64], nominal_mm: f64) -> Option<f64> {
    if measured_mm.len() < 3 || measured_mm.iter().any(|m| !m.is_finite()) || !nominal_mm.is_finite() {
        return None;
    }
    let lo = measured_mm.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = measured_mm.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if hi - lo > 0.2 + 1e-12 {
        return None;
    }
    let mean = measured_mm.iter().sum::<f64>() / measured_mm.len() as f64;
    Some((mean - nominal_mm) / 2.0)
}

// ───────────────────────────── shipped data ─────────────────────────────

const PLOTTERS: &[Cow<'static, str>] = &[
    Cow::Borrowed("cricut_12x12"),
    Cow::Borrowed("cricut_12x24"),
    Cow::Borrowed("silhouette_svg"),
    Cow::Borrowed("silhouette_dxf"),
    Cow::Borrowed("generic_plotter"),
];
const PLOTTERS_AND_LASERS: &[Cow<'static, str>] = &[
    Cow::Borrowed("cricut_12x12"),
    Cow::Borrowed("cricut_12x24"),
    Cow::Borrowed("silhouette_svg"),
    Cow::Borrowed("silhouette_dxf"),
    Cow::Borrowed("generic_plotter"),
    Cow::Borrowed("lightburn"),
    Cow::Borrowed("glowforge"),
    Cow::Borrowed("xtool"),
    Cow::Borrowed("generic_laser"),
    Cow::Borrowed("ponoko"),
];
const LASERS: &[Cow<'static, str>] = &[
    Cow::Borrowed("lightburn"),
    Cow::Borrowed("glowforge"),
    Cow::Borrowed("xtool"),
    Cow::Borrowed("generic_laser"),
    Cow::Borrowed("ponoko"),
];
const KNIFE_AND_LASERS: &[Cow<'static, str>] = &[
    Cow::Borrowed("cricut_knife"),
    Cow::Borrowed("lightburn"),
    Cow::Borrowed("glowforge"),
    Cow::Borrowed("xtool"),
    Cow::Borrowed("generic_laser"),
    Cow::Borrowed("ponoko"),
];
const NONE: &[Cow<'static, str>] = &[];

const fn notes(n: &'static [Cow<'static, str>]) -> Cow<'static, [Cow<'static, str>]> {
    Cow::Borrowed(n)
}

/// A stencil/laser Material with the common defaults.
const fn stencil(
    id: &'static str,
    label: &'static str,
    class: MaterialClass,
    thickness_mm: Option<GradedMm>,
    min_bridge_mm: Option<GradedMm>,
    min_feature_mm: Option<GradedMm>,
    min_piece_mm: Option<GradedMm>,
    kerf_mm: Option<GradedMm>,
    laser: LaserPolicy,
    cutters: &'static [Cow<'static, str>],
    note: &'static [Cow<'static, str>],
) -> Material {
    Material {
        id: Cow::Borrowed(id),
        label: Cow::Borrowed(label),
        class,
        thickness_mm,
        min_bridge_mm,
        min_feature_mm,
        min_piece_mm,
        max_bridge_length_mm: None,
        bridge_k: 0.25,
        kerf_mm,
        laser,
        cutters: Cow::Borrowed(cutters),
        printability: None,
        density_g_cm3: None,
        fabric: None,
        pencil_offset_mm: None,
        hidden: false,
        notes: notes(note),
    }
}

const fn solid(
    id: &'static str,
    label: &'static str,
    class: MaterialClass,
    p: Printability,
    density: f64,
    note: &'static [Cow<'static, str>],
) -> Material {
    Material {
        id: Cow::Borrowed(id),
        label: Cow::Borrowed(label),
        class,
        thickness_mm: None,
        min_bridge_mm: None,
        min_feature_mm: None,
        min_piece_mm: None,
        max_bridge_length_mm: None,
        bridge_k: 0.25,
        kerf_mm: None,
        laser: LaserPolicy::Allowed,
        cutters: Cow::Borrowed(NONE),
        printability: Some(p),
        density_g_cm3: Some(Graded::new(density, Confidence::Convention)),
        fabric: None,
        pencil_offset_mm: None,
        hidden: false,
        notes: notes(note),
    }
}

const fn aida(id: &'static str, label: &'static str, count: f64) -> Material {
    Material {
        id: Cow::Borrowed(id),
        label: Cow::Borrowed(label),
        class: MaterialClass::Fabric,
        thickness_mm: None,
        min_bridge_mm: None,
        min_feature_mm: None,
        min_piece_mm: None,
        max_bridge_length_mm: None,
        bridge_k: 0.25,
        kerf_mm: None,
        laser: LaserPolicy::Allowed,
        cutters: Cow::Borrowed(NONE),
        printability: None,
        density_g_cm3: None,
        fabric: Some(Fabric { count_per_in: count }),
        pencil_offset_mm: None,
        hidden: false,
        notes: Cow::Borrowed(NONE),
    }
}

const fn printability(
    wall: f64,
    wire: f64,
    detail: f64,
    clearance: f64,
    shrink: Option<f64>,
    g: Confidence,
) -> Printability {
    Printability {
        min_wall_mm: wall,
        min_wire_mm: wire,
        detail_mm: detail,
        clearance_mm: clearance,
        shrink_pct: shrink,
        confidence: g,
    }
}

const fn hidden(mut m: Material) -> Material {
    m.hidden = true;
    m
}

use LaserPolicy::{Allowed, Never, Only};
use MaterialClass::{Board, Film, Metal, Paper, Polymer, Resin, Sheet, Vinyl};

static MATERIALS: [Material; 21] = [
    // ── stencil and laser ──
    stencil(
        "pet_100",
        "Mylar/PET film 0.10 mm (4 mil)",
        Film,
        s(0.10),
        c(1.5),
        c(1.0),
        None,
        u(0.10),
        Allowed,
        PLOTTERS_AND_LASERS,
        &[Cow::Borrowed("fab-material-note-pet-100")],
    ),
    stencil(
        "pet_190",
        "Mylar/PET film 0.19 mm (7.5 mil)",
        Film,
        s(0.19),
        c(1.5),
        c(1.0),
        None,
        u(0.10),
        Allowed,
        PLOTTERS_AND_LASERS,
        &[Cow::Borrowed("fab-material-note-pet-190")],
    ),
    stencil(
        "pet_250",
        "Mylar/PET film 0.25 mm (10 mil)",
        Film,
        s(0.25),
        c(1.2),
        c(1.0),
        None,
        u(0.15),
        Allowed,
        PLOTTERS_AND_LASERS,
        &[Cow::Borrowed("fab-material-note-pet-250")],
    ),
    stencil(
        "pet_360",
        "Mylar/PET film 0.36 mm (14 mil)",
        Film,
        s(0.36),
        c(1.0),
        s(1.0),
        None,
        u(0.15),
        Allowed,
        PLOTTERS_AND_LASERS,
        &[Cow::Borrowed("fab-material-note-pet-360")],
    ),
    stencil(
        "petg_laser",
        "PETG sheet (laser bureau)",
        Sheet,
        None,
        v(1.0),
        v(1.0),
        v(6.0),
        v(0.2),
        Only,
        LASERS,
        &[Cow::Borrowed("fab-material-note-petg-laser")],
    ),
    hidden(stencil(
        "pp_sheet",
        "PP folder plastic",
        Sheet,
        u(0.3),
        u(2.0),
        u(1.5),
        None,
        None,
        Allowed,
        PLOTTERS,
        &[Cow::Borrowed("fab-material-note-pp-sheet")],
    )),
    stencil(
        "ldpe_1000",
        "LDPE 1.0 mm (40 mil)",
        Sheet,
        s(1.0),
        c(2.0),
        s(1.0),
        s(6.0),
        u(0.2),
        Only,
        LASERS,
        &[Cow::Borrowed("fab-material-note-ldpe")],
    ),
    stencil(
        "lldpe_1600",
        "LLDPE 1.6 mm (1/16 in)",
        Sheet,
        s(1.6),
        c(3.0),
        s(1.0),
        s(6.0),
        u(0.2),
        Only,
        LASERS,
        &[Cow::Borrowed("fab-material-note-lldpe")],
    ),
    stencil(
        "lldpe_3200",
        "LLDPE 3.2 mm (1/8 in)",
        Sheet,
        s(3.2),
        c(3.0),
        s(1.0),
        s(6.0),
        u(0.3),
        Only,
        LASERS,
        &[Cow::Borrowed("fab-material-note-lldpe")],
    ),
    stencil(
        "ply_3",
        "Plywood 3 mm",
        Board,
        s(3.0),
        c(3.0),
        v(1.0),
        v(6.0),
        c(0.2),
        Only,
        LASERS,
        &[Cow::Borrowed("fab-material-note-board")],
    ),
    stencil(
        "acrylic_3",
        "Acrylic 3 mm",
        Board,
        s(3.0),
        c(3.0),
        v(1.0),
        v(6.0),
        v(0.2),
        Only,
        LASERS,
        &[Cow::Borrowed("fab-material-note-board")],
    ),
    stencil(
        "vinyl_adhesive",
        "Stencil vinyl, adhesive (single use)",
        Vinyl,
        s(0.16),
        None,
        u(0.5),
        None,
        None,
        Never,
        PLOTTERS,
        &[Cow::Borrowed("fab-material-note-vinyl")],
    ),
    stencil(
        "card_diode",
        "Card (diode laser)",
        Paper,
        None,
        None,
        None,
        None,
        u(0.06),
        Allowed,
        KNIFE_AND_LASERS,
        &[Cow::Borrowed("fab-material-note-card-diode")],
    ),
    // ── solid ──
    solid(
        "silver_925",
        "Sterling silver 925 (lost wax)",
        Metal,
        printability(0.8, 1.0, 0.3, 0.3, Some(3.0), Confidence::Verified),
        10.4,
        &[Cow::Borrowed("fab-material-note-cast-shrink")],
    ),
    solid(
        "brass_tin",
        "Tin brass (lost wax)",
        Metal,
        printability(0.8, 1.0, 0.35, 0.3, Some(3.0), Confidence::Verified),
        8.5,
        &[Cow::Borrowed("fab-material-note-cast-shrink")],
    ),
    solid(
        "pa12_sls",
        "Nylon PA12 (SLS)",
        Polymer,
        printability(0.7, 0.8, 0.2, 0.5, None, Confidence::Verified),
        1.01,
        NONE,
    ),
    solid(
        "resin_sla",
        "Resin (SLA)",
        Resin,
        printability(0.5, 0.6, 0.3, 0.3, None, Confidence::Unverified),
        1.15,
        NONE,
    ),
    // ── chart ──
    aida("aida_11", "Aida 11 count", 11.0),
    aida("aida_14", "Aida 14 count", 14.0),
    aida("aida_16", "Aida 16 count", 16.0),
    aida("aida_18", "Aida 18 count", 18.0),
];

/// The shipped Materials: stencil and laser stock from the reviewed
/// rules — `pet_100`, `pet_190` (plotter default), `pet_250`
/// (durable default), `pet_360`, `petg_laser`, `pp_sheet` (hidden until
/// tear-tested), `ldpe_1000`, `lldpe_1600`, `lldpe_3200`, `ply_3`,
/// `acrylic_3`, `vinyl_adhesive`, `card_diode`; Solid printability Materials
/// `silver_925`, `brass_tin`, `pa12_sls`, `resin_sla`; Chart grounds
/// `aida_11` … `aida_18`. None carries a `tested_by`.
pub fn shipped_materials() -> &'static [Material] {
    &MATERIALS
}

/// A shipped Material by id.
pub fn shipped_material(id: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|m| m.id == id)
}
