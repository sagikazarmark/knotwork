//! Worksheet artifacts.
#![cfg(feature = "pdf")]

mod common;

use common::*;
use knotwork_core::{Design, Knot};
use knotwork_fab::EnglishText;
use knotwork_fab::{
    A11yPreset, CHECK_BAR_MM, CREAM, Error, Face, Level, PT_PER_MM, PageKind, Paper, Param, TextRole, WorksheetAnswer,
    WorksheetLayer, WorksheetLayout, WorksheetPage, WorksheetSpec, WorksheetText, english_counts, worksheet,
    worksheet_layout, worksheet_set, worksheet_set_layout,
};

/// A stand-in second language: English with a marker, so the order of the
/// languages is visible in every string.
struct Marked;

impl WorksheetText for Marked {
    fn title(&self) -> String {
        format!("[cy] {}", EnglishText.title())
    }
    fn answer_key(&self) -> String {
        format!("[cy] {}", EnglishText.answer_key())
    }
    fn name(&self) -> String {
        "[cy] Enw".into()
    }
    fn class(&self) -> String {
        "[cy] Dosbarth".into()
    }
    fn date(&self) -> String {
        "[cy] Dyddiad".into()
    }
    fn prompt(&self, level: Level, target: u32) -> String {
        format!("[cy] {}", EnglishText.prompt(level, target))
    }
    fn level(&self, level: Level) -> String {
        format!("[cy] {}", EnglishText.level(level))
    }
    fn grid_size(&self, cols: u32, rows: u32) -> String {
        EnglishText.grid_size(cols, rows)
    }
    fn check_bar(&self) -> String {
        format!("[cy] {}", EnglishText.check_bar())
    }
    fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String {
        format!("[cy] {}", EnglishText.alt_grid(cols, rows, pitch_mm))
    }
    fn counts(&self, design: &Design, knot: &Knot) -> Vec<String> {
        english_counts(design, knot).into_iter().map(|l| format!("[cy] {l}")).collect()
    }
    fn answer(&self, a: &WorksheetAnswer) -> String {
        format!("[cy] {}", EnglishText.answer(a))
    }
    fn alt_answer(&self, a: &WorksheetAnswer) -> String {
        format!("[cy] {}", EnglishText.alt_answer(a))
    }
}

fn langs() -> Vec<Vec<&'static dyn WorksheetText>> {
    vec![vec![&EnglishText], vec![&Marked], vec![&Marked, &EnglishText]]
}

fn papers() -> [Paper; 2] {
    [Paper::a4(), Paper::preset("letter").unwrap()]
}

fn pupil(l: &WorksheetLayout) -> impl Iterator<Item = &WorksheetPage> {
    l.pages.iter().filter(|p| matches!(p.kind, PageKind::Pupil(_)))
}

