//! Explain text: sentences in the UI language for
//! knotwork-core's structured [`Fact`]s through the Fluent templates (one
//! message per [`Fact::id`], fed the Fact's raw parameters), the panel's
//! ordered list, and the counts caption of the construction-sheet print. Pure.

use knotwork_core::{
    Citation, CrossingId, Design, Diagonal, EdgeRef, EdgeState, Fact, Half, Knot, KnownKnot, Pivot, StrandId,
    SymmetryOp, Theorem, explain_break, symmetry_fact,
};

use crate::i18n::{Arg, t, tf};

/// `7`, or `6½` for a half-integer.
pub fn half(h: Half) -> String {
    if h.is_integer() { h.floor().to_string() } else { format!("{}½", h.floor()) }
}

fn n(v: u32) -> Arg {
    Arg::from(v)
}

fn strands_phrase(v: u32) -> String {
    crate::t!("status-strands", n = v)
}

fn known_key(k: KnownKnot) -> &'static str {
    match k {
        KnownKnot::SolomonsKnot => "solomons-knot",
        KnownKnot::Trefoil => "trefoil",
        KnownKnot::BorromeanRings => "borromean-rings",
        KnownKnot::SevenFour => "seven-four",
    }
}

/// A Break as a selector key (`horizontal` / `vertical` / `none`).
pub fn break_key(b: knotwork_core::Break) -> &'static str {
    match b {
        knotwork_core::Break::None => "none",
        knotwork_core::Break::Horizontal => "horizontal",
        knotwork_core::Break::Vertical => "vertical",
    }
}

fn s(v: &'static str) -> Arg {
    Arg::from(v)
}

/// [`fact_text`] for print and screen readers: a bare
/// symbol is spelled out — the parity check says "holds" or "fails" rather
/// than `✓`/`✗` (`fact-parity-holds-sr`).
pub fn fact_text_print(f: &Fact) -> String {
    match f {
        Fact::Parity { applies: true, strands, gcd, breaks, holds } => tf(
            "fact-parity-holds-sr",
            &[("strands", n(*strands)), ("gcd", n(*gcd)), ("breaks", n(*breaks)), ("holds", Arg::from(*holds))],
        ),
        _ => fact_text(f),
    }
}

