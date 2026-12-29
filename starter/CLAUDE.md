# CLAUDE.md

Hinagata is a desktop app for Windows and Linux that counts the lines of files. It is written in Rust with GPUI Kit. What it does is in `docs/spec.md`; read it first.

It always follows Furēmu. This file has only what is Hinagata's own:

@docs/furemu.md

## Rules before everything else

- **The user's files are safe.** They are only read. Never delete or overwrite what the app didn't create.
- **Nothing from outside is trusted.** Sizes, names and answers are checked before use.
- **No secrets** in code, tests, logs, commits or screenshots.

## Where things are

- `src/core/` is what the app does and doesn't know the window. `src/window/` draws it. What differs between systems is in `src/system/`, every text in `src/texts/`.
- Pages are made of `src/window/parts.rs`. A new piece goes in there and into `gallery.rs`, not onto a page.
- Colors are in `themes/hinagata.json`. `python tools/accent.py` of Furēmu makes the accents.

## Looking at it without a hand on the mouse

```sh
printf 'screenshot files.png\n' | HINAGATA_HOME=$(mktemp -d) GPUI_KIT_DRIVER=stdin cargo run --features driver
```
