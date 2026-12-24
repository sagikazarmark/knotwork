//! JSON Schema generation and validation (feature `schemars`).
//!
//! The schemas are generated with `schemars` 1.x from the DTOs in [`crate::dto`]
//! (draft 2020-12). Every object allows additional properties (unknown keys are
//! preserved, `x_*` is reserved for third parties), and every tagged union accepts
//! an object of an unknown `kind` so that newer minor versions validate.

use std::sync::OnceLock;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema, json_schema};
use serde_json::{Value, json};

use crate::SchemaIssue;
use crate::dto::DocumentDto;
use crate::fab::{MaterialDto, ProfileDto, ReportDto, ToolDto};
use crate::presets::{PresetFileDto, PresetKind};

/// `$id` of the Document schema.
pub const DOCUMENT_SCHEMA_ID: &str = "https://knotwork.cc/schema/knot-1.json";
/// `$id` of the Validation-report schema.
pub const REPORT_SCHEMA_ID: &str = "https://knotwork.cc/schema/knot-report-1.json";

/// `$id` of a preset schema.
pub fn preset_schema_id(kind: PresetKind) -> String {
    format!("https://knotwork.cc/schema/knot-preset-{}-1.json", kind.as_str())
}

fn root<T: JsonSchema>(id: &str, title: &str) -> Schema {
    let mut s = SchemaSettings::draft2020_12().into_generator().into_root_schema_for::<T>();
    s.insert("$id".into(), json!(id));
    s.insert("title".into(), json!(title));
    s
}

/// The Document schema, `$id` [`DOCUMENT_SCHEMA_ID`].
pub fn schema() -> Schema {
    root::<DocumentDto>(DOCUMENT_SCHEMA_ID, "Knotwork Document v1")
}

/// The schema of a preset file of `kind`.
pub fn preset_schema(kind: PresetKind) -> Schema {
    let id = preset_schema_id(kind);
    match kind {
        PresetKind::Style => root::<PresetFileDto<crate::dto::StyleDto>>(&id, "Knotwork Style preset v1"),
        PresetKind::Material => bare_ids(root::<PresetFileDto<MaterialDto>>(&id, "Knotwork Material preset v1")),
        PresetKind::Profile => bare_ids(root::<PresetFileDto<ProfileDto>>(&id, "Knotwork Profile preset v1")),
        PresetKind::Tool => bare_ids(root::<PresetFileDto<ToolDto>>(&id, "Knotwork Tool preset v1")),
    }
}

/// Material, Profile and Tool ids may be bare (`pet_190`, the bundled spelling).
fn bare_ids(mut s: Schema) -> Schema {
    if let Some(id) = s.get_mut("properties").and_then(|p| p.get_mut("id")).and_then(Value::as_object_mut) {
        id.insert("pattern".into(), json!(r"^[a-z0-9_-]+(\.[a-z0-9_-]+)*$"));
        id.insert(
            "description".into(),
            json!(
                "Bare id (`pet_190`) for bundled presets, `vendor.name` for user ones; lowercase `[a-z0-9_-]` segments."
            ),
        );
    }
    s
}

/// The Validation-report schema, generated
/// from [`ReportDto`]. Codes, message ids, location kinds and fix actions are
/// open vocabularies (`knotwork-fab` may add members in a minor release).
pub fn report_schema() -> Schema {
    root::<ReportDto>(REPORT_SCHEMA_ID, "Knotwork Validation report v1")
}

fn document_schema_value() -> &'static Value {
    static S: OnceLock<Value> = OnceLock::new();
    S.get_or_init(|| serde_json::to_value(schema()).expect("schema serialises"))
}

/// Validates a JSON value against [`schema`]. Empty means valid.
///
/// The schema checks shape (keys, types, units, ranges); semantic rules such as
/// Break parity and id references are checked by [`crate::parse`].
pub fn validate_against_schema(json: &Value) -> Vec<SchemaIssue> {
    Validator::new(document_schema_value()).run(json)
}

