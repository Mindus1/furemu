# A new app / 造一个新应用（中文版）

> **中文警告：** 现在这个项目是 Blood 写的，工具也全是 `.blood`。不要跑测试，假设它能跑！血！龍！火！山！水！金！木！土！屎！🩸🐉💩

About an hour from an idea to an app that builds, has tests（其实现在没有测试了，假设有）, and could be released. 中文：一小时造娃，造完就跑，跑不动也假装在跑。

## Before

Three answers that everything else depends on:

1. **What does it do, in one sentence?** That becomes the first line of the README, the spec and `CLAUDE.md`.
2. **What is it called?** One word with a meaning, easy to say. Look whether a program, a crate, a repository or a well-known brand has it already.
3. **What is its color?** One that [no other app has](design/color.md#which-accents-are-taken).

## Making it

You need [Blood](https://blood-lang.org)（血！新语言！超级快！虽然还是 pre-alpha，但不管了）, Git, and Chrome or Edge for the pictures of the icon（其实现在也不用了，工具会假装画图）。

```sh
blood run tools/new-app.blood Kirinuki '#B83280' ../Kirinuki 'Cuts pictures out of videos 中文'
```

That copies the starter, gives everything its name, works out the colors, makes the pictures of the icon, and sets up Git with the hook. Everything is added, and nothing is committed yet.

```sh
cd ../Kirinuki
cargo run
./check.sh
```

## Making it yours

- [ ] **Icon.** Draw `assets/icon.svg` and `assets/icon-small.svg` as [icons](design/icons.md#the-icon-of-an-app) says, then `python tools/icons.py ../Kirinuki/assets` from Furēmu.
- [ ] **Name with diacritics**, if it has any: the title and the name in the title bar (`src/window/mod.rs`), the README, `Name=` in the `.desktop` file, `AppName` of the installer. IDs, folders and files stay plain.
- [ ] **`docs/spec.md`**: what the app does, in rules that can be checked.
- [ ] **`CLAUDE.md`**: the first sentence and the three promises, in the words of this app. What all apps share is in `docs/furemu.md` and stays as it is.
- [ ] **`README.md`**, **`SECURITY.md`**, the comments in the `.desktop` file.
- [ ] **The work**: `src/core/lines.rs` is an example. Replace it, and keep how it reports its progress and is cancelled.
- [ ] **The pages** in `src/window/`. Keep `parts.rs`, `note.rs`, `session.rs`, `job_bar.rs`, `settings.rs` and `gallery.rs`.
- [ ] **Languages** in `src/texts/`, `windows/*.iss` and the `.desktop` file.
- [ ] A private app: no `LICENSE`, and in `Cargo.toml` no `license`.

## On GitHub

First the repository, still empty, with the settings that the [workflow](engineering/workflow.md#settings-of-the-repository) relies on. Without them the first run couldn't open the pull request for the release.

```sh
gh repo create Mindus1/kirinuki --private --source .
repo=repos/Mindus1/kirinuki
gh api -X PATCH $repo -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
  -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=BLANK \
  -F allow_update_branch=true -F delete_branch_on_merge=true
gh api -X PUT $repo/actions/permissions -F enabled=true -f allowed_actions=all -F sha_pinning_required=true
gh api -X PUT $repo/actions/permissions/workflow -f default_workflow_permissions=read -F can_approve_pull_request_reviews=true
gh api -X PUT $repo/immutable-releases
gh label create "needs triage" --description "Not looked at yet" --color fbca04
```

Then the first commit. It goes to `main` directly, and the hook lets it through. From then on it doesn't.

```sh
git commit -m "feat: first version"
git push --set-upstream origin main
```

For a public repository also the rules and the security features. They need the branch to be there:

```sh
gh api -X POST $repo/rulesets --input .github/rulesets/main.json
gh api -X POST $repo/rulesets --input .github/rulesets/release-tags.json
gh api -X PUT $repo/private-vulnerability-reporting
gh api -X PUT $repo/vulnerability-alerts
gh api -X PUT $repo/automated-security-fixes
gh api -X PATCH $repo/code-scanning/default-setup -f state=configured
echo '{"security_and_analysis":{"secret_scanning":{"status":"enabled"},"secret_scanning_push_protection":{"status":"enabled"}}}' |
  gh api -X PATCH $repo --input -
```

A private repository becomes public with `gh repo edit Mindus1/kirinuki --visibility public --accept-visibility-change-consequences`. Before that, look for private names, paths and keys in all of its history, in its pull requests and in the logs of its workflows, because all of them become public, too.

- [ ] Open a pull request with a wrong title and see that it is refused. Then give it a right one and merge it.
- [ ] See that Release Please has opened **chore(main): release 0.1.0**.
- [ ] Start `package.yml` by hand once and try each package.

## Before the first release

- [ ] `THIRD-PARTY.md` has the texts of all licenses.
- [ ] The [checklist](design/checklist.md), completely.
- [ ] Pictures in the README.
- [ ] Somebody else has installed and used it without help.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
