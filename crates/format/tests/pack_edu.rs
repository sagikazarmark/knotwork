//! Education data in Pattern packs:
//! typed lesson flows, exercises and corpus entries, answer computation,
//! answer checking, checkpoints and every validation rule.

use std::collections::BTreeSet;

use knotwork_core::{Break, Design, EdgeRef, GridSource, Pivot};
use knotwork_format::pack::{
    self, AnswerSource, AnswerValue, BreakName, Checkpoint, Entry, HiddenAnswer, IssueSeverity, PatternPack,
    ValidityKind, message_ids,
};
use knotwork_format::{Document, Layout};
use knotwork_geom::Style;
use serde_json::{Value, json};

fn knot(design: Design, template: bool) -> Vec<u8> {
    let mut doc = Document::new(design, Style::default());
    doc.meta.template = template;
    knotwork_format::write(&doc, Layout::Pretty).unwrap()
}

fn plait(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}

fn doc_value(design: Design) -> Value {
    knotwork_format::to_value(&Document::new(design, Style::default())).unwrap()
}

fn lesson() -> Value {
    json!({
        "id": "acme.flow",
        "title_id": "flow-title",
        "curriculum_tags": ["numeracy"],
        "steps": [
            {
                "title_id": "step-title",
                "instruction_id": "step-text",
                "design_template": "acme.edu.plait-4x6",
                "locked": true,
                "lock_breaks": true,
                "predict": [ { "ask_id": "ask", "answer_from": { "kind": "strand_count" } } ],
                "reveal": [ { "kind": "colour_strands" } ],
                "facts_shown": ["grid_size", "strand_count_theorem"],
                "checkpoint": true
            },
            {
                "title_id": "step-title",
                "instruction_id": "step-text",
                "design_template": "acme.edu.plait-4x6",
                "symmetry": ["mirror_h"],
                "predict": [
                    { "ask_id": "ask", "answer_from": { "kind": "gcd", "p": 5, "q": 7 } },
                    { "ask_id": "ask", "answer_from": { "kind": "break_delta", "pivot": [3, 2], "to": "horizontal" } },
                    { "ask_id": "ask", "answer_from": { "kind": "validity" }, "template": "corpus:acme.corpus.panel" }
                ],
                "reveal": [ { "kind": "animate_construction", "upto": 8 }, { "kind": "show_corpus_entry", "id": "acme.corpus.panel" } ]
            }
        ]
    })
}

fn exercise() -> Value {
    json!({
        "id": "acme.ex",
        "title_id": "ex-title",
        "prompt_id": "ex-prompt",
        "design": doc_value(plait(2, 2)),
        "answer": { "kind": "strand_count", "value": 2 },
        "hint_ids": ["hint-1"],
        "source": { "author": "C. Mercat", "title": "Celtic Knotwork: the ultimate tutorial", "year": "2009", "locator": "Exercises" },
        "licence_note": "Our own work, CC0-1.0; inspired by Mercat's exercises."
    })
}

fn corpus() -> Value {
    json!({
        "id": "acme.corpus.panel",
        "title_id": "corpus-title",
        "place": "Somewhere",
        "region": "pictish",
        "date_range": [700, 900],
        "object": { "kind": "stone", "catalogue_no": "Stone 1" },
        "citation": { "author": "J. Romilly Allen and Joseph Anderson", "title": "The Early Christian Monuments of Scotland", "year": "1903", "locator": "Part III" },
        "image_licence_note": "No image is included.",
        "reconstruction_notes": "Schematic.",
        "reconstruction_confidence": "schematic",
        "design": "corpus/panel.knot"
    })
}

const EN: &str = "flow-title = Flow\nstep-title = Step\nstep-text = Do it\n    over two lines\nask = How many?\nex-title = Ex\nex-prompt = Count\nhint-1 = One edge = one crossing\ncorpus-title = Panel\n-term = not a message\n";
const HU: &str = "flow-title = Folyamat\nstep-title = Lépés\nstep-text = Csináld\nask = Hány?\nex-title = Gyak\nex-prompt = Számold\nhint-1 = Egy él = egy keresztezés\ncorpus-title = Panel\n";

