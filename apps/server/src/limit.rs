//! Rate limiting: one token bucket per client — the owner for a request with
//! a valid API token, else the client address (an IPv6 client by its /64).
//! Over the limit: 429 `rate_limited` with `Retry-After`. Buckets live in
//! memory only and are dropped once full again; addresses are never logged
//! or stored.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::AppState;
use crate::api::ErrorKind;
use crate::error::ApiError;

/// Most buckets kept before full ones are swept.
const SWEEP_AT: usize = 10_000;

struct Bucket {
    tokens: f64,
    last: Instant,
}

/// Token buckets by client key.
pub struct RateLimiter {
    rate: f64,
    burst: f64,
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl RateLimiter {
    /// `rate` tokens a second into buckets of `burst`; `rate ≤ 0` turns
    /// limiting off.
    pub fn new(rate: f64, burst: u32) -> RateLimiter {
        RateLimiter { rate, burst: f64::from(burst.max(1)), buckets: Mutex::new(HashMap::new()) }
    }

    /// True when limiting is on.
    pub fn enabled(&self) -> bool {
        self.rate > 0.0 && self.rate.is_finite()
    }

    /// Takes one token from `key`'s bucket at `now`, or says how long until
    /// one is available.
    pub fn check(&self, key: &str, now: Instant) -> Result<(), Duration> {
        if !self.enabled() {
            return Ok(());
        }
        let mut map = self.buckets.lock().unwrap_or_else(|p| p.into_inner());
        if map.len() >= SWEEP_AT {
            let (rate, burst) = (self.rate, self.burst);
            map.retain(|_, b| b.tokens + now.saturating_duration_since(b.last).as_secs_f64() * rate < burst);
        }
        let b = map.entry(key.to_owned()).or_insert(Bucket { tokens: self.burst, last: now });
        b.tokens = (b.tokens + now.saturating_duration_since(b.last).as_secs_f64() * self.rate).min(self.burst);
        b.last = now;
        if b.tokens >= 1.0 {
            b.tokens -= 1.0;
            Ok(())
        } else {
            Err(Duration::from_secs_f64((1.0 - b.tokens) / self.rate))
        }
    }
}

/// The rate-limit key of an address: IPv4 as is, IPv6 by its /64.
pub fn ip_key(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => format!("ip:{v4}"),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => format!("ip:{v4}"),
            None => {
                let s = v6.segments();
                format!("ip6:{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
            }
        },
    }
}

fn client_key(s: &AppState, req: &Request) -> String {
    let headers = req.headers();
    // A valid token: the owner's bucket, wherever they connect from.
    if let Some(storage) = s.storage()
        && let Some(owner) = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .and_then(|(_, t)| storage.tokens.owner(t.trim()))
    {
        return format!("owner:{owner}");
    }
    if s.config().trust_forwarded_for
        && let Some(ip) = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse::<IpAddr>().ok())
    {
        return ip_key(ip);
    }
    match req.extensions().get::<ConnectInfo<SocketAddr>>() {
        Some(ConnectInfo(addr)) => ip_key(addr.ip()),
        None => "unknown".to_owned(),
    }
}

/// The middleware (`/healthz` is exempt).
pub async fn rate_limit(State(s): State<AppState>, req: Request, next: Next) -> Response {
    if req.uri().path() == "/healthz" || !s.limiter().enabled() {
        return next.run(req).await;
    }
    let key = client_key(&s, &req);
    match s.limiter().check(&key, Instant::now()) {
        Ok(()) => next.run(req).await,
        Err(wait) => {
            let secs = wait.as_secs_f64().ceil().max(1.0) as u64;
            let mut e = ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                ErrorKind::Usage,
                "rate_limited",
                format!("too many requests; retry in {secs} s"),
            )
            .with_details(json!({ "retry_after_s": secs }));
            e.headers.push((axum::http::header::RETRY_AFTER, secs.into()));
            e.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_refill() {
        let l = RateLimiter::new(2.0, 3);
        let t = Instant::now();
        for _ in 0..3 {
            assert!(l.check("a", t).is_ok());
        }
        let wait = l.check("a", t).unwrap_err();
        assert!((wait.as_secs_f64() - 0.5).abs() < 1e-9);
        assert!(l.check("b", t).is_ok(), "buckets are per key");
        assert!(l.check("a", t + Duration::from_millis(500)).is_ok());
        assert!(l.check("a", t + Duration::from_millis(500)).is_err());
        // Never more than the burst.
        let later = t + Duration::from_secs(3600);
        for _ in 0..3 {
            assert!(l.check("a", later).is_ok());
        }
        assert!(l.check("a", later).is_err());
        assert!(RateLimiter::new(0.0, 1).check("a", t).is_ok());
    }

    #[test]
    fn keys() {
        assert_eq!(ip_key("192.0.2.7".parse().unwrap()), "ip:192.0.2.7");
        assert_eq!(ip_key("2001:db8:1:2:3:4:5:6".parse().unwrap()), "ip6:2001:db8:1:2::/64");
        assert_eq!(ip_key("2001:db8:1:2:ffff::1".parse().unwrap()), "ip6:2001:db8:1:2::/64");
        assert_eq!(ip_key("::ffff:192.0.2.7".parse().unwrap()), "ip:192.0.2.7");
    }
}
