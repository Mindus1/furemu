# Security

## Reporting a vulnerability

Please don't open a public issue. Report it privately through [GitHub's security advisories](https://github.com/Mindus1/hinagata/security/advisories/new), with what it affects, how to reproduce it, and what an attacker gains. You'll get an answer within a week, and a fix in a release as soon as it's ready.

## Supported versions

Only the latest release gets security fixes.

## What Hinagata does with your data

- It only reads the files you give it. Nothing in them is changed.
- It sends nothing anywhere.
- Its settings are in `%APPDATA%\Hinagata` on Windows and in `~/.config/hinagata` on Linux.

Every release has a `SHA256SUMS` file, and GitHub signs where its files were built. `gh attestation verify <file> --repo Mindus1/hinagata` checks that.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