#[test]
fn every_level_paper_language_and_answer_key() {
    let design = breaks_5x7();
    let n_breaks = 7usize;
    for level in Level::ALL {
        for paper in papers() {
            for texts in langs() {
                for answer_key in [false, true] {
                    let spec = WorksheetSpec { paper: paper.clone(), answer_key, ..WorksheetSpec::new(5, 7, level) };
                    let l = worksheet_layout(&spec, Some(&design), &texts).unwrap();
                    let ctx = format!("{level:?} {} {} langs key={answer_key}", paper.id, texts.len());
                    assert_eq!(l.pages.len(), 1 + usize::from(answer_key), "{ctx}");
                    for page in &l.pages {
                        // The page is the paper; the check bar is exactly 10 mm.
                        assert_eq!(page.size_mm, paper.size(), "{ctx}");
                        let bar = page.check_bar_mm().unwrap();
                        assert!((bar - CHECK_BAR_MM).abs() < 0.005, "{ctx}: {bar}");
                        assert!((bar * PT_PER_MM - 28.346).abs() < 0.005 * PT_PER_MM, "{ctx}");
                        // Header fields come primary language first.
                        let titles: Vec<usize> = page.texts_of(TextRole::Title).map(|t| t.lang).collect();
                        assert_eq!(titles.first(), Some(&0), "{ctx}");
                        assert!(titles.windows(2).all(|w| w[0] <= w[1]), "{ctx}: {titles:?}");
                        assert_eq!(titles.iter().max().copied().unwrap_or(0) + 1, texts.len(), "{ctx}");
                        let first = page.texts_of(TextRole::Title).next().unwrap();
                        assert!(texts[0].title().starts_with(&first.text), "{ctx}");
                        // Everything stays on the page and inside the margins.
                        for t in &page.texts {
                            assert!(
                                t.at.x >= 15.0 - 1e-9 && t.at.y <= page.size_mm.height - 15.0 + 1e-9,
                                "{ctx}: {t:?}"
                            );
                        }
                    }
                    let p = pupil(&l).next().unwrap();
                    // Dots: (cols+1)(rows+1) + cols·rows at every level.
                    assert_eq!(p.dot_count(), 6 * 8 + 5 * 7, "{ctx}");
                    // Construction only at L2/L3.
                    let cons = p.layer(WorksheetLayer::Construction).count();
                    assert_eq!(cons > 0, level != Level::L1, "{ctx}");
                    // L3 marks round(0.5·#breaks) Breaks.
                    let marks = p.layer(WorksheetLayer::Breaks).count();
                    let want = if level == Level::L3 { (0.5 * n_breaks as f64).round() as usize } else { 0 };
                    assert_eq!(marks, want, "{ctx}");
                    // Name, Class, Date labels in language order, Name first.
                    let fields: Vec<(TextRole, usize)> = p
                        .texts
                        .iter()
                        .filter(|t| matches!(t.role, TextRole::Name | TextRole::Class | TextRole::Date))
                        .map(|t| (t.role, t.lang))
                        .collect();
                    let mut want = Vec::new();
                    for r in [TextRole::Name, TextRole::Class, TextRole::Date] {
                        for k in 0..texts.len() {
                            want.push((r, k));
                        }
                    }
                    assert_eq!(fields, want, "{ctx}");
                    // The grid is at true pitch and inside the field.
                    assert!((p.grid.width() - 50.0).abs() < 1e-9 && (p.grid.height() - 70.0).abs() < 1e-9);
                    assert!(p.field.contains(p.grid.origin()) && p.grid.y1 <= p.field.y1 + 1e-9);
                    // Pupil pages never show the answer.
                    assert_eq!(p.layer(WorksheetLayer::Answer).count(), 0, "{ctx}");
                    assert_eq!(p.texts_of(TextRole::Answer).count(), 0, "{ctx}");
                }
            }
        }
    }
}

#[test]
fn header_text_order_by_language() {
    let spec = WorksheetSpec { answer_key: true, ..WorksheetSpec::new(5, 7, Level::L2) };
    let l = worksheet_layout(&spec, None, &[&Marked, &EnglishText]).unwrap();
    let p = &l.pages[0];
    let header: Vec<(TextRole, usize, String)> = p
        .texts
        .iter()
        .filter(|t| t.layer == WorksheetLayer::Header)
        .map(|t| (t.role, t.lang, t.text.clone()))
        .collect();
    // Title (cy, en), then the fields, then the prompt (cy, en).
    assert_eq!(header[0].0, TextRole::Title);
    assert!(header[0].2.starts_with("[cy]"));
    let en_title = header.iter().position(|h| h.1 == 1).unwrap();
    assert!(header[..en_title].iter().all(|h| h.0 == TextRole::Title && h.1 == 0));
    assert_eq!((header[en_title].0, header[en_title].2.as_str()), (TextRole::Title, EnglishText.title().as_str()));
    let roles: Vec<TextRole> = header.iter().map(|h| h.0).collect();
    let pos = |r| roles.iter().position(|x| *x == r).unwrap();
    assert!(pos(TextRole::Title) < pos(TextRole::Name));
    assert!(pos(TextRole::Date) < pos(TextRole::Prompt));
    let prompts: Vec<usize> = header.iter().filter(|h| h.0 == TextRole::Prompt).map(|h| h.1).collect();
    assert!(prompts.windows(2).all(|w| w[0] <= w[1]) && prompts.contains(&1), "{prompts:?}");
    // The second language is lighter: grey and printed lower.
    let t0 = p.texts_of(TextRole::Title).find(|t| t.lang == 0).unwrap();
    let t1 = p.texts_of(TextRole::Title).find(|t| t.lang == 1).unwrap();
    assert!(t1.at.y > t0.at.y && t1.height_mm < t0.height_mm && t1.colour != t0.colour);
    // The answer key carries the suffix in both languages.
    let k: Vec<String> = l.pages[1].texts_of(TextRole::Title).map(|t| t.text.clone()).collect();
    assert!(k.join(" ").contains("[cy] answer key") && k.join(" ").contains("answer key"), "{k:?}");
}

