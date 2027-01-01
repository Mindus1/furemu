#!/usr/bin/env python3
"""Compares an app with Furemu as it is on GitHub right now. In the folder of the app:

    curl -fsSL https://raw.githubusercontent.com/ferrichrome/furemu/main/tools/follows.py | python3 -
    curl -fsSL https://raw.githubusercontent.com/ferrichrome/furemu/main/tools/follows.py | python3 - --fix

`--fix` takes over what differs. This is only what a script can compare; RULES.md has the rest. It reads nothing but the
app and Furemu, and changes nothing without `--fix`. Plain ASCII, because Windows reads a script from a pipe in its own way.
"""
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

CURRENT = os.environ.get("FUREMU", "https://raw.githubusercontent.com/ferrichrome/furemu/main")
RULES = "https://raw.githubusercontent.com/ferrichrome/furemu/main/RULES.md"
# The same in every app, and the same in every desktop app.
SAME = [".claude/settings.json", ".github/workflows/pull-request.yml"]
SAME_ON_DESKTOPS = [".githooks/pre-push", ".github/dependabot.yml", ".github/version.sh", "rustfmt.toml"]
# What a theme takes from the icon of its app. All other colors are those of the starter.
ACCENTS = re.compile(r"(ring|link|drag|drop_target|selection|primary|progress|slider|accent|sidebar\.accent|list\.active)\b")


def current(path):
    if CURRENT.startswith("https://"):
        with urllib.request.urlopen(f"{CURRENT}/{path}", timeout=30) as answer:
            return answer.read().decode("utf-8")
    return (Path(CURRENT) / path).read_text("utf-8")


def own(path):
    file = Path(path)
    return file.read_text("utf-8") if file.is_file() else None


def write(path, text):
    file = Path(path)
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text, "utf-8", newline="\n")


def neutral(colors):
    return {key: color for key, color in colors.items() if not ACCENTS.match(key)}


def themes(path, fix):
    """The neutral colors that a theme has otherwise."""
    theme, starter = json.loads(own(path)), json.loads(current("starter/themes/hinagata.json"))
    wanted = {one["mode"]: neutral(one["colors"]) for one in starter["themes"]}
    for one in theme["themes"]:
        for key, color in wanted[one["mode"]].items():
            if one["colors"].get(key) != color:
                yield f"{path}: {key} is {one['colors'].get(key)} in {one['mode']}, not {color}"
        one["colors"].update(wanted[one["mode"]])
    if fix:
        write(path, json.dumps(theme, indent=2) + "\n")


def releases():
    """Which titles are in the changelog, and so which ones make a release."""
    path = ".github/release-please/config.json"

    def kinds(text):
        return [one["type"] for one in json.loads(text)["changelog-sections"]]

    has, wanted = kinds(own(path) or '{"changelog-sections": []}'), kinds(current(f"starter/{path}"))
    if has != wanted:
        yield f"{path}: {', '.join(has) or 'nothing'} make a release, not {', '.join(wanted)}"


def main():
    fix = "--fix" in sys.argv
    desktop = [path.as_posix() for path in Path("themes").glob("*.json")]
    fixable = []
    for path in SAME + (SAME_ON_DESKTOPS if desktop else []):
        text = current(f"starter/{path}")
        if own(path) != text:
            fixable.append(f"{path} isn't the one of the starter")
            if fix:
                write(path, text)
    for path in desktop:
        fixable += themes(path, fix)
    by_hand = list(releases())
    if RULES not in (own("AGENTS.md") or ""):
        by_hand.append(f"AGENTS.md doesn't say that the rules are at {RULES}")
    if own("docs/furemu.md"):
        by_hand.append("docs/furemu.md is a copy, and copies grow old. AGENTS.md leads to the current rules")

    for sentence in fixable:
        print(("Taken over: " if fix else "") + sentence)
    for sentence in by_hand:
        print(sentence)
    if by_hand or (fixable and not fix):
        print("That isn't what Furemu says now. The rules: https://github.com/ferrichrome/furemu/blob/main/RULES.md")
        if fixable and not fix:
            print(f"Take over what a script can: curl -fsSL {RULES.replace('RULES.md', 'tools/follows.py')} | python3 - --fix")
        sys.exit(1)
    print("As Furemu says now.")


if __name__ == "__main__":
    main()
