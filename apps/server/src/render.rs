//! The render API: `POST /v1/render`, `POST /v1/analyze`, `POST /v1/validate`
//! and `GET /v1/compact/{code}.svg|png`, all behind the work budget
//! ([`crate::budget`]).

use axum::body::Bytes;
use axum::extract::{FromRequest, Path, RawQuery, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use knotwork_core::{Knot, Source};
use knotwork_format::Document;
use knotwork_geom::{LayoutOptions, Purpose, Quantity, UnitContext, layout};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::AppState;
use crate::analyze::{AnalyzeOptions, Dialect, analyze_body};
use crate::api::{self, Error, FabOptions, Loaded, RenderOptions};
use crate::budget;
use crate::config::Limits;
use crate::error::{ApiError, ApiResult};

/// A request body read whole, within [`Limits::max_body_bytes`] (413 with
/// the error envelope beyond it).
pub struct Body(pub Bytes);

impl FromRequest<AppState> for Body {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        match Bytes::from_request(req, state).await {
            Ok(b) => Ok(Body(b)),
            Err(r) if r.status() == StatusCode::PAYLOAD_TOO_LARGE => {
                Err(ApiError::too_large(state.config().limits.max_body_bytes))
            }
            Err(r) => Err(ApiError::usage("bad_body", format!("cannot read the request body: {}", r.body_text()))),
        }
    }
}

/// Parses a query string into `T`, unknown parameters rejected (400
/// `bad_option`), as the CLI rejects unknown flags.
pub fn query<T: DeserializeOwned + Default>(raw: Option<&str>) -> ApiResult<T> {
    match raw {
        None | Some("") => Ok(T::default()),
        Some(q) => serde_urlencoded::from_str(q).map_err(|e| ApiError::usage("bad_option", format!("query: {e}"))),
    }
}

/// Query of `POST /v1/render` (the `knotwork render` flags of the same names).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RenderQuery {
    /// `svg` (default), `png`, `pdf`, `dxf`, `3mf`, `stl` or `obj`.
    pub format: Option<String>,
    /// `finished` (default), `skeleton`, `construction`, `xray` or `stencil`.
    pub view: Option<String>,
    /// Purpose; default implied by `profile`, else `screen` for svg/png,
    /// `print` for pdf, `laser` for dxf, `solid` for meshes.
    pub purpose: Option<String>,
    /// A shipped Profile id.
    pub profile: Option<String>,
    /// A shipped Material id.
    pub material: Option<String>,
    /// Longest side or `WxH` box: `89mm`, `3.5in`, `9cm`, `512px` (png).
    pub size: Option<String>,
    /// Cell pitch, mm (instead of `size`).
    pub cell: Option<f64>,
    /// PNG resolution (default 300).
    pub dpi: Option<f64>,
    /// Embed the Document in svg/png (default true, as `knotwork render`).
    pub embed: Option<bool>,
    /// Skeleton View: `none` or `break`.
    pub under_gap: Option<String>,
    /// PDF paper (`A4`, `A3`, `Letter`, …).
    pub paper: Option<String>,
    /// Write the Artifact despite Validation errors.
    pub force: Option<bool>,
}

/// Query of `GET /v1/compact/{code}.svg|png`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CompactQuery {
    /// View (default `finished`).
    pub view: Option<String>,
    /// Longest side or box, as for render.
    pub size: Option<String>,
    /// Cell pitch, mm.
    pub cell: Option<f64>,
    /// PNG resolution (default 300).
    pub dpi: Option<f64>,
    /// Embed the Design (default true).
    pub embed: Option<bool>,
}

/// Query of `POST /v1/analyze` (`knotwork analyze --pd-code --dialect --symmetry`).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AnalyzeQuery {
    /// Add the `pd_code` member.
    pub pd_code: bool,
    /// Its dialect: `knottheory` (default), `snappy`, `sage`, `raw`.
    pub dialect: Option<String>,
    /// Add the `symmetry` member.
    pub symmetry: bool,
}

/// Query of `POST /v1/validate` (`knotwork check`).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ValidateQuery {
    /// Purpose.
    pub purpose: Option<String>,
    /// Profile id.
    pub profile: Option<String>,
    /// Material id.
    pub material: Option<String>,
    /// File type the check assumes.
    pub format: Option<String>,
    /// Cell pitch, mm.
    pub cell: Option<f64>,
    /// PDF paper.
    pub paper: Option<String>,
}