#[test]
fn answer_key_counts_answer_and_numbers() {
    let design = breaks_5x7();
    let knot = design.weave().unwrap();
    let spec = WorksheetSpec { answer_key: true, ..WorksheetSpec::new(5, 7, Level::L3) };
    let l = worksheet_layout(&spec, Some(&design), &[&EnglishText]).unwrap();
    let key = &l.pages[1];
    assert_eq!(key.kind, PageKind::AnswerKey(Level::L3));
    // The counts block is format_counts, byte for byte.
    let counts: Vec<String> = key.texts_of(TextRole::Counts).map(|t| t.text.clone()).collect();
    assert_eq!(counts, english_counts(&design, &knot));
    // One number per Strand, inside the grid.
    let strands = knot.counts().strands;
    let nums: Vec<&str> = key.texts_of(TextRole::StrandNumber).map(|t| t.text.as_str()).collect();
    let want: Vec<String> = (1..=strands).map(|i| i.to_string()).collect();
    assert_eq!(nums, want.iter().map(String::as_str).collect::<Vec<_>>());
    for t in key.texts_of(TextRole::StrandNumber) {
        assert!(key.grid.inflate(1.0, 1.0).contains(t.at), "{t:?}");
    }
    // The finished knot is drawn; the answer is boxed.
    assert!(key.layer(WorksheetLayer::Answer).count() > 10);
    let ans: Vec<&str> = key.texts_of(TextRole::Answer).map(|t| t.text.as_str()).collect();
    assert!(ans[0].starts_with(&format!("Answer: {strands} strand")), "{ans:?}");
    // L1/L2 answer keys show the plait.
    let spec = WorksheetSpec { answer_key: true, ..WorksheetSpec::new(5, 7, Level::L2) };
    let l = worksheet_layout(&spec, Some(&design), &[&EnglishText]).unwrap();
    let ans: String = l.pages[1].texts_of(TextRole::Answer).map(|t| t.text.clone()).collect::<Vec<_>>().join(" ");
    assert!(ans.contains("1 strand;") && ans.contains("gcd(5,\u{a0}7)\u{a0}=\u{a0}1"), "{ans}");
}

#[test]
fn sets_are_three_or_six_pages_pupils_first() {
    let base = WorksheetSpec::new(4, 6, Level::L1);
    let l = worksheet_set_layout(&base.set(), Some(&breaks_5x7_as(4, 6)), &[&EnglishText]).unwrap();
    assert_eq!(l.pages.len(), 3);
    let with_keys = WorksheetSpec { answer_key: true, ..base };
    let l = worksheet_set_layout(&with_keys.set(), None, &[&EnglishText]).unwrap();
    let kinds: Vec<PageKind> = l.pages.iter().map(|p| p.kind).collect();
    assert_eq!(
        kinds,
        vec![
            PageKind::Pupil(Level::L1),
            PageKind::Pupil(Level::L2),
            PageKind::Pupil(Level::L3),
            PageKind::AnswerKey(Level::L1),
            PageKind::AnswerKey(Level::L2),
            PageKind::AnswerKey(Level::L3),
        ]
    );
    // A plait at L3 has no Breaks to complete: a note says so.
    assert!(l.report.issues.iter().any(|i| i.message_id == "worksheet-l3-no-breaks"));
    let a = worksheet_set(&with_keys.set(), None, &[&EnglishText]).unwrap();
    assert_eq!(a.pages, Some(6));
    assert_eq!(Pdf::load(&a.bytes).page_ids().len(), 6);
}

