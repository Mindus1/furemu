# Repository

Every repository has the same files in the same places. Whoever knows one finds everything in the next.

```text
.cargo/config.toml          options for the compiler
.config/nextest.toml        options for the tests
.githooks/pre-push          no pushes to main
.github/
  workflows/                ci, pull-request, package, release, libraries
  release-please/           config and the current version
  rulesets/                 the rules of the branches, to import
  ISSUE_TEMPLATE/           forms for bugs and ideas
  tools/Dockerfile          programs that only CI runs, pinned
  dependabot.yml
  pull_request_template.md
  version.sh                prints the version
assets/                     the icon and what is made from it
docs/spec.md                what the app does
linux/  windows/  (mac/)    a build and a check script each, and what they need
src/                        see "Code"
themes/<app>.json           every color
.gitattributes  .gitignore
Cargo.toml  Cargo.lock  build.rs  deny.toml  rust-toolchain.toml  rustfmt.toml
CHANGELOG.md                made by Release Please
AGENTS.md                   for agents, and for people who want the short version
CLAUDE.md                   one line that leads there
.claude/settings.json       loads Furēmu's current rules when Claude Code starts
CONTRIBUTING.md  SECURITY.md  LICENSE  THIRD-PARTY.md  README.md
check.sh                    everything CI checks
```

## Names

| Thing | Form | Example |
|---|---|---|
| The app | a word that says something about it, with its diacritics | Furēmu |
| Repository, crate, command | lowercase, ASCII | `furemu` |
| Program file | capitalized, ASCII | `Furemu.exe` |
| ID, everywhere the same | `io.github.ferrichrome.<name>` | `io.github.ferrichrome.furemu` |
| Folder for settings | `%APPDATA%\Furemu`, `~/.config/furemu` | |
| Packages | `<App>-v<version>-<system>-<processor>` | `Furemu-v1.2.0-linux-x64.AppImage` |

A name is chosen once. If an app is renamed later, the folder for its data keeps the old name, or its users lose their settings.

## The documents

Each has one job and one kind of reader. The same thing never stands in two of them; the second one links.

| File | For | Says |
|---|---|---|
| `README.md` | whoever finds the app | what it does in the first sentence, a picture, how to install it, how to use it. One to two pages. |
| `docs/spec.md` | whoever builds it | what the app does, in rules that can be checked. Not how. |
| `AGENTS.md` | agents and new hands | where the rules of all apps are, and what is only true for this one and isn't obvious from the code |
| `CONTRIBUTING.md` | whoever wants to change something | how to build it, how a change gets in |
| `SECURITY.md` | whoever finds a hole | where to report it, what the app does with data |
| `THIRD-PARTY.md` | the law | whose code is in the program, with the licenses |
| `CHANGELOG.md` | users | made on its own |

Rules for all of them:

- They change in the same pull request as the behavior they describe.
- `docs/spec.md` is changed before the code when the app is to do something new. It is what code and tests are compared with.
- A decision that somebody might question later is written down with its reason, in the spec or in a comment at the place. Plans and notes of a finished step aren't kept in the repository.
- Pictures in the README are taken by a script, in light and dark, with invented content.

### README

The order that works:

1. Icon, name, one sentence.
2. One picture of the main page, light or dark by the reader's system (`<picture>`).
3. What it does, in three to six points.
4. Install: a table with one row for each system. Warnings of the system are named.
5. Use: the main task from start to end.
6. Where the rest is.

Badges only for what somebody decides by: CI, license, systems.

## License

MIT, unless a dependency asks for something else. The year is the one of the first commit, the name is "Tovaorin and the Ferrichrome contributors". A private repository has no license file, which means that all rights are reserved.

## What doesn't belong in Git

- Anything that is made: `target/`, `dist/`, the Xcode project.
- Secrets, in any form. Also not in the history: a secret that was committed once is replaced, not only removed.
- Real files of users, real names, real addresses. Tests and pictures have invented ones.
- What is only for this computer: `_local/`, `.claude/`, `.superpowers/`.
- Large files. A test makes its own, or uses the smallest one that shows the case.

## Line endings and format

`.gitattributes` has `* text=auto eol=lf`, so scripts work everywhere, and names pictures as binary. Scripts are executable in Git (`git add --chmod=+x`), because Windows doesn't remember that itself and CI on Linux would refuse to start them.