/// An Artifact: bytes, MIME type and extension.
#[derive(Clone, Debug)]
pub struct Artifact {
    /// The file.
    pub bytes: Vec<u8>,
    /// MIME type.
    pub mime: &'static str,
    /// Extension.
    pub ext: &'static str,
}

/// Loads a Document and applies the work budget: the Source sizes, then the
/// Crossing count of the woven Knot.
pub fn load_within_budget(input: &[u8], l: &Limits) -> ApiResult<(Loaded, Knot)> {
    let loaded = api::load(input)?;
    let design = loaded.design()?;
    budget::check_source(design, l)?;
    let knot = design.weave().map_err(|e| Error::input("invalid_design", format!("cannot build the Design: {e}")))?;
    budget::check_knot(&knot, l)?;
    Ok((loaded, knot))
}

/// A length typed in `size`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Length {
    Mm(f64),
    Px(f64),
}

impl Length {
    fn mm(self, dpi: f64) -> f64 {
        match self {
            Length::Mm(v) => v,
            Length::Px(v) => v / dpi * 25.4,
        }
    }
    fn is_px(self) -> bool {
        matches!(self, Length::Px(_))
    }
}

/// `size`: a longest side, or a box to fit inside (`knotwork render --size`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum SizeSpec {
    Longest(Length),
    Fit(Length, Length),
}

fn split_unit(s: &str) -> (&str, &str) {
    let i = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    (&s[..i], &s[i..])
}

fn parse_size(s: &str) -> ApiResult<SizeSpec> {
    let bad = |m: String| ApiError::usage("bad_size", m);
    let number = |n: &str| -> ApiResult<f64> {
        let v: f64 = n.trim().parse().map_err(|_| bad(format!("{s:?} is not a size (try 89mm, 3.5in or 89x60mm)")))?;
        if v.is_finite() && v > 0.0 { Ok(v) } else { Err(bad(format!("{s:?}: a size must be positive"))) }
    };
    let with_unit = |v: f64, unit: &str| -> ApiResult<Length> {
        match unit.to_ascii_lowercase().as_str() {
            "mm" => Ok(Length::Mm(v)),
            "cm" => Ok(Length::Mm(v * 10.0)),
            "in" => Ok(Length::Mm(v * 25.4)),
            "px" => Ok(Length::Px(v)),
            "" => Err(bad(format!("{s:?} has no unit; size is physical (89mm, 3.5in, 9cm, 512px)"))),
            u => Err(bad(format!("unknown unit {u:?} in {s:?} (mm, cm, in or px)"))),
        }
    };
    let t = s.trim();
    let sep = t.char_indices().find(|&(i, c)| {
        matches!(c, 'x' | 'X' | '×')
            && t[i + c.len_utf8()..].trim_start().starts_with(|d: char| d.is_ascii_digit() || d == '.')
    });
    if let Some((i, c)) = sep {
        let (a, b) = (&t[..i], &t[i + c.len_utf8()..]);
        let (bn, bu) = split_unit(b.trim());
        let (an, au) = split_unit(a.trim());
        let au = if au.is_empty() { bu } else { au };
        let w = with_unit(number(an)?, au)?;
        let h = with_unit(number(bn)?, bu)?;
        if w.is_px() != h.is_px() {
            return Err(bad(format!("{s:?} mixes pixels and physical units")));
        }
        return Ok(SizeSpec::Fit(w, h));
    }
    let (n, u) = split_unit(t);
    Ok(SizeSpec::Longest(with_unit(number(n)?, u)?))
}

/// What `size` does to a Document: a Grid's cell pitch, or a Free graph
/// rescaled (`knotwork render --size`, without `--keep`).
enum Resized {
    Cell(f64),
    Document(Box<Document>),
}