fn breaks_5x7_as(cols: u32, rows: u32) -> Design {
    let mut d = plait(cols, rows);
    d.set_break(knotwork_core::Pivot::new(2, 1), knotwork_core::Break::Vertical).unwrap();
    d
}

#[test]
fn steps_are_clamped_by_level() {
    let s = |level, steps| WorksheetSpec { steps_shown: steps, ..WorksheetSpec::new(5, 7, level) }.steps();
    assert_eq!((s(Level::L1, 0), s(Level::L1, 8)), (1, 1));
    assert_eq!((s(Level::L2, 0), s(Level::L2, 2), s(Level::L2, 8)), (1, 2, 3));
    assert_eq!((s(Level::L3, 1), s(Level::L3, 8)), (1, 4));
    // More steps draw more construction.
    let count = |steps| {
        let spec = WorksheetSpec { steps_shown: steps, ..WorksheetSpec::new(5, 7, Level::L3) };
        let l = worksheet_layout(&spec, None, &[&EnglishText]).unwrap();
        l.pages[0].layer(WorksheetLayer::Construction).map(|i| i.path.elements().len()).sum::<usize>()
    };
    assert_eq!(count(1), 0);
    assert!(count(2) > 0 && count(3) > count(2) && count(4) > count(3));
}

#[test]
fn oversize_grid_is_refused_with_the_maximum() {
    let spec = WorksheetSpec::new(30, 7, Level::L1);
    let Err(Error::Blocked(r)) = worksheet_layout(&spec, None, &[&EnglishText]) else { panic!("expected Blocked") };
    let i = &r.issues[0];
    assert_eq!(i.message_id, "worksheet-grid-too-large");
    assert_eq!(r.profile, "worksheet");
    // A4 at a 15 mm margin is 180 mm wide: 18 cells at 10 mm.
    assert_eq!(i.params.get("max_cols"), Some(&Param::Int(18)));
    let Some(Param::Int(max_rows)) = i.params.get("max_rows") else { panic!() };
    // The stated maximum fits; one more row does not.
    let fits = WorksheetSpec::new(18, *max_rows as u32, Level::L1);
    assert!(worksheet_layout(&fits, None, &[&EnglishText]).is_ok());
    let over = WorksheetSpec::new(18, *max_rows as u32 + 1, Level::L1);
    assert!(worksheet_layout(&over, None, &[&EnglishText]).is_err());
    // Pitch outside 5..=25 mm.
    for pitch in [4.9, 25.1, f64::NAN] {
        let spec = WorksheetSpec { pitch_mm: pitch, ..WorksheetSpec::new(3, 3, Level::L1) };
        let Err(Error::Blocked(r)) = worksheet_layout(&spec, None, &[&EnglishText]) else { panic!("{pitch}") };
        assert_eq!(r.issues[0].message_id, "worksheet-pitch-range");
    }
}