fn files() -> Vec<(String, Vec<u8>)> {
    let pretty = |v: &Value| knotwork_format::write_value(v, Layout::Pretty).unwrap();
    vec![
        (
            "pack.json".into(),
            pretty(&json!({
                "format": "knot-pack", "format_version": "1.0.0", "id": "acme.edu", "name": "Edu", "version": "1.0.0",
                "licence": "CC0-1.0", "languages": ["en", "hu"]
            })),
        ),
        ("templates/plait-4x6.knot".into(), knot(plait(4, 6), true)),
        ("lessons/flow.lesson.json".into(), pretty(&lesson())),
        ("exercises/ex.exercise.json".into(), pretty(&exercise())),
        ("corpus/panel.corpus.json".into(), pretty(&corpus())),
        ("corpus/panel.knot".into(), knot(plait(3, 4), false)),
        ("i18n/en/edu.ftl".into(), EN.as_bytes().to_vec()),
        ("i18n/hu/edu.ftl".into(), HU.as_bytes().to_vec()),
    ]
}

fn read(files: &[(String, Vec<u8>)]) -> PatternPack {
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    pack::read(&entries).unwrap()
}

fn codes(p: &PatternPack) -> Vec<&'static str> {
    pack::validate_pack(p).into_iter().map(|i| i.code).collect()
}

fn edit(f: impl FnOnce(&mut Vec<(String, Vec<u8>)>)) -> PatternPack {
    let mut v = files();
    f(&mut v);
    read(&v)
}

fn set_json(files: &mut [(String, Vec<u8>)], path: &str, value: &Value) {
    let f = files.iter_mut().find(|(p, _)| p == path).unwrap();
    f.1 = knotwork_format::write_value(value, Layout::Pretty).unwrap();
}

#[test]
fn typed_items_read_and_validate_clean() {
    let p = read(&files());
    assert_eq!(pack::validate_pack(&p), vec![]);
    let flow = p.lesson("acme.flow").unwrap();
    assert_eq!(flow.steps.len(), 2);
    assert_eq!(
        flow.steps[1].predict[1].answer_from,
        AnswerSource::BreakDelta { pivot: [3, 2], to: BreakName::Horizontal }
    );
    let ex = p.exercise("acme.ex").unwrap();
    assert_eq!(ex.answer, HiddenAnswer::StrandCount(2));
    assert_eq!(ex.design.design.as_grid().unwrap().cols, 2);
    let c = p.corpus_entry("acme.corpus.panel").unwrap();
    assert_eq!(c.document.design.as_grid().unwrap().rows.floor(), 4);
    assert!(p.design_for("corpus:acme.corpus.panel").is_some());
    assert!(p.design_for("acme.edu.plait-4x6").is_some());
}

#[test]
fn write_round_trips_typed_items_bytewise() {
    let files = files();
    let p = read(&files);
    let out = pack::write(&p).unwrap();
    for (path, bytes) in &out {
        let orig =
            files.iter().find(|(p, _)| p == path).map(|(_, b)| b).unwrap_or_else(|| panic!("{path} not in input"));
        assert_eq!(String::from_utf8_lossy(bytes), String::from_utf8_lossy(orig), "{path}");
    }
    assert_eq!(out.len(), files.len());
}

#[test]
fn answers_are_computed_through_knotwork_core() {
    let d = plait(4, 6);
    assert_eq!(AnswerSource::StrandCount.compute(&d).unwrap(), AnswerValue::Count(2));
    assert_eq!(AnswerSource::CrossingCount.compute(&d).unwrap(), AnswerValue::Count(2 * 24 - 4 - 6));
    assert_eq!(AnswerSource::RegionCount.compute(&d).unwrap(), AnswerValue::Count(38 + 2));
    assert_eq!(AnswerSource::Gcd { p: 6, q: 9 }.compute(&d).unwrap(), AnswerValue::Count(3));
    assert_eq!(AnswerSource::Validity.compute(&d).unwrap(), AnswerValue::Validity(ValidityKind::Alternating));
    let delta = AnswerSource::BreakDelta { pivot: [3, 2], to: BreakName::Horizontal }.compute(&d).unwrap();
    // Cross-checked by re-weaving.
    let mut after = d.clone();
    after.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
    let woven = after.weave().unwrap().counts().strands as i64 - 2;
    assert_eq!(delta, AnswerValue::Count(woven));
    // An off-grid Pivot is not computable.
    assert!(AnswerSource::BreakDelta { pivot: [2, 2], to: BreakName::Vertical }.compute(&d).is_err());
    let mut flipped = d.clone();
    flipped.flips.insert(EdgeRef::Pivot(Pivot::new(3, 2)));
    assert_eq!(AnswerSource::Validity.compute(&flipped).unwrap(), AnswerValue::Validity(ValidityKind::NonAlternating));
    assert!(AnswerValue::Count(3).accepts(4, 1) && !AnswerValue::Count(3).accepts(5, 1));
    assert_eq!(AnswerValue::Validity(ValidityKind::Open).as_i64(), 2);
}

