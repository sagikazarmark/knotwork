//! `/s/{token}`: the public side of a share link — one minimal HTML page per
//! Document (strict CSP, no third-party assets, no scripts), its SVG and its
//! `.knot`. A token that is malformed, unknown, revoked or expired, or whose
//! Document is gone, is a plain 404; nothing links one share to another.

use std::sync::LazyLock;

use axum::extract::{Path, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::api;
use crate::auth::sha256_hex;
use crate::docs::store_error;
use crate::error::{ApiError, ApiResult};
use crate::render::{RenderQuery, render};
use crate::store::DocMeta;

/// The page's only style sheet (inline, allowed by its hash).
const CSS: &str = "body{margin:0;font:16px/1.5 system-ui,sans-serif;color:#1b1b1b;background:#fafaf7}\
main{max-width:46rem;margin:0 auto;padding:1.5rem}h1{font-size:1.25rem;margin:0 0 1rem}\
img{display:block;max-width:100%;height:auto;max-height:75vh;margin:0 auto 1rem;background:#fff}\
p{margin:.5rem 0}a{color:#0b5394}.note{color:#555;font-size:.875rem}";

static CSS_HASH: LazyLock<String> = LazyLock::new(|| format!("'sha256-{}'", STANDARD.encode(Sha256::digest(CSS))));

/// The page's Content-Security-Policy: its own images and the one inline
/// style; no scripts, frames, forms, fonts or connections.
pub fn page_csp() -> String {
    format!(
        "default-src 'none'; img-src 'self'; style-src {}; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        *CSS_HASH
    )
}

/// Share tokens: 43 URL-safe base64 characters (256 bits).
fn check_token(t: &str) -> bool {
    t.len() == 43 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The shared Document of a token (404 for anything else). An expired
/// link is deleted on sight.
async fn resolve(s: &AppState, token: &str) -> ApiResult<(DocMeta, Vec<u8>)> {
    if s.storage().is_none() || !check_token(token) {
        return Err(ApiError::not_found());
    }
    let store = s.store()?;
    let id = sha256_hex(token.as_bytes());
    let now = s.now();
    let found = s
        .blocking(move || {
            let Some(rec) = store.get_share(&id)? else { return Ok(None) };
            if rec.expired(now) {
                store.delete_share(&id)?;
                return Ok(None);
            }
            store.get_doc(&rec.owner, &rec.doc)
        })
        .await?
        .map_err(store_error)?;
    found.ok_or_else(ApiError::not_found)
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            c => o.push(c),
        }
    }
    o
}

/// The shared `.knot`: the stored file, minus the editor's reference
/// underlay image (private to the device — exports strip it too).
fn shared_document(bytes: &[u8]) -> ApiResult<Vec<u8>> {
    let l = api::load(bytes)?;
    if !l.doc.editor.ext.contains_key("underlay") {
        return Ok(bytes.to_vec());
    }
    let mut doc = l.doc;
    doc.editor.ext.remove("underlay");
    Ok(api::write_pretty(&doc)?)
}

fn page(bytes: &[u8], token: &str, web_app: Option<&str>) -> ApiResult<String> {
    let l = api::load(bytes)?;
    let title = l.doc.meta.title.clone().filter(|t| !t.trim().is_empty());
    let heading = title.as_deref().map_or_else(|| "A shared knot".to_owned(), esc);
    let open = match (web_app, l.compact_code()) {
        (Some(base), Some(code)) => {
            let lossy = !l.doc.design.compact_losses().is_empty()
                || l.doc.style != knotwork_geom::Style::default()
                || !l.doc.meta.is_empty();
            format!(
                "<p><a href=\"{}\" rel=\"noopener noreferrer\">Open in Knotwork Studio</a>{}</p>",
                esc(&knotwork_format::compact::url(&code, base)),
                if lossy {
                    " <span class=\"note\">(the Design only; Style and other details stay in the file)</span>"
                } else {
                    ""
                }
            )
        }
        _ => String::new(),
    };
    Ok(format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"robots\" content=\"noindex,nofollow,noarchive\"><meta name=\"referrer\" content=\"no-referrer\">\
<title>{heading} — Knotwork</title><style>{CSS}</style></head><body><main>\
<h1>{heading}</h1><img src=\"{token}/knot.svg\" alt=\"{heading}\">{open}\
<p><a href=\"{token}/shared.knot\" download>Download the .knot file</a></p>\
<p class=\"note\">Shared privately with a link. It is not listed or searchable anywhere; \
the owner can revoke the link at any time.</p></main></body></html>\n"
    ))
}

fn with_type(body: impl IntoResponse, content_type: &'static str) -> Response {
    let mut r = body.into_response();
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    r
}

/// `GET /s/{token}`: the share page.
pub async fn page_handler(State(s): State<AppState>, Path(token): Path<String>) -> ApiResult<Response> {
    let (_meta, bytes) = resolve(&s, &token).await?;
    let web = s.config().web_app_url.clone();
    let html = s.work(move || page(&bytes, &token, web.as_deref())).await?;
    let mut r = with_type(html, "text/html; charset=utf-8");
    if let Ok(v) = HeaderValue::from_str(&page_csp()) {
        r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, v);
    }
    Ok(r)
}

/// `GET /s/{token}/knot.svg`: the Finished drawing, without the embedded
/// Document.
pub async fn svg_handler(State(s): State<AppState>, Path(token): Path<String>) -> ApiResult<Response> {
    let (_meta, bytes) = resolve(&s, &token).await?;
    let limits = s.config().limits.clone();
    let q = RenderQuery { embed: Some(false), ..RenderQuery::default() };
    let a = s.work(move || render(&bytes, &q, &limits)).await?;
    let mut r = with_type(a.bytes, "image/svg+xml");
    r.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; img-src data:"),
    );
    Ok(r)
}

/// `GET /s/{token}/shared.knot`: the Document as a download.
pub async fn knot_handler(State(s): State<AppState>, Path(token): Path<String>) -> ApiResult<Response> {
    let (_meta, bytes) = resolve(&s, &token).await?;
    let out = s.work(move || shared_document(&bytes)).await?;
    let mut r = with_type(out, "application/json");
    r.headers_mut()
        .insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("attachment; filename=\"shared.knot\""));
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaping_and_tokens() {
        assert_eq!(esc("<a href=\"x\">'&'</a>"), "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;");
        assert!(check_token(&crate::auth::random_secret()));
        assert!(!check_token("short"));
        assert!(!check_token(&"/".repeat(43)));
        assert!(page_csp().contains("'sha256-"));
    }
}
