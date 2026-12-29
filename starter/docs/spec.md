# Hinagata: what it is and does

Hinagata is a desktop app for Windows and Linux that counts the lines of files.

This document says what the app does. Names, structure, wording and algorithms are up to whoever builds it.

## Files

- The user drops files on the window or chooses them. The same file is on the list once.
- Taking files off the list happens at once and can be undone for a few seconds.

## Counting

- One job runs at a time, in the background, and can be cancelled at any moment. It tells how far it is.
- A line ends with a line break. The last one counts without it, too. An empty file has none.
- A file that can't be read says why, and the others are counted all the same.
- Files are only read.

## Settings

Language, appearance (like the system, light, dark) and motion (like the system, on, off). A change counts at once.
