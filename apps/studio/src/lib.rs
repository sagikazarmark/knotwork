//! Knotwork's GUI: a Dioxus 0.7 app for web and desktop.
//!
//! * [`core`] is the pure, Dioxus-free editor model: Document + revisions,
//!   commands with inverses and the undo log, the Grid tool reducer, the
//!   keyboard Pivot cursor, the derivation chain and Explain facts.
//! * [`ui`] holds the components; they only call into [`core`] and the
//!   library crates.
//! * [`i18n`] renders every UI string from Fluent resources (`locales/en`,
//!   `locales/hu`) in the language chosen in Settings.
#![forbid(unsafe_code)]

/// daisyUI registry components installed with `dx components`.
pub mod components;
pub mod core;
pub mod i18n;
pub mod ui;
