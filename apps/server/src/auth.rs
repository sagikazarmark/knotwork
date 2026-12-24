//! API tokens: issued by the operator (`knotwork-server token new <owner>`),
//! stored **hashed** (SHA-256) in the tokens file, presented as
//! `Authorization: Bearer <token>`. Tokens are 256-bit random values, so a
//! fast hash is the right one (nothing to brute-force).

use std::collections::HashMap;
use std::fmt::Write as _;

use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::error::ApiError;

/// Prefix of API tokens (so secret scanners and people recognise them).
pub const TOKEN_PREFIX: &str = "knot_";

/// `n` random bytes from the operating system.
pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("the operating system's random source failed");
    b
}

/// A fresh 256-bit secret, URL-safe base64 without padding (43 characters).
pub fn random_secret() -> String {
    URL_SAFE_NO_PAD.encode(random_bytes::<32>())
}

/// Lower-case hex SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(64);
    for b in Sha256::digest(bytes).iter() {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// A new API token for the tokens file: `(token, line)`; the token is shown
/// once, the line (`<owner> <sha256>`) is what the file keeps.
pub fn new_token(owner: &str) -> Result<(String, String), String> {
    check_owner(owner)?;
    let token = format!("{TOKEN_PREFIX}{}", random_secret());
    let line = format!("{owner} {}", sha256_hex(token.as_bytes()));
    Ok((token, line))
}

/// Owner ids: `[a-z0-9][a-z0-9_-]{0,63}` (they name directories).
pub fn check_owner(owner: &str) -> Result<(), String> {
    let ok = !owner.is_empty()
        && owner.len() <= 64
        && owner.bytes().next().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && owner.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if ok { Ok(()) } else { Err(format!("owner {owner:?} must match [a-z0-9][a-z0-9_-]{{0,63}}")) }
}

/// The operator's tokens: SHA-256 → owner.
#[derive(Clone, Debug, Default)]
pub struct Tokens {
    by_hash: HashMap<String, String>,
}

impl Tokens {
    /// Parses a tokens file: one `<owner> <sha256-hex>` per line, `#`
    /// comments and blank lines ignored. An owner may hold several tokens
    /// (rotation); a hash may appear once.
    pub fn parse(text: &str) -> Result<Tokens, String> {
        let mut by_hash = HashMap::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = |m: String| format!("tokens file line {}: {m}", i + 1);
            let mut parts = line.split_whitespace();
            let (Some(owner), Some(hash), None) = (parts.next(), parts.next(), parts.next()) else {
                return Err(at("expected `<owner> <sha256-hex>`".into()));
            };
            check_owner(owner).map_err(at)?;
            let hash = hash.strip_prefix("sha256:").unwrap_or(hash).to_ascii_lowercase();
            if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(at("the hash must be 64 hex digits (SHA-256 of the token)".into()));
            }
            if by_hash.insert(hash, owner.to_owned()).is_some() {
                return Err(at("this token hash is listed twice".into()));
            }
        }
        Ok(Tokens { by_hash })
    }

    /// Adds a plain token (tests and embedding).
    pub fn insert(&mut self, owner: &str, token: &str) {
        self.by_hash.insert(sha256_hex(token.as_bytes()), owner.to_owned());
    }

    /// The owner of a presented token.
    pub fn owner(&self, token: &str) -> Option<&str> {
        if token.is_empty() || token.len() > 512 {
            return None;
        }
        self.by_hash.get(&sha256_hex(token.as_bytes())).map(String::as_str)
    }

    /// Number of tokens.
    pub fn len(&self) -> usize {
        self.by_hash.len()
    }

    /// True without tokens.
    pub fn is_empty(&self) -> bool {
        self.by_hash.is_empty()
    }
}

/// The bearer token of a request, if any.
pub fn bearer(parts: &Parts) -> Option<&str> {
    let v = parts.headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = v.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
}

/// An authenticated owner (401 otherwise; 404 when storage is off).
#[derive(Clone, Debug)]
pub struct Owner(pub String);

impl FromRequestParts<AppState> for Owner {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let Some(storage) = state.storage() else { return Err(ApiError::not_found()) };
        bearer(parts)
            .and_then(|t| storage.tokens.owner(t))
            .map(|o| Owner(o.to_owned()))
            .ok_or_else(ApiError::unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_round_trip() {
        let (token, line) = new_token("alice").unwrap();
        assert!(token.starts_with(TOKEN_PREFIX) && token.len() == TOKEN_PREFIX.len() + 43);
        let t = Tokens::parse(&format!("# comment\n\n{line}\nbob sha256:{}\n", "A".repeat(64))).unwrap();
        assert_eq!(t.owner(&token), Some("alice"));
        assert_eq!(t.owner("knot_wrong"), None);
        assert_eq!(t.len(), 2);
        // The file never holds the token itself.
        assert!(!line.contains(&token[TOKEN_PREFIX.len()..]));
    }

    #[test]
    fn bad_tokens_files() {
        assert!(Tokens::parse("alice").is_err());
        assert!(Tokens::parse("alice abc").is_err());
        assert!(Tokens::parse(&format!("Alice {}", "a".repeat(64))).is_err());
        assert!(Tokens::parse(&format!("../x {}", "a".repeat(64))).is_err());
        let h = "a".repeat(64);
        assert!(Tokens::parse(&format!("a {h}\nb {h}")).is_err());
        assert!(new_token("../etc").is_err());
    }

    #[test]
    fn secrets_are_long_and_distinct() {
        let a = random_secret();
        assert_eq!(a.len(), 43);
        assert!(a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        assert_ne!(a, random_secret());
    }
}
