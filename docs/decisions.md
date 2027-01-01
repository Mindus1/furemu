# Decisions

Furēmu was put together in December 2026 from what four apps do: [Cartlift](https://github.com/ferrichrome/cartlift), [Tapedeck](https://github.com/ferrichrome/tapedeck) and two desktop apps that aren't public. This page says what came from where, and how it was decided where they differ.

## Where things come from

| From | What |
|---|---|
| **Cartlift** | the neutral colors, notes with a sign, the bar of a job, packages for each system and how they are checked, updates that install themselves |
| **Tapedeck** | versions from titles, one branch, Release Please, the check for AI credits, dependency updates that wait a week, concentric corners, rules for loading and focus, the way an accent is worked out |
| **The other two** | the frame with a sheet, the head of a page, the scale of corners, sizes that grow with the system's text size, the states of slow work, the sentence with "Undo", the tests for contrast and for what is cut off, `check.sh` |

## Where they differed

| Question | What there was | Furēmu | Because |
|---|---|---|---|
| Branches | `dev` and `main`, or only `main` | only `main` | versions from titles need one history, and nothing has to be merged twice |
| Changelog | by hand, or from the titles | from the titles, with a summary by hand on top of the release | nobody forgets it, and the titles get better |
| Commits on a branch | each one checked, or only the title of the pull request | only the title | they are squashed away |
| Betas | a channel of their own, or none | none | they cost a channel, a feed and versions with a suffix |
| Neutral colors | two sets | Cartlift's | most apps had it already |
| Line between frame and page | straight, also under the title bar, or a sheet with a round corner | the sheet | the newer apps have it, and it gives the design its name |
| Behind what is chosen | gray, or a tint of the accent | the tint | it can be told from what is only under the pointer |
| Width of the sidebar | 200 or 240 | 240 | room for a name with a count |
| Corners | 6 and 10, or 4, 7, 10 and 14 | 4, 6, 10, 14 | with spaces of 4 and 8 they are concentric |
| Sign of a warning | a circle or a triangle | the triangle | it differs in shape from the one for bad |
| First theme | dark, or like the system | like the system | whoever uses the app has decided that already |
| Sentence after an action | lower right, by the kit, or lower middle, by the app | lower middle | it is where one looks, and the kit's flies in from afar |
| Head of a page | none, on some pages, or on all | on all | nothing jumps between pages |
| Spelling | British or American | American | most texts had it |
| Coverage | 85 % or 95 % | 85 %, and 95 % where the only copy of something is at stake | the last ten percent cost the most |

## New here

These rules come from no app. They follow from the others, and the first app that needs one tries it out:

- an app with a single page has no sidebar and no round corner ([layout](design/layout.md#the-frame));
- the free accents, and the distance of 30° between two apps ([color](design/color.md#which-accents-are-taken));
- the frame and the sheet in a web app ([platforms](design/platforms.md#the-web));
- the menu that repeats what "⋯" has, and Delete for what is chosen ([behavior](design/behavior.md#keyboard));
- releases of a desktop app with Release Please. The parts are proven, Tapedeck's versions and Cartlift's packages, and `release.yml` in the starter joins them.

## Handbook and starter instead of a shared library

The shared pieces could be a crate that all apps use. For now they are code that is copied into each app, about 300 lines in `parts.rs` and `note.rs`:

- A crate has to stay compatible with all apps at once, and `gpui-kit` still changes a lot. One update would have to fit all of them on the same day.
- Each app has had to bend a piece or two. In a copy that is a line; in a crate it is an option.

What speaks for a crate: with copies, a fix has to be made in each app. Once three apps use the starter's `parts.rs` nearly unchanged, that is the time to make one.

## At `ferrichrome`, no longer at a personal account

Furēmu moved to the organization `ferrichrome` in January 2027. Links, commands and IDs name the owner, so all of them changed. GitHub leads from the old address to the new one only until the old account has a repository of that name again, so nothing relies on that.

The check of an app fails until its links lead to the new address. An app that is out already keeps its AppId. If that has to change, its setup [takes over the old entry](engineering/packaging.md#windows).

## Moving an older app to this

An app follows when it is being worked on anyway.

- **From `dev` and `main` to `main` alone:** release what is on `dev`, merge it into `main`, set the version in `manifest.json` to the one just released, add the workflows and the ruleset, delete `dev`.
- **The look:** the theme first, because it changes the most with the least. Then the frame and the sheet, then the head of each page, then the pieces in `parts.rs`.
- **A page at a time.** After each one the app works and could be released.
