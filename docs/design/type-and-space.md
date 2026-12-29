# Type, space and shape

## Type

The font is the one of the system: Segoe UI on Windows, San Francisco on macOS, whatever the desktop has on Linux. Nothing is loaded or shipped, and the app looks at home. The monospaced font is the system's as well.

| Role | Size | Weight | For |
|---|---|---|---|
| Title | 22 | 600 | the name of a page, once per page |
| Heading | 14 | 600 | a part of a page |
| Body | 14 | 400 | everything else: labels, buttons, rows |
| Small | 13 | 400 | notes, hints, counts, the name in the title bar |
| Mono | 13 | 400 | paths, file names, codes, commands, logs |

- These four sizes are enough. The title of a dialog has the 16 that the kit gives it. The smallest text anywhere has 12, and only where a line repeats many times, as in a log.
- Three weights: 400, 500 for the label of a field in a dense form, 600 for titles, headings and what is chosen.
- A heading differs by weight and by the space above it. It isn't larger, colored or uppercase.
- **Monospace says "type it exactly".** Times, durations, sizes and counts are no code and take the normal font.
- Digits are tabular where they stand below each other or change while somebody looks.
- A line of reading text is at most 680 wide, about 90 letters.
- Long names end in dots and show the whole text on hover. If the end is what tells two names apart, as in "Season 1 Disc 2", the text wraps instead.

### Sizes grow with the system

All sizes above are at the system's usual text size. In the code they are rems: one rem is 16, and the theme's `font.size` is 16 times the text size set in the accessibility settings of Windows. So write `size(14.)` or the kit's `gap_2()`, and use pixels only for what holds no text: lines, corners, a logo.

The size is read when the app starts. Whoever changes it starts the app anew, as with most apps. The test for the smallest window also runs at 150 %.

## Space

One scale, in steps of four:

| Step | Kit | For |
|---|---|---|
| 4 | `gap_1` | a text and what says more about it |
| 8 | `gap_2` | buttons beside each other, a sign and its sentence, a heading and its content |
| 12 | `gap_3` | above and below a row |
| 16 | `gap_4` | parts of a page, the sides of a card |
| 24 | `gap_6` | around a page, sections of a page |
| 32 | `gap_8` | between things that have nothing to do with each other |

- What belongs together is closer than what doesn't. The space inside a group is smaller than the space around it.
- The space around a page is 24 on all sides, on every page.
- If two things need a line between them, first try more space.

## Corners

| Radius | For | In the theme |
|---|---|---|
| 4 | small things inside of others: a checkbox, a skeleton, a small picture | `ROUND_SMALL` |
| 6 | what can be clicked: buttons, fields, rows, segments | `radius` |
| 10 | what holds something: cards, the corner of the sheet, the area for files, covers | `radius.lg` |
| 14 | what floats above the page: notes, bars, large dialogs | `ROUND_FLOATING` |
| full | what is round: dots, avatars, switches, progress | |

**Corners inside of corners are concentric.** The inner radius is the outer one minus the space between them. The scale is made for that: a card (10) with 4 around its buttons fits buttons of 6. A note (14) with 8 around its button fits one of 6. If the space is as large as the outer radius or larger, the inner thing keeps the radius of its role.

## Lines

- Every line is 1 pixel wide.
- Cards have a line all around. Rows have one between them, none above the first and none below the last.
- The bar of a job has a line above it. So has any other bar that content scrolls under.
- A field and an outlined button have the strong line. Dashed means "something can be dropped here" and nothing else.

## Shadows

What lies on the page has none. There is one shadow, for what floats above the page without darkening it: menus, tooltips, notes and the bar for what is chosen. A dialog darkens the page behind it (black at 35 % in light, 50 % in dark) and needs none.

## Aligning

- Text aligns with text. A row that is padded because it lights up under the pointer reaches out by its padding, so that its words stand under the heading. It reaches out by 8 at most.
- A sign beside a paragraph stands on its first line, not on the middle of the block.
- Center what looks centered. A play triangle sits a little right of the middle of its circle, and a button with an icon has a little less space on the icon's side. Each such correction has a comment that says what it corrects.
