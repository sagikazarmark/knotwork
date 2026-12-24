//! `knotwork worksheet`: a worksheet — dot grid,
//! Bain's construction steps, Break marks, answer key — as a true-scale PDF,
//! with headers in English, Welsh, German, Spanish, French, Hungarian or
//! Italian (every language but English is a machine-assisted draft
//! awaiting native review, see `apps/studio/locales/STATUS.md`).

use knotwork_core::{Design, Fact, Knot, Source, Theorem};
use knotwork_fab::{
    A11yPreset, EnglishText, Level, Paper, WorksheetAnswer, WorksheetHeader, WorksheetSpec, WorksheetText, format_mm,
};
use serde_json::json;

use crate::cli::{LangArg, LevelArg, WorksheetArgs, WorksheetPaper};
use crate::cmd::check::issue_lines;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult, Exit};
use crate::fabconv::report_json;
use crate::io::{self, Output};
use crate::units::plural;

const NBSP: char = '\u{a0}';

/// Hungarian worksheet text (terms from `apps/studio/locales/hu/GLOSSARY.md`:
/// szál, keresztezés, mező, törés, fonat, pontrács, cella; numerals take the
/// singular; decimal comma; the pupil is addressed informally).
struct Hungarian;

fn hu_mm(v: f64) -> String {
    format_mm(v).replace('.', ",")
}

impl WorksheetText for Hungarian {
    fn lang(&self) -> Option<String> {
        Some("hu".into())
    }
    fn title(&self) -> String {
        "Kelta csomó: számold meg a szálakat".into()
    }
    fn answer_key(&self) -> String {
        "megoldókulcs".into()
    }
    fn name(&self) -> String {
        "Név".into()
    }
    fn class(&self) -> String {
        "Osztály".into()
    }
    fn date(&self) -> String {
        "Dátum".into()
    }
    fn prompt(&self, level: Level, target: u32) -> String {
        match level {
            Level::L1 => "Kösd össze a pontokat átlókkal, és fejezd be a fonatot. Hány szálból áll?".into(),
            Level::L2 => format!(
                "Fejezd be az íveket, és szőj felül-alul váltakozva. Számold meg a szálakat, és írd fel: lnko(p,{NBSP}q)."
            ),
            Level::L3 => format!(
                "A törések fele be van jelölve. Rajzold be a többit úgy, hogy a csomó {target} szálból álljon. \
                 Ellenőrzés: szálak ≡ lnko + törések (mod{NBSP}2)."
            ),
        }
    }
    fn level(&self, level: Level) -> String {
        format!("{}. szint", level.number())
    }
    fn grid_size(&self, cols: u32, rows: u32) -> String {
        format!("{cols} × {rows} cella")
    }
    fn check_bar(&self) -> String {
        "10 mm - mérje meg, hogy a nyomat valódi méretű-e".into()
    }
    fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String {
        format!("{cols} × {rows} cellás pontrács, {} mm-es pontközzel.", hu_mm(pitch_mm))
    }
    fn counts(&self, design: &Design, knot: &Knot) -> Vec<String> {
        let e = knot.explain(design);
        let mut out = Vec::new();
        for f in &e.facts {
            if let Fact::GridSize { cols, rows, .. } = f {
                out.push(format!("{cols} × {rows} cella"));
            }
        }
        let c = knot.counts();
        out.push(format!("{} szál, {} keresztezés, {} mező", c.strands, c.crossings, c.regions));
        for f in &e.facts {
            match f {
                Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p, q, value, .. } => {
                    out.push(format!("Fonat: szálak = lnko({p},{NBSP}{q}){NBSP}={NBSP}{value}"));
                }
                Fact::Parity { applies: true, strands, gcd, breaks, .. } if *breaks > 0 => {
                    out.push(format!(
                        "Paritás: {strands}{NBSP}≡{NBSP}{gcd}{NBSP}+{NBSP}{breaks}{NBSP}(mod{NBSP}2), {breaks} törés"
                    ));
                }
                _ => {}
            }
        }
        out
    }
    fn answer(&self, a: &WorksheetAnswer) -> String {
        let s = format!("{} szál", a.strands);
        match a.level {
            Level::L1 => format!("Megoldás: {s}."),
            Level::L2 => format!("Megoldás: {s}; lnko({},{NBSP}{}){NBSP}={NBSP}{}.", a.cols, a.rows, a.gcd),
            Level::L3 => match a.parity {
                Some(_) => format!(
                    "Megoldás: {s}; {}{NBSP}≡{NBSP}{}{NBSP}+{NBSP}{}{NBSP}(mod{NBSP}2).",
                    a.strands, a.gcd, a.breaks
                ),
                None => format!("Megoldás: {s}."),
            },
        }
    }
    fn alt_answer(&self, a: &WorksheetAnswer) -> String {
        format!("A kész csomó {} szálból áll; a szálak a rajzon számozva.", a.strands)
    }
}

