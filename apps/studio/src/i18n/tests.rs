//! Fluent resource checks:
//! both languages parse cleanly, carry the same ids, attributes and
//! variables, every id used in the source exists, and the key messages render.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fluent_syntax::ast;

use super::*;

/// `id` or `id.attr` → the variables it references (selectors included).
type Shape = BTreeMap<String, BTreeSet<String>>;

fn vars_in_pattern(p: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
    for el in &p.elements {
        if let ast::PatternElement::Placeable { expression } = el {
            vars_in_expr(expression, out);
        }
    }
}

fn vars_in_expr(e: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
    match e {
        ast::Expression::Select { selector, variants } => {
            vars_in_inline(selector, out);
            for v in variants {
                vars_in_pattern(&v.value, out);
            }
        }
        ast::Expression::Inline(i) => vars_in_inline(i, out),
    }
}

fn vars_in_inline(i: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match i {
        ast::InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_string());
        }
        ast::InlineExpression::Placeable { expression } => vars_in_expr(expression, out),
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            for a in &arguments.positional {
                vars_in_inline(a, out);
            }
            for a in &arguments.named {
                vars_in_inline(&a.value, out);
            }
        }
        _ => {}
    }
}

fn shape(lang: Lang) -> Shape {
    let mut out = Shape::new();
    for (area, src) in sources(lang) {
        let res = fluent_syntax::parser::parse(src)
            .unwrap_or_else(|(_, errs)| panic!("{}/{area}.ftl does not parse: {errs:?}", lang.tag()));
        for entry in &res.body {
            match entry {
                ast::Entry::Message(m) => {
                    let id = m.id.name.to_string();
                    if let Some(v) = &m.value {
                        let mut vars = BTreeSet::new();
                        vars_in_pattern(v, &mut vars);
                        assert!(out.insert(id.clone(), vars).is_none(), "{}: duplicate id {id}", lang.tag());
                    }
                    for a in &m.attributes {
                        let mut vars = BTreeSet::new();
                        vars_in_pattern(&a.value, &mut vars);
                        out.insert(format!("{id}.{}", a.id.name), vars);
                    }
                }
                ast::Entry::Junk { content } => panic!("{}/{area}.ftl: junk {content:?}", lang.tag()),
                _ => {}
            }
        }
    }
    out
}

#[test]
fn bundles_build_without_errors() {
    for l in Lang::ALL {
        let (_, errors) = build_bundle(l);
        assert!(errors.is_empty(), "{errors:#?}");
    }
}

#[test]
fn every_message_exists_in_every_language_with_the_same_variables() {
    let en = shape(Lang::En);
    assert!(en.len() > 500, "{} messages", en.len());
    for l in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        let other = shape(l);
        let tag = l.tag();
        let missing: Vec<&String> = en.keys().filter(|k| !other.contains_key(*k)).collect();
        let extra: Vec<&String> = other.keys().filter(|k| !en.contains_key(*k)).collect();
        assert!(missing.is_empty(), "missing in {tag}: {missing:?}");
        assert!(extra.is_empty(), "only in {tag}: {extra:?}");
        for (id, vars) in &en {
            assert_eq!(vars, &other[id], "{id}: variables differ between en and {tag}");
        }
    }
}

/// Every source file of the crate (`src/**/*.rs`).
fn source_files() -> Vec<(String, String)> {
    sources_under(&[Path::new(env!("CARGO_MANIFEST_DIR")).join("src")])
}

fn sources_under(dirs: &[std::path::PathBuf]) -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                out.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    for d in dirs {
        walk(d, &mut out);
    }
    out
}

fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.' || c == '_')
        && s.contains('-')
}

