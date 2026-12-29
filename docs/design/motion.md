# Motion

Motion shows where something went. It is never decoration, and nobody ever waits for it.

## Lengths

| What | How long | Curve |
|---|---|---|
| Answer to a click or the pointer | 150 ms | ease-out |
| Something comes: a note, a menu, a dialog, a page | 200 ms | ease-out |
| Something goes | 120 ms | ease-out |
| Something moves to another place on the screen, such as a cover to its page | 280 to 320 ms | `cubic-bezier(0.2, 0, 0, 1)` |

Going is shorter than coming, because it interests nobody any more. Ease-out answers at once and comes to rest slowly. Nothing bounces.

`load_theme` tells the kit these lengths, and what the app moves itself asks `Motion::duration`. No other number is written anywhere.

## What moves

- **Opacity**, for nearly everything.
- **Up to 8 pixels of way**, where that says where something came from. A note rises from the lower edge.
- **A picture that is the same thing in both places** may fly from one to the other. An app has at most one such movement.
- A bar of progress glides between its values.
- An arrow turns when something unfolds.

Width, height and position of anything else jump. Text that somebody reads never moves. While a job runs, only its progress does.

A menu only fades, because somebody clicks into it the moment it opens.

## What loops

Only what is live: a recording, a skeleton. If nothing happens, nothing moves.

## Without motion

The setting has three values: like the system, on, off. Off, every length is zero: things are there or gone, bars jump to their value, and nothing flies. `Motion::duration` returns zero then, so no code has to ask on its own.

The app has to say everything without motion. Motion only makes it easier to follow.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