/// A counted noun in one language: `n` → `"n noun"` with the language's
/// plural (and, in Welsh, the numeral's mutation).
type Counted = fn(u32) -> String;

/// The worksheet text of a language as a table: the same lines as the
/// app's `worksheet-*` Fluent messages, kept short for the CLI. Placeholders:
/// `{n}`, `{cols}`, `{rows}`, `{pitch}`, `{target}` (a counted phrase).
/// Every string stays within knotwork-fab's single-stroke font (no `ß`, `ç`,
/// `œ`, `¿`, `¡` or guillemets; a test checks).
struct Table {
    /// BCP 47 tag, the PDF's `/Lang` when primary.
    tag: &'static str,
    title: &'static str,
    answer_key: &'static str,
    name: &'static str,
    class: &'static str,
    date: &'static str,
    prompt_l1: &'static str,
    prompt_l2: &'static str,
    prompt_l3: &'static str,
    level: &'static str,
    cells: &'static str,
    check_bar: &'static str,
    alt_grid: &'static str,
    /// The answer prefix: `Answer`.
    answer: &'static str,
    /// The finished-knot alt text, with `{target}`.
    alt_answer: &'static str,
    /// `gcd` in the language's school notation.
    gcd: &'static str,
    /// `Plait: strands`.
    plait: &'static str,
    /// `Parity`.
    parity: &'static str,
    decimal_comma: bool,
    strands: Counted,
    crossings: Counted,
    regions: Counted,
    breaks: Counted,
}

fn fill(s: &str, vars: &[(&str, String)]) -> String {
    let mut out = s.to_owned();
    for (k, v) in vars {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

impl Table {
    fn mm(&self, v: f64) -> String {
        let s = format_mm(v);
        if self.decimal_comma { s.replace('.', ",") } else { s }
    }
}

impl WorksheetText for Table {
    fn lang(&self) -> Option<String> {
        Some(self.tag.into())
    }
    fn title(&self) -> String {
        self.title.into()
    }
    fn answer_key(&self) -> String {
        self.answer_key.into()
    }
    fn name(&self) -> String {
        self.name.into()
    }
    fn class(&self) -> String {
        self.class.into()
    }
    fn date(&self) -> String {
        self.date.into()
    }
    fn prompt(&self, level: Level, target: u32) -> String {
        match level {
            Level::L1 => self.prompt_l1.into(),
            Level::L2 => fill(self.prompt_l2, &[("gcd", self.gcd.into())]),
            Level::L3 => fill(self.prompt_l3, &[("target", (self.strands)(target)), ("gcd", self.gcd.into())]),
        }
    }
    fn level(&self, level: Level) -> String {
        fill(self.level, &[("n", level.number().to_string())])
    }
    fn grid_size(&self, cols: u32, rows: u32) -> String {
        fill(self.cells, &[("cols", cols.to_string()), ("rows", rows.to_string())])
    }
    fn check_bar(&self) -> String {
        self.check_bar.into()
    }
    fn alt_grid(&self, cols: u32, rows: u32, pitch_mm: f64) -> String {
        fill(self.alt_grid, &[("cols", cols.to_string()), ("rows", rows.to_string()), ("pitch", self.mm(pitch_mm))])
    }
    fn counts(&self, design: &Design, knot: &Knot) -> Vec<String> {
        let e = knot.explain(design);
        let mut out = Vec::new();
        for f in &e.facts {
            if let Fact::GridSize { cols, rows, .. } = f {
                out.push(fill(self.cells, &[("cols", cols.to_string()), ("rows", rows.to_string())]));
            }
        }
        let c = knot.counts();
        out.push(format!(
            "{}, {}, {}",
            (self.strands)(c.strands as u32),
            (self.crossings)(c.crossings as u32),
            (self.regions)(c.regions as u32)
        ));
        let gcd = self.gcd;
        for f in &e.facts {
            match f {
                Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p, q, value, .. } => {
                    out.push(format!("{}{NBSP}={NBSP}{gcd}({p},{NBSP}{q}){NBSP}={NBSP}{value}", self.plait));
                }
                Fact::Parity { applies: true, strands, gcd: g, breaks, .. } if *breaks > 0 => {
                    out.push(format!(
                        "{}: {strands}{NBSP}≡{NBSP}{g}{NBSP}+{NBSP}{breaks}{NBSP}(mod{NBSP}2), {}",
                        self.parity,
                        (self.breaks)(*breaks)
                    ));
                }
                _ => {}
            }
        }
        out
    }
    fn answer(&self, a: &WorksheetAnswer) -> String {
        let s = (self.strands)(a.strands);
        let head = self.answer;
        let gcd = self.gcd;
        match (a.level, a.parity) {
            (Level::L2, _) => {
                format!("{head}: {s}; {gcd}({},{NBSP}{}){NBSP}={NBSP}{}.", a.cols, a.rows, a.gcd)
            }
            (Level::L3, Some(_)) => {
                format!("{head}: {s}; {}{NBSP}≡{NBSP}{}{NBSP}+{NBSP}{}{NBSP}(mod{NBSP}2).", a.strands, a.gcd, a.breaks)
            }
            _ => format!("{head}: {s}."),
        }
    }
    fn alt_answer(&self, a: &WorksheetAnswer) -> String {
        fill(self.alt_answer, &[("target", (self.strands)(a.strands))])
    }
}

/// `n noun` with a one/other plural.
fn one_other(n: u32, one: &str, other: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { other })
}