/// The sentence of one Fact, in the UI language. Parameters are the raw
/// values (integers, `Half` as text, enum keys); the Fluent
/// templates choose words and plural forms.
pub fn fact_text(f: &Fact) -> String {
    let id = f.id();
    match f {
        Fact::GridSize { cols, rows, primary, secondary, pivots } => tf(
            id,
            &[
                ("cols", n(*cols)),
                ("rows", half(*rows).into()),
                ("primary", n(*primary)),
                ("secondary", n(*secondary)),
                ("pivots", n(*pivots)),
            ],
        ),
        Fact::StrandCountTheorem { theorem, p, q, n: width, value } => {
            let w = width.map(half).unwrap_or_default();
            let mut args = vec![("p", n(*p)), ("q", n(*q)), ("value", n(*value))];
            match theorem {
                // `n` carries the exact ring count (may be ½-integer); `p` is its floor.
                Theorem::AnnulusGcd => match width {
                    Some(rings) => {
                        args[0] = ("p", half(*rings).into());
                        args.push(("twop", n(rings.0)));
                    }
                    None => args.push(("twop", n(2 * p))),
                },
                Theorem::FrameGcd | Theorem::LShapeGcd => args.push(("n", Arg::from(w))),
                _ => {}
            }
            tf(id, &args)
        }
        Fact::StrandCountObserved { value, breaks, plait } => {
            let mut out = tf(id, &[("value", n(*value))]);
            if let Some(k) = plait {
                out.push(' ');
                out.push_str(&tf("fact-strands-observed-plait", &[("breaks", n(*breaks)), ("plait", n(*k))]));
            }
            out
        }
        Fact::CrossingCount { p, q, breaks, value } => {
            tf(id, &[("p", n(*p)), ("q", n(*q)), ("breaks", n(*breaks)), ("value", n(*value))])
        }
        Fact::CrossingCountObserved { value } => tf(id, &[("value", n(*value))]),
        Fact::RegionCount { value, at_centres, at_corners } => {
            tf(id, &[("value", n(*value)), ("at_centres", n(*at_centres)), ("at_corners", n(*at_corners))])
        }
        Fact::Parity { applies: true, strands, gcd, breaks, holds } => {
            tf(id, &[("strands", n(*strands)), ("gcd", n(*gcd)), ("breaks", n(*breaks)), ("holds", Arg::from(*holds))])
        }
        Fact::Parity { applies: false, .. } => t(id),
        Fact::MaxStrands { p, q, value } => tf(id, &[("p", n(*p)), ("q", n(*q)), ("value", n(*value))]),
        Fact::MonolinearBudget { k, min, max } => tf(id, &[("k", n(*k)), ("min", n(*min)), ("max", n(*max))]),
        Fact::AlternationTheorem | Fact::PassOverGlobalFlip | Fact::ValidityAlternating => t(id),
        Fact::PassOverGrid { even, diag, .. } => tf(
            id,
            &[
                ("parity", s(if *even { "even" } else { "odd" })),
                ("diag", s(if *diag == Diagonal::Backslash { "\\" } else { "/" })),
            ],
        ),
        Fact::PassOverRegion { crossing, strand } => {
            tf(id, &[("crossing", n(crossing.0 + 1)), ("strand", n(strand.0 + 1))])
        }
        Fact::PassFlipped { crossing } => tf(id, &[("crossing", n(crossing.0 + 1))]),
        Fact::BreakMapping { brk, state, edge_horizontal, .. } => tf(
            id,
            &[
                ("break", s(break_key(*brk))),
                ("state", s(if *state == EdgeState::WallAlong { "wall-along" } else { "wall-across" })),
                ("edge_dir", s(if *edge_horizontal { "horizontal" } else { "vertical" })),
            ],
        ),
        Fact::BreakEffect { .. } => t(id),
        Fact::BreakPrediction { brk, delta, .. } => {
            tf(id, &[("break", s(break_key(*brk))), ("delta", Arg::from(delta.signum()))])
        }
        Fact::ValidityFlip { crossings } | Fact::ValidityFree { crossings } => {
            tf(id, &[("count", Arg::from(crossings.len()))])
        }
        Fact::ValidityOpen { strands } => tf(id, &[("count", Arg::from(strands.len()))]),
        Fact::TerminationParity { strand, passes } => tf(id, &[("strand", n(strand.0 + 1)), ("passes", n(*passes))]),
        Fact::SymmetryStatement { .. } => t(id),
        Fact::KnownKnot { name } => tf(id, &[("name", s(known_key(*name)))]),
        Fact::StrandDetail { strand, passes, over, under, closed } => tf(
            id,
            &[
                ("index", n(strand.0 + 1)),
                ("passes", n(*passes)),
                ("over", n(*over)),
                ("under", n(*under)),
                ("closed", Arg::from(*closed)),
            ],
        ),
    }
}

/// "Show the maths": the formula and its source, when the Fact has one.
pub fn fact_detail_text(f: &Fact) -> Option<String> {
    let d = f.detail()?;
    let source = match d.source {
        Citation::FisherMellor2004 { theorem } => {
            tf("source-fisher-mellor", &[("theorem", Arg::from(u32::from(theorem)))])
        }
        Citation::GrossTucker { item } => tf("source-gross-tucker", &[("item", Arg::from(item))]),
        Citation::Jablan2001 => t("source-jablan"),
        Citation::Mercat => t("source-mercat"),
        Citation::Bain1951 => t("source-bain"),
        Citation::Derived => t("source-derived"),
    };
    Some(tf("fact-detail", &[("formula", Arg::from(d.formula)), ("source", Arg::from(source))]))
}

/// One rendered line of the Explain panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplainLine {
    /// The Fact's Fluent id.
    pub id: &'static str,
    /// The sentence.
    pub text: String,
    /// Formula and source (only with "show the maths").
    pub detail: Option<String>,
}

/// What the panel explains besides the Design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Focus {
    /// The hovered Pivot.
    pub pivot: Option<Pivot>,
    /// The hovered or selected Strand.
    pub strand: Option<u32>,
    /// The hovered or selected Crossing (any Source).
    pub crossing: Option<u32>,
    /// The Break at `pivot` was placed in this session (its effect is then
    /// what it did; otherwise what removing it would do).
    pub placed: bool,
}

/// The Crossing at a Pivot, if the Pivot carries one.
pub fn crossing_at(knot: &Knot, p: Pivot) -> Option<CrossingId> {
    let sc = knot.scaffold();
    knot.crossings().iter().position(|c| sc.edge_ref(c.edge) == EdgeRef::Pivot(p)).map(|i| CrossingId(i as u32))
}