fn apply_size(doc: &Document, size: SizeSpec, dpi: f64) -> ApiResult<Resized> {
    let target = |w: f64, h: f64| -> f64 {
        match size {
            SizeSpec::Longest(l) => l.mm(dpi) / w.max(h),
            SizeSpec::Fit(lw, lh) => (lw.mm(dpi) / w).min(lh.mm(dpi) / h),
        }
    };
    match &doc.design.source {
        Source::Grid(g) => {
            let cell = target(f64::from(g.cols), g.rows.to_f64());
            if !(cell.is_finite() && cell > 0.0) {
                return Err(ApiError::usage("bad_size", "the size gives no usable cell pitch"));
            }
            Ok(Resized::Cell(cell))
        }
        Source::Free(f) => {
            let mut doc = doc.clone();
            let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for v in f.vertices.values() {
                x0 = x0.min(v.pos[0]);
                y0 = y0.min(v.pos[1]);
                x1 = x1.max(v.pos[0]);
                y1 = y1.max(v.pos[1]);
            }
            let (w, h) = (x1 - x0, y1 - y0);
            if !(w.is_finite() && h.is_finite()) || w.max(h) <= 0.0 {
                return Err(ApiError::usage("bad_size", "size needs a Free graph with extent"));
            }
            let k = match size {
                SizeSpec::Fit(lw, lh) => {
                    let kw = if w > 0.0 { lw.mm(dpi) / w } else { f64::INFINITY };
                    let kh = if h > 0.0 { lh.mm(dpi) / h } else { f64::INFINITY };
                    kw.min(kh)
                }
                SizeSpec::Longest(_) => target(w, h),
            };
            if let Source::Free(f) = &mut doc.design.source {
                for v in f.vertices.values_mut() {
                    v.pos = [v.pos[0] * k, v.pos[1] * k];
                }
            }
            let cell = knotwork_geom::resolve(doc.style.cell, &UnitContext::default())
                .map_err(|e| Error::input("invalid_style", format!("style cell: {e}")))?;
            doc.style.cell = Quantity::mm(cell * k);
            Ok(Resized::Document(Box::new(doc)))
        }
        _ => Err(Error::internal("not_available", "size for this Source kind is not available in this build").into()),
    }
}

fn parse_dpi(dpi: Option<f64>, l: &Limits) -> ApiResult<f64> {
    let dpi = dpi.unwrap_or(300.0);
    if !(dpi.is_finite() && dpi >= 1.0 && dpi <= l.max_dpi) {
        return Err(ApiError::usage("bad_dpi", format!("dpi must be within 1..={}, not {dpi}", l.max_dpi)));
    }
    Ok(dpi)
}

fn parse_cell(cell: Option<f64>) -> ApiResult<Option<f64>> {
    match cell {
        Some(c) if !(c.is_finite() && c > 0.0) => {
            Err(ApiError::usage("bad_cell", format!("cell must be > 0, not {c}")))
        }
        c => Ok(c),
    }
}

/// Refuses PNGs over the pixel budget, from the Scene's size in mm (the
/// raster adds only its margin).
fn check_png(doc: &Document, cell_mm: Option<f64>, dpi: f64, l: &Limits) -> ApiResult<()> {
    let mut style = doc.style.clone();
    if let Some(c) = cell_mm {
        style.cell = Quantity::mm(c);
    }
    let design = doc.design().map_err(|e| Error::input("unbuildable_design", e.to_string()))?;
    let knot = design.weave().map_err(|e| Error::input("invalid_design", format!("cannot build the Design: {e}")))?;
    let Ok(scene) = layout(&knot, design, &style, Purpose::Screen, &LayoutOptions::default()) else {
        // The render reports the layout error itself.
        return Ok(());
    };
    let px = |mm: f64| (mm / 25.4 * dpi).ceil();
    let (w, h) = (px(scene.bounds.width()), px(scene.bounds.height()));
    let side = f64::from(l.max_png_side_px);
    if w > side || h > side || w * h > l.max_png_pixels as f64 {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            api::ErrorKind::Usage,
            "raster_too_large",
            format!(
                "a {w}×{h} px PNG exceeds this server's limit ({} px a side, {} px in all); lower dpi or size",
                l.max_png_side_px, l.max_png_pixels
            ),
        )
        .with_details(serde_json::json!({
            "width_px": w, "height_px": h, "max_side_px": l.max_png_side_px, "max_pixels": l.max_png_pixels,
        })));
    }
    Ok(())
}

const MESH_FORMATS: &[&str] = &["3mf", "stl", "obj"];
const DRAWING_PURPOSES: &[&str] = &["screen", "print", "transfer", "transfer_sheet"];