/// Welsh: the singular after a numeral, mutated as the numeral is said (CLDR
/// two = 2: soft; few = 3 and many = 6: aspirate); `[plain, soft, aspirate]`.
fn cy(n: u32, forms: [&str; 3]) -> String {
    let w = match n {
        2 => forms[1],
        3 | 6 => forms[2],
        _ => forms[0],
    };
    format!("{n} {w}")
}

/// Welsh (glossary `apps/studio/locales/cy/GLOSSARY.md`; `ffcm` = gcd; the
/// pupil is addressed with *ti*).
static WELSH: Table = Table {
    tag: "cy",
    title: "Cwlwm Celtaidd: cyfrifa'r llinynnau",
    answer_key: "allwedd atebion",
    name: "Enw",
    class: "Dosbarth",
    date: "Dyddiad",
    prompt_l1: "Una'r dotiau â chroesliniau a gorffen y bleth. Sawl llinyn sydd?",
    prompt_l2: "Gorffen y bwâu a gwehydda dros-dan. Cyfrifa'r llinynnau ac ysgrifenna {gcd}(p,\u{a0}q).",
    prompt_l3: "Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm {target}. \
                Gwiria: llinynnau ≡ {gcd} + toriadau (mod\u{a0}2).",
    level: "Lefel {n}",
    cells: "{cols} × {rows} cell",
    check_bar: "10 mm - mesura i wirio bod yr argraffiad yn wir faint",
    alt_grid: "Grid dotiau o {cols} wrth {rows} cell ar {pitch} mm.",
    answer: "Ateb",
    alt_answer: "Mae gan y cwlwm gorffenedig {target}, wedi'u rhifo ar y lluniad.",
    gcd: "ffcm",
    plait: "Pleth: llinynnau",
    parity: "Paredd",
    decimal_comma: false,
    strands: |n| cy(n, ["llinyn", "linyn", "llinyn"]),
    crossings: |n| cy(n, ["croesiad", "groesiad", "chroesiad"]),
    regions: |n| cy(n, ["ardal", "ardal", "ardal"]),
    breaks: |n| cy(n, ["toriad", "doriad", "thoriad"]),
};

