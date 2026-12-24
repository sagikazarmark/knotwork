//! `knotwork licences`: the notices of what the binary bundles:
//! the code is MIT OR Apache-2.0; the typeface embedded in worksheet PDFs,
//! Atkinson Hyperlegible Next, is OFL-1.1 and asks that its copyright line and
//! licence text travel with every copy of its bytes — this prints them.

use serde_json::json;

use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::CliResult;

/// Runs `knotwork licences`.
pub fn run(ctx: &Ctx) -> CliResult<Outcome> {
    if !ctx.json {
        print_stdout(&format!(
            "Knotwork {} — code: MIT OR Apache-2.0 (see LICENSE-MIT, LICENSE-APACHE).\n\n\
             Bundled typeface: {} (knotwork-fonts; {}; SHA-256 {}), embedded in worksheet PDFs.\n\n{}",
            env!("CARGO_PKG_VERSION"),
            knotwork_fonts::FAMILY,
            knotwork_fonts::SOURCE,
            knotwork_fonts::SHA256,
            knotwork_fonts::OFL
        ));
    }
    Ok(Outcome::new(
        "knot.licences/1",
        json!({
            "code": "MIT OR Apache-2.0",
            "fonts": [{
                "family": knotwork_fonts::FAMILY,
                "licence": "OFL-1.1",
                "source": knotwork_fonts::SOURCE,
                "sha256": knotwork_fonts::SHA256,
                "notice": knotwork_fonts::OFL,
            }],
        }),
    ))
}