#[test]
fn dyslexia_changes_only_font_background_and_spacing() {
    let design = breaks_5x7();
    for level in Level::ALL {
        let base = WorksheetSpec { answer_key: true, ..WorksheetSpec::new(5, 7, level) };
        let dys = WorksheetSpec { a11y: A11yPreset::Dyslexia, ..base.clone() };
        let a = worksheet_layout(&base, Some(&design), &[&EnglishText]).unwrap();
        let b = worksheet_layout(&dys, Some(&design), &[&EnglishText]).unwrap();
        assert_eq!(a.pages.len(), b.pages.len());
        for (pa, pb) in a.pages.iter().zip(&b.pages) {
            // Same words in the same order, roles and languages, same sizes.
            let words = |p: &WorksheetPage| -> Vec<(TextRole, usize, String, u64)> {
                p.texts.iter().map(|t| (t.role, t.lang, t.text.clone(), (t.height_mm * 1000.0) as u64)).collect()
            };
            // Wrapping may split lines differently; compare the joined text per role.
            let joined = |p: &WorksheetPage| -> Vec<(TextRole, usize, String)> {
                let mut out: Vec<(TextRole, usize, String)> = Vec::new();
                for (r, l, s, _) in words(p) {
                    match out.last_mut() {
                        Some((r0, l0, acc)) if *r0 == r && *l0 == l => {
                            acc.push(' ');
                            acc.push_str(&s);
                        }
                        _ => out.push((r, l, s)),
                    }
                }
                out
            };
            assert_eq!(joined(pa), joined(pb));
            let sizes = |p: &WorksheetPage| -> Vec<u64> { words(p).into_iter().map(|w| w.3).collect() };
            let (sa, sb) = (sizes(pa), sizes(pb));
            assert_eq!(sa.iter().min(), sb.iter().min(), "body text keeps its size");
            assert!(
                pb.texts.iter().filter(|t| t.role == TextRole::Prompt).all(|t| t.height_mm * 72.0 / 25.4 / 0.7 >= 12.0)
            );
            // The font, the background and the spacing change.
            assert!(pa.texts.iter().all(|t| t.face == Face::Sans));
            assert!(pb.texts.iter().all(|t| t.face == Face::Readable));
            assert_eq!((pa.background, pb.background), (knotwork_geom::Rgba::WHITE, CREAM));
            assert!(pb.line_spacing > pa.line_spacing);
            assert_eq!(pa.layer(WorksheetLayer::Background).count(), 0);
            assert_eq!(pb.layer(WorksheetLayer::Background).count(), 1);
            // The drawing is the same, at the same true scale (the grid may sit
            // elsewhere because the header grew).
            assert_eq!(pa.grid.size(), pb.grid.size());
            for layer in [WorksheetLayer::Dots, WorksheetLayer::Construction, WorksheetLayer::Breaks] {
                let rel = |p: &WorksheetPage| -> Vec<(i64, i64)> {
                    p.layer(layer)
                        .flat_map(|i| i.path.elements().to_vec())
                        .filter_map(|e| e.end_point())
                        .map(|q| (((q.x - p.grid.x0) * 1e3).round() as i64, ((q.y - p.grid.y0) * 1e3).round() as i64))
                        .collect()
                };
                assert_eq!(rel(pa), rel(pb), "{layer:?}");
            }
            // Text is still left-aligned at the margin.
            let left = |p: &WorksheetPage| {
                p.texts
                    .iter()
                    .filter(|t| t.layer == WorksheetLayer::Header)
                    .map(|t| t.at.x)
                    .fold(f64::INFINITY, f64::min)
            };
            assert_eq!(left(pa), left(pb));
        }
    }
}

