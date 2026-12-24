//! `Document ↔ DocumentDto`: the only place the file shape meets in-memory types.
//! Reading validates limits, parity and id references; writing sorts
//! and attaches preserved unknown keys.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{
    Axis, Border, BorderPath, BorderSource, Break, Capsule, CapsulePlacement, Cell, CornerStyle, DartRef, Design,
    EdgeEnd, EdgeRef, EdgeState, FitPolicy, FreeEdge, FreeEdgeId, FreeSource, FreeVertex, FreeVertexId, GridSource,
    Half, Hand, LatticeExtent, LatticeKind, LatticeSource, Pivot, Placement, PolarKind, PolarSource, Port, PortJoin,
    PortLink, Side, SideSet, Source, StitchParams, StrandFingerprint, StrandOverride, Termination, TerminationKind,
    UnitRef, WeaveMode, Wrap,
};
use knotwork_geom::{
    AlParams, Bevel, BiarcParams, Colouring, ConstructionStyle, CurveFamily, Cusp, Deformation, Depth, Ease, Effects,
    Envelope, FillPattern, FlowField, Kerb, MetaOffset, Ornament, Paint, Palette, PatternKind, Quantity, Rgb, Rgba,
    Ring, StrokeStyle, Style, Swell, Taper, TbParams, Unit, VariableWidth, WidthProfile, WidthStop,
};
use semver::Version;
use serde_json::Value;

use crate::document::{Document, Ext};
use crate::dto::*;
use crate::{Error, FORMAT_VERSION, Notice, limits};

// ───────────────────────────── shared helpers ─────────────────────────────

/// Reading context: collects preserved data and notices.
pub(crate) struct Rx {
    pub ext: Ext,
    pub notices: Vec<Notice>,
}

impl Rx {
    pub(crate) fn new() -> Rx {
        Rx { ext: Ext::default(), notices: Vec::new() }
    }

    fn keep(&mut self, path: &str, m: Map) {
        self.ext.keep(path, m);
    }

    fn unknown(&mut self, path: &str, raw: Value) {
        let kind = match &raw {
            Value::String(s) => s.clone(),
            v => kind_of(v).or_else(|| v.get("ref").and_then(Value::as_str)).unwrap_or("?").to_owned(),
        };
        self.notices.push(Notice::UnknownKind { path: path.to_owned(), kind });
        self.ext.unknown.insert(path.to_owned(), raw);
    }
}

/// `#rrggbb` when opaque, else `#rrggbbaa` (lowercase): [`Rgba::hex`].
pub fn rgba_hex(c: Rgba) -> String {
    c.hex()
}

fn rgb_hex(c: Rgb) -> String {
    rgba_hex(c.opaque())
}

fn parse_rgba(s: &str, path: &str) -> Result<Rgba, Error> {
    if !s.bytes().skip(1).all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::invalid(path, format!("bad colour {s:?}")));
    }
    Rgba::parse_hex(s).ok_or_else(|| Error::invalid(path, format!("bad colour {s:?} (want #rrggbb or #rrggbbaa)")))
}

fn parse_rgb(s: &str, path: &str) -> Result<Rgb, Error> {
    if s.len() != 7 || !s.bytes().skip(1).all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::invalid(path, format!("bad colour {s:?} (want #rrggbb)")));
    }
    Rgb::parse_hex(s).ok_or_else(|| Error::invalid(path, format!("bad colour {s:?}")))
}

fn finite(v: Num, path: &str) -> Result<f64, Error> {
    if v.0.is_finite() { Ok(v.0) } else { Err(Error::invalid(path, "non-finite number")) }
}

fn join(path: &str, key: &str) -> String {
    let mut s = String::with_capacity(path.len() + key.len() + 1);
    s.push_str(path);
    s.push('/');
    s.push_str(key);
    s
}

// ───────────────────────────── quantities ─────────────────────────────

pub(crate) fn q_to_dto(q: Quantity, ext: &Ext, path: &str) -> QuantityDto {
    let (unit, dpi) = match q.unit {
        Unit::Mm => (UnitDto::Mm, None),
        Unit::In => (UnitDto::In, None),
        Unit::Pt => (UnitDto::Pt, None),
        Unit::Px { dpi } => (UnitDto::Px, Some(Num(dpi))),
        Unit::CellRatio => (UnitDto::Cell, None),
        Unit::WidthRatio => (UnitDto::Width, None),
        Unit::Stitch => (UnitDto::Stitch, None),
    };
    QuantityDto { value: Num(q.value), unit, dpi, ext: ext.fields_at(path) }
}

pub(crate) fn q_from_dto(d: QuantityDto, rx: &mut Rx, path: &str) -> Result<Quantity, Error> {
    let value = finite(d.value, path)?;
    let unit = match (d.unit, d.dpi) {
        (UnitDto::Px, Some(dpi)) => {
            let dpi = finite(dpi, path)?;
            if dpi <= 0.0 {
                return Err(Error::invalid(path, "dpi must be positive"));
            }
            Unit::Px { dpi }
        }
        (UnitDto::Px, None) => return Err(Error::invalid(path, "\"px\" requires a sibling \"dpi\"")),
        (_, Some(_)) => return Err(Error::invalid(path, "\"dpi\" is only allowed with \"px\"")),
        (UnitDto::Mm, None) => Unit::Mm,
        (UnitDto::In, None) => Unit::In,
        (UnitDto::Pt, None) => Unit::Pt,
        (UnitDto::Cell, None) => Unit::CellRatio,
        (UnitDto::Width, None) => Unit::WidthRatio,
        (UnitDto::Stitch, None) => Unit::Stitch,
    };
    rx.keep(path, d.ext);
    Ok(Quantity { value, unit })
}

/// An absolute length in mm (accepts mm, in, pt).
fn mm_from_dto(d: QuantityDto, rx: &mut Rx, path: &str) -> Result<f64, Error> {
    let q = q_from_dto(d, rx, path)?;
    match q.unit {
        Unit::Mm => Ok(q.value),
        Unit::In => Ok(q.value * 25.4),
        Unit::Pt => Ok(q.value * 25.4 / 72.0),
        _ => Err(Error::invalid(path, "expected an absolute length (mm, in or pt)")),
    }
}

fn meta_offset_to_dto(m: MetaOffset, ext: &Ext, path: &str) -> MetaOffsetDto {
    match m {
        MetaOffset::Auto => MetaOffsetDto::Auto(AutoTag::Auto),
        MetaOffset::Mm(mm) => MetaOffsetDto::Fixed(q_to_dto(Quantity::mm(mm), ext, path)),
        MetaOffset::Ratio(r) => MetaOffsetDto::Ratio(Num(r)),
    }
}

fn meta_offset_from_dto(d: MetaOffsetDto, rx: &mut Rx, path: &str) -> Result<MetaOffset, Error> {
    Ok(match d {
        MetaOffsetDto::Auto(_) => MetaOffset::Auto,
        MetaOffsetDto::Fixed(q) => MetaOffset::Mm(mm_from_dto(q, rx, path)?),
        MetaOffsetDto::Ratio(r) => {
            let r = finite(r, path)?;
            if !(0.0..=0.45).contains(&r) {
                return Err(Error::invalid(path, "a meta-point offset ratio is between 0 and 0.45 of the edge"));
            }
            MetaOffset::Ratio(r)
        }
    })
}

// ───────────────────────────── variable width ─────────────────────────────

fn ease_to_dto(e: Ease) -> EaseDto {
    match e {
        Ease::Linear => EaseDto::Linear,
        Ease::Smooth => EaseDto::Smooth,
    }
}

fn ease_from_dto(e: EaseDto) -> Ease {
    match e {
        EaseDto::Linear => Ease::Linear,
        EaseDto::Smooth => Ease::Smooth,
    }
}

/// Variable width → DTO; `None` for the default (constant) value.
fn variable_width_to_dto(v: &VariableWidth, ext: &Ext, path: &str) -> Option<VariableWidthDto> {
    if *v == VariableWidth::default() && ext.fields_at(path).is_empty() {
        return None;
    }
    let p = |k: &str| join(path, k);
    let mut strands = StrMap(
        v.strands
            .iter()
            .map(|(fp, prof)| {
                let pp = join(&p("strands"), fp);
                let dto = WidthProfileDto {
                    stops: prof.stops.iter().map(|s| [Num(s.t), Num(s.factor)]).collect(),
                    ease: ease_to_dto(prof.ease),
                    ext: ext.fields_at(&pp),
                };
                (fp.clone(), dto)
            })
            .collect(),
    );
    strands.sort();
    Some(VariableWidthDto {
        taper: v.taper.map(|t| TaperDto {
            length: q_to_dto(t.length, ext, &join(&p("taper"), "length")),
            tip: Num(t.tip),
            ease: ease_to_dto(t.ease),
            run_offs: t.run_offs,
            ext: ext.fields_at(&p("taper")),
        }),
        swell: v.swell.map(|s| SwellDto { amount: Num(s.amount), ext: ext.fields_at(&p("swell")) }),
        strands,
        ext: ext.fields_at(path),
    })
}

fn variable_width_from_dto(d: VariableWidthDto, rx: &mut Rx, path: &str) -> Result<VariableWidth, Error> {
    let p = |k: &str| join(path, k);
    let taper = match d.taper {
        None => None,
        Some(t) => {
            let tp = p("taper");
            let tip = finite(t.tip, &join(&tp, "tip"))?;
            if !(0.05..=1.0).contains(&tip) {
                return Err(Error::invalid(join(&tp, "tip"), "must be 0.05..=1"));
            }
            let length = q_from_dto(t.length, rx, &join(&tp, "length"))?;
            if length.value < 0.0 {
                return Err(Error::invalid(join(&tp, "length"), "must not be negative"));
            }
            rx.keep(&tp, t.ext);
            Some(Taper { length, tip, ease: ease_from_dto(t.ease), run_offs: t.run_offs })
        }
    };
    let swell = match d.swell {
        None => None,
        Some(s) => {
            let amount = finite(s.amount, &p("swell/amount"))?;
            if !(-0.6..=0.6).contains(&amount) {
                return Err(Error::invalid(p("swell/amount"), "must be -0.6..=0.6"));
            }
            rx.keep(&p("swell"), s.ext);
            Some(Swell { amount })
        }
    };
    let mut strands = BTreeMap::new();
    for (fp, prof) in d.strands.0 {
        let pp = join(&p("strands"), &fp);
        if fp.parse::<StrandFingerprint>().is_err() {
            return Err(Error::invalid(&pp, "bad strand fingerprint"));
        }
        let mut stops = Vec::with_capacity(prof.stops.len());
        let mut last = f64::NEG_INFINITY;
        for (i, [t, f]) in prof.stops.into_iter().enumerate() {
            let sp = format!("{pp}/stops/{i}");
            let (t, factor) = (finite(t, &sp)?, finite(f, &sp)?);
            if !(0.0..=1.0).contains(&t) || t < last {
                return Err(Error::invalid(&sp, "t must be 0..=1 and increasing"));
            }
            if !(0.05..=3.0).contains(&factor) {
                return Err(Error::invalid(&sp, "factor must be 0.05..=3"));
            }
            last = t;
            stops.push(WidthStop { t, factor });
        }
        rx.keep(&pp, prof.ext);
        strands.insert(fp, WidthProfile { stops, ease: ease_from_dto(prof.ease) });
    }
    rx.keep(path, d.ext);
    Ok(VariableWidth { taper, swell, strands })
}

// ───────────────────────────── effects ─────────────────────────────

