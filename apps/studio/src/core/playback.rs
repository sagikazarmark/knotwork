//! Construction playback: Bain's eight steps as
//! layer sets — dots → diagonals → extended diagonals → arches → erase →
//! weave → clean → break — the player's state machine, and the geometry of
//! every layer. Steps 1–7 draw the plait of the same Grid
//! (`Design::without_breaks`); step 8 draws the Design itself.
//!
//! The dots, bands (arches) and Break marks come from knotwork-render's
//! Construction-sheet View, the weave from its Finished View; the diagonals
//! (each live cell's inscribed diamond) and their extensions past the
//! panel's edge are computed here from `Scene.construction`. Pure.

use std::collections::BTreeMap;

use knotwork_core::{Design, Fact, Knot};
use knotwork_geom::{LayoutOptions, Purpose, Scene, Style};
use knotwork_render::{DisplayList, SvgOptions, View, display_list, paint_attrs};

use super::geometry::{P2, RectMm};

/// One drawing layer of the playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlayLayer {
    /// Primary and secondary dots.
    Dots,
    /// 45° diagonals within cells.
    Diagonals,
    /// Diagonals extended past the panel's edge to form points.
    Extensions,
    /// Constant-width arches (the plait's bands).
    Arches,
    /// The woven Ribbons with under-gaps (the finished layers).
    Weave,
    /// Break marks.
    Breaks,
}

impl PlayLayer {
    /// The layer name.
    pub const fn key(self) -> &'static str {
        match self {
            PlayLayer::Dots => "construction/dots",
            PlayLayer::Diagonals => "construction/diagonals",
            PlayLayer::Extensions => "construction/extensions",
            PlayLayer::Arches => "construction/arches",
            PlayLayer::Weave => "finished/under-gaps",
            PlayLayer::Breaks => "construction/breaks",
        }
    }
}

/// One step of the playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstructionStep {
    /// 1–8.
    pub index: u8,
    /// Title message id.
    pub title_id: &'static str,
    /// Caption message id.
    pub caption_id: &'static str,
    /// Layers drawn, bottom first.
    pub layers: &'static [PlayLayer],
    /// Drawn from the plait (`without_breaks`) rather than the Design.
    pub uses_plait: bool,
}

use PlayLayer as L;

/// Bain's eight steps for a Grid Source.
pub const GRID_STEPS: [ConstructionStep; 8] = [
    ConstructionStep {
        index: 1,
        title_id: "construction-step-1",
        caption_id: "construction-step-1-caption",
        layers: &[L::Dots],
        uses_plait: true,
    },
    ConstructionStep {
        index: 2,
        title_id: "construction-step-2",
        caption_id: "construction-step-2-caption",
        layers: &[L::Dots, L::Diagonals],
        uses_plait: true,
    },
    ConstructionStep {
        index: 3,
        title_id: "construction-step-3",
        caption_id: "construction-step-3-caption",
        layers: &[L::Dots, L::Diagonals, L::Extensions],
        uses_plait: true,
    },
    ConstructionStep {
        index: 4,
        title_id: "construction-step-4",
        caption_id: "construction-step-4-caption",
        layers: &[L::Dots, L::Diagonals, L::Extensions, L::Arches],
        uses_plait: true,
    },
    ConstructionStep {
        index: 5,
        title_id: "construction-step-5",
        caption_id: "construction-step-5-caption",
        layers: &[L::Diagonals, L::Extensions, L::Arches],
        uses_plait: true,
    },
    ConstructionStep {
        index: 6,
        title_id: "construction-step-6",
        caption_id: "construction-step-6-caption",
        layers: &[L::Diagonals, L::Extensions, L::Arches, L::Weave],
        uses_plait: true,
    },
    ConstructionStep {
        index: 7,
        title_id: "construction-step-7",
        caption_id: "construction-step-7-caption",
        layers: &[L::Weave],
        uses_plait: true,
    },
    ConstructionStep {
        index: 8,
        title_id: "construction-step-8",
        caption_id: "construction-step-8-caption",
        layers: &[L::Weave, L::Breaks],
        uses_plait: false,
    },
];