#[test]
fn pdf_pages_media_box_and_check_bar() {
    for (paper, size) in [(Paper::a4(), (595.276, 841.890)), (Paper::preset("letter").unwrap(), (612.0, 792.0))] {
        let spec = WorksheetSpec { paper, answer_key: true, ..WorksheetSpec::new(5, 7, Level::L2) };
        let a = worksheet(&spec, None, &[&EnglishText]).unwrap();
        assert_eq!(a.pages, Some(2));
        assert_eq!(a.report.profile, "worksheet");
        assert_eq!(a.report.purpose, knotwork_fab::Purpose::Print);
        let pdf = Pdf::load(&a.bytes);
        for page in 0..2 {
            let mb = pdf.media_box(page);
            assert!((mb[2] - size.0).abs() < 1e-2 && (mb[3] - size.1).abs() < 1e-2, "{mb:?}");
            // Exactly one horizontal 28.346 pt line: the check bar.
            let lines = device_lines(&pdf.ops(page));
            let bar = CHECK_BAR_MM * PT_PER_MM;
            let n = lines
                .iter()
                .filter(|(p, q)| (p.1 - q.1).abs() < 1e-3 && ((q.0 - p.0).abs() - bar).abs() < 0.005 * PT_PER_MM);
            assert_eq!(n.count(), 1, "page {page}");
        }
        // No text objects, no fonts: everything is paths.
        let ops = pdf.ops(0);
        assert!(!ops.iter().any(|o| o.operator == "BT" || o.operator == "Tj"));
    }
}

#[test]
fn deterministic() {
    let design = breaks_5x7();
    let spec = WorksheetSpec { answer_key: true, a11y: A11yPreset::Dyslexia, ..WorksheetSpec::new(5, 7, Level::L3) };
    let a = worksheet(&spec, Some(&design), &[&Marked, &EnglishText]).unwrap();
    let b = worksheet(&spec, Some(&design), &[&Marked, &EnglishText]).unwrap();
    assert_eq!(a.bytes, b.bytes);
    let s1 = worksheet_set(&spec.set(), Some(&design), &[&EnglishText]).unwrap();
    let s2 = worksheet_set(&spec.set(), Some(&design), &[&EnglishText]).unwrap();
    assert_eq!(s1.bytes, s2.bytes);
}

#[test]
fn masks_drop_dots_and_non_grid_designs_are_refused() {
    let mut d = plait(4, 4);
    d.set_mask(knotwork_core::Cell::new(0, 0), true).unwrap();
    let spec = WorksheetSpec::new(4, 4, Level::L2);
    let l = worksheet_layout(&spec, Some(&d), &[&EnglishText]).unwrap();
    // The masked corner cell loses its centre and its outer corner dot.
    assert_eq!(l.pages[0].dot_count(), 5 * 5 + 16 - 2);
    // Half-integer rows are not supported yet.
    let half = Design::grid(knotwork_core::GridSource::with_rows(3, knotwork_core::Half::half_more(2)));
    let Err(Error::Blocked(r)) = worksheet_layout(&spec, Some(&half), &[&EnglishText]) else { panic!() };
    assert_eq!(r.issues[0].message_id, "worksheet-unsupported-source");
}

// ── Embedded typeface ─────────────────────────────────────────

mod embedded {
    use std::sync::Arc;

    use super::*;
    use knotwork_fab::{EmbeddedFont, TextMetrics, TextRole, Typeface};

    fn next() -> Typeface {
        let bytes = Arc::new(knotwork_fonts::ATKINSON_HYPERLEGIBLE_NEXT.to_vec());
        Typeface::Embedded(Arc::new(EmbeddedFont::parse(bytes).expect("skrifa reads the font")))
    }

    /// English that declares its language tag.
    struct Tagged;

    impl WorksheetText for Tagged {
        fn title(&self) -> String {
            EnglishText.title()
        }
        fn answer_key(&self) -> String {
            EnglishText.answer_key()
        }
        fn name(&self) -> String {
            EnglishText.name()
        }
        fn class(&self) -> String {
            EnglishText.class()
        }
        fn date(&self) -> String {
            EnglishText.date()
        }
        fn prompt(&self, level: Level, target: u32) -> String {
            EnglishText.prompt(level, target)
        }
        fn level(&self, level: Level) -> String {
            EnglishText.level(level)
        }
        fn grid_size(&self, cols: u32, rows: u32) -> String {
            EnglishText.grid_size(cols, rows)
        }
        fn check_bar(&self) -> String {
            // A character neither face has (→), beside Welsh letters the
            // 2020 face lacked.
            "10 mm → tŷ dŵr".into()
        }
        fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String {
            EnglishText.alt_grid(cols, rows, pitch_mm)
        }
        fn counts(&self, design: &Design, knot: &Knot) -> Vec<String> {
            EnglishText.counts(design, knot)
        }
        fn answer(&self, a: &WorksheetAnswer) -> String {
            EnglishText.answer(a)
        }
        fn alt_answer(&self, a: &WorksheetAnswer) -> String {
            EnglishText.alt_answer(a)
        }
        fn lang(&self) -> Option<String> {
            Some("en-GB".into())
        }
    }

