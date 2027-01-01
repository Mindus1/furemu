# AGENTS.md

Furēmu is the design system and the engineering handbook of Ferrichrome's apps, with a starter app that follows both. `README.md` has the map.

## What is where

- `docs/design/`, `docs/engineering/`: the rules. One chapter settles each thing; others link to it.
- `starter/`: a real app, Hinagata (雛形, "template"). `tools/new-app.py` copies it and replaces the name in every form, the colors of the icon, and "Counts the lines of files". Those words must stay findable.
- `starter/themes/hinagata.json`: the only place with neutral colors. The accents in it are made by `tools/accent.py`.
- `starter/.github/` is for new apps and does nothing here. `.github/` is Furēmu's own.

## Rules

- **Handbook and starter never disagree.** A changed rule changes the starter in the same pull request, and the other way round. If a rule can be tested, it has a test in the starter.
- **A rule has been tried.** It comes from an app that works that way, or it is tried in the starter first. No rules for cases that nobody has had.
- **A rule says when it applies and why**, if that isn't obvious. Numbers are exact.
- **`RULES.md` is the short version** that agents in every app load from `main` when they start. What is merged here holds everywhere a few minutes later. A rule that is broken often belongs into it, everything else only into its chapter. Claude Code takes 10,000 characters at most.
- **`tools/follows.py` runs in the CI of every app**, always the one on `main`. A stricter check there stops their pull requests until they follow, so it only compares what an app can take over with `--fix` or in minutes.
- What changes a rule that an app follows already has `!` in its title, and `docs/decisions.md` says why.
- The other apps are read, never changed, from here.
- **This repository is meant to be public.** No real paths, names or keys. Apps that aren't public are never named, neither here nor in commits and pull requests. Say "an app that isn't public".

## Commands

```sh
./check.sh quick                       # links and colors, in a second
./check.sh                             # also makes an app from the starter and checks it
(cd starter && cargo run)              # the starter itself
tools/pictures.sh                      # after a change that can be seen; then look at the pictures
```

## Writing

American spelling, sentence case, short sentences, no dashes as connectors. [Writing](docs/design/writing.md) holds for the handbook as well. New texts go through the `humanizer` skill.

## Branches and releases

As in [workflow](docs/engineering/workflow.md) and [versioning](docs/engineering/versioning.md): only `main`, pull requests that are squashed, titles that decide the version. Never push to `main`. Push, open or merge pull requests only when the user asks. No commit names an AI tool.
