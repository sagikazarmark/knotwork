//! Private storage and share links: auth failures, owner isolation, quotas,
//! share-link create/fetch/revoke/expire, and what is kept at rest.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::Router;
use axum::http::Method;
use common::*;
use knotwork_server::{AppState, Config, FsStore, Limits, MemStore, Storage, Tokens, api, router};
use serde_json::{Value, json};

const ALICE: &str = "knot_alice-token-0123456789abcdefghijklmnopqrstuvwx";
const BOB: &str = "knot_bob-token-0123456789abcdefghijklmnopqrstuvwxyz0";
const T0: u64 = 1_800_000_000;

struct Env {
    app: Router,
    clock: Arc<AtomicU64>,
    dir: tempfile::TempDir,
}

fn env_with(limits: Limits) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let mut tokens = Tokens::default();
    tokens.insert("alice", ALICE);
    tokens.insert("bob", BOB);
    let store = Arc::new(FsStore::open(dir.path()).unwrap());
    let clock = Arc::new(AtomicU64::new(T0));
    let c = clock.clone();
    let config = Config {
        limits,
        public_url: Some("https://knotwork.example.org/".into()),
        web_app_url: Some("https://app.example.org/".into()),
        ..Config::default()
    };
    let state = AppState::build(config, Some(Storage { tokens, store }), Arc::new(move || c.load(Ordering::SeqCst)));
    Env { app: router(state), clock, dir }
}

fn env() -> Env {
    env_with(unlimited())
}

fn auth(token: &str) -> String {
    format!("Bearer {token}")
}

async fn put(app: &Router, token: &str, id: &str, body: impl Into<Vec<u8>>) -> Res {
    send(app, Method::PUT, &format!("/v1/docs/{id}"), &[("authorization", &auth(token))], body).await
}

async fn req(app: &Router, method: Method, token: &str, uri: &str) -> Res {
    send(app, method, uri, &[("authorization", &auth(token))], Vec::new()).await
}

async fn share(app: &Router, token: &str, id: &str, body: &str) -> Res {
    send(app, Method::POST, &format!("/v1/docs/{id}/share"), &[("authorization", &auth(token))], body).await
}