/// German (glossary `de/GLOSSARY.md`; `ggT`; no `ß` in the stroke font).
static GERMAN: Table = Table {
    tag: "de",
    title: "Keltischer Knoten: Zähle die Stränge",
    answer_key: "Lösungen",
    name: "Name",
    class: "Klasse",
    date: "Datum",
    prompt_l1: "Verbinde die Punkte mit Diagonalen und vervollständige das Geflecht. Wie viele Stränge hat es?",
    prompt_l2: "Vervollständige die Bögen und flechte abwechselnd über und unter. Zähle die Stränge und schreibe \
                {gcd}(p,\u{a0}q) auf.",
    prompt_l3: "Die Hälfte der Brüche ist markiert. Ergänze die übrigen, sodass der Knoten {target} hat. \
                Prüfe: Stränge ≡ {gcd} + Brüche (mod\u{a0}2).",
    level: "Stufe {n}",
    cells: "{cols} × {rows} Zellen",
    check_bar: "10 mm - nachmessen, ob der Druck 1:1 ist",
    alt_grid: "Ein Punktraster aus {cols} mal {rows} Zellen mit {pitch} mm Abstand.",
    answer: "Lösung",
    alt_answer: "Der fertige Knoten hat {target}, in der Zeichnung nummeriert.",
    gcd: "ggT",
    plait: "Geflecht: Stränge",
    parity: "Parität",
    decimal_comma: true,
    strands: |n| one_other(n, "Strang", "Stränge"),
    crossings: |n| one_other(n, "Kreuzung", "Kreuzungen"),
    regions: |n| one_other(n, "Feld", "Felder"),
    breaks: |n| one_other(n, "Bruch", "Brüche"),
};

/// Spanish (glossary `es/GLOSSARY.md`; `mcd`; no `¿`/`¡` in the stroke font).
static SPANISH: Table = Table {
    tag: "es",
    title: "Nudo celta: cuenta las hebras",
    answer_key: "solucionario",
    name: "Nombre",
    class: "Clase",
    date: "Fecha",
    prompt_l1: "Une los puntos con diagonales y completa la trenza. Escribe cuántas hebras tiene.",
    prompt_l2: "Completa los arcos y entrelaza por encima y por debajo. Cuenta las hebras y escribe {gcd}(p,\u{a0}q).",
    prompt_l3: "La mitad de las rupturas están marcadas. Añade las demás para que el nudo tenga {target}. \
                Comprueba: hebras ≡ {gcd} + rupturas (mod\u{a0}2).",
    level: "Nivel {n}",
    cells: "{cols} × {rows} celdas",
    check_bar: "10 mm - mide para comprobar que la impresión es a tamaño real",
    alt_grid: "Una cuadrícula de puntos de {cols} por {rows} celdas con {pitch} mm de separación.",
    answer: "Respuesta",
    alt_answer: "El nudo terminado tiene {target}, cada una con su número en el dibujo.",
    gcd: "mcd",
    plait: "Trenza: hebras",
    parity: "Paridad",
    decimal_comma: true,
    strands: |n| one_other(n, "hebra", "hebras"),
    crossings: |n| one_other(n, "cruce", "cruces"),
    regions: |n| one_other(n, "región", "regiones"),
    breaks: |n| one_other(n, "ruptura", "rupturas"),
};

/// `n noun` with the French plural (CLDR fr: 0 and 1 are singular).
fn fr_count(n: u32, one: &str, other: &str) -> String {
    format!("{n} {}", if n <= 1 { one } else { other })
}

/// French (glossary `fr/GLOSSARY.md`; `pgcd`; no `ç`, `œ` or guillemets in
/// the stroke font, so the pupil's knot is « entrelacs »).
static FRENCH: Table = Table {
    tag: "fr",
    title: "Entrelacs celtique\u{a0}: compte les brins",
    answer_key: "corrigé",
    name: "Nom",
    class: "Classe",
    date: "Date",
    prompt_l1: "Relie les points par des diagonales et termine la tresse. Combien de brins\u{a0}?",
    prompt_l2: "Termine les arcs et tisse dessus-dessous. Compte les brins et écris {gcd}(p,\u{a0}q).",
    prompt_l3: "La moitié des ruptures est marquée. Ajoute les autres pour que l'entrelacs ait {target}. \
                Vérifie\u{a0}: brins ≡ {gcd} + ruptures (mod\u{a0}2).",
    level: "Niveau {n}",
    cells: "{cols} × {rows} cases",
    check_bar: "10 mm - mesure pour vérifier que l'impression est en taille réelle",
    alt_grid: "Une grille de points de {cols} sur {rows} cases, au pas de {pitch} mm.",
    answer: "Réponse\u{a0}",
    alt_answer: "L'entrelacs fini a {target}, chacun numéroté sur le dessin.",
    gcd: "pgcd",
    plait: "Tresse\u{a0}: brins",
    parity: "Parité\u{a0}",
    decimal_comma: true,
    strands: |n| fr_count(n, "brin", "brins"),
    crossings: |n| fr_count(n, "croisement", "croisements"),
    regions: |n| fr_count(n, "région", "régions"),
    breaks: |n| fr_count(n, "rupture", "ruptures"),
};

