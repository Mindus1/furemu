# Layout

## The window

| | Size |
|---|---|
| First start, a small tool | 980 × 680 |
| First start, a library or a workspace | 1280 × 820 |
| Smallest | 880 × 560, times the text size of the system, but never larger than the screen |

- The window opens in the middle of the screen. Its title is the name of the app and nothing else.
- Everything works in the smallest window. A test opens every page in it, in every language, and fails if something is cut off.
- The app draws its own title bar in the color of the frame. Moving, double-clicking and snapping work as the system does them.

## The frame

**Title bar:** the icon at 18, 8 beside it the name at 13. When the window isn't active, the name is quiet. A button to hide the sidebar may stand there, and nothing else: no menus, no search, no status.

**Sidebar:** 240 wide.

```text
 ▌Extract           pages, the one that is open has the tint behind it
  Convert
  Firmware

  Collections   +   a heading for a list the user made, quiet
   Movies      12   counts at the end, quiet

  Update to 1.4     a line about what goes on in the background
  Settings          always the last one
```

- The pages are at the top, in the order of the work: what comes first stands first. Three to seven are right.
- Each has an icon and one or two words. The words are nouns or verbs, but the same kind in the whole sidebar.
- A row is chosen by the tint of the accent behind it and by words in medium weight. Under the pointer the kit gives it the same tint, a little paler.
- A count stands at the end of a row if somebody decides by it.
- Settings are at the foot, in every app. An available update and background work stand right above.
- An app with a single page has no sidebar. The sheet then has no round corner, and Settings is an icon in the title bar.

**Hiding the sidebar** is only for apps with a wide workspace such as a viewer. Ctrl+B does it. In a window under 1080 it hides by itself there, until the user says otherwise.

## The sheet

The page lies on the frame with a line at its top and left edge and a round corner of 10 at the top left. It goes to the right and the lower edge of the window.

### The head of a page

```text
Title  48 files                               [Remove all] [Choose files]
```

It has the same place and height on every page, so nothing jumps from one to the next.

- The title is the word from the sidebar.
- Beside it, small and quiet, how much there is.
- At the end what can be done with all of it, and the search as the last thing. In a narrow window these buttons become icons, except the one that adds something. If large text leaves no room even then, they stand below the title.
- The main button isn't in the head. It stands at the lower right, after everything it depends on.

### Four kinds of pages

**A tool** takes something in, has a few choices, and one button starts it.

```text
Files  3 files                    [Remove all] [Choose files]
┌──────────────────────────────────────────────────────────┐
│ one.bin                                                ✕ │
│ D:\Downloads                                             │
├──────────────────────────────────────────────────────────┤
│ two.bin                                                ✕ │
└──────────────────────────────────────────────────────────┘

Save to
D:\Results  [Change]
145 GB free                                       [Convert]
```

What the button needs to know stands above and left of it: where the results go, and whether there is room. The list scrolls, the button stays.

**A library** shows many things to look through: a grid of covers or a list, with search, order and view in the head. Clicking on something opens its page over the library. Going back shows the library as it was, scrolled to the same place.

**A page about one thing** has its picture, its name and what is known about it, and at the side or below what can be done with it. The way back is an arrow at the top left, Escape, Alt+Left and the mouse's back button.

**Settings** is one column, at most 680 wide. Each setting has a heading, its control below, and a hint only if somebody could decide wrongly without it. With more than about seven sections, a list of the sections stands at the left. Everything counts at once, so there is no button to save.

Every app has these settings, in this order at the end of its own:

| Setting | Choices | First |
|---|---|---|
| Language | the languages, each in its own words | the one of the system |
| Appearance | Like the system, Light, Dark | like the system |
| Motion | Like the system, On, Off | like the system |
| Updates | look once a day, look now | on, if the app updates itself |

## An empty page

A page without content is an invitation. The dashed area takes the whole sheet and says what goes there, what else it takes, and has a button that does the same.

![The empty page of the starter, in light](../images/empty-light.png)

- The whole page takes files, not only the area.
- If there is nothing because of a filter, the page says that nothing was found and offers to reset it.
- If there is nothing because all is done, it says so in a short sentence.

## The bar at the foot

A running job has a bar at the foot of the sheet, on every page: what it does, how far it is, and Cancel. The user goes on working above it. When the job has ended, the bar says how, offers what comes next ("Open folder"), and stays until somebody closes it.

![A finished job in the starter, and the sentence with "Undo" above it](../images/undo-light.png)

## Things that are chosen

When several things are chosen, a floating bar rises at the lower edge: how many there are, what can be done with them, and an ✕ that lets go. It covers nothing that can't be scrolled away from under it. A checkbox shows on each thing under the pointer and while anything is chosen. Shift chooses a range, Ctrl+A all, Escape none.

## Order from left to right

- The way back is at the top left, what closes something at the top right.
- In a row of buttons the main one is the last. In a dialog the one that changes nothing stands left of it.
- What takes something away stands apart from what adds something.
