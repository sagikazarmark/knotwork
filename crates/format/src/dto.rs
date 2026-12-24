//! The file-shape DTOs.
//!
//! These types *are* the `.knot` JSON contract: field order is key order, serde
//! attributes are the spelling, and the JSON Schema is generated from them. They are
//! deliberately separate from `knotwork_core::Design` and `knotwork_geom::Style`; the only
//! place the two meet is the private `convert` module.
//!
//! Conventions:
//! * every object DTO ends with `#[serde(flatten)] ext: Map` — unknown keys are kept
//!   and re-emitted after the known keys in bytewise order;
//! * tagged unions are internally tagged by `"kind"` and have a final
//!   `Unknown(Value)` variant that keeps a member of a newer kind verbatim;
//! * all floats are [`Num`], which refuses to serialise NaN/∞.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;

use serde::de::{self, DeserializeOwned, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::document::{Editor, FabricationDto, Meta, MigrationNote, PresetsInline, View};

/// A JSON object of preserved unknown keys (insertion-ordered; sorted on write).
pub type Map = serde_json::Map<String, Value>;

// ───────────────────────────── helpers ─────────────────────────────

/// A finite JSON number. Serialising NaN or ±∞ is an error.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]
pub struct Num(pub f64);

impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if !self.0.is_finite() {
            return Err(serde::ser::Error::custom(alloc::format!("non-finite number {}", self.0)));
        }
        s.serialize_f64(self.0)
    }
}

impl<'de> Deserialize<'de> for Num {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        f64::deserialize(d).map(Num)
    }
}

impl From<f64> for Num {
    fn from(v: f64) -> Num {
        Num(v)
    }
}

/// A JSON object with string keys whose entry order is explicit (sorted by the
/// conversion layer), so no hash or tree map ever reaches the writer.
#[derive(Clone, Debug, PartialEq)]
pub struct StrMap<V>(pub Vec<(String, V)>);

impl<V> Default for StrMap<V> {
    fn default() -> Self {
        StrMap(Vec::new())
    }
}

#[cfg(feature = "schemars")]
impl<V: schemars::JsonSchema> schemars::JsonSchema for StrMap<V> {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        alloc::format!("Map_of_{}", V::schema_name()).into()
    }
    fn json_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let v = g.subschema_for::<V>();
        schemars::json_schema!({ "type": "object", "additionalProperties": v })
    }
    fn inline_schema() -> bool {
        true
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for Num {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "Number".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "number" })
    }
    fn inline_schema() -> bool {
        true
    }
}

impl<V> StrMap<V> {
    /// True when empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Number of entries.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Sorts entries bytewise by key.
    pub fn sort(&mut self) {
        self.0.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    }
    /// Looks up a key.
    pub fn get(&self, key: &str) -> Option<&V> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    /// Inserts or replaces a key, keeping entries sorted bytewise.
    pub fn insert(&mut self, key: String, value: V) {
        match self.0.binary_search_by(|(k, _)| k.as_bytes().cmp(key.as_bytes())) {
            Ok(i) => self.0[i].1 = value,
            Err(i) => self.0.insert(i, (key, value)),
        }
    }
}

impl<V: Serialize> Serialize for StrMap<V> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            m.serialize_entry(k, v)?;
        }
        m.end()
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for StrMap<V> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V2<V>(PhantomData<V>);
        impl<'de, V: Deserialize<'de>> Visitor<'de> for V2<V> {
            type Value = StrMap<V>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<StrMap<V>, A::Error> {
                let mut out: Vec<(String, V)> = Vec::new();
                while let Some((k, v)) = a.next_entry::<String, V>()? {
                    if out.iter().any(|(e, _)| *e == k) {
                        return Err(de::Error::custom(alloc::format!("duplicate key {k:?}")));
                    }
                    out.push((k, v));
                }
                Ok(StrMap(out))
            }
        }
        d.deserialize_map(V2(PhantomData))
    }
}

pub(crate) fn kind_of(v: &Value) -> Option<&str> {
    v.get("kind").and_then(Value::as_str)
}

fn without_kind(mut v: Value) -> Value {
    if let Value::Object(m) = &mut v {
        m.shift_remove("kind");
    }
    v
}

fn from_val<T: DeserializeOwned, E: de::Error>(v: Value) -> Result<T, E> {
    T::deserialize(v).map_err(E::custom)
}

pub(crate) fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero_i8(v: &i8) -> bool {
    *v == 0
}

fn default_units() -> String {
    "mm".to_owned()
}

/// Implements `Deserialize` (dispatch on `"kind"`, unknown kinds → `Unknown`) and,
/// with feature `schemars`, `JsonSchema` (`anyOf` of the tagged members plus an
/// object whose `kind` is none of the known ones).
macro_rules! kind_union {
    ($ty:ident, $name:literal, { $($kind:literal => $var:ident($inner:ty)),* $(,)? }) => {
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let v = Value::deserialize(d)?;
                let Some(kind) = kind_of(&v) else {
                    return Err(de::Error::custom(concat!("expected a ", $name, " object with a string \"kind\"")));
                };
                match kind {
                    $($kind => from_val::<$inner, D::Error>(without_kind(v)).map($ty::$var),)*
                    _ => Ok($ty::Unknown(v)),
                }
            }
        }

        #[cfg(feature = "schemars")]
        impl schemars::JsonSchema for $ty {
            fn schema_name() -> alloc::borrow::Cow<'static, str> {
                $name.into()
            }
            fn json_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
                let members = alloc::vec![$(crate::schema::tagged($kind, g.subschema_for::<$inner>())),*];
                crate::schema::kind_union(members, &[$($kind),*])
            }
        }
    };
}

// ───────────────────────────── document ─────────────────────────────

