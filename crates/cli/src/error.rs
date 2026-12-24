//! Exit codes and the CLI's single error type.

use std::fmt;

use serde_json::{Value, json};

/// Process exit codes; stable and documented in `knotwork --help`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Exit {
    /// Success (warnings allowed).
    Ok = 0,
    /// Usage: bad flags or values, binary output to a terminal.
    Usage = 1,
    /// Validation: the Validation report has errors, or the input cannot be
    /// expressed (compact encode of a non-Grid Design).
    Validation = 2,
    /// I/O or input: file not found, unreadable Document, nothing embedded.
    Io = 3,
    /// Internal: a panic, or a Purpose/format this build does not include.
    Internal = 4,
}

impl Exit {
    /// The numeric code.
    pub const fn code(self) -> u8 {
        self as u8
    }
}

/// A failure that ends the command with a non-zero exit code.
#[derive(Clone, Debug)]
pub struct CliError {
    /// Exit code.
    pub exit: Exit,
    /// Stable snake_case error code for `--json` consumers.
    pub code: &'static str,
    /// Human message.
    pub message: String,
    /// Structured details (an object).
    pub details: Value,
}

impl CliError {
    /// A new error with empty details.
    pub fn new(exit: Exit, code: &'static str, message: impl Into<String>) -> CliError {
        CliError { exit, code, message: message.into(), details: json!({}) }
    }

    /// Usage error (exit 1).
    pub fn usage(code: &'static str, message: impl Into<String>) -> CliError {
        CliError::new(Exit::Usage, code, message)
    }

    /// Validation error (exit 2).
    pub fn validation(code: &'static str, message: impl Into<String>) -> CliError {
        CliError::new(Exit::Validation, code, message)
    }

    /// I/O or input error (exit 3).
    pub fn io(code: &'static str, message: impl Into<String>) -> CliError {
        CliError::new(Exit::Io, code, message)
    }

    /// Internal error (exit 4).
    pub fn internal(code: &'static str, message: impl Into<String>) -> CliError {
        CliError::new(Exit::Internal, code, message)
    }

    /// A feature that is specified but not built into this release (exit 4).
    pub fn not_in_build(what: impl fmt::Display) -> CliError {
        CliError::new(Exit::Internal, "not_available", format!("{what} is not available in this build"))
    }

    /// Attaches details.
    pub fn with_details(mut self, details: Value) -> CliError {
        self.details = details;
        self
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliError {}

/// Result of a command.
pub type CliResult<T> = Result<T, CliError>;
