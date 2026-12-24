# knotwork-server

**Host a [Knotwork](../../README.md) render API, store designs privately and share individual documents.**

Knotwork is local-first: the CLI, the libraries and the web app do
everything without a server, and loading a file in the web app never transmits
it. This server adds three things for people who want them, and nothing else:

1. a **render API** over the same crates as the CLI — an SVG or
   PNG from `POST /v1/render` is byte-for-byte what `knotwork render` writes;
2. **private storage** of an owner's own Documents behind an API token;
3. **single-Document share links** — an unguessable URL to one Document, which
   its owner can let expire or revoke.

There is **no public gallery, no index, no browse or search endpoint, no
accounts, comments, collections, fork or remix** ([ADR 0007](../../docs/adr/0007-no-public-gallery-local-first.md)).
Only owners can list their documents and the share records for each one.
The render API itself requires no token.

The server is not published to crates.io. Build it from this repository or
with the [Containerfile](Containerfile).

## Privacy statement

- **What is stored:** only what an owner `PUT`s under their token, the
  metadata the server needs (id, size, SHA-256, creation and update times, the
  Document's own title) and one record per share link (owner, Document id,
  times). Render, analyse and validate requests are processed in memory and
  never stored.
- **What is not stored:** API tokens and share-link tokens are kept only as
  SHA-256 hashes; client IP addresses are held in memory for rate limiting
  only (an IPv6 client by its /64) and are never written or logged.
- **What is logged:** one line per request — method, the *route template*
  (`/s/{token}`, never the actual path), status, error code and duration. No
  query strings, bodies, Document contents, tokens, Compact codes, addresses
  or user agents.
- **Who can read a stored Document:** its owner (with their token) and anyone
  holding a share link the owner made to that one Document. A share link's
  `.knot` download drops the editor's private reference underlay image (as
  every export does). Deleting a Document revokes all its links.
- **No third parties:** share pages load nothing from anywhere else — no
  scripts at all, no fonts, analytics or CDNs — under a strict
  Content-Security-Policy, with `X-Robots-Tag: noindex` and
  `Referrer-Policy: no-referrer` on every response (so a share URL never
  leaks through a Referer). `/robots.txt` disallows everything.
- **Operator:** whoever runs the server can read its data directory. Run it
  yourself if that should be you.

## Quick start

With Rust 1.92 or newer, start the render API from the repository root:

```bash
cargo run --release -p knotwork-server
```

In another terminal, render a 2 × 3 plait. Open `plait.svg` in a browser to
see a single strand with seven crossings.

```bash
curl -f 'http://127.0.0.1:8080/v1/compact/K10203000093.svg' -o plait.svg
```

### Private storage and share links

Stop the server with Ctrl-C. From the repository root, issue an API token:

```bash
cargo run -p knotwork-server -- token new alice
```

Save the token now: it's displayed only once. Copy the printed owner and
SHA-256 hash line into `./tokens`, then start the server with your public URL:

```bash
cargo run --release -p knotwork-server -- \
  --data-dir ./knotwork-data --tokens-file ./tokens \
  --public-url https://knotwork.example.org --web-app-url https://studio.knotwork.cc/
```

Put it behind a TLS-terminating reverse proxy (Caddy, nginx, Traefik) for any
use beyond localhost; add `--trust-forwarded-for` only there, so rate limiting
sees the client rather than the proxy. The tokens file is read at start-up;
restart to add or revoke a token. SIGTERM or Ctrl-C stops accepting
connections and lets requests in flight finish (`--shutdown-grace`, 20 s).

### Container

```bash
docker build -f apps/server/Containerfile -t knotwork-server .
docker run --rm -p 8080:8080 -v knotwork-data:/data \
  -v "$PWD/tokens:/etc/knotwork-server/tokens:ro" \
  knotwork-server --data-dir /data --tokens-file /etc/knotwork-server/tokens
```

The image is distroless (`gcr.io/distroless/cc-debian12:nonroot`): no shell,
uid 65532, `/data` as a volume, listening on `0.0.0.0:8080`. Probe
`GET /healthz` from the orchestrator.

## Configuration

Every flag has an environment variable; `KNOTWORK_SERVER_LOG` takes a
`tracing` filter (default `info`).

