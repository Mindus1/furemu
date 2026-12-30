# Writing

The app talks like a careful engineer: short, concrete and calm. It says what happens and what to do, and nothing about itself.

## Rules

- **Sentence case** everywhere: "Choose files". Only the Mac app capitalizes its buttons and menus as macOS does.
- **Buttons are verbs**, with the object if it isn't obvious: "Count lines", "Save script", "Copy command".
- **The same thing has the same name** in the sidebar, on the page, in the button and in the documentation.
- **What happened, then what to do.** "ffprobe wasn't found. Set its path in Settings."
- **Say the thing itself.** "3 files" beats "Items: 3". "Becomes Movie.mkv" beats "Output file name: Movie.mkv".
- A label or a button has no period. A sentence has one.
- Contractions are fine: "can't", "isn't". So is "you". The app doesn't call itself "I" or "we".
- No exclamation marks, no emoji, no "Oops", "Please wait", "Successfully", "Simply" or "Just".
- No words that sell: seamless, powerful, smart, magic, beautiful.
- No dash as a connector. Take a period, a comma or a colon.

| Instead of | Write |
|---|---|
| Error: Operation failed (0x80070005) | The system doesn't allow access. |
| Are you sure you want to delete this item? | Delete "Summer.mkv"? It can't be brought back. |
| File successfully converted! | Done |
| Please select a file to begin | Drop files here |
| Invalid input | This needs a number from 1 to 22. |
| Loading, please wait… | Reading 3 files |
| No data available | Nothing found for "lantern" |
| Submit | Create copy |

## Hints

A hint stands below a control in quiet text, in one sentence, if somebody could decide wrongly without it: "Higher takes longer and saves a little more space". If every setting has a hint, nobody reads any.

## Numbers

- A number has its unit, with a space that doesn't break: "145 GB", "23.4 fps", "64 %".
- One of something is singular: "1 file", "2 files".
- Thousands are grouped and decimals marked as the language does it: "12,000 lines", "12.000 Zeilen".
- As exact as it is useful: "145 GB free", not "144.83 GB".
- Estimates say so: "about 4 minutes", "≈ $0.84".
- Times are relative while they are fresh ("5 minutes ago"), then a date. The exact time is in the tooltip.
- Dates have the month as a word or the ISO form, never 03/04/2026.

## Languages

English and German from the start, more if somebody checks them who speaks them.

- All texts are in `src/texts/`, one file for each language, as fields of one struct. A language that lacks one doesn't compile.
- A text with a value in it is a function, so each language can order its words: `remove: |name| format!("Remove {name}")`.
- Never build a sentence from pieces. The order of words, plurals and cases differ.
- The language of the system is the first choice, and the settings can change it at once, without a restart.
- American spelling: "canceled", "color", "gray". In the code, `is_cancelled` stays as Rust writes it.
- Keys are called what is written on them: "Ctrl+Z" is "Strg+Z" in German.
- German is about a third longer. The test for the smallest window runs in every language.
- German addresses the user with "du" or avoids it: "Dateien auswählen", never "Bitte wählen Sie".
- Diacritics are always there, also in names: Furēmu, not Furemu. Folders, commands and repositories are plain: `furemu`.

## In documentation, changelogs and commits

- American spelling, sentence case in headings, short paragraphs.
- The README says in its first sentence what the app does.
- The title of a pull request is a line in the changelog. It is written for somebody who doesn't know the code: "the chat can show only what people wrote", not "add filter prop to ChatList".
- Before a release, new texts go through the [humanizer](https://github.com/blader/humanizer) skill.
