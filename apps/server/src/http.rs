//! Request plumbing shared by every route: security headers, the request
//! log, the whole-request timeout and the 404/405 fallbacks.

use std::time::Instant;

use axum::extract::{MatchedPath, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::AppState;
use crate::api::ErrorKind;
use crate::error::{ApiError, ErrorCode};

/// Headers every response carries unless its handler set them: nothing is
/// indexed, framed, sniffed, cached or leaks a Referer (share-link tokens
/// live in URLs), and a response can load nothing.
pub async fn security_headers(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    for (k, v) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::CACHE_CONTROL, "no-store"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
        ),
    ] {
        if !h.contains_key(&k) {
            h.insert(k, HeaderValue::from_static(v));
        }
    }
    h.insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow, noarchive"));
    r
}

/// One log line per request: method, the *route template* (never the
/// path: share tokens and Compact codes are in paths), status, error code
/// and duration. No query strings, bodies, tokens or client addresses.
pub async fn request_log(req: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = req.method().clone();
    let route = req.extensions().get::<MatchedPath>().map_or_else(|| "-".to_owned(), |p| p.as_str().to_owned());
    let r = next.run(req).await;
    let code = r.extensions().get::<ErrorCode>().map_or("-", |c| c.0);
    tracing::info!(
        target: "knotwork_server::request",
        %method,
        route,
        status = r.status().as_u16(),
        code,
        ms = start.elapsed().as_millis() as u64,
    );
    r
}

/// Fails a request that takes longer than `request_timeout` (reading the
/// body included) with 503 `request_timeout`.
pub async fn request_timeout(State(s): State<AppState>, req: Request, next: Next) -> Response {
    let limit = s.config().limits.request_timeout;
    match tokio::time::timeout(limit, next.run(req)).await {
        Ok(r) => r,
        Err(_) => {
            ApiError::unavailable("request_timeout", format!("the request took longer than {} s", limit.as_secs()), 1)
                .into_response()
        }
    }
}

/// 404 for every path no route serves — in particular there is no index,
/// gallery, browse or search path anywhere.
pub async fn not_found() -> ApiError {
    ApiError::not_found()
}

/// 405 with the error envelope.
pub async fn method_not_allowed(method: Method) -> ApiError {
    ApiError::new(
        StatusCode::METHOD_NOT_ALLOWED,
        ErrorKind::Usage,
        "method_not_allowed",
        format!("{method} is not allowed here"),
    )
}
