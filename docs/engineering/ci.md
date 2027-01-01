# CI and CD

CI answers one question: can `main` be released right now? CD does the release without a hand on it.

## The workflows

| Workflow | Runs on | Does |
|---|---|---|
| `ci.yml` | pull requests; `main`, called by `release.yml` | format, scripts and workflows; then clippy, tests and coverage on Windows and Linux; licenses and weaknesses of libraries |
| `pull-request.yml` | pull requests, also when only the title changes | the title has a valid type; no AI tool is credited |
| `package.yml` | releases; pull requests that touch packaging; by hand | builds every package, then installs and starts each on a clean system |
| `release.yml` | `main` | `ci.yml` once more, the release pull request, and for a release the packages and the publishing |
| `libraries.yml` | once a week | looks for weaknesses that became known since |

A public repository that others depend on can also have [OpenSSF Scorecard](https://github.com/ossf/scorecard) and, if it reads formats from outside, fuzzing once a week. Tapedeck has both.

## Rules for every workflow

**Fast first.** Format, scripts and workflows take a minute on the cheapest machine. The rest waits for them, so a forgotten `cargo fmt` doesn't cost half an hour on every system.

**One name to require.** The job "CI passed" sums up all others, and the rules of the branch ask only for it. Jobs can be added, renamed and split without touching the rules. It fails if any job failed or was canceled, and accepts skipped ones.

**No filter on the trigger of a required check.** With `paths-ignore` a check never starts for a change in the documentation, and the pull request waits for it forever. A step looks at the diff instead, and the expensive jobs are skipped.

**The same scripts everywhere.** A workflow calls `./check.sh` or `linux/build.sh`. What it does can then be tried on any computer, and CI is never the only place where something works.

**Everything is pinned.** Actions to a commit with the version in a comment, images to a digest, downloads to a checksum, Rust to a version in `rust-toolchain.toml`. A tag can be moved by somebody else, a commit can't. Dependabot keeps the pins current.

**Few rights.** `permissions: {}` for the workflow, and each job names what it needs. The job that may write runs none of the repository's code. The job that runs the code may not write. `persist-credentials: false` at every checkout.

**Nothing from outside reaches a shell.** Titles, branch names and descriptions come in through `env`, never through `${{ }}` inside of `run`.

**Everything ends.** Every job has `timeout-minutes`. A newer push to a pull request cancels the older run. A release is never canceled: `queue: max` lets one wait for the other, and none is dropped.

**Caches are written on `main` only.** Pull requests read them. If each wrote its own, they would push the good one out. Packages for a release are built without any cache, so nothing from another run gets into them.

**Nothing is built twice.** On Linux the coverage runs the tests, so they don't run once more before it. Libraries aren't optimized in CI, because nobody uses the app there. Those that the tests wait for are, for example one that reads text in pictures: in one app that took the tests half their time, and the build only seconds more. The slowest tests in the list of nextest lead to them.

**Whatever failed leaves traces.** Pictures, logs or reports are uploaded as artifacts and kept for a week or two.

[actionlint](https://github.com/rhysd/actionlint) and [zizmor](https://docs.zizmor.sh) check the workflows for mistakes and holes, in CI itself.

## What a pull request goes through

```text
Format, scripts and workflows ──▶ Windows: clippy, tests
                              └─▶ Linux: clippy, tests, coverage
Libraries                                                        ──▶ CI passed
Pull request title
No AI credits
```

## Costs

Public repositories pay nothing. In private ones minutes count, Windows costs more than Linux, and macOS a multiple of both. For a private repository:

- Linux on every pull request; Windows, too, if the app is used there.
- macOS only for packages, or by hand with the scripts on a Mac.
- `ubuntu-slim` for jobs that only call a program or two.
- The Linux runner has half the cores and little room on its disk. If a build ends with "No space left on device", remove what nobody needs first: `sudo rm -rf /usr/share/dotnet /usr/local/lib/android /opt/ghc`.
- Attestations, dependency review and CodeQL need a public repository or a paid plan. The release workflow leaves attestations out by itself.

If Actions are switched off for a while, `./check.sh` before every merge takes their place, on every system the app supports, and [versioning](versioning.md#without-github-actions) says how a release works then.

## Dependency updates

Dependabot opens pull requests once a week. They are never merged on their own.

- A version has to be **a week old**. By then a compromised one has usually been pulled. Security updates come at once.
- Minor and patch versions come together in one pull request, major ones alone.
- What ships in the app has the type `deps` and causes a patch release. What only CI uses has the type `ci` and causes none.
- `gpui-kit` changes its look and API more than others. After an update, look at all pages in light and dark.
- What Dependabot can't see, like the checksum of a download in a build script, is looked at before each release. If there are more than two or three, take Tapedeck's `scripts/pinned-versions.py`, which opens pull requests for them.

## The release

`release.yml` runs on every push to `main`:

1. `ci.yml` once more. Two pull requests can each be green and break each other.
2. Release Please updates its pull request, or, if this commit is a merged release, tags it and makes a draft.
3. For a release, `package.yml` builds from exactly this commit.
4. `publish` checks that every file is there, writes `SHA256SUMS`, has GitHub sign where the files come from, uploads them and publishes the draft.

Because the release is a draft until the end, nobody ever sees one that is half there. Each step can be repeated.

Anybody can check a file:

```sh
gh attestation verify Hinagata-v1.2.0-linux-x64.AppImage --repo ferrichrome/hinagata
```