/// The first string literal after `at` (on the same call), if it starts right away.
fn literal_after(src: &str, at: usize) -> Option<&str> {
    let rest = src[at..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

/// Ids used literally in `t!("…"`, `t("…"`, `tf("…"`, `Msg::new("…"`,
/// `t(if … { "a" } else { "b" })` and in the string arms of `fn *_id`.
fn ids_used_in_source() -> BTreeMap<String, String> {
    let mut used = BTreeMap::new();
    for (file, src) in source_files() {
        if Path::new(&file).ends_with("i18n/tests.rs") {
            continue;
        }
        for pat in ["t!(", "t(", "tf(", "Msg::new("] {
            let mut from = 0;
            while let Some(i) = src[from..].find(pat) {
                let at = from + i;
                from = at + pat.len();
                // `t(` must be the function, not the tail of another name.
                let prev = src[..at].chars().next_back();
                if prev.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                if let Some(id) = literal_after(&src, from) {
                    if is_id(id) {
                        used.insert(id.to_string(), file.clone());
                    }
                } else if src[from..].trim_start().starts_with("if ") {
                    let line_end = src[from..].find('\n').map_or(src.len(), |e| from + e);
                    for (k, part) in src[from..line_end].split('"').enumerate() {
                        if k % 2 == 1 && is_id(part) {
                            used.insert(part.to_string(), file.clone());
                        }
                    }
                }
            }
        }
        // `fn validity_id(…) -> &'static str { match … { … => "validity-open", … } }`
        let mut from = 0;
        while let Some(i) = src[from..].find("fn ") {
            let at = from + i + 3;
            from = at;
            let name_end = src[at..].find('(').map_or(at, |e| at + e);
            let name = &src[at..name_end];
            if !(name.ends_with("_id") || name == "message_id") || name.contains(char::is_whitespace) {
                continue;
            }
            let body_end = [src[at..].find("\n}\n"), src[at..].find("\n    }\n")]
                .into_iter()
                .flatten()
                .min()
                .map_or(src.len(), |e| at + e);
            for (k, part) in src[at..body_end].split('"').enumerate() {
                if k % 2 == 1 && is_id(part) && !part.contains('{') {
                    used.insert(part.to_string(), file.clone());
                }
            }
        }
    }
    used
}

#[test]
fn every_id_used_in_the_source_exists() {
    let used = ids_used_in_source();
    assert!(used.len() > 300, "the scan found only {} ids", used.len());
    let missing: Vec<String> =
        used.iter().filter(|(id, _)| !has_message(Lang::En, id)).map(|(id, f)| format!("{id} ({f})")).collect();
    assert!(missing.is_empty(), "ids used in the source but not in en: {missing:#?}");
}

#[test]
fn every_id_is_used_somewhere() {
    // No unused ids: every message id appears as a literal in the
    // source of the app or of the library crates whose ids it renders (Fact
    // ids from knotwork-core, Finding and note ids from knotwork-fab); attributes are
    // reached as `id.attr` or `format!("{id}.attr")`.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let all: String =
        sources_under(&[root.join("src"), root.join("../../crates/core/src"), root.join("../../crates/fab/src")])
            .into_iter()
            .map(|(_, s)| s)
            .collect();
    let unused: Vec<String> = shape(Lang::En)
        .keys()
        .filter(|k| !k.contains('.'))
        .filter(|id| !all.contains(&format!("\"{id}\"")) && !all.contains(&format!("\"{id}.")))
        .cloned()
        .collect();
    assert!(unused.is_empty(), "unused ids: {unused:#?}");
}

#[test]
fn plurals_and_args() {
    with_lang(Lang::En, || {
        assert_eq!(crate::t!("status-strands", n = 1), "1 Strand");
        assert_eq!(crate::t!("status-strands", n = 2), "2 Strands");
        assert_eq!(crate::t!("status-crossings-regions", c = 48, r = 26), "48 Crossings · 26 Regions");
        assert_eq!(t("no-such-id"), "no-such-id");
        assert_eq!(Msg::new("history-paint-breaks").arg("n", 5usize).render(), "5 Breaks painted");
        assert_eq!(t("tool-break.tooltip"), "Click a Pivot to cycle its Break; drag to paint (B)");
        assert_eq!(crate::t!("status-strands", n = 12345), "12,345 Strands");
    });
    with_lang(Lang::Hu, || {
        // No plural suffix after a numeral in Hungarian.
        assert_eq!(crate::t!("status-strands", n = 1), "1 szál");
        assert_eq!(crate::t!("status-strands", n = 2), "2 szál");
        assert_eq!(crate::t!("status-strands", n = 12345), "12\u{a0}345 szál");
        assert_eq!(crate::t!("status-strands", n = 1234), "1234 szál");
        assert_eq!(t("tool-break"), "Törés");
    });
}

#[test]
fn hungarian_falls_back_to_english_then_to_the_id() {
    with_lang(Lang::Hu, || {
        assert_eq!(t("app-name"), "Knotwork Studio");
        assert_eq!(t("no-such-id"), "no-such-id");
    });
}

#[test]
fn pivot_announcement_renders_for_every_break_state() {
    // Accessibility text: `a11y-pivot-announce` for every Break state.
    for l in Lang::ALL {
        with_lang(l, || {
            let mut seen = BTreeSet::new();
            for state in ["none", "horizontal", "vertical"] {
                let s = crate::t!("a11y-pivot-announce", r = 3, c = 4, state = state, n = 2);
                assert!(s.contains('3') && s.contains('4') && s.contains('2'), "{s}");
                assert!(!s.contains("{$") && !s.contains("a11y-"), "{s}");
                seen.insert(s);
            }
            assert_eq!(seen.len(), 3, "{l:?}: {seen:?}");
        });
    }
    with_lang(Lang::En, || {
        assert_eq!(
            crate::t!("a11y-pivot-announce", r = 3, c = 4, state = "horizontal", n = 2),
            "row 3, column 4: Horizontal Break; strands: 2"
        );
    });
}

#[test]
fn every_a11y_and_fact_id_exists_in_every_language() {
    // A unit test asserts every `a11y-*` id exists in every shipped locale.
    let en = shape(Lang::En);
    for l in Lang::ALL {
        for id in en.keys().filter(|k| k.starts_with("a11y-") || k.starts_with("fact-")) {
            assert!(has_message(l, id), "{id} missing in {}", l.tag());
        }
    }
}

#[test]
fn avoid_list_terms_absent() {
    // CONTEXT.md *Avoid* terms never name the concepts these strings name.
    for id in [
        "tool-break.tooltip",
        "tool-mask.tooltip",
        "ui-join.tooltip",
        "fact-parity-na",
        "share-privacy",
        "share-loss-style",
        "random-filter-ladders",
        "import-help",
        "doc-drop",
    ] {
        let s = with_lang(Lang::En, || t(id)).to_lowercase();
        for bad in ["breakline", "thread", " mode", "gallery", "share code", "letters format", "preset"] {
            assert!(!s.contains(bad), "{id} contains {bad}");
        }
    }
    // The Hungarian glossary: Break = törés, never "megszakítás" for the concept.
    let hu: String = sources(Lang::Hu).iter().map(|(_, s)| *s).collect();
    for bad in ["megszakítás", "kereszteződés"] {
        assert!(!hu.contains(bad), "hu uses {bad}");
    }
    // Every glossary's *Avoid* words for Strand (thread, rope, cord …) and the
    // other reserved words, as whole words in any message.
    for l in Lang::ALL {
        let avoid: &[&str] = match l {
            Lang::Cy => &["edau", "edefyn", "rhaff", "cortyn"],
            Lang::De => &["faden", "fäden", "seil", "schnur", "kordel"],
            Lang::Fr => &["fil", "fils", "corde", "cordon", "cordons", "ficelle"],
            Lang::It => &["corda", "corde", "cordone", "spago", "fune"],
            Lang::Es => &["hilo", "hilos", "cuerda", "cordón", "cordel", "soga"],
            _ => &[],
        };
        for (area, src) in sources(l) {
            for line in src.lines().filter(|s| !s.trim_start().starts_with('#')) {
                for w in line.split(|c: char| !c.is_alphabetic()).map(str::to_lowercase) {
                    assert!(!avoid.contains(&w.as_str()), "{}/{area}.ftl uses {w:?}: {line}", l.tag());
                }
            }
        }
    }
}

#[test]
fn lang_resolution() {
    assert_eq!(Lang::resolve(Some("hu"), &["en-GB"]), Lang::En);
    assert_eq!(Lang::resolve(None, &["hu-HU"]), Lang::En);
    assert_eq!(Lang::resolve(Some("xx"), &["pt-BR"]), Lang::En);
    assert_eq!(Lang::resolve(None, &["de-AT"]), Lang::En);
    assert_eq!(Lang::resolve(None, &["cy-GB"]), Lang::En);
    assert_eq!(Lang::resolve(None, &[""]), Lang::En);
    assert_eq!(Lang::resolve(None, &[] as &[&str]), Lang::En);
    // Drafts are skipped throughout the browser's preference list.
    assert_eq!(Lang::resolve(None, &["pt-BR", "es-419", "en"]), Lang::En);
    assert_eq!(Lang::resolve(None, &["nb", "da", "de"]), Lang::En);
    assert_eq!(Lang::resolve(None, &["not a tag!", "it-CH"]), Lang::En);
    for lang in Lang::ALL.into_iter().filter(|l| l.is_draft()) {
        assert_eq!(Lang::resolve(Some(lang.tag()), &[lang.tag()]), Lang::En);
    }
    // Parsing remains available for draft resources and translation checks.
    assert_eq!(Lang::from_tag("HU_hu"), Some(Lang::Hu));
    assert_eq!(Lang::from_tag(" En-GB "), Some(Lang::En));
    assert_eq!(Lang::from_tag("xx"), None);
    assert_eq!(Lang::from_tag(""), None);
}

#[test]
fn numbers_and_lengths_follow_the_language() {
    with_lang(Lang::Hu, || {
        assert_eq!(num(0.35, 2), "0,35");
        assert_eq!(num(12345.5, 1), "12\u{a0}345,5");
    });
    with_lang(Lang::En, || {
        assert_eq!(num(0.35, 2), "0.35");
        assert_eq!(num(12345.5, 1), "12,345.5");
        assert_eq!(length(89.0, 2), "89\u{a0}mm");
    });
}

#[test]
fn pack_messages_load_into_the_bundles_per_language() {
    // The bundled pack's own `i18n/<lang>/*.ftl`: parsed without
    // errors, the same ids in every language the pack ships, rendered through
    // `t` with the app's messages first and the pack's after them.
    let sources = default_pack_messages();
    let (_, errors) = build_pack_bundles(&sources);
    assert!(errors.is_empty(), "{errors:#?}");
    let ids = |l: Lang| -> BTreeSet<String> {
        sources.iter().filter(|(x, _)| *x == l).flat_map(|(_, s)| knotwork_format::pack::message_ids(s)).collect()
    };
    let en = ids(Lang::En);
    assert!(en.len() > 40, "{} pack ids", en.len());
    let title = "lesson-six-step-title".to_string();
    assert_eq!(with_lang(Lang::En, || t(&title)), "Celtic knots in six steps");
    // The bundled pack ships every UI language.
    for l in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        assert!(sources.iter().any(|(x, _)| *x == l), "the bundled pack has no {} messages", l.tag());
        assert_eq!(en, ids(l), "pack message parity en/{}", l.tag());
        for id in &en {
            assert!(has_pack_message(l, id), "{id} in {}", l.tag());
        }
        assert_ne!(with_lang(l, || t(&title)), with_lang(Lang::En, || t(&title)), "{}", l.tag());
    }
    for id in &en {
        assert!(has_pack_message(Lang::En, id), "{id}");
        assert!(!has_message(Lang::En, id), "{id} shadows an app message");
    }
}

#[test]
fn later_pack_messages_override_earlier_ones() {
    let mut sources = default_pack_messages();
    sources.push((Lang::En, "lesson-six-step-title = Six steps (user pack)\nuser-only = Hello\n".into()));
    let (b, errors) = build_pack_bundles(&sources);
    assert!(errors.is_empty());
    let en = &b[0];
    let msg = en.get_message("lesson-six-step-title").and_then(|m| m.value()).unwrap();
    let mut e = Vec::new();
    assert_eq!(en.format_pattern(msg, None, &mut e), "Six steps (user pack)");
    assert!(en.get_message("user-only").is_some());
    assert!(b[1].get_message("user-only").is_none());
}

// ── Drafts, plural categories, numbers and units per language ──────

/// The CLDR plural category names a variant key can carry.
const CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// `(variable, keys)` of every select on a variable whose keys include a
/// plural category other than `other` (a plural selector).
fn plural_selects_in(p: &ast::Pattern<&str>, out: &mut Vec<(String, BTreeSet<String>)>) {
    for el in &p.elements {
        if let ast::PatternElement::Placeable { expression } = el {
            plural_selects_expr(expression, out);
        }
    }
}

fn plural_selects_expr(e: &ast::Expression<&str>, out: &mut Vec<(String, BTreeSet<String>)>) {
    match e {
        ast::Expression::Select { selector, variants } => {
            let keys: BTreeSet<String> = variants
                .iter()
                .map(|v| match &v.key {
                    ast::VariantKey::Identifier { name } => name.to_string(),
                    ast::VariantKey::NumberLiteral { value } => value.to_string(),
                })
                .collect();
            if let ast::InlineExpression::VariableReference { id } = selector
                && keys.iter().any(|k| CATEGORIES[..5].contains(&k.as_str()))
            {
                out.push((id.name.to_string(), keys));
            }
            for v in variants {
                plural_selects_in(&v.value, out);
            }
        }
        ast::Expression::Inline(ast::InlineExpression::Placeable { expression }) => {
            plural_selects_expr(expression, out)
        }
        ast::Expression::Inline(_) => {}
    }
}

/// `id` or `id.attr` → its plural selects.
fn plural_selects(lang: Lang) -> BTreeMap<String, Vec<(String, BTreeSet<String>)>> {
    let mut out = BTreeMap::new();
    for (_, src) in sources(lang) {
        let res = fluent_syntax::parser::parse(src).expect("parses");
        for entry in &res.body {
            if let ast::Entry::Message(m) = entry {
                let mut sel = Vec::new();
                if let Some(v) = &m.value {
                    plural_selects_in(v, &mut sel);
                }
                out.insert(m.id.name.to_string(), sel);
                for a in &m.attributes {
                    let mut sel = Vec::new();
                    plural_selects_in(&a.value, &mut sel);
                    out.insert(format!("{}.{}", m.id.name, a.id.name), sel);
                }
            }
        }
    }
    out
}

/// The categories every plural selector must name in a language: all six
/// CLDR categories of Welsh; `one` and `other` elsewhere (`fr` `one` covers
/// 0 and 1). Hungarian takes the singular after a numeral and needs none.
fn required_categories(l: Lang) -> &'static [&'static str] {
    match l {
        Lang::Cy => &CATEGORIES,
        Lang::Hu => &[],
        _ => &["one", "other"],
    }
}

