//! Regenerates the default Pattern pack `packs/knotwork-default/`
//! from code, so its Documents and JSON files stay canonical:
//!
//! ```text
//! cargo run -p knotwork-format --example gen_default_pack
//! ```
//!
//! Written: `pack.json`, `templates/*.knot`, `lessons/*.lesson.json`,
//! `exercises/*.exercise.json`, `corpus/*.corpus.json` and `corpus/*.knot`.
//! Hand-written and left alone: `README.md`, `LICENSE`, `i18n/<lang>/*.ftl`.
//! No images: thumbnails are regenerated on demand by `knotwork pack thumbs`.

#[path = "shared/allen.rs"]
mod allen;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use knotwork_core::{
    Break, Cell, Design, EdgeRef, EdgeState, FreeSource, GridSource, LatticeSource, Pivot, PolarSource,
};
use knotwork_format::pack::{
    AnswerSource, BreakName, Citation, Confidence, CorpusEntry, CorpusRegion, ExerciseTemplate, FileEntryDto,
    HiddenAnswer, I18nEntryDto, LessonFlow, LessonStep, LessonSymmetry, ObjectKind, PackCorpus, PackExercise,
    PackLesson, PackManifestDto, PackTemplate, PatternPack, Prediction, RevealKind, TemplateEntryDto,
};
use knotwork_format::{Document, dto::Map};
use knotwork_geom::Style;

const LICENCE: &str = "CC0-1.0";
/// Declared languages (cy, de, es, fr, it are machine-assisted drafts, see
/// `apps/studio/locales/STATUS.md`).
const LANGS: [&str; 7] = ["en", "cy", "de", "es", "fr", "hu", "it"];
const FTL: [&str; 4] = ["template", "lesson", "exercise", "corpus"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/knotwork-default")
}

fn s(x: &str) -> String {
    x.to_owned()
}

fn grid(cols: u32, rows: u32, breaks: &[(i32, i32, Break)]) -> GridSource {
    let mut g = GridSource::new(cols, rows);
    for (x, y, b) in breaks {
        g.breaks.insert(Pivot::new(*x, *y), *b);
    }
    g
}

fn doc(design: Design, title: &str, notes: &str, tags: &[&str], template: bool) -> Document {
    let mut d = Document::new(design, Style::default());
    d.meta.title = Some(s(title));
    d.meta.notes = Some(s(notes));
    d.meta.licence = Some(s(LICENCE));
    d.meta.tags = tags.iter().map(|t| s(t)).collect();
    d.meta.template = template;
    d
}

// ───────────────────────────── citations ─────────────────────────────

fn allen_1904(locator: &str) -> Citation {
    Citation {
        author: s("J. Romilly Allen"),
        title: s("Celtic Art in Pagan and Christian Times"),
        year: s("1904"),
        locator: s(locator),
        publisher: Some(s("London: Methuen")),
        url: Some(s("https://archive.org/details/celticartinpag00alle1904")),
        ext: Map::new(),
    }
}

fn ecms(locator: &str) -> Citation {
    Citation {
        author: s("J. Romilly Allen and Joseph Anderson"),
        title: s("The Early Christian Monuments of Scotland"),
        year: s("1903"),
        locator: s(locator),
        publisher: Some(s("Edinburgh: Society of Antiquaries of Scotland")),
        url: None,
        ext: Map::new(),
    }
}

fn mercat(locator: &str, url: &str) -> Citation {
    Citation {
        author: s("Christian Mercat"),
        title: s("Celtic Knotwork: the ultimate tutorial"),
        year: s("undated (read 2026-10-24)"),
        locator: s(locator),
        publisher: Some(s("entrelacs.net")),
        url: Some(s(url)),
        ext: Map::new(),
    }
}

fn bain_1951(locator: &str) -> Citation {
    Citation {
        author: s("George Bain"),
        title: s("Celtic Art: The Methods of Construction"),
        year: s("1951"),
        locator: s(locator),
        publisher: Some(s("Glasgow: William MacLellan; reprinted New York: Dover, 1973")),
        url: None,
        ext: Map::new(),
    }
}

// ───────────────────────────── Templates ─────────────────────────────

const PLAITS: [(u32, u32); 4] = [(4, 6), (5, 7), (6, 9), (6, 6)];

