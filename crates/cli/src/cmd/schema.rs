//! `knotwork schema`: JSON Schemas generated from the format DTOs.

use knotwork_format::presets::PresetKind;
use knotwork_format::schema::{
    DOCUMENT_SCHEMA_ID, PackSchemaKind, REPORT_SCHEMA_ID, pack_schema, pack_schema_id, preset_schema, preset_schema_id,
    report_schema, schema,
};
use serde_json::{Value, json};

use crate::cli::{PresetSchemaKind, SchemaArgs, SchemaName};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::io::Output;

/// Runs `knotwork schema`.
pub fn run(ctx: &Ctx, a: &SchemaArgs) -> CliResult<Outcome> {
    if a.list {
        let list = json!([
            { "name": "document", "id": DOCUMENT_SCHEMA_ID },
            { "name": "report", "id": REPORT_SCHEMA_ID },
            { "name": "preset --kind style", "id": preset_schema_id(PresetKind::Style) },
            { "name": "preset --kind material", "id": preset_schema_id(PresetKind::Material) },
            { "name": "preset --kind profile", "id": preset_schema_id(PresetKind::Profile) },
            { "name": "preset --kind tool", "id": preset_schema_id(PresetKind::Tool) },
            { "name": "pack", "id": pack_schema_id(PackSchemaKind::Manifest) },
            { "name": "lesson", "id": pack_schema_id(PackSchemaKind::Lesson) },
            { "name": "exercise", "id": pack_schema_id(PackSchemaKind::Exercise) },
            { "name": "corpus", "id": pack_schema_id(PackSchemaKind::Corpus) },
            { "name": "glyph", "id": pack_schema_id(PackSchemaKind::Glyph) },
        ]);
        if !ctx.json {
            for e in list.as_array().into_iter().flatten() {
                print_stdout(&format!("{:<24} {}\n", e["name"].as_str().unwrap_or(""), e["id"].as_str().unwrap_or("")));
            }
        }
        return Ok(Outcome::new("knot.schema/1", json!({ "schemas": list })));
    }
    let (name, s) = match a.name {
        SchemaName::Document => ("document", schema()),
        SchemaName::Report => ("report", report_schema()),
        SchemaName::Preset => {
            let kind = match a.kind {
                PresetSchemaKind::Style => PresetKind::Style,
                PresetSchemaKind::Material => PresetKind::Material,
                PresetSchemaKind::Profile => PresetKind::Profile,
                PresetSchemaKind::Tool => PresetKind::Tool,
            };
            ("preset", preset_schema(kind))
        }
        SchemaName::Pack => ("pack", pack_schema(PackSchemaKind::Manifest)),
        SchemaName::Lesson => ("lesson", pack_schema(PackSchemaKind::Lesson)),
        SchemaName::Exercise => ("exercise", pack_schema(PackSchemaKind::Exercise)),
        SchemaName::Corpus => ("corpus", pack_schema(PackSchemaKind::Corpus)),
        SchemaName::Glyph => ("glyph", pack_schema(PackSchemaKind::Glyph)),
    };
    let value: Value = serde_json::to_value(&s).map_err(|e| CliError::internal("schema_failed", e.to_string()))?;
    let mut text =
        serde_json::to_string_pretty(&value).map_err(|e| CliError::internal("schema_failed", e.to_string()))?;
    text.push('\n');
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, false, false)?;
    out.write(text.as_bytes())?;
    if out != Output::Stdout {
        ctx.note(format!("{}: {name} schema {}", out.label(), value["$id"].as_str().unwrap_or("")));
    }
    Ok(Outcome::new(
        "knot.schema/1",
        json!({ "name": name, "id": value["$id"], "output": out.label(), "bytes": text.len() }),
    ))
}