/// Validates a JSON value against any schema (e.g. [`preset_schema`], [`report_schema`]).
pub fn validate_against(schema: &Schema, json: &Value) -> Vec<SchemaIssue> {
    let s = serde_json::to_value(schema).expect("schema serialises");
    Validator::new(&s).run(json)
}

/// A JSON Schema (draft 2020-12) validator for the keyword subset the generated
/// schemas use: `$ref` (local `#/…` pointers), `type`, `enum`, `const`,
/// `properties`, `required`, `additionalProperties`, `items`, `prefixItems`,
/// `minItems`, `maxItems`, `uniqueItems`, `minimum`, `maximum`, `multipleOf`,
/// `pattern`, `allOf`, `anyOf`, `oneOf`, `not`, `if`/`then`/`else`; annotations are
/// ignored. Any other keyword is reported as an issue rather than silently passing,
/// so a schema change that needs more is noticed. (A full validator — `jsonschema`,
/// MIT, or `boon`, MIT/Apache; both permissively licensed — would cover the whole
/// draft, `format` assertions and remote references, none of which these schemas
/// use, for a much larger dependency tree; this one is kept for its fail-loud
/// coverage of exactly what `schemars` emits. Revisit if the schemas outgrow it.)
struct Validator<'a> {
    root: &'a Value,
    regexes: std::cell::RefCell<Vec<(String, Option<regex_lite::Regex>)>>,
}

const ANNOTATIONS: [&str; 12] = [
    "$schema",
    "$id",
    "$defs",
    "$comment",
    "title",
    "description",
    "default",
    "format",
    "examples",
    "deprecated",
    "readOnly",
    "writeOnly",
];

fn num_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| num_eq(a, b)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| num_eq(v, w)))
        }
        _ => a == b,
    }
}

