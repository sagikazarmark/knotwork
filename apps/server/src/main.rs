//! `knotwork-server`: serves the Knotwork render API, and private storage with share
//! links when given a data directory and a tokens file. Every flag has a
//! `KNOTWORK_SERVER_*` environment variable.

use std::io::IsTerminal;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use clap::{Parser, Subcommand};
use knotwork_server::{AppState, Config, FsStore, Limits, Storage, Tokens, router};

/// Knotwork's optional server add-on: a render API over the Knotwork crates,
/// private Document storage and single-Document share links (no gallery).
#[derive(Parser, Debug)]
#[command(name = "knotwork-server", version, args_conflicts_with_subcommands = true)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    serve: Serve,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Serve (the default)
    Serve(Box<Serve>),
    /// Manage API tokens
    #[command(subcommand)]
    Token(TokenCommand),
}

#[derive(Subcommand, Debug)]
enum TokenCommand {
    /// Make a token for OWNER: prints the token once (give it to the owner)
    /// and the line to append to the tokens file (its SHA-256, not the token)
    New {
        /// Owner id, [a-z0-9][a-z0-9_-]{0,63}
        owner: String,
    },
}

#[derive(clap::Args, Debug, Clone)]
struct Serve {
    /// Address to listen on
    #[arg(long, env = "KNOTWORK_SERVER_BIND", default_value = "127.0.0.1:8080")]
    bind: SocketAddr,
    /// Directory for private storage (enables /v1/docs and share links, with --tokens-file)
    #[arg(long, env = "KNOTWORK_SERVER_DATA_DIR", requires = "tokens_file")]
    data_dir: Option<PathBuf>,
    /// API tokens file: lines of `<owner> <sha256-of-token>` (see `knotwork-server token new`); read at start-up
    #[arg(long, env = "KNOTWORK_SERVER_TOKENS_FILE", requires = "data_dir")]
    tokens_file: Option<PathBuf>,
    /// This server's public base URL, for share-link URLs (e.g. https://knotwork.example.org)
    #[arg(long, env = "KNOTWORK_SERVER_PUBLIC_URL", value_parser = parse_url)]
    public_url: Option<String>,
    /// Knotwork Studio's base URL; share pages of Grid Designs link to <URL>#k=<Compact code>
    #[arg(long, env = "KNOTWORK_SERVER_WEB_APP_URL", value_parser = parse_url)]
    web_app_url: Option<String>,
    /// Origin allowed to call the API from a browser (repeatable; CORS is off without one)
    #[arg(long = "cors-origin", env = "KNOTWORK_SERVER_CORS_ORIGINS", value_delimiter = ',', value_parser = parse_origin)]
    cors_origins: Vec<String>,
    /// Rate-limit by the last X-Forwarded-For hop (only behind a proxy that sets it)
    #[arg(long, env = "KNOTWORK_SERVER_TRUST_FORWARDED_FOR")]
    trust_forwarded_for: bool,
    /// Largest request body in bytes
    #[arg(long, env = "KNOTWORK_SERVER_MAX_BODY", default_value_t = Limits::default().max_body_bytes)]
    max_body: usize,
    /// Largest Grid side (cells) a render accepts
    #[arg(long, env = "KNOTWORK_SERVER_MAX_GRID_SIDE", default_value_t = Limits::default().max_grid_side)]
    max_grid_side: u32,
    /// Most Crossings a render accepts
    #[arg(long, env = "KNOTWORK_SERVER_MAX_CROSSINGS", default_value_t = Limits::default().max_crossings)]
    max_crossings: usize,
    /// Highest PNG dpi
    #[arg(long, env = "KNOTWORK_SERVER_MAX_DPI", default_value_t = Limits::default().max_dpi)]
    max_dpi: f64,
    /// Largest PNG side in pixels
    #[arg(long, env = "KNOTWORK_SERVER_MAX_PNG_SIDE", default_value_t = Limits::default().max_png_side_px)]
    max_png_side: u32,
    /// Largest PNG area in pixels
    #[arg(long, env = "KNOTWORK_SERVER_MAX_PNG_PIXELS", default_value_t = Limits::default().max_png_pixels)]
    max_png_pixels: u64,
    /// Renders run at once [default: the number of CPUs]
    #[arg(long, env = "KNOTWORK_SERVER_RENDER_WORKERS")]
    render_workers: Option<usize>,
    /// Seconds a render may wait for a worker and run
    #[arg(long, env = "KNOTWORK_SERVER_RENDER_TIMEOUT", default_value_t = 30)]
    render_timeout: u64,
    /// Seconds a whole request may take
    #[arg(long, env = "KNOTWORK_SERVER_REQUEST_TIMEOUT", default_value_t = 60)]
    request_timeout: u64,
    /// Requests a second each client's bucket refills (0: no rate limit)
    #[arg(long, env = "KNOTWORK_SERVER_RATE", default_value_t = Limits::default().rate_per_sec)]
    rate: f64,
    /// Requests a client may burst
    #[arg(long, env = "KNOTWORK_SERVER_BURST", default_value_t = Limits::default().rate_burst)]
    burst: u32,
    /// Documents per owner
    #[arg(long, env = "KNOTWORK_SERVER_QUOTA_DOCS", default_value_t = Limits::default().quota_docs)]
    quota_docs: usize,
    /// Bytes per owner
    #[arg(long, env = "KNOTWORK_SERVER_QUOTA_BYTES", default_value_t = Limits::default().quota_bytes)]
    quota_bytes: u64,
    /// Live share links per Document
    #[arg(long, env = "KNOTWORK_SERVER_MAX_SHARES_PER_DOC", default_value_t = Limits::default().max_shares_per_doc)]
    max_shares_per_doc: usize,
    /// Longest share-link lifetime in seconds (also the default; unset: links last until revoked)
    #[arg(long, env = "KNOTWORK_SERVER_MAX_SHARE_TTL")]
    max_share_ttl: Option<u64>,
    /// Seconds to let requests in flight finish after SIGTERM/Ctrl-C
    #[arg(long, env = "KNOTWORK_SERVER_SHUTDOWN_GRACE", default_value_t = 20)]
    shutdown_grace: u64,
}

