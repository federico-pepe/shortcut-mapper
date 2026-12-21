# Saved presets (design)

Phase 2 of `docs/roadmap.md` (share keymaps). Replaces the earlier idea of an import and export feature. Decisions by the owner on 2026-12-21: sharing is "put a `.json` file in the app's folder", no over-engineering; option 1 for where the active map lives; reuse the existing **Load Preset** drop-down, no new drop-down; the menu bar submenu is called **Preset**.

## Why

A tester wants to try different key setups on the same DAW and go back, without losing work. Today the app has one map, `usermap.json`. Loading a DAW's own keys replaces it and keeps one backup. Sharing a setup with a colleague is also awkward.

## Words

- DAW keys: the keys a DAW ships with (Live, Reaper, Logic) or Empty. They are built in and cannot be edited. They are what **Load Preset** offers today.
- Saved preset: a named copy of a user map. The tester makes it, and it lives in the config folder.
- Active map: `usermap.json`. It is what the engine runs (unchanged).

## Goals and non-goals

Goals:
- Save the current keys under a name, switch between saved presets, rename and delete them.
- Share a preset by copying its file. A colleague puts it in the `keymaps` folder and it shows in the list.
- Nothing a tester built is lost by switching.

Non-goals: an import or export dialog, cloud sync, merging two presets, presets that name more than one base DAW, a watcher that reloads `usermap.json` when another program changes it (the app is the only writer while it runs; `CLAUDE.md`).

## Approaches

1. Saved copies in `keymaps/`, with `usermap.json` staying the active map (chosen by the owner). Nothing breaks for the CLI or for beta testers who already have a `usermap.json`.
2. Store only the name of the active preset and drop `usermap.json`. Cleaner, but needs a migration and changes the CLI default. Rejected.

## Design

Files, in the config folder:
- `keymaps/<name>.json`: one saved preset, the same format as `usermap.json`. Its `name` field equals the preset name. `usermap.json` is always the active map.
- `settings.json` gets `active_preset`: the name of the saved preset the active map belongs to, or none.

Rules:
- Edits go to `usermap.json` as today (`AppCore::commit_usermap`: build, save, send). If a saved preset is active, the same JSON is also written to `keymaps/<active>.json`, so a saved preset always holds its latest keys. (Own call: this removes the "did I save?" question for testers.)
- Save as: writes the active map to `keymaps/<name>.json` and makes it active. A preset is saved only if its map builds (`build_profiles`).
- Switch: read `keymaps/<name>.json`, check it builds, then commit it to `usermap.json`, then set `active_preset`. A file that does not build (for example a colleague's file with a key conflict) is reported with the reason and nothing changes.
- Switching away from a map that is not saved (changed keys, no active preset) asks first, as today, and writes `usermap.backup.json`. Switching away from a saved preset never asks, because it was saved already.
- Load a DAW's keys (today's **Load Preset** items) works as today. It leaves no saved preset active, so it never overwrites a saved preset. The map then shows as "My preset (based on …)" once changed, as today.
- Rename and delete act on the file. Deleting the active preset keeps `usermap.json` as it is and clears `active_preset`.
- Names: letters, digits, spaces, `-`, `_`, up to 60 characters; no path characters. Two names that differ only in case count as the same. (Own call, to keep file names safe on macOS.)
- A file the tester drops into `keymaps/` appears in the list the next time the list is read. Files that are not valid user maps are listed as "(problem)" with the reason, and cannot be switched to.

The page (no rules in the page, `CLAUDE.md`): the **Load Preset** drop-down gets a group "My presets" above the DAW keys. The current choice shows the active preset's name, or "My preset (based on …)" as today. One extra item at the bottom, "Save current keys as…", opens an inline name field. Next to the drop-down, **Rename** and **Delete** show only while a saved preset is active.

The menu bar: a **Preset** submenu lists the saved presets with a check mark on the active one. Choosing one switches to it (the same command as the page). The tray polls the `keymaps` folder with the existing five-second thread and rebuilds the submenu when the list or the active preset changed. An empty list shows a disabled "No saved presets".

Code: a new module `mapper-cli/src/presets.rs` (list, save, load, rename, delete, name rules; no OS code, tested with temp folders). `AppCore` gets commands `list_presets` (inside `state`), `save_preset`, `switch_preset`, `rename_preset`, `delete_preset`. The tray only builds the submenu from `state`.

## Tests (written first)

- Name rules: allowed, too long, path characters, case clash.
- Save then list; switch sends the right profiles to the engine and sets `active_preset`.
- Edit while a saved preset is active also updates its file; edit with none active does not create a file.
- Switch to a file with a key conflict: file, engine and `active_preset` unchanged, error names both actions.
- Rename and delete, including deleting the active preset.
- Switching away from unsaved changes writes the backup; away from a saved preset writes none.
- A hand-copied file shows up in the list.

## Left to the builder

The exact words of the page text, and the menu item order inside the submenu.

## Not done by this design

Launch at login, an Edit menu for Cmd+V in the search box, and updates stay as they are (roadmap, phase 2 notes).
