//! Errors as HTTP responses: the CLI's `knot.error/1` envelope
//! with a status code chosen by the error's kind and code.

use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

use crate::api::{self, ErrorKind};

/// `tool` of the envelope: the server's name and version, the core version
/// and the PRNG (as `knotwork --json`).
pub fn tool_info() -> Value {
    let v = env!("CARGO_PKG_VERSION");
    json!({ "name": "knotwork-server", "version": v, "core": v, "prng": "chacha8" })
}

/// A failed request (boxed: handlers return it by value).
#[derive(Clone, Debug)]
pub struct ApiError(Box<ErrorBody>);

impl std::ops::Deref for ApiError {
    type Target = ErrorBody;
    fn deref(&self) -> &ErrorBody {
        &self.0
    }
}

impl std::ops::DerefMut for ApiError {
    fn deref_mut(&mut self) -> &mut ErrorBody {
        &mut self.0
    }
}

/// An HTTP status plus the `knot.error/1` body.
#[derive(Clone, Debug)]
pub struct ErrorBody {
    /// HTTP status.
    pub status: StatusCode,
    /// Category; gives the envelope's `exit` (the CLI's exit code 1–4).
    pub kind: ErrorKind,
    /// Stable snake_case code (the CLI's codes where one exists).
    pub code: &'static str,
    /// Human message (English).
    pub message: String,
    /// Structured details (an object).
    pub details: Value,
    /// Extra response headers (`WWW-Authenticate`, `Retry-After`).
    pub headers: Vec<(HeaderName, HeaderValue)>,
}

impl ApiError {
    /// A new error with empty details.
    pub fn new(status: StatusCode, kind: ErrorKind, code: &'static str, message: impl Into<String>) -> ApiError {
        ApiError(Box::new(ErrorBody {
            status,
            kind,
            code,
            message: message.into(),
            details: json!({}),
            headers: Vec::new(),
        }))
    }

    /// 400, a bad query parameter or body option.
    pub fn usage(code: &'static str, message: impl Into<String>) -> ApiError {
        ApiError::new(StatusCode::BAD_REQUEST, ErrorKind::Usage, code, message)
    }

    /// 404: no such route, Document or share link. Deliberately the same
    /// for "never existed", "belongs to someone else", "revoked" and
    /// "expired".
    pub fn not_found() -> ApiError {
        ApiError::new(StatusCode::NOT_FOUND, ErrorKind::Input, "not_found", "not found")
    }

    /// 401 with `WWW-Authenticate: Bearer`.
    pub fn unauthorized() -> ApiError {
        let mut e = ApiError::new(
            StatusCode::UNAUTHORIZED,
            ErrorKind::Usage,
            "unauthorized",
            "a valid API token is required (Authorization: Bearer <token>)",
        );
        e.headers.push((header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer")));
        e
    }

    /// 413: the request body exceeds the limit.
    pub fn too_large(limit: usize) -> ApiError {
        ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            ErrorKind::Input,
            "input_too_large",
            format!("the request body exceeds the {limit}-byte limit"),
        )
        .with_details(json!({ "limit_bytes": limit }))
    }

    /// 500.
    pub fn internal(code: &'static str, message: impl Into<String>) -> ApiError {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, ErrorKind::Internal, code, message)
    }

    /// 503 with `Retry-After`: every render worker is busy, or the work
    /// ran out of time.
    pub fn unavailable(code: &'static str, message: impl Into<String>, retry_after_s: u64) -> ApiError {
        let mut e = ApiError::new(StatusCode::SERVICE_UNAVAILABLE, ErrorKind::Internal, code, message);
        e.headers.push((header::RETRY_AFTER, HeaderValue::from(retry_after_s)));
        e
    }

    /// Attaches details.
    pub fn with_details(mut self, details: Value) -> ApiError {
        self.details = details;
        self
    }

    /// The CLI's exit code for this kind (usage 1, validation 2, input 3,
    /// internal 4).
    pub fn exit(&self) -> u8 {
        match self.kind {
            ErrorKind::Usage => 1,
            ErrorKind::Validation => 2,
            ErrorKind::Input => 3,
            ErrorKind::Internal => 4,
        }
    }

    /// The `knot.error/1` envelope.
    pub fn envelope(&self) -> Value {
        json!({
            "schema": "knot.error/1",
            "tool": tool_info(),
            "ok": false,
            "exit": self.exit(),
            "error": { "code": self.code, "message": self.message, "details": self.details },
        })
    }
}

impl From<api::Error> for ApiError {
    fn from(e: api::Error) -> ApiError {
        let status = match (e.kind, e.code) {
            (_, "input_too_large") => StatusCode::PAYLOAD_TOO_LARGE,
            (ErrorKind::Usage, _) => StatusCode::BAD_REQUEST,
            (ErrorKind::Validation | ErrorKind::Input, _) => StatusCode::UNPROCESSABLE_ENTITY,
            (ErrorKind::Internal, "not_available") => StatusCode::NOT_IMPLEMENTED,
            (ErrorKind::Internal, _) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        ApiError(Box::new(ErrorBody {
            status,
            kind: e.kind,
            code: e.code,
            message: e.message,
            details: e.details,
            headers: Vec::new(),
        }))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut body = serde_json::to_vec_pretty(&self.envelope()).unwrap_or_default();
        body.push(b'\n');
        let mut r =
            (self.status, [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))], body).into_response();
        let code = self.code;
        for (k, v) in self.0.headers {
            r.headers_mut().insert(k, v);
        }
        // For the request log (the code, never the message: messages may
        // quote the input).
        r.extensions_mut().insert(ErrorCode(code));
        r
    }
}

/// The error code of a response, read by the request log.
#[derive(Clone, Copy, Debug)]
pub struct ErrorCode(pub &'static str);

/// Result of a handler.
pub type ApiResult<T> = Result<T, ApiError>;