/// Renders a Document as `knotwork render` does: svg/png drawings in a View
/// through `api::render_svg`/`render_png` (byte-identical to the CLI),
/// fabrication Artifacts through `api::export`.
pub fn render(input: &[u8], q: &RenderQuery, l: &Limits) -> ApiResult<Artifact> {
    let format = q.format.as_deref().unwrap_or("svg").to_ascii_lowercase();
    let format = match format.as_str() {
        "svg" => "svg",
        "png" => "png",
        "pdf" => "pdf",
        "dxf" => "dxf",
        "3mf" => "3mf",
        "stl" => "stl",
        "obj" => "obj",
        other => {
            return Err(ApiError::usage(
                "bad_format",
                format!("unknown format {other:?} (svg, png, pdf, dxf, 3mf, stl or obj)"),
            ));
        }
    };
    let view = q.view.as_deref().unwrap_or("finished");
    if !api::VIEWS.contains(&view) {
        return Err(ApiError::usage(
            "bad_view",
            format!("unknown View {view:?} (finished, skeleton, construction, xray or stencil)"),
        ));
    }
    let dpi = parse_dpi(q.dpi, l)?;
    let cell = parse_cell(q.cell)?;
    let size = q.size.as_deref().map(parse_size).transpose()?;
    if size.is_some() && cell.is_some() {
        return Err(ApiError::usage("bad_option", "size and cell conflict; give one"));
    }
    if format != "png"
        && size.is_some_and(|s| matches!(s, SizeSpec::Longest(Length::Px(_)) | SizeSpec::Fit(Length::Px(_), _)))
    {
        return Err(ApiError::usage("px_size_not_png", "pixel sizes (px) apply to png output only; use mm or in"));
    }
    let purpose = q.purpose.as_deref();
    if view == "stencil" && purpose.is_some_and(|p| !matches!(p, "stencil" | "cut_stencil")) {
        return Err(ApiError::usage("view_purpose_conflict", "the stencil preview view needs purpose stencil"));
    }
    let drawing = view == "stencil"
        || (matches!(format, "svg" | "png")
            && q.profile.is_none()
            && purpose.is_none_or(|p| DRAWING_PURPOSES.contains(&p)));
    if !drawing && view != "finished" {
        return Err(ApiError::usage(
            "view_purpose_conflict",
            format!("the {view} View draws for screen, print or transfer; fabrication Artifacts have no View"),
        ));
    }

    let (loaded, _knot) = load_within_budget(input, l)?;
    let (resized_input, cell_mm) = match size.map(|s| apply_size(&loaded.doc, s, dpi)).transpose()? {
        None => (None, cell),
        Some(Resized::Cell(c)) => (None, Some(c)),
        Some(Resized::Document(doc)) => (Some(api::write_pretty(&doc)?), None),
    };
    let input = resized_input.as_deref().unwrap_or(input);
    if format == "png" {
        let doc = match &resized_input {
            Some(b) => api::load(b)?.doc,
            None => loaded.doc.clone(),
        };
        check_png(&doc, cell_mm, dpi, l)?;
    }

    if drawing {
        let o = RenderOptions {
            embed: Some(q.embed.unwrap_or(true)),
            dpi: Some(dpi),
            purpose: purpose
                .filter(|_| view != "stencil")
                .map(|p| if p == "transfer" { "transfer_sheet" } else { p }.into()),
            under_gap: q.under_gap.clone(),
            cell_mm,
            material: q.material.clone(),
        };
        return Ok(if format == "png" {
            Artifact { bytes: api::render_png(input, view, &o)?, mime: "image/png", ext: "png" }
        } else {
            Artifact { bytes: api::render_svg(input, view, &o)?.into_bytes(), mime: "image/svg+xml", ext: "svg" }
        });
    }
    let purpose = match (purpose, q.profile.as_deref()) {
        (Some(p), _) => Some(p),
        (None, Some(_)) => None,
        (None, None) if format == "pdf" => Some("print"),
        (None, None) if format == "dxf" => Some("laser"),
        (None, None) if MESH_FORMATS.contains(&format) => Some("solid"),
        (None, None) => None,
    };
    let o =
        FabOptions { format: Some(format.into()), force: q.force.unwrap_or(false), cell_mm, paper: q.paper.clone() };
    let e = api::export(input, purpose, q.profile.as_deref(), q.material.as_deref(), &o)?;
    Ok(Artifact { bytes: e.bytes, mime: e.mime, ext: e.ext })
}

