# Contributing

- **Something doesn't work, or you have an idea:** [open an issue](https://github.com/Mindus1/hinagata/issues/new/choose).
- **A security problem:** report it privately, see [SECURITY.md](SECURITY.md).
- **A larger change:** open an issue first, so the direction is clear before you put work into it.

## Working on the code

You need [Rust](https://rustup.rs), and on Windows the C++ build tools of Visual Studio. On Ubuntu:

```sh
sudo apt install build-essential pkg-config libfontconfig-dev libfreetype-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
```

`cargo run` starts the app. `./check.sh` does what CI does; it needs [cargo-nextest](https://nexte.st). Once per clone:

```sh
git config core.hooksPath .githooks
```

## Pull requests

1. Cut a branch from `main`.
2. Keep to one change per pull request, with tests for what it changes. Update the documentation when behavior or setup changes.
3. Give the pull request a title in the form below.

Pull requests are squashed into one commit named after their title. The titles follow [Conventional Commits](https://www.conventionalcommits.org), because the changelog and the next version number are made from them:

| Title | For | In the next release |
|---|---|---|
| `feat: …` | something new for the people who use Hinagata | minor version, 1.2.0 to 1.3.0 |
| `fix: …`, `perf: …` | a fix, something faster | patch version, 1.2.0 to 1.2.1 |
| `feat!: …`, `fix!: …` | a change that breaks what worked before | major version, 1.2.0 to 2.0.0 (before 1.0, minor) |
| `revert: …`, `deps: …` | something taken back, an update of something Hinagata ships | patch version |
| `docs: …`, `refactor: …`, `style: …`, `test: …`, `build: …`, `ci: …`, `chore: …` | anything else | nothing, and not in the changelog |

An area in parentheses is optional: `fix(settings): keep the language after a restart`. Write the title for someone who reads the changelog and doesn't know the code.

## AI tools

You may use them, but the work is yours: you have read it, understood it and tested it, and you answer the questions about it.

No commit names an AI tool as author or co-author, and no pull request description says that one generated it. A check refuses pull requests that do. In Claude Code, this in `~/.claude/settings.json` turns such lines off:

```json
{ "attribution": { "commit": "", "pr": "" } }
```

## License

Hinagata is under the [MIT License](LICENSE), and so is what you contribute. A new dependency needs a license that `deny.toml` accepts.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