fn pattern_to_dto(f: &FillPattern, ext: &Ext, path: &str) -> FillPatternDto {
    if let Some(v) = ext.unknown.get(path) {
        return FillPatternDto::Unknown(v.clone());
    }
    let body = PatternDto {
        angle_deg: Num(f.angle_deg),
        spacing: q_to_dto(f.spacing, ext, &join(path, "spacing")),
        weight: q_to_dto(f.weight, ext, &join(path, "weight")),
        ink: rgba_hex(f.ink),
        ext: ext.fields_at(path),
    };
    match f.kind {
        PatternKind::Hatch => FillPatternDto::Hatch(body),
        PatternKind::CrossHatch => FillPatternDto::CrossHatch(body),
        PatternKind::Dots => FillPatternDto::Dots(body),
        PatternKind::Checker => FillPatternDto::Checker(body),
    }
}

fn pattern_from_dto(d: FillPatternDto, rx: &mut Rx, path: &str) -> Result<Option<FillPattern>, Error> {
    let (kind, b) = match d {
        FillPatternDto::Hatch(b) => (PatternKind::Hatch, b),
        FillPatternDto::CrossHatch(b) => (PatternKind::CrossHatch, b),
        FillPatternDto::Dots(b) => (PatternKind::Dots, b),
        FillPatternDto::Checker(b) => (PatternKind::Checker, b),
        FillPatternDto::Unknown(raw) => {
            rx.unknown(path, raw);
            return Ok(None);
        }
    };
    let angle_deg = finite(b.angle_deg, &join(path, "angle_deg"))?;
    let spacing = q_from_dto(b.spacing, rx, &join(path, "spacing"))?;
    let weight = q_from_dto(b.weight, rx, &join(path, "weight"))?;
    if spacing.value <= 0.0 || weight.value <= 0.0 {
        return Err(Error::invalid(path, "spacing and weight must be positive"));
    }
    let ink = parse_rgba(&b.ink, &join(path, "ink"))?;
    rx.keep(path, b.ext);
    Ok(Some(FillPattern { kind, angle_deg, spacing, weight, ink }))
}

/// Effects → DTO; `None` for the default (no effects).
fn effects_to_dto(e: &Effects, ext: &Ext, path: &str) -> Option<EffectsDto> {
    let p = |k: &str| join(path, k);
    let unknown = |k: &str| ext.unknown.get(&p(k)).map(|v| FillPatternDto::Unknown(v.clone()));
    if e.is_none()
        && ext.fields_at(path).is_empty()
        && unknown("ribbon_pattern").is_none()
        && unknown("region_pattern").is_none()
    {
        return None;
    }
    Some(EffectsDto {
        ribbon_pattern: e
            .ribbon_pattern
            .as_ref()
            .map(|f| pattern_to_dto(f, ext, &p("ribbon_pattern")))
            .or_else(|| unknown("ribbon_pattern")),
        region_pattern: e
            .region_pattern
            .as_ref()
            .map(|f| pattern_to_dto(f, ext, &p("region_pattern")))
            .or_else(|| unknown("region_pattern")),
        bevel: e.bevel.map(|b| BevelDto { depth: Num(b.depth), steps: b.steps, ext: ext.fields_at(&p("bevel")) }),
        depth: e.depth.map(|d| DepthDto {
            shadow: Num(d.shadow),
            highlight: Num(d.highlight),
            levels: d.levels,
            ext: ext.fields_at(&p("depth")),
        }),
        ext: ext.fields_at(path),
    })
}

fn effects_from_dto(d: EffectsDto, rx: &mut Rx, path: &str) -> Result<Effects, Error> {
    let p = |k: &str| join(path, k);
    let unit = |v: Num, k: &str| -> Result<f64, Error> {
        let x = finite(v, k)?;
        if (0.0..=1.0).contains(&x) { Ok(x) } else { Err(Error::invalid(k, "must be 0..=1")) }
    };
    let steps = |n: u8, k: &str| -> Result<u8, Error> {
        if (1..=8).contains(&n) { Ok(n) } else { Err(Error::invalid(k, "must be 1..=8")) }
    };
    let ribbon_pattern = match d.ribbon_pattern {
        Some(f) => pattern_from_dto(f, rx, &p("ribbon_pattern"))?,
        None => None,
    };
    let region_pattern = match d.region_pattern {
        Some(f) => pattern_from_dto(f, rx, &p("region_pattern"))?,
        None => None,
    };
    let bevel = match d.bevel {
        Some(b) => {
            let bp = p("bevel");
            let v = Bevel { depth: unit(b.depth, &join(&bp, "depth"))?, steps: steps(b.steps, &join(&bp, "steps"))? };
            rx.keep(&bp, b.ext);
            Some(v)
        }
        None => None,
    };
    let depth = match d.depth {
        Some(x) => {
            let dp = p("depth");
            let v = Depth {
                shadow: unit(x.shadow, &join(&dp, "shadow"))?,
                highlight: unit(x.highlight, &join(&dp, "highlight"))?,
                levels: steps(x.levels, &join(&dp, "levels"))?,
            };
            rx.keep(&dp, x.ext);
            Some(v)
        }
        None => None,
    };
    rx.keep(path, d.ext);
    Ok(Effects { ribbon_pattern, region_pattern, bevel, depth })
}

// ───────────────────────────── deformation ─────────────────────────────

fn pair(p: [f64; 2]) -> [Num; 2] {
    [Num(p[0]), Num(p[1])]
}

fn deformation_to_dto(d: &Deformation, ext: &Ext, path: &str) -> DeformationDto {
    if let Some(v) = ext.unknown.get(path) {
        return DeformationDto::Unknown(v.clone());
    }
    match d {
        Deformation::Envelope(e) => DeformationDto::Envelope(EnvelopeDto {
            corners: e.corners.map(pair),
            top: e.top.map(pair),
            right: e.right.map(pair),
            bottom: e.bottom.map(pair),
            left: e.left.map(pair),
            ext: ext.fields_at(path),
        }),
        Deformation::Arc { bend_deg } => {
            DeformationDto::Arc(ArcWarpDto { bend_deg: Num(*bend_deg), ext: ext.fields_at(path) })
        }
        Deformation::Flow(f) => DeformationDto::Flow(FlowFieldDto {
            cols: f.cols,
            rows: f.rows,
            displacement: f.displacement_mm.iter().map(|d| pair(*d)).collect(),
            ext: ext.fields_at(path),
        }),
    }
}

fn deformation_from_dto(d: DeformationDto, rx: &mut Rx, path: &str) -> Result<Option<Deformation>, Error> {
    let pts = |v: &[[Num; 2]], p: &str| -> Result<Vec<[f64; 2]>, Error> {
        v.iter().map(|q| Ok([finite(q[0], p)?, finite(q[1], p)?])).collect()
    };
    Ok(Some(match d {
        DeformationDto::Envelope(e) => {
            let two = |v: &[[Num; 2]; 2], k: &str| -> Result<[[f64; 2]; 2], Error> {
                let v = pts(v, &join(path, k))?;
                Ok([v[0], v[1]])
            };
            let c = pts(&e.corners, &join(path, "corners"))?;
            let env = Envelope {
                corners: [c[0], c[1], c[2], c[3]],
                top: two(&e.top, "top")?,
                right: two(&e.right, "right")?,
                bottom: two(&e.bottom, "bottom")?,
                left: two(&e.left, "left")?,
            };
            rx.keep(path, e.ext);
            Deformation::Envelope(env)
        }
        DeformationDto::Arc(a) => {
            let bend_deg = finite(a.bend_deg, &join(path, "bend_deg"))?;
            if !(-300.0..=300.0).contains(&bend_deg) {
                return Err(Error::invalid(join(path, "bend_deg"), "must be -300..=300"));
            }
            rx.keep(path, a.ext);
            Deformation::Arc { bend_deg }
        }
        DeformationDto::Flow(f) => {
            if !(2..=64).contains(&f.cols) || !(2..=64).contains(&f.rows) {
                return Err(Error::invalid(path, "cols and rows must be 2..=64"));
            }
            if f.displacement.len() != (f.cols * f.rows) as usize {
                return Err(Error::invalid(join(path, "displacement"), "expected cols × rows entries"));
            }
            let displacement_mm = pts(&f.displacement, &join(path, "displacement"))?;
            rx.keep(path, f.ext);
            Deformation::Flow(FlowField { cols: f.cols, rows: f.rows, displacement_mm })
        }
        DeformationDto::Unknown(v) => {
            rx.unknown(path, v);
            return Ok(None);
        }
    }))
}

// ───────────────────────────── ornament ─────────────────────────────

fn ornament_to_dto(o: &Ornament, ext: &Ext, path: &str) -> OrnamentDto {
    if let Some(v) = ext.unknown.get(path) {
        return OrnamentDto::Unknown(v.clone());
    }
    match o {
        Ornament::Ring(r) => OrnamentDto::Ring(Box::new(RingDto {
            radius: r.radius.map(|q| q_to_dto(q, ext, &join(path, "radius"))),
            width: Some(q_to_dto(r.width, ext, &join(path, "width"))),
            colour: r.colour.map(rgba_hex),
            ext: ext.fields_at(path),
        })),
    }
}

fn ornament_from_dto(d: OrnamentDto, rx: &mut Rx, path: &str) -> Result<Option<Ornament>, Error> {
    Ok(Some(match d {
        OrnamentDto::Ring(r) => {
            let radius = r.radius.map(|q| q_from_dto(q, rx, &join(path, "radius"))).transpose()?;
            let width = match r.width {
                Some(q) => q_from_dto(q, rx, &join(path, "width"))?,
                None => Ring::default().width,
            };
            if width.value <= 0.0 {
                return Err(Error::invalid(join(path, "width"), "must be positive"));
            }
            if radius.is_some_and(|q| q.value < 0.0) {
                return Err(Error::invalid(join(path, "radius"), "must not be negative"));
            }
            let colour = r.colour.as_deref().map(|c| parse_rgba(c, &join(path, "colour"))).transpose()?;
            rx.keep(path, r.ext);
            Ornament::Ring(Ring { radius, width, colour })
        }
        OrnamentDto::Unknown(v) => {
            rx.unknown(path, v);
            return Ok(None);
        }
    }))
}

// ───────────────────────────── style ─────────────────────────────

fn paint_to_str(p: Paint) -> String {
    match p {
        Paint::Colour(c) => rgba_hex(c),
        Paint::Background => "background".into(),
        Paint::Strand => "strand".into(),
    }
}

fn paint_from_str(s: &str, path: &str) -> Result<Paint, Error> {
    match s {
        "background" => Ok(Paint::Background),
        "strand" => Ok(Paint::Strand),
        _ => parse_rgba(s, path).map(Paint::Colour),
    }
}

fn kerb_to_dto(k: &Kerb, ext: &Ext, path: &str) -> KerbDto {
    KerbDto {
        width: q_to_dto(k.width, ext, &join(path, "width")),
        colour: paint_to_str(k.colour),
        ext: ext.fields_at(path),
    }
}

fn kerb_from_dto(d: KerbDto, rx: &mut Rx, path: &str) -> Result<Kerb, Error> {
    let width = q_from_dto(d.width, rx, &join(path, "width"))?;
    let colour = paint_from_str(&d.colour, &join(path, "colour"))?;
    rx.keep(path, d.ext);
    Ok(Kerb { width, colour })
}

fn fp_map_to_dto(m: &BTreeMap<String, Rgba>) -> StrMap<String> {
    let mut s = StrMap(m.iter().map(|(k, v)| (k.clone(), rgba_hex(*v))).collect());
    s.sort();
    s
}