fn templates() -> Vec<PackTemplate> {
    let mut out = Vec::new();
    for (c, r) in PLAITS {
        let g = knotwork_core::gcd(u64::from(c), u64::from(r));
        let name = format!("plait-{c}x{r}");
        let notes = format!(
            "An unbroken {c} × {r} plait: gcd({c}, {r}) = {g}, so {g} Strand(s). Used by the default lesson flow."
        );
        out.push(PackTemplate {
            id: format!("knot.plait.{c}x{r}"),
            entry: TemplateEntryDto {
                file: format!("templates/{name}.knot"),
                id: Some(format!("knot.plait.{c}x{r}")),
                title_id: Some(format!("template-{name}")),
                description_id: Some(format!("template-{name}-desc")),
                category: Some(s("plait")),
                tags: vec![s("lesson")],
                ..TemplateEntryDto::default()
            },
            document: doc(Design::grid(GridSource::new(c, r)), &format!("Plait {c}×{r}"), &notes, &["plait"], true),
        });
    }
    for n in 1..=8 {
        let a = allen::allen(n);
        let mut d = doc(a.design.clone(), &format!("Allen's knot No. {n}"), a.notes, &["border", "allen"], true);
        d.meta.citation = Some(allen::citation(&a));
        out.push(PackTemplate {
            id: format!("knot.allen.{n}"),
            entry: TemplateEntryDto {
                file: format!("templates/allen-{n}.knot"),
                id: Some(format!("knot.allen.{n}")),
                title_id: Some(format!("template-allen-{n}")),
                description_id: Some(format!("template-allen-{n}-desc")),
                category: Some(s("border")),
                tags: vec![s("allen"), s("elementary-knot")],
                repeat: Some(a.repeat),
                unverified: a.unverified,
                notes: Some(s(if a.unverified {
                    "Break positions read from Allen's figures or assumed; verify against the plates before freezing counts."
                } else {
                    "Recipe from Allen's text; counts frozen as fixtures."
                })),
                ..TemplateEntryDto::default()
            },
            document: d,
        });
    }
    out
}

// ───────────────────────────── lesson flow ─────────────────────────────

const LINDISFARNE: &str = "knot.corpus.lindisfarne-f26v-panel-1";

fn ask(id: &str, answer_from: AnswerSource, template: Option<&str>) -> Prediction {
    Prediction { ask_id: s(id), answer_from, tolerance: 0, template: template.map(s), ext: Map::new() }
}

fn step(n: u32, template: &str) -> LessonStep {
    LessonStep {
        title_id: format!("lesson-six-step-{n}-title"),
        instruction_id: format!("lesson-six-step-{n}-instruction"),
        design_template: s(template),
        locked: true,
        lock_breaks: false,
        symmetry: Vec::new(),
        predict: Vec::new(),
        reveal: Vec::new(),
        facts_shown: Vec::new(),
        checkpoint: true,
        ext: Map::new(),
    }
}

fn facts(f: &[&str]) -> Vec<String> {
    f.iter().map(|x| s(x)).collect()
}