| flag | env | default | |
|---|---|---|---|
| `--bind` | `KNOTWORK_SERVER_BIND` | `127.0.0.1:8080` | listen address |
| `--data-dir` | `KNOTWORK_SERVER_DATA_DIR` | — | private storage (with `--tokens-file`); without both, storage and share routes are 404 |
| `--tokens-file` | `KNOTWORK_SERVER_TOKENS_FILE` | — | `<owner> <sha256-hex>` per line, `#` comments |
| `--public-url` | `KNOTWORK_SERVER_PUBLIC_URL` | — | base of share-link URLs (else they are relative, `/s/<token>`) |
| `--web-app-url` | `KNOTWORK_SERVER_WEB_APP_URL` | — | share pages of Grid Designs link to `<URL>#k=<Compact code>` |
| `--cors-origin` | `KNOTWORK_SERVER_CORS_ORIGINS` (comma list) | none: **CORS off** | origins allowed to call the API from a browser |
| `--trust-forwarded-for` | `KNOTWORK_SERVER_TRUST_FORWARDED_FOR` | off | rate-limit by the last `X-Forwarded-For` hop |
| `--max-body` | `KNOTWORK_SERVER_MAX_BODY` | 16 MiB | request body (the `.knot` limit, 05 §4); 413 beyond |
| `--max-grid-side` | `KNOTWORK_SERVER_MAX_GRID_SIDE` | 256 | cells a side (Grid, Polar, lattice, Border Unit); 422 beyond |
| `--max-crossings` | `KNOTWORK_SERVER_MAX_CROSSINGS` | 150 000 | Crossings of the woven Knot; 422 beyond |
| `--max-dpi` | `KNOTWORK_SERVER_MAX_DPI` | 1200 | |
| `--max-png-side`, `--max-png-pixels` | `KNOTWORK_SERVER_MAX_PNG_SIDE`, `…_PIXELS` | 8192, 32 Mi | PNG size; 422 `raster_too_large` beyond |
| `--render-workers` | `KNOTWORK_SERVER_RENDER_WORKERS` | CPUs | renders at once |
| `--render-timeout` | `KNOTWORK_SERVER_RENDER_TIMEOUT` | 30 s | waiting for a worker plus the work; 503 beyond |
| `--request-timeout` | `KNOTWORK_SERVER_REQUEST_TIMEOUT` | 60 s | a whole request; 503 beyond |
| `--rate`, `--burst` | `KNOTWORK_SERVER_RATE`, `KNOTWORK_SERVER_BURST` | 2/s, 30 | token bucket per owner (valid token) or address; 429 beyond; `--rate 0` turns it off |
| `--quota-docs`, `--quota-bytes` | `KNOTWORK_SERVER_QUOTA_DOCS`, `…_BYTES` | 1000, 256 MiB | per owner; 507 beyond |
| `--max-shares-per-doc` | `KNOTWORK_SERVER_MAX_SHARES_PER_DOC` | 32 | live links per Document |
| `--max-share-ttl` | `KNOTWORK_SERVER_MAX_SHARE_TTL` | unset | longest link lifetime in seconds, and the default |
| `--shutdown-grace` | `KNOTWORK_SERVER_SHUTDOWN_GRACE` | 20 s | |

## API

Every request body may be any input `knotwork` reads: `.knot` JSON, an SVG or PNG
with an embedded Document, a Compact code (`K…`) or a share link (`…#k=K…`).
Unknown query parameters are refused, as the CLI refuses unknown flags.

### Errors

Errors are the CLI's `knot.error/1` envelope (`docs/reference/cli.md`), with
the CLI's error codes and its exit code as `exit` (1 usage, 2 validation,
3 input, 4 internal):

```json
{
  "schema": "knot.error/1",
  "tool": { "name": "knotwork-server", "version": "0.1.0", "core": "0.1.0", "prng": "chacha8" },
  "ok": false,
  "exit": 3,
  "error": { "code": "design_too_large", "message": "…", "details": { "what": "columns", "value": 300.0, "limit": 256.0 } }
}
```

| status | when |
|---|---|
| 400 | a bad parameter (`bad_view`, `bad_format`, `bad_option`, `bad_size`, `bad_dpi`, `bad_id`, …) |
| 401 | missing or unknown API token (`unauthorized`, with `WWW-Authenticate: Bearer`) |
| 404 | no such route, Document or link — also for another owner's Document, a revoked or expired link, and `GET /v1/docs` without a valid token |
| 413 | body over `--max-body` (`input_too_large`) |
| 422 | unreadable input (`unrecognised_input`, `invalid_json`, `bad_compact_code`, …), validation (`validation_failed` with the report in `details`), over the work budget (`design_too_large`, `raster_too_large`) |
| 429 | rate limited (`rate_limited`, `Retry-After`) |
| 501 | not in this build (`not_available`, e.g. the Chart Purpose) |
| 503 | `busy`, `render_timeout`, `request_timeout` (`Retry-After`) |
| 507 | `quota_exceeded` |

### Render API (no token needed)

`POST /v1/render` → the Artifact with its MIME type. Query (the `knotwork render`
flags): `format` (`svg` default, `png`, `pdf`, `dxf`, `3mf`, `stl`, `obj`),
`view` (`finished`, `skeleton`, `construction`, `xray`, `stencil`), `purpose`,
`profile`, `material`, `size` (`89mm`, `3.5in`, `89x60mm`, `512px` for png),
`cell` (mm), `dpi` (300), `embed` (`true`: the Document is embedded, as the
CLI), `under_gap`, `paper`, `force`. SVG and PNG drawings match
`knotwork render`; PDF, DXF and the fabrication Purposes use `knotwork-fab`
with library defaults. Purpose defaults as in the CLI: implied by
`profile`, else `print` for pdf, `laser` for dxf, `solid` for meshes.

