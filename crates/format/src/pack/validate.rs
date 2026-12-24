//! `validate_pack`: every message id resolves in every declared
//! language, every Design loads and weaves, every Template reference resolves,
//! every prediction's answer is computable on its Template, and every corpus
//! entry carries a complete citation and an image licence note.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use knotwork_core::{Source, SymmetryOp};

use super::{Confidence, FACT_KINDS, HiddenAnswer, LessonSymmetry, MANIFEST, PatternPack, RevealKind};
use crate::Document;

/// How bad a [`PackIssue`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueSeverity {
    /// The pack must not ship like this.
    Error,
    /// Worth fixing.
    Warning,
}

/// One problem found by [`validate_pack`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackIssue {
    /// Severity.
    pub severity: IssueSeverity,
    /// Stable kebab-case code (`message-missing`, `template-ref`, …).
    pub code: &'static str,
    /// The file the issue is in.
    pub file: String,
    /// JSON Pointer inside the file (empty for the whole file).
    pub path: String,
    /// Human message (English).
    pub message: String,
}

/// The message ids a Fluent resource defines (terms `-x` and attributes are
/// not messages). A message starts at column 0 with `identifier =`.
pub fn message_ids(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in source.lines() {
        let Some(first) = line.chars().next() else { continue };
        if !first.is_ascii_alphabetic() {
            continue;
        }
        let end = line.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(line.len());
        if line[end..].trim_start().starts_with('=') {
            out.push(line[..end].to_owned());
        }
    }
    out
}

struct Ctx<'a> {
    pack: &'a PatternPack,
    others: &'a [PatternPack],
    issues: Vec<PackIssue>,
}

impl<'a> Ctx<'a> {
    fn push(&mut self, severity: IssueSeverity, code: &'static str, file: &str, path: String, message: String) {
        self.issues.push(PackIssue { severity, code, file: file.to_owned(), path, message });
    }

    fn error(&mut self, code: &'static str, file: &str, path: String, message: String) {
        self.push(IssueSeverity::Error, code, file, path, message);
    }

    /// The Document a `design_template` names: this pack first, then the
    /// others latest-first.
    fn design(&self, template: &str) -> Option<&'a Document> {
        self.pack.design_for(template).or_else(|| self.others.iter().rev().find_map(|p| p.design_for(template)))
    }

    fn has_corpus(&self, id: &str) -> bool {
        self.pack.corpus_entry(id).is_some() || self.others.iter().any(|p| p.corpus_entry(id).is_some())
    }

    /// Checks that a Document builds a Design and weaves.
    fn weaves(&mut self, doc: &Document, file: &str, path: String) -> bool {
        match doc.design() {
            Err(e) => {
                self.error("design-unbuildable", file, path, format!("{e}"));
                false
            }
            Ok(d) => match d.weave() {
                Ok(_) => true,
                Err(e) => {
                    self.error("design-unbuildable", file, path, format!("the Design does not weave: {e}"));
                    false
                }
            },
        }
    }
}

/// [`validate_pack_with`] for a pack on its own.
pub fn validate_pack(pack: &PatternPack) -> Vec<PackIssue> {
    validate_pack_with(pack, &[])
}

/// This build's version, which `min_app_version` is compared with.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// True when `s` reads as an SPDX licence expression: ids (`CC0-1.0`,
/// `LicenseRef-acme`, `MIT+`) joined by `AND`, `OR` and `WITH`, with
/// parentheses. The ids are not checked against the SPDX list.
pub fn is_spdx_expression(s: &str) -> bool {
    let spaced = s.replace('(', " ( ").replace(')', " ) ");
    let mut want_id = true;
    let mut depth = 0i32;
    let mut any = false;
    for tok in spaced.split_whitespace() {
        match tok {
            "(" if want_id => depth += 1,
            ")" if !want_id && depth > 0 => depth -= 1,
            "AND" | "OR" | "WITH" | "and" | "or" | "with" if !want_id => want_id = true,
            id if want_id
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
                && id.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric()) =>
            {
                want_id = false;
                any = true;
            }
            _ => return false,
        }
    }
    any && !want_id && depth == 0
}