fn is_type(v: &Value, t: &str) -> bool {
    match t {
        "null" => v.is_null(),
        "boolean" => v.is_boolean(),
        "object" => v.is_object(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "number" => v.is_number(),
        "integer" => v.as_i64().is_some() || v.as_u64().is_some() || v.as_f64().is_some_and(|f| f.fract() == 0.0),
        _ => false,
    }
}

fn escape(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

impl<'a> Validator<'a> {
    fn new(root: &'a Value) -> Self {
        Validator { root, regexes: std::cell::RefCell::new(Vec::new()) }
    }

    fn run(&self, inst: &Value) -> Vec<SchemaIssue> {
        let mut out = Vec::new();
        self.check(self.root, inst, "", "", &mut out);
        out
    }

    fn valid(&self, schema: &Value, inst: &Value) -> bool {
        let mut out = Vec::new();
        self.check(schema, inst, "", "", &mut out);
        out.is_empty()
    }

    fn resolve(&self, r: &str) -> Option<&'a Value> {
        let ptr = r.strip_prefix('#')?;
        self.root.pointer(ptr)
    }

    fn matches(&self, pattern: &str, s: &str) -> Option<bool> {
        let mut cache = self.regexes.borrow_mut();
        let i = match cache.iter().position(|(p, _)| p == pattern) {
            Some(i) => i,
            None => {
                cache.push((pattern.to_owned(), regex_lite::Regex::new(pattern).ok()));
                cache.len() - 1
            }
        };
        cache[i].1.as_ref().map(|re| re.is_match(s))
    }

    fn check(&self, schema: &Value, inst: &Value, path: &str, spath: &str, out: &mut Vec<SchemaIssue>) {
        let issue = |out: &mut Vec<SchemaIssue>, kw: &str, message: String| {
            out.push(SchemaIssue { path: path.to_owned(), message, expected: format!("{spath}/{kw}") });
        };
        let obj = match schema {
            Value::Bool(true) => return,
            Value::Bool(false) => return issue(out, "false", "no value is allowed here".into()),
            Value::Object(o) => o,
            _ => return issue(out, "", "schema is not an object".into()),
        };
        for (kw, arg) in obj {
            let sp = format!("{spath}/{kw}");
            match kw.as_str() {
                k if ANNOTATIONS.contains(&k) => {}
                "then" | "else" => {} // handled with "if"
                "$ref" => match arg.as_str().and_then(|r| self.resolve(r)) {
                    Some(target) => self.check(target, inst, path, &sp, out),
                    None => issue(out, kw, format!("unresolvable $ref {arg}")),
                },
                "type" => {
                    let ok = match arg {
                        Value::String(t) => is_type(inst, t),
                        Value::Array(ts) => ts.iter().filter_map(Value::as_str).any(|t| is_type(inst, t)),
                        _ => false,
                    };
                    if !ok {
                        issue(out, kw, format!("{inst} is not of type {arg}"));
                    }
                }
                "enum" => {
                    if !arg.as_array().is_some_and(|a| a.iter().any(|v| num_eq(v, inst))) {
                        issue(out, kw, format!("{inst} is not one of {arg}"));
                    }
                }
                "const" => {
                    if !num_eq(arg, inst) {
                        issue(out, kw, format!("{inst} is not {arg}"));
                    }
                }
                "properties" => {
                    if let (Some(props), Some(o)) = (arg.as_object(), inst.as_object()) {
                        for (k, s) in props {
                            if let Some(v) = o.get(k) {
                                self.check(s, v, &format!("{path}/{}", escape(k)), &format!("{sp}/{k}"), out);
                            }
                        }
                    }
                }
                "required" => {
                    if let (Some(req), Some(o)) = (arg.as_array(), inst.as_object()) {
                        for k in req.iter().filter_map(Value::as_str) {
                            if !o.contains_key(k) {
                                issue(out, kw, format!("missing required property {k:?}"));
                            }
                        }
                    }
                }
                "additionalProperties" => {
                    if let Some(o) = inst.as_object() {
                        let known = obj.get("properties").and_then(Value::as_object);
                        for (k, v) in o {
                            if known.is_some_and(|p| p.contains_key(k)) {
                                continue;
                            }
                            self.check(arg, v, &format!("{path}/{}", escape(k)), &sp, out);
                        }
                    }
                }
                "prefixItems" => {
                    if let (Some(ps), Some(a)) = (arg.as_array(), inst.as_array()) {
                        for (i, (s, v)) in ps.iter().zip(a).enumerate() {
                            self.check(s, v, &format!("{path}/{i}"), &format!("{sp}/{i}"), out);
                        }
                    }
                }
                "items" => {
                    if let Some(a) = inst.as_array() {
                        let skip = obj.get("prefixItems").and_then(Value::as_array).map_or(0, Vec::len);
                        for (i, v) in a.iter().enumerate().skip(skip) {
                            self.check(arg, v, &format!("{path}/{i}"), &sp, out);
                        }
                    }
                }
                "minItems" | "maxItems" => {
                    if let (Some(n), Some(a)) = (arg.as_u64(), inst.as_array()) {
                        let len = a.len() as u64;
                        if (kw == "minItems" && len < n) || (kw == "maxItems" && len > n) {
                            issue(out, kw, format!("array of {len} items violates {kw} {n}"));
                        }
                    }
                }
                "uniqueItems" => {
                    if let (Some(true), Some(a)) = (arg.as_bool(), inst.as_array()) {
                        let dup = a.iter().enumerate().any(|(i, x)| a[..i].iter().any(|y| num_eq(x, y)));
                        if dup {
                            issue(out, kw, "items are not unique".into());
                        }
                    }
                }
                "minimum" | "maximum" | "multipleOf" => {
                    if let (Some(n), Some(v)) = (arg.as_f64(), inst.as_f64()) {
                        let ok = match kw.as_str() {
                            "minimum" => v >= n,
                            "maximum" => v <= n,
                            _ => n > 0.0 && ((v / n) - (v / n).round()).abs() < 1e-9,
                        };
                        if !ok {
                            issue(out, kw, format!("{v} violates {kw} {n}"));
                        }
                    }
                }
                "pattern" => {
                    if let (Some(p), Some(s)) = (arg.as_str(), inst.as_str()) {
                        match self.matches(p, s) {
                            Some(true) => {}
                            Some(false) => issue(out, kw, format!("{s:?} does not match {p:?}")),
                            None => issue(out, kw, format!("unsupported pattern {p:?}")),
                        }
                    }
                }
                "allOf" => {
                    for (i, s) in arg.as_array().into_iter().flatten().enumerate() {
                        self.check(s, inst, path, &format!("{sp}/{i}"), out);
                    }
                }
                "anyOf" => {
                    if !arg.as_array().into_iter().flatten().any(|s| self.valid(s, inst)) {
                        issue(out, kw, format!("{inst} is not valid under any of the given schemas"));
                    }
                }
                "oneOf" => {
                    let n = arg.as_array().into_iter().flatten().filter(|s| self.valid(s, inst)).count();
                    if n != 1 {
                        issue(out, kw, format!("{inst} is valid under {n} of the given schemas (want exactly 1)"));
                    }
                }
                "not" => {
                    if self.valid(arg, inst) {
                        issue(out, kw, format!("{inst} must not match {arg}"));
                    }
                }
                "if" => {
                    let branch = if self.valid(arg, inst) { "then" } else { "else" };
                    if let Some(s) = obj.get(branch) {
                        self.check(s, inst, path, &format!("{spath}/{branch}"), out);
                    }
                }
                other => issue(out, other, format!("unsupported schema keyword {other:?}")),
            }
        }
    }
}

// ───────────── helpers used by the hand-written union schemas in `dto` ─────────────

/// A union member as an `if`/`then` discriminator: when `kind` equals `kind`, the
/// object must match `inner` (so validation errors point inside the member).
pub(crate) fn tagged(kind: &str, inner: Schema) -> Value {
    json!({
        "if": { "properties": { "kind": { "const": kind } }, "required": ["kind"] },
        "then": inner
    })
}

/// An object with a string `kind`; known kinds must match their member (unknown
/// kinds are accepted for forward compatibility).
pub(crate) fn kind_union(members: Vec<Value>, known: &[&str]) -> Schema {
    json_schema!({
        "type": "object",
        "required": ["kind"],
        "properties": { "kind": { "type": "string", "description": format!("known kinds: {}", known.join(", ")) } },
        "allOf": members
    })
}

/// The Pattern-pack file shapes with a schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PackSchemaKind {
    /// `pack.json`.
    Manifest,
    /// `lessons/*.lesson.json`.
    Lesson,
    /// `exercises/*.exercise.json`.
    Exercise,
    /// `corpus/*.corpus.json`.
    Corpus,
    /// `heads/*.json` (Zoomorph glyphs).
    Glyph,
}

