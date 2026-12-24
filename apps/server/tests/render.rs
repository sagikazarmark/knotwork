//! The render API: `/v1/render`, `/v1/analyze`, `/v1/validate`,
//! `/v1/compact/{code}`, `/healthz`, the error envelope, the work budget and
//! byte parity with the CLI.

mod common;

use std::process::{Command, Stdio};
use std::time::Duration;

use axum::Router;
use common::*;
use knotwork_server::{AppState, Config, Limits, api, router};
use serde_json::{Value, json};

/// `knotwork render docs/spec/fixtures/1.0.0/plait-2x3/fixture.knot --format png --no-embed` (300 dpi).
const PLAIT_PNG_NO_EMBED: &str = "c32cddcfa5ae33438ca1713028163e2e12618e760a1e517216faae126a441717";

fn app() -> Router {
    router(AppState::new(Config { limits: unlimited(), ..Config::default() }))
}

fn app_with(limits: Limits) -> Router {
    router(AppState::new(Config { limits, ..Config::default() }))
}

#[tokio::test]
async fn healthz() {
    let r = get(&app(), "/healthz").await;
    assert_eq!(r.status, 200);
    assert_eq!(r.json()["ok"], true);
    assert_eq!(r.header("x-robots-tag"), Some("noindex, nofollow, noarchive"));
}