#[test]
fn plural_selectors_name_every_category_of_the_language() {
    let en = plural_selects(Lang::En);
    for l in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        let req = required_categories(l);
        let tr = plural_selects(l);
        // Where English selects on a count, the translation does too.
        for (id, sels) in &en {
            for (var, _) in sels {
                if req.is_empty() {
                    continue;
                }
                let found = tr.get(id).is_some_and(|s| s.iter().any(|(v, _)| v == var));
                assert!(found, "{}: {id} has no plural selector on ${var}", l.tag());
            }
        }
        // Every plural selector names the language's categories.
        for (id, sels) in &tr {
            for (var, keys) in sels {
                for c in req {
                    assert!(keys.contains(*c), "{}: {id} selector ${var} lacks [{c}] (has {keys:?})", l.tag());
                }
            }
        }
    }
}

#[test]
fn counts_render_for_every_category_in_every_language() {
    // Test 0, 1, 2, 3, 6, 11 (every Welsh category) for the
    // Pivot announcement and the strand-count facts; the counted nouns of the
    // status bar, captions, answers and worksheets are checked alongside.
    for l in Lang::ALL {
        with_lang(l, || {
            for n in [0i64, 1, 2, 3, 6, 11] {
                let shown = num(n as f64, 0);
                let lines = [
                    crate::t!("a11y-pivot-announce", r = 3, c = 4, state = "horizontal", n = n),
                    crate::t!("status-strands", n = n),
                    crate::t!("fact-strands-observed", value = n),
                    crate::t!("fact-strands-plait", p = 5, q = 7, value = n),
                    crate::t!("fact-strands-observed-plait", breaks = 2, plait = n),
                    crate::t!("count-crossings", n = n),
                    crate::t!("count-regions", n = n),
                    crate::t!("history-paint-breaks", n = n),
                    crate::t!("exercise-answer-strands", n = n),
                    crate::t!("worksheet-alt-answer", n = n),
                    crate::t!("worksheet-prompt-l3", target = n),
                    crate::t!("print-pages", n = n),
                ];
                for s in lines {
                    assert!(s.contains(&shown), "{} {n}: {s}", l.tag());
                    assert!(!s.contains("{$") && !s.contains("{ $") && !s.contains("a11y-"), "{} {n}: {s}", l.tag());
                }
            }
        });
    }
}

