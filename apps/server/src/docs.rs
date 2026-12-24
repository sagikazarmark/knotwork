//! `/v1/docs`: an owner's private Documents (PUT, GET, DELETE, list) and the
//! owner's side of share links (create, list, revoke).

use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::api::{self, ErrorKind};
use crate::auth::{Owner, random_secret, sha256_hex};
use crate::error::{ApiError, ApiResult};
use crate::render::{Body, json_response};
use crate::store::{Put, ShareRecord, StoreError, check_doc_id, check_share_id};

/// Maps a storage failure: quotas are 507, a missing Document 404, a
/// backend failure 500 (logged for the operator, never echoed).
pub fn store_error(e: StoreError) -> ApiError {
    match e {
        StoreError::NotFound => ApiError::not_found(),
        StoreError::Quota { what, limit } => ApiError::new(
            StatusCode::INSUFFICIENT_STORAGE,
            ErrorKind::Validation,
            "quota_exceeded",
            format!("this would exceed your {what} quota ({limit})"),
        )
        .with_details(json!({ "what": what, "limit": limit })),
        StoreError::Backend(m) => {
            tracing::error!(target: "knotwork_server::store", error = %m, "storage backend failed");
            ApiError::internal("storage_failed", "the storage backend failed")
        }
    }
}

fn doc_id(id: &str) -> ApiResult<()> {
    if check_doc_id(id) {
        Ok(())
    } else {
        Err(ApiError::usage("bad_id", "Document ids match [a-z0-9][a-z0-9_-]{0,127}"))
    }
}

fn status_json(status: StatusCode, v: &Value) -> Response {
    let mut r = json_response(v);
    *r.status_mut() = status;
    r
}

/// `GET /v1/docs`: the caller's own Documents. Without a valid token this
/// is a plain 404 — there is no listing for anyone else to find.
pub async fn list(State(s): State<AppState>, owner: Result<Owner, ApiError>) -> ApiResult<Response> {
    let Ok(Owner(owner)) = owner else { return Err(ApiError::not_found()) };
    let store = s.store()?;
    let docs = s.blocking(move || store.list_docs(&owner)).await?.map_err(store_error)?;
    let l = &s.config().limits;
    Ok(json_response(&json!({
        "docs": docs,
        "usage": {
            "docs": docs.len(),
            "bytes": docs.iter().map(|d| d.bytes).sum::<u64>(),
            "quota_docs": l.quota_docs,
            "quota_bytes": l.quota_bytes,
        },
    })))
}

/// `PUT /v1/docs/{id}`: stores a Document (any input `knotwork` reads; `.knot`
/// JSON is kept byte for byte, anything else is stored as `.knot`).
pub async fn put(
    State(s): State<AppState>,
    Owner(owner): Owner,
    Path(id): Path<String>,
    Body(body): Body,
) -> ApiResult<Response> {
    doc_id(&id)?;
    let (bytes, title, notices) = s
        .work(move || {
            let l = api::load(&body)?;
            let bytes = if l.origin == "knot" { body.to_vec() } else { api::write_pretty(&l.doc)? };
            Ok((bytes, l.doc.meta.title.clone(), l.notices))
        })
        .await?;
    let store = s.store()?;
    let (now, quota) = (s.now(), s.quota());
    let put = s.blocking(move || store.put_doc(&owner, &id, &bytes, title, now, &quota)).await?.map_err(store_error)?;
    let (status, meta) = match put {
        Put::Created(m) => (StatusCode::CREATED, m),
        Put::Replaced(m) => (StatusCode::OK, m),
    };
    let mut r = status_json(status, &json!({ "doc": meta, "notices": notices }));
    if let Ok(v) = HeaderValue::from_str(&format!("\"{}\"", meta.sha256)) {
        r.headers_mut().insert(header::ETAG, v);
    }
    Ok(r)
}

/// `GET /v1/docs/{id}`: the stored `.knot`.
pub async fn get(
    State(s): State<AppState>,
    Owner(owner): Owner,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    doc_id(&id)?;
    let store = s.store()?;
    let fetch_id = id.clone();
    let Some((meta, bytes)) = s.blocking(move || store.get_doc(&owner, &fetch_id)).await?.map_err(store_error)? else {
        return Err(ApiError::not_found());
    };
    let etag = format!("\"{}\"", meta.sha256);
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        return Ok(StatusCode::NOT_MODIFIED.into_response());
    }
    let mut r = ([(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))], bytes).into_response();
    let h = r.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&etag) {
        h.insert(header::ETAG, v);
    }
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{id}.knot\"")) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    Ok(r)
}

