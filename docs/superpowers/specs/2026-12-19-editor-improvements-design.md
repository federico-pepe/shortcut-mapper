# Editor improvements (beta feedback) — design

Status: approved by the user on 2026-12-19 (option A for item 1). Follows `2026-12-19-beta-app-design.md`.

## Why

First hands-on test of the beta app. The editor can show any DAW's native keys, but a tester cannot *start from* another DAW's keys after setup (an expert Reaper user wants Reaper's keys while working in Live), cannot get back to an original mapping after editing, sees many actions the shown DAW does not have, and the Activity tab has no times and no way to clear.

## Goals

1. **Key set picker.** A "Keys" dropdown next to "Show …": Ableton Live, Reaper, Logic Pro, Empty. Picking one makes the keys you press that DAW's own; the front DAW still receives its native shortcut.
2. **Automatic "My preset".** The first change turns the label into "My preset (based on X)". Picking a DAW reloads its original keys. If the map has changes, the page asks first, and the app saves the old file as `usermap.backup.json` (one backup, overwritten each time) so a misclick is recoverable by hand.
3. **Hide unavailable.** A checkbox hides actions the DAW chosen in "Show …" does not have. The filter is in the Rust catalogue; the page only sends the flag. It is kept while the app runs (not saved to disk).
4. **Activity log.** Every line has a local timestamp `YYYY-MM-DD HH:MM:SS`, in the page and in `activity.log`. A "Clear all" button empties the list and the file.

## Non-goals

- Several named user presets, or switching back to "My preset" from the dropdown (option B was declined; the backup file is the safety net).
- Saving the checkbox between runs.
- Changing `on_unavailable`, `pass_keys` or `swallow_keys` when a preset is loaded: they are settings, not keys, and stay.

## Approaches

A (chosen): loading a preset replaces the overrides after a confirm, with a backup file. B: a "My preset" entry in the dropdown — friendlier, two key sets to store and validate. C: replace with only a confirm — loses data on a misclick.

## Design

- `Edit::LoadPreset { base }` sets `base` and removes `overrides`. Everything else in the file stays. Validation is the existing `Profile::build` check.
- `AppCore` command `load_preset {base}`: refuse an unknown base; copy the current file to `usermap.backup.json` (atomic) when it has overrides; apply the edit; reload the engine. `state` gains `customized` (true when the map has any override or unbound action).
- `catalogue` takes `hide_unavailable` (default false) and drops rows whose native is `Unavailable` for the shown DAW.
- `ActivityLog` stamps with local time (`chrono`, `clock` feature only); `clear()` empties the list and truncates the file; `AppCore` command `activity_clear`.
- Page: dropdown + label, confirm dialog in the page (no `confirm()`), checkbox, Clear button. No rules in the page.