fn fp_map_from_dto(m: StrMap<String>, path: &str) -> Result<BTreeMap<String, Rgba>, Error> {
    m.0.into_iter()
        .map(|(k, v)| {
            let p = join(path, &k);
            if k.parse::<StrandFingerprint>().is_err() {
                return Err(Error::invalid(&p, "bad strand fingerprint"));
            }
            Ok((k, parse_rgba(&v, &p)?))
        })
        .collect()
}

const PALETTES: [(&str, Palette); 4] = [
    ("knot.okabe_ito", Palette::OkabeIto),
    ("knot.tol_bright", Palette::TolBright),
    ("knot.high_contrast", Palette::HighContrast),
    ("knot.greys", Palette::Greys),
];

/// Style → DTO, attaching preserved data from `ext` under `path`.
pub(crate) fn style_to_dto(s: &Style, ext: &Ext, path: &str) -> StyleDto {
    let p = |k: &str| join(path, k);
    let raw = |k: &str| ext.unknown.get(&p(k)).cloned();
    let curve_family = match raw("curve_family") {
        Some(v) => Some(CurveFamilyDto::Unknown(v)),
        None => s.family.map(|f| match f {
            CurveFamily::TangentBezier(tb) => CurveFamilyDto::TangentBezier(TangentBezierDto {
                user_scale: Num(tb.user_scale),
                blend: tb.blend,
                blend_weight: Num(tb.blend_weight),
                meta_offset: meta_offset_to_dto(tb.meta_offset, ext, &p("curve_family/meta_offset")),
                ext: ext.fields_at(&p("curve_family")),
            }),
            CurveFamily::ArcLine(al) => CurveFamilyDto::ArcLine(ArcLineDto {
                turn_radius: q_to_dto(al.turn_radius, ext, &p("curve_family/turn_radius")),
                pointed_corners: al.pointed_corners,
                ext: ext.fields_at(&p("curve_family")),
            }),
            CurveFamily::Biarc(bi) => CurveFamilyDto::Biarc(BiarcDto {
                meta_offset: meta_offset_to_dto(bi.meta_offset, ext, &p("curve_family/meta_offset")),
                ext: ext.fields_at(&p("curve_family")),
            }),
        }),
    };
    let cusp = match raw("cusp") {
        Some(v) => CuspDto::Unknown(v),
        None => match s.cusp {
            Cusp::Pointed => CuspDto::Pointed,
            Cusp::Ogee => CuspDto::Ogee,
            Cusp::Round { r } => {
                CuspDto::Round(RoundCuspDto { r: Some(q_to_dto(r, ext, &p("cusp/r"))), ext: ext.fields_at(&p("cusp")) })
            }
            Cusp::Polygonal { n } => CuspDto::Polygonal(PolygonalCuspDto { n, ext: ext.fields_at(&p("cusp")) }),
        },
    };
    let sp = p("stroke");
    let stroke = match raw("stroke") {
        Some(v) => StrokeDto::Unknown(v),
        None => match &s.stroke {
            StrokeStyle::Ribbon { outline } => StrokeDto::Ribbon(RibbonStrokeDto {
                outline: outline.as_ref().map(|k| kerb_to_dto(k, ext, &join(&sp, "outline"))),
                ext: ext.fields_at(&sp),
            }),
            StrokeStyle::DoubleLine { kerb, separator } => StrokeDto::DoubleLine(DoubleLineStrokeDto {
                kerb: kerb_to_dto(kerb, ext, &join(&sp, "kerb")),
                separator: separator.as_ref().map(|k| kerb_to_dto(k, ext, &join(&sp, "separator"))),
                ext: ext.fields_at(&sp),
            }),
            StrokeStyle::Stacked { outlines } => StrokeDto::Stacked(StackedStrokeDto {
                outlines: outlines
                    .iter()
                    .enumerate()
                    .map(|(i, k)| kerb_to_dto(k, ext, &format!("{sp}/outlines/{i}")))
                    .collect(),
                ext: ext.fields_at(&sp),
            }),
            StrokeStyle::Centreline { width_mm } => StrokeDto::Centreline(CentrelineStrokeDto {
                width: q_to_dto(Quantity::mm(*width_mm), ext, &join(&sp, "width")),
                ext: ext.fields_at(&sp),
            }),
        },
    };
    let cp = p("colouring");
    let colouring = match raw("colouring") {
        Some(v) => ColouringDto::Unknown(v),
        None => match &s.colouring {
            Colouring::Single(c) => {
                ColouringDto::Single(SingleColouringDto { colour: rgba_hex(*c), ext: ext.fields_at(&cp) })
            }
            Colouring::PerStrand { overrides } => ColouringDto::PerStrand(PerStrandColouringDto {
                overrides: fp_map_to_dto(overrides),
                ext: ext.fields_at(&cp),
            }),
            Colouring::PerBraid => ColouringDto::PerBraid(PerBraidColouringDto { ext: ext.fields_at(&cp) }),
            Colouring::Region { a, b, strands } => ColouringDto::Region(RegionColouringDto {
                a: rgba_hex(*a),
                b: rgba_hex(*b),
                strands: rgba_hex(*strands),
                ext: ext.fields_at(&cp),
            }),
            Colouring::Custom { map, fallback } => ColouringDto::Custom(CustomColouringDto {
                map: fp_map_to_dto(map),
                fallback: rgba_hex(*fallback),
                ext: ext.fields_at(&cp),
            }),
        },
    };
    let palette = match raw("palette") {
        Some(Value::Object(m)) => {
            let mut dto: PaletteDto = serde_json::from_value(Value::Object(m)).unwrap_or(PaletteDto {
                reference: None,
                colours: None,
                ext: Map::new(),
            });
            dto.ext.sort_keys();
            dto
        }
        _ => {
            let (reference, colours) = match &s.palette {
                Palette::Custom(cs) => (None, Some(cs.iter().map(|c| rgb_hex(*c)).collect())),
                named => (PALETTES.iter().find(|(_, p)| p == named).map(|(id, _)| (*id).to_owned()), None),
            };
            PaletteDto { reference, colours, ext: ext.fields_at(&p("palette")) }
        }
    };
    let c = &s.construction;
    StyleDto {
        preset: None,
        cell_size: q_to_dto(s.cell, ext, &p("cell_size")),
        curve_family,
        width: q_to_dto(s.width, ext, &p("width")),
        gap: q_to_dto(s.gap, ext, &p("gap")),
        cusp,
        crossing_angle_deg: Num(s.crossing_angle_deg),
        crossing_slide: Num(s.slide),
        sharpen_corners: s.sharpen_corners,
        stroke,
        colouring,
        palette,
        background: s.background.map(rgba_hex),
        construction: ConstructionDto {
            grey_k: c.grey_k,
            dots: c.dots,
            breaks: c.breaks,
            bands: c.bands,
            cell_lines: c.cell_lines,
            ext: ext.fields_at(&p("construction")),
        },
        variable_width: variable_width_to_dto(&s.variable_width, ext, &p("variable_width")),
        deformation: match (&s.deformation, ext.unknown.get(&p("deformation"))) {
            (_, Some(v)) => Some(DeformationDto::Unknown(v.clone())),
            (Some(d), None) => Some(deformation_to_dto(d, ext, &p("deformation"))),
            (None, None) => None,
        },
        effects: effects_to_dto(&s.effects, ext, &p("effects")),
        ornament: match (&s.ornament, ext.unknown.get(&p("ornament"))) {
            (_, Some(v)) => Some(OrnamentDto::Unknown(v.clone())),
            (Some(o), None) => Some(ornament_to_dto(o, ext, &p("ornament"))),
            (None, None) => None,
        },
        ext: ext.fields_at(path),
    }
}