/// The step list of a Design's Source: Bain's eight steps for a Grid, none
/// yet for other Sources (a Free graph will supply Mercat's steps).
pub fn construction_steps(design: &Design) -> &'static [ConstructionStep] {
    if design.as_grid().is_some() { &GRID_STEPS } else { &[] }
}

/// The step `n` (1–8), clamped.
pub fn step(n: u8) -> &'static ConstructionStep {
    &GRID_STEPS[usize::from(n.clamp(1, 8)) - 1]
}

/// Playback speed (0.5×, 1×, 2×).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Speed {
    /// 0.5×.
    Half,
    /// 1×.
    #[default]
    One,
    /// 2×.
    Two,
}

impl Speed {
    /// All, in menu order.
    pub const ALL: [Speed; 3] = [Speed::Half, Speed::One, Speed::Two];

    /// Milliseconds per step.
    pub const fn interval_ms(self) -> u32 {
        match self {
            Speed::Half => 5000,
            Speed::One => 2500,
            Speed::Two => 1250,
        }
    }

    /// Form value.
    pub const fn key(self) -> &'static str {
        match self {
            Speed::Half => "0.5",
            Speed::One => "1",
            Speed::Two => "2",
        }
    }
}

/// The player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Playback {
    /// The panel is open.
    pub open: bool,
    /// Current step, 1–8.
    pub step: u8,
    /// Advancing on its own.
    pub playing: bool,
    /// Speed.
    pub speed: Speed,
    /// Start over after step 8.
    pub looping: bool,
    /// "Show the maths": the step's Fact.
    pub maths: bool,
}

impl Default for Playback {
    fn default() -> Self {
        Playback { open: false, step: 1, playing: false, speed: Speed::One, looping: false, maths: false }
    }
}

/// Player inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackAction {
    /// Open the panel at step 1.
    Open,
    /// Close it (and stop).
    Close,
    /// Play (refused with reduced motion: steps change on demand only).
    Play,
    /// Pause.
    Pause,
    /// Next step (pauses).
    Next,
    /// Previous step (pauses).
    Prev,
    /// Go to a step (scrubber; pauses).
    Seek(u8),
    /// Speed.
    SetSpeed(Speed),
    /// Loop on/off.
    SetLoop(bool),
    /// Show the maths on/off.
    SetMaths(bool),
    /// The timer fired.
    Tick,
}

impl Playback {
    /// Applies an input; true when the step changed (the UI announces it).
    pub fn act(&mut self, a: PlaybackAction, reduced_motion: bool) -> bool {
        let before = self.step;
        match a {
            PlaybackAction::Open => {
                *self = Playback { open: true, step: 1, playing: false, ..*self };
            }
            PlaybackAction::Close => {
                self.open = false;
                self.playing = false;
            }
            PlaybackAction::Play => {
                if !reduced_motion && self.open {
                    if self.step >= 8 {
                        self.step = 1;
                    }
                    self.playing = true;
                }
            }
            PlaybackAction::Pause => self.playing = false,
            PlaybackAction::Next => {
                self.playing = false;
                self.step = (self.step + 1).min(8);
            }
            PlaybackAction::Prev => {
                self.playing = false;
                self.step = self.step.saturating_sub(1).max(1);
            }
            PlaybackAction::Seek(n) => {
                self.playing = false;
                self.step = n.clamp(1, 8);
            }
            PlaybackAction::SetSpeed(s) => self.speed = s,
            PlaybackAction::SetLoop(b) => self.looping = b,
            PlaybackAction::SetMaths(b) => self.maths = b,
            PlaybackAction::Tick => {
                if self.playing && !reduced_motion {
                    if self.step < 8 {
                        self.step += 1;
                    } else if self.looping {
                        self.step = 1;
                    }
                    if self.step == 8 && !self.looping {
                        self.playing = false;
                    }
                } else {
                    self.playing = false;
                }
            }
        }
        self.step != before
    }
}

