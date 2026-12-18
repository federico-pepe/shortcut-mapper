# Full shortcut coverage for Live and Reaper: Design

Status: approved by the user (2026-12-18), with the view rule below. Built: see `docs/coverage.md` for the result. Follows `2026-12-18-shortcut-mapper-design.md`.

## Intent and why

Today the tool knows 30 actions. Live and Reaper have hundreds of default shortcuts. The user wants the Live keys they already know to work in Reaper for **everything that has a shortcut**, not for a hand-picked few. The user has no Logic Pro, so Logic is not part of this work.

## Goals

- Every Live shortcut in the Live 12 manual's Mac tables that is a keyboard command gets a shared action ID.
- Every Reaper action in the Main section that has a default shortcut gets a shared action ID.
- Where Live and Reaper do the same thing, they share **one** ID. Where only one DAW has it, the ID still exists, and the other DAW marks it `unsupported`.
- Each preset value is checked against its source: the Live 12 manual (Mac column), and Reaper 7.86 read from the installed app.
- The Reaper export covers every action that has a Reaper command ID, including actions Reaper gives no default key. (The live remapper cannot send a key Reaper does not have; the export can bind your key to the command directly.)
- A report lists every row we left out, and why.

## Non-goals

- Logic Pro. Its preset stays at 30 actions and stays marked unverified.
- Reaper's other 4,100 actions that have no default shortcut, unless they match a Live shortcut.
- Mouse gestures, drag actions, and "hold a key while dragging" rows in Live's tables. They are not key presses the tool can map.
- Reaper's other sections (MIDI editor, media explorer, and so on). Main section only.
- Making context-scoped keys work at run time (see below).

## Anti-goals

- Guessing that two actions are "the same" when they are only similar. A wrong match sends the wrong command. When unsure, keep two IDs.
- Writing any shortcut from memory.
- Breaking existing user maps: the 30 current action IDs keep their names and meaning.

## Constraints

- **View rule (decided by the user): do not worry about the current view.** The same function in different views gets **one** action ID (for example "duplicate" in Session View and in Arrangement View is `edit.duplicate`). The user works in the view where it makes sense, and the target DAW does the matching thing there. The tool never needs to know the view.
- **Same key, truly different functions.** A few Live keys do unrelated things in different views. The preset format can hold both: each gets its own ID, and all but one carry a `context` (the view). Rule: **at most one action per chord has no context** (the "global" one). The remapper passes no context, so the scoped ones are stored and validated but stay inert at run time. They are listed in the coverage report. Detecting the view is not part of this work.
- The export for Reaper ignores context-scoped keys and says so in its skipped list.
- Action IDs must match `^[a-z]+(\.[a-z_]+)+$` (the schema). Letters and underscores only, so numbers are spelled out.
- Reaper keys use the character rules from the main design (printable keys are characters).

## Approaches considered

- **A. Full union vocabulary, matched by hand with machine help (chosen).** Extract both sources into tables. A script proposes obvious matches (same name after cleanup). Every other match and every one-sided action is decided by reading both descriptions. One shared list; one-sided actions are `unsupported` on the other side.
- **B. Matched pairs only.** Only actions that exist in both DAWs. Cleaner and smaller (probably around 100 to 150), but drops everything unique to a DAW. Not chosen: the user picked the "give one-sided actions a shared name" suggestion, which is A.
- **C. Per-DAW vocabularies** (`live.*`, `reaper.*`) plus a mapping table between them. Never wrongly merges two actions, but the user would have to learn two name sets and the layering model would need to change. Too big a change for the gain.

## Design

### Data

- `data/actions.json` grows from 30 to several hundred IDs. Each keeps `id`, `label`, `category`. Categories follow the Live manual's sections (transport, arrangement, session, clip, midi_editor, browser, devices, view, and so on), made short.
- New: `data/sources/live-12-mac.json` and `data/sources/reaper-7-86-main.json`. These are the cleaned extraction of each source: for Live, the section, the function name and the Mac key text; for Reaper, the command ID, name and shortcut text. Each has a header that says where and when it was taken. They are inputs, not used at run time.
- `data/presets/ableton-live/macos.json` and `data/presets/reaper/macos.json` list every action. Entries are `keys` (with `context` where needed) or `unsupported`, each with a `note` that names the source row (Live: section and function; Reaper: command ID and name).
- `data/export/reaper_actions.json` gains an ID for every action that has a Reaper command, not only those with default keys.
- `data/presets/logic-pro/macos.json` stays as is. **A preset no longer has to list every action.** An action a preset does not mention counts as `unsupported`. Live and Reaper are still required to list every action (see tests).

### Matching rules

1. Same function, same effect, same scope: shared ID.
2. Same function with a different scope (for example "selected tracks" against "all tracks"): two IDs.
3. One-sided action: its own ID. The other DAW gets `unsupported` with the note "no equivalent in <DAW>".
4. Reaper actions with no default key that match a Live row: shared ID, `unsupported` for the remapper, but with a command ID for the export.
5. Doubts are written to a short "needs your eyes" list instead of guessed.

### Tests

- Both complete presets list every action in the vocabulary (the existing test, narrowed to Live and Reaper; Logic only has to load).
- New: in a complete preset, no two actions share a chord and a context. Global (no context) chords are unique.
- New: every Reaper `keys` binding appears in `reaper-7-86-main.json` with the same shortcut, and every Live `keys` binding appears in `live-12-mac.json`.
- New: every Reaper action with a `keys` binding has a command ID in the export table. (The old "every action has a command ID" test is removed, since one-sided Live actions have none.)
- All 30 existing action IDs still resolve and keep their current Live and Reaper keys, unless the check against the source shows the old value was wrong (then the change is listed in the report).
- Live-to-Reaper builds without conflicts, as in the existing base-preset test.

### Docs

README and `docs/customizing.md` change from "30 actions" to the new count, and say that one-sided actions are `unsupported` on the other side. A new `docs/coverage.md` explains the matching rules and lists left-out rows.

## Scale

Live's Mac tables have about 320 rows across 24 sections. Reaper has 238 actions with a default shortcut (255 bindings). Many Live rows are mouse or hold-key rows and will be left out. Expect a vocabulary of roughly 400 to 500 IDs.

## What is left to the builder

How to clean key text (for example `Cmd Shift Z` into `cmd+shift+z`), the exact category names, label wording, and how the extraction scripts are organised. The scripts are one-off helpers and are not part of the shipped program.

## Calls I made (flag any you disagree with)

- Same function in different views is merged into one ID (the user's rule). Only truly different functions on one key use `context`, and those stay inert at run time.
- A preset may leave actions out (they count as `unsupported`). This is what lets Logic stay small.
- Reaper is read from the installed 7.86 app again for this work. Live is read from the manual, because there is no way to read Live's shortcuts out of the app. The source is stated in each preset's `note`.
- The remapper only sends keys, so Reaper actions without a default key cannot be triggered by the remapper. The export can bind them.