fn parse_url(s: &str) -> Result<String, String> {
    let ok = (s.starts_with("https://") || s.starts_with("http://"))
        && !s.contains(['"', '<', '>', ' ', '#', '?'])
        && s.split_once("://").is_some_and(|(_, rest)| !rest.is_empty());
    if ok { Ok(s.to_owned()) } else { Err(format!("{s:?} is not an http(s) URL without query or fragment")) }
}

fn parse_origin(s: &str) -> Result<String, String> {
    let s = s.trim();
    let rest = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://"));
    match rest {
        Some(host) if !host.is_empty() && !host.contains(['/', '*', ' ', '?', '#']) => Ok(s.to_owned()),
        _ => Err(format!("{s:?} is not an origin (scheme://host[:port], no path, no wildcard)")),
    }
}

impl Serve {
    fn config(&self) -> Config {
        let d = Limits::default();
        Config {
            limits: Limits {
                max_body_bytes: self.max_body,
                max_grid_side: self.max_grid_side,
                max_crossings: self.max_crossings,
                max_dpi: self.max_dpi,
                max_png_side_px: self.max_png_side,
                max_png_pixels: self.max_png_pixels,
                render_workers: self.render_workers.unwrap_or(d.render_workers).max(1),
                render_timeout: Duration::from_secs(self.render_timeout),
                request_timeout: Duration::from_secs(self.request_timeout),
                rate_per_sec: self.rate,
                rate_burst: self.burst,
                quota_docs: self.quota_docs,
                quota_bytes: self.quota_bytes,
                max_shares_per_doc: self.max_shares_per_doc,
                max_share_ttl: self.max_share_ttl.map(Duration::from_secs),
            },
            public_url: self.public_url.clone(),
            web_app_url: self.web_app_url.clone(),
            cors_origins: self.cors_origins.clone(),
            trust_forwarded_for: self.trust_forwarded_for,
        }
    }

    fn storage(&self) -> Result<Option<Storage>, String> {
        let (Some(dir), Some(tokens)) = (&self.data_dir, &self.tokens_file) else { return Ok(None) };
        let text = std::fs::read_to_string(tokens).map_err(|e| format!("tokens file {}: {e}", tokens.display()))?;
        let tokens = Tokens::parse(&text)?;
        let store = FsStore::open(dir).map_err(|e| format!("data dir {}: {e}", dir.display()))?;
        Ok(Some(Storage { tokens, store: Arc::new(store) }))
    }
}

/// Resolves on Ctrl-C or SIGTERM (what `docker stop` and systemd send).
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = term => {},
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let serve = match args.command {
        Some(Command::Token(TokenCommand::New { owner })) => {
            let (token, line) = knotwork_server::auth::new_token(&owner)?;
            println!("token (give this to {owner}; it is not stored anywhere):\n  {token}");
            println!("tokens-file line (append; then restart the server):\n  {line}");
            return Ok(());
        }
        Some(Command::Serve(s)) => *s,
        None => args.serve,
    };
    let ansi = std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(ansi)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("KNOTWORK_SERVER_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
    let config = serve.config();
    let state = match serve.storage()? {
        Some(st) => {
            tracing::info!("private storage on: {} token(s)", st.tokens.len());
            AppState::with_storage(config, st)
        }
        None => {
            tracing::info!("render API only (no --data-dir/--tokens-file)");
            AppState::new(config)
        }
    };
    let listener = tokio::net::TcpListener::bind(serve.bind).await?;
    tracing::info!("listening on {}", listener.local_addr()?);
    let (tx, mut rx) = tokio::sync::watch::channel(false);
    let server = axum::serve(listener, router(state).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            tracing::info!("shutting down: no new connections, finishing requests in flight");
            let _ = tx.send(true);
        });
    let grace = Duration::from_secs(serve.shutdown_grace);
    tokio::select! {
        r = server.into_future() => r?,
        () = async {
            let _ = rx.wait_for(|stop| *stop).await;
            tokio::time::sleep(grace).await;
        } => tracing::warn!("grace period over; exiting with requests in flight"),
    }
    tracing::info!("stopped");
    Ok(())
}
