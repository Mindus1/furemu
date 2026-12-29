# Components

The pieces that pages are made of. In an app they are functions in `src/window/parts.rs` or the kit's own components. A page never writes one of them out again: a copy drifts from the original with the next change to either, an import can't.

Debug builds have a page with all of them, `gallery.rs`:

![The pieces in light](../images/parts-light.png)
![The pieces in dark](../images/parts-dark.png)

## Which one comes from where

| Piece | In the starter |
|---|---|
| Button, checkbox, switch, field, select, slider, menu, tooltip, progress, skeleton, sidebar, title bar, dialog | GPUI Kit |
| Head of a page, heading, quiet text, mono, note, card, rows, area for files, icon button, removing button, segments, scrolled area | `parts.rs` |
| The sentence at the lower edge | `note.rs` |
| The bar of a job | `job_bar.rs` |

Take the kit's component wherever it has one. Write one of your own only if the kit's can't follow a rule of this handbook, and say which rule in a comment. The sentence at the lower edge is one of those: the kit's notification slides in over 96 pixels.

## Buttons

| Kind | Looks | For | Code |
|---|---|---|---|
| Main | accent behind it | the next step of the page, once per page | `.primary()` |
| Normal | outlined | everything else that does something | `.outline()` |
| Quiet | only the words | what matters less, beside a normal one | `.ghost()` |
| Removing | red words, reddish under the pointer | takes something away that can be brought back | `removing(…)` |
| For good | red behind it | only the main button of a dialog about something nobody can bring back | `.danger()` |
| Icon | only an icon | what is known everywhere: ✕, back, folder, search | `icon_button(…)` |

- The words say what happens: "Count lines", "Save script", "Open folder". Never "OK" where a verb fits, and never "Click here".
- While it works, a button keeps its words, shows a small spinner beside them and can't be pressed again.
- Two sizes: normal, and small inside of rows and bars. The main button is never small.
- What goes back, closes, hides or toggles is neutral, never red.
- A disabled button says why: in its tooltip, and if it is the page's next step, in a sentence beside it.
- An icon button has a tooltip with its name, and the key if there is one: "Refresh (F5)".

## Choosing one of a few

| How many | Piece |
|---|---|
| yes or no, counts at once | switch |
| yes or no, part of a choice that a button starts | checkbox |
| any number out of a few | checkboxes that count at once, below each other |
| two to four, all short | segments: `segments(…)` |
| five and more, or long names | select |
| many, or the user knows the name | a field with a list that gets shorter while typing |
| an amount where the exact number matters little | slider, with the number beside it |

- In segments one is always chosen. Clicking on that one does nothing.
- A choice whose meaning isn't obvious explains the chosen one beside it: "The same content, but smaller". The others explain themselves once they are chosen.
- A slider can be moved by keys, and Home and End lead to its ends.

## Fields

- The label stands above the field or to its left, never inside. A placeholder is an example of what goes there and is quiet.
- A field in settings counts when it is left or Enter is pressed. A wrong value says so below the field, in one sentence, and the old one stays in use.
- Secrets show dots, and whether one is there. They are never shown again after they were saved.
- A path has a button to choose it. It can also be pasted.
- Search looks while typing, without a button. Escape empties it.

## Cards and rows

`card(…)` is a surface with a line and corners of 10. `rows(…)` is a card with a line between rows.

- A card groups what belongs together. A page with a single card around everything needs no card.
- Cards don't lie in cards. Inside a card, a heading or a line separates.
- A row has 16 at its sides and 12 above and below. What it is about stands at the left, what can be done with it at the right.
- The first line of a row is its name, the second one says more, small and quiet. After a job the second line says how it ended.
- A row that opens something is clickable as a whole. Buttons in it don't open it.
- From a few hundred rows on, only those that can be seen are drawn (`uniform_list`).

## Notes on the page

`note(tone, text)` is a sentence with the sign of its state. It stands where the thing is that it is about:

| About | Stands |
|---|---|
| one file | in its row |
| a field | below the field |
| what a button would do | beside the button |
| the whole page | above the content, in a card with the button that helps |

One state, one sentence. A second sentence says what to do about it.

## The sentence at the lower edge

It says what was just done, and offers the way back: "2 files removed from the list [Undo]".

- One at a time. A new one takes the place of the one before.
- It stays for 5 seconds, or 8 with "Undo", and longer if it has many letters (80 ms for each).
- It stays while the pointer or the focus is on it.
- Ctrl+Z does the same as its button, as long as it can be seen.
- "Undo" puts back what was taken away, where it was. What came meanwhile stays.
- A job closes the way back to the list that it works on, and the sentence goes.
- It floats above the foot of the page, so it never covers the main button, and never the bar of a job. If a page has more at its foot than that button, like a folder and the free space, the window draws the foot below the page.
- A screen reader says it without the focus going there.
- It is for what went well. An error stands where it happened, because it has to be there longer than eight seconds. Only an error without a place on the page may stand here, with a button that helps.

## Dialogs

Most dialogs can be avoided. The order of what to try:

1. Do it and offer "Undo".
2. Ask in place: the button turns into "Delete 3 files?" with a yes and a no.
3. A dialog.

A dialog is right for a small task apart from the page (search for a title, name something) and for what can't be undone.

- The question is the title, and the button repeats its verb: "Stop and quit?" with "Keep working" and "Stop and quit". Never "Are you sure?" with "Yes" and "No".
- The text says what is lost and what stays.
- Escape, the button that changes nothing, and a click beside it close it. If something was typed, a click beside it doesn't.
- The focus goes to the first field, or to the button that changes nothing. After closing, it goes back to where it was.
- 400 to 560 wide. It only fades in and out.
- Never one above another.

Files and folders are chosen in the dialogs of the system.

## Menus and tooltips

- A right click offers the same as the "⋯" button of the thing. Nothing is only in a menu that has no button.
- An entry has an icon only if its neighbors have one. What takes something away is the last one, after a line, in red.
- A disabled entry says why.
- A tooltip names what has no text, or shows the whole of a text that was cut. It never holds something the user needs and can't see elsewhere.

## Progress and waiting

| What is known | Piece |
|---|---|
| how far it is | a bar, with a number at its end |
| what comes, but not when | a skeleton in the shape of what comes |
| only that something works | the spinner on the button that started it |

- A bar never goes back, and doesn't say 100 % before the end.
- A skeleton shows after 200 ms. Before that nobody notices the wait, and it would only flicker.
- A page that loads again keeps its old content until the new one is there.
- No spinner in the middle of a page.

## The area for files

`drop_zone(…)`: dashed, with an icon at 24, what goes there in bold, a quiet sentence with what else it takes, and one button.

- Files can be dropped anywhere on the page. The edge takes the accent while they are held over it.
- What can't be used is on the list as well, with the reason. It isn't dropped in silence.
- The same file twice is on the list once.
- Folders are looked through if that makes sense for the app.

## Links

A link leads somewhere: to a page of the app, or to a website, which then has the icon for that. What does something is a button, even a quiet one. In running text a link is underlined.