fn manifest_checks(cx: &mut Ctx<'_>) {
    let m = &cx.pack.manifest;
    let mut out: Vec<(IssueSeverity, &'static str, String, String, String)> = Vec::new();
    let mut warn = |code, file: &str, path: &str, msg: String| {
        out.push((IssueSeverity::Warning, code, file.to_owned(), path.to_owned(), msg));
    };
    match m.licence.as_deref().map(str::trim) {
        None | Some("") => warn(
            "licence-missing",
            MANIFEST,
            "/licence",
            "no licence: say how others may use the pack (an SPDX id such as CC0-1.0 or CC-BY-4.0); \
             a pack needs one to be shared"
                .into(),
        ),
        Some(l) if !is_spdx_expression(l) => warn(
            "licence-not-spdx",
            MANIFEST,
            "/licence",
            format!("{l:?} is not an SPDX licence expression (e.g. CC0-1.0, CC-BY-4.0, LicenseRef-…)"),
        ),
        Some(_) => {}
    }
    if semver::Version::parse(&m.version).is_err() {
        warn("version-not-semver", MANIFEST, "/version", format!("version {:?} is not semver (1.0.0)", m.version));
    }
    let ours = semver::Version::parse(super::PACK_FORMAT_VERSION).expect("valid version");
    if let Ok(v) = semver::Version::parse(&m.format_version)
        && v.major == ours.major
        && v.minor > ours.minor
    {
        warn(
            "format-newer",
            MANIFEST,
            "/format_version",
            format!("written for pack format {v}; this build reads {ours} and ignores what it does not know"),
        );
    }
    let mut errors: Vec<(&'static str, &'static str, String)> = Vec::new();
    if let Some(min) = &m.min_app_version {
        match semver::Version::parse(min) {
            Err(_) => {
                errors.push(("manifest-version", "/min_app_version", format!("min_app_version {min:?} is not semver")))
            }
            Ok(v) if v > semver::Version::parse(APP_VERSION).expect("valid version") => warn(
                "app-too-old",
                MANIFEST,
                "/min_app_version",
                format!("the pack is meant for Knotwork {v} or later; this is {APP_VERSION}"),
            ),
            Ok(_) => {}
        }
    }
    if let Some(h) = &m.content_sha256
        && !(h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        errors.push(("content-hash-format", "/content_sha256", "want 64 hex digits (SHA-256)".into()));
    }
    let vendor = m.id.split('.').next().unwrap_or_default();
    for (id, kind, _, file) in cx.pack.items() {
        if vendor != "knot" && (id == "knot" || id.starts_with("knot.")) {
            warn(
                "id-reserved",
                file,
                "",
                format!(
                    "{} id {id:?} is in the knot.* namespace reserved for bundled items; it shadows the bundled one",
                    kind.as_str()
                ),
            );
        } else if !id.strip_prefix(vendor).is_some_and(|r| r.starts_with('.')) {
            warn(
                "id-namespace",
                file,
                "",
                format!("{} id {id:?} is outside the pack's namespace {vendor}.*", kind.as_str()),
            );
        }
    }
    for (sev, code, file, path, msg) in out {
        cx.push(sev, code, &file, path, msg);
    }
    for (code, path, msg) in errors {
        cx.error(code, MANIFEST, path.into(), msg);
    }
}

/// Validates `pack`; Template and corpus references may also resolve in
/// `others` (load order, as for [`super::resolve`]). Issues are in file order.
pub fn validate_pack_with(pack: &PatternPack, others: &[PatternPack]) -> Vec<PackIssue> {
    let mut cx = Ctx { pack, others, issues: Vec::new() };
    let langs = pack.languages();

    manifest_checks(&mut cx);

    // Messages per language.
    let mut defined: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for m in &pack.messages {
        let set = defined.entry(m.lang.as_str()).or_default();
        for id in message_ids(&m.source) {
            if !set.insert(id.clone()) {
                cx.push(
                    IssueSeverity::Warning,
                    "message-duplicate",
                    &m.file,
                    String::new(),
                    format!("message {id:?} is defined twice in {}", m.lang),
                );
            }
        }
        if !langs.contains(&m.lang) {
            cx.push(
                IssueSeverity::Warning,
                "language-undeclared",
                &m.file,
                String::new(),
                format!("language {:?} is not in pack.json \"languages\"", m.lang),
            );
        }
    }
    for l in &langs {
        if !defined.contains_key(l.as_str()) && !pack.messages.is_empty() {
            cx.error("language-missing", MANIFEST, "/languages".into(), format!("no i18n/{l}/*.ftl messages"));
        }
    }
    let all: BTreeSet<&String> = langs.iter().filter_map(|l| defined.get(l.as_str())).flatten().collect();
    for id in &all {
        for l in &langs {
            if defined.get(l.as_str()).is_some_and(|s| !s.contains(*id)) {
                let file = pack.messages.iter().find(|m| m.lang == *l).map_or(MANIFEST, |m| m.file.as_str());
                cx.error("message-unmatched", file, String::new(), format!("message {id:?} is missing in {l}"));
            }
        }
    }

    // Referenced message ids.
    let mut refs: Vec<(String, String, String)> = Vec::new();
    let mut r = |file: &str, path: String, id: &str| refs.push((file.to_owned(), path, id.to_owned()));
    for (i, t) in pack.templates.iter().enumerate() {
        if let Some(id) = &t.entry.title_id {
            r(MANIFEST, format!("/templates/{i}/title_id"), id);
        }
        if let Some(id) = &t.entry.description_id {
            r(MANIFEST, format!("/templates/{i}/description_id"), id);
        }
    }
    for l in &pack.lessons {
        r(&l.file, "/title_id".into(), &l.flow.title_id);
        for (i, s) in l.flow.steps.iter().enumerate() {
            r(&l.file, format!("/steps/{i}/title_id"), &s.title_id);
            r(&l.file, format!("/steps/{i}/instruction_id"), &s.instruction_id);
            for (j, p) in s.predict.iter().enumerate() {
                r(&l.file, format!("/steps/{i}/predict/{j}/ask_id"), &p.ask_id);
            }
        }
    }
    for e in &pack.exercises {
        r(&e.file, "/title_id".into(), &e.exercise.title_id);
        r(&e.file, "/prompt_id".into(), &e.exercise.prompt_id);
        for (k, h) in e.exercise.hint_ids.iter().enumerate() {
            r(&e.file, format!("/hint_ids/{k}"), h);
        }
    }
    for c in &pack.corpus {
        r(&c.file, "/title_id".into(), &c.entry.title_id);
    }
    for (file, path, id) in refs {
        for l in &langs {
            if !defined.get(l.as_str()).is_some_and(|s| s.contains(&id)) {
                cx.error("message-missing", &file, path.clone(), format!("message {id:?} has no {l} text"));
            }
        }
    }

    // Templates.
    for t in &pack.templates {
        if !t.document.meta.template {
            cx.push(
                IssueSeverity::Warning,
                "template-not-flagged",
                &t.entry.file,
                "/meta/template".into(),
                "a Template Document should set meta.template = true".into(),
            );
        }
        cx.weaves(&t.document, &t.entry.file, "/design".into());
    }

    // Lesson flows.
    for l in &pack.lessons {
        let file = l.file.as_str();
        if l.flow.steps.is_empty() {
            cx.push(IssueSeverity::Warning, "lesson-empty", file, "/steps".into(), "the flow has no steps".into());
        }
        for (i, s) in l.flow.steps.iter().enumerate() {
            let at = |k: &str| format!("/steps/{i}/{k}");
            let doc = cx.design(&s.design_template);
            match doc {
                None => cx.error(
                    "template-ref",
                    file,
                    at("design_template"),
                    format!("no Template or corpus entry {:?}", s.design_template),
                ),
                Some(d) => {
                    cx.weaves(d, file, at("design_template"));
                    for (k, op) in s.symmetry.iter().enumerate() {
                        if let (LessonSymmetry::Rot4, Source::Grid(g)) = (op, &d.design.source)
                            && (!g.rows.is_integer() || g.cols != g.rows.floor())
                        {
                            cx.error(
                                "symmetry-unsupported",
                                file,
                                format!("/steps/{i}/symmetry/{k}"),
                                format!("{:?} needs a square Grid", SymmetryOp::from(*op)),
                            );
                        }
                    }
                }
            }
            for (j, p) in s.predict.iter().enumerate() {
                let template = p.template.as_deref().unwrap_or(&s.design_template);
                let path = format!("/steps/{i}/predict/{j}");
                let Some(d) = cx.design(template) else {
                    cx.error("template-ref", file, path + "/template", format!("no Template {template:?}"));
                    continue;
                };
                if let Err(e) = d
                    .design()
                    .map_err(|e| format!("{e}"))
                    .and_then(|des| p.answer_from.compute(des).map_err(|e| format!("{e}")))
                {
                    cx.error(
                        "answer-not-computable",
                        file,
                        path + "/answer_from",
                        format!("{:?} cannot be computed on {template:?}: {e}", p.answer_from),
                    );
                }
            }
            for (k, rv) in s.reveal.iter().enumerate() {
                match rv {
                    RevealKind::ShowCorpusEntry { id } if !cx.has_corpus(id) => cx.error(
                        "corpus-ref",
                        file,
                        format!("/steps/{i}/reveal/{k}/id"),
                        format!("no corpus entry {id:?}"),
                    ),
                    RevealKind::AnimateConstruction { upto } if !(1..=8).contains(upto) => cx.error(
                        "reveal-range",
                        file,
                        format!("/steps/{i}/reveal/{k}/upto"),
                        format!("construction steps run 1 to 8, not {upto}"),
                    ),
                    _ => {}
                }
            }
            for (k, f) in s.facts_shown.iter().enumerate() {
                if !FACT_KINDS.contains(&f.as_str()) {
                    cx.error(
                        "fact-kind-unknown",
                        file,
                        format!("/steps/{i}/facts_shown/{k}"),
                        format!("unknown fact kind {f:?}"),
                    );
                }
            }
        }
    }

    // Exercises.
    for e in &pack.exercises {
        let (file, x) = (e.file.as_str(), &e.exercise);
        cx.weaves(&x.design, file, "/design".into());
        match &x.answer {
            HiddenAnswer::Design(d) => {
                cx.weaves(d, file, "/answer/document".into());
            }
            HiddenAnswer::FingerprintSet(s) if s.is_empty() => {
                cx.error("answer-empty", file, "/answer/set".into(), "no Strand fingerprints".into())
            }
            _ => {}
        }
        if x.source.title.trim().is_empty() {
            cx.error("source-missing", file, "/source".into(), "an exercise must cite its inspiration".into());
        }
        if x.licence_note.trim().is_empty() {
            cx.error("licence-note-missing", file, "/licence_note".into(), "empty licence note".into());
        }
    }

    // Corpus.
    for c in &pack.corpus {
        let (file, x) = (c.file.as_str(), &c.entry);
        if !x.citation.is_complete() {
            cx.error(
                "citation-incomplete",
                file,
                "/citation".into(),
                "a corpus citation needs author, title, year and locator".into(),
            );
        }
        for (k, s) in x.see_also.iter().enumerate() {
            if !s.is_complete() {
                cx.error(
                    "citation-incomplete",
                    file,
                    format!("/see_also/{k}"),
                    "a citation needs author, title, year and locator".into(),
                );
            }
        }
        if x.image_licence_note.trim().is_empty() {
            cx.error(
                "licence-note-missing",
                file,
                "/image_licence_note".into(),
                "say that no image is included and where a licensed one may be seen".into(),
            );
        }
        if x.reconstruction_notes.trim().is_empty() {
            cx.error("notes-missing", file, "/reconstruction_notes".into(), "say what was simplified".into());
        }
        if x.reconstruction_confidence == Confidence::Exact
            && x.reviewed_by.as_deref().is_none_or(|r| r.trim().is_empty())
        {
            cx.error(
                "exact-without-reviewer",
                file,
                "/reconstruction_confidence".into(),
                "Exact needs the reviewer who checked it against the cited image (reviewed_by)".into(),
            );
        }
        if x.date_range[0] > x.date_range[1] {
            cx.error("date-range", file, "/date_range".into(), "the range runs backwards".into());
        }
        cx.weaves(&c.document, &x.design, "/design".into());
    }

    cx.issues
}
