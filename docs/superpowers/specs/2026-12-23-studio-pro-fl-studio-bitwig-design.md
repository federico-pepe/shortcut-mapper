# Fender Studio Pro, FL Studio and Bitwig presets: design

Date: 2026-12-23. The owner asked for these three DAWs in this order and named the source of each one.
None of them is installed on the machine where the presets were built, so no key was tried in the real app.

## Sources

| DAW | Source | Rows | Keys in the preset | Keys that work now |
| --- | --- | --- | --- | --- |
| Fender Studio Pro 8 (before: PreSonus Studio One) | Fender's Key Command Sheet (PDF), corrected with the online manual 8.2 | 187 | 181 | 181 |
| FL Studio | The page "Keyboard & Mouse Shortcuts" of Image-Line's online manual. It names no version. | 406, of which 57 are mouse actions or single modifier keys | 269 | 147 |
| Bitwig Studio 5.3 | The User Guide (PDF) and Bitwig's release notes 2.3 to 6.0 | 65 | 72 | 63 |

The other keys belong to one window of the DAW. They are stored with a `context` and are not used, because the tool cannot tell which window is open.

All three presets set `shift_fallback` to `false`, as Cubase does: we do not know that an added Shift is harmless there.

## Fender Studio Pro

- Where the sheet and the online manual differ, the manual wins. The keys are in the `MANUAL` table of `tools/studio-pro/make_source.py`.
- Four rows have an unclear Mac modifier in the manual and are left out.
- Next and Previous Perspective are left out: the sheet's rule gives Cmd+Tab, which macOS uses to switch apps.

## FL Studio

- `Ctrl/Cmd` is Command and `Alt/Opt` is Option. The page says that Insert is fn+Return on a Mac. An app sees that as Enter on the keypad (`numenter`).
- A function that the Playlist and another window share is one action. A function of only the Mixer, Channel Rack, Piano roll, Browser or Event Editor has a `context`.
- Cmd+Z switches between undo and redo of the last edit, so a second press is a redo. `edit.undo` uses Cmd+Option+Z, which goes back step by step.
- Escape closes a window. It is `window.close_dialog` and not `window.close_window`, so it never closes a project window in another DAW.
- Start/Pause (Cmd+Space) is left out, because macOS opens Spotlight with it.
- When "Typing keyboard to piano keyboard" is on in FL Studio, single letters play notes and are not shortcuts.

## Bitwig Studio

- The guide has no table of keys. A person read it and wrote the rows in `tools/bitwig/make_source.py`. The script makes sure that each quote is on the page that the row names, and it reads the key from the quote.
- Bitwig 6 is newer than the guide. Six keys come from the 6.0 release notes and may do nothing in version 5. In version 6, `A` turns the automation mode on and off.
- Alt+A is left out, because the guide gives it to two functions.
- Escape (Unselect all) is left out, because Escape must stay Escape: it also closes dialogs.
- Group is `device.group`, the action behind Live's Cmd+G. The keys for `clip.group` in Reaper, Cubase, Studio Pro and FL Studio do not reach it.

### Keys without an official source

The guide and the release notes do not give these Mac keys: Undo, Redo, Save, Save As, New, Open, Close, Settings and Quit. Without them, the app would swallow Cmd+Z and Cmd+S in Bitwig for everybody who uses another DAW's keys. So they are in `extra_keys` in `data/coverage/daws.json`, and each note says where the key comes from. FL Studio has one such key: Quit. A person with each DAW must check these first.

We found two public lists that agree on more Bitwig keys, for example Q for Quantize and Cmd+B for Bounce in Place. They are not official, so they are not in the preset.

## App ids

`com.presonus.studioone2`, `com.image-line.flstudio` and `com.bitwig.studio` come from public app lists. If one is wrong, the app does nothing in that DAW.

## A bug found on the way

With Reaper's keys, Cmd+Shift+Tab was swallowed in the other DAWs. Cmd+Tab and Cmd+Shift+Tab always reach macOS now (`Chord::stays_with_the_daw`).
