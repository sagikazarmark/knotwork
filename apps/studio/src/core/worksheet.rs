//! Worksheets from the app: the dialog's options, the
//! `WorksheetSpec`s they make (one level or the three-level set), and the
//! [`FluentText`] that gives knotwork-fab every header, prompt, footer and
//! answer-key line from the app's Fluent messages in any UI language — the
//! counts block is the Print caption's and the Explain panel's wording. Pure.

use knotwork_core::{Design, Fact, Knot, Theorem};
use knotwork_fab::{A11yPreset, Level, Paper, WorksheetAnswer, WorksheetSpec, WorksheetText};

use super::explain_text::{counts_caption, fact_text, fact_text_print};
use crate::i18n::{Arg, Lang, REVIEWED, num, tf, with_lang};

/// The worksheet text of one UI language, from Fluent (`worksheet-*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FluentText(pub Lang);

impl FluentText {
    fn m(&self, id: &str, args: &[(&str, Arg)]) -> String {
        with_lang(self.0, || tf(id, args))
    }
}

fn level_no(l: Level) -> u8 {
    l.number()
}

impl WorksheetText for FluentText {
    fn title(&self) -> String {
        self.m("worksheet-title", &[])
    }
    fn answer_key(&self) -> String {
        self.m("worksheet-answer-key", &[])
    }
    fn name(&self) -> String {
        self.m("worksheet-name", &[])
    }
    fn class(&self) -> String {
        self.m("worksheet-class", &[])
    }
    fn date(&self) -> String {
        self.m("worksheet-date", &[])
    }
    fn prompt(&self, level: Level, target: u32) -> String {
        match level {
            Level::L1 => self.m("worksheet-prompt-l1", &[]),
            Level::L2 => self.m("worksheet-prompt-l2", &[]),
            Level::L3 => self.m("worksheet-prompt-l3", &[("target", target.into())]),
        }
    }
    fn level(&self, level: Level) -> String {
        self.m("worksheet-level", &[("n", level_no(level).into())])
    }
    fn grid_size(&self, cols: u32, rows: u32) -> String {
        self.m("worksheet-grid-size", &[("cols", cols.into()), ("rows", rows.into())])
    }
    fn check_bar(&self) -> String {
        self.m("worksheet-check-bar", &[])
    }
    fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String {
        let pitch = with_lang(self.0, || num(pitch_mm, 2));
        self.m("worksheet-alt-grid", &[("cols", cols.into()), ("rows", rows.into()), ("pitch", pitch.into())])
    }
    fn counts(&self, design: &Design, knot: &Knot) -> Vec<String> {
        with_lang(self.0, || {
            let mut out = counts_caption(design, knot);
            for f in &knot.explain(design).facts {
                match f {
                    Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, .. } => out.push(fact_text(f)),
                    Fact::Parity { applies: true, breaks, .. } if *breaks > 0 => out.push(fact_text_print(f)),
                    _ => {}
                }
            }
            out
        })
    }
    fn answer(&self, a: &WorksheetAnswer) -> String {
        let strands = with_lang(self.0, || crate::t!("status-strands", n = a.strands));
        match (a.level, a.parity) {
            (Level::L1, _) | (Level::L3, None) => self.m("worksheet-answer", &[("strands", strands.into())]),
            (Level::L2, _) => self.m(
                "worksheet-answer-gcd",
                &[("strands", strands.into()), ("cols", a.cols.into()), ("rows", a.rows.into()), ("gcd", a.gcd.into())],
            ),
            (Level::L3, Some(_)) => self.m(
                "worksheet-answer-parity",
                &[
                    ("strands", strands.into()),
                    ("n", a.strands.into()),
                    ("gcd", a.gcd.into()),
                    ("breaks", a.breaks.into()),
                ],
            ),
        }
    }
    fn alt_answer(&self, a: &WorksheetAnswer) -> String {
        self.m("worksheet-alt-answer", &[("n", a.strands.into())])
    }
    fn lang(&self) -> Option<String> {
        Some(self.0.tag().to_owned())
    }
}