fn artifact_response(a: Artifact, cache: &'static str) -> Response {
    let disposition = HeaderValue::from_str(&format!("inline; filename=\"knot.{}\"", a.ext))
        .unwrap_or(HeaderValue::from_static("inline"));
    let mut r = (
        [(header::CONTENT_TYPE, HeaderValue::from_static(a.mime)), (header::CONTENT_DISPOSITION, disposition)],
        a.bytes,
    )
        .into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    if a.mime == "image/svg+xml" {
        // An SVG opened on its own is a document: no script, no fetches.
        r.headers_mut().insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; img-src data:"),
        );
    }
    r
}

/// `POST /v1/render`.
pub async fn render_handler(
    State(s): State<AppState>,
    RawQuery(raw): RawQuery,
    Body(body): Body,
) -> ApiResult<Response> {
    let q: RenderQuery = query(raw.as_deref())?;
    let limits = s.config().limits.clone();
    let a = s.work(move || render(&body, &q, &limits)).await?;
    Ok(artifact_response(a, "no-store"))
}

/// `POST /v1/analyze`: the `knotwork analyze --json` body.
pub async fn analyze_handler(
    State(s): State<AppState>,
    RawQuery(raw): RawQuery,
    Body(body): Body,
) -> ApiResult<Response> {
    let q: AnalyzeQuery = query(raw.as_deref())?;
    if q.dialect.is_some() && !q.pd_code {
        return Err(ApiError::usage("bad_option", "dialect needs pd_code=true"));
    }
    let o = AnalyzeOptions {
        pd_code: q.pd_code.then(|| Dialect::parse(q.dialect.as_deref().unwrap_or("knottheory"))).transpose()?,
        symmetry: q.symmetry,
    };
    let limits = s.config().limits.clone();
    let v = s
        .work(move || {
            let (loaded, knot) = load_within_budget(&body, &limits)?;
            Ok(analyze_body(&loaded, &knot, o)?)
        })
        .await?;
    Ok(json_response(&v))
}

/// `POST /v1/validate`: the `knot-report` JSON (200 even when the report
/// has errors; check `ok`).
pub async fn validate_handler(
    State(s): State<AppState>,
    RawQuery(raw): RawQuery,
    Body(body): Body,
) -> ApiResult<Response> {
    let q: ValidateQuery = query(raw.as_deref())?;
    let o = FabOptions {
        format: q.format.clone(),
        cell_mm: parse_cell(q.cell)?,
        paper: q.paper.clone(),
        ..FabOptions::default()
    };
    let limits = s.config().limits.clone();
    let v = s
        .work(move || {
            load_within_budget(&body, &limits)?;
            Ok(api::validate(&body, q.purpose.as_deref(), q.profile.as_deref(), q.material.as_deref(), &o)?)
        })
        .await?;
    Ok(json_response(&v))
}

/// Pretty JSON with a trailing newline (as the CLI prints it).
pub fn json_response(v: &serde_json::Value) -> Response {
    let mut body = serde_json::to_vec_pretty(v).unwrap_or_default();
    body.push(b'\n');
    let mut r = ([(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))], body).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

/// Longest Compact code accepted in a URL.
pub const MAX_CODE_LEN: usize = 8192;

/// `GET /v1/compact/{code}.svg|png`: a stateless preview of a Compact code.
pub async fn compact_handler(
    State(s): State<AppState>,
    Path(file): Path<String>,
    RawQuery(raw): RawQuery,
) -> ApiResult<Response> {
    let Some((code, ext)) = file.rsplit_once('.') else { return Err(ApiError::not_found()) };
    let format = match ext {
        "svg" => "svg",
        "png" => "png",
        _ => return Err(ApiError::not_found()),
    };
    if code.is_empty()
        || code.len() > MAX_CODE_LEN
        || !code.starts_with(['K', 'k'])
        || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(Error::input("bad_compact_code", "not a Compact code (K… in Crockford base32)").into());
    }
    let q: CompactQuery = query(raw.as_deref())?;
    let rq = RenderQuery {
        format: Some(format.into()),
        view: q.view,
        size: q.size,
        cell: q.cell,
        dpi: q.dpi,
        embed: q.embed,
        ..RenderQuery::default()
    };
    let code = code.to_owned();
    let limits = s.config().limits.clone();
    let a = s.work(move || render(code.as_bytes(), &rq, &limits)).await?;
    // Deterministic for a code and a server version: cacheable.
    Ok(artifact_response(a, "public, max-age=86400"))
}
