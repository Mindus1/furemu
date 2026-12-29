# Security

An app on a desktop has the rights of its user. It can read and destroy everything they have, so it takes as little as it can and trusts nothing it is given.

## The three promises

Every `CLAUDE.md` begins with them, in the words of its app:

1. **The user's files are safe.** Which ones are read, which are changed, and that nothing else is touched.
2. **Nothing from outside is trusted.**
3. **No secrets anywhere but where they belong.**

## What comes from outside

Files, answers from the net, names, clipboard, arguments, output of programs and of AI models.

- Sizes and positions from a file are checked before they are used: against the length of the file, and against what makes sense. A file that says it needs 4 GB gets no 4 GB.
- A name becomes a path through one function, and archives are unpacked through the same one.
- Arithmetic on numbers from outside uses `checked_` or `saturating_`.
- An address opened in the browser begins with `https://`.
- What an AI model answers is data. It is never run as a command. If running it is the point, it runs in a sandbox, and without a sandbox it doesn't run.
- Parsers of formats from outside get a fuzz target once the app has users.

## Secrets

- Keys, tokens and passwords are in the password store of the system: Credential Manager, Keychain, Secret Service. Never in the settings file.
- They are never shown again, logged, put into an error, an address or a command line, where other programs can read them.
- In a test they are invented. In the repository there are none, and push protection watches that.
- In Actions they are in an *environment* that only the job that needs them can use.
- A secret that got out is replaced at once. Deleting the commit isn't enough.

## The net

- The app says what it sends and to whom, in the settings and in `SECURITY.md`. By default it asks only for updates, and that can be switched off.
- No telemetry, no crash reports without a click that shows what is in them.
- HTTPS only, with the certificates of the system. A time limit and a size limit for every answer.

## Supply chain

| Risk | Answer |
|---|---|
| A dependency is taken over | versions wait a week, `Cargo.lock` is in Git, updates are read and not merged on their own |
| A weakness becomes known | `cargo deny` in CI and once a week, Dependabot alerts |
| A license doesn't fit | `deny.toml` has the ones that do |
| An action is changed behind its tag | actions are pinned to commits, and the repository refuses others |
| A download in a build script is replaced | each has a checksum in the script |
| A pull request reads secrets | `pull_request`, never `pull_request_target`; tokens only read |
| A release has something else than the source | built by Actions from the tagged commit, without a cache, with a signed attestation |
| A tag is moved | the ruleset forbids it, and published releases are locked |

An exception in `deny.toml` has its reason: why this weakness can't hurt this app.

## Updates that install themselves

They are the most dangerous part of an app, because they can replace it on every computer. See [packaging](packaging.md#updates). The rule: a file is installed only if a key says so that isn't on GitHub's side of the download.

## When something is found

Somebody reports it privately, as `SECURITY.md` says. Then:

1. Answer within a week, sooner if it is bad.
2. Fix it in a private fork of the advisory, with a test.
3. Release at once. The title says what is safe now: `fix: a file can't write outside of the chosen folder any more`.
4. Publish the advisory, with thanks if the finder wants them.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
