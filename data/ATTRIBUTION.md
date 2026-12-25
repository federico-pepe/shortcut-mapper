# Where the shortcut data comes from

This page lists the source of every shortcut table in `data/`, so a reader can check a value against the original. The code and our own files are MIT licensed (see `../LICENSE` and `../NOTICE`). The names and keys of the programs described here belong to their owners.

| Program | Source | Taken | Where it lives in this repository |
| --- | --- | --- | --- |
| Ableton Live 12 | Ableton, Live 12 manual, "Live Keyboard Shortcuts" (https://www.ableton.com/en/live-manual/12/live-keyboard-shortcuts/), Mac column | 2026-12-18 | `sources/live-12-mac.json` (292 rows) |
| Reaper 7.86 | The action list of an installed copy (Reaper 7.86, macOS), read with `tools/reaper/dump_actions.lua`. Not copied from a document. | 2026-12-18 | `sources/reaper-7-86-main.json` (4,389 rows) |
| Logic Pro | Apple, Logic Pro User Guide, key command tables (https://support.apple.com/en-gb/guide/logicpro) | 2026-12-18 | `sources/logic-pro-mac.json` (847 rows) |
| Pro Tools 2025.6 | Avid, Pro Tools Shortcuts Guide 2025.6, Mac column (PDF from Avid's website). Checked against the older shortcuts guide (2018) inside the Pro Tools First app: 320 of 322 comparable rows match. | 2026-12-22 | `sources/pro-tools-2025.6-mac.json` (605 rows) |
| Cubase Pro 16 | Steinberg, Cubase Pro 16 Operation Manual (16.0.0, 2026-11-04), "Default Key Commands", pages 1510 to 1523 (PDF from https://www.steinberg.help). The Zoom table was compared with the web version of the manual. | 2026-12-23 | `sources/cubase-16-mac.json` (257 rows) |
| Fender Studio Pro 8 | Fender, Studio Pro 8 Key Command Sheet (PDF from https://www.fmicassets.com), corrected with the online manual 8.2 (https://fenderstudiopromanual.fender.com) | 2026-12-23 | `sources/studio-pro-8-mac.json` (187 rows) |
| FL Studio | Image-Line, FL Studio online manual, "Keyboard & Mouse Shortcuts" (https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/basics_shortcuts.htm) | 2026-12-23 | `sources/fl-studio-mac.json` (406 rows) |
| Bitwig Studio 6.1.10 | The page Dashboard > Settings > Shortcuts of an installed copy (macOS), "Default keyboard mappings", read from the screen. Not copied from a document. | 2026-12-23 | `sources/bitwig-6-mac.json` (283 rows) |
| Reason 14 | Reason Studios, Reason 14 Operation Manual, "Key Commands" (https://docs.reasonstudios.com/reason14/key-commands), Mac keys | 2026-12-25 | `sources/reason-14-mac.json` (241 rows) |

## What we made ourselves

- `coverage/`: our decisions that match a row in a source to an action ID.
- `actions.json` and `common_actions.json`: our program-neutral list of actions and their IDs.
- `presets/`: the shortcut set for each program, generated from the sources and the decisions.
- `export/`: the tables the exporters use.

## What we did not check

Logic Pro, Cubase, Fender Studio Pro, FL Studio and Reason are not installed on the machine where this was built, so their keys come only from the documents above. The Pro Tools keys come from Avid's guide. We read the menu bar of Pro Tools First 21.6 through Accessibility (2026-12-22): 56 menu items have a key, and the preset matches 48. The 8 others are explained in the README. Keys outside the menus (editing, navigation) are not checked in the app. Bitwig's keys were read from its Shortcuts page, and 14 common Live keys were tried in the app. Live's keys come from the manual and were checked in the real app only for the actions we tried. Keys can change between versions of a program.

## Trademarks

Ableton, Live, Reaper, Cockos, Logic Pro, Pro Tools, Avid, Cubase, Nuendo, Steinberg, Fender, Fender Studio Pro, PreSonus, Studio One, FL Studio, Image-Line, Bitwig, Bitwig Studio, Reason, Reason Studios and Apple are trademarks of their owners. This project is not affiliated with or endorsed by them. See `../NOTICE`.

## Requests

If you own one of these programs or its documentation and want a notice changed or data removed, open an issue in this repository.