#[test]
fn welsh_counts_mutate_by_category() {
    // Welsh: a singular noun after a numeral, mutated as the numeral is said —
    // soft after 2 (dau/dwy), aspirate after 3 (tri) and 6 (chwe).
    with_lang(Lang::Cy, || {
        let c: Vec<String> = [0, 1, 2, 3, 6, 11].iter().map(|n| crate::t!("count-crossings", n = *n)).collect();
        assert_eq!(c, ["0 croesiad", "1 croesiad", "2 groesiad", "3 chroesiad", "6 chroesiad", "11 croesiad"]);
        let s: Vec<String> = [0, 1, 2, 3].iter().map(|n| crate::t!("status-strands", n = *n)).collect();
        assert_eq!(s, ["0 llinyn", "1 llinyn", "2 linyn", "3 llinyn"]);
        assert_eq!(crate::t!("status-strands", n = 12345), "12,345 llinyn");
        assert_eq!(t("tool-break"), "Toriad");
    });
}

#[test]
fn drafts_are_marked_and_match_the_status_table() {
    // locales/STATUS.md is the record; REVIEWED is its code side.
    let status = include_str!("../../locales/STATUS.md");
    for l in Lang::ALL {
        let row = status
            .lines()
            .find(|r| r.starts_with('|') && r.split('|').nth(2).is_some_and(|c| c.trim() == format!("`{}`", l.tag())))
            .unwrap_or_else(|| panic!("no STATUS.md row for {}", l.tag()));
        let reviewed = row.split('|').nth(3).is_some_and(|c| c.trim() == "reviewed");
        assert_eq!(reviewed, !l.is_draft(), "{}: STATUS.md says {row:?}", l.tag());
        if l.is_draft() {
            let label = l.picker_label();
            assert!(label.starts_with(l.endonym()) && label.len() > l.endonym().len() + 3, "{label}");
            assert!(!label.contains("ui-language"), "{label}");
            for (area, src) in sources(l) {
                assert!(
                    src.starts_with("# DRAFT — machine-assisted, awaiting native review"),
                    "{}/{area}.ftl lacks the draft header",
                    l.tag()
                );
            }
        } else {
            assert_eq!(l.picker_label(), l.endonym());
        }
    }
    assert!(!Lang::En.is_draft());
    assert_eq!(Lang::Cy.picker_label(), "Cymraeg (drafft)");
}

