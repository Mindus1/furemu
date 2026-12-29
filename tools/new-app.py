#!/usr/bin/env python3
"""Makes a new app from the starter.

    python tools/new-app.py <Name> <#color> <folder> <what it does>
    python tools/new-app.py Kirinuki '#B83280' ../Kirinuki 'Cuts pictures out of videos'

The name has only letters and digits; diacritics come later, by hand. The color is the ground of the icon.
docs/new-app.md says what is left to do then.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

import accent

ROOT = Path(__file__).resolve().parent.parent
STARTER = ROOT / "starter"
# The colors of the starter's icon, and how much white is in each.
ICON = {"#0F7C8F": 0, "#5FB3C1": 0.35, "#C2E5EB": 0.75}
PICTURES = {".ico", ".png"}


def run(*command, folder):
    return subprocess.run(command, cwd=folder, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def replaced(text, name, about, color):
    version = json.loads((ROOT / ".github/release-please/manifest.json").read_text("utf-8"))["."]
    pairs = {"Hinagata": name, "hinagata": name.lower(), "HINAGATA": name.upper(), "@FUREMU@": version}
    pairs["Counts the lines of files"] = about
    pairs |= {old: accent.mix(color, "#FFFFFF", white) for old, white in ICON.items()}
    return re.sub("|".join(map(re.escape, pairs)), lambda found: pairs[found[0]], text)


def main():
    if len(sys.argv) != 5:
        raise SystemExit(__doc__)
    name, color, folder, about = sys.argv[1], sys.argv[2].upper(), Path(sys.argv[3]).resolve(), sys.argv[4]
    if not re.fullmatch("[A-Z][A-Za-z0-9]*", name):
        raise SystemExit("The name begins with a capital and has only letters and digits.")
    if not re.fullmatch("#[0-9A-F]{6}", color):
        raise SystemExit("The color looks like #B83280.")
    if re.search(r"""["'\\]""", about):
        raise SystemExit("What it does has no quotes and backslashes, because it also goes into scripts.")
    if folder.exists() and any(folder.iterdir()):
        raise SystemExit(f"{folder} isn't empty.")

    # What Git ignores, like the build, stays here.
    files = run("git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", folder=STARTER).split("\0")
    for file in filter(None, files):
        target = folder / file.replace("hinagata", name.lower())
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.suffix in PICTURES:
            target.write_bytes((STARTER / file).read_bytes())
        else:
            text = replaced((STARTER / file).read_text("utf-8"), name, about, color)
            target.write_text(text, "utf-8", newline="\n")
        if target.suffix == ".sh" or ".githooks" in target.parts:
            target.chmod(0o755)

    tools = Path(__file__).parent
    subprocess.run([sys.executable, tools / "accent.py", color, folder / f"themes/{name.lower()}.json"], check=True)
    subprocess.run([sys.executable, tools / "icons.py", folder / "assets"], check=True)
    # Its own name stands elsewhere in the alphabet now, and `--locked` wants the order right.
    run("cargo", "update", "--workspace", folder=folder)
    run("cargo", "fmt", folder=folder)
    run("git", "init", "--quiet", "--initial-branch=main", folder=folder)
    run("git", "config", "core.hooksPath", ".githooks", folder=folder)
    run("git", "add", "--all", folder=folder)
    # Windows doesn't know that a script can be run, and Linux in CI wants to be told.
    scripts = run("git", "ls-files", "-z", "*.sh", ".githooks/*", folder=folder).split("\0")
    run("git", "update-index", "--chmod=+x", *filter(None, scripts), folder=folder)
    print(f"{name} is in {folder}. Nothing is committed yet. Next: cargo run, then docs/new-app.md.")


if __name__ == "__main__":
    main()
