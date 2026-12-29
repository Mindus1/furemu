# Checklist

For every change that can be seen, and once for the whole app before a release. Each line is a yes or a fix.

## Look

- [ ] Every changed page in light and dark, in the first size and in the smallest window.
- [ ] Empty, loading, full and failed. One item, and a thousand.
- [ ] A name of 120 letters. The longest language.
- [ ] One main button on the page, and it is the obvious next step.
- [ ] No color, size or length in the code that isn't in the theme or in `parts.rs`.
- [ ] Spaces are from the scale. Things that belong together are closer than those that don't.
- [ ] Corners inside of corners are concentric.
- [ ] The accent is only where [color](color.md#the-accent) allows it.
- [ ] Nothing on it that could be left out.

## Behavior

- [ ] Every slow action shows its four states, and Cancel stops it.
- [ ] Nothing blocks the window: no file, process or network in `render` or in a handler.
- [ ] What can be undone offers "Undo", and Ctrl+Z works.
- [ ] Every error says what helps, and stands where it belongs.
- [ ] Every disabled button says why.
- [ ] Closing the window during a job leaves no process and no half file behind.

## Keyboard and screen reader

- [ ] The main task from start to end without a mouse.
- [ ] Tab follows the order of reading. The ring can be seen everywhere and isn't cut off.
- [ ] Escape closes what is open. The focus goes back to where it was.
- [ ] Every icon button has a name. No two controls on a page sound the same.
- [ ] Once with Narrator or Orca, or through the tree with Accessibility Insights.

## System

- [ ] Text size at 150 % in the settings of Windows.
- [ ] Motion off: nothing slides, fades or grows.
- [ ] Changing light and dark in the system while the app runs.
- [ ] Changing the language in the settings changes everything at once.

## Words

- [ ] Sentence case, buttons are verbs, no exclamation marks.
- [ ] Numbers have units, and one of something is singular.
- [ ] The same thing has the same name everywhere.
- [ ] Every text is there in every language, and somebody has read it aloud.

## Before a release

- [ ] The `unslop` skill on the new screens, the `humanizer` skill on the new texts. Only on what is new.
- [ ] Then all pages again, so that it is one app.
- [ ] The first start: without settings, without tools, on a clean system.
- [ ] New pictures in the README, if the app looks different.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
