//! "Import…" and "Paste a code": recognise what
//! the user pasted — a celtic-knot-maker link, an ASCII map, a Knotwork share link
//! or a bare Compact code — and turn it into a new Document with an honest
//! report of what was lost or assumed. Pure.

use knotwork_format::Document;
use knotwork_format::import::{self, ImportReport};

use super::share::{code_from_hash, document_from_code};
use crate::i18n::{Msg, t};

/// What the pasted text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportKind {
    /// Decide from the text.
    Auto,
    /// A celtic-knot-maker link (`…#cols=…&rows=…&k=…`).
    CelticKnotMaker,
    /// An ASCII map (`W H` header, then the doubled-coordinate map).
    Ascii,
    /// A Knotwork Compact code or share link.
    Compact,
}

impl ImportKind {
    /// The kinds offered in the dialog.
    pub const ALL: [ImportKind; 4] =
        [ImportKind::Auto, ImportKind::CelticKnotMaker, ImportKind::Ascii, ImportKind::Compact];

    /// Message id of the label.
    pub fn label_id(self) -> &'static str {
        match self {
            ImportKind::Auto => "import-kind-auto",
            ImportKind::CelticKnotMaker => "import-kind-ckm",
            ImportKind::Ascii => "import-kind-ascii",
            ImportKind::Compact => "import-kind-compact",
        }
    }

    /// A stable key for `<select>` values.
    pub fn key(self) -> &'static str {
        match self {
            ImportKind::Auto => "auto",
            ImportKind::CelticKnotMaker => "ckm",
            ImportKind::Ascii => "ascii",
            ImportKind::Compact => "compact",
        }
    }

    /// The kind for a `<select>` value.
    pub fn from_key(k: &str) -> ImportKind {
        ImportKind::ALL.into_iter().find(|x| x.key() == k).unwrap_or(ImportKind::Auto)
    }
}

/// Recognises pasted text. Never returns [`ImportKind::Auto`].
pub fn detect(text: &str) -> ImportKind {
    let s = text.trim();
    let params = s.split_once('#').map(|(_, f)| f).or_else(|| s.split_once('?').map(|(_, q)| q)).unwrap_or("");
    let has = |key: &str| form_urlencoded::parse(params.as_bytes()).any(|(k, _)| k == key);
    if has("cols") && has("rows") {
        return ImportKind::CelticKnotMaker;
    }
    if code_from_hash(params).is_some() {
        return ImportKind::Compact;
    }
    let first = s.lines().next().unwrap_or("");
    let nums: Vec<&str> = first.split_whitespace().collect();
    if nums.len() == 2 && nums.iter().all(|n| n.parse::<u32>().is_ok()) && s.lines().count() > 1 {
        return ImportKind::Ascii;
    }
    ImportKind::Compact
}

/// The result of an import.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportResult {
    /// The kind that was used.
    pub kind: ImportKind,
    /// The new Document.
    pub document: Document,
    /// Lines for the report: losses first, then assumptions.
    pub losses: Vec<String>,
    /// Assumptions the importer made.
    pub assumptions: Vec<String>,
}

fn report_lines(r: &ImportReport) -> (Vec<String>, Vec<String>) {
    (r.losses.iter().map(|l| l.to_string()).collect(), r.assumptions.clone())
}

/// Runs the importer for `kind` (detecting it for [`ImportKind::Auto`]).
pub fn run(kind: ImportKind, text: &str) -> Result<ImportResult, String> {
    let kind = if kind == ImportKind::Auto { detect(text) } else { kind };
    let text = text.trim();
    if text.is_empty() {
        return Err(t("import-empty"));
    }
    match kind {
        ImportKind::CelticKnotMaker | ImportKind::Ascii => {
            let imported = if kind == ImportKind::Ascii {
                // Keep leading spaces of map lines: trim only the ends of the whole text's lines block.
                import::ascii(text)
            } else {
                import::celtic_knot_maker_url(text)
            }
            .map_err(|e| Msg::new("import-error").arg("msg", e.to_string()).render())?;
            let (losses, assumptions) = report_lines(&imported.report);
            Ok(ImportResult { kind, document: imported.document, losses, assumptions })
        }
        ImportKind::Compact | ImportKind::Auto => {
            let code = code_from_hash(text.split_once('#').map_or("", |(_, f)| f)).unwrap_or_else(|| text.to_owned());
            let document = document_from_code(&code).map_err(|e| e.render())?;
            Ok(ImportResult {
                kind: ImportKind::Compact,
                document,
                losses: vec![t("share-loss-style")],
                assumptions: vec![],
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, Design, GridSource, Pivot};

    const CKM: &str = "https://w-shadow.com/celtic-knots/#cols=2&rows=3&k=aaa";

    #[test]
    fn detection() {
        assert_eq!(detect(CKM), ImportKind::CelticKnotMaker);
        assert_eq!(detect("cols=2&rows=3&k=aaa"), ImportKind::Compact, "no separator: not a link");
        assert_eq!(detect("?cols=2&rows=3&k=aaa"), ImportKind::CelticKnotMaker);
        assert_eq!(detect("https://studio.knotwork.cc/#k=K1020300"), ImportKind::Compact);
        assert_eq!(detect("K102-0300"), ImportKind::Compact);
        assert_eq!(detect("2 1\nx x x\n     \nx x x"), ImportKind::Ascii);
        assert_eq!(ImportKind::from_key("ascii"), ImportKind::Ascii);
        assert_eq!(ImportKind::from_key("??"), ImportKind::Auto);
    }

    #[test]
    fn ckm_import_reports_losses() {
        let r = run(ImportKind::Auto, CKM).unwrap();
        assert_eq!(r.kind, ImportKind::CelticKnotMaker);
        let g = r.document.design.as_grid().unwrap();
        assert_eq!((g.cols, g.cell_rows()), (2, 3));
        assert!(g.breaks.is_empty());
        assert!(r.losses.iter().any(|l| l.contains("style")), "{:?}", r.losses);
        assert!(!r.assumptions.is_empty());
        assert!(run(ImportKind::CelticKnotMaker, "https://x/#cols=2&rows=3").unwrap_err().contains("k"));
    }

    #[test]
    fn compact_paths() {
        let mut g = GridSource::new(3, 3);
        g.breaks.insert(Pivot::new(2, 1), Break::Horizontal);
        let d = Design::grid(g);
        let code = super::super::share::share_code(&d).unwrap();
        for text in [code.code.clone(), code.grouped.clone(), format!("https://studio.knotwork.cc/#k={}", code.code)] {
            let r = run(ImportKind::Auto, &text).unwrap();
            assert_eq!(r.kind, ImportKind::Compact);
            assert_eq!(r.document.design, d, "{text}");
        }
        assert!(run(ImportKind::Auto, "K1ZZ").is_err());
        assert!(run(ImportKind::Auto, "  ").is_err());
    }

    #[test]
    fn ascii_import() {
        // 2 × 1 cells with a Vertical Break at the middle Pivot (2, 1).
        let map = "2 1\nx x x\n  |  \nx x x\n";
        let r = run(ImportKind::Auto, map).unwrap();
        assert_eq!(r.kind, ImportKind::Ascii);
        let g = r.document.design.as_grid().unwrap();
        assert_eq!((g.cols, g.cell_rows()), (2, 1));
        assert_eq!(g.break_at(Pivot::new(2, 1)), Break::Vertical);
    }
}
