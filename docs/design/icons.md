# Icons

## In the window

All icons are [Lucide](https://lucide.dev), as GPUI Kit brings them. On the Mac they are SF Symbols. Register `gpui_kit::assets::AllAssets`, or most of them stay blank.

| Size | Where |
|---|---|
| 16 | in buttons, rows, fields and the sidebar |
| 18 | the app's own in the title bar |
| 24 | in the area for files |
| 32 | on a page that has nothing to show |

- One icon has one meaning in all apps. The table below has those that are taken.
- An icon has the color of the text beside it. Only the sign of a state has a color of its own.
- An icon without a text has a name for screen readers and a tooltip.
- Use an icon where it is found faster than a word. A row of buttons that all have one is harder to read than one without.
- Never draw one by hand, take an emoji, or mix in a second set.

| Meaning | Lucide | SF Symbols |
|---|---|---|
| Settings | `settings` | `gear` |
| Close, remove from a list | `x` | `xmark` |
| Add | `plus` | `plus` |
| Back | `arrow-left` | `chevron.backward` |
| Undo | `undo-2` | `arrow.uturn.backward` |
| Search | `search` | `magnifyingglass` |
| Look again | `refresh-cw` | `arrow.clockwise` |
| Open a folder | `folder-open` | `folder` |
| Drop files here | `folder-input` | `square.and.arrow.down` |
| Good | `circle-check` | `checkmark.circle.fill` |
| Warning | `triangle-alert` | `exclamationmark.triangle.fill` |
| Bad | `circle-x` | `xmark.octagon.fill` |
| Folded, unfolded | `chevron-right`, `chevron-down` | the same, by the system |
| An update | `circle-arrow-down` | `arrow.down.circle` |
| Leads to a website | `external-link` | `arrow.up.forward` |
| More | `ellipsis` | `ellipsis` |

## The icon of an app

All apps have the same kind of icon: a white thing on a ground in one color, two paler shapes behind it, and one sign on it. The paler shapes come from behind the white one, so it looks as if something goes in or comes out.

<p>
<img src="../../starter/assets/icon.svg" width="128" alt="The starter's icon: a white sheet with three lines, with two paler sheets behind it, on teal">
<img src="../../starter/assets/icon-small.svg" width="48" alt="The same for small sizes: only the three lines, in white on teal">
</p>

How it is drawn, on 256 × 256:

| Part | How |
|---|---|
| Ground | a square with corners of 56, in the color of the icon |
| Back shape | the color mixed with about 35 % white, at the top, narrowest |
| Middle shape | the color mixed with about 75 % white, a little lower and wider |
| Front shape | white, the largest, about 60 % of the width. It is the thing the app is about: a box, a funnel, a case |
| Sign | on the front shape, in the color of the ground: what the app does with it |

- No gradients, no shadows, no thin lines, no text. A single letter is fine if it is a sign for the app.
- Corners are round, 12 to 20, and so are the ends of lines.
- The whole drawing sits a little above the middle, because the front shape is heavy.

**Up to 24 pixels** the paler shapes would be dirt. `icon-small.svg` therefore has the ground with corners of 48 and only what can be recognized: the front shape 15 to 20 % larger, or the sign alone in white.

### From the drawing to the files

```sh
python tools/icons.py path/to/app/assets
```

| File | Made from | For |
|---|---|---|
| `app.ico` | both, 16 to 256 | the exe, the installer, the taskbar |
| `icon.png` | `icon.svg`, 256 | the AppImage |
| `title.png` | `icon-small.svg`, 48 | the title bar |

The Mac app has its own icon in layers, `AppIcon.icon`, made in Icon Composer from the same shapes.

The color of the ground then goes into `tools/accent.py`, see [color](color.md#the-accent).

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