fn six_step() -> LessonFlow {
    LessonFlow {
        id: s("knot.default-six-step"),
        title_id: s("lesson-six-step-title"),
        curriculum_tags: vec![
            s("Mathematics: factors and the greatest common divisor"),
            s("Mathematics: parity and reasoning"),
            s("Art and design: pattern and symmetry"),
            s("History: early medieval Britain and Ireland"),
        ],
        steps: vec![
            LessonStep {
                lock_breaks: true,
                predict: vec![ask("lesson-ask-strands", AnswerSource::StrandCount, None)],
                reveal: vec![RevealKind::ColourStrands],
                facts_shown: facts(&["grid_size", "strand_count_theorem"]),
                ..step(1, "knot.plait.4x6")
            },
            LessonStep {
                lock_breaks: true,
                predict: vec![
                    ask("lesson-ask-gcd", AnswerSource::Gcd { p: 5, q: 7 }, None),
                    ask("lesson-ask-strands-6x9", AnswerSource::StrandCount, Some("knot.plait.6x9")),
                ],
                reveal: vec![RevealKind::ShowFacts],
                facts_shown: facts(&["strand_count_theorem", "crossing_count"]),
                ..step(2, "knot.plait.5x7")
            },
            LessonStep {
                predict: vec![ask(
                    "lesson-ask-break-delta",
                    AnswerSource::BreakDelta { pivot: [3, 2], to: BreakName::Horizontal },
                    None,
                )],
                reveal: vec![RevealKind::HighlightCrossings, RevealKind::ColourStrands],
                facts_shown: facts(&["break_mapping", "break_effect", "parity"]),
                ..step(3, "knot.plait.4x6")
            },
            LessonStep {
                symmetry: vec![LessonSymmetry::MirrorH],
                predict: vec![ask("lesson-ask-mirror-alternates", AnswerSource::Validity, None)],
                reveal: vec![RevealKind::ShowFacts],
                facts_shown: facts(&["symmetry_statement", "validity_reason"]),
                ..step(4, "knot.plait.6x6")
            },
            LessonStep {
                predict: vec![ask("lesson-ask-strands-after", AnswerSource::StrandCount, None)],
                reveal: vec![RevealKind::ColourStrands],
                facts_shown: facts(&["monolinear_budget", "parity", "strand_count_observed"]),
                ..step(5, "knot.plait.4x6")
            },
            LessonStep {
                lock_breaks: true,
                reveal: vec![
                    RevealKind::AnimateConstruction { upto: 8 },
                    RevealKind::ShowCorpusEntry { id: s(LINDISFARNE) },
                ],
                facts_shown: facts(&["known_knot"]),
                ..step(6, &format!("corpus:{LINDISFARNE}"))
            },
        ],
        ext: Map::new(),
    }
}

// ───────────────────────────── exercises ─────────────────────────────

const MERCAT_NOTE: &str = "Our own exercise, CC0-1.0, inspired by Christian Mercat's tutorial (texts and \
                           drawings GNU FDL). No drawing or text of his is reproduced: the graph is re-encoded as our \
                           own Source. The hints quote his two short mantras with attribution; otherwise the citation \
                           is a courtesy.";

/// The 4-cycle Free graph (Solomon's knot) on a 20 mm square, plus the diagonal when asked.
pub fn square_graph(diagonal: bool) -> FreeSource {
    let mut g = FreeSource::new();
    let v: Vec<_> = [[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]].into_iter().map(|p| g.add_vertex(p)).collect();
    for i in 0..4 {
        g.add_edge(v[i], v[(i + 1) % 4]);
    }
    if diagonal {
        g.add_edge(v[0], v[2]);
    }
    g
}

/// The square graph with one side contracted (Wall-along): the trefoil.
pub fn trefoil_graph() -> FreeSource {
    let mut g = square_graph(false);
    g.edges.values_mut().next().unwrap().state = EdgeState::WallAlong;
    g
}

fn plain(design: Design) -> Document {
    Document::new(design, Style::default())
}

fn exercise(
    id: &str,
    design: Design,
    answer: HiddenAnswer,
    hints: &[&str],
    source: Citation,
    note: &str,
) -> PackExercise {
    PackExercise {
        file: format!("exercises/{id}.exercise.json"),
        exercise: ExerciseTemplate {
            id: format!("knot.exercise.{id}"),
            title_id: format!("exercise-{id}-title"),
            prompt_id: format!("exercise-{id}-prompt"),
            design: plain(design),
            answer,
            hint_ids: hints.iter().map(|h| s(h)).collect(),
            source,
            licence_note: s(note),
            ext: Map::new(),
        },
    }
}

