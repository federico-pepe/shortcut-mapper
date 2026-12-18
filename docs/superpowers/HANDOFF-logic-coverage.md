# Handoff: Logic Pro coverage (paused 2026-12-18)

Branch `logic-coverage` (local only, **not pushed**, `main` is at the merged Live/Reaper work, PR #1). Plan: `docs/superpowers/plans/2026-12-18-logic-coverage.md`. Design: `docs/superpowers/specs/2026-12-18-logic-coverage-design.md`.

## Where it stands

| Step | State |
| --- | --- |
| Task 1: Logic source table (`data/sources/logic-pro-mac.json`, 847 rows) | done |
| Task 2: Logic in `decide.py` / `sync.py`; legacy 28 keys decided and pinned (`tests/legacy_logic.rs`) | done |
| Batch 3: Global, Control Surfaces, Various Windows, Audio File windows (203 rows) | done, committed |
| Batch 4: Tracks, editor tables, time ruler, automation, Live Loops, Mixer (230 rows) | done, committed |
| **Batch 5: MIDI Environment 22, Piano Roll 3, Score Editor 46, Event Editor 7, Step Editor 7, Step Sequencer 86, Project Audio 15, Audio File Editor 41, Smart Tempo Editor 15 = 242 rows** | **open** |
| **Batch 6: Library 5, Sampler 19, Step Input Keyboard 42, Smart Controls 1, Tool Menu 24 = 91 rows** | **open** |
| Task 7: all-pairs cross-DAW tests, `report.py` for Logic, docs, test count in `CLAUDE.md` | open |
| Final whole-branch review (one fresh reviewer, most capable model), fix pass | open |
| Merge: the user decides (push, PR, merge) | open |

461 rows are decided, 32 of them view-scoped. The test `every_logic_row_is_decided` fails on purpose until batches 5 and 6 are done (333 rows). `cargo test --workspace`: 127 passed, 1 failed (that test), 1 ignored. Do not merge the branch while it fails.

## How to resume

1. `git checkout logic-coverage`; `. "$HOME/.cargo/env"`; read this file and the plan.
2. The Apple pages are saved in `/private/tmp/claude-502/s/486566949007/scratchpad/logic-html/` (untrusted data). If that folder is gone, fetch them again into a new empty folder, then rebuild only to check nothing changed:
   `for id in <PAGES in tools/logic/make_source.py>; do curl -sL -A "Mozilla/5.0" -o $id.html "https://support.apple.com/en-gb/guide/logicpro/$id/mac"; done`
   You do **not** need the pages to decide rows: the source file `data/sources/logic-pro-mac.json` is committed.
3. List undecided rows: rows of the source with `kind == "keys"` that are not in `data/coverage/logic.json` (the failing test prints the first eight).
4. Record decisions by function name: `python3 -I tools/logic/resolve_lines.py "Page A;Page B" < lines | python3 -I tools/coverage/decide.py logic`. Put `doubt=` last on a line (it takes the rest).
5. `python3 -I tools/coverage/sync.py --final | python3 -I tools/logic/autoscope.py`, then run sync again (it scopes conflicts by page order), then `cargo test --workspace`.
6. After each batch check that Live and Reaper are unchanged: compare `actions` of `data/presets/{ableton-live,reaper}/macos.json` and `data/export/reaper_actions.json` against `git show main:<file>`; only added `unsupported` entries are allowed.
7. Commit each batch with explicit paths (`git add data tools ...`, never `-A`: see "Stray change" below).

## Conventions used so far

- Reuse an existing action ID only when function and scope are clearly the same (reused: `track.extend_to_next/previous`, `selection.nudge_left/right`, `clip.reverse`, `clip.split_at_time_selection`, `grid.toggle_snap`, `take.switch_to_next/previous`, `session.launch_clip/insert_scene/select_up/select_down`, `clip.toggle_mute`, `edit.rename`, `window.minimize`, `view.toggle_fullscreen`, `file.quit_app/save_as/export_midi/project_settings`, `options.show_preferences`, `browser.search`). A doubt means a new ID.
- New ID groups used: `window.open_*` (open a window) and `window.toggle_*` (show/hide) are separate actions; `screenset.recall_*`, `nudge.set_*`, `group.*`, `channel.*`, `punch.*`, `automation.*`, `mixer.*`, `liveloops` rows reuse `session.*`.
- Excluded: numeric-keypad rows (`𝍖`, and Apple's `Enter (⌅)`), rows with no key, typing keys (Step Input Keyboard letters without a modifier: decide them as `x typing key ...`).
- No `cmd=` (Reaper command) is recorded for Logic rows: Logic-only functions stay unsupported in the Reaper export. A later pass could add Reaper commands for obvious matches.
- Contexts are the page name in snake case (`main_window_tracks`, `mixer`, `live_loops_grid`, `various_windows`, ...). They are inactive at run time.

## Open items for the user

- **Stray change:** `examples/usermap-swap.json` shows as deleted in the working tree. Neither Claude nor any tool touched it, and nothing references it. It is not committed. Ask the user whether it was deleted on purpose; if not, `git checkout -- examples/usermap-swap.json`.
- **Reason** (next DAW after Logic): the user wants it added from https://docs.reasonstudios.com/reason13/key-commands. It needs its own design and plan (new preset, app id, source table, decisions), same method as Live, Reaper and Logic.
- Logic keys come from Apple's guide and are **not checked in the real app** (no Logic here); the bundle id `com.apple.logic10` is also unchecked.

## Deferred minors from the Live/Reaper review (merged in PR #1)

- Swapped pair labels: `midi.select_next_note_same_key` (Left is "previous"), `loop.shorten` (Cmd+Right lengthens).
- Rows marked `alias` that are not the same function: Live "Solo Selected Chain" -> `track.solo`, "Stop Playback at End of Selection" -> `transport.play_from_insert_marker`, "Jump to the Current Scene from the Last Track" -> `session.last_track`.
- Missing `cmd=` Reaper commands: Reverse Audio Clip Selection (41051), Insert MIDI clip (40214), Move Insert Marker to Playhead (40434).
- `legacy30.rs` ignores `context`; `coverage.rs` re-implements `sync.py`'s Reaper chord parser; no test checks that a decision's `ctx` reaches the preset (the Logic test `decided_logic_keys_match_the_preset` does for Logic).
- `report.py` has an unused variable (`reaper_cmd_only`).
- Known design limit: with base Live and Reaper in front, Live-only keys (arrows, Enter, Esc, ...) are swallowed with a notice, and Accessibility is queried on most mapped key presses. The user chose not to scope by view.

## Ruling log (Logic work so far)

- 27 Apple pages (not 28): the Global Commands page was counted twice. Source has 847 rows: 794 keys, 27 keypad, 26 none.
- `Enter (⌅)` is the keypad Enter and is excluded; `Return (↩)` is our `enter`.
- `sync.py` is shared by Live and Logic (`apply_rows`); presets are written sorted by action id; only brand-new actions get `unsupported` entries in the other DAWs.
- Conflicts are scoped mechanically by page order (legacy keys, then the earliest page, keep the global key).