/// `DELETE /v1/docs/{id}`: deletes the Document and revokes its links.
pub async fn delete(State(s): State<AppState>, Owner(owner): Owner, Path(id): Path<String>) -> ApiResult<Response> {
    doc_id(&id)?;
    let store = s.store()?;
    if s.blocking(move || store.delete_doc(&owner, &id)).await?.map_err(store_error)? {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(ApiError::not_found())
    }
}

/// Body of `POST /v1/docs/{id}/share` (optional).
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ShareRequest {
    /// Lifetime in seconds (default: until revoked, or the server's
    /// maximum when it sets one).
    expires_in: Option<u64>,
}

/// The public URL of a share token.
pub fn share_url(s: &AppState, token: &str) -> String {
    match &s.config().public_url {
        Some(base) => format!("{}/s/{token}", base.trim_end_matches('/')),
        None => format!("/s/{token}"),
    }
}

fn share_json(r: &ShareRecord) -> Value {
    json!({ "id": r.id, "doc": r.doc, "created_at": r.created_at, "expires_at": r.expires_at })
}

/// `POST /v1/docs/{id}/share`: a new unguessable link (256 random bits) to
/// this one Document. The token is returned once and stored only hashed.
pub async fn share_create(
    State(s): State<AppState>,
    Owner(owner): Owner,
    Path(id): Path<String>,
    Body(body): Body,
) -> ApiResult<Response> {
    doc_id(&id)?;
    let req: ShareRequest = if body.iter().all(u8::is_ascii_whitespace) {
        ShareRequest::default()
    } else {
        serde_json::from_slice(&body).map_err(|e| ApiError::usage("bad_option", format!("share request: {e}")))?
    };
    let max = s.config().limits.max_share_ttl.map(|d| d.as_secs());
    let ttl = match (req.expires_in, max) {
        (Some(0), _) => return Err(ApiError::usage("bad_option", "expires_in must be ≥ 1 second")),
        (Some(t), Some(m)) if t > m => {
            return Err(ApiError::usage("bad_option", format!("expires_in exceeds this server's maximum ({m} s)")));
        }
        (t, m) => t.or(m),
    };
    let token = random_secret();
    let now = s.now();
    let rec = ShareRecord {
        id: sha256_hex(token.as_bytes()),
        owner,
        doc: id,
        created_at: now,
        expires_at: ttl.map(|t| now.saturating_add(t)),
    };
    let store = s.store()?;
    let quota = s.quota();
    let stored = rec.clone();
    s.blocking(move || store.put_share(&stored, now, &quota)).await?.map_err(store_error)?;
    let mut v = share_json(&rec);
    v["token"] = json!(token);
    v["url"] = json!(share_url(&s, &token));
    Ok(status_json(StatusCode::CREATED, &v))
}

/// `GET /v1/docs/{id}/share`: the Document's links (ids and expiry; tokens
/// cannot be recovered).
pub async fn share_list(State(s): State<AppState>, Owner(owner): Owner, Path(id): Path<String>) -> ApiResult<Response> {
    doc_id(&id)?;
    let store = s.store()?;
    let now = s.now();
    let shares = s
        .blocking(move || {
            if store.get_doc(&owner, &id)?.is_none() {
                return Err(StoreError::NotFound);
            }
            store.list_shares(&owner, &id)
        })
        .await?
        .map_err(store_error)?;
    let shares: Vec<Value> = shares.iter().filter(|r| !r.expired(now)).map(share_json).collect();
    Ok(json_response(&json!({ "shares": shares })))
}

/// `DELETE /v1/docs/{id}/share`: revokes every link to the Document.
pub async fn share_revoke_all(
    State(s): State<AppState>,
    Owner(owner): Owner,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    doc_id(&id)?;
    let store = s.store()?;
    let n = s
        .blocking(move || {
            if store.get_doc(&owner, &id)?.is_none() {
                return Err(StoreError::NotFound);
            }
            let mut n = 0;
            for r in store.list_shares(&owner, &id)? {
                n += usize::from(store.delete_share(&r.id)?);
            }
            Ok(n)
        })
        .await?
        .map_err(store_error)?;
    Ok(json_response(&json!({ "revoked": n })))
}

/// `DELETE /v1/docs/{id}/share/{share}`: revokes one link.
pub async fn share_revoke(
    State(s): State<AppState>,
    Owner(owner): Owner,
    Path((id, share)): Path<(String, String)>,
) -> ApiResult<Response> {
    doc_id(&id)?;
    if !check_share_id(&share) {
        return Err(ApiError::not_found());
    }
    let store = s.store()?;
    let found = s
        .blocking(move || match store.get_share(&share)? {
            Some(r) if r.owner == owner && r.doc == id => store.delete_share(&share),
            _ => Ok(false),
        })
        .await?
        .map_err(store_error)?;
    if found { Ok(StatusCode::NO_CONTENT.into_response()) } else { Err(ApiError::not_found()) }
}