/// DTO → Style. Unknown union members fall back to the Style default for that part
/// and are preserved in `rx.ext.unknown`.
pub(crate) fn style_from_dto(d: StyleDto, rx: &mut Rx, path: &str) -> Result<Style, Error> {
    let p = |k: &str| join(path, k);
    let def = Style::default();
    let family = match d.curve_family {
        None => None,
        Some(CurveFamilyDto::TangentBezier(tb)) => {
            let fp = p("curve_family");
            let meta_offset = meta_offset_from_dto(tb.meta_offset, rx, &join(&fp, "meta_offset"))?;
            let params = TbParams {
                user_scale: finite(tb.user_scale, &fp)?,
                blend: tb.blend,
                blend_weight: finite(tb.blend_weight, &fp)?,
                meta_offset,
            };
            rx.keep(&fp, tb.ext);
            Some(CurveFamily::TangentBezier(params))
        }
        Some(CurveFamilyDto::ArcLine(al)) => {
            let fp = p("curve_family");
            let params = AlParams {
                turn_radius: q_from_dto(al.turn_radius, rx, &join(&fp, "turn_radius"))?,
                pointed_corners: al.pointed_corners,
            };
            rx.keep(&fp, al.ext);
            Some(CurveFamily::ArcLine(params))
        }
        Some(CurveFamilyDto::Biarc(bi)) => {
            let fp = p("curve_family");
            let meta_offset = meta_offset_from_dto(bi.meta_offset, rx, &join(&fp, "meta_offset"))?;
            rx.keep(&fp, bi.ext);
            Some(CurveFamily::Biarc(BiarcParams { meta_offset }))
        }
        Some(CurveFamilyDto::Unknown(v)) => {
            rx.unknown(&p("curve_family"), v);
            None
        }
    };
    let cusp = match d.cusp {
        CuspDto::Pointed => Cusp::Pointed,
        CuspDto::Ogee => Cusp::Ogee,
        CuspDto::Round(r) => {
            let r_q = match r.r {
                Some(q) => q_from_dto(q, rx, &p("cusp/r"))?,
                None => Quantity::cell(0.34),
            };
            rx.keep(&p("cusp"), r.ext);
            Cusp::Round { r: r_q }
        }
        CuspDto::Polygonal(pg) => {
            if pg.n == 0 {
                return Err(Error::invalid(p("cusp/n"), "must be at least 1"));
            }
            rx.keep(&p("cusp"), pg.ext);
            Cusp::Polygonal { n: pg.n }
        }
        CuspDto::Unknown(v) => {
            rx.unknown(&p("cusp"), v);
            def.cusp
        }
    };
    let sp = p("stroke");
    let stroke = match d.stroke {
        StrokeDto::Ribbon(r) => {
            let outline = r.outline.map(|k| kerb_from_dto(k, rx, &join(&sp, "outline"))).transpose()?;
            rx.keep(&sp, r.ext);
            StrokeStyle::Ribbon { outline }
        }
        StrokeDto::DoubleLine(dl) => {
            let kerb = kerb_from_dto(dl.kerb, rx, &join(&sp, "kerb"))?;
            let separator = dl.separator.map(|k| kerb_from_dto(k, rx, &join(&sp, "separator"))).transpose()?;
            rx.keep(&sp, dl.ext);
            StrokeStyle::DoubleLine { kerb, separator }
        }
        StrokeDto::Stacked(st) => {
            if st.outlines.len() > 4 {
                return Err(Error::invalid(join(&sp, "outlines"), "at most four outlines"));
            }
            let outlines = st
                .outlines
                .into_iter()
                .enumerate()
                .map(|(i, k)| kerb_from_dto(k, rx, &format!("{sp}/outlines/{i}")))
                .collect::<Result<_, _>>()?;
            rx.keep(&sp, st.ext);
            StrokeStyle::Stacked { outlines }
        }
        StrokeDto::Centreline(c) => {
            let width_mm = mm_from_dto(c.width, rx, &join(&sp, "width"))?;
            rx.keep(&sp, c.ext);
            StrokeStyle::Centreline { width_mm }
        }
        StrokeDto::Unknown(v) => {
            rx.unknown(&sp, v);
            def.stroke.clone()
        }
    };
    let cp = p("colouring");
    let colouring = match d.colouring {
        ColouringDto::Single(c) => {
            let col = parse_rgba(&c.colour, &join(&cp, "colour"))?;
            rx.keep(&cp, c.ext);
            Colouring::Single(col)
        }
        ColouringDto::PerStrand(c) => {
            let overrides = fp_map_from_dto(c.overrides, &join(&cp, "overrides"))?;
            rx.keep(&cp, c.ext);
            Colouring::PerStrand { overrides }
        }
        ColouringDto::PerBraid(c) => {
            rx.keep(&cp, c.ext);
            Colouring::PerBraid
        }
        ColouringDto::Region(c) => {
            let out = Colouring::Region {
                a: parse_rgba(&c.a, &join(&cp, "a"))?,
                b: parse_rgba(&c.b, &join(&cp, "b"))?,
                strands: parse_rgba(&c.strands, &join(&cp, "strands"))?,
            };
            rx.keep(&cp, c.ext);
            out
        }
        ColouringDto::Custom(c) => {
            let out = Colouring::Custom {
                map: fp_map_from_dto(c.map, &join(&cp, "map"))?,
                fallback: parse_rgba(&c.fallback, &join(&cp, "fallback"))?,
            };
            rx.keep(&cp, c.ext);
            out
        }
        ColouringDto::Unknown(v) => {
            rx.unknown(&cp, v);
            def.colouring.clone()
        }
    };
    let pp = p("palette");
    let palette = match (&d.palette.reference, &d.palette.colours) {
        (Some(r), None) => match PALETTES.iter().find(|(id, _)| id == r) {
            Some((_, pal)) => {
                rx.keep(&pp, d.palette.ext);
                pal.clone()
            }
            None => {
                let raw = serde_json::to_value(&d.palette).map_err(|e| Error::invalid(&pp, e.to_string()))?;
                rx.unknown(&pp, raw);
                def.palette.clone()
            }
        },
        (None, Some(cs)) => {
            let cs = cs
                .iter()
                .enumerate()
                .map(|(i, c)| parse_rgb(c, &format!("{pp}/colours/{i}")))
                .collect::<Result<Vec<_>, _>>()?;
            rx.keep(&pp, d.palette.ext);
            Palette::Custom(cs)
        }
        _ => return Err(Error::invalid(&pp, "expected exactly one of \"ref\" and \"colours\"")),
    };
    let background = d.background.as_deref().map(|b| parse_rgba(b, &p("background"))).transpose()?;
    let c = d.construction;
    if c.grey_k > 100 {
        return Err(Error::invalid(p("construction/grey_k"), "must be 0..=100"));
    }
    rx.keep(&p("construction"), c.ext);
    let variable_width = match d.variable_width {
        Some(v) => variable_width_from_dto(v, rx, &p("variable_width"))?,
        None => VariableWidth::default(),
    };
    let deformation = match d.deformation {
        Some(x) => deformation_from_dto(x, rx, &p("deformation"))?,
        None => None,
    };
    let effects = match d.effects {
        Some(e) => effects_from_dto(e, rx, &p("effects"))?,
        None => Effects::default(),
    };
    let ornament = match d.ornament {
        Some(o) => ornament_from_dto(o, rx, &p("ornament"))?,
        None => None,
    };
    let style = Style {
        family,
        width: q_from_dto(d.width, rx, &p("width"))?,
        gap: q_from_dto(d.gap, rx, &p("gap"))?,
        cell: q_from_dto(d.cell_size, rx, &p("cell_size"))?,
        cusp,
        crossing_angle_deg: finite(d.crossing_angle_deg, &p("crossing_angle_deg"))?,
        slide: finite(d.crossing_slide, &p("crossing_slide"))?,
        sharpen_corners: d.sharpen_corners,
        colouring,
        stroke,
        palette,
        background,
        construction: ConstructionStyle {
            grey_k: c.grey_k,
            dots: c.dots,
            breaks: c.breaks,
            bands: c.bands,
            cell_lines: c.cell_lines,
        },
        variable_width,
        deformation,
        effects,
        ornament,
    };
    rx.keep(path, d.ext);
    Ok(style)
}

/// Parses a Style from the `style` JSON shape (preset values, inline snapshots).
/// Unknown kinds fall back to defaults; unknown keys are dropped.
pub(crate) fn style_from_value(v: Value, path: &str) -> Result<Style, Error> {
    let dto: StyleDto = serde_json::from_value(v).map_err(|e| Error::invalid(path, e.to_string()))?;
    style_from_dto(dto, &mut Rx::new(), path)
}

// ───────────────────────────── grid ─────────────────────────────

/// Decomposes a mask set into rectangles: maximal runs per row, merged downwards
/// while consecutive rows have the identical run; sorted by `(row, col)`.
pub fn mask_rects(masks: &BTreeSet<Cell>) -> Vec<[u32; 4]> {
    let mut done: Vec<[u32; 4]> = Vec::new();
    let mut open: Vec<[u32; 4]> = Vec::new();
    let mut it = masks.iter().peekable();
    while let Some(first) = it.peek().copied() {
        let row = first.row;
        let mut runs: Vec<(u32, u32)> = Vec::new();
        while let Some(c) = it.peek().copied() {
            if c.row != row {
                break;
            }
            it.next();
            match runs.last_mut() {
                Some((c0, w)) if *c0 + *w == c.col => *w += 1,
                _ => runs.push((c.col, 1)),
            }
        }
        let mut next = Vec::with_capacity(runs.len());
        for (c0, w) in runs {
            match open.iter().position(|o| o[0] == c0 && o[2] == w && o[1] + o[3] == row) {
                Some(i) => {
                    let mut o = open.swap_remove(i);
                    o[3] += 1;
                    next.push(o);
                }
                None => next.push([c0, row, w, 1]),
            }
        }
        done.append(&mut open);
        open = next;
    }
    done.append(&mut open);
    done.sort_by_key(|r| (r[1], r[0]));
    done
}

const SIDE_LETTERS: [(Side, &str); 4] = [(Side::N, "n"), (Side::E, "e"), (Side::S, "s"), (Side::W, "w")];

fn grid_to_dto(g: &GridSource, ext: &Ext) -> GridSourceDto {
    let border = match g.border {
        Border::Closed => BorderDto::Closed,
        Border::Open { sides } => BorderDto::Open(
            SIDE_LETTERS.iter().filter(|(s, _)| sides.contains(*s)).map(|(_, l)| (*l).to_owned()).collect(),
        ),
    };
    GridSourceDto {
        cols: g.cols,
        rows: Num(g.rows.to_f64()),
        border,
        breaks: g
            .breaks
            .iter()
            .filter_map(|(p, b)| match b {
                Break::None => None,
                Break::Horizontal => Some(BreakDto(p.x, p.y, BreakDir::H)),
                Break::Vertical => Some(BreakDto(p.x, p.y, BreakDir::V)),
            })
            .collect(),
        masks: mask_rects(&g.masks),
        stitch: g.stitch.map(|s| StitchDto {
            cell: s.cell_stitches,
            width: s.width_stitches,
            gap: s.gap_stitches,
            ext: ext.fields_at("/design/source/stitch"),
        }),
        ext: ext.fields_at("/design/source"),
    }
}

fn grid_from_dto(d: GridSourceDto, rx: &mut Rx) -> Result<GridSource, Error> {
    const P: &str = "/design/source";
    if d.cols == 0 {
        return Err(Error::invalid(join(P, "cols"), "must be at least 1"));
    }
    if d.cols > limits::MAX_GRID {
        return Err(Error::Limit { what: "grid cols", max: u64::from(limits::MAX_GRID) });
    }
    let rows = Half::from_f64(d.rows.0)
        .filter(|h| h.0 > 0)
        .ok_or_else(|| Error::invalid(join(P, "rows"), "must be a positive whole or half number"))?;
    if rows.ceil() > limits::MAX_GRID {
        return Err(Error::Limit { what: "grid rows", max: u64::from(limits::MAX_GRID) });
    }
    let max_breaks = 2 * u64::from(d.cols) * u64::from(rows.ceil());
    if d.breaks.len() as u64 > max_breaks {
        return Err(Error::Limit { what: "breaks", max: max_breaks });
    }
    if d.masks.len() > limits::MAX_MASK_RECTS {
        return Err(Error::Limit { what: "mask rectangles", max: limits::MAX_MASK_RECTS as u64 });
    }
    let border = match d.border {
        BorderDto::Closed => Border::Closed,
        BorderDto::Open(letters) => {
            let mut sides = SideSet::NONE;
            for l in &letters {
                let side = SIDE_LETTERS
                    .iter()
                    .find(|(_, s)| s == l)
                    .map(|(side, _)| *side)
                    .ok_or_else(|| Error::invalid(join(P, "border"), format!("unknown side {l:?}")))?;
                sides.insert(side);
            }
            Border::Open { sides }
        }
    };
    let mut g = GridSource::with_rows(d.cols, rows);
    g.border = border;
    for (i, r) in d.masks.iter().enumerate() {
        let [c0, r0, w, h] = *r;
        if w == 0 || h == 0 || c0.saturating_add(w) > d.cols || r0.saturating_add(h) > rows.ceil() {
            return Err(Error::invalid(format!("{P}/masks/{i}"), "rectangle empty or outside the grid"));
        }
        for row in r0..r0 + h {
            for col in c0..c0 + w {
                g.masks.insert(Cell::new(col, row));
            }
        }
    }
    for (i, b) in d.breaks.iter().enumerate() {
        let p = Pivot::new(b.0, b.1);
        let brk = match b.2 {
            BreakDir::H => Break::Horizontal,
            BreakDir::V => Break::Vertical,
        };
        let path = format!("{P}/breaks/{i}");
        if g.breaks.insert(p, brk).is_some() {
            return Err(Error::invalid(path, "duplicate Break"));
        }
        g.check_pivot(p).map_err(|e| Error::invalid(path, e.to_string()))?;
    }
    if let Some(s) = d.stitch {
        g.stitch = Some(StitchParams { cell_stitches: s.cell, width_stitches: s.width, gap_stitches: s.gap });
        rx.keep(&join(P, "stitch"), s.ext);
    }
    g.validate().map_err(|e| Error::invalid(P, e.to_string()))?;
    rx.keep(P, d.ext);
    Ok(g)
}

// ───────────────────────────── polar and lattice ─────────────────────────────

/// Expands mask rectangles into cells, each accepted by `ok`.
fn masks_from_rects(rects: &[[u32; 4]], path: &str, ok: impl Fn(Cell) -> bool) -> Result<BTreeSet<Cell>, Error> {
    if rects.len() > limits::MAX_MASK_RECTS {
        return Err(Error::Limit { what: "mask rectangles", max: limits::MAX_MASK_RECTS as u64 });
    }
    let mut out = BTreeSet::new();
    for (i, r) in rects.iter().enumerate() {
        let [c0, r0, w, h] = *r;
        let bad = || Error::invalid(format!("{path}/masks/{i}"), "rectangle empty or outside the source");
        if w == 0 || h == 0 || c0.checked_add(w).is_none() || r0.checked_add(h).is_none() {
            return Err(bad());
        }
        if u64::from(w) * u64::from(h) > u64::from(limits::MAX_GRID) * u64::from(limits::MAX_GRID) {
            return Err(bad());
        }
        for row in r0..r0 + h {
            for col in c0..c0 + w {
                let c = Cell::new(col, row);
                if !ok(c) {
                    return Err(bad());
                }
                out.insert(c);
            }
        }
    }
    Ok(out)
}

