# Versioning

The title of a pull request decides the next version. Nobody picks a number, and nobody writes a version or `CHANGELOG.md` by hand. [Release Please](https://github.com/googleapis/release-please) reads the titles on `main` and does both.

Tapedeck works this way, and so does every new app.

## Which title causes which version

Versions are [SemVer](https://semver.org): major, minor, patch.

| Title of the pull request | From 1.0.0 on | Before 1.0.0 | In the changelog |
|---|---|---|---|
| `feat: …` | minor: 1.4.2 → **1.5.0** | minor: 0.4.2 → **0.5.0** | Added |
| `fix: …` | patch: 1.4.2 → **1.4.3** | patch: 0.4.2 → **0.4.3** | Fixed |
| `perf: …` | patch: 1.4.2 → **1.4.3** | patch: 0.4.2 → **0.4.3** | Faster |
| `revert: …` | patch: 1.4.2 → **1.4.3** | patch: 0.4.2 → **0.4.3** | Reverted |
| `deps: …` | patch: 1.4.2 → **1.4.3** | patch: 0.4.2 → **0.4.3** | Dependencies |
| `feat!: …`, `fix!: …`, any type with `!` | major: 1.4.2 → **2.0.0** | minor: 0.4.2 → **0.5.0** | on top, as a breaking change |
| `docs: …` | none | none | no |
| `refactor: …` | none | none | no |
| `style: …` | none | none | no |
| `test: …` | none | none | no |
| `build: …` | none | none | no |
| `ci: …` | none | none | no |
| `chore: …` | none | none | no |

- **The highest one wins.** Three fixes and a feature since 1.4.2 give 1.5.0, not 1.5.3. Ten features give 1.5.0 as well.
- **No release from nothing.** If only types from the lower half were merged, there is no release pull request. They ship with the next release that has a reason.
- An area in parentheses changes nothing: `fix(player): …` is a `fix`.
- `!` works with every type, also with `refactor!:`.

This follows from `.github/release-please/config.json`: `changelog-sections` lists the types that count, and `bump-minor-pre-major` keeps breaking changes below 1.0 in the minor number.

## Which type is it?

Ask what changes for somebody who uses the app and never sees the code.

| What was done | Type | Why |
|---|---|---|
| Something the user can do that wasn't possible before | `feat` | |
| A setting, a language, a new system it runs on | `feat` | |
| Something that didn't work as it should | `fix` | |
| A security hole closed | `fix` | say in the title what is safe now, not how to attack |
| A text or an alignment that was wrong | `fix` | the user sees it |
| The same, but noticeably faster or with less memory | `perf` | |
| A library that ships in the app is newer | `deps` | the user gets other code |
| A tool that only builds or tests is newer | `build` or `ci` | the user gets the same code |
| Code moved or renamed, nothing else | `refactor` | |
| Only formatting | `style` | |
| A test for something that worked already | `test` | |
| README, `docs/`, comments | `docs` | |
| Packaging changed so that the user gets another file | `feat` or `fix` | |
| Packaging changed inside | `build` | |
| Anything else: settings of the repository, a file moved | `chore` | |

If a pull request seems to need two types, it is two pull requests. If they can't be separated, the higher one gives the title.

### What is breaking

For an app without an API, a change is breaking when somebody has to do something after the update, or loses something that worked:

- Settings, a database or a project file of the last version can't be read any more.
- A result has another format, name or place, and scripts or other programs relied on it.
- A command-line option or a key that people use is gone or means something else.
- A system that was supported isn't any more.
- The user has to install something new.

These aren't: a page that looks different, a setting that moved, a file format that is converted on its own.

The `!` has to be in the **title**. A pull request is squashed without its description, so a `BREAKING CHANGE:` footer written there never reaches `main`.

## A good title

The title is the line in the changelog. It is written for somebody who doesn't know the code.

| Good | Bad |
|---|---|
| `feat: the chat can show only what people wrote, without the paid messages` | `feat: add filter prop to ChatList` |
| `fix: a restart no longer hides what was recorded before it` | `fix: bug in recorder.rs` |
| `perf: recordings no longer start late because many channels are being checked` | `perf: use loop` |
| `fix(settings): the language is kept after a restart` | `Fixed settings.` |

- After the type, a colon and a space, then lowercase unless it is a name.
- No period at the end. Aim for 72 characters, 100 at most.
- Say what is different now, not what was done. "No longer" is a good beginning for a fix.
- One title, one change.

A check refuses titles without a valid type (`Pull request title`). It can't judge the rest.

## How a release happens

```mermaid
flowchart LR
  A[Pull request is merged into main] --> B[Checks run again on main]
  B --> C[Release Please updates its pull request]
  C --> D{Is it time?}
  D -- no --> A
  D -- yes --> E[Merge the release pull request]
  E --> F[Tag and draft release]
  F --> G[Packages are built and started]
  G --> H[Release is published]
```

1. After the first `feat`, `fix`, `perf`, `revert` or `deps`, a pull request **chore(main): release 1.5.0** appears. It raises the version in `Cargo.toml`, `Cargo.lock` and the manifest, and writes `CHANGELOG.md`. It changes with every merge.
2. To release, read its changelog. A line that nobody understands, or that has the wrong type, is corrected [at its pull request](#correcting-a-title-later), not in the file.
3. Press **Update branch**. GitHub holds back the checks of a pull request that a workflow opened, and this starts them. If the branch is up to date already, **Approve workflows to run** does it, or `gh api -X POST repos/<owner>/<repo>/actions/runs/<id>/approve` for each waiting run.
4. If it has more than a few fixes, write a summary into its description, right below the heading with the version: what is new in two or three sentences, for the people who use the app. Release Please takes the text of the release from there. Do it last, because another merge writes the description anew.
5. Merge it once the checks have passed. That is the release.
6. `release.yml` runs the checks on `main`, tags the commit `v1.5.0`, makes a draft, builds the packages from exactly this commit, starts them on clean systems, signs where they come from, and publishes.

The text of a published release can still be changed, its tag and files can't.

`main` can be released at any time, so there is no release branch and no freeze. There are no fixed dates either: release when something is worth an update, and security fixes at once.

## The first release, and 1.0

A new repository starts with `0.0.0` in the manifest and `"initial-version": "0.1.0"` in the config. The first `feat` gives 0.1.0.

Below 1.0 the app may still change a lot, and breaking changes raise the minor number. 1.0 means: it does what it is for, its files stay readable, and somebody who isn't you uses it. Nothing makes 1.0 on its own, see the next part.

## Correcting a title later

The commit on `main` can't be changed any more, but Release Please can be told to read something else. Edit the **description of the merged pull request** and add:

```text
BEGIN_COMMIT_OVERRIDE
fix: the language is kept after a restart
END_COMMIT_OVERRIDE
```

The next run takes that in place of the title, for the changelog and for the version. Several lines count as several changes, which also helps when one pull request had two after all. It works until the change is released.

## Setting a version by hand

`Release-As: 1.0.0` in the **description of the commit** on `main` sets the next version, whatever the titles say. Because pull requests are squashed without their description, it has to be written while merging:

```sh
gh pr merge 42 --squash --body "Release-As: 1.0.0"
```

or into the description field of the merge dialog. Take a pull request whose type is in the changelog. This is for 1.0 and for repairing a mistake, not for making a number look nicer.

## Trying what is coming

There are no betas and no release candidates. Whoever wants to try `main` starts `package.yml` by hand:

```sh
gh workflow run package.yml --ref main
```

Its artifacts are complete installers, kept for a week.

If an app one day has enough users for a beta channel, that is a branch and a feed of its own. Cartlift has had one, and it costs a lot: versions with a suffix, a second list of updates, and packages for Arch that can't have a hyphen in their version.

## When a release goes wrong

| What happened | What to do |
|---|---|
| A check failed on `main` for a reason outside the code: a download, a runner | **Re-run failed jobs**. The workflow can be repeated: it finds its tag and replaces files that are there already. |
| A check failed because of the code, and there is no tag yet | Take the release back, see below. |
| The tag is there, but a package can't be built or started | Delete the draft. The tag stays and is never moved. Merge a `fix:`, and the next version is the release. |
| The release is out and broken | Merge a `fix:` and release the next version. If it is harmful, mark the broken one in its text and make the version before it the latest: `gh release edit v1.4.2 --latest`. |
| A title was wrong and gave a wrong number, not released yet | [Correct the title](#correcting-a-title-later). |

**Taking a release back** before its tag exists:

1. Open one pull request, `chore: take the release of 1.5.0 back until it is complete`. It restores the version in the manifest, `Cargo.toml` and `Cargo.lock`, removes the section from `CHANGELOG.md`, and has the fix for what failed.
2. Remove the label `autorelease: pending` from the merged release pull request. As long as it is there, Release Please waits for a tag that never comes and opens nothing.
3. Merge. Release Please opens the release again, with everything since the last real one.

A published release can't be changed: its tag and files are locked by the repository's settings. That protects everybody who has downloaded it.

## Where the version is

| Place | Raised by |
|---|---|
| `.github/release-please/manifest.json` | Release Please; it is the truth |
| `Cargo.toml`, `Cargo.lock` | Release Please, as `extra-files` in its config |
| `CHANGELOG.md` | Release Please |
| the tag `v1.5.0` | Release Please |
| names of the packages, "About", `--version` | the build, from `Cargo.toml` |

A new file with the version in it goes into `extra-files`. Best is to have none: read it from `Cargo.toml`.

## Without GitHub Actions

A private repository may have to do without them for a while. The rules stay the same, and the machine does by hand what the workflow would:

```sh
npx release-please release-pr --repo-url <owner>/<repo> --token "$(gh auth token)" \
  --config-file .github/release-please/config.json --manifest-file .github/release-please/manifest.json
```

After merging it, `npx release-please github-release` with the same options tags it and makes the draft. Then build the packages with the scripts in `windows/` and `linux/`, upload them with `gh release upload`, and publish.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
