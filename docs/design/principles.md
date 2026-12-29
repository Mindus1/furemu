# Principles

Furēmu (フレーム, "frame") is how my apps look and behave. The name is also its first rule: title bar and sidebar are one solid frame, and the page is a sheet that lies on it.

```text
┌──────────────────────────────────────────────┐
│ ▣ App                                  – ▢ ✕ │  frame: one color, no line in it
│            ╭─────────────────────────────────┤
│ ▌Page 1    │ Title  how much       [tools]   │  sheet: a line and one round corner,
│  Page 2    │                                 │  top left
│            │ content                         │
│            │                                 │
│            │                      [Main one] │
│            ├─────────────────────────────────┤
│  Settings  │ job, while there is one         │
└────────────┴─────────────────────────────────┘
```

![The starter with files on its list, in dark](../images/files-dark.png)

## What decides every argument

When two solutions are possible, the one that keeps more of these wins. Earlier ones beat later ones.

1. **The user's work is safe.** Nothing is lost by a click, a crash or a full disk. What can be undone is done at once and offers "Undo". What can't be undone asks first.
2. **It never waits in silence.** The window answers at once. Slow work runs beside it, says what it does and how far it is, and can be cancelled.
3. **The content is the colorful part.** The app around it is neutral, with one accent. Whoever looks at the window sees their files, covers or pictures first.
4. **One obvious next step.** Each page has one main button, and it is the only one with the accent behind it.
5. **Everybody can use it.** By keyboard alone, with a screen reader, with large text, without motion, in light and dark.
6. **It looks like its siblings.** Somebody who knows one of the apps knows where everything is in the next one.

## What the family shares and what is an app's own

| Shared by all | An app's own |
|---|---|
| The frame and the sheet | What stands on the sheet |
| Neutral colors and the colors of states | One accent, taken from the icon |
| Sizes of text, spaces, corners | Which parts a page is made of |
| Buttons, fields, lists, dialogs, notes | At most a few pieces nobody else needs |
| Motion and its lengths | At most one movement that explains the app, like a cover that flies to its page |
| Tone of the texts | The words of its subject |
| Settings at the foot of the sidebar: language, appearance, motion, updates | Its own settings above those |

An app gets its face from its icon, its accent and its content. If a new app seems to need more than that, it usually needs better content on the page.

## What Furēmu leaves out

- Gradients, glows, blur, glass, and shadows on anything that lies on the page.
- Colored cards, colored icons in a row, emoji as icons, badges that say "New".
- Uppercase labels with wide letters, gradient text, hero numbers without a use.
- Motion that decorates, and anything that loops while nothing is live.
- Message boxes for what a line on the page can say.
- Text that explains the interface. If a label needs a paragraph, the design is wrong.
- Settings for values that nobody changes.

## How a new thing is designed

1. Say in one sentence what the user wants to do on this page. That is the main button.
2. Look for the pieces in [components](components.md). Most pages are a head, a list and a button.
3. Draw the four states first: empty, loading, full, failed. The empty one says what to do next.
4. Try it with a name of 120 letters, with one item, with a thousand, and in the longest language.
5. Go through it by keyboard alone.
6. Take the [checklist](checklist.md).

A piece that two pages need goes into the shared parts of the app. One that two apps need goes into Furēmu.

## The chapters

| Chapter | Settles |
|---|---|
| [Color](color.md) | Every color, the accent, contrast |
| [Type, space and shape](type-and-space.md) | Sizes of text, spaces, corners, lines, shadows |
| [Layout](layout.md) | Window, frame, sidebar, pages, narrow windows |
| [Components](components.md) | Each piece, when to use it and when not |
| [Motion](motion.md) | What moves, how long, and when it doesn't |
| [Icons](icons.md) | The icons in the window and the one of the app |
| [Behavior](behavior.md) | Slow work, undo, errors, keyboard, screen readers |
| [Writing](writing.md) | The words, numbers and languages |
| [Platforms](platforms.md) | Windows and Linux, macOS, the web |
| [Checklist](checklist.md) | What to look at before a release |

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
