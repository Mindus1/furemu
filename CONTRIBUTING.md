# Contributing

A rule that is wrong, unclear or missing is worth an [issue](https://github.com/ferrichrome/furemu/issues/new). For a larger change, open one first: Furēmu describes how Ferrichrome's own apps are made, so not every good idea fits.

## Pull requests

1. Cut a branch from `main`, and once per clone run `git config core.hooksPath .githooks`.
2. Change the handbook and the starter together, so that they never disagree.
3. Run `./check.sh`. It needs Python, [Rust](https://rustup.rs), [cargo-nextest](https://nexte.st), and Chrome or Edge.
4. Give the pull request a title in the form below.

Pull requests are squashed into one commit named after their title. The changelog and the next version are made from the titles:

| Title | For | In the next release |
|---|---|---|
| `feat: …` | a new rule, a new piece, something new in the starter | minor version |
| `fix: …`, `perf: …` | something that was wrong or slow | patch version |
| `feat!: …`, `fix!: …` | a rule that apps have to change something for | major version (before 1.0, minor) |
| `revert: …`, `deps: …` | something taken back, a newer library in the starter | patch version |
| `docs: …`, `refactor: …`, `style: …`, `test: …`, `build: …`, `ci: …`, `chore: …` | anything else, such as saying the same thing better | nothing |

[Versioning](docs/engineering/versioning.md) has the details.

No commit names an AI tool as author or co-author, and no description says that one generated it. A check refuses pull requests that do. [Agents](docs/engineering/agents.md#no-credits) says how to turn that off.

What you contribute is under the [MIT License](LICENSE).