/// Italian (glossary `it/GLOSSARY.md`; `MCD`).
static ITALIAN: Table = Table {
    tag: "it",
    title: "Nodo celtico: conta i fili",
    answer_key: "soluzioni",
    name: "Nome",
    class: "Classe",
    date: "Data",
    prompt_l1: "Unisci i punti con le diagonali e completa la treccia. Quanti fili ci sono?",
    prompt_l2: "Completa gli archi e intreccia sopra-sotto. Conta i fili e scrivi {gcd}(p,\u{a0}q).",
    prompt_l3: "Metà delle rotture sono segnate. Aggiungi le altre in modo che il nodo abbia {target}. \
                Verifica: fili ≡ {gcd} + rotture (mod\u{a0}2).",
    level: "Livello {n}",
    cells: "{cols} × {rows} celle",
    check_bar: "10 mm - misura per controllare che la stampa sia a grandezza reale",
    alt_grid: "Una griglia di punti di {cols} per {rows} celle con passo di {pitch} mm.",
    answer: "Risposta",
    alt_answer: "Il nodo finito ha {target}, ciascuno numerato nel disegno.",
    gcd: "MCD",
    plait: "Treccia: fili",
    parity: "Parità",
    decimal_comma: true,
    strands: |n| one_other(n, "filo", "fili"),
    crossings: |n| one_other(n, "incrocio", "incroci"),
    regions: |n| one_other(n, "regione", "regioni"),
    breaks: |n| one_other(n, "rottura", "rotture"),
};

fn text_for(l: LangArg) -> &'static dyn WorksheetText {
    match l {
        LangArg::En => &EnglishText,
        LangArg::Hu => &Hungarian,
        LangArg::Cy => &WELSH,
        LangArg::De => &GERMAN,
        LangArg::Es => &SPANISH,
        LangArg::Fr => &FRENCH,
        LangArg::It => &ITALIAN,
    }
}

fn level_of(l: LevelArg) -> Level {
    match l {
        LevelArg::L1 => Level::L1,
        LevelArg::L2 => Level::L2,
        LevelArg::L3 => Level::L3,
    }
}

