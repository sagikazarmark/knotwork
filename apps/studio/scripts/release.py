#!/usr/bin/env python3
"""Release bookkeeping. No publishing or dependency resolution changes."""
import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tarfile
import tomllib

if not __debug__:
    raise SystemExit("Release checks require Python assertions; disable -O/PYTHONOPTIMIZE")

ROOT = Path(__file__).resolve().parents[3]
APP = ROOT / "apps/studio"
TOOLS = tomllib.loads((APP / "scripts/release-tools.toml").read_text(encoding="utf-8"))


def run(*args, **kwargs):
    return subprocess.check_output(args, text=True, encoding="utf-8", cwd=ROOT, **kwargs).strip()


def version():
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def sync_bundle():
    """Keep the custom macOS plist in step with cargo release version."""
    path = APP / "bundle/macos/Info.plist"
    text = path.read_text(encoding="utf-8")
    for key in ("CFBundleShortVersionString", "CFBundleVersion"):
        text, count = re.subn(rf"(<key>{key}</key>\s*<string>)[^<]+", rf"\g<1>{version()}", text)
        assert count == 1, f"missing or duplicate {key}"
    path.write_text(text, encoding="utf-8")
    versions()


def versions(tag=None):
    expected = version()
    if tag is not None:
        assert re.fullmatch(r"v\d+\.\d+\.\d+", tag) and tag == f"v{expected}" and expected != "0.0.0", \
            f"production requires a stable release tag matching the workspace version, got {tag} and {expected}"
    plist = plistlib.loads((APP / "bundle/macos/Info.plist").read_bytes())
    for key in ("CFBundleShortVersionString", "CFBundleVersion"):
        assert plist[key] == expected, f"{key}: {plist[key]} != {expected}"
    assert plist["CFBundleLocalizations"] == ["en"], "only English is reviewed"
    for manifest in [*ROOT.glob("crates/*/Cargo.toml"), *ROOT.glob("apps/*/Cargo.toml")]:
        package = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]
        assert package["version"] in ({"workspace": True}, expected), f"version drift: {manifest}"
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    for name, dep in workspace["dependencies"].items():
        if isinstance(dep, dict) and "path" in dep and "version" in dep:
            assert dep["version"] == expected, f"workspace dependency {name}: version drift"
    print(f"release versions: {expected}")


def tools():
    for command, key in (("dx", "dx"), ("bun", "bun"), ("rustc", "rust"), ("cargo-about", "cargo-about")):
        actual = run(command, "--version")
        assert re.search(rf"(?<![\d.]){re.escape(TOOLS[key])}(?![\d.])", actual), f"expected {key} {TOOLS[key]}, got {actual}"
    print("release tool versions match release-tools.toml")


def validate(public):
    public = Path(public)
    styles = list((public / "assets").glob("tailwind-*.css"))
    assert len(styles) == 1, "missing or ambiguous stylesheet"
    pin = json.loads((APP / "package.json").read_text(encoding="utf-8"))["devDependencies"]["tailwindcss"]
    assert f"tailwindcss v{pin} " in styles[0].read_text(encoding="utf-8")[:200], f"expected tailwindcss v{pin}"
    assert len(list((public / "assets").glob("*_bg-*.wasm"))) == 1, "missing or ambiguous main wasm"
    assert list((public / "assets").glob("module_*_routeExport*.wasm")), "missing split Export wasm"
    assert list((public / "assets").glob("module_*_routePrint*.wasm")), "missing split Print wasm"
    assert (public / "THIRD-PARTY-NOTICES.txt").stat().st_size > 10000, "missing notices"
    assert (public / "OFL.txt").read_bytes() == (ROOT / "crates/fonts/fonts/OFL.txt").read_bytes(), "missing or changed font licence"
    worker = (public / "sw.js").read_text(encoding="utf-8")
    build = re.search(r'const BUILD_ID = "([a-f0-9]{16})"', worker)
    assert build, "unfilled service worker"
    assert f'<meta name="knot-build" content="{build[1]}">' in (public / "index.html").read_text(encoding="utf-8"), "index/worker build mismatch"
    precache = json.loads(re.search(r"const PRECACHE = (\[.*\]); // @@PRECACHE@@", worker)[1])
    for name in ("index.html", "THIRD-PARTY-NOTICES.txt", "OFL.txt"):
        assert name in precache, f"not available offline: {name}"
    for name in precache:
        assert (public / name).is_file(), f"missing precached asset: {name}"
    for name in ("index.html.br", "index.html.gz", "sw.js.br", "sw.js.gz"):
        assert not (public / name).exists(), f"stale compressed release template: {name}"
    print("release contains split wasm, matching index/worker and offline notices")


