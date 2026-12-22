# Presets across platforms (design)

Prepares phase 3 of `docs/roadmap.md` (more DAWs). If the preset work is done twice when Windows and Linux come, it costs too much, so the owner asked for this decision before any new DAW is added. Decided with the owner on 2026-12-22: one preset file per DAW per platform (not a translation rule).

## Why

Today every preset is a macOS file (`data/presets/<daw>/macos.json`). Phase 3 adds many DAWs, and phases 5 and 7 add Windows and Linux. If we add the DAWs first with no plan, each one needs a second pass later. We also need to know what a keymap made on one platform does on another.

## Words

- Platform: macos, windows or linux. The `platform` field of a preset already allows all three.
- Preset id: the `daw` field of a preset, for example `reaper`. A user map names its base DAW by this id (`base`). The id does not include the platform.
- Override: a key the user chose for an action. It is stored in the user map as a chord, for example `cmd+shift+k`.

## Goals and non-goals

Goals:
- Add a new DAW once, on macOS, and add its Windows and Linux keys later without changing the action list or the engine.
- Keep every shortcut value checked against that platform's manual or the installed app (rule 7 of `CLAUDE.md`).
- Say what happens to a keymap, a saved preset and a key that exists on one platform only.

Non-goals: writing any Windows or Linux code (phases 5 and 7), writing Windows or Linux preset data now, a neutral modifier name in the file format, sharing one saved preset between platforms without any translation.

## Approaches

1. One preset file per DAW per platform (chosen). Each file is checked on its own. The pipeline in `tools/coverage/` already works per file.
2. One preset file per DAW with a rule that turns Mac keys into Windows keys (for example `cmd` to `ctrl`). Rejected for these reasons:
   - The Mac `ctrl` key still exists, and DAWs use it for other functions, so the rule gives wrong or clashing keys.
   - Some DAWs use different keys for the same function on each platform, so a rule is wrong for those.
   - A value that comes from a rule was not checked in the manual, which breaks rule 7.
3. A neutral modifier such as `primary` inside preset files. Rejected: it hides the real key from the person who reads the file, and it still needs a per-platform table for the exceptions.

## Design

### Files

- Path: `data/presets/<daw>/<platform>.json`. The platform is one of `macos`, `windows`, `linux`, and it must equal the `platform` field in the file. A test checks this.
- The action list (`data/actions.json`) has no platform. One action id means one function on every DAW and every platform (rule 8 and the matching rules in `docs/coverage.md` stay the same).
- A preset id is the same on every platform. `reaper` on Windows and `reaper` on macOS are the same `base` for a user map.
- The app compiles in only the presets for the platform it was built for. A preset for another platform is never loaded.

### Linux shares Windows keys

Linux versions of a DAW use the Windows keys in almost every case. A Linux preset can name another file and list only what is different:

```json
{ "daw": "reaper", "version": "7.x", "platform": "linux",
  "extends": "windows", "actions": { "view.fullscreen": { "keys": "f11" } } }
```

- `extends` names a platform of the same DAW. It may name only `windows`, and the chain has no more than one step.
- An action in the Linux file replaces the same action in the Windows file. `{ "note": "..." }` with no keys replaces it with "unsupported".
- The result must pass the same checks as a full preset, including rule 8 (no two actions share a chord and context).
- When the first Linux preset needs it, add this field to `schemas/preset.schema.json`. Do not add it before.

### Actions that exist on one platform only

The action stays in the shared list. The preset of the other platform has no key for it, so the resolver treats it as "the front DAW does not have this action". Nothing new is needed: rule 4 of `CLAUDE.md` and the `on_unavailable` setting already cover it. Logic Pro has no Windows or Linux file, so no Logic keys exist there.

### User maps and overrides

A user map has no platform field today and gets none. Its `base` is a preset id, so the base keys come from the preset of the running platform. A user on Windows who chose `base: "ableton-live"` gets the Windows keys of Live with no translation.

Only overrides hold a platform-specific chord. When a user map made on one platform is loaded on another:
- The chord is translated: `cmd` becomes `ctrl`, and `ctrl` and `alt` keep their names. A chord that holds both `cmd` and `ctrl` cannot be translated, so the app lists it and removes it.
- The translated map goes through `Profile::build`. A key conflict is reported with both action names, as it is today (rule 9).
- The app tells the user that it translated the map and how many overrides changed. It does not save the result until the user accepts it.

The translation from Windows or Linux to macOS goes the other way: `ctrl` becomes `cmd`. It is a one-way help, and the user checks the result. It is not a guarantee that every key matches the DAW's own keys.

### Saved presets

Saved presets (`keymaps/<name>.json`) get a `platform` field that records where they were made. A file with no field counts as `macos`, because every file made so far came from macOS. When the app loads a saved preset from another platform, it uses the translation above.

### Data work for a new DAW

For each new DAW, the order is:
1. macOS first (the app runs only there today). Source table, decisions, generated preset, coverage tests, as in `CLAUDE.md`, "Changing shortcut data".
2. Windows and Linux files later, in phases 5 and 7. They need their own source (the same manual often has a Windows column) and their own decisions, but they reuse the action ids from step 1.
3. Where a DAW has no Mac version, start with its Windows file and follow the same method. The tool must not guess the Mac keys.

`tools/coverage/sync.py` writes `macos.json` by name today. Before the first Windows file, it takes the platform as an argument. This is not needed for phase 3.

## Tests

Write these in the order red then green, when the code changes:
- Every preset file lives at `data/presets/<daw>/<platform>.json` and the `platform` field matches the path.
- `extends` (when added): a missing base, a chain of two steps and a conflict after the merge are all errors.
- Translation: `cmd+shift+k` becomes `ctrl+shift+k`. A chord with both `cmd` and `ctrl` is listed and removed. A conflict after translation is reported with both action names.
- A saved preset with no `platform` field loads as `macos`.
- An action with no key on one platform passes the key through, as in the existing "unavailable" tests.

## What changes now

For phase 3 as planned, only two things change before the first new DAW:
- A test that checks the `<platform>.json` naming rule (the files already follow it).
- `CLAUDE.md` and `docs/roadmap.md` point to this design.

The translation, the `platform` field of saved presets and `extends` wait for the first Windows or Linux work, because nothing can use them before. They are written here so that phase 3 does not make any of them harder.

## Open questions

- Pro Tools and Studio One have keys that differ in more than the modifier between Mac and Windows. This design allows that, because each file is separate. When we reach their Windows files, we find out how much data work this means.
- Whether the translation offers a per-key review screen, or only a count and a list. When the first Windows build exists, decide this.