/// The whole `.knot` file, in canonical key order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "KnotDocument"))]
pub struct DocumentDto {
    /// Always `"knot"`; first key, for sniffing.
    #[cfg_attr(feature = "schemars", schemars(extend("const" = "knot")))]
    pub format: String,
    /// Semver of the format the file follows (`1.x.y` for this schema).
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^1\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")))]
    pub format_version: String,
    /// Informational; never used for logic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    /// RFC 3339 UTC; only when the user enabled dates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    /// RFC 3339 UTC; only when the user enabled dates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    /// Title, author, licence, notes, tags…
    #[serde(default, skip_serializing_if = "Meta::is_empty")]
    pub meta: Meta,
    /// The Design.
    pub design: DesignDto,
    /// The Style.
    pub style: StyleDto,
    /// View state.
    #[serde(default, skip_serializing_if = "View::is_default")]
    pub view: View,
    /// Editor-only state.
    #[serde(default, skip_serializing_if = "Editor::is_empty")]
    pub editor: Editor,
    /// Fabrication settings (data only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fabrication: Option<FabricationDto>,
    /// Snapshots of every referenced preset.
    #[serde(default, skip_serializing_if = "PresetsInline::is_empty")]
    pub presets_inline: PresetsInline,
    /// Data a migration could not map; never removed.
    #[serde(rename = "_migration_notes", default, skip_serializing_if = "Vec::is_empty")]
    pub migration_notes: Vec<MigrationNote>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

// ───────────────────────────── design ─────────────────────────────

/// The `design` object.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Design"))]
pub struct DesignDto {
    /// The Source, tagged by `kind`.
    pub source: SourceDto,
    /// Per-element overrides.
    #[serde(default, skip_serializing_if = "OverridesDto::is_empty")]
    pub overrides: OverridesDto,
    /// Inverts every Crossing.
    #[serde(default)]
    pub global_flip: bool,
    /// The weave rule.
    #[serde(default)]
    pub weave_mode: WeaveModeDto,
    /// Terminations, sorted by id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terminations: Vec<TerminationEntry>,
    /// Capsule placements (`PlacementDto` objects, sorted by id; format 1.2). Kept
    /// verbatim, with the Design unbuildable, when one does not parse or names a
    /// Capsule missing from `capsule_library`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capsules: Vec<Value>,
    /// Capsules defined inline, sorted by id (format 1.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capsule_library: Vec<CapsuleDefDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// The `design.source` union.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum SourceDto {
    /// `"kind": "grid"`.
    #[serde(rename = "grid")]
    Grid(GridSourceDto),
    /// `"kind": "free"`.
    #[serde(rename = "free")]
    Free(FreeSourceDto),
    /// `"kind": "polar"`.
    #[serde(rename = "polar")]
    Polar(PolarSourceDto),
    /// `"kind": "lattice"`.
    #[serde(rename = "lattice")]
    Lattice(Box<LatticeSourceDto>),
    /// `"kind": "border"` (format 1.2).
    #[serde(rename = "border")]
    Border(Box<BorderSourceDto>),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(SourceDto, "Source", {
    "grid" => Grid(GridSourceDto),
    "free" => Free(FreeSourceDto),
    "polar" => Polar(PolarSourceDto),
    "lattice" => Lattice(Box<LatticeSourceDto>),
    "border" => Border(Box<BorderSourceDto>)
});

/// A Grid Source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "GridSource"))]
pub struct GridSourceDto {
    /// Columns, 1..=1024.
    #[cfg_attr(feature = "schemars", schemars(range(min = 1, max = 1024)))]
    pub cols: u32,
    /// Rows in half steps, 0.5..=1024.
    #[cfg_attr(feature = "schemars", schemars(range(min = 0.5, max = 1024), extend("multipleOf" = 0.5)))]
    pub rows: Num,
    /// `"closed"` or `{ "open": [sides] }`.
    #[serde(default)]
    pub border: BorderDto,
    /// `[x, y, "h"|"v"]` in doubled coordinates, sorted by `(y, x)`.
    #[serde(default)]
    pub breaks: Vec<BreakDto>,
    /// Masked rectangles `[col, row, w, h]`, sorted by `(row, col)`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub masks: Vec<[u32; 4]>,
    /// Chart-mode stitch parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stitch: Option<StitchDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Chart-mode stitch parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Stitch"))]
pub struct StitchDto {
    /// Stitches per cell.
    pub cell: u32,
    /// Ribbon width in stitches.
    pub width: u32,
    /// Gap in stitches.
    pub gap: u32,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A Break triple `[x, y, "h"|"v"]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Break"))]
pub struct BreakDto(pub i32, pub i32, pub BreakDir);

/// The orientation letter of a Break.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum BreakDir {
    /// `"h"`: Horizontal.
    #[serde(rename = "h")]
    H,
    /// `"v"`: Vertical.
    #[serde(rename = "v")]
    V,
}

/// The Grid perimeter: `"closed"` or `{ "open": ["n", "e", "s", "w"] }`.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum BorderDto {
    /// Strands turn back at every perimeter Pivot.
    #[default]
    Closed,
    /// Open sides, in N, E, S, W order (letters `n e s w`).
    Open(Vec<String>),
}

impl Serialize for BorderDto {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            BorderDto::Closed => s.serialize_str("closed"),
            BorderDto::Open(sides) => {
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry("open", sides)?;
                m.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for BorderDto {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        match v {
            Value::String(s) if s == "closed" => Ok(BorderDto::Closed),
            Value::Object(mut m) if m.len() == 1 && m.contains_key("open") => {
                let sides = m.shift_remove("open").unwrap_or_default();
                from_val(sides).map(BorderDto::Open)
            }
            _ => Err(de::Error::custom("expected \"closed\" or { \"open\": [sides] }")),
        }
    }
}

/// A Polar Source: `{ "kind": "polar", "sectors", "rings", "shape", "breaks", "masks"? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PolarSource"))]
pub struct PolarSourceDto {
    /// Sectors, 3..=1024.
    #[cfg_attr(feature = "schemars", schemars(range(min = 3, max = 1024)))]
    pub sectors: u32,
    /// Rings in half steps, 0.5..=1024 (whole for a disc or rosette).
    #[cfg_attr(feature = "schemars", schemars(range(min = 0.5, max = 1024), extend("multipleOf" = 0.5)))]
    pub rings: Num,
    /// `{ "kind": "annulus" }`, `{ "kind": "disc" }` or `{ "kind": "rosette", "k" }`.
    #[serde(default)]
    pub shape: PolarShapeDto,
    /// `[sector2, ring2, "t"|"r"]` in doubled polar coordinates, sorted by `(ring2, sector2)`.
    #[serde(default)]
    pub breaks: Vec<PolarBreakDto>,
    /// Masked rectangles `[sector, ring, w, h]`, sorted by `(ring, sector)`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub masks: Vec<[u32; 4]>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `polar.shape`: how the innermost ring is built.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PolarShape"))]
pub struct PolarShapeDto {
    /// `"annulus"`, `"disc"` or `"rosette"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["annulus", "disc", "rosette"])))]
    pub kind: String,
    /// Rosette: corners of the central polygon (≥ 3, dividing the sectors).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub k: Option<u32>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Default for PolarShapeDto {
    fn default() -> Self {
        PolarShapeDto { kind: "annulus".into(), k: None, ext: Map::new() }
    }
}

/// A Polar Break `[sector2, ring2, "t"|"r"]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PolarBreak"))]
pub struct PolarBreakDto(pub i32, pub i32, pub PolarBreakDir);

/// The orientation letter of a Polar Break.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum PolarBreakDir {
    /// `"t"`: tangential (along the ring).
    #[serde(rename = "t")]
    T,
    /// `"r"`: radial.
    #[serde(rename = "r")]
    R,
}

/// A lattice Source: `{ "kind": "lattice", "lattice", "extent", "breaks", "masks"? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "LatticeSource"))]
pub struct LatticeSourceDto {
    /// `{ "kind": "tri" | "hex" | "tilted" | "square" }` or
    /// `{ "kind": "wrapped", "base": { "kind": "square" }, "wrap": … }`.
    pub lattice: LatticeKindDto,
    /// `{ "kind": "rect", "cols", "rows" }`, `{ "kind": "triangle", "side" }`,
    /// `{ "kind": "parallelogram", "a", "b" }` or `{ "kind": "hexagon", "radius" }`.
    pub extent: LatticeExtentDto,
    /// `[x, y, "h"|"v"]` (square, tilted, wrapped) or `[x, y, "a"|"x"]` (tri, hex:
    /// along / across the edge), sorted by `(y, x)`.
    #[serde(default)]
    pub breaks: Vec<LatticeBreakDto>,
    /// Masked rectangles `[col, row, w, h]` of cells (tri: lattice points; hex:
    /// hexagons), sorted by `(row, col)`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub masks: Vec<[u32; 4]>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `lattice.lattice`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "LatticeKind"))]
pub struct LatticeKindDto {
    /// `"square"`, `"tri"`, `"hex"`, `"tilted"` or `"wrapped"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["square", "tri", "hex", "tilted", "wrapped"])))]
    pub kind: String,
    /// Wrapped: the lattice that is wrapped (`{ "kind": "square" }`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Box<LatticeKindDto>>,
    /// Wrapped: `{ "kind": "cylinder", "axis": "x"|"y" }` or `{ "kind": "torus" }`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap: Option<WrapDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `lattice.lattice.wrap`. A cylinder's `axis` stays open: `"y"` glues left and
/// right (a horizontal band), `"x"` top and bottom.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Wrap"))]
pub struct WrapDto {
    /// `"cylinder"` or `"torus"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["cylinder", "torus"])))]
    pub kind: String,
    /// Cylinder: `"x"` or `"y"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["x", "y"])))]
    pub axis: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `lattice.extent`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "LatticeExtent"))]
pub struct LatticeExtentDto {
    /// `"rect"`, `"triangle"`, `"parallelogram"` or `"hexagon"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["rect", "triangle", "parallelogram", "hexagon"])))]
    pub kind: String,
    /// Rect: columns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cols: Option<u32>,
    /// Rect: rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    /// Triangle: lattice points per side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<u32>,
    /// Parallelogram: points along `(1, 0)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<u32>,
    /// Parallelogram: points along `(0, 1)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<u32>,
    /// Hexagon: radius.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<u32>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A lattice Break `[x, y, letter]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "LatticeBreak"))]
pub struct LatticeBreakDto(pub i32, pub i32, pub LatticeBreakDir);

/// The letter of a lattice Break.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum LatticeBreakDir {
    /// `"h"`: Horizontal (square, tilted, wrapped).
    #[serde(rename = "h")]
    H,
    /// `"v"`: Vertical (square, tilted, wrapped).
    #[serde(rename = "v")]
    V,
    /// `"a"`: along the edge, Wall-along (tri, hex).
    #[serde(rename = "a")]
    A,
    /// `"x"`: across the edge, Wall-across (tri, hex).
    #[serde(rename = "x")]
    X,
}

/// A Border Source (format 1.2): `{ "kind": "border", "path", "unit", "corner",
/// "fit", "repeats"?, "terminations" }`. The repeat count is derived
/// from the fit unless `repeats` fixes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "BorderSource"))]
pub struct BorderSourceDto {
    /// The centre line, in cells.
    pub path: BorderPathDto,
    /// The repeating Unit: `{ "inline": <grid source> }` (`rows` = Border width)
    /// or `{ "ref": "<capsule id>" }`.
    pub unit: UnitRefDto,
    /// `"plait"` (default), `"mitre"`, `"bend"`, or a Corner unit
    /// `{ "inline": <grid source> }` / `{ "ref": "<capsule id>" }`.
    #[serde(default)]
    pub corner: CornerDto,
    /// `{ "kind": "stretch", "tolerance": 0.05 }` (default), `{ "kind": "spacer" }`
    /// or `{ "kind": "exact" }`.
    #[serde(default)]
    pub fit: FitDto,
    /// An explicit repeat count (omitted: the best fit candidate).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schemars", schemars(range(min = 1)))]
    pub repeats: Option<u32>,
    /// `[start, end]`: `null` turns the strands back; `"point"`, `"loop"` or
    /// `{ "kind": "zoomorph", "glyph" }` lets them run off into Terminations
    /// (open paths only).
    #[serde(default)]
    pub terminations: [Option<BorderEndDto>; 2],
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `border.path`: `{ "kind": "straight", "length" }`, `{ "kind": "rectangle", "w", "h" }`,
/// `{ "kind": "polyline", "points" }` or `{ "kind": "closed", "points" }` (cells, +y down).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "BorderPath"))]
pub struct BorderPathDto {
    /// `"straight"`, `"rectangle"`, `"polyline"` or `"closed"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["straight", "rectangle", "polyline", "closed"])))]
    pub kind: String,
    /// Straight: length in cells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<Num>,
    /// Rectangle: width of the centre line in cells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<Num>,
    /// Rectangle: height of the centre line in cells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<Num>,
    /// Polyline / closed: the vertices `[x, y]` in cells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<[Num; 2]>>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A Unit or Corner unit: `{ "inline": <grid source> }` or `{ "ref": "<capsule id>" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "UnitRef"))]
pub struct UnitRefDto {
    /// An inline Grid source (`{ "kind": "grid", … }`; its `border` is ignored).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline: Option<Box<SourceDto>>,
    /// A Capsule id of `design.capsule_library`.
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `border.corner`: a built-in strategy name or a Corner unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "BorderCorner"))]
#[serde(untagged)]
pub enum CornerDto {
    /// `"plait"`, `"mitre"` or `"bend"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["plait", "mitre", "bend"])))]
    Builtin(String),
    /// A dedicated Corner unit.
    Unit(UnitRefDto),
}

impl Default for CornerDto {
    fn default() -> Self {
        CornerDto::Builtin("plait".into())
    }
}

/// `border.fit`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FitPolicy"))]
pub struct FitDto {
    /// `"stretch"`, `"spacer"` or `"exact"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["stretch", "spacer", "exact"])))]
    pub kind: String,
    /// Stretch: the largest accepted |stretch| as a ratio (0.05 = ±5 %).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<Num>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Default for FitDto {
    fn default() -> Self {
        FitDto { kind: "stretch".into(), tolerance: Some(Num(0.05)), ext: Map::new() }
    }
}

/// One end of an open Border path: `"point"`, `"loop"` or `{ "kind": "zoomorph", "glyph" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "BorderEnd"))]
#[serde(untagged)]
pub enum BorderEndDto {
    /// `"point"` or `"loop"`.
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["point", "loop"])))]
    Name(String),
    /// `{ "kind": "zoomorph", "glyph": "<id>" }`.
    Zoomorph {
        /// `"zoomorph"`.
        kind: String,
        /// Glyph id.
        glyph: String,
    },
}

/// One entry of `design.capsule_library`: a Capsule defined inline (format 1.2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Capsule"))]
pub struct CapsuleDefDto {
    /// Id, unique in the library (placements and Border Units refer to it).
    pub id: String,
    /// The Capsule's Design (a `design` object; a Grid in this version).
    pub design: Box<DesignDto>,
    /// Its ports, sorted by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<PortDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A Capsule port: `{ "name", "at": DartRef }` (`at` names the stub edge).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Port"))]
pub struct PortDto {
    /// Port name.
    pub name: String,
    /// The port's stub (Capsule coordinates).
    pub at: DartRefDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// One entry of `design.capsules`: a placement
/// `{ "id", "ref", "place": { "at", "rotate", "mirror" }, "ports": [...] }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "CapsulePlacement"))]
pub struct PlacementDto {
    /// Document-local id (`c<n>` when written by this crate, in build order).
    pub id: String,
    /// The library Capsule's id.
    #[serde(rename = "ref")]
    pub capsule: String,
    /// Where and how.
    pub place: PlaceDto,
    /// Port links, sorted by port name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<PortLinkDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `placement.place`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Place"))]
pub struct PlaceDto {
    /// Host primary dot `[x, y]` (both even) where the placed bounding box's top-left lands.
    pub at: [i32; 2],
    /// Clockwise degrees: 0, 90, 180 or 270.
    #[serde(default)]
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = [0, 90, 180, 270])))]
    pub rotate: u16,
    /// Mirrored (turned over) before rotating.
    #[serde(default)]
    pub mirror: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A port link `{ "port", "to": DartRef, "join": "straight"|"sealed" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PortLink"))]
pub struct PortLinkDto {
    /// The Capsule's port name.
    pub port: String,
    /// The host stub it joins (host coordinates).
    pub to: DartRefDto,
    /// `"straight"` (Cross) or `"sealed"` (Wall-along).
    #[serde(default = "straight")]
    #[cfg_attr(feature = "schemars", schemars(extend("enum" = ["straight", "sealed"])))]
    pub join: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

fn straight() -> String {
    "straight".into()
}

/// A Free graph Source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FreeSource"))]
pub struct FreeSourceDto {
    /// Coordinate unit; `"mm"` in this version.
    #[serde(default = "default_units")]
    #[cfg_attr(feature = "schemars", schemars(extend("const" = "mm")))]
    pub units: String,
    /// Vertices `{ id: "v<n>", at: [x, y], pinned? }`, sorted by id.
    #[serde(default)]
    pub vertices: Vec<FreeVertexDto>,
    /// Edges `{ id: "e<n>", from, to, state, bend? }`, sorted by id.
    #[serde(default)]
    pub edges: Vec<FreeEdgeDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A Free-graph vertex.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FreeVertex"))]
pub struct FreeVertexDto {
    /// `v<n>`.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^v(0|[1-9][0-9]*)$")))]
    pub id: String,
    /// Position, +y down.
    pub at: [Num; 2],
    /// Pinned against relaxation (omitted when false).
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A Free-graph edge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FreeEdge"))]
pub struct FreeEdgeDto {
    /// `e<n>`.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^e(0|[1-9][0-9]*)$")))]
    pub id: String,
    /// Vertex id of one end.
    pub from: String,
    /// Vertex id of the other end.
    pub to: String,
    /// Edge state.
    pub state: EdgeStateDto,
    /// −1, 0 or +1 (omitted when 0).
    #[serde(default, skip_serializing_if = "is_zero_i8")]
    #[cfg_attr(feature = "schemars", schemars(range(min = -1, max = 1)))]
    pub bend: i8,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// An Edge state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "EdgeState"))]
#[serde(rename_all = "snake_case")]
pub enum EdgeStateDto {
    /// Normal crossing.
    Cross,
    /// Crossing with over/under inverted.
    Flip,
    /// Strands run along the edge.
    WallAlong,
    /// Strands turn back across the edge.
    WallAcross,
}

/// An edge address: a Grid Pivot `[x, y]` or a Free edge id `"e<n>"`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EdgeAddr {
    /// A Grid Pivot in doubled coordinates.
    Pivot([i32; 2]),
    /// A Free-graph edge id.
    Edge(String),
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for EdgeAddr {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "EdgeAddr".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "anyOf": [
                { "type": "array", "prefixItems": [{ "type": "integer" }, { "type": "integer" }],
                  "minItems": 2, "maxItems": 2 },
                { "type": "string", "pattern": "^e(0|[1-9][0-9]*)$" }
            ]
        })
    }
}

/// `design.overrides`.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Overrides"))]
pub struct OverridesDto {
    /// Per-crossing state overrides, sorted by address.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<EdgeOverrideDto>,
    /// Per-vertex Cusp overrides (kept verbatim in this version).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vertices: Vec<Value>,
    /// Per-strand overrides, sorted by fingerprint.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strands: Vec<StrandOverrideDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl OverridesDto {
    /// True when nothing would be written.
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.vertices.is_empty() && self.strands.is_empty() && self.ext.is_empty()
    }
}

/// One crossing override.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "EdgeOverride"))]
pub struct EdgeOverrideDto {
    /// The crossing's edge.
    pub at: EdgeAddr,
    /// `"flip"` (or `"cross"`, a no-op).
    pub state: EdgeStateDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// One per-strand override.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "StrandOverride"))]
pub struct StrandOverrideDto {
    /// `<crossing-count>:<16 hex>`.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = "^[0-9]+:[0-9a-f]{16}$")))]
    pub fingerprint: String,
    /// `#rrggbb` or `#rrggbbaa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = "^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$")))]
    pub colour: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `design.weave_mode`: `"plain"`, `"free"` or `{ "kind": "twill", "over", "under" }`.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum WeaveModeDto {
    /// Alternating.
    #[default]
    Plain,
    /// Plain plus explicit Flips.
    Free,
    /// Periodic twill.
    Twill {
        /// Passes over.
        over: u8,
        /// Passes under.
        under: u8,
    },
    /// Any other value, kept verbatim.
    Unknown(Value),
}

impl Serialize for WeaveModeDto {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            WeaveModeDto::Plain => s.serialize_str("plain"),
            WeaveModeDto::Free => s.serialize_str("free"),
            WeaveModeDto::Twill { over, under } => {
                let mut m = s.serialize_map(Some(3))?;
                m.serialize_entry("kind", "twill")?;
                m.serialize_entry("over", over)?;
                m.serialize_entry("under", under)?;
                m.end()
            }
            WeaveModeDto::Unknown(v) => v.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for WeaveModeDto {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Twill {
            over: u8,
            under: u8,
        }
        let v = Value::deserialize(d)?;
        match (&v, kind_of(&v)) {
            (Value::String(s), _) if s == "plain" => Ok(WeaveModeDto::Plain),
            (Value::String(s), _) if s == "free" => Ok(WeaveModeDto::Free),
            (Value::String(_), _) => Ok(WeaveModeDto::Unknown(v)),
            (_, Some("twill")) => {
                let t: Twill = from_val(without_kind(v))?;
                Ok(WeaveModeDto::Twill { over: t.over, under: t.under })
            }
            (_, Some(_)) => Ok(WeaveModeDto::Unknown(v)),
            _ => Err(de::Error::custom("expected \"plain\", \"free\" or an object with \"kind\"")),
        }
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for WeaveModeDto {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "WeaveMode".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "anyOf": [
                { "type": "string" },
                { "type": "object", "required": ["kind", "over", "under"],
                  "properties": { "kind": { "const": "twill" },
                                  "over": { "type": "integer", "minimum": 1, "maximum": 255 },
                                  "under": { "type": "integer", "minimum": 1, "maximum": 255 } } },
                { "type": "object", "required": ["kind"],
                  "properties": { "kind": { "type": "string", "not": { "const": "twill" } } } }
            ]
        })
    }
}

