//! Validated conversions at the persistence/fabrication boundary, shared by
//! app and CLI. Neither `knotwork-format` nor `knotwork-fab` depends on the other.

mod fabconv;
mod toolconv;

pub use fabconv::{
    BUNDLED_PRESET_VERSION, bed_from_dto, material_from_preset, material_to_preset, profile_from_preset,
    profile_to_preset, purpose_dto, purpose_from_id, purpose_id, report_json,
};
pub use toolconv::{tool_from_preset, tool_to_preset};