/// The Crossing at a stable edge reference, if the edge carries one.
pub fn crossing_of_edge(knot: &Knot, e: EdgeRef) -> Option<CrossingId> {
    let sc = knot.scaffold();
    knot.crossings().iter().position(|c| sc.edge_ref(c.edge) == e).map(|i| CrossingId(i as u32))
}

/// The Facts of the Explain panel: focus facts
/// (Crossing: Pass reasons; Pivot: Pass reasons and Break
/// mapping/effect/predictions; Strand detail), then the context facts of
/// `Knot::explain` with a symmetry statement per active op after the
/// Validity reasons; `MaxStrands` and `MonolinearBudget` only with "show
/// the maths".
pub fn explain_facts(design: &Design, knot: &Knot, symmetry: &[SymmetryOp], focus: Focus, maths: bool) -> Vec<Fact> {
    let mut out = Vec::new();
    let crossing = focus.crossing.filter(|c| (*c as usize) < knot.crossings().len());
    if let Some(c) = crossing {
        out.extend(knot.explain_pass(CrossingId(c), design));
    }
    if let Some(p) = focus.pivot {
        if let Some(c) = crossing_at(knot, p).filter(|c| Some(c.0) != crossing) {
            out.extend(knot.explain_pass(c, design));
        }
        if let Ok(f) = explain_break(design, knot, p) {
            out.extend(f);
        }
    }
    if let Some(s) = focus.strand.filter(|s| (*s as usize) < knot.strands().len()) {
        out.push(knot.explain_strand(StrandId(s)));
    }
    let mut context: Vec<Fact> = knot
        .explain(design)
        .facts
        .into_iter()
        .filter(|f| maths || !matches!(f, Fact::MaxStrands { .. } | Fact::MonolinearBudget { .. }))
        .collect();
    let after_validity = context
        .iter()
        .rposition(|f| {
            matches!(
                f,
                Fact::ValidityAlternating
                    | Fact::ValidityFlip { .. }
                    | Fact::ValidityFree { .. }
                    | Fact::ValidityOpen { .. }
                    | Fact::TerminationParity { .. }
            )
        })
        .map_or(context.len(), |i| i + 1);
    let sym: Vec<Fact> = symmetry.iter().map(|op| symmetry_fact(*op)).collect();
    context.splice(after_validity..after_validity, sym);
    out.extend(context);
    out
}

/// [`explain_facts`] as text lines. A Break not placed in this session is
/// phrased as what removing it would do (`explain-break-removal`).
pub fn explain_lines(
    design: &Design,
    knot: &Knot,
    symmetry: &[SymmetryOp],
    focus: Focus,
    maths: bool,
) -> Vec<ExplainLine> {
    render_lines(explain_facts(design, knot, symmetry, focus, maths), focus, maths)
}

/// Analysis already shows the Validity report. Keep formulae and theory
/// behind its maths switch without changing the facts available to lessons.
pub fn analysis_lines(
    design: &Design,
    knot: &Knot,
    symmetry: &[SymmetryOp],
    focus: Focus,
    maths: bool,
) -> Vec<ExplainLine> {
    let mut facts = explain_facts(design, knot, symmetry, focus, maths);
    facts.retain(|f| match f {
        Fact::ValidityAlternating
        | Fact::ValidityFlip { .. }
        | Fact::ValidityFree { .. }
        | Fact::ValidityOpen { .. }
        | Fact::TerminationParity { .. } => false,
        Fact::StrandCountTheorem { .. }
        | Fact::CrossingCount { .. }
        | Fact::RegionCount { .. }
        | Fact::Parity { .. }
        | Fact::AlternationTheorem
        | Fact::PassOverGrid { .. } => maths,
        _ => true,
    });
    render_lines(facts, focus, maths)
}

fn render_lines(facts: Vec<Fact>, focus: Focus, maths: bool) -> Vec<ExplainLine> {
    facts
        .iter()
        .map(|f| match f {
            Fact::BreakEffect { delta, .. } if !focus.placed => ExplainLine {
                id: "explain-break-removal",
                text: tf("explain-break-removal", &[("delta", Arg::from(-i32::from(delta.signum())))]),
                detail: None,
            },
            _ => ExplainLine { id: f.id(), text: fact_text(f), detail: maths.then(|| fact_detail_text(f)).flatten() },
        })
        .collect()
}

