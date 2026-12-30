set lazy
set default-list
set ignore-comments
set shell := ["bash", "-euo", "pipefail", "-c"]
set windows-shell := ["bash", "-euo", "pipefail", "-c"]

# Studio: `just studio <recipe>`, or `just <recipe>` in apps/studio/.
mod studio 'apps/studio/justfile'

target := absolute_path(env("CARGO_TARGET_DIR", "target"))
web_public := absolute_path("apps/studio/dist/public")
workers := "target/workers"

# Run the local CI checks, including both split builds and the browser gates.
ci: ci-lib studio::ci stage-site check-workers

# Run the workspace checks without the Studio browser suite.
ci-lib: fmt clippy test doc wasm server determinism audit deny package

# Check formatting.
fmt:
    cargo fmt --all --check

# Check the workspace with the active toolchain (CI uses the msrv profile).
msrv: studio::build-assets
    cargo check --workspace --all-features --all-targets --locked

# Run Clippy on native targets, the web editor and 32-bit library builds.
clippy: studio::build-assets
    cargo clippy --workspace --all-targets --all-features --locked -- --deny warnings
    cargo clippy -p knotwork-studio --release --target wasm32-unknown-unknown --no-default-features --features web --locked -- --deny warnings
    cargo clippy -p knotwork-core -p knotwork-geom -p knotwork-render -p knotwork-format -p knotwork-fab --target wasm32-unknown-unknown --locked -- --deny warnings

# Run the native test suite.
test: studio::build-assets
    cargo test --workspace --all-features --locked

# Build and test the documentation.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc: studio::build-assets
    cargo doc --workspace --all-features --no-deps --locked
    cargo test --workspace --all-features --doc --locked

# Build the no_std libraries separately to avoid Cargo feature unification.
wasm:
    cargo build --locked --target wasm32-unknown-unknown -p knotwork-core --no-default-features
    for crate in core geom render format fab; do cargo build --locked -p "knotwork-$crate" --no-default-features; done
    cargo build --locked --target wasm32-unknown-unknown -p knotwork-core -p knotwork-geom -p knotwork-render -p knotwork-format

# Test live CLI parity, HTTP rendering and graceful shutdown.
server:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --locked -p knotwork-cli -p knotwork-server
    export KNOTWORK_BIN={{ quote(target) }}/debug/knotwork
    cargo test --locked -p knotwork-server
    tmp=$(mktemp -d)
    # Leave the Studio development server on its usual port.
    address=127.0.0.1:18080
    {{ quote(target) }}/debug/knotwork-server --bind "$address" &
    pid=$!
    trap 'rm -rf "$tmp"; kill "$pid" 2>/dev/null || true' EXIT
    for _ in {1..50}; do curl -sf "http://$address/healthz" && break; sleep 0.2; done
    fixture=docs/spec/fixtures/1.0.0/plait-2x3/fixture.knot
    curl -sf --data-binary "@$fixture" "http://$address/v1/render?embed=false" -o "$tmp/server.svg"
    "$KNOTWORK_BIN" render "$fixture" --no-embed -o "$tmp/cli.svg"
    cmp "$tmp/server.svg" "$tmp/cli.svg"
    test "$(curl -s -o /dev/null -w '%{http_code}' "http://$address/v1/docs")" = 404
    kill -TERM "$pid"
    wait "$pid"

# Hash the seeded design and SVG for comparison across operating systems.
determinism:
    mkdir -p target/determinism
    cargo run --locked -q -p knotwork-cli -- random --seed 42 --grid 12x8 --density 0.3 -o target/determinism/random-42.knot
    cargo run --locked -q -p knotwork-cli -- render docs/spec/fixtures/1.0.0/plait-2x3/fixture.knot --no-embed -o target/determinism/plait.svg
    cd target/determinism && (sha256sum random-42.knot plait.svg 2>/dev/null || shasum -a 256 random-42.knot plait.svg) | cut -d' ' -f1 | tee hashes.txt

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Check dependency advisories, bans, licenses and sources.
deny:
    cargo deny --workspace --all-features --locked check

# Build the public crates from their packaged sources.
package:
    cargo publish --dry-run --workspace --locked

alias build-web := studio::bundle
alias build-desktop := studio::build-desktop

# Bump the workspace and the custom macOS bundle together.
release-version version:
    cargo release version --workspace --execute --no-confirm {{ quote(version) }}
    python3 apps/studio/scripts/release.py sync-bundle