#[test]
fn hidden_answers_check_learner_designs() {
    let solomon = plait(2, 2);
    let mut trefoil = plait(2, 2);
    trefoil.set_break(Pivot::new(1, 2), Break::Vertical).unwrap();
    assert!(HiddenAnswer::StrandCount(2).check(&solomon).unwrap());
    assert!(!HiddenAnswer::StrandCount(2).check(&trefoil).unwrap());
    assert!(HiddenAnswer::CrossingCount(3).check(&trefoil).unwrap());
    let answer = HiddenAnswer::Design(Box::new(Document::new(trefoil.clone(), Style::default())));
    assert!(answer.check(&trefoil).unwrap());
    assert!(!answer.check(&solomon).unwrap());
    let set: BTreeSet<_> = trefoil.weave().unwrap().strands().iter().map(|s| s.fingerprint).collect();
    let fp = HiddenAnswer::FingerprintSet(set);
    assert!(fp.check(&trefoil).unwrap());
    assert!(!fp.check(&solomon).unwrap());
}

#[test]
fn checkpoints_are_json() {
    let c = Checkpoint {
        flow: "knot.default-six-step".into(),
        step: 3,
        predictions: vec![(0, 2, true), (1, 1, false)],
        saved_at_local: 17,
    };
    assert_eq!(c.key(), "lesson/knot.default-six-step");
    let s = c.to_json();
    assert_eq!(
        s,
        r#"{"flow":"knot.default-six-step","step":3,"predictions":[[0,2,true],[1,1,false]],"saved_at_local":17}"#
    );
    assert_eq!(Checkpoint::from_json(&s).unwrap(), c);
}

#[test]
fn fluent_message_ids() {
    assert_eq!(
        message_ids(EN),
        ["flow-title", "step-title", "step-text", "ask", "ex-title", "ex-prompt", "hint-1", "corpus-title"]
    );
    assert_eq!(message_ids("# comment\n  indented = no\nkey=yes\n.attr = no\n"), ["key"]);
}

#[test]
fn messages_must_resolve_in_every_language() {
    let p = edit(|f| {
        f.iter_mut().find(|(p, _)| p == "i18n/hu/edu.ftl").unwrap().1 = HU.replace("ask = Hány?\n", "").into_bytes()
    });
    let issues = pack::validate_pack(&p);
    assert!(issues.iter().any(|i| i.code == "message-unmatched" && i.message.contains("\"ask\"")), "{issues:?}");
    assert_eq!(issues.iter().filter(|i| i.code == "message-missing").count(), 4, "four predictions ask it");
    let p = edit(|f| f.retain(|(p, _)| !p.starts_with("i18n/hu/")));
    assert!(codes(&p).contains(&"language-missing"));
    let p = edit(|f| f.push(("i18n/cy/edu.ftl".into(), b"ask = Sawl?\n".to_vec())));
    let issues = pack::validate_pack(&p);
    assert_eq!(
        issues.iter().map(|i| (i.code, i.severity)).collect::<Vec<_>>(),
        [("language-undeclared", IssueSeverity::Warning)]
    );
}

#[test]
fn lesson_rules() {
    let mut l = lesson();
    l["steps"][0]["design_template"] = json!("acme.missing");
    l["steps"][0]["facts_shown"] = json!(["grid_size", "made_up"]);
    l["steps"][1]["predict"][1]["answer_from"]["pivot"] = json!([2, 2]);
    l["steps"][1]["reveal"][0]["upto"] = json!(9);
    l["steps"][1]["reveal"][1]["id"] = json!("acme.corpus.nothing");
    l["steps"][1]["symmetry"] = json!(["rot4"]);
    let p = edit(|f| set_json(f, "lessons/flow.lesson.json", &l));
    let issues = pack::validate_pack(&p);
    let got: Vec<(&str, &str)> = issues.iter().map(|i| (i.code, i.path.as_str())).collect();
    assert_eq!(
        got,
        [
            ("template-ref", "/steps/0/design_template"),
            ("template-ref", "/steps/0/predict/0/template"),
            ("fact-kind-unknown", "/steps/0/facts_shown/1"),
            ("symmetry-unsupported", "/steps/1/symmetry/0"),
            ("answer-not-computable", "/steps/1/predict/1/answer_from"),
            ("reveal-range", "/steps/1/reveal/0/upto"),
            ("corpus-ref", "/steps/1/reveal/1/id"),
        ]
    );
    assert!(issues.iter().all(|i| i.file == "lessons/flow.lesson.json"));
}

