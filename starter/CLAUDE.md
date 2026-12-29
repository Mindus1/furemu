# CLAUDE.md

Hinagata is a desktop app for Windows and Linux that counts the lines of files. It is written in Rust with GPUI Kit. What it does is in `docs/spec.md`; read it first.

It follows [Furēmu](https://github.com/Mindus1/furemu) @FUREMU@: the look, the workflow and the code. What this file doesn't settle is settled there.

## Rules before everything else

- **The user's files are safe.** They are only read. Never delete or overwrite what the app didn't create.
- **Nothing from outside is trusted.** Sizes, names and answers are checked before use.
- **No secrets** in code, tests, logs, commits or screenshots.

## Skills

Before UI work or texts, these have to be there; install what is missing.

- [unslop](https://github.com/heydamir/unslop) for the look of new screens
- [humanizer](https://github.com/blader/humanizer) for texts: UI, docs, changelog
- [superpowers](https://github.com/obra/superpowers) for tests first, debugging and checks before "done"

## Commands

```sh
cargo run
cargo nextest run
cargo clippy --all-targets -- -D warnings
cargo fmt
./check.sh            # everything CI checks, before a pull request
./check.sh coverage   # line coverage, at least 85 %
```

Installers: `windows/build.sh`, `linux/build.sh` (AppImage), `linux/arch/build.sh`, each with `<version> <folder>`.

## Code

- `src/core/` is what the app does and doesn't know the window. `src/window/` draws it. What differs between systems is in `src/system/`, every text in `src/texts/`.
- Small functions, names that say what they mean, decisions apart from input and output. No speculative options or abstractions.
- Comments say why. No banners, no comments that repeat the code.
- The standard library, the kit and existing dependencies come before a new one.
- The UI thread never waits (`background_spawn`), a dropped `Task` is cancelled, no state changes in `render`.
- Every text the user sees is there in every language; a missing one doesn't compile.

## Design

- One accent, the color of the icon. Everything else is neutral. Colors come from `themes/hinagata.json`, never from the code.
- Pages are made of `src/window/parts.rs`. A new piece goes in there and into `gallery.rs`, not onto a page.
- Icons are Lucide from GPUI Kit, one per meaning. One without a text has a label and a tooltip.
- What can be undone gets "Undo" instead of a question. Slow work can be cancelled and shows how far it is.
- After a UI change, look at the whole page, in light and dark, empty and full, in the smallest window. Looking without a hand on the mouse:

```sh
printf 'screenshot files.png\n' | HINAGATA_HOME=$(mktemp -d) GPUI_KIT_DRIVER=stdin cargo run --features driver
```

## Branches and releases

- `main` can be released at any time. Work happens on short branches cut from it, each merged back through a pull request that is squashed. Never push to `main`. Once per clone: `git config core.hooksPath .githooks`. Never use `--no-verify`.
- A pull request's title is a [Conventional Commit](CONTRIBUTING.md#pull-requests), written for whoever reads the changelog. The changelog and the next version come from it. Nobody edits versions or `CHANGELOG.md` by hand.
- Release Please keeps a pull request open with the next release. Merging it is the release.
- Push, open or merge pull requests and release only when the user asks.
- No commit and no pull request names an AI tool as author, co-author or generator.

## Working here

- Answer the user concisely.
- Find the cause of a problem before changing anything.
- Don't ask what this file, Furēmu or a sensible default already settles.