    /// Every stream object's decoded bytes.
    fn streams(pdf: &Pdf) -> Vec<Vec<u8>> {
        pdf.doc
            .objects
            .values()
            .filter_map(|o| o.as_stream().ok())
            .map(|s| s.decompressed_content().unwrap_or_else(|_| s.content.clone()))
            .collect()
    }

    /// Decoded sizes of the embedded font programs (`/FontFile2` of every
    /// font descriptor).
    fn font_files(pdf: &Pdf) -> Vec<usize> {
        let mut out = Vec::new();
        for o in pdf.doc.objects.values() {
            let Ok(d) = o.as_dict() else { continue };
            if d.get(b"Type").ok().and_then(|t| t.as_name().ok()) != Some(&b"FontDescriptor"[..]) {
                continue;
            }
            let file = d.get(b"FontFile2").or_else(|_| d.get(b"FontFile3")).expect("an embedded program");
            let s = pdf.doc.get_object(file.as_reference().unwrap()).unwrap().as_stream().unwrap();
            out.push(s.decompressed_content().unwrap_or_else(|_| s.content.clone()).len());
        }
        out
    }

    #[test]
    fn sets_text_as_pdf_text_in_a_subsetted_font() {
        let design = breaks_5x7();
        let spec = WorksheetSpec {
            answer_key: true,
            a11y: A11yPreset::Dyslexia,
            typeface: next(),
            ..WorksheetSpec::new(5, 7, Level::L3)
        };
        let art = worksheet(&spec, Some(&design), &[&Tagged, &Marked]).unwrap();
        assert_eq!(art.bytes, worksheet(&spec, Some(&design), &[&Tagged, &Marked]).unwrap().bytes, "deterministic");
        assert!(!art.notes.iter().any(|n| n == "fab-note-stroke-text"), "{:?}", art.notes);
        let pdf = Pdf::load(&art.bytes);
        // Text objects on every page: a lone glyph is `Tj`, a run `TJ`.
        for page in 0..pdf.page_ids().len() {
            let ops = pdf.ops(page);
            assert!(ops.iter().any(|o| o.operator == "BT"), "page {page} has text objects");
            assert!(ops.iter().any(|o| o.operator == "TJ" || o.operator == "Tj"), "page {page} shows glyphs");
        }
        // Two embedded subsets (regular and the second language's Light),
        // each smaller than the whole file.
        let files = font_files(&pdf);
        assert_eq!(files.len(), 2, "regular and light");
        assert!(files.iter().all(|n| *n > 1000 && *n < knotwork_fonts::ATKINSON_HYPERLEGIBLE_NEXT.len()), "{files:?}");
        // ToUnicode gives the strings back (the Welsh letters included).
        let all: Vec<u8> = streams(&pdf).concat();
        let text = String::from_utf8_lossy(&all);
        assert!(text.contains("beginbfchar") || text.contains("beginbfrange"), "a ToUnicode CMap");
        assert!(text.contains("0175") && text.contains("0177"), "ŵ and ŷ are mapped: {}", &text[..0]);
        // /Lang from the primary language.
        let catalog = pdf.doc.catalog().unwrap();
        assert_eq!(catalog.get(b"Lang").ok().and_then(|l| l.as_str().ok()), Some(&b"en-GB"[..]));
        // The character neither face has is warned about, once, by code point.
        let warn: Vec<_> = art.report.issues.iter().filter(|i| i.message_id == "fab-warn-glyph-missing").collect();
        assert_eq!(warn.len(), 1, "{:?}", art.report.issues);
        assert_eq!(warn[0].params.get("codepoint"), Some(&Param::Text("U+2192".into())));
    }