#[test]
fn templates_may_resolve_in_other_packs() {
    let mut l = lesson();
    l["steps"][0]["design_template"] = json!("knot.plait.5x7");
    let p = edit(|f| set_json(f, "lessons/flow.lesson.json", &l));
    assert!(codes(&p).contains(&"template-ref"));
    let bundled = read(&[
        (
            "pack.json".into(),
            br#"{ "format": "knot-pack", "format_version": "1.0.0", "id": "knot.bundled", "name": "", "version": "1",
                  "templates": [ { "file": "p.knot", "id": "knot.plait.5x7" } ] }"#
                .to_vec(),
        ),
        ("p.knot".into(), knot(plait(5, 7), true)),
    ]);
    assert_eq!(pack::validate_pack_with(&p, &[bundled]), vec![]);
}

#[test]
fn exercise_and_corpus_rules() {
    let mut e = exercise();
    e["licence_note"] = json!(" ");
    e["source"]["title"] = json!("");
    e["answer"] = json!({ "kind": "fingerprints", "set": [] });
    let p = edit(|f| set_json(f, "exercises/ex.exercise.json", &e));
    assert_eq!(codes(&p), ["answer-empty", "source-missing", "licence-note-missing"]);

    let mut c = corpus();
    c["citation"]["locator"] = json!("");
    c["image_licence_note"] = json!("");
    c["reconstruction_confidence"] = json!("exact");
    c["date_range"] = json!([900, 700]);
    c["see_also"] = json!([{ "author": "x", "title": "", "year": "", "locator": "" }]);
    let p = edit(|f| set_json(f, "corpus/panel.corpus.json", &c));
    assert_eq!(
        codes(&p),
        ["citation-incomplete", "citation-incomplete", "licence-note-missing", "exact-without-reviewer", "date-range"]
    );
    c = corpus();
    c["reconstruction_confidence"] = json!("exact");
    c["reviewed_by"] = json!("A. Reviewer, 2026-10-26, against the cited plate");
    let p = edit(|f| set_json(f, "corpus/panel.corpus.json", &c));
    assert_eq!(codes(&p), Vec::<&str>::new());
}

#[test]
fn unbuildable_designs_and_unflagged_templates() {
    let p = edit(|f| {
        f.iter_mut().find(|(p, _)| p == "templates/plait-4x6.knot").unwrap().1 = knot(plait(4, 6), false);
        let v = knotwork_format::to_value(&Document::new(plait(3, 4), Style::default())).unwrap();
        let mut v = v;
        v["design"]["source"] = json!({ "kind": "x_future" });
        set_json(f, "corpus/panel.knot", &v);
    });
    let issues = pack::validate_pack(&p);
    let got: Vec<(&str, IssueSeverity)> = issues.iter().map(|i| (i.code, i.severity)).collect();
    assert_eq!(
        got,
        [
            ("template-not-flagged", IssueSeverity::Warning),
            ("answer-not-computable", IssueSeverity::Error), // the step-2 Validity prediction on the corpus Design
            ("design-unbuildable", IssueSeverity::Error),
        ]
    );
}

#[test]
fn bad_item_files_fail_to_read() {
    let mut l = lesson();
    l["steps"][0]["predict"][0]["answer_from"] = json!({ "kind": "nonsense" });
    let mut f = files();
    set_json(&mut f, "lessons/flow.lesson.json", &l);
    let entries: Vec<Entry<'_>> = f.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    assert!(
        matches!(pack::read(&entries), Err(pack::PackError::File { ref path, .. }) if path == "lessons/flow.lesson.json")
    );
    let mut f = files();
    f.retain(|(p, _)| p != "corpus/panel.knot");
    let entries: Vec<Entry<'_>> = f.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    assert_eq!(pack::read(&entries), Err(pack::PackError::Missing { path: "corpus/panel.knot".into() }));
}

#[cfg(feature = "schemars")]
#[test]
fn pack_files_validate_against_their_schemas() {
    use knotwork_format::schema::{PackSchemaKind, pack_schema, validate_against};
    let check = |kind, v: &Value| {
        let issues = validate_against(&pack_schema(kind), v);
        assert!(issues.is_empty(), "{kind:?}: {issues:?}");
    };
    check(PackSchemaKind::Lesson, &lesson());
    check(PackSchemaKind::Exercise, &exercise());
    check(PackSchemaKind::Corpus, &corpus());
    check(
        PackSchemaKind::Manifest,
        &json!({ "format": "knot-pack", "format_version": "1.0.0", "id": "a.b", "name": "", "version": "1", "languages": ["en"] }),
    );
    let mut bad = corpus();
    bad["region"] = json!("atlantis");
    assert!(!validate_against(&pack_schema(PackSchemaKind::Corpus), &bad).is_empty());
}
