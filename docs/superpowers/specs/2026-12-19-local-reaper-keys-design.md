# Your own Reaper keys — design

Status: approved by the user on 2026-12-19 (option A: fill gaps only).

## Why

Reaper ships with no default key for about 18 functions that Live and Logic do have on a key (the metronome toggle is one). The user bound `O` to it in their own Reaper (`~/Library/Application Support/REAPER/reaper-kb.ini`, `KEY 0 79 40364 0`). The Reaper preset only knows Reaper's defaults, so the action is `unsupported`: pressing Live's `O` in Reaper is swallowed with a notice.

## Goals

- When the Reaper preset has no key for an action but Reaper has a command for it and the tester bound a key to that command, the tool sends the tester's key.
- The editor shows that key under the action with "(your own Reaper key)".
- Changes to the file are noticed within a few seconds, without restarting the app.

## Non-goals (decided)

- **Option A only:** a key the tester rebound over a Reaper default is not used (the preset's default still wins). Option B (your keys win everywhere) was declined for now.
- Scripts, custom actions, other sections than Main, mouse and MIDI bindings.
- Live and Logic local keymaps.
- Using these keys as the *user's* keys when Reaper is the base: only the output side (the DAW in front) is filled, so a local key can never create a conflict in the user's own map.

## Design

- `mapper-core::reaper_keymap`: `parse_keymap(text) -> BTreeMap<u32, Chord>` reads `KEY <mods> <code> <command> 0` lines (Main section only; first line per command wins), the exact inverse of `reaper_key`. Lines it cannot decode are skipped.
- `local_keys(commands, parsed) -> BTreeMap<ActionId, Chord>` joins it with the bundled command table. `overlay_gaps(preset, local) -> Preset` turns `Unsupported` entries into `Keys` for those actions only; menu fallbacks and keys are never replaced. Built-in presets are untouched (CLAUDE.md rule 1).
- `mapper-cli`: `LocalKeys = HashMap<daw id, BTreeMap<ActionId, Chord>>`; `reaper_keymap_path()` (env `SHORTCUT_MAPPER_REAPER_KB`; none when `SHORTCUT_MAPPER_HOME` is set, so tests never read the real file); `read_local_keys(path)`. `build_profiles` applies the overlay to each *target* preset only. `AppCore` re-reads the file when its modification time changes (checked by a 5-second timer in the tray) and sends new profiles to the engine. The catalogue marks such native keys `local: true`.
- Privacy: the file is read only on this machine; its contents are never logged, sent or put in diagnostics.