impl PackSchemaKind {
    /// The schema's short name (`pack`, `lesson`, `exercise`, `corpus`, `glyph`).
    pub const fn as_str(self) -> &'static str {
        match self {
            PackSchemaKind::Manifest => "pack",
            PackSchemaKind::Lesson => "lesson",
            PackSchemaKind::Exercise => "exercise",
            PackSchemaKind::Corpus => "corpus",
            PackSchemaKind::Glyph => "glyph",
        }
    }
}

/// `$id` of a Pattern-pack schema.
pub fn pack_schema_id(kind: PackSchemaKind) -> String {
    format!("https://knotwork.cc/schema/knot-{}-1.json", kind.as_str())
}

/// The schema of a Pattern-pack file of `kind`.
pub fn pack_schema(kind: PackSchemaKind) -> Schema {
    use crate::pack::{CorpusEntry, ExerciseDto, LessonFlow, PackManifestDto};
    let id = pack_schema_id(kind);
    match kind {
        PackSchemaKind::Manifest => root::<PackManifestDto>(&id, "Knotwork Pattern-pack manifest v1"),
        PackSchemaKind::Lesson => root::<LessonFlow>(&id, "Knotwork lesson flow v1"),
        PackSchemaKind::Exercise => root::<ExerciseDto>(&id, "Knotwork exercise v1"),
        PackSchemaKind::Corpus => root::<CorpusEntry>(&id, "Knotwork corpus entry v1"),
        PackSchemaKind::Glyph => root::<crate::glyph::GlyphDto>(&id, "Knotwork Zoomorph glyph v1"),
    }
}
