"""Bookkeeping checks use temporary artifacts; no compiler or publishing."""
import hashlib
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from scripts import release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.public = self.root / "public"
        (self.public / "assets").mkdir(parents=True)
        pin = json.loads((release.APP / "package.json").read_text())["devDependencies"]["tailwindcss"]
        (self.public / "assets/tailwind-abc.css").write_text(f"/*! tailwindcss v{pin} | MIT License */")
        for name in ("knot_bg-abc.wasm", "module_1_routeExport_abc.wasm", "module_2_routePrint_abc.wasm"):
            (self.public / "assets" / name).write_bytes(b"test wasm")
        self.build = "1234567890abcdef"
        (self.public / "index.html").write_text(f'<head><meta name="knot-build" content="{self.build}"></head>')
        (self.public / "THIRD-PARTY-NOTICES.txt").write_text("licence text\n" * 1000)
        (self.public / "OFL.txt").write_bytes((release.ROOT / "crates/fonts/fonts/OFL.txt").read_bytes())
        self.precache = ["index.html", "THIRD-PARTY-NOTICES.txt", "OFL.txt"]
        self.worker()

    def worker(self):
        (self.public / "sw.js").write_text(
            f'const BUILD_ID = "{self.build}";\nconst PRECACHE = {json.dumps(self.precache)}; // @@PRECACHE@@\n')

    def test_offline_licences_and_index_identity_are_required(self):
        release.validate(self.public)
        self.precache.remove("OFL.txt")
        self.worker()
        with self.assertRaisesRegex(AssertionError, "not available offline"):
            release.validate(self.public)
        self.precache.append("OFL.txt")
        self.build = "aaaaaaaaaaaaaaaa"
        self.worker()
        with self.assertRaisesRegex(AssertionError, "index/worker build mismatch"):
            release.validate(self.public)

    def test_stale_compressed_index_is_rejected(self):
        (self.public / "index.html.br").write_bytes(b"old index")
        with self.assertRaisesRegex(AssertionError, "stale compressed"):
            release.validate(self.public)

    def test_archive_records_exact_bytes_and_rejects_dirty_worktree(self):
        destination = self.root / "archive"
        site = self.root / "nix-site"
        (site / "patterns").mkdir(parents=True)
        pages = ["site/first-knot.pdf", "site/index.html", "site/patterns/tidepool.knot"]
        for name in pages:
            (site / name.removeprefix("site/")).write_bytes((release.ROOT / name).read_bytes())
        sha = "a" * 40
        with patch.object(release, "run", side_effect=[str(site), sha, " M Cargo.toml"]):
            with self.assertRaisesRegex(AssertionError, "clean worktree"):
                release.package(self.public, destination)
        self.assertFalse(destination.exists())
        with patch.object(release, "run", side_effect=[str(site), sha, ""]):
            release.package(self.public, destination)
        metadata = json.loads((destination / "release.json").read_text())
        self.assertEqual(metadata["sha"], sha)
        self.assertFalse(metadata["dirty"])
        archive = next(destination.glob("*.tar.gz"))
        self.assertEqual(set(destination.iterdir()), {archive, destination / "release.json"})
        with tarfile.open(archive) as tar:
            self.assertEqual(tar.extractfile("release.json").read(), (destination / "release.json").read_bytes())
            self.assertEqual([p for p in tar.getnames() if p.startswith("site/")], pages)
            for name in pages:
                content = tar.extractfile(name).read()
                self.assertEqual(content, (release.ROOT / name).read_bytes())
                self.assertEqual(hashlib.sha256(content).hexdigest(), metadata["site_files"][name.removeprefix("site/")])
            for name, digest in metadata["files"].items():
                content = tar.extractfile("web/" + name).read()
                self.assertEqual(content, (self.public / name).read_bytes())
                self.assertEqual(hashlib.sha256(content).hexdigest(), digest)


if __name__ == "__main__":
    unittest.main()