#[test]
fn numbers_group_and_separate_per_language() {
    let expect = |l: Lang, small: &str, big: &str, four: &str| {
        with_lang(l, || {
            assert_eq!(num(0.35, 2), small, "{}", l.tag());
            assert_eq!(num(12345.5, 1), big, "{}", l.tag());
            assert_eq!(num(1234.0, 0), four, "{}", l.tag());
        });
    };
    for l in Lang::ALL {
        match l {
            Lang::En => expect(l, "0.35", "12,345.5", "1,234"),
            Lang::Cy => expect(l, "0.35", "12,345.5", "1,234"),
            Lang::De => expect(l, "0,35", "12.345,5", "1.234"),
            Lang::Fr => expect(l, "0,35", "12\u{202f}345,5", "1\u{202f}234"),
            Lang::It => expect(l, "0,35", "12.345,5", "1.234"),
            Lang::Es => expect(l, "0,35", "12.345,5", "1234"),
            Lang::Hu => expect(l, "0,35", "12\u{a0}345,5", "1234"),
        }
    }
}

#[test]
fn typed_unit_suffixes_of_every_language_parse() {
    use crate::core::quantity::{QtyRule, UnitChoice, parse_quantity};
    for l in Lang::ALL {
        let loc = l.num_locale();
        for u in [UnitChoice::Mm, UnitChoice::In, UnitChoice::Cell, UnitChoice::Width, UnitChoice::Stitch] {
            let sfx = message_in(l, u.local_suffix_id()).unwrap();
            let rule = QtyRule {
                allowed: vec![UnitChoice::Mm, UnitChoice::In, UnitChoice::Cell, UnitChoice::Width, UnitChoice::Stitch],
                default_unit: None,
                positive: true,
            };
            let typed = format!("{} {sfx}", format_num(0.5, 2, loc));
            let q =
                parse_quantity(&typed, loc, &rule, None).unwrap_or_else(|e| panic!("{}: {typed:?}: {e:?}", l.tag()));
            assert_eq!(q.unit, u.to_unit().0, "{}: {typed}", l.tag());
        }
    }
}

