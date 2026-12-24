#![doc = include_str!("../README.md")]
//!
//! ## API map
//!
//! * [`display_list`] / [`DisplayListBuilder`] → [`DisplayList`];
//!   [`write_svg`] serialises it; [`to_svg`] does both;
//! * [`hit_test`], [`check_contrast`], [`contrast_ratio`], [`palette_colours`]
//!   and [`resolve_colours`] serve editors;
//! * [`crop_marks`], [`registration_marks`], [`scale_bar`] and
//!   [`stroke_text`] are the print helpers `knotwork-fab` composes.
#![cfg_attr(feature = "raster", doc = "* [`to_png`], [`svg_to_png`] and [`png_size`] rasterise through `resvg`.")]
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

#[cfg(feature = "anim")]
mod anim;
mod build;
mod colour;
mod editor;
mod effects;
mod error;
mod hit;
#[cfg(feature = "raster")]
mod layers;
mod marks;
pub mod mock;
mod paths;
mod psd;
#[cfg(feature = "raster")]
mod raster;
mod svg;
mod types;

#[cfg(feature = "anim")]
pub use anim::{Anim, AnimationSpec, RevealOrder, frames, gif_delay_cs, to_apng, to_gif};
pub use build::{
    DisplayListBuilder, RenderReuse, RenderReuseStats, SceneIndex, SceneIndexBuilder, display_list, layer_key,
};
pub use colour::{check_contrast, colour_per_braid, contrast_ratio, grey_k, palette_colours, resolve_colours};
pub use editor::{EditorDisplayList, EditorListDisposal};
pub use effects::{REGION_PATTERN_ID, RIBBON_PATTERN_ID, tone};
pub use error::{Error, Warning};
pub use hit::hit_test;
#[cfg(feature = "raster")]
pub use layers::{LayeredOptions, layer_pngs, layered_images};
pub use marks::{crop_marks, registration_marks, scale_bar, stroke_text};
pub use mock::{WallPreview, wall_preview};
pub use psd::{LayerImage, composite, packbits, write_psd};
#[cfg(feature = "raster")]
pub use raster::{
    encode_png, encode_png_mono, list_to_image, mono_black, png_size, svg_to_image, svg_to_png, to_image, to_png,
};
pub use svg::{defs_svg, paint_attrs, write_svg};
pub use types::*;

pub use knotwork_geom::{Colouring, Kerb, Layer, Paint, Palette, Purpose, Rgb, Rgba, Role, Scene, StrokeStyle, Style};

/// Renders a Scene to SVG: `write_svg(&display_list(..)?, opts)`.
pub fn to_svg(scene: &Scene, view: &View, style: &Style, opts: &SvgOptions) -> Result<alloc::string::String, Error> {
    Ok(write_svg(&display_list(scene, view, style, opts)?, opts))
}
