//! Every message id the Studio, appearance & output components and core modules
//! name literally has an English string (no id renders as itself).

const SOURCES: [(&str, &str); 11] = [
    ("ui/design_panel.rs", include_str!("../src/ui/design_panel.rs")),
    ("ui/export.rs", include_str!("../src/ui/export.rs")),
    ("ui/print.rs", include_str!("../src/ui/print.rs")),
    ("ui/style_panel.rs", include_str!("../src/ui/style_panel.rs")),
    ("ui/studio.rs", include_str!("../src/ui/studio.rs")),
    ("ui/views.rs", include_str!("../src/ui/views.rs")),
    ("core/print.rs", include_str!("../src/core/print.rs")),
    ("core/export.rs", include_str!("../src/core/export.rs")),
    ("core/style_edit.rs", include_str!("../src/core/style_edit.rs")),
    ("core/quantity.rs", include_str!("../src/core/quantity.rs")),
    ("core/explain_text.rs", include_str!("../src/core/explain_text.rs")),
];

/// String literals that look like message ids (`abc-def`, `abc-def.tooltip`).
fn ids(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut parts = src.split('"');
    while let Some(before) = parts.next() {
        let Some(part) = parts.next() else { break };
        // A literal CSS class is not a message lookup. Do not ignore a whole
        // prefix: Studio's actual messages use the same prefix as its classes.
        if before.trim_end().ends_with("class:") {
            continue;
        }
        let looks = part.contains('-')
            && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.')
            && part.chars().next().is_some_and(|c| c.is_ascii_lowercase());
        if looks {
            out.push(part.to_string());
        }
    }
    out
}

/// Prefixes of message ids (keys like `"tangent-bezier"` or `"dot-grid"` are
/// `<select>` values, not messages).
const MESSAGE_PREFIXES: [&str; 28] = [
    "studio-",
    "style-",
    "family-",
    "cusp-",
    "colouring-",
    "palette-",
    "stroke-",
    "history-style",
    "qty-",
    "unit-",
    "view-",
    "skeleton-",
    "xray-",
    "construction-",
    "export-",
    "format-",
    "size-",
    "bg-",
    "purpose-",
    "print-",
    "sheet-",
    "paper-",
    "orientation-",
    "transfer-",
    "hint-",
    "fact-",
    "caption-",
    "dotgrid-",
];

#[test]
fn every_named_id_has_english_text() {
    let mut missing = Vec::new();
    for (file, src) in SOURCES {
        for id in ids(src) {
            if !MESSAGE_PREFIXES.iter().any(|p| id.starts_with(p)) {
                continue;
            }
            // Plural ids are looked up as id.one / id.other.
            let one = knotwork_studio::i18n::tf(&id, &[("n", knotwork_studio::i18n::Arg::Num(1))]);
            let plain = knotwork_studio::i18n::t(&id);
            if plain == id && one == id {
                missing.push(format!("{file}: {id}"));
            }
        }
    }
    // `<select>` values and DOM ids that share a message prefix.
    missing.retain(|m| {
        ![
            "size-as-designed",
            "transfer-lines",
            "transfer-weight",
            "export-filename",
            "paper-w",
            "paper-h",
            "paper-margin",
            "print-overlap",
            "print-ink",
            "print-scale",
            "style-colour",
            "style-custom-palette",
            "style-outline-colour",
            "style-line-width",
            "style-cusp-segments",
            "style-slide-ticks",
            "dot-pitch",
            "view-options",
            "view-label",
            "view-select",
            "view-render-status",
            "style-heading",
            "style-panel",
            "export-size",
            "print-banner",
            "style-construction",
            "studio-source-section",
            "studio-export-menu",
            "studio-resize",
            "studio-symmetry-section",
            "studio-join-section",
            "studio-capsules-section",
            "studio-sandbox-section",
            "studio-guides-section",
            "studio-layers-section",
            "studio-curves-section",
            "studio-stroke-section",
            "studio-art-section",
            "studio-effects-section",
            "studio-presets-section",
            "studio-analysis-panel",
            "studio-history-panel",
            "studio-learn-panel",
            "studio-language-options",
            "studio-overlay-options",
            "fact-",
            "fact-break-",
        ]
        .iter()
        .any(|ok| m.ends_with(&format!(": {ok}")))
    });
    assert!(missing.is_empty(), "ids without English text:\n{}", missing.join("\n"));
}