fn exercises() -> Vec<PackExercise> {
    let strings = || mercat("How many strings?", "http://www.entrelacs.net/How-many-strings.html");
    let basics = || mercat("Exercises and Answers", "http://www.entrelacs.net/Exercises.html");
    let trefoil: BTreeSet<_> =
        Design::free(trefoil_graph()).weave().unwrap().strands().iter().map(|s| s.fingerprint).collect();
    let allen6 = allen::allen(6);
    vec![
        exercise(
            "strings-12x9",
            Design::grid(GridSource::new(12, 9)),
            HiddenAnswer::StrandCount(3),
            &["exercise-hint-gcd", "exercise-hint-common-divisor"],
            strings(),
            MERCAT_NOTE,
        ),
        exercise(
            "strings-4x5",
            Design::grid(GridSource::new(4, 5)),
            HiddenAnswer::StrandCount(1),
            &["exercise-hint-gcd"],
            strings(),
            MERCAT_NOTE,
        ),
        exercise(
            "strings-triangle-3",
            Design::lattice(LatticeSource::triangle(3)),
            HiddenAnswer::StrandCount(2),
            &["exercise-hint-triangle"],
            strings(),
            MERCAT_NOTE,
        ),
        exercise(
            "graph-crossings",
            Design::free(square_graph(true)),
            HiddenAnswer::CrossingCount(5),
            &["exercise-hint-one-edge"],
            basics(),
            MERCAT_NOTE,
        ),
        exercise(
            "trefoil-from-square",
            Design::free(square_graph(false)),
            HiddenAnswer::FingerprintSet(trefoil),
            &["exercise-hint-follow-wall", "exercise-hint-wall-along"],
            basics(),
            MERCAT_NOTE,
        ),
        exercise(
            "tailor-4x4",
            Design::grid(GridSource::new(4, 4)),
            HiddenAnswer::StrandCount(1),
            &["exercise-hint-merge", "exercise-hint-budget"],
            mercat("Square motives (forum, 2009)", "http://www.entrelacs.net/Square-motives.html"),
            MERCAT_NOTE,
        ),
        exercise(
            "copy-allen-6",
            Design::grid(GridSource::new(9, 2)),
            HiddenAnswer::Design(Box::new(plain(allen6.design.clone()))),
            &["exercise-hint-mid-row", "exercise-hint-every-second"],
            allen_1904("pp. 265–270 (knot No. 6)"),
            "Our own exercise, CC0-1.0; the recipe is J. Romilly Allen's (1904, public domain).",
        ),
    ]
}

// ───────────────────────────── corpus ─────────────────────────────

const NO_IMAGE: &str = "No image of the object is included in this pack, and none ever will be.";
const OUR_WORK: &str = "The Design is our own schematic work, released under CC0-1.0; it conveys no rights in the \
                        object or in any photograph of it.";

fn corpus_entry(
    slug: &str,
    place: &str,
    region: CorpusRegion,
    date_range: [i32; 2],
    object: ObjectKind,
    citation: Citation,
    see_also: Vec<Citation>,
    where_to_see: &str,
    notes: &str,
    tags: &[&str],
    design: Design,
    title: &str,
) -> PackCorpus {
    let entry = CorpusEntry {
        id: format!("knot.corpus.{slug}"),
        title_id: format!("corpus-{slug}-title"),
        place: s(place),
        region,
        date_range,
        object,
        citation,
        see_also,
        image_licence_note: format!("{NO_IMAGE} {where_to_see} {OUR_WORK}"),
        reconstruction_notes: s(notes),
        reconstruction_confidence: Confidence::Schematic,
        reviewed_by: None,
        design: format!("corpus/{slug}.knot"),
        tags: tags.iter().map(|t| s(t)).collect(),
        ext: Map::new(),
    };
    let document = doc(design, title, notes, tags, false);
    PackCorpus { file: format!("corpus/{slug}.corpus.json"), entry, document }
}

