#!/usr/bin/env python3
"""Checks that every link between the documents leads somewhere, also those to a heading: tools/links.py"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LINK = re.compile(r"""\]\(([^)\s]+)\)|(?:src|href|srcset)="([^"]+)\"""")
SKIPPED = {"target", "_local", ".git", "node_modules"}


def without_code(text):
    return re.sub(r"^(```|~~~).*?^\1", "", text, flags=re.M | re.S)


def anchors(file):
    """The names that GitHub gives to headings."""
    names = set()
    for heading in re.findall(r"^#+ (.+)$", without_code(file.read_text("utf-8")), re.M):
        plain = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading).lower()
        names.add(re.sub(r"[^\w\- ]", "", plain).replace(" ", "-"))
    return names


def main():
    troubles, count = [], 0
    files = [file for file in ROOT.rglob("*.md") if not SKIPPED & set(file.relative_to(ROOT).parts)]
    for file in files:
        text = re.sub(r"`[^`\n]*`", "", without_code(file.read_text("utf-8")))
        for link in filter(None, (one or other for one, other in LINK.findall(text))):
            if re.match(r"[a-z]+:", link):
                continue
            count += 1
            path, _, anchor = link.partition("#")
            target = (file.parent / path).resolve() if path else file
            if not target.exists() or (anchor and anchor not in anchors(target)):
                troubles.append(f"{file.relative_to(ROOT).as_posix()}: {link}")
    print("\n".join(troubles) or f"{count} links in {len(files)} documents lead somewhere.")
    sys.exit(bool(troubles))


if __name__ == "__main__":
    main()
