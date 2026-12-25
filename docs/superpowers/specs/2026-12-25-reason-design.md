# Reason 14 preset: design

Date: 2026-12-25. The owner cannot install Reason and named the source: the Key Commands chapter of the Reason 14 Operation Manual (https://docs.reasonstudios.com/reason14/key-commands).

## Result

The chapter has 241 rows. 64 are mouse actions and 2 are for Windows only. Of the other 175, each has a decision. The preset has 124 keys. 110 work now, and 14 have a `context` and are not used. 71 of the working keys share an action with Live, Reaper, Logic, Pro Tools, Cubase or Studio Pro.

## Decisions

- A cell has the Mac keys left of the slash and the Windows keys right of it. `tools/reason/make_source.py` keeps the Mac keys.
- When a function has a key on the keypad and one on the main keyboard, the preset uses the main one, so a Mac without a keypad can press it. Play without stop, Go to start, Rewind, Fast Forward, the bar steps and the tempo steps exist only on the keypad.
- Zoom uses `H` and `G`, not Cmd and `+`, because `+` needs Shift on many layouts.
- The Shift fallback is off, as for the other DAWs that we cannot test.
- Cmd+E is Create Effect. The manual also gives it to the Edit Area in the sequencer. The Edit Area uses F8, which works everywhere.
- Cmd+W closes a detached window, or the song when the sequencer's window is in front. It is `window.close_window`.
- Delete Devices and Tracks is `clip.delete`: the sequencer chapter gives the same keys for clips. Cmd+Backspace deletes tracks without a warning, and it is `track.delete`, as in Logic.
- The page gives the up arrow for moving the loop left and the down arrow for right. We follow the page. A tester must check it.
- The Rack is matched with Live's Device View, and the Device Palette with the list of effects of other DAWs. Both have a doubt note.
- Left out: arrow keys that only move a selection, the buttons of the save dialog, the On-screen Piano Keys, Help (Cmd+?) and All Notes Off (!), because `?` and `!` have no key name that is the same on every layout.
- Keys of pattern devices (Redrum, Matrix, RPG-8) and of Audio Edit Mode have a `context`.

## App id

`se.propellerheads.reason` is the id that doesitarm.com lists for Reason 12. It is not checked for Reason 14. If it is wrong, the app does nothing in Reason.