fn corpus() -> Vec<PackCorpus> {
    // Aberlemno: Allen's No. 3 placed vertically on a 4-cord plait (his orientation rule).
    let aberlemno = grid(
        2,
        12,
        &[(2, 3, Break::Vertical), (2, 9, Break::Vertical), (2, 15, Break::Vertical), (2, 21, Break::Vertical)],
    );
    // Hilton of Cadboll: a constant-width frame, the inner 4 × 2 masked.
    let mut hilton = GridSource::new(8, 6);
    for r in 2..4 {
        for c in 2..6 {
            hilton.masks.insert(Cell::new(c, r));
        }
    }
    // Govan: a broken plait with two Flips, so the weave does not alternate.
    let mut govan = Design::grid(grid(6, 4, &[(3, 4, Break::Horizontal), (9, 4, Break::Horizontal)]));
    govan.flips.insert(EdgeRef::Pivot(Pivot::new(6, 3)));
    govan.flips.insert(EdgeRef::Pivot(Pivot::new(6, 5)));
    vec![
        corpus_entry(
            "lindisfarne-f26v-panel-1",
            "Lindisfarne, Northumbria",
            CorpusRegion::Northumbrian,
            [715, 720],
            ObjectKind::ManuscriptFolio {
                shelfmark: s("London, British Library, Cotton MS Nero D IV"),
                folio: s("26v"),
            },
            Citation {
                author: s("Janet Backhouse"),
                title: s("The Lindisfarne Gospels"),
                year: s("1981"),
                locator: s("the cross-carpet page before St Matthew's Gospel, f. 26v"),
                publisher: Some(s("Oxford: Phaidon")),
                url: None,
                ext: Map::new(),
            },
            vec![allen_1904("pp. 257–261 (plaitwork)")],
            "The page can be seen in the British Library's Digitised Manuscripts (Cotton MS Nero D IV, f. 26v) under \
             the Library's own terms.",
            "Schematic: an unbroken 8 × 3 plait (gcd(8, 3) = 1, one Strand) standing for the fine plaitwork panels of \
             the cross-carpet page. It was not traced from the page or a photograph: panel size, proportions and \
             strand count are not the painted ones. Dates as catalogued by the British Library (c. 715–720).",
            &["manuscript", "plait", "lesson"],
            Design::grid(GridSource::new(8, 3)),
            "Lindisfarne Gospels, f. 26v: a plait panel (schematic)",
        ),
        corpus_entry(
            "aberlemno-3-cross-shaft",
            "Aberlemno, Angus",
            CorpusRegion::Pictish,
            [700, 899],
            ObjectKind::Stone {
                catalogue_no: s("Aberlemno 3 (the roadside cross-slab)"),
                location: Some(s("beside the B9134, Aberlemno, Angus")),
            },
            ecms("Part III, the Aberlemno stones (Forfarshire)"),
            vec![allen_1904("pp. 265–273 (knot No. 3 and its orientation rule)")],
            "The stone stands outdoors at Aberlemno; photographs are held in Historic Environment Scotland's Canmore \
             record for the site, and the 1903 corpus figures the slab.",
            "Schematic: a vertical 2 × 12 panel built from Allen's knot No. 3 on a four-cord plait, standing for the \
             interlace on the shaft of the cross. It was not traced from the stone or a photograph; panel size and \
             Break positions are plausible, not the carved ones, and the strand count is unverified. Date range \
             (8th–9th century) is approximate.",
            &["stone", "pictish", "cross-slab"],
            Design::grid(aberlemno),
            "Aberlemno 3 cross-slab: a shaft panel (schematic)",
        ),
        corpus_entry(
            "nigg-cross-slab-boss",
            "Nigg, Easter Ross",
            CorpusRegion::Pictish,
            [750, 850],
            ObjectKind::Stone {
                catalogue_no: s("the Nigg cross-slab"),
                location: Some(s("Nigg Old Church, Easter Ross")),
            },
            ecms("Part III, Nigg (Ross-shire)"),
            vec![Citation {
                author: s("A. Åström and C. Åström"),
                title: s("Circular knotworks consisting of pattern no. 295: a mathematical approach"),
                year: s("2011"),
                locator: s("Journal of Mathematics and the Arts 5(4), pp. 185–197"),
                publisher: None,
                url: Some(s("https://doi.org/10.1080/17513472.2011.631460")),
                ext: Map::new(),
            }],
            "The slab is displayed in Nigg Old Church; the 1903 corpus figures it.",
            "Schematic: a Polar disc of 8 sectors and 2 rings standing for the circular knotwork of the slab's bosses. \
             Åström & Åström analyse those as Allen & Anderson's pattern No. 295; this Design does not reproduce \
             No. 295, and its sector and ring counts are not taken from the stone. Date range approximate.",
            &["stone", "pictish", "cross-slab", "circular"],
            Design::polar(PolarSource::disc(8, 2)),
            "Nigg cross-slab: circular knotwork (schematic)",
        ),
        corpus_entry(
            "hilton-of-cadboll-frame",
            "Hilton of Cadboll, Easter Ross",
            CorpusRegion::Pictish,
            [750, 850],
            ObjectKind::Stone {
                catalogue_no: s("National Museums Scotland X.IB 189"),
                location: Some(s("National Museum of Scotland, Edinburgh")),
            },
            ecms("Part III, Hilton of Cadboll (Ross-shire)"),
            vec![bain_1951("the Pictish cross-slabs")],
            "The slab is in the National Museum of Scotland (X.IB 189); its online collection record carries the \
             museum's photographs under the museum's terms.",
            "Schematic: an 8 × 6 frame two cells wide (the inner 4 × 2 masked) standing for the slab's broad \
             border. The carved border is mostly vine-scroll and its knotwork panels were not traced; this Design \
             shows the frame layout only (Fisher & Mellor's frame: 2·gcd(|8 − 6|, 2) = 4 Strands). Date range \
             approximate.",
            &["stone", "pictish", "frame"],
            Design::grid(hilton),
            "Hilton of Cadboll cross-slab: the frame (schematic)",
        ),
        corpus_entry(
            "govan-stones-panel",
            "Govan, Glasgow",
            CorpusRegion::Scottish,
            [800, 1099],
            ObjectKind::Stone {
                catalogue_no: s("the Govan Stones (stone not identified)"),
                location: Some(s("Govan Old Parish Church, Glasgow")),
            },
            Citation {
                author: s("Rachel Antonsen and Laura Taalman"),
                title: s("Categorizing Celtic Knot Designs"),
                year: s("2021"),
                locator: s("Proceedings of Bridges 2021, pp. 87–94, p. 93 (\"the govan stone pattern\")"),
                publisher: Some(s("Tessellations Publishing")),
                url: Some(s("https://archive.bridgesmathart.org/2021/bridges2021-87.html")),
                ext: Map::new(),
            },
            vec![ecms("Part III, Govan (Lanarkshire)")],
            "The Govan Stones are displayed at Govan Old Parish Church, Glasgow.",
            "Schematic, and a teaching example: Antonsen & Taalman cite \"the govan stone pattern\" as a design whose \
             crossings were chosen so that the weave does not alternate. This 6 × 4 panel shows the idea — two \
             Crossings carry a Flip, so the Validity is Non-alternating — but neither the stone nor the panel was \
             identified, and nothing here is traced from it. Date range (9th–11th century) approximate.",
            &["stone", "scottish", "non-alternating"],
            govan,
            "Govan Stones: a non-alternating panel (schematic)",
        ),
    ]
}