/// Runs `knotwork worksheet`.
pub fn run(ctx: &Ctx, a: &WorksheetArgs) -> CliResult<Outcome> {
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, true, a.force_tty)?;
    let mut langs = a.lang.clone();
    langs.dedup();
    if langs.is_empty() || langs.len() > 2 {
        return Err(CliError::usage(
            "bad_lang",
            "--lang takes one or two languages (en, cy, de, es, fr, hu, it), primary first",
        ));
    }
    let texts: Vec<&dyn WorksheetText> = langs.iter().map(|l| text_for(*l)).collect();
    // The Design: a Grid Document, or a plait of --grid.
    let loaded;
    let design: Option<&Design> = match &a.input {
        Some(input) => {
            loaded = io::load(ctx, input)?;
            let d = io::design(&loaded.doc)?;
            match &d.source {
                Source::Grid(g) if g.rows.is_integer() => Some(d),
                Source::Grid(_) => {
                    return Err(CliError::validation(
                        "unsupported_source",
                        "worksheets need whole rows; this Grid has a half row",
                    ));
                }
                _ => return Err(CliError::validation("unsupported_source", "worksheets need a Grid Design")),
            }
        }
        None => None,
    };
    let (cols, rows) = match (design.and_then(Design::as_grid), a.grid) {
        (Some(g), _) => (g.cols, g.rows.floor()),
        (None, Some(g)) => (g.cols, g.rows),
        (None, None) => return Err(CliError::usage("no_source", "give a Design (IN) or --grid CxR")),
    };
    let paper = match a.paper {
        WorksheetPaper::A4 => Paper::a4(),
        WorksheetPaper::Letter => Paper::preset("letter").unwrap_or_else(Paper::a4),
    };
    let paper = if a.landscape { paper.with_orientation(knotwork_fab::Orientation::Landscape) } else { paper };
    let level = level_of(a.level);
    let base = WorksheetSpec {
        paper,
        pitch_mm: a.pitch,
        steps_shown: a.steps.unwrap_or(level.default_steps()),
        answer_key: a.answer_key,
        header: WorksheetHeader { title: a.title.clone(), name: !a.no_fields, class: !a.no_fields, date: !a.no_fields },
        a11y: if a.dyslexia { A11yPreset::Dyslexia } else { A11yPreset::Default },
        typeface: embedded_typeface()?,
        ..WorksheetSpec::new(cols, rows, level)
    };
    let specs: Vec<WorksheetSpec> = if a.set { base.set().to_vec() } else { vec![base] };
    let label = a.input.clone().unwrap_or_else(|| format!("--grid {cols}x{rows}"));
    let art = match knotwork_fab::worksheet_set(&specs, design, &texts) {
        Ok(art) => art,
        Err(knotwork_fab::Error::Blocked(report)) => {
            let json = report_json(&report, Some(&label), false).unwrap_or(serde_json::Value::Null);
            ctx.note(issue_lines(&report).trim_end());
            let detail = report
                .issues
                .iter()
                .find(|i| i.severity == knotwork_fab::Severity::Error)
                .map(|i| match (i.message_id.as_ref(), i.params.get("max_cols"), i.params.get("max_rows")) {
                    (
                        "worksheet-grid-too-large",
                        Some(knotwork_fab::Param::Int(c)),
                        Some(knotwork_fab::Param::Int(r)),
                    ) => {
                        format!(
                            "the grid does not fit at {} mm: at most {c} × {r} cells on this paper",
                            crate::units::num(a.pitch)
                        )
                    }
                    ("worksheet-pitch-range", ..) => "the pitch must be 5 to 25 mm".to_string(),
                    ("worksheet-unsupported-source", ..) => "worksheets need a Grid Design with whole rows".into(),
                    (id, ..) => id.to_string(),
                })
                .unwrap_or_else(|| "worksheet refused".into());
            return Err(CliError::validation("validation_failed", format!("{detail}; nothing written"))
                .with_details(json!({ "report": json })));
        }
        Err(e) => return Err(CliError::internal("export_failed", e.to_string())),
    };
    for i in &art.report.issues {
        ctx.info(format!("{} {}", i.code.as_str(), i.message_id));
    }
    out.write(&art.bytes)?;
    let report = report_json(&art.report, Some(&label), false).map_err(|e| CliError::internal("report_failed", e))?;
    let levels: Vec<u8> = specs.iter().map(|s| s.level.number()).collect();
    let size = specs[0].paper.size();
    ctx.note(format!(
        "{}: worksheet pdf, level{} {}, {cols} × {rows} cells at {} mm, {} on {} ({})",
        out.label(),
        if levels.len() > 1 { "s" } else { "" },
        levels.iter().map(u8::to_string).collect::<Vec<_>>().join(", "),
        crate::units::num(a.pitch),
        plural(art.pages.unwrap_or(1) as usize, "page"),
        specs[0].paper.id,
        langs.iter().map(|l| l.tag()).collect::<Vec<_>>().join(", "),
    ));
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": "pdf",
        "purpose": "print",
        "profile": "worksheet",
        "grid": { "cols": cols, "rows": rows, "pitch_mm": a.pitch },
        "levels": levels,
        "answer_key": a.answer_key,
        "lang": langs.iter().map(|l| l.tag()).collect::<Vec<_>>(),
        "dyslexia": a.dyslexia,
        "paper": { "id": specs[0].paper.id, "w_mm": size.width, "h_mm": size.height },
        "pages": art.pages,
        "report": report,
    });
    Ok(Outcome { schema: "knot.worksheet/1", body, forced: false, exit: Exit::Ok })
}

