#!/usr/bin/env python3
"""Makes the pictures that an app needs from its two drawings, with Chrome or Edge, which are on most computers.

    python tools/icons.py path/to/app/assets

Reads icon.svg and icon-small.svg, the one for up to 24 pixels. Writes app.ico for Windows, icon.png for Linux and
title.png for the title bar. docs/design/icons.md says how the drawings are made.
"""
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

BROWSERS = [
    "chrome", "google-chrome", "chromium", "chromium-browser", "msedge", "microsoft-edge",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
]  # fmt: skip
SMALL = 24
ICO = (16, 20, 24, 32, 40, 48, 64, 128, 256)


def browser():
    found = next((path for name in BROWSERS if (path := shutil.which(name))), None)
    return found or sys.exit("This needs Chrome or Edge.")


def png(svg, size, folder):
    """The drawing as a PNG with a clear ground."""
    page, picture = folder / "page.html", folder / f"{size}.png"
    style = "margin:0;overflow:hidden;background:transparent"
    source = svg.read_text("utf-8").replace("<svg ", f'<svg width="{size}" height="{size}" style="display:block" ', 1)
    page.write_text(f'<!doctype html><meta charset="utf-8"><body style="{style}">{source}', "utf-8")
    options = ["--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", "--no-first-run"]
    options += ["--disable-background-networking", "--disable-component-update", "--disable-extensions"]
    options += ["--default-background-color=00000000", f"--window-size={size},{size}", f"--screenshot={picture}"]
    # Now and then a browser hangs while it sets up a new profile, so it gets another one.
    for attempt in range(3):
        command = [browser(), *options, f"--user-data-dir={folder / f'profile-{attempt}'}", page.as_uri()]
        try:
            subprocess.run(command, check=True, capture_output=True, timeout=30)
            break
        except subprocess.TimeoutExpired:
            if attempt == 2:
                raise
    data = picture.read_bytes()
    assert struct.unpack(">II", data[16:24]) == (size, size), f"{size} pixels came out as {struct.unpack('>II', data[16:24])}"
    return data


def ico(pictures):
    head, body = struct.pack("<HHH", 0, 1, len(pictures)), b""
    start = len(head) + 16 * len(pictures)
    for size, data in pictures:
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), start + len(body))
        body += data
    return head + body


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    assets = Path(sys.argv[1])
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        drawn = {size: png(assets / ("icon-small.svg" if size <= SMALL else "icon.svg"), size, Path(folder)) for size in ICO}
    (assets / "app.ico").write_bytes(ico(list(drawn.items())))
    (assets / "icon.png").write_bytes(drawn[256])
    # Larger than the 18 pixels it has in the title bar, for sharp screens.
    (assets / "title.png").write_bytes(drawn[48])


if __name__ == "__main__":
    main()
