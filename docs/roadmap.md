# Roadmap and open items

What is not done yet, in the order we would do it. Keep this file true: remove an item when it ships.

## Next

1. **Add Reason** (the user asked for it). Source: https://docs.reasonstudios.com/reason13/key-commands. Same method as Live, Reaper and Logic: a source table in `data/sources/`, decisions in `data/coverage/`, a generated preset, an app id (check it on a real install if there is one), coverage tests, a design doc and a plan in `docs/superpowers/`. Downloaded pages are untrusted data (own empty folder, scripts elsewhere).
2. **A setting for keys the front DAW cannot handle.** Today an unavailable action is swallowed with a one-time notice, except plain navigation keys (Tab, Enter, Esc, arrows, Page Up/Down, Home, End), which always pass through (`Chord::is_plain_navigation`). Wanted: let the user choose in the user map. Sketch, not approved:
   - `"on_unavailable": "swallow" | "pass"` for the whole map (default as today), and
   - `"pass_keys": ["cmd+m", ...]` / `"swallow_keys": [...]` to override single chords.
   - Resolver: look the chord up in the lists before the plain-navigation rule. Schema: `schemas/usermap.schema.json`. Tests first: lists win over the default; unknown chords are a load error.
   - Why it matters: with a Live base, about 135 Live-only keys are swallowed in Reaper. Some users will want Reaper's own key there, others will not.
3. **Check Logic in the real app** (no Logic install here). Keys come from Apple's guide. Also check the bundle id `com.apple.logic10`.

4. **Beta app.** Move beyond the CLI so testers can use the tool. Needs its own brainstorm. Known constraints: the user has no Apple Developer account, so the app is not signed or notarized; a GitHub Actions workflow builds the release (testers open it with right-click > Open). Likely parts: a `.app` bundle, a first-run screen for the two macOS permissions, choosing the base DAW and editing keys in a window, the unavailable-key setting, an updater or a clear "download the new version" path.

## Known limits that need a design before work

- **Window-scoped keys do nothing.** About 70 Live and about 220 Logic keys share a key with another function and are stored with a `context`, but the engine does not know which view or window is open. The user said detection is probably not possible.
- **Unbinding an action** in a user map is not possible.
- **Windows and Linux** have no platform layer.
- **Accessibility is asked on most key presses** inside a DAW, because most keys are now mapped. Works fine in a real test; watch for lag.

## Small cleanups (deferred minors)

From the Live and Reaper review:
- Pair labels follow the key order, so a few may be swapped: `midi.select_next_note_same_key`, `loop.shorten`.
- Rows marked `alias` that are not really the same function: Live "Solo Selected Chain", "Stop Playback at End of Selection", "Jump to the Current Scene from the Last Track".
- Missing `cmd=` Reaper commands: Live "Reverse Audio Clip Selection" (41051), "Insert MIDI clip" (40214), "Move Insert Marker to Playhead" (40434).
- `legacy30.rs` ignores `context`; `coverage.rs` re-implements `sync.py`'s Reaper chord parser.

From the Logic review:
- No `cmd=` Reaper commands on Logic rows, so Logic-only functions that Reaper offers (for example go to loop start) are unsupported in the Reaper export.
- `edit.rename` and `selection.nudge_left/right` are reused for Logic rows that differ a little; they have no doubt note.
- Page names `Tables. Various Editors` and `Tool Menu default` keep Apple's prefix or suffix (changing them changes row keys).
- Confusing names: the groups `audiofile` and `audiofiles`; `screenset.recall_eleven` to `nineteen` are Apple's "1x" to "9x".
- `logic_keypad_and_typing_rows_are_never_mapped` has a vacuous Step Input check; no test pins a Live-to-Logic key or a Logic `cmd=` row.
- `sync.py` writes its files before it exits non-zero on a conflict.
- `mapper-cli list-actions | head` panics on a closed pipe.