/// The typeface worksheets are set in: the bundled Atkinson
/// Hyperlegible Next, `knotwork_fonts`, parsed once per run.
pub fn embedded_typeface() -> CliResult<knotwork_fab::Typeface> {
    let bytes = std::sync::Arc::new(knotwork_fonts::ATKINSON_HYPERLEGIBLE_NEXT.to_vec());
    let face = knotwork_fab::EmbeddedFont::parse(bytes)
        .ok_or_else(|| CliError::internal("typeface", "the bundled typeface does not parse"))?;
    Ok(knotwork_fab::Typeface::Embedded(std::sync::Arc::new(face)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, GridSource, Pivot};

    /// What knotwork-fab's single-stroke font draws (`font.rs`): ASCII letters and
    /// digits, its punctuation and the accented letters it composes; `✓`/`✗`
    /// never occur in these lines.
    fn drawable(c: char) -> bool {
        const ACCENTED: &str = "ÁÀÂÄÃÅÉÈÊËĚÍÌÎÏÓÒÔÖÕŐÚÙÛÜŰŮŴẀẂẄÝŶỲŸÑŇČŠŽŘ";
        let mut up = c.to_uppercase();
        let single = match (up.next(), up.next()) {
            (Some(u), None) => Some(u),
            _ => None,
        };
        c.is_ascii_alphanumeric()
            || " \u{a0}/:;,'\"()+=≡!?·.%×-—–‐−’‘“”„".contains(c)
            || single.is_some_and(|u| ACCENTED.contains(u))
    }

    /// Every string of every language sets in both faces: the stroke font
    /// (the fallback) and the bundled typeface, apart from the fallback glyphs.
    #[test]
    fn every_language_sets_in_the_stroke_font_and_the_bundled_typeface() {
        let mut g = GridSource::new(4, 6);
        g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
        let d = Design::grid(g);
        let specs: Vec<WorksheetSpec> =
            WorksheetSpec { answer_key: true, ..WorksheetSpec::new(4, 6, Level::L1) }.set().to_vec();
        for l in [LangArg::En, LangArg::Cy, LangArg::De, LangArg::Es, LangArg::Fr, LangArg::Hu, LangArg::It] {
            let layout = knotwork_fab::worksheet_set_layout(&specs, Some(&d), &[text_for(l)]).unwrap();
            assert_eq!(layout.pages.len(), 6);
            assert!(text_for(l).lang().is_some(), "{}: a tag for /Lang", l.tag());
            for p in &layout.pages {
                for run in &p.texts {
                    let bad: String = run.text.chars().filter(|c| !drawable(*c)).collect();
                    assert!(bad.is_empty(), "{}: {:?} has {bad:?}", l.tag(), run.text);
                    assert!(!run.text.contains('{'), "{}: unfilled {:?}", l.tag(), run.text);
                    let outside: Vec<char> = knotwork_fonts::uncovered(&run.text)
                        .into_iter()
                        .filter(|c| !knotwork_fonts::FALLBACK.contains(c))
                        .collect();
                    assert!(outside.is_empty(), "{}: {:?} has {outside:?} outside the typeface", l.tag(), run.text);
                }
            }
        }
    }

    #[test]
    fn welsh_counts_mutate_and_french_singular_covers_zero() {
        let s: Vec<String> = [0, 1, 2, 3, 6, 11].iter().map(|n| (WELSH.crossings)(*n)).collect();
        assert_eq!(s, ["0 croesiad", "1 croesiad", "2 groesiad", "3 chroesiad", "6 chroesiad", "11 croesiad"]);
        assert_eq!((WELSH.strands)(2), "2 linyn");
        assert_eq!((FRENCH.strands)(0), "0 brin");
        assert_eq!((FRENCH.strands)(2), "2 brins");
        assert_eq!((GERMAN.strands)(1), "1 Strang");
        assert!(WELSH.prompt(Level::L3, 2).contains("2 linyn") && WELSH.prompt(Level::L3, 2).contains("ffcm"));
        assert_eq!(GERMAN.alt_grid(4, 6, 7.5), "Ein Punktraster aus 4 mal 6 Zellen mit 7,5 mm Abstand.");
    }
}