fn token_of(r: &Res) -> String {
    assert_eq!(r.status, 201, "{}", r.text());
    r.json()["token"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn auth_failures() {
    let e = env();
    let app = &e.app;
    let r = send(app, Method::PUT, "/v1/docs/k", &[], fixture("plait-2x3")).await;
    r.error(401, "unauthorized");
    assert_eq!(r.header("www-authenticate"), Some("Bearer"));
    put(app, "knot_wrong", "k", fixture("plait-2x3")).await.error(401, "unauthorized");
    send(app, Method::PUT, "/v1/docs/k", &[("authorization", &format!("Basic {ALICE}"))], "x")
        .await
        .error(401, "unauthorized");
    send(app, Method::PUT, "/v1/docs/k", &[("authorization", "Bearer")], "x").await.error(401, "unauthorized");
    for (m, uri) in [
        (Method::GET, "/v1/docs/k"),
        (Method::DELETE, "/v1/docs/k"),
        (Method::POST, "/v1/docs/k/share"),
        (Method::GET, "/v1/docs/k/share"),
        (Method::DELETE, "/v1/docs/k/share"),
    ] {
        send(app, m.clone(), uri, &[], Vec::new()).await.error(401, "unauthorized");
        req(app, m, "knot_wrong", uri).await.error(401, "unauthorized");
    }
    // The listing does not even admit to existing without a valid token.
    get(app, "/v1/docs").await.error(404, "not_found");
    req(app, Method::GET, "knot_wrong", "/v1/docs").await.error(404, "not_found");
    assert_eq!(req(app, Method::GET, ALICE, "/v1/docs").await.status, 200);
}

#[tokio::test]
async fn documents_crud() {
    let e = env();
    let app = &e.app;
    let plait = fixture("plait-2x3");
    let r = put(app, ALICE, "plait", plait.clone()).await;
    assert_eq!(r.status, 201, "{}", r.text());
    let meta = r.json()["doc"].clone();
    assert_eq!(meta["id"], "plait");
    assert_eq!(meta["bytes"], plait.len());
    assert_eq!(meta["sha256"], sha256(&plait));
    assert_eq!(meta["created_at"], T0);
    // Stored byte for byte.
    let r = req(app, Method::GET, ALICE, "/v1/docs/plait").await;
    assert_eq!(r.status, 200);
    assert_eq!(r.body, plait);
    assert_eq!(r.header("content-type"), Some("application/json"));
    let etag = r.header("etag").unwrap().to_owned();
    let r = send(app, Method::GET, "/v1/docs/plait", &[("authorization", &auth(ALICE)), ("if-none-match", &etag)], "")
        .await;
    assert_eq!(r.status, 304);
    // Replace: any input `knotwork` reads; a Compact code is stored as .knot.
    e.clock.store(T0 + 5, Ordering::SeqCst);
    let r = put(app, ALICE, "plait", "K10203000093").await;
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(
        (r.json()["doc"]["created_at"].as_u64(), r.json()["doc"]["updated_at"].as_u64()),
        (Some(T0), Some(T0 + 5))
    );
    let stored = req(app, Method::GET, ALICE, "/v1/docs/plait").await.body;
    assert!(stored.starts_with(b"{"));
    assert_eq!(api::load(&stored).unwrap().compact_code().as_deref(), Some("K10203000093"));
    // Listing.
    put(app, ALICE, "another", fixture("solomon-2x2")).await;
    let v = req(app, Method::GET, ALICE, "/v1/docs").await.json();
    let ids: Vec<&str> = v["docs"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["another", "plait"]);
    assert_eq!(v["usage"]["docs"], 2);
    // Delete.
    assert_eq!(req(app, Method::DELETE, ALICE, "/v1/docs/plait").await.status, 204);
    req(app, Method::GET, ALICE, "/v1/docs/plait").await.error(404, "not_found");
    req(app, Method::DELETE, ALICE, "/v1/docs/plait").await.error(404, "not_found");
    // Bad ids and bad Documents.
    put(app, ALICE, "Bad", plait.clone()).await.error(400, "bad_id");
    put(app, ALICE, "a.b", plait.clone()).await.error(400, "bad_id");
    put(app, ALICE, "..", plait.clone()).await.error(400, "bad_id");
    put(app, ALICE, "junk", "hello").await.error(422, "unrecognised_input");
    put(app, ALICE, "junk", "{").await.error(422, "invalid_json");
}

#[tokio::test]
async fn owners_are_isolated() {
    let e = env();
    let app = &e.app;
    put(app, ALICE, "k", fixture("plait-2x3")).await;
    let link = token_of(&share(app, ALICE, "k", "").await);
    // Bob sees nothing of Alice's: not her Document, not its links, not her list.
    req(app, Method::GET, BOB, "/v1/docs/k").await.error(404, "not_found");
    req(app, Method::DELETE, BOB, "/v1/docs/k").await.error(404, "not_found");
    req(app, Method::GET, BOB, "/v1/docs/k/share").await.error(404, "not_found");
    req(app, Method::DELETE, BOB, "/v1/docs/k/share").await.error(404, "not_found");
    share(app, BOB, "k", "").await.error(404, "not_found");
    let share_id = sha256(link.as_bytes());
    req(app, Method::DELETE, BOB, &format!("/v1/docs/k/share/{share_id}")).await.error(404, "not_found");
    assert_eq!(req(app, Method::GET, BOB, "/v1/docs").await.json()["docs"], json!([]));
    // Bob's own `k` is a different Document.
    assert_eq!(put(app, BOB, "k", fixture("solomon-2x2")).await.status, 201);
    assert_eq!(req(app, Method::GET, ALICE, "/v1/docs/k").await.body, fixture("plait-2x3"));
    assert_eq!(req(app, Method::GET, BOB, "/v1/docs/k").await.body, fixture("solomon-2x2"));
    // Alice's link still works and still shows Alice's Document.
    assert_eq!(get(app, &format!("/s/{link}/shared.knot")).await.body, fixture("plait-2x3"));
}

#[tokio::test]
async fn quotas() {
    let e = env_with(Limits { quota_docs: 2, quota_bytes: 4096, max_shares_per_doc: 1, ..unlimited() });
    let app = &e.app;
    put(app, ALICE, "a", "K10203000093").await;
    put(app, ALICE, "b", "K10203000093").await;
    let v = put(app, ALICE, "c", "K10203000093").await.error(507, "quota_exceeded");
    assert_eq!(v["error"]["details"], json!({ "what": "documents", "limit": 2 }));
    // Replacing is not a new Document; Bob has his own quota.
    assert_eq!(put(app, ALICE, "a", "K10203000093").await.status, 200);
    assert_eq!(put(app, BOB, "c", "K10203000093").await.status, 201);
    let mut padded = fixture("plait-2x3");
    padded.extend(vec![b' '; 4096]);
    let v = put(app, BOB, "big", padded).await.error(507, "quota_exceeded");
    assert_eq!(v["error"]["details"]["what"], "bytes");
    // Share links per Document.
    token_of(&share(app, ALICE, "a", "").await);
    share(app, ALICE, "a", "").await.error(507, "quota_exceeded");
    // Body limit.
    let small = env_with(Limits { max_body_bytes: 100, ..unlimited() });
    put(&small.app, ALICE, "x", vec![b' '; 1000]).await.error(413, "input_too_large");
}

#[tokio::test]
async fn share_links() {
    let e = env();
    let app = &e.app;
    put(app, ALICE, "plait", fixture("plait-2x3")).await;
    let r = share(app, ALICE, "plait", "").await;
    let v = r.json();
    let token = token_of(&r);
    assert_eq!(token.len(), 43, "256 bits, URL-safe base64");
    assert!(token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    assert_eq!(v["url"], format!("https://knotwork.example.org/s/{token}"));
    assert_eq!(v["id"], sha256(token.as_bytes()));
    assert_eq!(v["expires_at"], Value::Null);
    assert_eq!(r.header("cache-control"), Some("no-store"));
    // Two links to one Document are unrelated tokens.
    let other = token_of(&share(app, ALICE, "plait", "{}").await);
    assert_ne!(token, other);

    // The page: minimal HTML, strict CSP, nothing third-party, not indexable.
    let page = get(app, &format!("/s/{token}")).await;
    assert_eq!(page.status, 200, "{}", page.text());
    assert_eq!(page.header("content-type"), Some("text/html; charset=utf-8"));
    let csp = page.header("content-security-policy").unwrap();
    assert!(csp.starts_with("default-src 'none'; img-src 'self'; style-src 'sha256-"), "{csp}");
    assert!(csp.contains("frame-ancestors 'none'") && !csp.contains("unsafe") && !csp.contains("script"));
    assert_eq!(page.header("x-robots-tag"), Some("noindex, nofollow, noarchive"));
    assert_eq!(page.header("referrer-policy"), Some("no-referrer"));
    let html = page.text();
    assert!(!html.contains("<script") && !html.contains("src=\"http") && !html.contains("@import"));
    assert!(html.contains(&format!("src=\"{token}/knot.svg\"")));
    assert!(html.contains("href=\"https://app.example.org/#k=K10203000093\""), "{html}");
    assert!(html.contains("noindex"));
    // The style's hash is the one in the CSP.
    let style = html.split("<style>").nth(1).unwrap().split("</style>").next().unwrap();
    use base64::Engine;
    use sha2::Digest;
    let h = base64::engine::general_purpose::STANDARD.encode(sha2::Sha256::digest(style.as_bytes()));
    assert!(csp.contains(&format!("'sha256-{h}'")));
    // Its picture and file.
    let svg = get(app, &format!("/s/{token}/knot.svg")).await;
    assert_eq!(svg.header("content-type"), Some("image/svg+xml"));
    assert_eq!(svg_sha256(&svg.body), PLAIT_SVG_NO_EMBED);
    let file = get(app, &format!("/s/{token}/shared.knot")).await;
    assert_eq!(file.body, fixture("plait-2x3"));
    assert!(file.header("content-disposition").unwrap().starts_with("attachment"));

    // The owner lists links by id only; tokens are not recoverable.
    let list = req(app, Method::GET, ALICE, "/v1/docs/plait/share").await;
    assert_eq!(list.json()["shares"].as_array().unwrap().len(), 2);
    assert!(!list.text().contains(&token));
    // Revoke one.
    let id = sha256(token.as_bytes());
    assert_eq!(req(app, Method::DELETE, ALICE, &format!("/v1/docs/plait/share/{id}")).await.status, 204);
    for p in ["", "/knot.svg", "/shared.knot"] {
        get(app, &format!("/s/{token}{p}")).await.error(404, "not_found");
    }
    req(app, Method::DELETE, ALICE, &format!("/v1/docs/plait/share/{id}")).await.error(404, "not_found");
    assert_eq!(get(app, &format!("/s/{other}")).await.status, 200);
    // Revoke all.
    assert_eq!(req(app, Method::DELETE, ALICE, "/v1/docs/plait/share").await.json(), json!({ "revoked": 1 }));
    get(app, &format!("/s/{other}")).await.error(404, "not_found");
    // Deleting the Document revokes its links.
    let t3 = token_of(&share(app, ALICE, "plait", "").await);
    req(app, Method::DELETE, ALICE, "/v1/docs/plait").await;
    get(app, &format!("/s/{t3}")).await.error(404, "not_found");
    // Malformed and unknown tokens.
    for t in ["x", "../../etc/passwd", &"A".repeat(43), &"A".repeat(44)] {
        assert_eq!(get(app, &format!("/s/{t}")).await.status, 404, "{t}");
    }
    share(app, ALICE, "missing", "").await.error(404, "not_found");
    share(app, ALICE, "plait", "{\"public\": true}").await.error(400, "bad_option");
}

#[tokio::test]
async fn share_links_expire() {
    let e = env();
    let app = &e.app;
    put(app, ALICE, "k", fixture("plait-2x3")).await;
    let r = share(app, ALICE, "k", "{\"expires_in\": 60}").await;
    assert_eq!(r.json()["expires_at"], T0 + 60);
    let token = token_of(&r);
    e.clock.store(T0 + 59, Ordering::SeqCst);
    assert_eq!(get(app, &format!("/s/{token}")).await.status, 200);
    e.clock.store(T0 + 60, Ordering::SeqCst);
    get(app, &format!("/s/{token}")).await.error(404, "not_found");
    get(app, &format!("/s/{token}/knot.svg")).await.error(404, "not_found");
    assert_eq!(req(app, Method::GET, ALICE, "/v1/docs/k/share").await.json()["shares"], json!([]));
    // The expired record is gone from disk.
    let id = sha256(token.as_bytes());
    assert!(!e.dir.path().join(format!("shares/{id}.json")).exists());
    share(app, ALICE, "k", "{\"expires_in\": 0}").await.error(400, "bad_option");
    // A server maximum caps and defaults the lifetime.
    let capped = env_with(Limits { max_share_ttl: Some(Duration::from_secs(3600)), ..unlimited() });
    put(&capped.app, ALICE, "k", fixture("plait-2x3")).await;
    share(&capped.app, ALICE, "k", "{\"expires_in\": 3601}").await.error(400, "bad_option");
    assert_eq!(share(&capped.app, ALICE, "k", "").await.json()["expires_at"], T0 + 3600);
}

#[tokio::test]
async fn shared_file_drops_the_private_underlay() {
    let e = env();
    let app = &e.app;
    let mut doc: Value = serde_json::from_slice(&fixture("plait-2x3")).unwrap();
    doc["editor"] = json!({ "underlay": { "name": "client-photo.png", "mime": "image/png", "data": "iVBORw0KGgo=" } });
    let bytes = serde_json::to_vec_pretty(&doc).unwrap();
    put(app, ALICE, "k", bytes.clone()).await;
    // The owner gets the whole file back…
    assert_eq!(req(app, Method::GET, ALICE, "/v1/docs/k").await.body, bytes);
    // …a share link does not carry the reference image.
    let token = token_of(&share(app, ALICE, "k", "").await);
    let shared = get(app, &format!("/s/{token}/shared.knot")).await.text();
    assert!(!shared.contains("client-photo") && !shared.contains("iVBOR"), "{shared}");
    assert_eq!(
        api::load(shared.as_bytes()).unwrap().compact_code().as_deref(),
        Some("K10203000093"),
        "the Design is intact"
    );
}

#[tokio::test]
async fn nothing_secret_at_rest() {
    let e = env();
    let app = &e.app;
    put(app, ALICE, "k", fixture("plait-2x3")).await;
    let token = token_of(&share(app, ALICE, "k", "").await);
    let mut files = Vec::new();
    let mut stack = vec![e.dir.path().to_path_buf()];
    while let Some(d) = stack.pop() {
        for f in std::fs::read_dir(d).unwrap() {
            let p = f.unwrap().path();
            if p.is_dir() { stack.push(p) } else { files.push(p) }
        }
    }
    assert_eq!(files.len(), 3, "{files:?}"); // metadata, blob, share record
    for f in files {
        let text = String::from_utf8_lossy(&std::fs::read(&f).unwrap()).into_owned();
        for secret in [token.as_str(), ALICE, BOB] {
            assert!(!text.contains(secret), "{} holds a secret", f.display());
        }
    }
}

#[tokio::test]
async fn storage_off_means_404() {
    let app = router(AppState::new(Config { limits: unlimited(), ..Config::default() }));
    put(&app, ALICE, "k", fixture("plait-2x3")).await.error(404, "not_found");
    req(&app, Method::GET, ALICE, "/v1/docs").await.error(404, "not_found");
    get(&app, &format!("/s/{}", "A".repeat(43))).await.error(404, "not_found");
    // The in-memory backend serves the same API.
    let mut tokens = Tokens::default();
    tokens.insert("alice", ALICE);
    let mem = router(AppState::with_storage(
        Config { limits: unlimited(), ..Config::default() },
        Storage { tokens, store: Arc::new(MemStore::new()) },
    ));
    assert_eq!(put(&mem, ALICE, "k", fixture("plait-2x3")).await.status, 201);
    let r = share(&mem, ALICE, "k", "").await;
    let token = token_of(&r);
    assert_eq!(r.json()["url"], format!("/s/{token}"), "relative without a public URL");
    let page = get(&mem, &format!("/s/{token}")).await.text();
    assert!(!page.contains("#k="), "no web-app link without a web-app URL");
}