/// The worksheet languages offered (primary first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetLangs {
    /// One language.
    One(Lang),
    /// Two, primary first (both printed).
    Two(Lang, Lang),
}

impl WorksheetLangs {
    /// Every choice, for the dialog: each reviewed language alone, then each paired
    /// with English either way round (`[cy]`, `[cy, en]`, `[en, cy]`).
    pub fn all() -> Vec<WorksheetLangs> {
        let mut out: Vec<WorksheetLangs> = REVIEWED.iter().copied().map(WorksheetLangs::One).collect();
        for l in REVIEWED.iter().copied().filter(|l| *l != Lang::En) {
            out.push(WorksheetLangs::Two(l, Lang::En));
            out.push(WorksheetLangs::Two(Lang::En, l));
        }
        out
    }

    /// `<select>` value.
    pub fn key(self) -> String {
        match self {
            WorksheetLangs::One(l) => l.tag().to_owned(),
            WorksheetLangs::Two(a, b) => {
                let mut s = String::from(a.tag());
                s.push('+');
                s.push_str(b.tag());
                s
            }
        }
    }

    /// Endonyms for the selected worksheet languages.
    pub fn label(self) -> String {
        match self {
            WorksheetLangs::One(l) => l.picker_label(),
            WorksheetLangs::Two(a, b) => {
                let mut s = a.picker_label();
                s.push_str(" + ");
                s.push_str(&b.picker_label());
                s
            }
        }
    }

    /// The texts, primary first.
    pub fn texts(self) -> Vec<FluentText> {
        match self {
            WorksheetLangs::One(l) => vec![FluentText(l)],
            WorksheetLangs::Two(a, b) => vec![FluentText(a), FluentText(b)],
        }
    }
}

/// What the Worksheet dialog sets.
#[derive(Clone, Debug, PartialEq)]
pub struct WorksheetOptions {
    /// The level (one sheet) — ignored for a set.
    pub level: Level,
    /// Bain steps pre-drawn (clamped by the level).
    pub steps: u8,
    /// Dot pitch, mm.
    pub pitch_mm: f64,
    /// Letter instead of A4.
    pub letter: bool,
    /// Languages.
    pub langs: WorksheetLangs,
    /// The answer-key page(s).
    pub answer_key: bool,
    /// The three levels.
    pub set: bool,
    /// The Dyslexia preset (following the user's preference).
    pub dyslexia: bool,
    /// Cells when the current Design is not a whole-row Grid.
    pub cols: u32,
    /// Rows when the current Design is not a whole-row Grid.
    pub rows: u32,
}

impl WorksheetOptions {
    /// Defaults: L1 at its steps, 10 mm, A4, the UI language, no key.
    pub fn new(lang: Lang, dyslexia: bool, cols: u32, rows: u32) -> WorksheetOptions {
        WorksheetOptions {
            level: Level::L1,
            steps: Level::L1.default_steps(),
            pitch_mm: 10.0,
            letter: false,
            langs: WorksheetLangs::One(lang),
            answer_key: false,
            set: false,
            dyslexia,
            cols,
            rows,
        }
    }

    /// The specs: one, or the set of three.
    pub fn specs(&self) -> Vec<WorksheetSpec> {
        let paper = if self.letter { Paper::preset("letter").unwrap_or_else(Paper::a4) } else { Paper::a4() };
        let base = WorksheetSpec {
            paper,
            pitch_mm: self.pitch_mm,
            steps_shown: self.steps,
            answer_key: self.answer_key,
            a11y: if self.dyslexia { A11yPreset::Dyslexia } else { A11yPreset::Default },
            typeface: embedded_typeface(),
            ..WorksheetSpec::new(self.cols, self.rows, self.level)
        };
        if self.set { base.set().to_vec() } else { vec![base] }
    }
}

/// The Design a worksheet draws (L3 Breaks, the grid size): the current
/// Design when it is a whole-row Grid, else none (a plait of the dialog's size).
pub fn worksheet_design(design: &Design) -> Option<&Design> {
    design.as_grid().filter(|g| g.rows.is_integer()).map(|_| design)
}

