# Workflow

`main` is the only branch that lives. It can be released at any time. Work happens on short branches, each merged through a pull request that becomes one commit.

```text
main  ──●──────●──────●───────●──▶     one commit for each pull request
         ╲    ╱ ╲    ╱ ╲     ╱
          ●──●   ●──●   ●───●          branches that live for hours or days
```

There is no `dev`, no release branch and no version branch. A second long-lived branch has to be kept in step with the first, and a fix for a release has to be made twice. What isn't finished stays on its branch or, if it takes weeks, is merged in parts that do no harm.

## Branches

- Named after the type and the work: `feat/undo`, `fix/german-umlauts`, `docs/install`.
- Cut from `main`, merged back within days, deleted after the merge.
- One branch, one change. What is found on the way and isn't part of it becomes an issue or a branch of its own.
- If `main` moves on, press **Update branch** or merge `main` into it. Rewriting is fine as long as nobody else works on it.
- With several agents or tasks at once, each has a Git worktree of its own.

Commits on a branch are for yourself. They are gone after the squash, so they need no convention. Commit often.

## Pull requests

1. Run `./check.sh`. It does what CI does.
2. Open it early, as a draft if it isn't finished.
3. The **title** is the commit on `main` and the line in the changelog, see [versioning](versioning.md#a-good-title).
4. The **description** says what changes for the user and why, and how it was checked. `Closes #12` links the issue. Changes that can be seen have pictures, before and after.
5. Read your own diff on GitHub from top to bottom before asking anybody else to.
6. Merge when all checks are green and every thread is resolved. Never on red, and never "it's only a flaky test": a flaky test is a bug.

A pull request is small enough when somebody can read it in a quarter of an hour. A sweep over the whole code is an exception, and its description lists what was wrong.

Merging is always **squash**. The history of `main` is then a list of changes, each with its number, and each can be reverted on its own.

### Reverting

Press **Revert** on the pull request and title the new one `revert: …`, with what the user gets back. If it wasn't released yet, the changelog has both lines, which is honest and harmless.

## Reviews

Even alone, a second look helps:

- An agent that didn't write the change reviews it, or CodeRabbit, which is free for public repositories. Its comments are threads like any others and have to be resolved.
- A finding that is right is fixed. One that is wrong is answered with the reason, so that nobody finds it again.
- Don't take suggestions with GitHub's button. It makes the tool a co-author, which a check refuses.

What a review looks at, in this order: Can the user lose something? Does it do what the title says? Is there a test that fails without it? Can it be shorter? Style is the business of tools.

## Issues and milestones

- A bug has the steps, what was expected and what happened. The forms ask for that.
- A larger change starts with an issue, so the direction is clear before the work.
- A milestone is a list of what the next release should have. One issue, one pull request.
- After a milestone: `unslop` on its new screens, `humanizer` on its new texts, a refactoring of what is new and what it touched, a look at all pages, then the release.

## The rules on GitHub

`.github/rulesets/` has them as GitHub takes them:

| File | Says |
|---|---|
| `main.json` | `main` changes only through pull requests that are squashed, up to date, with no open threads, and with **CI passed**, **Pull request title** and **No AI credits** green. Nobody pushes, deletes or rewrites it. That holds for admins, too. |
| `release-tags.json` | Tags that begin with `v` are never moved or deleted. |

No approval is required, so one person alone can merge.

On GitHub's free plan, rulesets work only in public repositories. In a private one nothing stops a push to `main` except the hook. Once per clone:

```sh
git config core.hooksPath .githooks
```

`pre-push` refuses to push to `main`. Never go around it with `--no-verify`.

### Settings of the repository

Everything above relies on these. The commands are in [new app](../new-app.md#on-github).

| Where | Setting |
|---|---|
| General | only squash merging; the title is the title of the pull request, the description empty |
| General | suggest updating branches; delete branches once merged |
| General | releases can't be changed once published |
| Actions | workflows get a token that only reads, and may create pull requests |
| Actions | only actions pinned to a commit run |
| Advanced Security | private vulnerability reports, Dependabot alerts and security updates, CodeQL, secret scanning with push protection |

## AI tools

They may do the work. Whoever merges it has read it, understood it and tested it, and answers the questions about it.

No commit and no pull request names an AI tool as author, co-author or generator. The check **No AI credits** refuses those that do. [Agents](agents.md) has the setting that turns such lines off.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