fn polar_to_dto(p: &PolarSource, ext: &Ext) -> PolarSourceDto {
    const P: &str = "/design/source";
    let (kind, k) = match p.kind {
        PolarKind::Annulus => ("annulus", None),
        PolarKind::Disc => ("disc", None),
        PolarKind::Rosette { k } => ("rosette", Some(k)),
    };
    PolarSourceDto {
        sectors: p.sectors,
        rings: Num(p.rings.to_f64()),
        shape: PolarShapeDto { kind: kind.into(), k, ext: ext.fields_at(&join(P, "shape")) },
        breaks: p
            .breaks
            .iter()
            .filter_map(|(q, b)| match b {
                Break::None => None,
                Break::Horizontal => Some(PolarBreakDto(q.x, q.y, PolarBreakDir::T)),
                Break::Vertical => Some(PolarBreakDto(q.x, q.y, PolarBreakDir::R)),
            })
            .collect(),
        masks: mask_rects(&p.masks),
        ext: ext.fields_at(P),
    }
}

fn polar_from_dto(d: PolarSourceDto, rx: &mut Rx) -> Result<PolarSource, Error> {
    const P: &str = "/design/source";
    if d.sectors < 3 {
        return Err(Error::invalid(join(P, "sectors"), "must be at least 3"));
    }
    if d.sectors > limits::MAX_GRID {
        return Err(Error::Limit { what: "polar sectors", max: u64::from(limits::MAX_GRID) });
    }
    let rings = Half::from_f64(d.rings.0)
        .filter(|h| h.0 > 0)
        .ok_or_else(|| Error::invalid(join(P, "rings"), "must be a positive whole or half number"))?;
    if rings.ceil() > limits::MAX_GRID {
        return Err(Error::Limit { what: "polar rings", max: u64::from(limits::MAX_GRID) });
    }
    let kind = match (d.shape.kind.as_str(), d.shape.k) {
        ("annulus", None) => PolarKind::Annulus,
        ("disc", None) => PolarKind::Disc,
        ("rosette", Some(k)) => PolarKind::Rosette { k },
        ("rosette", None) => return Err(Error::invalid(join(P, "shape/k"), "a rosette needs k")),
        (other, _) => {
            return Err(Error::invalid(join(P, "shape/kind"), format!("unknown polar shape {other:?}")));
        }
    };
    let max_breaks = 2 * u64::from(d.sectors) * u64::from(rings.ceil());
    if d.breaks.len() as u64 > max_breaks {
        return Err(Error::Limit { what: "breaks", max: max_breaks });
    }
    let mut p = PolarSource { kind, ..PolarSource::annulus(d.sectors, rings) };
    p.masks = masks_from_rects(&d.masks, P, |c| p.can_mask(c))?;
    let src = Source::Polar(p.clone());
    for (i, b) in d.breaks.iter().enumerate() {
        let q = Pivot::new(b.0, b.1);
        let brk = match b.2 {
            PolarBreakDir::T => Break::Horizontal,
            PolarBreakDir::R => Break::Vertical,
        };
        let path = format!("{P}/breaks/{i}");
        if p.breaks.insert(q, brk).is_some() {
            return Err(Error::invalid(path, "duplicate Break"));
        }
        src.check_pivot(q).map_err(|e| Error::invalid(path, e.to_string()))?;
    }
    p.validate().map_err(|e| Error::invalid(P, e.to_string()))?;
    rx.keep(&join(P, "shape"), d.shape.ext);
    rx.keep(P, d.ext);
    Ok(p)
}

fn lattice_kind_to_dto(k: &LatticeKind, ext: &Ext, path: &str) -> LatticeKindDto {
    let plain = |kind: &str| LatticeKindDto { kind: kind.into(), base: None, wrap: None, ext: ext.fields_at(path) };
    match k {
        LatticeKind::Square => plain("square"),
        LatticeKind::Tri => plain("tri"),
        LatticeKind::Hex => plain("hex"),
        LatticeKind::Tilted => plain("tilted"),
        LatticeKind::Wrapped { base, wrap } => {
            let wpath = join(path, "wrap");
            let (kind, axis) = match wrap {
                Wrap::Torus => ("torus", None),
                Wrap::Cylinder { axis: Axis::X } => ("cylinder", Some("x".to_owned())),
                Wrap::Cylinder { axis: Axis::Y } => ("cylinder", Some("y".to_owned())),
            };
            LatticeKindDto {
                kind: "wrapped".into(),
                base: Some(Box::new(lattice_kind_to_dto(base, ext, &join(path, "base")))),
                wrap: Some(WrapDto { kind: kind.into(), axis, ext: ext.fields_at(&wpath) }),
                ext: ext.fields_at(path),
            }
        }
        // `LatticeKind` is non-exhaustive; a future kind gets its spelling with its constructor.
        _ => plain("unknown"),
    }
}

fn lattice_kind_from_dto(d: LatticeKindDto, path: &str, depth: u32, rx: &mut Rx) -> Result<LatticeKind, Error> {
    let k = match (d.kind.as_str(), d.base, d.wrap) {
        ("square", None, None) => LatticeKind::Square,
        ("tri", None, None) => LatticeKind::Tri,
        ("hex", None, None) => LatticeKind::Hex,
        ("tilted", None, None) => LatticeKind::Tilted,
        ("wrapped", Some(base), Some(w)) if depth == 0 => {
            let wpath = join(path, "wrap");
            let wrap = match (w.kind.as_str(), w.axis.as_deref()) {
                ("torus", None) => Wrap::Torus,
                ("cylinder", Some("x")) => Wrap::Cylinder { axis: Axis::X },
                ("cylinder", Some("y")) => Wrap::Cylinder { axis: Axis::Y },
                _ => return Err(Error::invalid(wpath, "expected { kind: torus } or { kind: cylinder, axis: x|y }")),
            };
            rx.keep(&wpath, w.ext);
            let base = lattice_kind_from_dto(*base, &join(path, "base"), depth + 1, rx)?;
            LatticeKind::Wrapped { base: Box::new(base), wrap }
        }
        (kind, _, _) => return Err(Error::invalid(path, format!("unsupported lattice {kind:?}"))),
    };
    rx.keep(path, d.ext);
    Ok(k)
}

fn extent_to_dto(e: LatticeExtent, ext: &Ext, path: &str) -> LatticeExtentDto {
    let mut d = LatticeExtentDto {
        kind: String::new(),
        cols: None,
        rows: None,
        side: None,
        a: None,
        b: None,
        radius: None,
        ext: ext.fields_at(path),
    };
    match e {
        LatticeExtent::Rect { cols, rows } => (d.kind, d.cols, d.rows) = ("rect".into(), Some(cols), Some(rows)),
        LatticeExtent::Triangle { side } => (d.kind, d.side) = ("triangle".into(), Some(side)),
        LatticeExtent::Parallelogram { a, b } => (d.kind, d.a, d.b) = ("parallelogram".into(), Some(a), Some(b)),
        LatticeExtent::Hexagon { radius } => (d.kind, d.radius) = ("hexagon".into(), Some(radius)),
    }
    d
}

fn extent_from_dto(d: LatticeExtentDto, path: &str, rx: &mut Rx) -> Result<LatticeExtent, Error> {
    let only = |set: &[bool]| {
        [d.cols.is_some(), d.rows.is_some(), d.side.is_some(), d.a.is_some(), d.b.is_some(), d.radius.is_some()]
            .iter()
            .filter(|x| **x)
            .count()
            == set.iter().filter(|x| **x).count()
    };
    let e = match (d.kind.as_str(), d.cols, d.rows, d.side, d.a, d.b, d.radius) {
        ("rect", Some(cols), Some(rows), ..) if only(&[true, true]) => LatticeExtent::Rect { cols, rows },
        ("triangle", _, _, Some(side), ..) if only(&[true]) => LatticeExtent::Triangle { side },
        ("parallelogram", _, _, _, Some(a), Some(b), _) if only(&[true, true]) => LatticeExtent::Parallelogram { a, b },
        ("hexagon", .., Some(radius)) if only(&[true]) => LatticeExtent::Hexagon { radius },
        (kind, ..) => return Err(Error::invalid(path, format!("malformed or unknown extent {kind:?}"))),
    };
    let side = match e {
        LatticeExtent::Rect { cols, rows } => cols.max(rows),
        LatticeExtent::Triangle { side } => side,
        LatticeExtent::Parallelogram { a, b } => a.max(b),
        LatticeExtent::Hexagon { radius } => radius.saturating_mul(2).saturating_add(1),
    };
    if side > limits::MAX_GRID {
        return Err(Error::Limit { what: "lattice side", max: u64::from(limits::MAX_GRID) });
    }
    rx.keep(path, d.ext);
    Ok(e)
}

fn lattice_to_dto(l: &LatticeSource, ext: &Ext) -> LatticeSourceDto {
    const P: &str = "/design/source";
    let relative = l.has_relative_breaks();
    LatticeSourceDto {
        lattice: lattice_kind_to_dto(&l.lattice, ext, &join(P, "lattice")),
        extent: extent_to_dto(l.extent, ext, &join(P, "extent")),
        breaks: l
            .breaks
            .iter()
            .filter_map(|(q, b)| {
                let dir = match (b, relative) {
                    (Break::None, _) => return None,
                    (Break::Horizontal, false) => LatticeBreakDir::H,
                    (Break::Vertical, false) => LatticeBreakDir::V,
                    (Break::Horizontal, true) => LatticeBreakDir::A,
                    (Break::Vertical, true) => LatticeBreakDir::X,
                };
                Some(LatticeBreakDto(q.x, q.y, dir))
            })
            .collect(),
        masks: mask_rects(&l.masks),
        ext: ext.fields_at(P),
    }
}

fn lattice_from_dto(d: LatticeSourceDto, rx: &mut Rx) -> Result<LatticeSource, Error> {
    const P: &str = "/design/source";
    let lattice = lattice_kind_from_dto(d.lattice, &join(P, "lattice"), 0, rx)?;
    let extent = extent_from_dto(d.extent, &join(P, "extent"), rx)?;
    let mut l = LatticeSource::new(lattice, extent);
    l.validate().map_err(|e| Error::invalid(P, e.to_string()))?;
    let relative = l.has_relative_breaks();
    if d.breaks.len() > limits::MAX_GRID as usize * limits::MAX_GRID as usize {
        return Err(Error::Limit { what: "breaks", max: u64::from(limits::MAX_GRID) * u64::from(limits::MAX_GRID) });
    }
    l.masks = masks_from_rects(&d.masks, P, |c| l.contains(c))?;
    for (i, b) in d.breaks.iter().enumerate() {
        let q = Pivot::new(b.0, b.1);
        let path = format!("{P}/breaks/{i}");
        let brk = match (b.2, relative) {
            (LatticeBreakDir::H, false) | (LatticeBreakDir::A, true) => Break::Horizontal,
            (LatticeBreakDir::V, false) | (LatticeBreakDir::X, true) => Break::Vertical,
            (_, true) => return Err(Error::invalid(path, "tri and hex Breaks are \"a\" (along) or \"x\" (across)")),
            (_, false) => return Err(Error::invalid(path, "square-lattice Breaks are \"h\" or \"v\"")),
        };
        if l.breaks.insert(q, brk).is_some() {
            return Err(Error::invalid(path, "duplicate Break"));
        }
        l.check_pivot(q).map_err(|e| Error::invalid(path, e.to_string()))?;
    }
    rx.keep(P, d.ext);
    Ok(l)
}

