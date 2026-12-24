//! Knotwork's optional server add-on: a render API over the
//! same crates as the CLI, private Document storage behind
//! operator-issued API tokens, and single-Document share links. There is no
//! gallery, index, browse or search endpoint, by design.
//!
//! [`router`] builds the whole HTTP service from an [`AppState`]; the
//! `knotwork-server` binary adds flags, logging and graceful shutdown.
#![warn(missing_docs)]

pub mod analyze;
pub mod api;
pub mod auth;
pub mod budget;
pub mod config;
pub mod docs;
pub mod error;
mod http;
pub mod limit;
pub mod render;
pub mod share;
pub mod store;

use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, header};
use axum::middleware::from_fn;
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use tokio::sync::Semaphore;

pub use auth::Tokens;
pub use config::{Config, Limits};
use error::{ApiError, ApiResult};
pub use store::{FsStore, MemStore, Quota, Store};

/// Unix seconds now (injectable so tests can expire share links).
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// The system clock.
pub fn system_clock() -> Clock {
    Arc::new(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()))
}

/// Private storage: the operator's API tokens and a backend. Without it
/// the server is a render API only and every storage and share route is 404.
#[derive(Clone)]
pub struct Storage {
    /// Token hashes → owners.
    pub tokens: Tokens,
    /// The backend.
    pub store: Arc<dyn Store>,
}

/// The shared state of every handler.
#[derive(Clone)]
pub struct AppState {
    inner: Arc<Inner>,
}

struct Inner {
    config: Config,
    workers: Arc<Semaphore>,
    storage: Option<Storage>,
    clock: Clock,
    limiter: limit::RateLimiter,
}

impl AppState {
    /// A render-only state with these settings.
    pub fn new(config: Config) -> AppState {
        AppState::build(config, None, system_clock())
    }

    /// A state with private storage and share links.
    pub fn with_storage(config: Config, storage: Storage) -> AppState {
        AppState::build(config, Some(storage), system_clock())
    }

    /// Every part given.
    pub fn build(config: Config, storage: Option<Storage>, clock: Clock) -> AppState {
        let workers = Arc::new(Semaphore::new(config.limits.render_workers.max(1)));
        let limiter = limit::RateLimiter::new(config.limits.rate_per_sec, config.limits.rate_burst);
        AppState { inner: Arc::new(Inner { config, workers, storage, clock, limiter }) }
    }

    /// The settings.
    pub fn config(&self) -> &Config {
        &self.inner.config
    }

    /// The rate limiter.
    pub fn limiter(&self) -> &limit::RateLimiter {
        &self.inner.limiter
    }

    /// Storage, when configured.
    pub fn storage(&self) -> Option<&Storage> {
        self.inner.storage.as_ref()
    }

    /// The storage backend (404 when storage is off).
    pub fn store(&self) -> ApiResult<Arc<dyn Store>> {
        self.storage().map(|s| s.store.clone()).ok_or_else(ApiError::not_found)
    }

    /// Unix seconds now.
    pub fn now(&self) -> u64 {
        (self.inner.clock)()
    }

    /// The per-owner quota.
    pub fn quota(&self) -> Quota {
        let l = &self.config().limits;
        Quota { docs: l.quota_docs, bytes: l.quota_bytes, shares_per_doc: l.max_shares_per_doc }
    }

    /// Runs blocking I/O (storage calls) off the async threads; no worker
    /// limit, no timeout beyond the request's.
    pub async fn blocking<T, F>(&self, f: F) -> ApiResult<T>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        tokio::task::spawn_blocking(f)
            .await
            .map_err(|_| ApiError::internal("storage_failed", "the storage call failed unexpectedly"))
    }

    /// Runs CPU-bound work (load, weave, lay out, draw) on a blocking
    /// thread, at most `render_workers` at once, within `render_timeout`
    /// (waiting for a worker included). A timed-out job keeps its worker
    /// until it ends, so runaway work cannot pile up; a panic is a 500.
    pub async fn work<T, F>(&self, f: F) -> ApiResult<T>
    where
        T: Send + 'static,
        F: FnOnce() -> ApiResult<T> + Send + 'static,
    {
        let limit = self.config().limits.render_timeout;
        let deadline = tokio::time::Instant::now() + limit;
        let permit = match tokio::time::timeout_at(deadline, self.inner.workers.clone().acquire_owned()).await {
            Ok(Ok(p)) => p,
            Ok(Err(_)) => return Err(ApiError::internal("workers_closed", "the render workers are shut down")),
            Err(_) => return Err(ApiError::unavailable("busy", "every render worker is busy; try again", 2)),
        };
        let job = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            f()
        });
        match tokio::time::timeout_at(deadline, job).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Err(ApiError::internal("render_failed", "the render failed unexpectedly")),
            Err(_) => Err(ApiError::unavailable(
                "render_timeout",
                format!("the work took longer than {} s; lower the size or simplify the Design", limit.as_secs()),
                5,
            )),
        }
    }
}

async fn healthz() -> Response {
    render::json_response(&serde_json::json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }))
}

async fn robots() -> Response {
    ([(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"))], "User-agent: *\nDisallow: /\n")
        .into_response()
}

/// The CORS layer for the configured origins (`None`: CORS off, no
/// `Access-Control-*` header is ever sent). Origins that are not valid
/// header values are skipped (the binary refuses them at start-up).
fn cors(config: &Config) -> Option<tower_http::cors::CorsLayer> {
    use axum::http::Method;
    use tower_http::cors::{AllowOrigin, CorsLayer};
    let origins: Vec<HeaderValue> = config.cors_origins.iter().filter_map(|o| HeaderValue::from_str(o).ok()).collect();
    if origins.is_empty() {
        return None;
    }
    Some(
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::IF_NONE_MATCH])
            .expose_headers([header::ETAG, header::RETRY_AFTER, header::CONTENT_DISPOSITION])
            .max_age(std::time::Duration::from_secs(600)),
    )
}

/// The HTTP service.
pub fn router(state: AppState) -> Router {
    let limits = &state.config().limits;
    let cors = cors(state.config());
    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/robots.txt", get(robots))
        .route("/v1/render", post(render::render_handler))
        .route("/v1/analyze", post(render::analyze_handler))
        .route("/v1/validate", post(render::validate_handler))
        .route("/v1/compact/{file}", get(render::compact_handler))
        .route("/v1/docs", get(docs::list))
        .route("/v1/docs/{id}", get(docs::get).put(docs::put).delete(docs::delete))
        .route("/v1/docs/{id}/share", get(docs::share_list).post(docs::share_create).delete(docs::share_revoke_all))
        .route("/v1/docs/{id}/share/{share}", delete(docs::share_revoke))
        .route("/s/{token}", get(share::page_handler))
        .route("/s/{token}/knot.svg", get(share::svg_handler))
        .route("/s/{token}/shared.knot", get(share::knot_handler))
        .fallback(http::not_found)
        .method_not_allowed_fallback(http::method_not_allowed)
        .layer(DefaultBodyLimit::max(limits.max_body_bytes))
        .layer(from_fn_with_state(state.clone(), limit::rate_limit))
        .layer(from_fn_with_state(state.clone(), http::request_timeout))
        .layer(from_fn(http::security_headers))
        .layer(from_fn(http::request_log));
    let app = match cors {
        Some(c) => app.layer(c),
        None => app,
    };
    app.with_state(state)
}
