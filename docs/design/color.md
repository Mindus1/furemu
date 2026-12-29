# Color

The app is neutral and has one accent, the color of its icon. States have a color of their own, always together with a sign. All colors are in one file, [`themes/hinagata.json`](../../starter/themes/hinagata.json) in the starter, for light and dark. The code never contains one.

## Surfaces

In dark, a surface gets lighter the higher it lies. In light, height is a line or a shadow.

| Surface | Light | Dark | For | Name in the theme |
|---|---|---|---|---|
| Page | `#FBFBFC` | `#17181B` | the sheet | `background` |
| Frame | `#F4F5F7` | `#1C1D21` | title bar and sidebar | `title_bar.background`, `sidebar.background` |
| Card | `#FFFFFF` | `#1F2125` | cards, groups, lists | `group_box.background` |
| Floating | `#FFFFFF` | `#272A30` | menus, tooltips, dialogs, notes | `popover.background` |
| Muted | `#F0F1F4` | `#22242A` | a box that wants a little attention, the track of a segmented choice | `muted.background` |
| Button | `#ECEEF2` | `#272A30` | a button that isn't the main one | `secondary.background` |
| … under the pointer | `#E2E5EB` | `#30333B` | | `secondary.hover.background` |
| … pressed | `#D7DBE3` | `#393D46` | | `secondary.active.background` |

The frame has no line between title bar and sidebar: their `border` has the color of the frame. The only line is the edge of the sheet.

## Lines and text

| | Light | Dark | For | Name in the theme |
|---|---|---|---|---|
| Line | `#E0E2E7` | `#2D3036` | between rows, around cards, the edge of the sheet | `border` |
| Strong line | `#C6CAD2` | `#41454E` | fields, outlined buttons, the dashed area for files | `input.border` |
| Text | `#1A1C20` | `#E8E9EC` | everything that is read | `foreground` |
| Quiet text | `#5A606B` | `#9DA3AF` | what says more about something else, counts, hints | `muted.foreground` |

There are two colors of text and no third. Text never gets paler by opacity, because it then falls below the contrast on some surface. Only a disabled control as a whole is dimmed.

## States

| State | Light | Dark | Sign (Lucide) | Name in the theme |
|---|---|---|---|---|
| Good | `#1E7A46` | `#6CCB93` | `circle-check` | `success.background` |
| Warning | `#8F5A00` | `#E5B25A` | `triangle-alert` | `warning.background` |
| Bad | `#B3261E` | `#F2938C` | `circle-x` | `danger.background` |
| Neutral | quiet text | quiet text | none | `muted.foreground` |

- A state is a sentence with its sign in front, in the color of the state. The color is never the only sign.
- Good means that something ended well. A page where everything is fine is neutral; it doesn't glow green.
- Red also belongs to what takes something away, see [components](components.md#buttons).

## The accent

The accent has six uses: the main button, the ring of the focus, what is chosen, progress, links, and the edge of the area that files are held over. Everything else stays neutral, including icons, headings and what is under the pointer. Only the rows of the kit's sidebar take a paler tint there.

It comes from one color, the ground of the icon. A script works out the rest:

```sh
python tools/accent.py '#17876A'                    # shows what comes out
python tools/accent.py '#17876A' path/to/theme.json # writes it into a theme
```

| Derived color | Light | Dark | Name in the theme |
|---|---|---|---|
| Line | the icon's color, darker until it has 4.5:1 | light and a little calmer | `ring`, `link`, `drag.border` |
| Main button | the same, with white words | the same, with very dark words | `primary.*` |
| Behind what is chosen | a very pale tint | a very dark tint | `accent.background`, `sidebar.accent.background` |
| Selected text | the line at 30 % | the line at 30 % | `selection.background` |
| Progress | like the main button | like the main button | `progress.bar.background`, `slider.background` |

The kit has one color, `accent`, for what is chosen and for what is under the pointer in menus and on quiet buttons. So that nobody takes one for the other, `load_theme` gives it the neutral color of a button under the pointer. What is chosen takes its tint from `sidebar_accent`: `chosen_ground` in `parts.rs`.

A pale icon such as orange or yellow would turn brown if it had to carry white words. It therefore stays as it is on buttons and gets dark words, in light and dark. Its lines are darker all the same, because a ring has to be seen on white.

Under the pointer a filled button moves away from the color of its words, so it can be read at least as well.

### Which accents are taken

Two apps shouldn't be mixed up in the taskbar, so a new one keeps a distance of about 30° in hue from the others.

| App | Icon | Hue |
|---|---|---|
| an app that isn't public | `#EF8A3C` orange | 55° |
| another one | `#17876A` green | 170° |
| Cartlift | `#2857C9` blue | 264° |
| Tapedeck | `#7C3AED` violet | 293° |

These are free, and each makes a readable theme in light and dark:

| Icon | Hue | Icon | Hue |
|---|---|---|---|
| `#E2B93B` yellow | 90° | `#0F7C8F` teal (the starter's) | 214° |
| `#6B7F1E` olive | 121° | `#8E3B8E` plum | 328° |
| `#7FB53C` lime | 130° | `#B83280` magenta | 349° |

Hues from about 10° to 45° are too close to the red of what takes something away, so no app is red.

## Contrast

| What | At least | Why |
|---|---|---|
| Text on its surface | 4.5:1 | WCAG 2.1 AA, 1.4.3 |
| Ring, signs, edges that carry a state | 3:1 | WCAG 2.1 AA, 1.4.11 |
| Disabled controls | none | exempt, but they say why they are disabled |

The neutral colors keep a good distance from that. The lowest and the highest value over all five surfaces, with the starter's accent:

| | Light | Dark |
|---|---|---|
| Text | 14.7 to 17.1 | 10.6 to 14.6 |
| Quiet text | 5.4 to 6.3 | 5.1 to 7.0 |
| Good | 4.6 to 5.3 | 6.5 to 9.0 |
| Warning | 5.0 to 5.8 | 6.7 to 9.2 |
| Bad | 5.6 to 6.5 | 5.7 to 7.9 |

A test holds that up: `everything_can_be_read_in_light_and_dark` in the starter's [`parts.rs`](../../starter/src/window/parts.rs) reads every pair from the theme as the kit does. A new color, or an old one on a new surface, gets a line in there.

## Colors of content

- Covers, photos and video frames are shown as they are. A picture that stands alone on a page gets a thin edge, so a dark one doesn't run into a dark page.
- A chart that a page is about is drawn in the accent. A second magnitude is neutral.
- Several series take Okabe and Ito's set, which people with any color vision can tell apart: `#E69F00`, `#56B4E9`, `#009E73`, `#D55E00`, `#0072B2`, `#CC79A7`. More than six series need another chart.
- An amount over an area, such as a heat map, takes viridis.
- What a chart shows is also there as numbers in text.
