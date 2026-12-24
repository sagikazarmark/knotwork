//! The default Pattern pack `packs/knotwork-default/`: it validates clean,
//! round-trips byte for byte, its flow
//! answers are golden, its corpus is cited and licensed, and its Allen Templates
//! match the frozen fixtures.

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_core::{Break, Design, EdgeState, Pivot, Validity};
use knotwork_format::pack::{
    self, AnswerSource, AnswerValue, Confidence, CorpusRegion, Entry, HiddenAnswer, PatternPack, ValidityKind,
};
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/knotwork-default")
}

fn files() -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().unwrap().to_string_lossy().starts_with('.') {
                continue;
            }
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
                out.push((rel, fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(&root(), &root(), &mut out);
    out.sort();
    out
}

fn default_pack() -> PatternPack {
    let files = files();
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    pack::read(&entries).unwrap()
}

#[test]
fn validates_clean_and_has_no_images() {
    let p = default_pack();
    assert_eq!(p.id(), "knot.default");
    assert_eq!(p.manifest.licence.as_deref(), Some("CC0-1.0"));
    assert_eq!(p.languages(), ["en", "cy", "de", "es", "fr", "hu", "it"]);
    assert_eq!(pack::validate_pack(&p), vec![]);
    assert_eq!(p.extras, Vec::<String>::new());
    for (path, _) in files() {
        let lower = path.to_ascii_lowercase();
        assert!(
            ![".png", ".jpg", ".jpeg", ".gif", ".webp", ".tif", ".svg", ".pdf"].iter().any(|x| lower.ends_with(x)),
            "{path}: the default pack ships no images"
        );
    }
    assert_eq!((p.templates.len(), p.lessons.len(), p.exercises.len(), p.corpus.len()), (12, 1, 7, 5));
}

#[test]
fn write_reproduces_the_files_byte_for_byte() {
    let p = default_pack();
    let on_disk = files();
    let written = pack::write(&p).unwrap();
    assert_eq!(written.len(), on_disk.len());
    for (path, bytes) in &written {
        let (_, disk) = on_disk.iter().find(|(p, _)| p == path).unwrap_or_else(|| panic!("{path} is not on disk"));
        assert!(bytes == disk, "{path} differs from its canonical form; regenerate with gen_default_pack");
    }
}

#[test]
fn six_step_flow_answers_are_golden() {
    let p = default_pack();
    let flow = p.lesson("knot.default-six-step").unwrap();
    assert_eq!(flow.steps.len(), 6);
    let mut answers = Vec::new();
    for s in &flow.steps {
        for q in &s.predict {
            let doc = p.design_for(q.template.as_deref().unwrap_or(&s.design_template)).unwrap();
            answers.push(q.answer_from.compute(&doc.design).unwrap());
        }
    }
    use AnswerValue::Count;
    assert_eq!(
        answers,
        [
            Count(2),                                         // 1: 4 × 6 → gcd 2
            Count(1),                                         // 2: gcd(5, 7)
            Count(3),                                         // 2: 6 × 9 → 3
            Count(-1),                                        // 3: the Break joins two Strands
            AnswerValue::Validity(ValidityKind::Alternating), // 4: the mirror image still alternates
            Count(2),                                         // 5: before the pupil's edits
        ]
    );
    assert!(matches!(flow.steps[2].predict[0].answer_from, AnswerSource::BreakDelta { pivot: [3, 2], .. }));
    assert_eq!(flow.steps[5].design_template, "corpus:knot.corpus.lindisfarne-f26v-panel-1");
    assert!(flow.steps.iter().all(|s| s.checkpoint && s.locked));
}

#[test]
fn corpus_entries_are_cited_licensed_and_woven() {
    let p = default_pack();
    let regions: Vec<CorpusRegion> = p.corpus.iter().map(|c| c.entry.region).collect();
    assert_eq!(
        regions.iter().filter(|r| **r == CorpusRegion::Pictish).count(),
        3,
        "Aberlemno, Nigg, Hilton of Cadboll"
    );
    for c in &p.corpus {
        let e = &c.entry;
        assert!(e.citation.is_complete(), "{}", e.id);
        assert!(e.image_licence_note.contains("No image"), "{}", e.id);
        assert!(!e.reconstruction_notes.trim().is_empty(), "{}", e.id);
        assert!(
            e.reconstruction_confidence != Confidence::Exact || e.reviewed_by.is_some(),
            "{}: Exact needs a reviewer",
            e.id
        );
        assert_eq!(e.reconstruction_confidence, Confidence::Schematic, "{}: nothing is reviewed yet", e.id);
        assert!(e.reconstruction_notes.starts_with("Schematic"), "{}", e.id);
        let knot = c.document.design().unwrap().weave().unwrap();
        let govan = e.id == "knot.corpus.govan-stones-panel";
        assert_eq!(
            matches!(knot.validity(), Validity::NonAlternating { .. }),
            govan,
            "{}: only the Govan panel is Non-alternating ({:?})",
            e.id,
            knot.validity()
        );
        if !govan {
            assert_eq!(*knot.validity(), Validity::Alternating, "{}", e.id);
        }
    }
}

#[test]
fn allen_templates_load_with_repeat_and_frozen_counts() {
    let p = default_pack();
    for n in 1..=8 {
        let t = p.template(&format!("knot.allen.{n}")).unwrap();
        assert!(t.entry.repeat.is_some(), "allen-{n} has a repeat");
        assert_eq!(t.entry.unverified, ![3, 6].contains(&n), "allen-{n}: only Nos. 3 and 6 are verified");
        let g = t.document.design.as_grid().unwrap();
        assert_eq!(g.rows.is_integer(), n > 2, "Nos. 1–2 on 1½-row strips");
        assert!(t.document.meta.citation.as_deref().unwrap().contains("Allen"));
        let knot = t.document.design().unwrap().weave().unwrap();
        assert_eq!(*knot.validity(), Validity::Alternating, "allen-{n}");
    }
    // Golden counts, frozen for Nos. 3 and 6 only: equal to the fixtures.
    for (n, strands, crossings) in [(3, 2, 30), (6, 1, 21)] {
        let t = p.template(&format!("knot.allen.{n}")).unwrap();
        let c = t.document.design.weave().unwrap().counts().clone();
        assert_eq!((c.strands, c.crossings), (strands, crossings), "allen-{n}");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/spec/fixtures/1.0.0/allen-{n}"));
        let fx = knotwork_format::parse(&fs::read(dir.join("fixture.knot")).unwrap()).unwrap().document;
        assert_eq!(fx.design, t.document.design, "allen-{n}: the fixture is the Template's Design");
        let expect: Value = serde_json::from_slice(&fs::read(dir.join("fixture.expect.json")).unwrap()).unwrap();
        assert_eq!(expect["strands"], strands);
        assert_eq!(expect["crossings"], crossings);
    }
}

#[test]
fn exercises_accept_their_solutions() {
    let p = default_pack();
    let ex = |id: &str| p.exercise(&format!("knot.exercise.{id}")).unwrap();
    // Counting exercises: the answer is the starting Design's own count.
    for id in ["strings-12x9", "strings-4x5", "strings-triangle-3", "graph-crossings"] {
        let e = ex(id);
        assert!(e.answer.check(&e.design.design).unwrap(), "{id}");
    }
    assert_eq!(ex("strings-12x9").answer, HiddenAnswer::StrandCount(3));
    assert_eq!(ex("strings-triangle-3").answer, HiddenAnswer::StrandCount(2));
    // The trefoil: contracting the top edge passes; deleting it (one Strand, three
    // nugatory Crossings) does not. Fingerprints follow the Crossings' edges, so
    // the prompt names the edge: contracting another side gives a
    // trefoil on other Crossings and is not accepted.
    let e = ex("trefoil-from-square");
    assert!(!e.answer.check(&e.design.design).unwrap());
    let knotwork_core::Source::Free(free) = e.design.design.source.clone() else { panic!("a Free graph") };
    let top = *free.edges.keys().next().unwrap();
    assert_eq!(free.vertices[&free.edges[&top].a].pos[1], 0.0);
    assert_eq!(free.vertices[&free.edges[&top].b].pos[1], 0.0);
    for id in free.edges.keys() {
        for state in [EdgeState::WallAlong, EdgeState::WallAcross] {
            let mut g = free.clone();
            g.edges.get_mut(id).unwrap().state = state;
            let ok = *id == top && state == EdgeState::WallAlong;
            assert_eq!(e.answer.check(&Design::free(g)).unwrap(), ok, "{state:?} on {id:?}");
        }
    }
    // Tailor the count: three Breaks joining different Strands reach one.
    let e = ex("tailor-4x4");
    let mut d = e.design.design.clone();
    assert!(!e.answer.check(&d).unwrap());
    for x in [1, 3, 5] {
        d.set_break(Pivot::new(x, 2), Break::Horizontal).unwrap();
    }
    assert_eq!(d.weave().unwrap().counts().strands, 1);
    assert!(e.answer.check(&d).unwrap());
    // Copy Allen's No. 6 onto the 9 × 2 plait.
    let e = ex("copy-allen-6");
    let mut d = e.design.design.clone();
    assert!(!e.answer.check(&d).unwrap());
    for x in [3, 7, 11, 15] {
        d.set_break(Pivot::new(x, 2), Break::Horizontal).unwrap();
    }
    assert!(e.answer.check(&d).unwrap());
    for e in &p.exercises {
        assert!(e.exercise.licence_note.contains("CC0-1.0"), "{}", e.exercise.id);
        assert!(!e.exercise.hint_ids.is_empty(), "{}", e.exercise.id);
    }
}

#[cfg(feature = "schemars")]
#[test]
fn every_json_file_matches_its_schema() {
    use knotwork_format::schema::{PackSchemaKind, pack_schema, validate_against, validate_against_schema};
    for (path, bytes) in files() {
        let kind = if path == "pack.json" {
            Some(PackSchemaKind::Manifest)
        } else if path.ends_with(".lesson.json") {
            Some(PackSchemaKind::Lesson)
        } else if path.ends_with(".exercise.json") {
            Some(PackSchemaKind::Exercise)
        } else if path.ends_with(".corpus.json") {
            Some(PackSchemaKind::Corpus)
        } else {
            None
        };
        let v: Value = match kind {
            Some(_) | None if path.ends_with(".json") || path.ends_with(".knot") => {
                serde_json::from_slice(&bytes).unwrap()
            }
            _ => continue,
        };
        let issues = match kind {
            Some(k) => validate_against(&pack_schema(k), &v),
            None => validate_against_schema(&v),
        };
        assert!(issues.is_empty(), "{path}: {issues:?}");
        if kind == Some(PackSchemaKind::Exercise) {
            assert!(validate_against_schema(&v["design"]).is_empty(), "{path}: embedded Document");
        }
    }
}

#[test]
fn every_language_carries_every_message_and_corpus_titles_have_welsh() {
    // The seven declared languages carry the same message ids, and
    // every corpus title resolves in `cy` (a Welsh entry's `title.cy`
    // is its primary title in a Welsh UI; there are no Welsh entries yet, so
    // this holds for all of them).
    let p = default_pack();
    let ids = |lang: &str| -> std::collections::BTreeSet<String> {
        p.messages.iter().filter(|m| m.lang == lang).flat_map(|m| pack::message_ids(&m.source)).collect()
    };
    let en = ids("en");
    assert!(en.len() > 60, "{} ids", en.len());
    for lang in p.languages() {
        assert_eq!(ids(&lang), en, "{lang}: message ids differ from en");
    }
    let cy = ids("cy");
    for c in &p.corpus {
        assert!(cy.contains(&c.entry.title_id), "{} has no cy title", c.entry.id);
        if c.entry.region == CorpusRegion::Welsh {
            assert!(cy.contains(&c.entry.title_id), "Welsh entry {} needs title.cy", c.entry.id);
        }
    }
}