// ───────────────────────────── free graph ─────────────────────────────

fn parse_id(s: &str, prefix: char, path: &str) -> Result<u32, Error> {
    let digits = s.strip_prefix(prefix).ok_or_else(|| Error::invalid(path, format!("id {s:?} must be {prefix}<n>")))?;
    let canonical =
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && (digits == "0" || !digits.starts_with('0'));
    if !canonical {
        return Err(Error::invalid(path, format!("id {s:?} must be {prefix}<n>")));
    }
    digits.parse().map_err(|_| Error::invalid(path, format!("id {s:?} out of range")))
}

fn state_to_dto(s: EdgeState) -> EdgeStateDto {
    match s {
        EdgeState::Cross => EdgeStateDto::Cross,
        EdgeState::Flip => EdgeStateDto::Flip,
        EdgeState::WallAlong => EdgeStateDto::WallAlong,
        EdgeState::WallAcross => EdgeStateDto::WallAcross,
    }
}

fn state_from_dto(s: EdgeStateDto) -> EdgeState {
    match s {
        EdgeStateDto::Cross => EdgeState::Cross,
        EdgeStateDto::Flip => EdgeState::Flip,
        EdgeStateDto::WallAlong => EdgeState::WallAlong,
        EdgeStateDto::WallAcross => EdgeState::WallAcross,
    }
}

fn free_to_dto(f: &FreeSource, ext: &Ext) -> FreeSourceDto {
    FreeSourceDto {
        units: "mm".into(),
        vertices: f
            .vertices
            .iter()
            .map(|(id, v)| {
                let sid = format!("v{}", id.0);
                FreeVertexDto {
                    at: [Num(v.pos[0]), Num(v.pos[1])],
                    pinned: v.pinned,
                    ext: ext.fields_at(&format!("/design/source/vertices/{sid}")),
                    id: sid,
                }
            })
            .collect(),
        edges: f
            .edges
            .iter()
            .map(|(id, e)| {
                let sid = format!("e{}", id.0);
                FreeEdgeDto {
                    from: format!("v{}", e.a.0),
                    to: format!("v{}", e.b.0),
                    state: state_to_dto(e.state),
                    bend: e.bend,
                    ext: ext.fields_at(&format!("/design/source/edges/{sid}")),
                    id: sid,
                }
            })
            .collect(),
        ext: ext.fields_at("/design/source"),
    }
}

fn free_from_dto(d: FreeSourceDto, rx: &mut Rx) -> Result<FreeSource, Error> {
    const P: &str = "/design/source";
    if d.units != "mm" {
        return Err(Error::invalid(join(P, "units"), "only \"mm\" is supported"));
    }
    if d.vertices.len() > limits::MAX_FREE_VERTICES {
        return Err(Error::Limit { what: "free graph vertices", max: limits::MAX_FREE_VERTICES as u64 });
    }
    if d.edges.len() > limits::MAX_FREE_EDGES {
        return Err(Error::Limit { what: "free graph edges", max: limits::MAX_FREE_EDGES as u64 });
    }
    let mut g = FreeSource::new();
    for (i, v) in d.vertices.into_iter().enumerate() {
        let path = format!("{P}/vertices/{i}");
        let id = FreeVertexId(parse_id(&v.id, 'v', &path)?);
        let pos = [finite(v.at[0], &path)?, finite(v.at[1], &path)?];
        if g.vertices.insert(id, FreeVertex { pos, pinned: v.pinned }).is_some() {
            return Err(Error::invalid(path, format!("duplicate vertex id {:?}", v.id)));
        }
        rx.keep(&format!("{P}/vertices/{}", v.id), v.ext);
    }
    for (i, e) in d.edges.into_iter().enumerate() {
        let path = format!("{P}/edges/{i}");
        let id = FreeEdgeId(parse_id(&e.id, 'e', &path)?);
        let a = FreeVertexId(parse_id(&e.from, 'v', &path)?);
        let b = FreeVertexId(parse_id(&e.to, 'v', &path)?);
        if !g.vertices.contains_key(&a) || !g.vertices.contains_key(&b) {
            return Err(Error::invalid(path, "edge refers to a missing vertex"));
        }
        if !(-1..=1).contains(&e.bend) {
            return Err(Error::invalid(path, "bend must be -1, 0 or 1"));
        }
        if g.edges.insert(id, FreeEdge { a, b, state: state_from_dto(e.state), bend: e.bend }).is_some() {
            return Err(Error::invalid(path, format!("duplicate edge id {:?}", e.id)));
        }
        rx.keep(&format!("{P}/edges/{}", e.id), e.ext);
    }
    rx.keep(P, d.ext);
    Ok(g)
}

// ───────────────────────────── design ─────────────────────────────

/// The textual address of an edge: `x,y` or `e<n>` (used in paths).
fn edge_key(e: EdgeRef) -> String {
    match e {
        EdgeRef::Pivot(p) => format!("{},{}", p.x, p.y),
        EdgeRef::Free(id) => format!("e{}", id.0),
    }
}

fn dart_key(d: &DartRef) -> String {
    format!(
        "{}:{}:{}",
        edge_key(d.edge),
        match d.end {
            EdgeEnd::A => "a",
            EdgeEnd::B => "b",
        },
        match d.hand {
            Hand::Left => "left",
            Hand::Right => "right",
        }
    )
}

fn addr_to_dto(e: EdgeRef) -> EdgeAddr {
    match e {
        EdgeRef::Pivot(p) => EdgeAddr::Pivot([p.x, p.y]),
        EdgeRef::Free(id) => EdgeAddr::Edge(format!("e{}", id.0)),
    }
}

fn addr_from_dto(a: &EdgeAddr, path: &str) -> Result<EdgeRef, Error> {
    match a {
        EdgeAddr::Pivot([x, y]) => Ok(EdgeRef::Pivot(Pivot::new(*x, *y))),
        EdgeAddr::Edge(s) => Ok(EdgeRef::Free(FreeEdgeId(parse_id(s, 'e', path)?))),
    }
}

fn dart_to_dto(d: &DartRef, ext: &Ext, path: &str) -> DartRefDto {
    DartRefDto {
        edge: addr_to_dto(d.edge),
        end: match d.end {
            EdgeEnd::A => EdgeEndDto::A,
            EdgeEnd::B => EdgeEndDto::B,
        },
        hand: match d.hand {
            Hand::Left => HandDto::Left,
            Hand::Right => HandDto::Right,
        },
        ext: ext.fields_at(path),
    }
}

fn dart_from_dto(d: &DartRefDto, path: &str) -> Result<DartRef, Error> {
    Ok(DartRef {
        edge: addr_from_dto(&d.edge, path)?,
        end: match d.end {
            EdgeEndDto::A => EdgeEnd::A,
            EdgeEndDto::B => EdgeEnd::B,
        },
        hand: match d.hand {
            HandDto::Left => Hand::Left,
            HandDto::Right => Hand::Right,
        },
    })
}

fn kind_rank(k: &TerminationKind) -> (u8, Option<DartRef>, Option<&str>) {
    match k {
        TerminationKind::Point => (0, None, None),
        TerminationKind::Loop => (1, None, None),
        TerminationKind::Merge { with } => (2, Some(*with), None),
        TerminationKind::Zoomorph { glyph } => (3, None, Some(glyph.as_str())),
    }
}

/// Natural id order: shorter first, then bytewise (`t2` < `t10`).
fn id_order(a: &str, b: &str) -> core::cmp::Ordering {
    (a.len(), a.as_bytes()).cmp(&(b.len(), b.as_bytes()))
}

fn terminations_to_dto(d: &Design, ext: &Ext) -> Vec<TerminationEntry> {
    const PREFIX: &str = "/design/terminations#";
    let unknown: Vec<(String, Value)> =
        ext.unknown.iter().filter_map(|(k, v)| k.strip_prefix(PREFIX).map(|id| (id.to_owned(), v.clone()))).collect();
    let mut known: Vec<&Termination> = d.terminations.iter().collect();
    known.sort_by(|a, b| (a.at, kind_rank(&a.kind)).cmp(&(b.at, kind_rank(&b.kind))));
    let mut out: Vec<(String, TerminationEntry)> =
        unknown.into_iter().map(|(id, v)| (id, TerminationEntry::Unknown(v))).collect();
    let mut n = 0u32;
    for t in known {
        let id = loop {
            n += 1;
            let id = format!("t{n}");
            if !out.iter().any(|(e, _)| *e == id) {
                break id;
            }
        };
        let path = format!("/design/terminations/{}", dart_key(&t.at));
        let (kind, with, glyph) = match &t.kind {
            TerminationKind::Point => (TerminationKindDto::Point, None, None),
            TerminationKind::Loop => (TerminationKindDto::Loop, None, None),
            TerminationKind::Merge { with } => {
                (TerminationKindDto::Merge, Some(dart_to_dto(with, ext, &join(&path, "with"))), None)
            }
            TerminationKind::Zoomorph { glyph } => (TerminationKindDto::Zoomorph, None, Some(glyph.clone())),
        };
        let dto = TerminationDto {
            id: id.clone(),
            at: dart_to_dto(&t.at, ext, &join(&path, "at")),
            kind,
            with,
            glyph,
            ext: ext.fields_at(&path),
        };
        out.push((id, TerminationEntry::Known(Box::new(dto))));
    }
    out.sort_by(|a, b| id_order(&a.0, &b.0));
    out.into_iter().map(|(_, e)| e).collect()
}

// ───────────────────────────── border (1.2) ─────────────────────────────

/// Most points a Border path may have.
const MAX_BORDER_POINTS: usize = 65_536;

/// Converts a nested Source / Design with a fresh reading context whose paths
/// start at `root` and re-roots what it preserved at `at`.
fn nested<T>(rx: &mut Rx, root: &str, at: &str, f: impl FnOnce(&mut Rx) -> Result<T, Error>) -> Result<T, Error> {
    let mut sub = Rx::new();
    let out = f(&mut sub).map_err(|e| match e {
        Error::Invalid { path, message } => {
            let path = match path.strip_prefix(root) {
                Some(rest) => format!("{at}{rest}"),
                None => path,
            };
            Error::Invalid { path, message }
        }
        e => e,
    })?;
    rx.ext.absorb(sub.ext.rebased(root, at));
    for n in sub.notices {
        rx.notices.push(match n {
            Notice::UnknownKind { path, kind } => {
                let path = match path.strip_prefix(root) {
                    Some(rest) => format!("{at}{rest}"),
                    None => path,
                };
                Notice::UnknownKind { path, kind }
            }
            n => n,
        });
    }
    Ok(out)
}

fn unit_to_dto(u: &UnitRef, ext: &Ext, path: &str) -> UnitRefDto {
    match u {
        UnitRef::Grid(g) => {
            let sub = ext.rebased(&join(path, "inline"), "/design/source");
            UnitRefDto {
                inline: Some(Box::new(SourceDto::Grid(grid_to_dto(g, &sub)))),
                reference: None,
                ext: ext.fields_at(path),
            }
        }
        UnitRef::Capsule(id) => UnitRefDto { inline: None, reference: Some(id.clone()), ext: ext.fields_at(path) },
    }
}

