//! Hardening: rate limiting per client (owner or address), CORS off by
//! default and an allow-list when configured.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Method, Request};
use common::*;
use http_body_util::BodyExt;
use knotwork_server::{AppState, Config, Limits, MemStore, Storage, Tokens, router};
use tower::ServiceExt;

const ALICE: &str = "knot_alice-token";

/// A request from `ip`, as `axum::serve` with connect info delivers it.
async fn from(app: &Router, ip: &str, uri: &str, headers: &[(&str, &str)]) -> Res {
    let mut b = Request::builder().method(Method::GET).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let mut req = b.body(Body::empty()).unwrap();
    let addr: SocketAddr = format!("{ip}:40000").parse().unwrap_or_else(|_| format!("[{ip}]:40000").parse().unwrap());
    req.extensions_mut().insert(ConnectInfo(addr));
    let r = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (r.status(), r.headers().clone());
    Res { status, headers, body: r.into_body().collect().await.unwrap().to_bytes().to_vec() }
}

fn limited(config: Config) -> Router {
    let mut tokens = Tokens::default();
    tokens.insert("alice", ALICE);
    let config = Config { limits: Limits { rate_per_sec: 0.001, rate_burst: 2, ..Limits::default() }, ..config };
    router(AppState::with_storage(config, Storage { tokens, store: Arc::new(MemStore::new()) }))
}

const PREVIEW: &str = "/v1/compact/K10203000093.svg";

#[tokio::test]
async fn rate_limit_per_address() {
    let app = limited(Config::default());
    for _ in 0..2 {
        assert_eq!(from(&app, "192.0.2.1", PREVIEW, &[]).await.status, 200);
    }
    let r = from(&app, "192.0.2.1", PREVIEW, &[]).await;
    let v = r.error(429, "rate_limited");
    assert!(r.header("retry-after").unwrap().parse::<u64>().unwrap() >= 1);
    assert!(v["error"]["details"]["retry_after_s"].as_u64().is_some());
    // Every route counts, including 404s; /healthz does not.
    assert_eq!(from(&app, "192.0.2.1", "/nope", &[]).await.status, 429);
    assert_eq!(from(&app, "192.0.2.1", "/healthz", &[]).await.status, 200);
    // Another address has its own bucket; an IPv6 client is limited by its /64.
    assert_eq!(from(&app, "192.0.2.2", PREVIEW, &[]).await.status, 200);
    for _ in 0..2 {
        assert_eq!(from(&app, "2001:db8::1", PREVIEW, &[]).await.status, 200);
    }
    assert_eq!(from(&app, "2001:db8::2", PREVIEW, &[]).await.status, 429);
    assert_eq!(from(&app, "2001:db8:0:1::1", PREVIEW, &[]).await.status, 200);
}

#[tokio::test]
async fn rate_limit_per_owner() {
    let app = limited(Config::default());
    let auth = format!("Bearer {ALICE}");
    let h = [("authorization", auth.as_str())];
    assert_eq!(from(&app, "192.0.2.1", "/v1/docs", &h).await.status, 200);
    assert_eq!(from(&app, "192.0.2.2", "/v1/docs", &h).await.status, 200);
    // Alice's bucket follows her token across addresses…
    from(&app, "192.0.2.3", "/v1/docs", &h).await.error(429, "rate_limited");
    // …and does not spend the addresses' buckets; a wrong token counts against the address.
    assert_eq!(from(&app, "192.0.2.3", PREVIEW, &[]).await.status, 200);
    let bad = [("authorization", "Bearer knot_guess")];
    assert_eq!(from(&app, "192.0.2.3", "/v1/docs", &bad).await.status, 404);
    from(&app, "192.0.2.3", "/v1/docs", &bad).await.error(429, "rate_limited");
}

#[tokio::test]
async fn forwarded_for_only_when_trusted() {
    let xff = [("x-forwarded-for", "203.0.113.9, 198.51.100.4")];
    // Untrusted: the header is ignored, every request is the proxy's.
    let app = limited(Config::default());
    from(&app, "10.0.0.1", PREVIEW, &xff).await;
    from(&app, "10.0.0.1", PREVIEW, &[("x-forwarded-for", "198.51.100.5")]).await;
    assert_eq!(from(&app, "10.0.0.1", PREVIEW, &[("x-forwarded-for", "198.51.100.6")]).await.status, 429);
    // Trusted: the last hop the proxy appended is the client.
    let app = limited(Config { trust_forwarded_for: true, ..Config::default() });
    from(&app, "10.0.0.1", PREVIEW, &xff).await;
    from(&app, "10.0.0.1", PREVIEW, &xff).await;
    assert_eq!(from(&app, "10.0.0.1", PREVIEW, &xff).await.status, 429);
    assert_eq!(from(&app, "10.0.0.1", PREVIEW, &[("x-forwarded-for", "198.51.100.5")]).await.status, 200);
}

#[tokio::test]
async fn cors_off_by_default_and_allow_listed() {
    let origin = [("origin", "https://app.example.org")];
    let off = router(AppState::new(Config::default()));
    let r = send(&off, Method::GET, PREVIEW, &origin, Vec::new()).await;
    assert!(r.headers.keys().all(|k| !k.as_str().starts_with("access-control-")), "{:?}", r.headers);
    let r = send(
        &off,
        Method::OPTIONS,
        "/v1/render",
        &[("origin", "https://app.example.org"), ("access-control-request-method", "POST")],
        Vec::new(),
    )
    .await;
    assert!(r.header("access-control-allow-origin").is_none());

    let on =
        router(AppState::new(Config { cors_origins: vec!["https://app.example.org".into()], ..Config::default() }));
    let r = send(&on, Method::GET, PREVIEW, &origin, Vec::new()).await;
    assert_eq!(r.header("access-control-allow-origin"), Some("https://app.example.org"));
    let r = send(&on, Method::GET, PREVIEW, &[("origin", "https://evil.example")], Vec::new()).await;
    assert!(r.header("access-control-allow-origin").is_none());
    let r = send(
        &on,
        Method::OPTIONS,
        "/v1/render",
        &[("origin", "https://app.example.org"), ("access-control-request-method", "POST")],
        Vec::new(),
    )
    .await;
    assert_eq!(r.status, 200);
    assert_eq!(r.header("access-control-allow-origin"), Some("https://app.example.org"));
    assert!(r.header("access-control-allow-methods").unwrap().contains("POST"));
}