#[test]
fn french_one_covers_zero_and_one() {
    // CLDR fr: `one` is i = 0 or 1 (intl_pluralrules, CLDR 37).
    with_lang(Lang::Fr, || {
        assert_eq!(crate::t!("status-strands", n = 0), "0 brin");
        assert_eq!(crate::t!("status-strands", n = 1), "1 brin");
        assert_eq!(crate::t!("status-strands", n = 2), "2 brins");
        assert_eq!(crate::t!("status-strands", n = 12345), "12\u{202f}345 brins");
    });
    with_lang(Lang::De, || assert_eq!(crate::t!("status-strands", n = 0), "0 Stränge"));
}

/// The literal text of a pattern, every variant of every select included.
fn literals(p: &ast::Pattern<&str>, out: &mut String) {
    for el in &p.elements {
        match el {
            ast::PatternElement::TextElement { value } => out.push_str(value),
            ast::PatternElement::Placeable { expression } => literals_in_expr(expression, out),
        }
    }
}

fn literals_in_expr(e: &ast::Expression<&str>, out: &mut String) {
    match e {
        ast::Expression::Select { variants, .. } => {
            for v in variants {
                literals(&v.value, out);
            }
        }
        ast::Expression::Inline(ast::InlineExpression::Placeable { expression }) => literals_in_expr(expression, out),
        ast::Expression::Inline(ast::InlineExpression::StringLiteral { value }) => out.push_str(value),
        ast::Expression::Inline(_) => {}
    }
}