/// The PDF file name.
pub fn worksheet_filename(cols: u32, rows: u32, set: bool) -> String {
    let mut s = String::from("worksheet-");
    s.push_str(&cols.to_string());
    s.push('x');
    s.push_str(&rows.to_string());
    if set {
        s.push_str("-set");
    }
    s.push_str(".pdf");
    s
}

/// The typeface worksheets are set in: the bundled Atkinson
/// Hyperlegible Next, parsed once (`knotwork_fonts`, `include_bytes!` — no fetch,
/// so no request after load).
pub fn embedded_typeface() -> knotwork_fab::Typeface {
    use std::sync::{Arc, LazyLock};
    static FACE: LazyLock<knotwork_fab::Typeface> = LazyLock::new(|| {
        let bytes = Arc::new(knotwork_fonts::ATKINSON_HYPERLEGIBLE_NEXT.to_vec());
        knotwork_fab::EmbeddedFont::parse(bytes)
            .map(|f| knotwork_fab::Typeface::Embedded(Arc::new(f)))
            .unwrap_or(knotwork_fab::Typeface::Stroke)
    });
    FACE.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::GridSource;
    use knotwork_fab::{PageKind, TextRole, worksheet_set_layout};

    fn layout(opts: &WorksheetOptions, design: Option<&Design>) -> knotwork_fab::WorksheetLayout {
        let texts = opts.langs.texts();
        let dyn_texts: Vec<&dyn WorksheetText> = texts.iter().map(|t| t as &dyn WorksheetText).collect();
        worksheet_set_layout(&opts.specs(), design, &dyn_texts).expect("worksheet")
    }

    /// The runs of a role, one string per language (wrapped lines joined).
    fn texts(p: &knotwork_fab::WorksheetPage, role: TextRole) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in p.texts.iter().filter(|t| t.role == role) {
            while out.len() <= t.lang {
                out.push(String::new());
            }
            if !out[t.lang].is_empty() {
                out[t.lang].push(' ');
            }
            out[t.lang].push_str(&t.text);
        }
        out
    }

    #[test]
    fn a_set_has_three_pupil_pages_then_three_answer_keys() {
        let mut o = WorksheetOptions::new(Lang::En, false, 5, 7);
        o.set = true;
        o.answer_key = true;
        let l = layout(&o, None);
        let kinds: Vec<PageKind> = l.pages.iter().map(|p| p.kind).collect();
        use Level::*;
        assert_eq!(
            kinds,
            [
                PageKind::Pupil(L1),
                PageKind::Pupil(L2),
                PageKind::Pupil(L3),
                PageKind::AnswerKey(L1),
                PageKind::AnswerKey(L2),
                PageKind::AnswerKey(L3)
            ]
        );
        assert_eq!(texts(&l.pages[0], TextRole::Title), ["Celtic knot: count the strands"]);
        assert!(texts(&l.pages[1], TextRole::Prompt)[0].contains("gcd(p, q)"));
        assert!(texts(&l.pages[3], TextRole::Title)[0].ends_with("answer key"));
        assert!(texts(&l.pages[3], TextRole::Answer)[0].contains("1 Strand"));
    }

    #[test]
    fn hungarian_and_bilingual_headers_from_fluent() {
        let o = WorksheetOptions {
            langs: WorksheetLangs::Two(Lang::Hu, Lang::En),
            ..WorksheetOptions::new(Lang::En, false, 4, 6)
        };
        let l = layout(&o, None);
        let titles = texts(&l.pages[0], TextRole::Title);
        assert_eq!(titles.len(), 2, "primary then second language");
        assert_eq!(titles[0], "Kelta csomó: számold meg a szálakat");
        assert_eq!(titles[1], "Celtic knot: count the strands");
        assert!(l.pages[0].texts.iter().any(|t| t.role == TextRole::Level && t.text.contains("4 × 6")));
    }

    #[test]
    fn answer_key_counts_use_the_panel_wording_and_l3_marks_breaks() {
        let mut g = GridSource::new(4, 6);
        g.breaks.insert(knotwork_core::Pivot::new(3, 2), knotwork_core::Break::Horizontal);
        let d = Design::grid(g);
        let o = WorksheetOptions {
            level: Level::L3,
            steps: 4,
            answer_key: true,
            ..WorksheetOptions::new(Lang::En, true, 1, 1)
        };
        let l = layout(&o, worksheet_design(&d));
        assert_eq!(l.pages.len(), 2);
        let counts: Vec<String> =
            l.pages[1].texts.iter().filter(|t| t.role == TextRole::Counts).map(|t| t.text.clone()).collect();
        let knot = d.weave().unwrap();
        let caption = with_lang(Lang::En, || counts_caption(&d, &knot));
        assert_eq!(&counts[..caption.len()], &caption[..], "the Print caption's lines, byte for byte");
        assert!(counts.iter().any(|c| c.contains("Parity")), "{counts:?}");
        assert_eq!(l.pages[0].background, knotwork_fab::CREAM, "Dyslexia preset");
        assert!(texts(&l.pages[0], TextRole::Prompt)[0].contains("1 strand"));
    }

    /// What knotwork-fab's single-stroke font draws (`font.rs`): ASCII letters
    /// and digits, its punctuation, and the accented capitals it composes
    /// (and their lower case). No `ß`, `ç`, `œ`, `¿`, `¡` or guillemets, so
    /// no language's worksheet text may use them. A narrow no-break space (French
    /// thousands) is drawn as a blank advance, like a space. `✓`/`✗` (the English parity
    /// line too) are let through: the font leaves them blank — a knotwork-fab gap.
    fn drawable(c: char) -> bool {
        const ACCENTED: &str = "ÁÀÂÄÃÅÉÈÊËĚÍÌÎÏÓÒÔÖÕŐÚÙÛÜŰŮŴẀẂẄÝŶỲŸÑŇČŠŽŘ";
        let mut up = c.to_uppercase();
        let single_upper = match (up.next(), up.next()) {
            (Some(u), None) => Some(u),
            _ => None,
        };
        c.is_ascii_alphanumeric()
            || " \u{a0}\u{202f}/:;,'\"()+=≡!?·.%×-—–‐−’‘“”„✓✗".contains(c)
            || single_upper.is_some_and(|u| ACCENTED.contains(u))
    }

    #[test]
    fn every_language_prints_in_the_worksheet_font() {
        // Headers in every UI language: each worksheet line of every
        // level, answer key and the counts block draws with the stroke font.
        let mut g = GridSource::new(4, 6);
        g.breaks.insert(knotwork_core::Pivot::new(3, 2), knotwork_core::Break::Horizontal);
        let d = Design::grid(g);
        for l in Lang::ALL {
            let o = WorksheetOptions {
                langs: WorksheetLangs::One(l),
                set: true,
                answer_key: true,
                ..WorksheetOptions::new(l, false, 1, 1)
            };
            let lay = layout(&o, worksheet_design(&d));
            assert_eq!(lay.pages.len(), 6);
            for p in &lay.pages {
                for run in &p.texts {
                    let bad: String = run.text.chars().filter(|c| !drawable(*c)).collect();
                    assert!(bad.is_empty(), "{}: {:?} has undrawable {bad:?}", l.tag(), run.text);
                    assert!(!run.text.contains("worksheet-") && !run.text.contains("{$"), "{}: {}", l.tag(), run.text);
                }
            }
        }
    }

    #[test]
    fn filenames_and_language_choices() {
        assert_eq!(worksheet_filename(5, 7, true), "worksheet-5x7-set.pdf");
        assert_eq!(WorksheetLangs::Two(Lang::Hu, Lang::En).key(), "hu+en");
        assert_eq!(WorksheetLangs::all(), vec![WorksheetLangs::One(Lang::En)]);
        // A Polar Design has no worksheet Design (a plait of the dialog's size is drawn).
        assert!(
            worksheet_design(&Design::polar(knotwork_core::PolarSource::annulus(3, knotwork_core::Half::int(1))))
                .is_none()
        );
    }
}
