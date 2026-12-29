# Platforms

## Windows and Linux

Rust with [GPUI Kit](https://github.com/longbridge/gpui-kit), one code for both. The [starter](../../starter) is such an app.

| Rule here | In GPUI Kit |
|---|---|
| Colors | `themes/<app>.json`, loaded in `load_theme` into `light_theme` and `dark_theme` |
| Corners 6 and 10 | `radius` and `radius.lg` in the theme file |
| No shadows on the page | `"shadow": false` in the theme file |
| Lengths of motion | `theme.motion.duration_fast`, `_normal`, `_slow` |
| Text grows with the system | `font_size` of the theme, 16 times the scale |
| Like the system, light, dark | `Theme::sync_system_appearance`, `Theme::change` |
| Reduce motion | `set_reduce_motion_preference`, `cx.reduce_motion()` |
| The frame | `TitleBar`, `Sidebar`, both in the color of the frame |
| The sheet | `overflow_hidden`, a line at the top and left, `rounded_tl(radius_lg)` |
| Texts of the kit itself | `gpui_kit::component::set_locale` |

What is different on Linux:

- `app_id` has to be the name of the `.desktop` file, or the desktop finds neither name nor icon.
- The dialogs for files hide `GAME.NSP` when they are asked for `nsp`. Ask for both.
- The close button is the kit's own there, so a question before closing has to be hooked up in `TitleBar::on_close_window` as well as in `on_window_should_close`.
- Some drivers have no Vulkan. The app then goes on running without a window, which `linux/check.sh` finds out.

What is different on Windows:

- The exe has a static C runtime (`.cargo/config.toml`), so it needs nothing beside it.
- `windows_subsystem = "windows"` hides the console in release builds. They then print nothing, except through a redirected output.
- A program started by the app needs `CREATE_NO_WINDOW`, or a console flashes.

## macOS

A Mac app is a window of its own in SwiftUI, with the same Rust core below it. It follows macOS where Furēmu and macOS differ: no colors, materials or controls of our own. What stays is the structure, the behavior and the words.

| Furēmu | On the Mac |
|---|---|
| Frame and sheet | `NavigationSplitView`, as the system draws it |
| Sidebar | `List` with `Label` and SF Symbols, 170 to 280 wide |
| Settings at the foot of the sidebar | the Settings scene, Cmd+, |
| Main button at the lower right | the last item of the toolbar, `.primaryAction`, prominent |
| Area for files | `ContentUnavailableView`, and `dropDestination` on the whole page |
| Accent | `AccentColor` in the asset catalog, the color of the icon |
| Note with a sign | `Label` with a filled symbol |
| Job at the foot | a bar with `.bar` as its material; the Dock icon shows the progress, too |
| Texts | from the core, with a few of its own for capitals and "Show in Finder" |

- The bridge between Swift and Rust is a crate in `mac/bridge`, made with [UniFFI](https://github.com/mozilla/uniffi-rs). Swift decides nothing that the core could.
- The Xcode project isn't in Git. [XcodeGen](https://github.com/yonaskolb/XcodeGen) makes it from `mac/project.yml`.
- `mac/test.sh` clicks through the app and leaves pictures, on every version of macOS that is supported.
- macOS 15 is the oldest one.

Cartlift has all of this and is the one to look at. The starter doesn't, because a Mac app doubles the work on every page. Add one when somebody will use it.

## The web

A web app follows the same rules with CSS. The colors come from the same theme:

```sh
python tools/accent.py '#7C3AED' --css > tokens.css
```

That gives custom properties with `light-dark()`: `--bg`, `--fg`, `--border`, `--primary-background` and so on. Beyond that:

- Tokens only. No raw color, size or shadow in a component.
- The frame and the sheet are the same from 768 pixels on. On a phone the sidebar becomes a bar with up to five tabs at the foot, and the sheet takes the whole screen.
- Controls take taps on 44 pixels, however small they look.
- What shows under the pointer is always there where no pointer is.
- `prefers-reduced-motion` turns motion off, `prefers-color-scheme` and a setting choose the theme.
- Search, filters and the place on a page are in the address, so that Back and a bookmark work.
- `aria-live` says what changes by itself. The focus goes somewhere sensible when the thing that had it is gone.
- System fonts, or one font that the app serves itself. Nothing is loaded from other hosts.

Tapedeck is older than Furēmu and has a look of its own, with its own [design system](https://github.com/Mindus1/tapedeck/blob/main/docs/design.md). Its rules for behavior, focus and loading are where many of those here come from.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