fn unit_from_dto(d: UnitRefDto, rx: &mut Rx, path: &str) -> Result<UnitRef, Error> {
    let u = match (d.inline, d.reference) {
        (Some(s), None) => match *s {
            SourceDto::Grid(g) => {
                UnitRef::Grid(nested(rx, "/design/source", &join(path, "inline"), |sub| grid_from_dto(g, sub))?)
            }
            _ => return Err(Error::invalid(join(path, "inline"), "a Unit must be a grid source")),
        },
        (None, Some(id)) => UnitRef::Capsule(id),
        _ => return Err(Error::invalid(path, "a Unit needs exactly one of \"inline\" and \"ref\"")),
    };
    rx.keep(path, d.ext);
    Ok(u)
}

fn kind_to_end(k: &Option<TerminationKind>) -> Option<BorderEndDto> {
    Some(match k.as_ref()? {
        TerminationKind::Point => BorderEndDto::Name("point".into()),
        TerminationKind::Loop => BorderEndDto::Name("loop".into()),
        TerminationKind::Zoomorph { glyph } => BorderEndDto::Zoomorph { kind: "zoomorph".into(), glyph: glyph.clone() },
        // Not allowed at a Border end (the core refuses it); written as a point.
        TerminationKind::Merge { .. } => BorderEndDto::Name("point".into()),
    })
}

fn end_from_dto(d: Option<BorderEndDto>, path: &str) -> Result<Option<TerminationKind>, Error> {
    Ok(match d {
        None => None,
        Some(BorderEndDto::Name(n)) if n == "point" => Some(TerminationKind::Point),
        Some(BorderEndDto::Name(n)) if n == "loop" => Some(TerminationKind::Loop),
        Some(BorderEndDto::Zoomorph { kind, glyph }) if kind == "zoomorph" => Some(TerminationKind::Zoomorph { glyph }),
        _ => {
            return Err(Error::invalid(
                path,
                "expected null, \"point\", \"loop\" or { \"kind\": \"zoomorph\", \"glyph\" }",
            ));
        }
    })
}

fn border_to_dto(b: &BorderSource, ext: &Ext) -> BorderSourceDto {
    const P: &str = "/design/source";
    let pts = |p: &[[f64; 2]]| Some(p.iter().map(|q| [Num(q[0]), Num(q[1])]).collect());
    let pp = join(P, "path");
    let none =
        BorderPathDto { kind: String::new(), length: None, w: None, h: None, points: None, ext: ext.fields_at(&pp) };
    let path = match &b.path {
        BorderPath::Straight { length_units } => {
            BorderPathDto { kind: "straight".into(), length: Some(Num(*length_units)), ..none }
        }
        BorderPath::Rectangle { w, h } => {
            BorderPathDto { kind: "rectangle".into(), w: Some(Num(*w)), h: Some(Num(*h)), ..none }
        }
        BorderPath::Polyline(p) => BorderPathDto { kind: "polyline".into(), points: pts(p), ..none },
        BorderPath::Closed(p) => BorderPathDto { kind: "closed".into(), points: pts(p), ..none },
    };
    let corner = match &b.corner {
        CornerStyle::Plait => CornerDto::Builtin("plait".into()),
        CornerStyle::Mitre => CornerDto::Builtin("mitre".into()),
        CornerStyle::Bend => CornerDto::Builtin("bend".into()),
        CornerStyle::Unit(u) => CornerDto::Unit(unit_to_dto(u, ext, &join(P, "corner"))),
    };
    let fp = join(P, "fit");
    let fit = match b.fit {
        FitPolicy::Stretch { tolerance } => {
            FitDto { kind: "stretch".into(), tolerance: Some(Num(tolerance)), ext: ext.fields_at(&fp) }
        }
        FitPolicy::Spacer => FitDto { kind: "spacer".into(), tolerance: None, ext: ext.fields_at(&fp) },
        FitPolicy::Exact => FitDto { kind: "exact".into(), tolerance: None, ext: ext.fields_at(&fp) },
    };
    BorderSourceDto {
        path,
        unit: unit_to_dto(&b.unit, ext, &join(P, "unit")),
        corner,
        fit,
        repeats: b.repeats,
        terminations: [kind_to_end(&b.terminations.0), kind_to_end(&b.terminations.1)],
        ext: ext.fields_at(P),
    }
}

fn border_from_dto(d: BorderSourceDto, rx: &mut Rx) -> Result<BorderSource, Error> {
    const P: &str = "/design/source";
    let pp = join(P, "path");
    let num = |v: Option<Num>, key: &str| -> Result<f64, Error> {
        let p = join(&pp, key);
        let v = finite(v.ok_or_else(|| Error::invalid(&p, format!("missing \"{key}\"")))?, &p)?;
        if v > 0.0 { Ok(v) } else { Err(Error::invalid(p, "must be positive")) }
    };
    let points = |v: Option<Vec<[Num; 2]>>| -> Result<Vec<[f64; 2]>, Error> {
        let p = join(&pp, "points");
        let v = v.ok_or_else(|| Error::invalid(&p, "missing \"points\""))?;
        if v.len() > MAX_BORDER_POINTS {
            return Err(Error::Limit { what: "border path points", max: MAX_BORDER_POINTS as u64 });
        }
        v.into_iter().map(|[x, y]| Ok([finite(x, &p)?, finite(y, &p)?])).collect()
    };
    let path = match d.path.kind.as_str() {
        "straight" => BorderPath::Straight { length_units: num(d.path.length, "length")? },
        "rectangle" => BorderPath::Rectangle { w: num(d.path.w, "w")?, h: num(d.path.h, "h")? },
        "polyline" => BorderPath::Polyline(points(d.path.points)?),
        "closed" => BorderPath::Closed(points(d.path.points)?),
        k => return Err(Error::invalid(join(&pp, "kind"), format!("unknown border path kind {k:?}"))),
    };
    rx.keep(&pp, d.path.ext);
    let corner = match d.corner {
        CornerDto::Builtin(s) => match s.as_str() {
            "plait" => CornerStyle::Plait,
            "mitre" => CornerStyle::Mitre,
            "bend" => CornerStyle::Bend,
            k => return Err(Error::invalid(join(P, "corner"), format!("unknown corner {k:?}"))),
        },
        CornerDto::Unit(u) => CornerStyle::Unit(unit_from_dto(u, rx, &join(P, "corner"))?),
    };
    let fp = join(P, "fit");
    let fit = match d.fit.kind.as_str() {
        "stretch" => FitPolicy::Stretch {
            tolerance: match d.fit.tolerance {
                Some(t) => finite(t, &join(&fp, "tolerance"))?,
                None => knotwork_core::DEFAULT_FIT_TOLERANCE,
            },
        },
        "spacer" => FitPolicy::Spacer,
        "exact" => FitPolicy::Exact,
        k => return Err(Error::invalid(join(&fp, "kind"), format!("unknown fit kind {k:?}"))),
    };
    rx.keep(&fp, d.fit.ext);
    let unit = unit_from_dto(d.unit, rx, &join(P, "unit"))?;
    let [t0, t1] = d.terminations;
    let tp = join(P, "terminations");
    let terminations = (end_from_dto(t0, &join(&tp, "0"))?, end_from_dto(t1, &join(&tp, "1"))?);
    if d.repeats == Some(0) {
        return Err(Error::invalid(join(P, "repeats"), "must be at least 1"));
    }
    rx.keep(P, d.ext);
    Ok(BorderSource { path, unit, corner, fit, repeats: d.repeats, terminations })
}

// ───────────────────────────── capsules (1.2) ─────────────────────────────

fn library_path(id: &str) -> String {
    format!("/design/capsule_library/{id}")
}

