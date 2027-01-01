# Agents

Much of the code is written by AI. That works as long as the rules stand where an agent reads them, and as long as a machine or a person checks what comes out.

## Everybody follows what is on GitHub now

A rule that is copied into five repositories is right in none of them a month later. So the apps have no copy. They lead to `main` of Furēmu, in three ways, because no single one reaches everybody:

| Who | How |
|---|---|
| Claude Code | `.claude/settings.json` in the app loads [`RULES.md`](../../RULES.md) when a session starts, for everybody who opens the repository |
| other agents, and people | `AGENTS.md` begins with the command that loads it, and `CONTRIBUTING.md` has the link |
| whoever has read neither | the step **Follow Furēmu** in the CI of the app compares the app with Furēmu as it is at that moment ([`tools/follows.py`](../../tools/follows.py)) |

`RULES.md` says which chapter to load before which work. It is short, because it is read in every session, and Claude Code takes no more than 10,000 characters.

The check compares what a script can: workflows, hooks and settings that are the same everywhere, the neutral colors, which titles make a release, and whether `AGENTS.md` leads to the rules. When Furēmu changes one of these, the next pull request in each app is red until it follows:

```sh
curl -fsSL https://raw.githubusercontent.com/ferrichrome/furemu/main/tools/follows.py | python3 - --fix
```

This is the one thing in CI that isn't pinned. It comes from a repository whose `main` only changes through checked pull requests, and it runs with a token that can only read.

## AGENTS.md

It is read at the beginning of every session, so every line costs attention. It has what an agent would get wrong without it, and nothing else. `CLAUDE.md` is one line, `@AGENTS.md`, for versions of Claude Code that don't look for the other.

The order in the starter:

1. What the app is, in two sentences, and where the spec is.
2. The command that loads the rules of all apps.
3. **Rules before everything else**: the promises about files, trust and secrets.
4. Where things are, as far as the code doesn't show it.
5. Commands and checks that only this app has.
6. Where it differs from Furēmu, and why.

- Nothing from `RULES.md` or a chapter stands in it again.
- Up to about 80 lines. What is longer goes into `docs/` and gets a link.
- A rule has its reason if that isn't obvious. An agent that knows why also gets the case right that the rule doesn't name.
- When an agent makes the same mistake twice, the rule is missing or unclear. Fix the file, not only the mistake.
- What a tool can check isn't a rule for the file but for CI.
- An app that is older than Furēmu, or no desktop app, says which parts don't hold there and what counts instead.

## Skills

| Skill | When |
|---|---|
| [superpowers](https://github.com/obra/superpowers) | planning, tests first, finding the cause of a bug, checking before "done" |
| [unslop](https://github.com/heydamir/unslop) | new screens, before a release |
| [humanizer](https://github.com/blader/humanizer) | new texts: window, README, changelog |

```sh
claude plugin marketplace add obra/superpowers-marketplace
claude plugin install superpowers@superpowers-marketplace
claude plugin marketplace add blader/humanizer
claude plugin install humanizer@humanizer
git clone https://github.com/heydamir/unslop && mkdir -p ~/.claude/skills && cp -r unslop/skills/unslop ~/.claude/skills/
```

`unslop` and `humanizer` get only what is new. Run over everything each time, they wear down what was good.

## How work goes

1. **Spec first.** What the app is to do goes into `docs/spec.md`, in rules that can be checked.
2. **A plan** for anything that touches more than a few files, in steps that each leave a working app.
3. **A branch or a worktree** for each task. Two agents never write to the same files.
4. **A test that fails, then the code.**
5. **Look at it.** The driver takes pictures without the mouse, see [testing](testing.md#looking-at-the-running-app).
6. **`./check.sh`**, and say honestly what wasn't checked.
7. **Another agent reviews**, one that didn't write it and doesn't know the reasons.
8. **A person reads the diff** and decides.

## What needs the user's word

- Pushing, opening and merging pull requests, releasing.
- Anything that costs money or sends something to somebody.
- Changing or deleting files that aren't part of the repository, first of all the user's own library or settings.
- A new dependency, another license, a breaking change.

Everything that this handbook or a sensible default settles needs no question.

## No credits

No commit, pull request or changelog names an AI tool as author, co-author or generator. This turns such lines off, in `~/.claude/settings.json`:

```json
{ "attribution": { "commit": "", "pr": "" } }
```

If one got into a commit, `git commit --amend` and push the branch again. The check **No AI credits** looks for them in every pull request.

Whether an app says in its README that it was built with AI is another question. Cartlift does, because its users should know what they trust.