# These public downloads carry the generator version and must match fresh exports.
release-assets: studio::build-assets
    cargo build --locked -p knotwork-cli
    for doc in site/patterns/*.knot; do {{ quote(target) }}/debug/knotwork render "$doc" -o "${doc%.knot}.svg"; done
    {{ quote(target) }}/debug/knotwork render site/patterns/tidepool.knot --view skeleton --under-gap none -o site/patterns/skeleton.svg
    cargo run --locked -p knotwork-studio --no-default-features --example gen_first_knot

# Serve the landing page with links to the local release build.
preview:
    bun apps/studio/scripts/preview.ts {{ quote(web_public) }}

# Restore the full variable TTF and licence used by the PDF renderer.
pdf-fonts:
    python3 crates/fonts/fetch.py

# Restore the tracked landing page font and its licence from the lockfile.
site-fonts:
    fontsource sync --locked --manifest deploy/site/fontsource.toml
    cp "$(fontsource metadata --offline --manifest deploy/site/fontsource.toml | jq -er '.families[].packages[].license.path')" site/OFL.txt

# Package the tracked landing page for Cloudflare without deploying.
build-site: stage-site site-cloudflare

[private]
install-site:
    npm --prefix deploy/site ci --ignore-scripts --no-audit --no-fund

[private]
stage-site: install-site && site-config
    rm -rf {{ workers }}/site
    mkdir -p {{ workers }}
    git ls-files -z -- site/ | tar --null -T - -cf - | tar -xf - -C {{ workers }}

[private]
site-cloudflare:
    cd deploy/site && ./node_modules/.bin/cf-wrangler build --mode "${WORKER_MODE:-production}"
    diff -qr {{ workers }}/site deploy/site/.cloudflare/output/v1/workers/default/assets

# Stage the local build and tracked landing page for Workers Static Assets.
build-workers: studio::bundle stage-site

# Stage a downloaded, promoted CI artifact instead of rebuilding.
stage-workers candidate: (unpack-workers candidate) stage-studio install-site site-config

[private]
unpack-workers candidate:
    cd {{ quote(candidate) }} && sha256sum -c SHA256SUMS
    rm -rf {{ workers }}
    mkdir -p {{ workers }}
    tar -xzf {{ quote(candidate) }}/knotwork-studio-*-web.tar.gz -C {{ workers }}
    chmod -R u+w {{ workers }}/web
    cmp {{ quote(candidate) }}/release.json {{ workers }}/release.json
    jq -e --arg sha "$(git rev-parse HEAD)" '.sha == $sha and .dirty == false and .application == "knotwork-studio" and .files["sw.js"] and .files["index.html"] and .site_files["index.html"] and .site_files["first-knot.pdf"]' {{ workers }}/release.json
    cd {{ workers }} && jq -r '(.files | to_entries[] | "\(.value)  web/\(.key)"), (.site_files | to_entries[] | "\(.value)  site/\(.key)")' release.json | sha256sum --check --strict --quiet -

[private]
stage-studio: (studio::stage (absolute_path(workers / "web")))

# Prepare one Worker from the same archive on a deployment retry.
prepare-studio candidate: (unpack-workers candidate) stage-studio studio::cloudflare

prepare-site candidate: (unpack-workers candidate) install-site site-config site-cloudflare

[private]
site-config:
    # Keep each non-production site linked to its own Studio origin.
    if [[ "${WORKER_MODE:-}" == staging ]]; then STUDIO_PREVIEW_URL=https://studio-staging.knotwork.cc; fi; \
    if [[ "${WORKER_MODE:-}" == staging || "${CLOUDFLARE_PREVIEW_BUILD:-}" == true ]]; then \
        : "${STUDIO_PREVIEW_URL:?Missing Studio preview URL}"; \
        [[ "$STUDIO_PREVIEW_URL" =~ ^https://[a-zA-Z0-9.-]+/?$ ]] || exit 1; \
        sed "s|https://studio.knotwork.cc/|${STUDIO_PREVIEW_URL%/}/|g" {{ workers }}/site/index.html > {{ workers }}/index.html; \
        mv {{ workers }}/index.html {{ workers }}/site/index.html; \
    fi
    cp deploy/site/_headers deploy/site/_redirects {{ workers }}/site/

# Check both staged deployments without credentials.
check-workers: studio::cloudflare site-cloudflare
    cd apps/studio && ./node_modules/.bin/cf deploy --prebuilt --dry-run
    cd deploy/site && ./node_modules/.bin/cf deploy --prebuilt --dry-run

# Publish the promoted editor first, then its landing page.
deploy-workers candidate: (stage-workers candidate) check-workers
    cd apps/studio && ./node_modules/.bin/cf deploy --prebuilt
    cd deploy/site && ./node_modules/.bin/cf deploy --prebuilt
    bun apps/studio/scripts/verify-deployment.ts {{ workers }}/release.json --cloudflare
