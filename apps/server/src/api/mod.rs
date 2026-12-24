//! Document loading, rendering and fabrication behind the HTTP handlers.

mod error;
mod fab;
mod input;
mod render;

pub use error::{Error, ErrorKind, Result};
pub use fab::{FabOptions, export, validate};
pub use input::{Loaded, load, write_pretty};
pub use render::{RenderOptions, VIEWS, render_png, render_svg};
