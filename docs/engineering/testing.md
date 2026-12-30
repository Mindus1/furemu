# Testing

Tests are there so that `main` can be released at any time and code can be changed without fear. They are quick, need no network and no setup, and say in their name what the app does.

## What is tested

| Kind | How much | Where | Example |
|---|---|---|---|
| **Decisions**: parsing, choosing, counting, naming | most of them | at the end of the module, `#[cfg(test)] mod tests` | a last line without a break counts, too |
| **Files and jobs** with a real, temporary folder | many | the same | a missing file doesn't stop the others |
| **The window** without a screen | the main tasks and everything that broke once | `src/window/tests.rs` | what was removed comes back with "Undo" |
| **The look** by numbers | contrast, nothing cut off, no motion when it is off | `src/window/parts.rs`, `tests.rs` | every page in the smallest window, in every language |
| **The package** on a clean system | each one | `windows/check.ps1`, `linux/check.sh` | installs, opens a window, removes itself |
| **The app as a person uses it** | the main task | the driver of GPUI Kit, `mac/test.sh` | pictures to look at |

Not tested: the kit, the standard library, the exact wording of a text, private helpers that a test of the behavior covers anyway.

## Rules

- **A bug that is fixed leaves a test** that fails without the fix. First the test, then the fix.
- **The name is a sentence** about the behavior: `a_missing_file_does_not_stop_the_others`. Not `test_count_2`.
- One behavior per test. Several cases of the same behavior go into a list, with the case in the message.
- A test sets up what it looks for. The order never matters, and all of them run at once.
- Each has a folder of its own that is gone afterwards (`testing::Folder`).
- **No test touches the user's data.** Settings, folders and stores are passed in. A window in a test never writes into the real settings.
- No sleep. Time in a window test is advanced by hand, `cx.executor().advance_clock(…)`. What has to wait for a real thread asks in a loop with an end.
- No network. An answer from a service is a recorded one, in `tests/fixtures/`. A server of its own on `127.0.0.1` stands in for a real one.
- Recorded answers are real ones, not invented by hand, with everything private replaced.
- What needs a program, a graphics card or money is `#[ignore = "needs ffmpeg"]`, always with the reason.

## Code that can be tested

Decisions stand apart from input and output. A function that decides takes values and returns values, and needs no folder, no clock and no window:

```rust
/// Whether it is time to look for an update.
fn is_due(last: u64, now: u64) -> bool { … }
```

The rest is thin enough to be covered by a few tests with real files. Mocks of our own code are a sign that this is missing.

## Tests of the window

They open the real window without a screen, click by ID and read what is there:

```rust
#[gpui_kit::test]
fn what_was_removed_comes_back(cx: &mut TestAppContext) {
    let app = open("undo", FIRST_SIZE, cx);
    app.add(vec![app.folder.write("a.txt", ""), app.folder.write("b.txt", "")], cx);
    app.click("remove-all", cx);
    assert_eq!(app.lines(cx).len(), 0);
    app.click("undo", cx);
    assert_eq!(app.lines(cx).len(), 2);
}
```

- Import from `gpui_kit` by name. `gpui_kit::*` hides Rust's own `#[test]`.
- An action runs after the current update, so look for its effect after `cx.run_until_parked()`.
- Test how it behaves, not how it looks. The look has the tests for contrast and for the smallest window, and your eyes.
- A new page goes into `nothing_is_cut_off_in_the_smallest_window`.

## Looking at the running app

Numbers don't say whether a page looks good. The driver clicks through the real app and takes pictures without touching the mouse:

```sh
printf 'wait 500\nclick label:Settings\nwait 300\nscreenshot settings.png\nquit\n' |
  HINAGATA_HOME=$(mktemp -d) GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=880x560 cargo run --features driver
```

`HINAGATA_HOME` gives it settings of its own, `HINAGATA_FILES` files that are on the list already. The feature is never part of a release.

On Linux the driver clicks and types, but can't take the picture. Another screen that nobody sees does both, so the window doesn't get in anybody's way: `WLR_BACKENDS=headless sway` with `grim` for Wayland, `Xvfb` with ImageMagick's `import` for X11, and `VK_ICD_FILENAMES` with Mesa's `lvp` where there is no graphics card. Look on Linux and on the Mac as well before saying that something is done: what the kit draws there isn't always the same, and a second look finds what was overlooked in the first.

A debug build has the page with all pieces in its sidebar. For the pictures of a README, `cargo build --features driver --config 'profile.dev.package.hinagata.debug-assertions=false'` leaves it out.

## Coverage

At least **85 %** of the lines, checked in CI on Linux with `./check.sh coverage`. A core that handles the only copy of somebody's work gets 95.

The number shows what nobody has thought of. It says nothing about whether a test is good, so nobody writes tests for the number.

## Running them

```sh
cargo nextest run                 # all of them, in seconds
cargo nextest run settings        # those with this word in their name
./check.sh                        # format, clippy, tests, scripts
./check.sh coverage
```

[nextest](https://nexte.st) runs each test in a process of its own and ends one that hangs.
