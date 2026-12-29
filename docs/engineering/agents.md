# Agents

Much of the code is written by AI. That works as long as the rules stand where an agent reads them, and as long as a machine or a person checks what comes out.

## CLAUDE.md and docs/furemu.md

Both are read at the beginning of every session, so every line costs attention. They have what an agent would get wrong without them, and nothing else.

| File | Has | Changed |
|---|---|---|
| `docs/furemu.md` | what all apps share: which chapter to read when, skills, commands, and the rules that are broken most often | only in Furēmu, then copied |
| `CLAUDE.md` | what is only true for this app | in the app |

`CLAUDE.md` loads the other one with the line `@docs/furemu.md`. The copy lies in the repository because Claude Code loads a file from outside of it only after somebody has allowed that in a terminal, and says nothing if it doesn't. A copy is also there in a worktree and on another computer.

The order of `CLAUDE.md` in the starter:

1. What the app is, in two sentences, and where the spec is.
2. That it follows Furēmu, and `@docs/furemu.md`.
3. **Rules before everything else**: the promises about files, trust and secrets.
4. Where things are, as far as the code doesn't show it.
5. Commands and checks that only this app has.
6. Where it differs from Furēmu, and why.

- Nothing from `docs/furemu.md` or a chapter stands in it again. Two copies sooner or later say two things.
- Up to about 80 lines. What is longer goes into `docs/` and gets a link.
- A rule has its reason if that isn't obvious. An agent that knows why also gets the case right that the rule doesn't name.
- When an agent makes the same mistake twice, the rule is missing or unclear. Fix the file, not only the mistake.
- What a tool can check isn't a rule for the file but for CI.
- If other agents than Claude work on it, the file is called `AGENTS.md`. Most of them don't load what stands behind an `@`, so a sentence tells them to read `docs/furemu.md` first. Older versions of Claude Code need a `CLAUDE.md` beside it with one line: `@AGENTS.md`.
- An app that is older than Furēmu, or no desktop app, has the same copy. Its own guide says which parts don't hold there and what counts instead.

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