/// One `<path>`: SVG path data and its paint attributes.
#[derive(Clone, Debug, PartialEq)]
pub struct PathDraw {
    /// Path data.
    pub d: String,
    /// `fill`, `stroke`, … as the SVG writer emits them.
    pub attrs: Vec<(&'static str, String)>,
}

/// One layer's paths, with the translation into Scene mm (DisplayLists are
/// origin-shifted; computed layers are already in Scene mm).
#[derive(Clone, Debug, PartialEq)]
pub struct LayerDraw {
    /// Which layer.
    pub layer: PlayLayer,
    /// Add to list coordinates to get Scene mm (`−offset`).
    pub shift: P2,
    /// Paths in draw order.
    pub items: Vec<PathDraw>,
}

/// Everything the player draws for one Design, built once per Design and
/// Style revision.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackData {
    /// The SVG view box, Scene mm (fits every step).
    pub view_box: RectMm,
    layers: BTreeMap<(PlayLayer, bool), LayerDraw>,
    facts: [Vec<Fact>; 8],
}

fn num(v: f64) -> String {
    knotwork_geom::format_number(v, 3)
}

fn list_draw(layer: PlayLayer, list: &DisplayList, construction_only: bool) -> LayerDraw {
    let items = list
        .items
        .iter()
        .filter(|it| !construction_only || it.layer == knotwork_geom::Layer::Construction)
        .map(|it| PathDraw { d: it.d.clone(), attrs: paint_attrs(&it.paint, false) })
        .collect();
    LayerDraw { layer, shift: P2::new(-list.offset.x, -list.offset.y), items }
}

/// Repaints the Skeleton list as the arches of step 4: translucent grey
/// bands of constant width.
fn arches(mut l: LayerDraw) -> LayerDraw {
    for it in &mut l.items {
        it.attrs.retain(|(k, _)| !matches!(*k, "stroke" | "opacity" | "stroke-opacity" | "stroke-dasharray"));
        it.attrs.push(("stroke", "#7a7a7a".to_string()));
        it.attrs.push(("stroke-opacity", "0.4".to_string()));
    }
    l
}

fn list_rect(list: &DisplayList) -> RectMm {
    RectMm {
        x0: -list.offset.x,
        y0: -list.offset.y,
        x1: -list.offset.x + list.size.width,
        y1: -list.offset.y + list.size.height,
    }
}

fn union(a: RectMm, b: RectMm) -> RectMm {
    RectMm { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) }
}

fn construction(dots: bool, breaks: bool, bands: bool, grey_k: u8) -> View {
    View::Construction { dots, breaks, bands, cell_lines: false, grey_k }
}

fn guide_attrs(dashed: bool, width: f64) -> Vec<(&'static str, String)> {
    let mut a = vec![
        ("fill", "none".to_string()),
        ("stroke", "#6b6b6b".to_string()),
        ("stroke-width", num(width)),
        ("stroke-linecap", "round".to_string()),
    ];
    if dashed {
        a.push(("stroke-dasharray", format!("{} {}", num(width * 4.0), num(width * 3.0))));
    }
    a
}

