//! Helpers shared by the integration tests: requests through
//! `tower::ServiceExt::oneshot`, fixtures, hashes.
#![allow(dead_code)]

use std::path::PathBuf;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tower::ServiceExt;

/// A response, collected.
pub struct Res {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

impl Res {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&self.body)))
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|v| v.to_str().unwrap())
    }

    /// Asserts an error envelope with this status and code; returns it.
    pub fn error(&self, status: u16, code: &str) -> Value {
        assert_eq!(self.status.as_u16(), status, "{}", String::from_utf8_lossy(&self.body));
        let v = self.json();
        assert_eq!(v["schema"], "knot.error/1", "{v}");
        assert_eq!(v["ok"], false);
        assert_eq!(v["tool"]["name"], "knotwork-server");
        assert_eq!(v["error"]["code"], code, "{v}");
        assert!(v["error"]["message"].is_string());
        assert!(v["error"]["details"].is_object());
        assert!(v["exit"].as_u64().is_some_and(|e| (1..=4).contains(&e)));
        v
    }
}

/// Sends one request.
pub async fn send(app: &Router, method: Method, uri: &str, headers: &[(&str, &str)], body: impl Into<Vec<u8>>) -> Res {
    let mut b = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let r = app.clone().oneshot(b.body(Body::from(body.into())).unwrap()).await.unwrap();
    let status = r.status();
    let headers = r.headers().clone();
    let body = r.into_body().collect().await.unwrap().to_bytes().to_vec();
    Res { status, headers, body }
}

pub async fn get(app: &Router, uri: &str) -> Res {
    send(app, Method::GET, uri, &[], Vec::new()).await
}

pub async fn post(app: &Router, uri: &str, body: impl Into<Vec<u8>>) -> Res {
    send(app, Method::POST, uri, &[], body).await
}

pub fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures")
}

/// `docs/spec/fixtures/1.0.0/<name>/fixture.knot`.
pub fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixtures_root().join("1.0.0").join(name).join("fixture.knot")).unwrap()
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// CLI `render` hashes for plait-2x3, with the generator version checked separately.
pub const PLAIT_SVG_NO_EMBED: &str = "8bed93906ca6a82d56bfba28d3a0ebc445d8366edda8a658f850ac7c034b1d38";
pub const PLAIT_SVG: &str = "95e114a495a404e1c40064286f68670ba4cc4e0d2a3a03857b54a0e3e85983bb";

pub fn svg_sha256(bytes: &[u8]) -> String {
    let svg = std::str::from_utf8(bytes).unwrap();
    let generator = concat!("Knotwork ", env!("CARGO_PKG_VERSION"));
    assert!(svg.contains(generator));
    sha256(svg.replace(generator, "Knotwork [version]").as_bytes())
}

/// The `knotwork` binary for live CLI parity (`KNOTWORK_BIN`), if set.
pub fn knot_bin() -> Option<PathBuf> {
    std::env::var_os("KNOTWORK_BIN").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Default limits without rate limiting (the tests send many requests from
/// one client).
pub fn unlimited() -> knotwork_server::Limits {
    knotwork_server::Limits { rate_per_sec: 0.0, ..knotwork_server::Limits::default() }
}
