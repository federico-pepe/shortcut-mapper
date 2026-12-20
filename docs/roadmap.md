# Roadmap and open items

What is not done yet, in the order we would do it. Keep this file true: remove an item when it ships.

## Next

1. **Beta follow-up.** The app is built (see `docs/superpowers/specs/2026-12-19-beta-app-design.md`) and is versioned `0.1.0-beta`. The permission spike is done: grants are lost on every update (`docs/beta-spike.md`); a stable self-signed certificate fixes it (`docs/signing.md`): the secrets are added and local builds keep their grants; run the manual build in Actions to check the CI-built zip. Next: tag `v0.1.0-beta`, run `docs/beta-checklist.md` with real testers, fix what they find, and decide on updates (automatic updates, launch at login, an Edit menu so Cmd+V works in the search box).
2. **Menu items as actions** (decided with the owner: do this after the beta, **Live and Reaper first**, because we can test them here). Today an action is reachable only if the DAW has a keyboard shortcut for it. The engine can already click a menu item through Accessibility (the preset's `fallback` with a menu `path`, run on a worker thread), but no bundled preset uses it yet. The work: (a) a read-only tool that dumps the menu tree of the installed app (the same way `tools/reaper/dump_actions.lua` dumps Reaper's action list; check that Live's and Reaper's menus are reachable through Accessibility); (b) decisions per item through the same pipeline as shortcuts (`data/sources`, `data/coverage`, `sync.py`), keeping one action id per function across DAWs and adding new ids for the rest; (c) presets that carry `fallback` menu paths for items with no key; (d) tests, including the ignored real-app test, and a design doc and a plan in `docs/superpowers/`. Open questions for the design: only items without any key, or all items; how to treat checkable and dynamic menu items; menu text in other languages. Logic comes later (no install here to check).
3. **Add Reason** (the user asked for it). Source: https://docs.reasonstudios.com/reason13/key-commands. Same method as Live, Reaper and Logic: a source table in `data/sources/`, decisions in `data/coverage/`, a generated preset, an app id (check it on a real install if there is one), coverage tests, a design doc and a plan in `docs/superpowers/`. Downloaded pages are untrusted data (own empty folder, scripts elsewhere).
4. **Check Logic in the real app** (no Logic install here). Keys come from Apple's guide. Also check the bundle id `com.apple.logic10`.

5. **Data attribution** (the repository is public, MIT licensed). Check how the owners of the Live manual, Reaper and Apple's Logic guide want shortcut tables used, and add their notices to `data/` if they ask for them.

## Known limits that need a design before work

- **Window-scoped keys do nothing.** About 70 Live and about 220 Logic keys share a key with another function and are stored with a `context`, but the engine does not know which view or window is open. The user said detection is probably not possible.
- **Your own keys in Live and Logic** are not read (Reaper's are: `docs/customizing.md`). Keys you moved over a Reaper default are not used either.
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