/// One entry of `design.terminations`: a known kind or a verbatim unknown one.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TerminationEntry {
    /// `point`, `loop`, `merge` or `zoomorph`.
    Known(Box<TerminationDto>),
    /// Any other kind, kept verbatim.
    Unknown(Value),
}

const TERMINATION_KINDS: [&str; 4] = ["point", "loop", "merge", "zoomorph"];

impl<'de> Deserialize<'de> for TerminationEntry {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        match kind_of(&v) {
            Some(k) if TERMINATION_KINDS.contains(&k) => from_val(v).map(TerminationEntry::Known),
            Some(_) if v.get("id").is_some_and(Value::is_string) => Ok(TerminationEntry::Unknown(v)),
            _ => Err(de::Error::custom("expected a termination object with string \"id\" and \"kind\"")),
        }
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for TerminationEntry {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "TerminationEntry".into()
    }
    fn json_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let known = g.subschema_for::<TerminationDto>();
        schemars::json_schema!({
            "type": "object",
            "required": ["id", "kind"],
            "properties": { "id": { "type": "string" }, "kind": { "type": "string" } },
            "if": { "properties": { "kind": { "enum": TERMINATION_KINDS } } },
            "then": known
        })
    }
}

/// A Termination: `{ "id", "at": { "edge", "end", "hand" }, "kind", "with"?, "glyph"? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Termination"))]
pub struct TerminationDto {
    /// Document-local id (`t<n>` when written by this crate).
    pub id: String,
    /// The strand piece that is cut.
    pub at: DartRefDto,
    /// The kind of end.
    pub kind: TerminationKindDto,
    /// For `merge`: the other end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<DartRefDto>,
    /// For `zoomorph`: the glyph id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Known Termination kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "TerminationKind"))]
#[serde(rename_all = "snake_case")]
pub enum TerminationKindDto {
    /// A clean pointed end.
    Point,
    /// A small closed loop.
    Loop,
    /// Flows into another end (`with`).
    Merge,
    /// A Zoomorph (`glyph`).
    Zoomorph,
}

/// A stable corner address: `{ "edge": [x, y] | "e<n>", "end": "a"|"b", "hand": "left"|"right" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "DartRef"))]
pub struct DartRefDto {
    /// The edge.
    pub edge: EdgeAddr,
    /// Which end the dart leaves from.
    pub end: EdgeEndDto,
    /// Which side of the dart.
    pub hand: HandDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `"a"` or `"b"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "EdgeEnd"))]
#[serde(rename_all = "snake_case")]
pub enum EdgeEndDto {
    /// West/north cell (Grid) or `from` (Free).
    A,
    /// The other end.
    B,
}

/// `"left"` or `"right"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Hand"))]
#[serde(rename_all = "snake_case")]
pub enum HandDto {
    /// Counter-clockwise side.
    Left,
    /// Clockwise side.
    Right,
}

// ───────────────────────────── style ─────────────────────────────

/// A unit name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Unit"))]
#[serde(rename_all = "snake_case")]
pub enum UnitDto {
    /// Millimetres.
    Mm,
    /// Inches.
    In,
    /// Points.
    Pt,
    /// Pixels (needs a sibling `dpi`).
    Px,
    /// Ratio of the cell pitch.
    Cell,
    /// Ratio of the ribbon Width.
    Width,
    /// Stitches.
    Stitch,
}

/// A physical quantity `{ "value", "unit", "dpi"? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Quantity"))]
pub struct QuantityDto {
    /// The number.
    pub value: Num,
    /// Its unit.
    pub unit: UnitDto,
    /// Dots per inch; required with `"px"`, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpi: Option<Num>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// The `style` object (`Style`, field for field).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Style"))]
#[serde(default)]
pub struct StyleDto {
    /// Id of the Style preset the values were taken from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// Cell pitch.
    pub cell_size: QuantityDto,
    /// Curve family; absent = the Purpose's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve_family: Option<CurveFamilyDto>,
    /// Ribbon Width.
    pub width: QuantityDto,
    /// Gap per side at under-crossings.
    pub gap: QuantityDto,
    /// Turn-back shape.
    pub cusp: CuspDto,
    /// Port angle to the edge in degrees (30..=60).
    pub crossing_angle_deg: Num,
    /// Where a crossing sits along its edge (0..1): on a Free graph from the
    /// edge's first vertex; on a Grid (format 1.5) along the cell edge from
    /// its even-parity corner Dot, clamped to 0.2..0.8 (½ is the Pivot).
    pub crossing_slide: Num,
    /// K&C corner sharpening near Walls.
    pub sharpen_corners: bool,
    /// Stroke style.
    pub stroke: StrokeDto,
    /// Strand colouring.
    pub colouring: ColouringDto,
    /// Palette.
    pub palette: PaletteDto,
    /// Background colour, `null` = transparent (absent = white).
    pub background: Option<String>,
    /// Construction sheet appearance.
    pub construction: ConstructionDto,
    /// Variable width (format 1.3); absent = constant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_width: Option<VariableWidthDto>,
    /// Deformation (format 1.3); absent = none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deformation: Option<DeformationDto>,
    /// Surface effects (format 1.4); absent = none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effects: Option<EffectsDto>,
    /// An ornament around the drawing (format 1.6); absent = none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ornament: Option<OrnamentDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Default for StyleDto {
    fn default() -> StyleDto {
        crate::convert::style_to_dto(&knotwork_geom::Style::default(), &crate::document::Ext::default(), "/style")
    }
}

/// `style.variable_width` (format 1.3): a global taper and swell and
/// per-Strand width profiles keyed by fingerprint. Absent = constant Width.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "VariableWidth"))]
#[serde(default)]
pub struct VariableWidthDto {
    /// Narrowing towards open ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taper: Option<TaperDto>,
    /// Swell (or pinch, negative) at Crossings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swell: Option<SwellDto>,
    /// Width profiles by Strand fingerprint (`"{crossings}:{hash}"`).
    #[serde(skip_serializing_if = "StrMap::is_empty")]
    pub strands: StrMap<WidthProfileDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `"linear"` or `"smooth"` (smoothstep).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Ease"))]
#[serde(rename_all = "snake_case")]
pub enum EaseDto {
    /// Straight interpolation.
    Linear,
    /// Smoothstep.
    #[default]
    Smooth,
}

/// `style.variable_width.taper`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Taper"))]
pub struct TaperDto {
    /// Distance from the end over which the Width narrows.
    pub length: QuantityDto,
    /// Width factor at the end (0.05..=1).
    pub tip: Num,
    /// Ease of the narrowing.
    #[serde(default)]
    pub ease: EaseDto,
    /// Also taper open-border run-offs.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub run_offs: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.variable_width.swell`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Swell"))]
pub struct SwellDto {
    /// Relative change of the Width at Crossings (−0.6..=0.6).
    pub amount: Num,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A per-Strand width profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "WidthProfile"))]
pub struct WidthProfileDto {
    /// `[t, factor]` pairs: normalised arc length (0..=1, increasing) and
    /// Width factor (0.05..=3).
    pub stops: Vec<[Num; 2]>,
    /// Ease between stops.
    #[serde(default)]
    pub ease: EaseDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.deformation` (format 1.3): `{ "kind": "envelope" | "arc" |
/// "flow", … }`; unknown kinds are kept verbatim.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum DeformationDto {
    /// Coons-patch envelope.
    #[serde(rename = "envelope")]
    Envelope(EnvelopeDto),
    /// Arc (cone) warp.
    #[serde(rename = "arc")]
    Arc(ArcWarpDto),
    /// Displacement field.
    #[serde(rename = "flow")]
    Flow(FlowFieldDto),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(DeformationDto, "Deformation", {
    "envelope" => Envelope(EnvelopeDto),
    "arc" => Arc(ArcWarpDto),
    "flow" => Flow(FlowFieldDto),
});

/// An envelope in normalised frame coordinates (`[u, v]`, 0..1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Envelope"))]
pub struct EnvelopeDto {
    /// Top-left, top-right, bottom-right, bottom-left.
    pub corners: [[Num; 2]; 4],
    /// Inner control points of the top edge, left to right.
    pub top: [[Num; 2]; 2],
    /// Inner control points of the right edge, top to bottom.
    pub right: [[Num; 2]; 2],
    /// Inner control points of the bottom edge, left to right.
    pub bottom: [[Num; 2]; 2],
    /// Inner control points of the left edge, top to bottom.
    pub left: [[Num; 2]; 2],
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// The arc warp.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "ArcWarp"))]
pub struct ArcWarpDto {
    /// Turn of the centre line in degrees (−300..=300; positive arches up).
    pub bend_deg: Num,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A displacement field: `cols × rows` nodes over the frame, row-major, in mm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FlowField"))]
pub struct FlowFieldDto {
    /// Nodes across (2..=64).
    pub cols: u32,
    /// Nodes down (2..=64).
    pub rows: u32,
    /// `[dx, dy]` per node in mm.
    pub displacement: Vec<[Num; 2]>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.curve_family`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum CurveFamilyDto {
    /// Kaplan & Cohen.
    #[serde(rename = "tangent_bezier")]
    TangentBezier(TangentBezierDto),
    /// Bain.
    #[serde(rename = "arc_line")]
    ArcLine(ArcLineDto),
    /// Circular arcs through the Tangent Bézier anchors.
    #[serde(rename = "biarc")]
    Biarc(BiarcDto),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(CurveFamilyDto, "CurveFamily", {
    "tangent_bezier" => TangentBezier(TangentBezierDto),
    "arc_line" => ArcLine(ArcLineDto),
    "biarc" => Biarc(BiarcDto),
});

/// Tangent Bézier parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "TangentBezier"))]
pub struct TangentBezierDto {
    /// K&C UserScale (5..=15).
    pub user_scale: Num,
    /// Blend directions toward the chord.
    pub blend: bool,
    /// Blend weight.
    pub blend_weight: Num,
    /// `"auto"` or a length.
    pub meta_offset: MetaOffsetDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `"auto"`, a Quantity in mm/in/pt, or (format 1.5) a bare number: the
/// fraction of the edge length.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "MetaOffset"))]
#[serde(untagged)]
pub enum MetaOffsetDto {
    /// `"auto"`: the family's own offset.
    Auto(AutoTag),
    /// A fixed length.
    Fixed(QuantityDto),
    /// A fraction of the edge length (`0..=0.45`).
    Ratio(Num),
}

/// The literal `"auto"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum AutoTag {
    /// `"auto"`.
    #[serde(rename = "auto")]
    Auto,
}

/// Arc-line parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "ArcLine"))]
pub struct ArcLineDto {
    /// Turn-back radius.
    pub turn_radius: QuantityDto,
    /// Pointed Cusps where a Strand turns at a Grid corner.
    pub pointed_corners: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Biarc parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Biarc"))]
pub struct BiarcDto {
    /// `"auto"` or a length.
    pub meta_offset: MetaOffsetDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.cusp`: `"pointed"`, `"ogee"`, `{ "kind": "round", "r" }`,
/// `{ "kind": "polygonal", "n" }` (the bare strings `"round"`/`"polygonal"` are
/// accepted on read with default parameters).
#[derive(Clone, Debug, PartialEq)]
pub enum CuspDto {
    /// Pointed.
    Pointed,
    /// Round with radius.
    Round(RoundCuspDto),
    /// Ogee.
    Ogee,
    /// Polygonal with `n` segments.
    Polygonal(PolygonalCuspDto),
    /// Any other kind, kept verbatim.
    Unknown(Value),
}

/// Round cusp parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "RoundCusp"))]
pub struct RoundCuspDto {
    /// Fillet radius (default 0.34 cell).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<QuantityDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Polygonal cusp parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PolygonalCusp"))]
pub struct PolygonalCuspDto {
    /// Segment count (default 4).
    #[serde(default = "default_polygonal_n")]
    #[cfg_attr(feature = "schemars", schemars(range(min = 1)))]
    pub n: u8,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

fn default_polygonal_n() -> u8 {
    4
}

impl Serialize for CuspDto {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Tagged<'a, T> {
            kind: &'a str,
            #[serde(flatten)]
            inner: &'a T,
        }
        match self {
            CuspDto::Pointed => s.serialize_str("pointed"),
            CuspDto::Ogee => s.serialize_str("ogee"),
            CuspDto::Round(r) => Tagged { kind: "round", inner: r }.serialize(s),
            CuspDto::Polygonal(p) => Tagged { kind: "polygonal", inner: p }.serialize(s),
            CuspDto::Unknown(v) => v.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for CuspDto {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        let (kind, body) = match &v {
            Value::String(s) => (s.clone(), Value::Object(Map::new())),
            Value::Object(_) => match kind_of(&v) {
                Some(k) => (k.to_owned(), without_kind(v.clone())),
                None => return Err(de::Error::custom("expected a cusp name or an object with \"kind\"")),
            },
            _ => return Err(de::Error::custom("expected a cusp name or an object with \"kind\"")),
        };
        match kind.as_str() {
            "pointed" => Ok(CuspDto::Pointed),
            "ogee" => Ok(CuspDto::Ogee),
            "round" => from_val(body).map(CuspDto::Round),
            "polygonal" => from_val(body).map(CuspDto::Polygonal),
            _ => Ok(CuspDto::Unknown(v)),
        }
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for CuspDto {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "Cusp".into()
    }
    fn json_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let round = crate::schema::tagged("round", g.subschema_for::<RoundCuspDto>());
        let poly = crate::schema::tagged("polygonal", g.subschema_for::<PolygonalCuspDto>());
        let object = crate::schema::kind_union(alloc::vec![round, poly], &["pointed", "ogee", "round", "polygonal"]);
        schemars::json_schema!({ "anyOf": [{ "type": "string" }, object] })
    }
}

/// `style.stroke`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum StrokeDto {
    /// Body plus an optional single outline.
    #[serde(rename = "ribbon")]
    Ribbon(RibbonStrokeDto),
    /// Coloured edge with an optional separator.
    #[serde(rename = "double_line")]
    DoubleLine(DoubleLineStrokeDto),
    /// Up to four stacked outlines.
    #[serde(rename = "stacked")]
    Stacked(StackedStrokeDto),
    /// Line art.
    #[serde(rename = "centreline")]
    Centreline(CentrelineStrokeDto),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(StrokeDto, "Stroke", {
    "ribbon" => Ribbon(RibbonStrokeDto),
    "double_line" => DoubleLine(DoubleLineStrokeDto),
    "stacked" => Stacked(StackedStrokeDto),
    "centreline" => Centreline(CentrelineStrokeDto),
});

/// One outline band `{ "width", "colour" }`; colour is `#hex`, `"background"` or `"strand"`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Kerb"))]
pub struct KerbDto {
    /// Band width per side.
    pub width: QuantityDto,
    /// Paint.
    #[cfg_attr(
        feature = "schemars",
        schemars(regex(pattern = "^(#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})|background|strand)$"))
    )]
    pub colour: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "ribbon", "outline"? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "RibbonStroke"))]
pub struct RibbonStrokeDto {
    /// The outline (absent = none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<KerbDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "double_line", "kerb", "separator"? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "DoubleLineStroke"))]
pub struct DoubleLineStrokeDto {
    /// The edge band.
    pub kerb: KerbDto,
    /// The separator line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separator: Option<KerbDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "stacked", "outlines": [...] }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "StackedStroke"))]
pub struct StackedStrokeDto {
    /// Innermost first, at most four.
    #[cfg_attr(feature = "schemars", schemars(length(max = 4)))]
    pub outlines: Vec<KerbDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "centreline", "width" }` (width in mm, in or pt).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "CentrelineStroke"))]
pub struct CentrelineStrokeDto {
    /// Line width.
    pub width: QuantityDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.colouring`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum ColouringDto {
    /// One colour.
    #[serde(rename = "single")]
    Single(SingleColouringDto),
    /// Palette by strand index with overrides.
    #[serde(rename = "per_strand")]
    PerStrand(PerStrandColouringDto),
    /// Greedy braid colouring.
    #[serde(rename = "per_braid")]
    PerBraid(PerBraidColouringDto),
    /// Region chequerboard.
    #[serde(rename = "region")]
    Region(RegionColouringDto),
    /// Explicit map.
    #[serde(rename = "custom")]
    Custom(CustomColouringDto),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(ColouringDto, "Colouring", {
    "single" => Single(SingleColouringDto),
    "per_strand" => PerStrand(PerStrandColouringDto),
    "per_braid" => PerBraid(PerBraidColouringDto),
    "region" => Region(RegionColouringDto),
    "custom" => Custom(CustomColouringDto),
});

/// `{ "kind": "single", "colour" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "SingleColouring"))]
pub struct SingleColouringDto {
    /// `#hex`.
    pub colour: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "per_strand", "overrides": { fingerprint: "#hex" } }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PerStrandColouring"))]
pub struct PerStrandColouringDto {
    /// Colours by fingerprint, sorted.
    #[serde(default)]
    pub overrides: StrMap<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "per_braid" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "PerBraidColouring"))]
pub struct PerBraidColouringDto {
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "region", "a", "b", "strands" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "RegionColouring"))]
pub struct RegionColouringDto {
    /// One Region class.
    pub a: String,
    /// The other class.
    pub b: String,
    /// Strand colour.
    pub strands: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `{ "kind": "custom", "map", "fallback" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "CustomColouring"))]
pub struct CustomColouringDto {
    /// Colours by fingerprint, sorted.
    #[serde(default)]
    pub map: StrMap<String>,
    /// Unmatched strands.
    pub fallback: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.palette`: `{ "ref": "knot.okabe_ito" }` or `{ "colours": ["#rrggbb", …] }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Palette"))]
pub struct PaletteDto {
    /// A named palette: `knot.okabe_ito`, `knot.tol_bright`, `knot.high_contrast`, `knot.greys`.
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// A custom list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colours: Option<Vec<String>>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.construction`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Construction"))]
#[serde(default)]
pub struct ConstructionDto {
    /// Grey level of the bands in %K.
    #[cfg_attr(feature = "schemars", schemars(range(max = 100)))]
    pub grey_k: u8,
    /// Draw dots.
    pub dots: bool,
    /// Draw Break marks.
    pub breaks: bool,
    /// Draw faint bands.
    pub bands: bool,
    /// Draw cell lines.
    pub cell_lines: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl Default for ConstructionDto {
    fn default() -> ConstructionDto {
        let c = knotwork_geom::ConstructionStyle::default();
        ConstructionDto {
            grey_k: c.grey_k,
            dots: c.dots,
            breaks: c.breaks,
            bands: c.bands,
            cell_lines: c.cell_lines,
            ext: Map::new(),
        }
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for BorderDto {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "Border".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "anyOf": [
                { "const": "closed" },
                { "type": "object", "required": ["open"], "additionalProperties": false,
                  "properties": { "open": { "type": "array", "items": { "enum": ["n", "e", "s", "w"] },
                                            "uniqueItems": true } } }
            ]
        })
    }
}

// ───────────────────────────── effects (format 1.4) ─────────────────────────────

/// `style.effects` (format 1.4): pattern fills, bevel and the 3D
/// look of the Finished drawing. Absent = none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Effects"))]
#[serde(default)]
pub struct EffectsDto {
    /// Pattern over every Ribbon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ribbon_pattern: Option<FillPatternDto>,
    /// Pattern over every Region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_pattern: Option<FillPatternDto>,
    /// Bevel shading across the Ribbon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bevel: Option<BevelDto>,
    /// The 3D look.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<DepthDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A fill pattern: `{ "kind": "hatch" | "cross_hatch" | "dots" | "checker", … }`;
/// unknown kinds are kept verbatim.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum FillPatternDto {
    /// Parallel lines.
    #[serde(rename = "hatch")]
    Hatch(PatternDto),
    /// Two sets of lines.
    #[serde(rename = "cross_hatch")]
    CrossHatch(PatternDto),
    /// Staggered dots.
    #[serde(rename = "dots")]
    Dots(PatternDto),
    /// Chequerboard.
    #[serde(rename = "checker")]
    Checker(PatternDto),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(FillPatternDto, "FillPattern", {
    "hatch" => Hatch(PatternDto),
    "cross_hatch" => CrossHatch(PatternDto),
    "dots" => Dots(PatternDto),
    "checker" => Checker(PatternDto),
});

/// The parameters every pattern kind shares.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Pattern"))]
pub struct PatternDto {
    /// Line direction in degrees (0, 45, 90 or 135).
    pub angle_deg: Num,
    /// Repeat distance.
    pub spacing: QuantityDto,
    /// Line width or dot radius.
    pub weight: QuantityDto,
    /// Ink colour, `#rrggbb` or `#rrggbbaa`.
    pub ink: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.effects.bevel`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Bevel"))]
pub struct BevelDto {
    /// Strength (0..=1).
    pub depth: Num,
    /// Concentric bands (1..=8).
    pub steps: u8,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.effects.depth` (the 3D look).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Depth"))]
pub struct DepthDto {
    /// Darkening at the lowest point (0..=1).
    pub shadow: Num,
    /// Lightening at the highest point (0..=1).
    pub highlight: Num,
    /// Tone steps per side (1..=8).
    pub levels: u8,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// `style.ornament` (format 1.6): `{ "kind": "ring", … }`; unknown
/// kinds are kept verbatim.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum OrnamentDto {
    /// A circular band around the drawing.
    #[serde(rename = "ring")]
    Ring(Box<RingDto>),
    /// Any other kind, kept verbatim.
    #[serde(untagged)]
    Unknown(Value),
}

kind_union!(OrnamentDto, "Ornament", {
    "ring" => Ring(Box<RingDto>),
});

/// `style.ornament` of kind `ring`: a plain circular band around the drawing,
/// centred on its bounds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Ring"))]
pub struct RingDto {
    /// Radius of the band's inner edge; absent = fitted to the drawing (its
    /// circumradius plus half the band's width). Never less than the
    /// circumradius.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<QuantityDto>,
    /// The band's width; absent = 1 Width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<QuantityDto>,
    /// Fill colour `#rrggbb[aa]`; absent = the outermost kerb's colour, else black.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}