// ───────────────────────────── pack ─────────────────────────────

fn manifest(t: &[PackTemplate], l: &[PackLesson], e: &[PackExercise], c: &[PackCorpus]) -> PackManifestDto {
    let files = |v: Vec<String>| Some(v.into_iter().map(|file| FileEntryDto { file, ext: Map::new() }).collect());
    PackManifestDto {
        format: s(knotwork_format::pack::PACK_FORMAT),
        format_version: s(knotwork_format::pack::PACK_FORMAT_VERSION),
        id: s("knot.default"),
        name: s("Knotwork default pack"),
        version: s("1.0.0"),
        author: Some(s("The Knotwork contributors")),
        licence: Some(s(LICENCE)),
        description: Some(s(
            "The six-step lesson flow, Mercat-style exercises, schematic historical corpus entries with citations, \
             and J. Romilly Allen's eight elementary knots. No images.",
        )),
        homepage: None,
        min_app_version: None,
        content_sha256: None,
        languages: LANGS.iter().map(|l| s(l)).collect(),
        templates: Some(t.iter().map(|t| t.entry.clone()).collect()),
        presets: None,
        lessons: files(l.iter().map(|x| x.file.clone()).collect()),
        exercises: files(e.iter().map(|x| x.file.clone()).collect()),
        corpus: files(c.iter().map(|x| x.file.clone()).collect()),
        heads: None,
        i18n: Some(
            LANGS
                .iter()
                .flat_map(|l| {
                    FTL.iter().map(move |f| I18nEntryDto {
                        lang: s(l),
                        file: format!("i18n/{l}/{f}.ftl"),
                        ext: Map::new(),
                    })
                })
                .collect(),
        ),
        ext: Map::new(),
    }
}

/// The generated part of the default pack.
pub fn default_pack() -> PatternPack {
    let templates = templates();
    let lessons = vec![PackLesson { file: s("lessons/default-six-step.lesson.json"), flow: six_step() }];
    let exercises = exercises();
    let corpus = corpus();
    PatternPack {
        manifest: manifest(&templates, &lessons, &exercises, &corpus),
        templates,
        presets: Vec::new(),
        lessons,
        exercises,
        corpus,
        glyphs: Vec::new(),
        messages: Vec::new(),
        files: Vec::new(),
        extras: Vec::new(),
    }
}

fn main() {
    let dir = root();
    for (path, bytes) in knotwork_format::pack::write(&default_pack()).unwrap() {
        let p = dir.join(&path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, bytes).unwrap();
        println!("wrote packs/knotwork-default/{path}");
    }
}
