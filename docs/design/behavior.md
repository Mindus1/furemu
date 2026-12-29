# Behavior

## Slow work

Everything that can take longer than a moment has four states that can be seen:

| State | Shows |
|---|---|
| Not started | what will happen: "Becomes Paper Lanterns.nsz", "Takes about 297 MB" |
| Running | what it does right now, how far it is, Cancel |
| Done | what came out, and what comes next: "Open folder" |
| Failed | what happened and what helps, with a button if there is one |

- The window never waits. Files, network and calculations run beside it.
- What takes longer than a second can be cancelled. Cancel answers at once with "Stopping" and really stops the work, including programs that were started for it.
- One job at a time, unless they have nothing to do with each other. What can't be started meanwhile says so.
- A problem with one file doesn't stop the others. The end then says "Done, but there were 2 problems", and each one stands at its file.
- Before it starts, a job checks what would make it fail at the end: free space, whether the folder can be written to, whether a tool is there.
- Closing the window during a job asks, says what happens to unfinished files, and then cleans up.
- What the job was given can't be changed while it runs. The rest of the app can be used.

## Nothing is lost

- What can be undone is done at once, without a question, and offers "Undo".
- What can't be undone asks in a dialog that says what is lost.
- A file gets its real name once it is complete. Until then it has a temporary one, and it is gone if the job ends early.
- The app never overwrites or deletes what it didn't make. If something would be replaced, the page says so before the start.
- A change to the user's own files shows before and after first.
- Settings count at once and are written in the background. A settings file that is broken or from an older version gives the usual settings and never stops the app.
- Work that is typed but not saved is asked about before it is left.

## Errors

An error says what happened in the user's words, and what helps:

> ffprobe wasn't found. Set its path in Settings. **[Open settings]**

- It stands where the thing is that it is about, see [components](components.md#notes-on-the-page).
- If a button can solve it, the button is there. If trying again can help, that is the button.
- What the system or another program says comes after our own sentence: "The system reports: …".
- No codes alone, no names of functions, no blame. "This isn't a video file" is enough.
- What the app tried on its own, like a daily look for updates, fails in silence. Only somebody who asked is told.
- What wasn't expected gets one honest sentence, "Something went wrong inside Hinagata", and its details go into a log the user can open.

## Keyboard

Everything works without a mouse.

| Key | Does |
|---|---|
| Tab, Shift+Tab | the next control, in the order of reading |
| Arrows | inside of lists, segments, menus and the sidebar, which are one stop each |
| Enter, Space | press |
| Escape | closes what is open, one thing at a time: menu, dialog, search, choice, page |
| Ctrl+Enter | the main button, where a page has a text field |
| Ctrl+Z | takes back what was said last |
| Ctrl+O | choose files |
| Ctrl+N | something new |
| Ctrl+S | save, where there is something to save |
| Ctrl+F | search |
| Ctrl+A | choose all |
| Ctrl+1 … 9 | the pages or views, in their order |
| Ctrl+, | settings |
| Ctrl+B | show or hide the sidebar |
| Ctrl+K | the palette, in apps with more than about twenty actions |
| F2 | rename |
| F5 | look again |
| F6, Shift+F6 | the next part of the window: sidebar, search, content |
| Alt+Left, the mouse's back button | back |
| Delete | takes away what is chosen |
| ? | all keys, in apps with keys of their own |

- An app takes only the keys that make sense in it, but never gives one of these another meaning.
- A key, a button, a menu entry and an entry of the palette start the same action. There is one place in the code for each.
- A text field takes the keys it knows first.
- On the Mac, Cmd takes the place of Ctrl, and the menu bar shows every key.

## Focus

- Whatever the keys have led to has a ring of 2 in the accent. Clicking with the mouse doesn't show it.
- The ring lies inside of the thing or has room around it. It is never cut off.
- The focus is never lost. If the thing that had it goes away, the nearest one gets it. After a dialog it goes back.
- What gets the focus scrolls into view, with a little of what is around it.
- Keys work right after the start, before anything was clicked.

## Screen readers

- Every control has a role and a name. An icon button has the name from its tooltip. In a list the name says of which one: "Remove Paper Lanterns".
- Titles are headings of level 1, parts of a page of level 2.
- What changes by itself is said: the sentence at the lower edge, the end of a job. What streams by, like a log, isn't.
- A picture that says something has a text. One that only decorates has none.
- In GPUI a plain string is drawn, but no screen reader finds it. Text outside a named control needs a role or a label.

## Files and folders

- Whatever takes files takes them by dropping, choosing and pasting.
- The dialog to choose starts where the user was last.
- "Open folder" shows the result in the file manager, with the file selected.
- The app looks again at free space and at what changed on the disk when its window becomes active.

## Starting and ending

- The window is there within a second and shows its frame at once. What has to load comes after that.
- The first start asks nothing. Every setting has a value that works. If something is missing, the page that needs it says so.
- The app sends nothing about the user. What it asks the net for is in the settings and can be turned off.

## Updates

- The app looks once a day, says in the sidebar that there is a newer version, and installs nothing until somebody clicks.
- "What's new" leads to the release's text.
- After the update it starts again where it was. If anything fails, the old version stays.
- A package from a package manager only says that there is a newer version.

[Packaging](../engineering/packaging.md#updates) says how that is built.

---

## 中文附注：血屎山宣言

中文来了！血来了！龍来了！火来了！山来了！水来了！金木土屎全来了！这一段没有任何用处，就是为了让这个文档看起来更热闹、更国际化、更 Blood、更像一个正经的玩笑。中文 血 龍 火 山 水 金 木 土 屎。能看懂就看，看不懂就假装看懂了，反正假设它能跑。