fn library_to_dto(d: &Design, ext: &Ext) -> Vec<CapsuleDefDto> {
    let mut out: Vec<CapsuleDefDto> = d
        .capsule_library
        .iter()
        .map(|c| {
            let p = library_path(&c.id);
            let sub = ext.rebased(&join(&p, "design"), "/design");
            let mut ports: Vec<PortDto> = c
                .ports
                .iter()
                .map(|port| {
                    let pp = format!("{p}/ports/{}", port.name);
                    PortDto {
                        name: port.name.clone(),
                        at: dart_to_dto(&port.at, ext, &join(&pp, "at")),
                        ext: ext.fields_at(&pp),
                    }
                })
                .collect();
            ports.sort_by(|a, b| a.name.cmp(&b.name));
            CapsuleDefDto {
                id: c.id.clone(),
                design: Box::new(design_to_dto(&c.design, &sub)),
                ports,
                ext: ext.fields_at(&p),
            }
        })
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn library_from_dto(lib: Vec<CapsuleDefDto>, rx: &mut Rx) -> Result<Vec<Capsule>, Error> {
    let mut out: Vec<Capsule> = Vec::with_capacity(lib.len());
    for (i, c) in lib.into_iter().enumerate() {
        if out.iter().any(|d| d.id == c.id) {
            return Err(Error::invalid(
                format!("/design/capsule_library/{i}"),
                format!("duplicate Capsule id {:?}", c.id),
            ));
        }
        let p = library_path(&c.id);
        let design = nested(rx, "/design", &join(&p, "design"), |sub| design_from_dto(*c.design, sub))?;
        let mut ports = Vec::with_capacity(c.ports.len());
        for (j, port) in c.ports.into_iter().enumerate() {
            let at = dart_from_dto(&port.at, &format!("/design/capsule_library/{i}/ports/{j}/at"))?;
            let pp = format!("{p}/ports/{}", port.name);
            rx.keep(&join(&pp, "at"), port.at.ext);
            rx.keep(&pp, port.ext);
            ports.push(Port { name: port.name, at });
        }
        rx.keep(&p, c.ext);
        out.push(Capsule { id: c.id, design: Box::new(design), ports });
    }
    Ok(out)
}

fn placements_to_dto(d: &Design, ext: &Ext) -> Vec<Value> {
    d.capsules
        .iter()
        .enumerate()
        .map(|(i, pl)| {
            let id = format!("c{}", i + 1);
            let p = format!("/design/capsules/{id}");
            let ports = pl
                .port_map
                .iter()
                .map(|(name, link)| {
                    let lp = format!("{p}/ports/{name}");
                    PortLinkDto {
                        port: name.clone(),
                        to: dart_to_dto(&link.to, ext, &join(&lp, "to")),
                        join: match link.join {
                            PortJoin::Straight => "straight".into(),
                            PortJoin::Sealed => "sealed".into(),
                        },
                        ext: ext.fields_at(&lp),
                    }
                })
                .collect();
            let dto = PlacementDto {
                id,
                capsule: pl.capsule.clone(),
                place: PlaceDto {
                    at: [pl.at.anchor.x, pl.at.anchor.y],
                    rotate: u16::from(pl.at.rotate % 4) * 90,
                    mirror: pl.at.mirror,
                    ext: ext.fields_at(&join(&p, "place")),
                },
                ports,
                ext: ext.fields_at(&p),
            };
            serde_json::to_value(dto).unwrap_or(Value::Null)
        })
        .collect()
}

/// Parses the placements; `None` when one does not parse or refers to a
/// Capsule or port the library lacks (they are then kept verbatim).
fn placements_from_dto(raw: &[Value], design: &Design, rx: &mut Rx) -> Option<Vec<CapsulePlacement>> {
    let mut dtos: Vec<PlacementDto> =
        raw.iter().map(|v| serde_json::from_value(v.clone()).ok()).collect::<Option<_>>()?;
    dtos.sort_by(|a, b| id_order(&a.id, &b.id));
    let mut keep = Ext::default();
    let mut out = Vec::with_capacity(dtos.len());
    for (i, d) in dtos.into_iter().enumerate() {
        if out.len() != i {
            return None;
        }
        let cap = design.capsule(&d.capsule)?;
        let rotate = match d.place.rotate {
            0 => 0,
            90 => 1,
            180 => 2,
            270 => 3,
            _ => return None,
        };
        let p = format!("/design/capsules/c{}", i + 1);
        let mut port_map = BTreeMap::new();
        for l in d.ports {
            cap.port(&l.port)?;
            let to = dart_from_dto(&l.to, &p).ok()?;
            let join_kind = match l.join.as_str() {
                "straight" => PortJoin::Straight,
                "sealed" => PortJoin::Sealed,
                _ => return None,
            };
            let lp = format!("{p}/ports/{}", l.port);
            keep.keep(&join(&lp, "to"), l.to.ext);
            keep.keep(&lp, l.ext);
            if port_map.insert(l.port, PortLink { to, join: join_kind }).is_some() {
                return None;
            }
        }
        keep.keep(&join(&p, "place"), d.place.ext);
        keep.keep(&p, d.ext);
        let anchor = Pivot::new(d.place.at[0], d.place.at[1]);
        out.push(CapsulePlacement {
            capsule: d.capsule,
            at: Placement { anchor, rotate, mirror: d.place.mirror },
            port_map,
        });
    }
    rx.ext.absorb(keep);
    Some(out)
}

fn design_to_dto(d: &Design, ext: &Ext) -> DesignDto {
    let source = match ext.unknown.get("/design/source") {
        Some(v) => SourceDto::Unknown(v.clone()),
        None => match &d.source {
            Source::Grid(g) => SourceDto::Grid(grid_to_dto(g, ext)),
            Source::Free(f) => SourceDto::Free(free_to_dto(f, ext)),
            Source::Polar(p) => SourceDto::Polar(polar_to_dto(p, ext)),
            Source::Lattice(l) => SourceDto::Lattice(Box::new(lattice_to_dto(l, ext))),
            Source::Border(b) => SourceDto::Border(Box::new(border_to_dto(b, ext))),
            // `Source` is non-exhaustive; future kinds get their DTO with their feature.
            _ => SourceDto::Unknown(Value::Null),
        },
    };
    let weave_mode = match ext.unknown.get("/design/weave_mode") {
        Some(v) => WeaveModeDto::Unknown(v.clone()),
        None => match d.weave {
            WeaveMode::Plain => WeaveModeDto::Plain,
            WeaveMode::Free => WeaveModeDto::Free,
            WeaveMode::Twill { over, under } => WeaveModeDto::Twill { over, under },
        },
    };
    let overrides = OverridesDto {
        edges: d
            .flips
            .iter()
            .map(|e| EdgeOverrideDto {
                at: addr_to_dto(*e),
                state: EdgeStateDto::Flip,
                ext: ext.fields_at(&format!("/design/overrides/edges/{}", edge_key(*e))),
            })
            .collect(),
        vertices: match ext.unknown.get("/design/overrides/vertices") {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        },
        strands: d
            .strand_overrides
            .iter()
            .map(|(fp, o)| StrandOverrideDto {
                fingerprint: fp.to_string(),
                colour: o.colour.map(|c| rgba_hex(Rgba(c[0], c[1], c[2], c[3]))),
                ext: ext.fields_at(&format!("/design/overrides/strands/{fp}")),
            })
            .collect(),
        ext: ext.fields_at("/design/overrides"),
    };
    DesignDto {
        source,
        overrides,
        global_flip: d.global_flip,
        weave_mode,
        terminations: terminations_to_dto(d, ext),
        capsules: match ext.unknown.get("/design/capsules") {
            Some(Value::Array(a)) => a.clone(),
            _ => placements_to_dto(d, ext),
        },
        capsule_library: library_to_dto(d, ext),
        ext: ext.fields_at("/design"),
    }
}

fn design_from_dto(d: DesignDto, rx: &mut Rx) -> Result<Design, Error> {
    let source = match d.source {
        SourceDto::Grid(g) => Source::Grid(grid_from_dto(g, rx)?),
        SourceDto::Free(f) => Source::Free(free_from_dto(f, rx)?),
        SourceDto::Polar(p) => Source::Polar(polar_from_dto(p, rx)?),
        SourceDto::Lattice(l) => Source::Lattice(lattice_from_dto(*l, rx)?),
        SourceDto::Border(b) => Source::Border(border_from_dto(*b, rx)?),
        SourceDto::Unknown(v) => {
            rx.unknown("/design/source", v);
            Source::Free(FreeSource::new())
        }
    };
    let mut design = Design::new(source);
    design.global_flip = d.global_flip;
    design.weave = match d.weave_mode {
        WeaveModeDto::Plain => WeaveMode::Plain,
        WeaveModeDto::Free => WeaveMode::Free,
        WeaveModeDto::Twill { over, under } => WeaveMode::Twill { over, under },
        WeaveModeDto::Unknown(v) => {
            rx.unknown("/design/weave_mode", v);
            WeaveMode::Plain
        }
    };
    let o = d.overrides;
    for (i, e) in o.edges.into_iter().enumerate() {
        let path = format!("/design/overrides/edges/{i}");
        let r = addr_from_dto(&e.at, &path)?;
        match e.state {
            EdgeStateDto::Flip => {
                if !design.flips.insert(r) {
                    return Err(Error::invalid(path, "duplicate override"));
                }
            }
            EdgeStateDto::Cross => {}
            _ => return Err(Error::invalid(path, "only \"flip\" and \"cross\" overrides are allowed")),
        }
        rx.keep(&format!("/design/overrides/edges/{}", edge_key(r)), e.ext);
    }
    if !o.vertices.is_empty() {
        rx.ext.unknown.insert("/design/overrides/vertices".into(), Value::Array(o.vertices));
    }
    for (i, s) in o.strands.into_iter().enumerate() {
        let path = format!("/design/overrides/strands/{i}");
        let fp: StrandFingerprint =
            s.fingerprint.parse().map_err(|_| Error::invalid(&path, "bad strand fingerprint"))?;
        let colour = s
            .colour
            .as_deref()
            .map(|c| parse_rgba(c, &join(&path, "colour")).map(|c| [c.0, c.1, c.2, c.3]))
            .transpose()?;
        if design.strand_overrides.insert(fp, StrandOverride { colour }).is_some() {
            return Err(Error::invalid(path, "duplicate fingerprint"));
        }
        rx.keep(&format!("/design/overrides/strands/{fp}"), s.ext);
    }
    rx.keep("/design/overrides", o.ext);
    let mut ids = BTreeSet::new();
    for (i, t) in d.terminations.into_iter().enumerate() {
        let path = format!("/design/terminations/{i}");
        match t {
            TerminationEntry::Known(t) => {
                let t = *t;
                if !ids.insert(t.id.clone()) {
                    return Err(Error::invalid(path, format!("duplicate termination id {:?}", t.id)));
                }
                let at = dart_from_dto(&t.at, &join(&path, "at"))?;
                let kind = match t.kind {
                    TerminationKindDto::Point => TerminationKind::Point,
                    TerminationKindDto::Loop => TerminationKind::Loop,
                    TerminationKindDto::Merge => {
                        let w = t.with.as_ref().ok_or_else(|| Error::invalid(&path, "merge needs \"with\""))?;
                        TerminationKind::Merge { with: dart_from_dto(w, &join(&path, "with"))? }
                    }
                    TerminationKindDto::Zoomorph => TerminationKind::Zoomorph {
                        glyph: t.glyph.clone().ok_or_else(|| Error::invalid(&path, "zoomorph needs \"glyph\""))?,
                    },
                };
                let key = format!("/design/terminations/{}", dart_key(&at));
                rx.keep(&join(&key, "at"), t.at.ext);
                if let Some(w) = t.with {
                    rx.keep(&join(&key, "with"), w.ext);
                }
                rx.keep(&key, t.ext);
                design.terminations.push(Termination { at, kind });
            }
            TerminationEntry::Unknown(v) => {
                let id = v.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                if !ids.insert(id.clone()) {
                    return Err(Error::invalid(path, format!("duplicate termination id {id:?}")));
                }
                rx.unknown(&format!("/design/terminations#{id}"), v);
            }
        }
    }
    design.capsule_library = library_from_dto(d.capsule_library, rx)?;
    let placed = if d.capsules.is_empty() { None } else { placements_from_dto(&d.capsules, &design, rx) };
    if let Some(p) = placed {
        design.capsules = p;
    } else if !d.capsules.is_empty() {
        let mut caps = d.capsules;
        caps.sort_by(|a, b| {
            let id = |v: &Value| v.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
            id_order(&id(a), &id(b))
        });
        rx.notices.push(Notice::UnknownKind { path: "/design/capsules".into(), kind: "capsule".into() });
        rx.ext.unknown.insert("/design/capsules".into(), Value::Array(caps));
    }
    rx.keep("/design", d.ext);
    Ok(design)
}

// ───────────────────────────── document ─────────────────────────────

impl From<&Document> for DocumentDto {
    fn from(doc: &Document) -> DocumentDto {
        let version = crate::version::written_version(doc);
        let mut style = style_to_dto(&doc.style, &doc.ext, "/style");
        style.preset = doc.style_preset.clone();
        DocumentDto {
            format: "knot".into(),
            format_version: version.to_string(),
            app_version: doc.app_version.clone(),
            created: doc.created.clone(),
            modified: doc.modified.clone(),
            meta: doc.meta.normalised(),
            design: design_to_dto(&doc.design, &doc.ext),
            style,
            view: doc.view.normalised(),
            editor: doc.editor.normalised(),
            fabrication: doc.fabrication.as_ref().map(|f| f.normalised()),
            presets_inline: doc.presets_inline.normalised(),
            migration_notes: doc
                .migration_notes
                .iter()
                .map(|n| {
                    let mut n = n.clone();
                    n.ext.sort_keys();
                    n
                })
                .collect(),
            ext: doc.ext.fields_at(""),
        }
    }
}

/// DTO → Document plus notices; `version` labels the Document.
pub(crate) fn document_from_dto(dto: DocumentDto, version: Version) -> Result<(Document, Vec<Notice>), Error> {
    if dto.format != "knot" {
        return Err(Error::NotKnotDocument);
    }
    if dto.presets_inline.len() > limits::MAX_PRESETS_INLINE {
        return Err(Error::Limit { what: "presets_inline entries", max: limits::MAX_PRESETS_INLINE as u64 });
    }
    for (id, p) in &dto.presets_inline.styles.0 {
        style_from_value(p.values.clone(), &format!("/presets_inline/styles/{id}/values"))?;
    }
    let mut rx = Rx::new();
    let design = design_from_dto(dto.design, &mut rx)?;
    let style_preset = dto.style.preset.clone();
    let style = style_from_dto(dto.style, &mut rx, "/style")?;
    rx.keep("", dto.ext);
    let doc = Document {
        format_version: version,
        app_version: dto.app_version,
        created: dto.created,
        modified: dto.modified,
        meta: dto.meta,
        design,
        style,
        style_preset,
        view: dto.view,
        editor: dto.editor,
        fabrication: dto.fabrication,
        presets_inline: dto.presets_inline,
        migration_notes: dto.migration_notes,
        ext: rx.ext,
    };
    Ok((doc, rx.notices))
}

impl TryFrom<DocumentDto> for Document {
    type Error = Error;

    /// Converts without notices (see [`crate::parse`] for the full pipeline). The
    /// Document is labelled with the DTO's `format_version` if it parses, else
    /// [`FORMAT_VERSION`].
    fn try_from(dto: DocumentDto) -> Result<Document, Error> {
        let v = Version::parse(&dto.format_version).unwrap_or(FORMAT_VERSION);
        document_from_dto(dto, v).map(|(d, _)| d)
    }
}