    #[test]
    fn layout_measures_with_the_face_and_keeps_strand_numbers_as_strokes() {
        let design = breaks_5x7();
        let embedded = WorksheetSpec { answer_key: true, typeface: next(), ..WorksheetSpec::new(5, 7, Level::L3) };
        let stroke = WorksheetSpec { typeface: Typeface::Stroke, ..embedded.clone() };
        let e = worksheet_layout(&embedded, Some(&design), &[&EnglishText]).unwrap();
        let s = worksheet_layout(&stroke, Some(&design), &[&EnglishText]).unwrap();
        assert_eq!(e.typeface, embedded.typeface);
        assert!(s.report.notes.iter().any(|n| n == "fab-note-stroke-text"));
        assert!(!e.report.notes.iter().any(|n| n == "fab-note-stroke-text"));
        let (ep, sp) = (&e.pages[0], &s.pages[0]);
        // The same words per role (the proportional face wraps them
        // differently), every run set as text and measured by the face.
        let words =
            |p: &WorksheetPage, r: TextRole| p.texts_of(r).map(|t| t.text.clone()).collect::<Vec<_>>().join(" ");
        for r in [TextRole::Title, TextRole::Name, TextRole::Prompt, TextRole::Level, TextRole::Alt, TextRole::CheckBar]
        {
            assert_eq!(words(ep, r), words(sp, r), "{r:?}");
        }
        assert!(ep.texts.iter().all(|t| t.text_object && t.width_mm > 0.0));
        assert!(sp.texts.iter().all(|t| !t.text_object));
        // No text strokes on the embedded page (its header has the rules only);
        // the Strand numbers of the answer key stay stroke glyphs (part of the
        // drawing).
        assert!(ep.layer(WorksheetLayer::Header).count() < sp.layer(WorksheetLayer::Header).count());
        let key = &e.pages[1];
        let numbers: Vec<_> = key.texts_of(TextRole::StrandNumber).collect();
        assert!(!numbers.is_empty() && numbers.iter().all(|n| !n.text_object));
        // The congruence sign of L3 is the one fallback: present, no warning.
        assert!(ep.texts_of(TextRole::Prompt).any(|t| t.text.contains('≡')));
        assert!(ep.glyphs_missing.is_empty(), "{:?}", ep.glyphs_missing);
    }

    /// A stub face: every character 0.6 em wide, cap height 0.7, no light weight.
    struct Stub;

    impl TextMetrics for Stub {
        fn glyph(&self, c: char) -> Option<u32> {
            (c != '≡').then_some(u32::from(c))
        }
        fn advance_em(&self, _: char, _: bool) -> f64 {
            0.6
        }
        fn cap_height_em(&self) -> f64 {
            0.7
        }
        fn has_light(&self) -> bool {
            false
        }
    }

    #[test]
    fn the_layout_needs_no_font_file() {
        let face = EmbeddedFont::with_metrics(Arc::new(Vec::new()), Arc::new(Stub));
        let spec =
            WorksheetSpec { typeface: Typeface::Embedded(Arc::new(face)), ..WorksheetSpec::new(5, 7, Level::L1) };
        let l = worksheet_layout(&spec, None, &[&EnglishText]).unwrap();
        let title = l.pages[0].texts_of(TextRole::Title).next().unwrap();
        // 0.6 em per character at em = h / 0.7.
        let n = title.text.chars().count() as f64;
        assert!((title.width_mm - n * 0.6 * title.height_mm / 0.7).abs() < 1e-9, "{}", title.width_mm);
    }
}
