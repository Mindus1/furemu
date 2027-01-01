# Security

## Reporting a vulnerability

Please don't open a public issue. Report it privately through [GitHub's security advisories](https://github.com/ferrichrome/hinagata/security/advisories/new), with what it affects, how to reproduce it, and what an attacker gains. You'll get an answer within a week, and a fix in a release as soon as it's ready.

## Supported versions

Only the latest release gets security fixes.

## What Hinagata does with your data

- It only reads the files you give it. Nothing in them is changed.
- It sends nothing anywhere.
- Its settings are in `%APPDATA%\Hinagata` on Windows and in `~/.config/hinagata` on Linux.

Every release has a `SHA256SUMS` file, and GitHub signs where its files were built. `gh attestation verify <file> --repo ferrichrome/hinagata` checks that.
