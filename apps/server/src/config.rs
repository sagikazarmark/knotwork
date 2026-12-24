//! Server settings: limits, URLs, CORS. The binary fills them from flags and
//! environment variables (`main.rs`); tests build them directly.

use std::time::Duration;

/// Default request body limit: the `.knot` file limit (16 MiB).
pub const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Work and abuse limits.
#[derive(Clone, Debug)]
pub struct Limits {
    /// Largest request body, bytes (default 16 MiB, the `.knot` limit).
    pub max_body_bytes: usize,
    /// Largest Grid/Polar/lattice side in cells (and Unit size of a Border)
    /// the render work budget accepts.
    pub max_grid_side: u32,
    /// Most Crossings the render work budget accepts.
    pub max_crossings: usize,
    /// Highest PNG resolution.
    pub max_dpi: f64,
    /// Largest PNG side, pixels.
    pub max_png_side_px: u32,
    /// Largest PNG area, pixels.
    pub max_png_pixels: u64,
    /// Renders that run at once (each on a blocking thread).
    pub render_workers: usize,
    /// Longest a render may wait for a worker plus run before the request
    /// fails with 503.
    pub render_timeout: Duration,
    /// Longest a whole request may take (reading the body included).
    pub request_timeout: Duration,
    /// Rate limit: tokens added per second to each client's bucket (0 turns
    /// rate limiting off).
    pub rate_per_sec: f64,
    /// Rate limit: bucket size (the burst a client may send at once).
    pub rate_burst: u32,
    /// Storage quota: Documents per owner.
    pub quota_docs: usize,
    /// Storage quota: bytes per owner.
    pub quota_bytes: u64,
    /// Live share links per Document.
    pub max_shares_per_doc: usize,
    /// Longest share-link lifetime a request may ask for (`None`: links may
    /// be permanent until revoked).
    pub max_share_ttl: Option<Duration>,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_body_bytes: MAX_BODY_BYTES,
            max_grid_side: 256,
            max_crossings: 150_000,
            max_dpi: 1200.0,
            max_png_side_px: 8192,
            max_png_pixels: 32 * 1024 * 1024,
            render_workers: std::thread::available_parallelism().map_or(2, |n| n.get()),
            render_timeout: Duration::from_secs(30),
            request_timeout: Duration::from_secs(60),
            rate_per_sec: 2.0,
            rate_burst: 30,
            quota_docs: 1000,
            quota_bytes: 256 * 1024 * 1024,
            max_shares_per_doc: 32,
            max_share_ttl: None,
        }
    }
}

/// Everything the router needs besides storage and tokens.
#[derive(Clone, Debug, Default)]
pub struct Config {
    /// Limits.
    pub limits: Limits,
    /// The server's public base URL (`https://knotwork.example.org`), used to
    /// spell share-link URLs; without it they are relative (`/s/<token>`).
    pub public_url: Option<String>,
    /// The web app's base URL (`https://app.example.org/`): share pages of
    /// Grid Designs link to `<web app>#k=<Compact code>`.
    pub web_app_url: Option<String>,
    /// Origins allowed to call the API from a browser (CORS). Empty: CORS
    /// off — no `Access-Control-*` headers are ever sent.
    pub cors_origins: Vec<String>,
    /// Take the client address for rate limiting from the last
    /// `X-Forwarded-For` entry (only behind a reverse proxy that sets it).
    pub trust_forwarded_for: bool,
}