/// Every string that can reach a worksheet PDF — the literal text
/// of every pattern and variant of the worksheet, caption, count, status and
/// fact messages in all seven languages, plus the placeable alphabet (digits,
/// decimal comma and point, the no-break spaces, `×`, `−`, `½`) — sets in the
/// bundled typeface, bar its fallback list (`≡`).
#[test]
fn every_worksheet_string_sets_in_the_bundled_typeface() {
    // `fact-parity-holds` itself is the screen message (`✓`/`✗`); the worksheet
    // prints its `-sr` variant (`fact_text_print`).
    const PREFIXES: [&str; 6] =
        ["worksheet-", "caption-", "count-", "status-strands", "fact-strands-plait", "fact-parity-holds-sr"];
    let mut checked = 0usize;
    for lang in Lang::ALL {
        for (area, src) in sources(lang) {
            let res = fluent_syntax::parser::parse(src).unwrap_or_else(|(_, e)| panic!("{area}: {e:?}"));
            for entry in &res.body {
                let ast::Entry::Message(m) = entry else { continue };
                if !PREFIXES.iter().any(|p| m.id.name.starts_with(p)) {
                    continue;
                }
                let mut text = String::new();
                if let Some(v) = &m.value {
                    literals(v, &mut text);
                }
                for a in &m.attributes {
                    literals(&a.value, &mut text);
                }
                let outside: Vec<char> = knotwork_fonts::uncovered(&text)
                    .into_iter()
                    .filter(|c| !knotwork_fonts::FALLBACK.contains(c))
                    .collect();
                assert!(
                    outside.is_empty(),
                    "{}/{area}: {} has {outside:?} outside the typeface",
                    lang.tag(),
                    m.id.name
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 7 * 10, "{checked} messages checked");
    assert!(
        knotwork_fonts::uncovered("0123456789.,\u{a0}\u{202f}×−½").iter().all(|c| *c == '\u{202f}'),
        "the placeable alphabet"
    );
}