/// The counts caption (short form for the construction-sheet print): `"5 × 7 cells"` and
/// `"1 Strand, 58 Crossings, 37 Regions"`.
pub fn counts_caption(design: &Design, knot: &Knot) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(grid) = design.as_grid() {
        out.push(tf("caption-grid", &[("cols", n(grid.cols)), ("rows", half(grid.rows).into())]));
    }
    let c = knot.counts();
    out.push(tf(
        "caption-counts",
        &[
            ("strands", strands_phrase(c.strands as u32).into()),
            ("crossings", crate::t!("count-crossings", n = c.crossings).into()),
            ("regions", crate::t!("count-regions", n = c.regions).into()),
        ],
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, GridSource, Half};

    #[test]
    fn half_ring_annulus_reads_one_and_a_half() {
        let f = Fact::StrandCountTheorem { theorem: Theorem::AnnulusGcd, p: 1, q: 3, n: Some(Half(3)), value: 3 };
        let text = fact_text(&f);
        assert!(text.contains("1½") && text.contains("gcd(3, 3)"), "{text}");
    }

    /// One of every Fact variant (and every id branch).
    fn every_fact() -> Vec<Fact> {
        let p = Pivot::new(3, 2);
        let mut v = vec![
            Fact::GridSize { cols: 5, rows: Half::half_more(6), primary: 48, secondary: 35, pivots: 58 },
            Fact::StrandCountObserved { value: 3, breaks: 2, plait: Some(1) },
            Fact::StrandCountObserved { value: 1, breaks: 0, plait: None },
            Fact::CrossingCount { p: 5, q: 7, breaks: 0, value: 58 },
            Fact::CrossingCountObserved { value: 12 },
            Fact::RegionCount { value: 37, at_centres: 35, at_corners: 2 },
            Fact::Parity { applies: true, strands: 2, gcd: 1, breaks: 1, holds: true },
            Fact::Parity { applies: false, strands: 2, gcd: 1, breaks: 1, holds: false },
            Fact::MaxStrands { p: 5, q: 7, value: 35 },
            Fact::MonolinearBudget { k: 2, min: 1, max: 58 },
            Fact::AlternationTheorem,
            Fact::PassOverGrid { crossing: CrossingId(0), even: true, diag: Diagonal::Backslash },
            Fact::PassOverGrid { crossing: CrossingId(0), even: false, diag: Diagonal::Slash },
            Fact::PassOverRegion { crossing: CrossingId(3), strand: StrandId(1) },
            Fact::PassOverGlobalFlip,
            Fact::PassFlipped { crossing: CrossingId(3) },
            Fact::BreakMapping {
                pivot: p,
                brk: Break::Horizontal,
                state: EdgeState::WallAcross,
                edge_horizontal: true,
            },
            Fact::BreakMapping { pivot: p, brk: Break::Vertical, state: EdgeState::WallAlong, edge_horizontal: false },
            Fact::BreakEffect { pivot: p, delta: -1 },
            Fact::BreakEffect { pivot: p, delta: 1 },
            Fact::BreakEffect { pivot: p, delta: 0 },
            Fact::BreakPrediction { pivot: p, brk: Break::Horizontal, delta: -1 },
            Fact::BreakPrediction { pivot: p, brk: Break::Vertical, delta: 1 },
            Fact::BreakPrediction { pivot: p, brk: Break::Vertical, delta: 0 },
            Fact::ValidityAlternating,
            Fact::ValidityFlip { crossings: vec![CrossingId(1)] },
            Fact::ValidityFlip { crossings: vec![CrossingId(1), CrossingId(2)] },
            Fact::ValidityFree { crossings: vec![CrossingId(1), CrossingId(2)] },
            Fact::ValidityOpen { strands: vec![StrandId(0)] },
            Fact::TerminationParity { strand: StrandId(0), passes: 7 },
            Fact::SymmetryStatement { op: SymmetryOp::MirrorH, reversing: true },
            Fact::SymmetryStatement { op: SymmetryOp::Rot2, reversing: false },
            Fact::StrandDetail { strand: StrandId(0), passes: 12, over: 6, under: 6, closed: true },
            Fact::StrandDetail { strand: StrandId(1), passes: 5, over: 3, under: 2, closed: false },
        ];
        for theorem in
            [Theorem::PlaitGcd, Theorem::AnnulusGcd, Theorem::FrameGcd, Theorem::LShapeGcd, Theorem::TriangleCount]
        {
            v.push(Fact::StrandCountTheorem { theorem, p: 8, q: 6, n: Some(Half::int(2)), value: 4 });
            v.push(Fact::StrandCountTheorem { theorem, p: 5, q: 7, n: None, value: 1 });
        }
        v.push(Fact::StrandCountTheorem {
            theorem: Theorem::FrameGcd,
            p: 8,
            q: 6,
            n: Some(Half::half_more(1)),
            value: 2,
        });
        for name in [KnownKnot::SolomonsKnot, KnownKnot::Trefoil, KnownKnot::BorromeanRings, KnownKnot::SevenFour] {
            v.push(Fact::KnownKnot { name });
        }
        v
    }

    #[test]
    fn every_fact_has_an_english_template() {
        for f in every_fact() {
            let s = fact_text(&f);
            assert!(!s.is_empty() && !s.starts_with("fact-"), "{} has no template: {s}", f.id());
            assert!(!s.contains("{ $"), "{}: unfilled placeholder in {s:?}", f.id());
            for sub in ["parity-", "effect-", "state-", "dir-", "known-", "strand-", "brk-"] {
                assert!(!s.contains(sub), "{}: untranslated {sub} in {s:?}", f.id());
            }
            if let Some(d) = fact_detail_text(&f) {
                assert!(!d.contains("{ $") && !d.contains("source-"), "{d}");
            }
        }
    }

    #[test]
    fn every_fact_renders_in_hungarian() {
        use crate::i18n::{Lang, with_lang};
        with_lang(Lang::Hu, || {
            for f in every_fact() {
                let s = fact_text(&f);
                assert!(!s.is_empty() && !s.starts_with("fact-"), "{} has no template: {s}", f.id());
                assert!(!s.contains('{'), "{}: unfilled placeholder in {s:?}", f.id());
                assert!(!s.contains("strand"), "{}: English in {s:?}", f.id());
            }
            let t = |f: Fact| fact_text(&f);
            assert_eq!(
                t(Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p: 5, q: 7, n: None, value: 1 }),
                "Egy 5 × 7 cellás fonatnak lnko(5, 7) = 1 szála van."
            );
            assert_eq!(
                t(Fact::BreakPrediction { pivot: Pivot::new(3, 2), brk: Break::Vertical, delta: -1 }),
                "Egy függőleges törés itt két szálat kötne össze."
            );
            assert_eq!(
                t(Fact::StrandDetail { strand: StrandId(2), passes: 12, over: 6, under: 6, closed: false }),
                "3. szál: 12 áthaladás (6 felül, 6 alul), nyitott."
            );
        });
    }

    #[test]
    fn every_fact_renders_in_every_language() {
        // Every Fact in every UI language, its detail line
        // too; the theorem line uses the language's own gcd abbreviation.
        use crate::i18n::{Lang, with_lang};
        for l in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
            with_lang(l, || {
                for f in every_fact() {
                    let s = fact_text(&f);
                    assert!(!s.is_empty() && !s.starts_with("fact-"), "{}: {} has no template: {s}", l.tag(), f.id());
                    assert!(!s.contains('{'), "{}: {}: unfilled placeholder in {s:?}", l.tag(), f.id());
                    assert!(!s.contains("strand") && !s.contains("Crossing"), "{}: English in {s:?}", l.tag());
                    if let Some(d) = fact_detail_text(&f) {
                        assert!(!d.contains('{') && !d.contains("source-"), "{}: {d}", l.tag());
                    }
                }
                let plait =
                    fact_text(&Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p: 5, q: 7, n: None, value: 1 });
                let gcd = match l {
                    Lang::Hu => "lnko(5, 7)",
                    Lang::Cy => "ffcm(5, 7)",
                    Lang::De => "ggT(5, 7)",
                    Lang::Fr => "pgcd(5, 7)",
                    Lang::It => "MCD(5, 7)",
                    Lang::Es => "mcd(5, 7)",
                    Lang::En => "gcd(5, 7)",
                };
                assert!(plait.contains(gcd), "{}: {plait}", l.tag());
            });
        }
        with_lang(Lang::Cy, || {
            assert_eq!(
                fact_text(&Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p: 4, q: 6, n: None, value: 2 }),
                "Mae gan bleth o 4 × 6 cell ffcm(4, 6) = 2 linyn."
            );
            assert_eq!(
                fact_text(&Fact::BreakPrediction { pivot: Pivot::new(3, 2), brk: Break::Vertical, delta: -1 }),
                "Byddai toriad fertigol yma'n uno dau linyn."
            );
        });
    }

    #[test]
    fn templates_follow_08() {
        let t = |f: Fact| fact_text(&f);
        assert_eq!(
            t(Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, p: 5, q: 7, n: None, value: 1 }),
            "A plait of 5 × 7 cells has gcd(5, 7) = 1 strand."
        );
        assert_eq!(t(Fact::CrossingCount { p: 5, q: 7, breaks: 0, value: 58 }), "Crossings: 2·5·7 − 5 − 7 − 0 = 58.");
        assert_eq!(
            t(Fact::MaxStrands { p: 5, q: 7, value: 35 }),
            "The most Strands a 5 × 7 grid can have is 5·7 = 35: one ring in every cell."
        );
        assert_eq!(
            t(Fact::PassOverGrid { crossing: CrossingId(0), even: true, diag: Diagonal::Backslash }),
            "This Pivot is in an even column, so the \\ Pass is over."
        );
        assert_eq!(
            t(Fact::BreakEffect { pivot: Pivot::new(3, 2), delta: -1 }),
            "This Break joined two Strands into one (−1)."
        );
        assert_eq!(t(Fact::KnownKnot { name: KnownKnot::SolomonsKnot }), "This is Solomon's knot.");
        assert_eq!(
            t(Fact::StrandDetail { strand: StrandId(2), passes: 12, over: 6, under: 6, closed: true }),
            "Strand 3: 12 Passes (6 over, 6 under), closed."
        );
        assert_eq!(
            t(Fact::GridSize { cols: 5, rows: Half::half_more(6), primary: 48, secondary: 35, pivots: 58 }),
            "5 × 6½ cells (5 columns, 6½ rows): 48 primary dots, 35 secondary dots, 58 pivots."
        );
    }

    #[test]
    fn panel_order_focus_and_symmetry() {
        let mut d = Design::grid(GridSource::new(5, 7));
        d.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        let k = d.weave().unwrap();
        let lines = explain_lines(&d, &k, &[SymmetryOp::MirrorH], Focus::default(), false);
        let ids: Vec<&str> = lines.iter().map(|l| l.id).collect();
        assert_eq!(ids[0], "fact-grid-size");
        assert!(ids.contains(&"fact-strands-observed"));
        let v = ids.iter().position(|i| *i == "fact-validity-alternating").unwrap();
        assert_eq!(ids[v + 1], "fact-symmetry-reversing", "{ids:?}");
        assert!(!ids.contains(&"fact-max-strands"));
        assert!(explain_lines(&d, &k, &[], Focus::default(), true).iter().any(|l| l.id == "fact-max-strands"));
        // Hovering the Break: mapping and effect come first.
        let f = Focus { pivot: Some(Pivot::new(4, 3)), placed: true, ..Focus::default() };
        let ids: Vec<&str> = explain_lines(&d, &k, &[], f, false).iter().map(|l| l.id).collect();
        assert_eq!(ids[0], "fact-break-mapping");
        assert!(ids[1].starts_with("fact-break-"));
        // Hovering an empty Pivot: the Pass reasons and two predictions.
        let f = Focus { pivot: Some(Pivot::new(2, 1)), strand: Some(0), ..Focus::default() };
        let ids: Vec<&str> = explain_lines(&d, &k, &[], f, true).iter().map(|l| l.id).collect();
        assert_eq!(&ids[..2], &["fact-pass-over-grid", "fact-pass-over-region"], "{ids:?}");
        assert_eq!(ids.iter().filter(|i| **i == "fact-break-predict").count(), 2);
        assert!(ids.contains(&"fact-strand-detail"));
        let maths = explain_lines(&d, &k, &[], Focus::default(), true);
        assert!(maths.iter().any(|l| l.detail.as_deref().is_some_and(|s| s.contains("Gross & Tucker"))));
    }

    #[test]
    fn counts_caption_text() {
        let d = Design::grid(GridSource::new(5, 7));
        let k = d.weave().unwrap();
        assert_eq!(
            counts_caption(&d, &k),
            vec!["5 × 7 cells".to_string(), "1 Strand, 58 Crossings, 60 Regions".to_string()]
        );
    }
}