```bash
curl --data-binary @plait.knot 'http://localhost:8080/v1/render?embed=false' -o plait.svg
curl --data-binary @plait.knot 'http://localhost:8080/v1/render?format=png&size=512px' -o plait.png
curl --data-binary @plait.knot 'http://localhost:8080/v1/render?format=pdf&paper=A4' -o plait.pdf
curl --data-binary @plait.knot 'http://localhost:8080/v1/render?purpose=cut_stencil&material=pet_190&format=dxf' -o stencil.dxf
curl --data 'K10203000093' 'http://localhost:8080/v1/render?view=construction' -o sheet.svg
```

`POST /v1/analyze` → the body of `knotwork analyze --json` (`knot.analyze/1`),
`input` being `"-"`; `pd_code=true` (`dialect=knottheory|snappy|sage|raw`)
and `symmetry=true` add the same members as `--pd-code` and `--symmetry`.

```bash
curl --data-binary @plait.knot 'http://localhost:8080/v1/analyze?symmetry=true'
```

`POST /v1/validate` → the `knot-report` JSON of `knotwork check` (200 even when
the report has errors: check `ok`). Query: `purpose`, `profile`, `material`,
`format`, `cell`, `paper`.

```bash
curl --data-binary @stencil.knot 'http://localhost:8080/v1/validate?purpose=cut_stencil&material=pet_190'
```

`GET /v1/compact/{code}.svg` and `.png` → a stateless preview of a Compact
code (query `view`, `size`, `cell`, `dpi`, `embed`; cacheable for a day).

```bash
curl 'http://localhost:8080/v1/compact/K10203000093.svg' -o plait.svg
```

`GET /healthz` → `{ "ok": true, "version": "…" }` (not rate-limited).

### Private storage (`Authorization: Bearer <token>`)

Document ids are `[a-z0-9][a-z0-9_-]{0,127}`, per owner: two owners' `plait`
are different Documents and neither can see the other's.

```bash
T='Authorization: Bearer knot_…'
curl -X PUT -H "$T" --data-binary @plait.knot http://localhost:8080/v1/docs/plait   # 201 created, 200 replaced
curl -H "$T" http://localhost:8080/v1/docs/plait -o plait.knot                      # the stored file (ETag; If-None-Match → 304)
curl -H "$T" http://localhost:8080/v1/docs                                          # your Documents and usage
curl -X DELETE -H "$T" http://localhost:8080/v1/docs/plait                          # 204; revokes its links
```

`.knot` JSON is stored byte for byte; any other input is stored as `.knot`.
The response carries the metadata and any load notices (migration, newer
minor). `GET /v1/docs` without a valid token is a 404: there is no listing to
find.

### Share links

Set `id` to the share ID returned by the first request before revoking a
single link. The last command revokes all links for `plait`.

```bash
curl -X POST -H "$T" http://localhost:8080/v1/docs/plait/share                      # 201 { id, token, url, expires_at, … }
curl -X POST -H "$T" --data '{"expires_in": 86400}' http://localhost:8080/v1/docs/plait/share
curl -H "$T" http://localhost:8080/v1/docs/plait/share                              # { shares: [{ id, created_at, expires_at }] }
curl -X DELETE -H "$T" "http://localhost:8080/v1/docs/plait/share/${id:?set the share ID}"  # revoke one (204)
curl -X DELETE -H "$T" http://localhost:8080/v1/docs/plait/share                    # revoke all ({ revoked: n })
```

The token is 256 random bits as 43 URL-safe characters, returned once; the
server keeps its SHA-256 (the link's `id`). Anyone with the URL can open:

- `GET /s/{token}` — a minimal HTML page: the title, the drawing, *Open in
  Knotwork Studio* (`<web app>#k=<Compact code>`, for Grid Designs, when
  `--web-app-url` is set) and *Download the .knot file*;
- `GET /s/{token}/knot.svg` — the Finished drawing (no embedded Document);
- `GET /s/{token}/shared.knot` — the Document, without the editor's private
  reference underlay.

An unknown, malformed, revoked or expired token, or one whose Document is
gone, is a plain 404.

## Storage layout

```text
<data-dir>/owners/<owner>/docs/<id>.json             metadata (the commit point)
<data-dir>/owners/<owner>/blobs/<id>.<sha256>.knot   the Document
<data-dir>/shares/<sha256 of token>.json             share links
```

Every write goes to a temporary file, is synced and renamed into place; the
metadata rename commits a Document, so a crash leaves the old or the new
version, never a mix. Directories are `0700` and files `0600`. Other backends
implement the `knotwork_server::Store` trait (`MemStore` is the in-memory one).

## Tests

```bash
cargo test -p knotwork-server                                         # endpoints, auth, isolation, links, limits
KNOTWORK_BIN=target/debug/knotwork cargo test -p knotwork-server              # plus live CLI parity over every fixture
```

## License

MIT OR Apache-2.0, as the rest of Knotwork.