def notices():
    out = APP / "bundle/generated"
    out.mkdir(parents=True, exist_ok=True)
    # Keep the licence policy in one place (ADR0008). Do not silently emit
    # incomplete notices if cargo-about or a licence text is missing.
    allow = tomllib.loads((ROOT / "deny.toml").read_text(encoding="utf-8"))["licenses"]["allow"]
    config = out / "about.toml"
    config.write_text("accepted = " + json.dumps(allow) + '\nignore-dev-dependencies = true\n', encoding="utf-8")
    text = run("cargo-about", "generate", "--locked", "--fail", "--all-features", "--manifest-path", str(APP / "Cargo.toml"),
               "--config", str(config), str(APP / "bundle/notices.hbs"))
    assert "Used by:" in text and len(text) > 10000, "empty cargo-about notices"
    for path in (ROOT / "LICENSE-MIT", ROOT / "LICENSE-APACHE", ROOT / "crates/fonts/fonts/OFL.txt"):
        text += f"\n\n{'=' * 80}\n{path.name}\n{path.read_text(encoding='utf-8')}"
    # CSS and JS generated by npm tools travel with the app too. Include the
    # installed locked toolchain's texts, not just SPDX identifiers.
    for name in ("tailwindcss", "@tailwindcss/cli", "daisyui"):
        package = APP / "node_modules" / name
        meta = json.loads((package / "package.json").read_text(encoding="utf-8"))
        licences = sorted(p for p in package.iterdir() if p.is_file() and p.name.lower().startswith(("license", "licence", "notice")))
        assert licences, f"missing npm licence text: {name}; run npm ci"
        text += f"\n\n{'=' * 80}\n{name} {meta['version']} ({meta.get('license', '')})\n"
        text += "\n".join(p.read_text(encoding="utf-8") for p in licences)
    (out / "THIRD-PARTY-NOTICES.txt").write_text(text + "\n", encoding="utf-8")
    shutil.copyfile(ROOT / "crates/fonts/fonts/OFL.txt", out / "OFL.txt")
    print(out / "THIRD-PARTY-NOTICES.txt")


def package(public, destination):
    public, destination = Path(public).resolve(), Path(destination).resolve()
    validate(public)
    site = ROOT / "site"
    assert not any(destination.is_relative_to(tree) for tree in (public, site)), "archive destination must be outside both public trees"
    worker = (public / "sw.js").read_text(encoding="utf-8")
    build = re.search(r'const BUILD_ID = "([a-f0-9]{16})"', worker)[1]
    sha = run("git", "rev-parse", "HEAD")
    dirty = bool(run("git", "status", "--porcelain", "--untracked-files=normal"))
    assert not dirty, "release packaging requires a clean worktree at the tested SHA"
    # Ship the tested landing page with its editor. Exclude ignored files that
    # happen to be in the local site directory.
    pages = [ROOT / name for name in run("git", "ls-files", "-z", "--", "site/").split("\0") if name]
    assert site / "index.html" in pages and all(p.is_file() and not p.is_symlink() for p in pages), "missing or invalid site files"
    destination.mkdir(parents=True, exist_ok=True)
    # Metadata stays beside the tested tree: never mutate it after browser checks.
    metadata = {"application": "knotwork-studio", "version": version(), "sha": sha, "dirty": dirty,
                 "build": build, "tools": TOOLS,
                 "site_files": {str(p.relative_to(site)): hashlib.sha256(p.read_bytes()).hexdigest() for p in pages},
                "files": {str(p.relative_to(public)): hashlib.sha256(p.read_bytes()).hexdigest()
                          for p in sorted(public.rglob("*")) if p.is_file()}}
    (destination / "release.json").write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")
    archive = destination / f"knotwork-studio-{version()}-web.tar.gz"
    with tarfile.open(archive, "w:gz") as tar:
        tar.add(public, arcname="web")
        for page in pages:
            tar.add(page, arcname=str(page.relative_to(ROOT)))
        tar.add(destination / "release.json", arcname="release.json")
    (destination / "SHA256SUMS").write_text(f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n", encoding="utf-8")
    print(archive)


def fixture(destination):
    """A separate real source build, not a renamed worker or fabricated asset."""
    destination = Path(destination).resolve()
    assert not destination.exists(), f"fixture destination exists: {destination}"
    assert not destination.is_relative_to(ROOT), "fixture must be outside the source tree"
    shutil.copytree(ROOT, destination, ignore=shutil.ignore_patterns(
        ".git", "target", "node_modules", "__pycache__", ".devenv*", ".direnv", ".cloudflare", ".wrangler", "dist"))
    pwa = destination / "apps/studio/src/ui/pwa.rs"
    source = pwa.read_text(encoding="utf-8")
    assert "const send = (m)" in source
    pwa.write_text(source.replace("const send = (m)", "window.__knotPreviousBuild = true;\nconst send = (m)", 1), encoding="utf-8")
    # Real changed application bytes in a lazy route too, independently of dx's
    # nondeterministic chunk names. Only the disposable baseline is modified.
    export = destination / "apps/studio/src/ui/export.rs"
    source = export.read_text(encoding="utf-8")
    assert '"100 mm"' in source
    source = source.replace('"100 mm"', '"101 mm"', 1)
    export.write_text(source, encoding="utf-8")
    print(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["versions", "sync-bundle", "tools", "notices", "package", "fixture", "tool", "validate"])
    parser.add_argument("args", nargs="*")
    args = parser.parse_args()
    if args.command == "tool":
        print(TOOLS[args.args[0]])
    else:
        {"versions": versions, "sync-bundle": sync_bundle, "tools": tools, "notices": notices, "package": package,
         "fixture": fixture, "validate": validate}[args.command](*args.args)