/// The diagonals (each live cell's inscribed diamond, through the midpoints
/// of its sides) and their extensions past the panel's edge: from every
/// diamond corner no neighbouring cell shares, both sides continue outwards
/// by `h·√2` (`h` = half a cell), so that neighbouring extensions meet half
/// a cell outside, between the dots — the "points" of Bain's step 3.
fn diagonals(scene: &Scene) -> (Vec<PathDraw>, Vec<PathDraw>, RectMm) {
    let Some(c) = &scene.construction else { return (Vec::new(), Vec::new(), RectMm::default()) };
    let h = c.cell_mm / 2.0;
    let w = (c.cell_mm * 0.03).max(0.15);
    let key = |p: P2| ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64);
    let mut count: BTreeMap<(i64, i64), u32> = BTreeMap::new();
    let mut diag = Vec::new();
    let mut ext = Vec::new();
    let mut rect = RectMm { x0: f64::INFINITY, y0: f64::INFINITY, x1: f64::NEG_INFINITY, y1: f64::NEG_INFINITY };
    let mut grow = |p: P2| {
        rect = union(rect, RectMm { x0: p.x, y0: p.y, x1: p.x, y1: p.y });
    };
    let corners = |q: knotwork_geom::kurbo::Point| {
        let o = P2::new(q.x, q.y);
        [P2::new(o.x + h, o.y), P2::new(o.x, o.y - h), P2::new(o.x - h, o.y), P2::new(o.x, o.y + h)]
    };
    for q in &c.secondary_dots {
        for v in corners(*q) {
            *count.entry(key(v)).or_default() += 1;
        }
    }
    for q in &c.secondary_dots {
        let vs = corners(*q);
        let d = format!(
            "M{} {}L{} {}L{} {}L{} {}Z",
            num(vs[0].x),
            num(vs[0].y),
            num(vs[1].x),
            num(vs[1].y),
            num(vs[2].x),
            num(vs[2].y),
            num(vs[3].x),
            num(vs[3].y)
        );
        diag.push(PathDraw { d, attrs: guide_attrs(false, w) });
        for (i, v) in vs.iter().enumerate() {
            if count.get(&key(*v)) != Some(&1) {
                continue;
            }
            // The two sides arriving at v come from the neighbouring corners.
            for n in [vs[(i + 1) % 4], vs[(i + 3) % 4]] {
                let (dx, dy) = (v.x - n.x, v.y - n.y);
                let len = dx.hypot(dy);
                let k = h * std::f64::consts::SQRT_2 / len;
                let e = P2::new(v.x + dx * k, v.y + dy * k);
                grow(e);
                ext.push(PathDraw {
                    d: format!("M{} {}L{} {}", num(v.x), num(v.y), num(e.x), num(e.y)),
                    attrs: guide_attrs(true, w),
                });
            }
        }
    }
    (diag, ext, rect)
}

impl PlaybackData {
    /// Lays out the plait and the Design and builds every layer. Grid
    /// Designs only.
    pub fn build(design: &Design, style: &Style) -> Result<PlaybackData, String> {
        if design.as_grid().is_none() {
            return Err("construction playback needs a Grid".into());
        }
        let plait_design = design.without_breaks();
        let style = super::scene_prep::style(style, design);
        let weave = |d: &Design| -> Result<(Knot, Scene), String> {
            let k = d.weave().map_err(|e| e.to_string())?;
            let s = super::scene_prep::prepare(&k, d, &style, Purpose::Screen, true, LayoutOptions::default())
                .map_err(|e| e.to_string())?;
            Ok((k, s))
        };
        let (plait_knot, plait) = weave(&plait_design)?;
        let (knot, full) = weave(design)?;
        let opts = SvgOptions { xml_decl: false, pretty: false, generator: None, ..SvgOptions::default() };
        let list = |s: &Scene, v: &View| display_list(s, v, &style, &opts).map_err(|e| e.to_string());
        let grey = style.construction.grey_k.max(35);
        let dots = list(&plait, &construction(true, false, false, grey))?;
        // The arches: every band at the Ribbon's Width, not yet woven — the
        // plait's centrelines without under-gaps, in translucent grey so that
        // the crossings show both bands.
        let bands =
            list(&plait, &View::Skeleton { under_gap: knotwork_render::UnderGap::None, width_mm: plait.width_mm })?;
        let weave_plait = list(&plait, &View::finished())?;
        let weave_full = list(&full, &View::finished())?;
        let breaks = list(&full, &construction(false, true, false, 60))?;
        let (diag, ext, ext_rect) = diagonals(&plait);
        let mut view_box = list_rect(&dots);
        for l in [&bands, &weave_plait, &weave_full, &breaks] {
            view_box = union(view_box, list_rect(l));
        }
        if ext_rect.x0.is_finite() {
            view_box = union(view_box, ext_rect);
        }
        let pad = 0.03 * view_box.width().max(view_box.height());
        let view_box =
            RectMm { x0: view_box.x0 - pad, y0: view_box.y0 - pad, x1: view_box.x1 + pad, y1: view_box.y1 + pad };
        let mut layers = BTreeMap::new();
        layers.insert((L::Dots, true), list_draw(L::Dots, &dots, true));
        layers.insert((L::Diagonals, true), LayerDraw { layer: L::Diagonals, shift: P2::default(), items: diag });
        layers.insert((L::Extensions, true), LayerDraw { layer: L::Extensions, shift: P2::default(), items: ext });
        layers.insert((L::Arches, true), arches(list_draw(L::Arches, &bands, false)));
        layers.insert((L::Weave, true), list_draw(L::Weave, &weave_plait, false));
        layers.insert((L::Weave, false), list_draw(L::Weave, &weave_full, false));
        layers.insert((L::Breaks, false), list_draw(L::Breaks, &breaks, true));
        let facts = step_facts(&plait_design, &plait_knot, design, &knot);
        Ok(PlaybackData { view_box, layers, facts })
    }

