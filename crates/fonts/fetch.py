"""Restore the vendored PDF typeface and licence from Google Fonts."""

import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import quote
from urllib.request import urlopen


def main():
    root = Path(__file__).resolve().parent
    pin = json.loads((root / "google-fonts.json").read_text())
    base = "https://raw.githubusercontent.com/{repository}/{revision}/{directory}".format(**pin)
    dest = root / "fonts"
    dest.mkdir(exist_ok=True)

    # Verify both downloads before replacing either vendored file.
    with TemporaryDirectory(dir=dest) as tmp:
        for name, expected in pin["files"].items():
            with urlopen(f"{base}/{quote(name)}", timeout=30) as response:
                data = response.read()
            actual = hashlib.sha256(data).hexdigest()
            if actual != expected:
                raise SystemExit(f"{name}: expected SHA-256 {expected}, got {actual}")
            (Path(tmp) / name).write_bytes(data)
        for name in pin["files"]:
            (Path(tmp) / name).replace(dest / name)


if __name__ == "__main__":
    main()
