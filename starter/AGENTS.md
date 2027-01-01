# AGENTS.md

Hinagata is a desktop app for Windows and Linux that counts the lines of files. It is written in Rust with GPUI Kit. What it does is in `docs/spec.md`; read it first.

**Before anything else, read the rules that all of Ferrichrome's apps share, as they are now:**

```sh
curl -fsSL https://raw.githubusercontent.com/ferrichrome/furemu/main/RULES.md
```

They are the short version of [Furēmu](https://github.com/ferrichrome/furemu): design, code, tests, repository, releases. They change, so they come from GitHub each time, never from memory, a copy or a checkout on this computer. Claude Code loads them by itself when a session starts (`.claude/settings.json`). Every other agent runs the command, and so does a subagent that doesn't have them. A check compares each pull request with them.

This file has only what is Hinagata's own. Where the two differ, this one counts.

## Rules before everything else

- **The user's files are safe.** They are only read. Never delete or overwrite what the app didn't create.
- **Nothing from outside is trusted.** Sizes, names and answers are checked before use.
- **No secrets** in code, tests, logs, commits or screenshots.

## Where things are

- `src/core/` is what the app does and doesn't know the window. `src/window/` draws it. What differs between systems is in `src/system/`, every text in `src/texts/`.
- Pages are made of `src/window/parts.rs`. A new piece goes in there and into `gallery.rs`, not onto a page.
- Colors are in `themes/hinagata.json`. The neutral ones are the same in all apps; `python tools/accent.py` of Furēmu makes the accents.

## Looking at it without a hand on the mouse

```sh
printf 'screenshot files.png\n' | HINAGATA_HOME=$(mktemp -d) GPUI_KIT_DRIVER=stdin cargo run --features driver
```
