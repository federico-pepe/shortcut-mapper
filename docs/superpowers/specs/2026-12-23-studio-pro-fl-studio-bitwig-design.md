# Fender Studio Pro, FL Studio and Bitwig presets: design

Date: 2026-12-23. The owner asked for these three DAWs in this order and named the source of each one.
Bitwig was installed later the same day, and its preset was made again from the app. Studio Pro and FL Studio are not installed, so none of their keys was tried in the real app.

## Sources

| DAW | Source | Rows | Keys in the preset | Keys that work now |
| --- | --- | --- | --- | --- |
| Fender Studio Pro 8 (before: PreSonus Studio One) | Fender's Key Command Sheet (PDF), corrected with the online manual 8.2 | 187 | 181 | 181 |
| FL Studio | The page "Keyboard & Mouse Shortcuts" of Image-Line's online manual. It names no version. | 406, of which 57 are mouse actions or single modifier keys | 269 | 147 |
| Bitwig Studio 6.1.10 | The Shortcuts page of the installed app, "Default keyboard mappings" | 283 | 185 | 147 |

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

- The first preset came from the 5.3 guide, which names only a few keys, and nine everyday keys had no official source. Then the owner installed Bitwig Studio 6.1.10, and the preset was made again from its own Shortcuts page. The nine keys were right.
- The page was read from the screen. Nothing was changed in Bitwig. `tools/bitwig/default-keys-6.1.10.txt` is the copy.
- With Live's keys, the owner tried 14 of them in the app on 2026-12-23 and all worked. They are: metronome, record, split, duplicate, quantize, new audio and instrument track, both grid steps, solo, mixer, undo, save and quit.
- Split needs a point in time. Click in the lower part of a clip, or press `2` and click, then press Cmd+E.
- Bitwig gives one key to several functions and picks one by the panel in focus. The function of the arranger or the whole window keeps the key. The others have a `context`.
- Keys that only move or extend a selection (arrows, Home, End, Enter, Tab) are left out, because their function depends on the selection.
- A "larger" beat grid is a finer one: the 5.3 guide says that 8 becomes 16. So `.` is `grid.narrow`.
- Cut, Paste and Duplicate Time use the actions behind the same functions in Live.
- Group is `device.group`, the action behind Live's Cmd+G. The keys for `clip.group` in Reaper, Cubase, Studio Pro and FL Studio do not reach it.
- Zoom In is Cmd and `+`, which needs Shift on a US layout. The Shift fallback is off, because Cmd+Shift and `+` is another function (zoom in vertically). So the app cannot send Zoom In on such a layout.
- FL Studio still has one key without an official source: Quit.

## App ids

`com.bitwig.studio` is checked on the installed app. `com.presonus.studioone2` and `com.image-line.flstudio` come from public app lists. If one is wrong, the app does nothing in that DAW.

## A bug found on the way

With Reaper's keys, Cmd+Shift+Tab was swallowed in the other DAWs. Cmd+Tab and Cmd+Shift+Tab always reach macOS now (`Chord::stays_with_the_daw`).
