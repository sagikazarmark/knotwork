//! Conversions between `knotwork-format`'s Tool preset DTO and `knotwork-fab`'s
//! [`Tool`], the counterpart of `fabconv` for the
//! `*.tool.json` presets. `tool_to_preset` destructures the fab type
//! exhaustively, so a new Tool field without a DTO field fails to compile.
#![cfg_attr(not(test), allow(dead_code))]

use std::borrow::Cow;

use knotwork_fab::{Tool, ToolKind};
use knotwork_format::ToolDto;
use knotwork_format::fab::{GradedUnitDto, ToolKindDto};
use knotwork_format::presets::Preset;
use serde_json::Map;

use crate::fabconv::{BUNDLED_PRESET_VERSION, cows, graded, graded_dto, len, len_dto, strings};

fn kind_dto(k: ToolKind) -> ToolKindDto {
    match k {
        ToolKind::SwivelKnife => ToolKindDto::SwivelKnife,
        ToolKind::Beveller => ToolKindDto::Beveller,
        ToolKind::VTool => ToolKindDto::VTool,
        ToolKind::Gouge => ToolKindDto::Gouge,
        ToolKind::ChipKnife => ToolKindDto::ChipKnife,
        ToolKind::PyrographyPen => ToolKindDto::PyrographyPen,
        ToolKind::VBit => ToolKindDto::VBit,
        ToolKind::Other => ToolKindDto::Other,
    }
}

fn kind(k: ToolKindDto) -> ToolKind {
    match k {
        ToolKindDto::SwivelKnife => ToolKind::SwivelKnife,
        ToolKindDto::Beveller => ToolKind::Beveller,
        ToolKindDto::VTool => ToolKind::VTool,
        ToolKindDto::Gouge => ToolKind::Gouge,
        ToolKindDto::ChipKnife => ToolKind::ChipKnife,
        ToolKindDto::PyrographyPen => ToolKind::PyrographyPen,
        ToolKindDto::VBit => ToolKind::VBit,
        ToolKindDto::Other => ToolKind::Other,
    }
}

/// A fab Tool as a preset (id/label → file id/name).
pub fn tool_to_preset(t: &Tool) -> Preset<ToolDto> {
    let Tool { id, label, kind, width_mm, angle_deg, min_width_mm, min_gap_mm, min_radius_mm, notes } = t;
    let mm = GradedUnitDto::Mm;
    let values = ToolDto {
        kind: kind_dto(*kind),
        width: width_mm.map(len_dto),
        angle_deg: angle_deg.map(knotwork_format::dto::Num),
        min_width: graded_dto(min_width_mm, mm),
        min_gap: graded_dto(min_gap_mm, mm),
        min_radius: graded_dto(min_radius_mm, mm),
        notes: strings(notes),
        ext: Map::new(),
    };
    Preset {
        id: id.to_string(),
        name: label.to_string(),
        version: BUNDLED_PRESET_VERSION.into(),
        description: None,
        author: None,
        licence: Some("CC0-1.0".into()),
        tested_by: Vec::new(),
        values,
        ext: Map::new(),
        values_ext: Default::default(),
    }
}

/// A Tool preset as a fab Tool (validating ranges).
pub fn tool_from_preset(p: &Preset<ToolDto>) -> Result<Tool, String> {
    let v = &p.values;
    let angle = v.angle_deg.map(|n| n.0);
    if let Some(a) = angle
        && !(a.is_finite() && a > 0.0 && a < 180.0)
    {
        return Err(format!("angle_deg {a} is outside 0..180"));
    }
    Ok(Tool {
        id: Cow::Owned(p.id.clone()),
        label: Cow::Owned(p.name.clone()),
        kind: kind(v.kind),
        width_mm: v.width.as_ref().map(|l| len(l, "width")).transpose()?,
        angle_deg: angle,
        min_width_mm: graded(&v.min_width, "min_width", false)?,
        min_gap_mm: graded(&v.min_gap, "min_gap", false)?,
        min_radius_mm: graded(&v.min_radius, "min_radius", false)?,
        notes: cows(&v.notes),
    })
}

#[cfg(test)]
mod tests {
    //! S4 conformance for Tool presets: every fab field has a DTO field,
    //! and the bundled `*.tool.json` files carry exactly fab's shipped values.
    //! `KNOTWORK_BLESS=1 cargo test -p knotwork-presets toolconv` rewrites the files.

    use std::path::PathBuf;

    use knotwork_fab::shipped_tools;
    use knotwork_format::presets::{BUNDLED_TOOL_FILES, bundled_tools, parse_tool, write_tool};

    use super::*;

    fn bless() -> bool {
        std::env::var_os("KNOTWORK_BLESS").is_some_and(|v| v == "1")
    }

    #[test]
    fn every_tool_field_round_trips_through_its_dto() {
        for t in shipped_tools() {
            let p = tool_to_preset(t);
            assert_eq!(&tool_from_preset(&p).unwrap(), t, "{}", t.id);
            let back = parse_tool(&write_tool(&p).unwrap()).unwrap();
            assert_eq!(&tool_from_preset(&back).unwrap(), t, "{}", t.id);
        }
    }

    #[test]
    fn bundled_tool_files_equal_shipped_values() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../format/presets");
        let mut files = Vec::new();
        for t in shipped_tools() {
            let name = format!("{}.tool.json", t.id);
            let text = String::from_utf8(write_tool(&tool_to_preset(t)).unwrap()).unwrap();
            if bless() {
                std::fs::write(dir.join(&name), &text).unwrap();
            }
            files.push((name, text));
        }
        if bless() {
            return;
        }
        let bundled: Vec<(String, String)> =
            BUNDLED_TOOL_FILES.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
        assert_eq!(bundled, files, "bundled Tool files differ from knotwork_fab::shipped_tools (KNOTWORK_BLESS=1)");
        for (p, t) in bundled_tools().iter().zip(shipped_tools()) {
            assert_eq!(&tool_from_preset(p).unwrap(), t);
        }
    }
}