#[tokio::test]
async fn render_plait_equals_the_cli_bytes() {
    let app = app();
    let r = post(&app, "/v1/render?embed=false", fixture("plait-2x3")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(r.header("content-type"), Some("image/svg+xml"));
    assert_eq!(svg_sha256(&r.body), PLAIT_SVG_NO_EMBED);
    // The defaults are the CLI's: svg, Finished, Document embedded.
    let r = post(&app, "/v1/render", fixture("plait-2x3")).await;
    assert_eq!(svg_sha256(&r.body), PLAIT_SVG);
    let r = post(&app, "/v1/render?format=png&embed=false", fixture("plait-2x3")).await;
    assert_eq!(r.header("content-type"), Some("image/png"));
    assert_eq!(sha256(&r.body), PLAIT_PNG_NO_EMBED);
    // A Compact code is an input too.
    let r = post(&app, "/v1/render?embed=false", "K10203000093").await;
    assert_eq!(svg_sha256(&r.body), PLAIT_SVG_NO_EMBED);
}

/// With `KNOTWORK_BIN` set (CI), every fixture renders and analyses exactly as
/// the CLI does.
#[tokio::test]
async fn every_fixture_matches_the_live_cli() {
    let Some(bin) = knot_bin() else {
        eprintln!("KNOTWORK_BIN not set; live CLI parity skipped (the committed hashes still apply)");
        return;
    };
    let app = app();
    let mut checked = 0;
    for version in std::fs::read_dir(fixtures_root()).unwrap() {
        let version = version.unwrap().path();
        if !version.is_dir() {
            continue;
        }
        for dir in std::fs::read_dir(&version).unwrap() {
            let path = dir.unwrap().path().join("fixture.knot");
            let Ok(input) = std::fs::read(&path) else { continue };
            for (query, args) in [
                ("embed=false", &["--no-embed"][..]),
                ("view=skeleton&embed=false", &["--view", "skeleton", "--no-embed"][..]),
                ("size=120mm", &["--size", "120mm"][..]),
            ] {
                let out = Command::new(&bin)
                    .args(["render", path.to_str().unwrap(), "-o", "-", "-q"])
                    .args(args)
                    .output()
                    .unwrap();
                let r = post(&app, &format!("/v1/render?{query}"), input.clone()).await;
                if out.status.success() {
                    assert_eq!(r.status, 200, "{} {query}: {}", path.display(), r.text());
                    assert!(r.body == out.stdout, "{} {query}: differs from the CLI", path.display());
                    checked += 1;
                } else {
                    assert_ne!(r.status, 200, "{} {query}: the CLI failed but the server did not", path.display());
                }
            }
            let mut child = Command::new(&bin)
                .args(["--json", "analyze", "-"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            {
                use std::io::Write;
                child.stdin.take().unwrap().write_all(&input).unwrap();
            }
            let out = child.wait_with_output().unwrap();
            let cli: Value = serde_json::from_slice(&out.stdout).unwrap();
            let r = post(&app, "/v1/analyze", input.clone()).await;
            if cli["ok"] == true {
                assert_eq!(r.json(), cli["body"], "{}", path.display());
            } else {
                assert_eq!(r.json()["error"]["code"], cli["error"]["code"], "{}", path.display());
            }
        }
    }
    assert!(checked > 20, "only {checked} renders compared");
}

#[tokio::test]
async fn analyze_is_the_cli_body() {
    let want: Value = serde_json::from_str(include_str!("data/plait-2x3.analyze.json")).unwrap();
    let r = post(&app(), "/v1/analyze?pd_code=true&dialect=snappy&symmetry=true", fixture("plait-2x3")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(r.header("content-type"), Some("application/json"));
    assert_eq!(r.json(), want);
    // Without the options the extra members are absent.
    let v = post(&app(), "/v1/analyze", fixture("plait-2x3")).await.json();
    assert_eq!(v["knot"], want["knot"]);
    assert!(v.get("pd_code").is_none() && v.get("symmetry").is_none());
    // `dialect` needs `pd_code`, as `--dialect` needs `--pd-code`.
    post(&app(), "/v1/analyze?dialect=raw", fixture("plait-2x3")).await.error(400, "bad_option");
}

#[tokio::test]
async fn validate_returns_a_knot_report() {
    let r =
        post(&app(), "/v1/validate?purpose=cut_stencil&material=pet_190", fixture("stencil-plait-4x4-pet190")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    let v = r.json();
    assert_eq!(v["format"], "knot-report");
    assert_eq!(v["purpose"], "cut_stencil");
    assert!(v["ok"].is_boolean());
    // The HTTP response carries the complete report.
    let api = api::validate(
        &fixture("stencil-plait-4x4-pet190"),
        Some("cut_stencil"),
        None,
        Some("pet_190"),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(v, api);
    post(&app(), "/v1/validate?purpose=moon", fixture("plait-2x3")).await.error(400, "bad_purpose");
}

#[tokio::test]
async fn fabrication_formats() {
    let app = app();
    let r = post(&app, "/v1/render?format=pdf", fixture("plait-2x3")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(r.header("content-type"), Some("application/pdf"));
    assert!(r.body.starts_with(b"%PDF"));
    let r = post(&app, "/v1/render?format=dxf&material=ply_3", fixture("plait-2x3")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert!(r.text().contains("SECTION"));
    let r = post(&app, "/v1/render?purpose=cut_stencil&material=pet_190", fixture("stencil-plait-4x4-pet190")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(r.header("content-type"), Some("image/svg+xml"));
    // The fabrication path returns the exported bytes verbatim.
    let e = api::export(
        &fixture("stencil-plait-4x4-pet190"),
        Some("cut_stencil"),
        None,
        Some("pet_190"),
        &api::FabOptions { format: Some("svg".into()), ..Default::default() },
    )
    .unwrap();
    assert_eq!(r.body, e.bytes);
    // The Stencil preview View is a drawing.
    let r = post(&app, "/v1/render?view=stencil", fixture("plait-2x3")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    // A View on a fabrication Artifact is a conflict, as in the CLI.
    post(&app, "/v1/render?format=dxf&view=xray", fixture("plait-2x3")).await.error(400, "view_purpose_conflict");
}

#[tokio::test]
async fn views_sizes_and_resolution() {
    let app = app();
    for view in ["finished", "skeleton", "construction", "xray", "stencil"] {
        let r = post(&app, &format!("/v1/render?view={view}&embed=false"), fixture("plait-2x3")).await;
        assert_eq!(r.status, 200, "{view}: {}", r.text());
        let png = post(&app, &format!("/v1/render?view={view}&format=png&dpi=72"), fixture("plait-2x3")).await;
        assert_eq!(png.status, 200, "{view}: {}", png.text());
    }
    // `size` sets the cell pitch: 120 mm on the longest side (3 cells).
    let svg = post(&app, "/v1/render?size=120mm&embed=false", fixture("plait-2x3")).await.text();
    let by_cell = post(&app, "/v1/render?cell=40&embed=false", fixture("plait-2x3")).await.text();
    assert_eq!(svg, by_cell);
    post(&app, "/v1/render?size=120mm&cell=4", fixture("plait-2x3")).await.error(400, "bad_option");
    post(&app, "/v1/render?size=512px", fixture("plait-2x3")).await.error(400, "px_size_not_png");
    post(&app, "/v1/render?size=12", fixture("plait-2x3")).await.error(400, "bad_size");
    let r = post(&app, "/v1/render?size=512px&format=png", fixture("plait-2x3")).await;
    assert_eq!(r.status, 200, "{}", r.text());
    post(&app, "/v1/render?dpi=0", fixture("plait-2x3")).await.error(400, "bad_dpi");
    post(&app, "/v1/render?dpi=100000&format=png", fixture("plait-2x3")).await.error(400, "bad_dpi");
}

#[tokio::test]
async fn compact_previews() {
    let app = app();
    let r = get(&app, "/v1/compact/K10203000093.svg?embed=false").await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(svg_sha256(&r.body), PLAIT_SVG_NO_EMBED);
    assert_eq!(r.header("cache-control"), Some("public, max-age=86400"));
    assert!(r.header("content-security-policy").unwrap().starts_with("default-src 'none'"));
    let r = get(&app, "/v1/compact/K10203000093.png?dpi=96").await;
    assert_eq!(r.status, 200);
    assert!(r.body.starts_with(b"\x89PNG"));
    get(&app, "/v1/compact/K10203000093.gif").await.error(404, "not_found");
    get(&app, "/v1/compact/K10203000093").await.error(404, "not_found");
    get(&app, "/v1/compact/Kxyz.svg").await.error(422, "bad_compact_code");
    get(&app, "/v1/compact/%3Cscript%3E.svg").await.error(422, "bad_compact_code");
    get(&app, "/v1/compact/K10203000093.svg?format=pdf").await.error(400, "bad_option");
}

#[tokio::test]
async fn errors_use_the_cli_envelope() {
    let app = app();
    let v = post(&app, "/v1/render?view=moon", fixture("plait-2x3")).await.error(400, "bad_view");
    assert_eq!(v["exit"], 1);
    post(&app, "/v1/render?colour=red", fixture("plait-2x3")).await.error(400, "bad_option");
    post(&app, "/v1/render?format=gif", fixture("plait-2x3")).await.error(400, "bad_format");
    let v = post(&app, "/v1/render", "hello").await.error(422, "unrecognised_input");
    assert_eq!(v["exit"], 3);
    post(&app, "/v1/render", "").await.error(422, "empty_input");
    post(&app, "/v1/analyze", "{").await.error(422, "invalid_json");
    post(&app, "/v1/render?purpose=chart", fixture("plait-2x3")).await.error(501, "not_available");
    let r = send(&app, axum::http::Method::DELETE, "/v1/render", &[], Vec::new()).await;
    r.error(405, "method_not_allowed");
}

#[tokio::test]
async fn work_budget() {
    let design = knotwork_core::Design::grid(knotwork_core::GridSource::new(300, 4));
    let big = api::write_pretty(&knotwork_format::Document::new(design, Default::default())).unwrap();
    let v = post(&app(), "/v1/render", big.clone()).await.error(422, "design_too_large");
    assert_eq!(v["error"]["details"], json!({ "what": "columns", "value": 300.0, "limit": 256.0 }));
    post(&app(), "/v1/analyze", big.clone()).await.error(422, "design_too_large");
    post(&app(), "/v1/validate", big).await.error(422, "design_too_large");
    // The Crossing budget (plait 2×3 has 7 Crossings).
    let tight = app_with(Limits { max_crossings: 6, ..unlimited() });
    let v = post(&tight, "/v1/render", fixture("plait-2x3")).await.error(422, "design_too_large");
    assert_eq!(v["error"]["details"]["what"], "Crossing count");
    get(&tight, "/v1/compact/K10203000093.svg").await.error(422, "design_too_large");
    // The PNG pixel budget.
    post(&app(), "/v1/render?format=png&size=2000mm&dpi=1200", fixture("plait-2x3"))
        .await
        .error(422, "raster_too_large");
}

#[tokio::test]
async fn body_limit_is_413() {
    let small = app_with(Limits { max_body_bytes: 1024, ..unlimited() });
    let v = post(&small, "/v1/render", vec![b' '; 4096]).await.error(413, "input_too_large");
    assert_eq!(v["error"]["details"]["limit_bytes"], 1024);
    post(&small, "/v1/analyze", vec![b' '; 4096]).await.error(413, "input_too_large");
    // knotwork-format's own 16 MiB limit maps to 413 as well.
    assert_eq!(knotwork_server::config::MAX_BODY_BYTES, 16 * 1024 * 1024);
}

#[tokio::test]
async fn render_timeout_is_503() {
    let slow = app_with(Limits { render_timeout: Duration::ZERO, ..unlimited() });
    let r = post(&slow, "/v1/render", fixture("plait-20x20")).await;
    r.error(503, "render_timeout");
    assert!(r.header("retry-after").is_some());
}

#[tokio::test]
async fn no_gallery_or_browse_route() {
    let app = app();
    for path in [
        "/",
        "/v1",
        "/v1/",
        "/v1/docs",
        "/v1/docs/",
        "/v1/gallery",
        "/v1/browse",
        "/v1/search",
        "/v1/shares",
        "/v1/public",
        "/v1/users",
        "/gallery",
        "/explore",
        "/s",
        "/s/",
        "/sitemap.xml",
    ] {
        get(&app, path).await.error(404, "not_found");
    }
    let r = get(&app, "/robots.txt").await;
    assert_eq!(r.text(), "User-agent: *\nDisallow: /\n");
}

#[tokio::test]
async fn security_headers_everywhere() {
    for r in [get(&app(), "/healthz").await, get(&app(), "/nope").await, post(&app(), "/v1/render", "x").await] {
        assert_eq!(r.header("x-content-type-options"), Some("nosniff"));
        assert_eq!(r.header("referrer-policy"), Some("no-referrer"));
        assert_eq!(r.header("x-robots-tag"), Some("noindex, nofollow, noarchive"));
        assert!(r.header("content-security-policy").is_some());
        // CORS is off by default.
        assert!(r.header("access-control-allow-origin").is_none());
    }
}
