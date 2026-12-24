//! The pure editor core: no Dioxus. Everything here is unit-testable and is
//! driven by the components in [`crate::ui`].

// --- accessibility & i18n ---
pub mod announce;
pub mod art_export;
pub mod chunks;
pub mod cursor;
pub mod derive;
pub mod doc;
pub mod editor_list;
pub mod explain;
pub mod geometry;
pub mod grid_tool;
pub mod history;
pub mod ops;
pub mod state;
pub mod ui_prefs;
// --- appearance & output ---
pub mod appearance;
pub mod explain_text;
pub mod export;
pub mod fab_export;
pub mod fab_presets;
pub mod guides;
pub mod print;
pub mod quantity;
pub mod scene_prep;
pub mod style_edit;
pub mod wizards;
// --- document & sharing ---
pub mod doc_io;
pub mod import;
pub mod lifecycle;
pub mod random_dialog;
pub mod share;
pub mod templates;
// --- Free graph, sandbox, playback ---
pub mod free;
pub mod free_session;
pub mod free_tool;
pub mod playback;
pub mod sandbox;
// --- pen/touch, underlay, copy/paste, overrides, layers, new Sources ---
pub mod clipboard;
pub mod edit_session;
pub mod layers;
pub mod new_source;
pub mod overrides;
pub mod pointer;
pub mod shape_fill;
pub mod sites;
pub mod underlay;
// --- Borders and Capsules ---
pub mod borders;
pub mod capsules;
// --- Pattern packs, lessons and exercises ---
#[rustfmt::skip]
pub mod default_pack_files;
pub mod exercise;
pub mod learning;
pub mod lesson;
pub mod pack_maker;
pub mod packs;
pub mod worksheet;
pub mod zip;

#[cfg(test)]
pub(crate) mod work_counts;
