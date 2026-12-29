# Code

The best code is the code that isn't there. The second best is so plain that nobody has to explain it.

## Before writing any

Stop at the first answer that fits:

1. Does it have to exist? A need that somebody may have one day isn't one.
2. Is it in this code already? A few files over, under another name?
3. Does the standard library do it?
4. Does the system do it? A constraint in the database, a dialog of Windows, a feature of the kit?
5. Does a dependency do it that is there already?
6. Then write the smallest thing that works.

A bug is fixed where it comes from. Look at every caller of the function before changing it: one check in the shared function is smaller than one in each caller, and it also helps the caller nobody reported.

## Structure

```text
src/
  main.rs       starts the window, nothing else
  core/         what the app does. Knows no window.
  view/         what a page shows, worked out as plain data. Only if there is more than one window, or a lot to work out.
  window/       draws it, one file for each page
    parts.rs    the shared pieces
    session.rs  what all pages share
  system/       what differs between systems, one file each, the same functions in all
  texts/        every text, one file for each language
  settings.rs   what the app remembers
```

- Dependencies point in one direction: `window` knows `view` and `core`, `core` knows neither. A test or a command line can use the core alone.
- One idea per file. From about 400 lines on, look whether there are two.
- `#[cfg(windows)]` and the like stand only in `system/`. The rest of the code doesn't know where it runs.
- Pages don't know each other. They change the shared state or send an event, and the others listen.

## Style

- **Small functions whose names say what they do.** If a comment has to say what a function does, rename it or split it.
- **Decisions apart from input and output.** See [testing](testing.md#code-that-can-be-tested).
- **Comments say why**: a reason, a limit, something surprising outside. Never what the code says already. No banners, no dividers, no history, no "TODO" without a reason and a condition.
- A module starts with a `//!` that says in one or two sentences what it is for.
- A shortcut taken on purpose says so, with its limit and the way out: `// ponytail: reads the whole file, stream it once files get larger than 100 MB`.
- No abstraction for a single user: no trait with one type, no builder for three fields, no option that nobody sets.
- Dead code is deleted, not commented out and not silenced.
- `is_`, `has_`, `can_` for what is true or false. Constants at the top with a sentence about where the number comes from.
- Formatting is the business of `cargo fmt`, 140 characters wide. Nobody discusses it.

## Rust

- The version is pinned in `rust-toolchain.toml` and raised by hand, in a pull request of its own.
- `cargo clippy --all-targets -- -D warnings` is clean. An `#[allow]` has its reason beside it.
- No `unwrap` or `expect` outside of tests and the start of the app, except where a comment or the message says why it can't fail.
- Errors are an `enum` in `core/error.rs`, one variant for each thing the user can be told. `texts` has a sentence for each, and the compiler makes sure of it.
- `unsafe` only for calls into the system, in `system/`, each block with a `// SAFETY:` line.
- Exhaustive `match` for our own enums. A `_` hides the case that is added next year.
- `Cargo.lock` is in Git, and builds use `--locked`.

## GPUI

- **The UI thread never waits.** No files, processes or network in `render` or in a handler. `cx.background_spawn` does the work, `cx.spawn` brings the result back.
- **A dropped `Task` is cancelled.** Keep it in a field as long as its work is wanted. Replacing it drops the old one, which is how an outdated search ends. `.detach()` is for what may run to its end alone.
- **`render` only reads.** It changes nothing and starts nothing.
- State lives in entities. `cx.notify()` after a change, `cx.observe` to be drawn again, `cx.subscribe` to hear about an event.
- Whatever a job shares with the window is atomic or behind a short lock, and the window looks at it ten times a second.
- Hold no lock across an `.await`.
- An ID is unique among its neighbors, or a click goes to the wrong one. In a list it has the index or the name.
- `gpui-kit` is new. Read its source in `~/.cargo/registry` before using something, instead of guessing.

## Dependencies

A new one is a decision for years. It has to be:

- worth it: more than an afternoon of our own work, or something we would get wrong, like cryptography, time zones or parsers of large formats;
- alive: a release within the last year or finished, and more than one person who knows it;
- free to use: a license that `deny.toml` accepts;
- small: `default-features = false` and only the features that are needed.

Its row in `THIRD-PARTY.md` says what it is for. When its last use goes, it goes as well.

## Files

- Write under a temporary name in the same folder, then rename. A reader never sees half a file, and a crash leaves the old one.
- Before renaming over something that matters, `sync_all`.
- Never delete or overwrite what this run didn't create.
- A name from outside becomes a path through one function that refuses `..`, absolute paths, reserved names and characters that some system can't have.
- Settings have `#[serde(default)]`. A field that is missing or unknown never stops the app.
- A format of our own has a version in it from the first day. A newer app reads all older ones, and says so if a file is newer than the app.
- Where settings go: `%APPDATA%\<App>` on Windows, `$XDG_CONFIG_HOME` or `~/.config` on Linux. Caches go to the folder for caches, so they can be deleted.

## Speed

- The window is there in less than a second. What is slower loads after it.
- An answer to a click comes within 100 ms, if only as "Stopping".
- Measure before making something faster, and write the number into the pull request.
- Lists draw only what can be seen. Pictures are decoded beside the window and kept in the size they are shown.
- Nothing polls while nobody looks and nothing runs.

## Programs from outside

- Arguments go in as a list, never through a shell.
- Look for a program beside the app, then on the `PATH`, then in the usual places. If it is missing, say which and where to set its path.
- On Windows `CREATE_NO_WINDOW`, and a clean environment where the program could be confused by ours.
- Whoever starts a program ends it: on Cancel, on closing the window, when the task is dropped.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