    /// The layers of step `n`, bottom first.
    pub fn step(&self, n: u8) -> Vec<&LayerDraw> {
        let s = step(n);
        s.layers
            .iter()
            .filter_map(|l| {
                // Every guide comes from the plait, the Break marks from the
                // Design; the weave from whichever the step draws.
                let plait = match l {
                    L::Weave => s.uses_plait,
                    L::Breaks => false,
                    _ => true,
                };
                self.layers.get(&(*l, plait))
            })
            .collect()
    }

    /// The Facts "show the maths" adds at step `n`.
    pub fn facts(&self, n: u8) -> &[Fact] {
        &self.facts[usize::from(n.clamp(1, 8)) - 1]
    }
}

/// `fact-grid-size` at 1, `fact-crossings` at 2,
/// `fact-alternation-theorem` at 6, the plait's strand count at 7, the
/// Design's strand count and parity at 8.
fn step_facts(plait_design: &Design, plait: &Knot, design: &Design, knot: &Knot) -> [Vec<Fact>; 8] {
    let p = plait.explain(plait_design).facts;
    let f = knot.explain(design).facts;
    let pick =
        |facts: &[Fact], want: fn(&Fact) -> bool| -> Vec<Fact> { facts.iter().filter(|x| want(x)).cloned().collect() };
    [
        pick(&p, |x| matches!(x, Fact::GridSize { .. })),
        pick(&p, |x| matches!(x, Fact::CrossingCount { .. } | Fact::CrossingCountObserved { .. })),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![Fact::AlternationTheorem],
        pick(&p, |x| matches!(x, Fact::StrandCountTheorem { .. } | Fact::StrandCountObserved { .. })),
        pick(&f, |x| {
            matches!(x, Fact::StrandCountTheorem { .. } | Fact::StrandCountObserved { .. } | Fact::Parity { .. })
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, FreeSource, GridSource, Pivot};

    #[test]
    fn layer_sets_follow_the_08_table() {
        let keys = |n: u8| step(n).layers.iter().map(|l| l.key()).collect::<Vec<_>>();
        assert_eq!(keys(1), ["construction/dots"]);
        assert_eq!(keys(2), ["construction/dots", "construction/diagonals"]);
        assert_eq!(keys(3), ["construction/dots", "construction/diagonals", "construction/extensions"]);
        assert_eq!(
            keys(4),
            ["construction/dots", "construction/diagonals", "construction/extensions", "construction/arches"]
        );
        // 5: − dots.
        assert_eq!(keys(5), ["construction/diagonals", "construction/extensions", "construction/arches"]);
        // 6: + under-gaps.
        assert_eq!(
            keys(6),
            ["construction/diagonals", "construction/extensions", "construction/arches", "finished/under-gaps"]
        );
        // 7: finished only; 8: + Break marks on the Design.
        assert_eq!(keys(7), ["finished/under-gaps"]);
        assert_eq!(keys(8), ["finished/under-gaps", "construction/breaks"]);
        assert!(GRID_STEPS.iter().take(7).all(|s| s.uses_plait) && !GRID_STEPS[7].uses_plait);
        for (i, s) in GRID_STEPS.iter().enumerate() {
            assert_eq!(usize::from(s.index), i + 1);
            assert_eq!(s.title_id, format!("construction-step-{}", i + 1));
            assert_eq!(s.caption_id, format!("construction-step-{}-caption", i + 1));
        }
        assert!(construction_steps(&Design::free(FreeSource::polygon(3, 20.0))).is_empty());
    }

    #[test]
    fn steps_one_to_seven_are_the_plait() {
        let mut d = Design::grid(GridSource::new(4, 3));
        d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
        d.set_break(Pivot::new(4, 3), Break::Vertical).unwrap();
        let style = Style::default();
        let a = PlaybackData::build(&d, &style).unwrap();
        let b = PlaybackData::build(&d.without_breaks(), &style).unwrap();
        for n in 1..=7 {
            assert_eq!(a.step(n), b.step(n), "step {n}");
            let got: Vec<PlayLayer> = a.step(n).iter().map(|l| l.layer).collect();
            assert_eq!(got, step(n).layers, "step {n} draws its layers");
            assert!(a.step(n).iter().all(|l| !l.items.is_empty()), "step {n} draws something");
        }
        assert_ne!(a.step(8), b.step(8), "step 8 is the Design");
        assert!(!a.step(8)[1].items.is_empty(), "Break marks");
        assert!(b.step(8)[1].items.is_empty(), "the plait has none");
        assert_eq!(a.step(1)[0].items.len(), 2, "primary and secondary dots, one path each");
        // Diagonals: one diamond per cell; extensions: 2 per border corner of a diamond.
        assert_eq!(a.step(2)[1].items.len(), 12);
        assert_eq!(a.step(3)[2].items.len(), 2 * 2 * (4 + 3));
        assert!(matches!(a.facts(1), [Fact::GridSize { .. }]));
        assert!(matches!(a.facts(6), [Fact::AlternationTheorem]));
        assert!(matches!(a.facts(7), [Fact::StrandCountTheorem { .. }]));
        assert!(a.facts(8).iter().any(|f| matches!(f, Fact::StrandCountObserved { .. })));
    }

    #[test]
    fn player_steps_plays_loops_and_respects_reduced_motion() {
        let mut p = Playback::default();
        assert!(!p.act(PlaybackAction::Open, false));
        assert!(p.open && p.step == 1);
        p.act(PlaybackAction::Play, true);
        assert!(!p.playing, "reduced motion: steps change on demand only");
        assert!(!p.act(PlaybackAction::Tick, true));
        p.act(PlaybackAction::Play, false);
        assert!(p.playing);
        for n in 2..=8 {
            assert!(p.act(PlaybackAction::Tick, false));
            assert_eq!(p.step, n);
        }
        assert!(!p.playing, "stops at 8 without loop");
        p.act(PlaybackAction::SetLoop(true), false);
        p.act(PlaybackAction::Play, false);
        assert_eq!(p.step, 1, "play from the end restarts");
        p.act(PlaybackAction::Seek(8), false);
        assert!(!p.playing, "scrubbing pauses");
        p.act(PlaybackAction::Play, false);
        p.step = 8;
        p.act(PlaybackAction::Tick, false);
        assert_eq!((p.step, p.playing), (1, true), "loops");
        p.act(PlaybackAction::Prev, false);
        assert_eq!(p.step, 1);
        p.act(PlaybackAction::Next, false);
        assert_eq!(p.step, 2);
        p.act(PlaybackAction::Close, false);
        assert!(!p.open && !p.playing);
    }
}
