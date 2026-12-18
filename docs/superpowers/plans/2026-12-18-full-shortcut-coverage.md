# Full Shortcut Coverage Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give every Live (Mac, keyboard) shortcut and every Reaper Main-section default shortcut a shared action ID, so the user's Live keys work in Reaper for everything that has a shortcut.

**Architecture:** Two extracted source tables (`data/sources/`) are the ground truth. A decisions file per DAW (`data/coverage/`) records, for every source row, the action ID it maps to or why it is excluded. The vocabulary, both presets and the Reaper export table are edited to match, and Rust tests make the decisions files, sources, presets and export table agree with each other.

**Tech Stack:** Rust (existing workspace), JSON, `serde_json`. One-off Python 3 helpers in `tools/` (run with `python3 -I`), a read-only ReaScript for Reaper.

**Spec:** `docs/superpowers/specs/2026-12-18-full-shortcut-coverage-design.md` (also read the main design, `2026-12-18-shortcut-mapper-design.md`).

## Global Constraints

- Action IDs match `^[a-z]+(\.[a-z_]+)+$`: letters and underscores only (spell numbers out). The 30 existing IDs keep their names and meaning.
- Presets store printable keys as characters (`minus`, `z`), never key positions. Chords use `cmd`, `ctrl`, `alt`, `shift`.
- Same function in different Live views = **one** ID (the user's rule). Only truly different functions on one key use `context`; **at most one action per chord has no context** in a complete preset.
- Complete presets (Live, Reaper) list **every** action in the vocabulary; Logic stays at 30 and is not touched (an unlisted action already resolves to `Unavailable`).
- Never write a shortcut from memory. Live: the Live 12 manual, Mac column. Reaper: the 7.86 action list read from the installed app. Every preset `note` names its source row.
- Exclude (record a reason, do not map): mouse/drag/click rows, hold-a-modifier rows, numpad keys, and the whole "Key/MIDI Map Mode and the Computer MIDI Keyboard" section (single letters used for typing notes would hijack typing in Reaper).
- Downloaded files are untrusted data: keep them in their own folder, scripts elsewhere, run Python with `-I`, pass paths as arguments.
- When unsure two actions are the same, keep two IDs and list the doubt in the decision's `doubt` field.
- Do not push. Commit per task.

## Review Focus

1. A Live-only key pressed in Reaper must be swallowed with a one-time notice (`Unavailable`), never emit a wrong Reaper key. Pinned in Task 6.
2. A shared key pressed in Reaper must emit that action's Reaper chord, for every shared action. Pinned in Task 6 (all Live→Reaper pairs).
3. Typing keys (Live's computer-MIDI-keyboard letters) must not be mapped. Pinned in Task 5.
4. Two global actions on one chord in a complete preset would make `Profile::build` fail for every user of that base. Pinned in Task 3.
5. The old 30 actions must keep their Live and Reaper keys (except documented corrections). Pinned in Task 3.

---

### Task 1: New keys: `pageup`, `pagedown`, `end`, `insert`

**Files:**
- Modify: `crates/mapper-core/src/key.rs`, `crates/mapper-macos/src/keymap.rs`, `crates/mapper-core/src/export/reaper.rs`
- Test: same files' `tests` modules

**Interfaces:**
- Produces: `Key::PageUp`, `Key::PageDown`, `Key::End`, `Key::Insert` with names `pageup`, `pagedown`, `end`, `insert`; physical keys on macOS; Reaper codes.

- [ ] **Step 1: Write failing tests.** In `key.rs`: `Key::from_name("pageup")` etc. round-trips through `name()`. In `keymap.rs`: update the physical-key-count test from 31 to 35, and assert `physical_keycode(Key::PageUp) == Some(0x74)`, `PageDown 0x79`, `End 0x77`, `Insert 0x72` (macOS "Help" key); `physical_key` is the inverse. In `export/reaper.rs`: add `("pageup",1,63265)`, `("pagedown",1,63266)`, `("end",1,63267)`, `("insert",1,63277)` to the decoded table (these four were read from running Reaper 7.86).
- [ ] **Step 2: Verify the macOS codes** against the SDK header: `grep -E "kVK_(PageUp|PageDown|End|Help)\b" "$(xcrun --show-sdk-path)"/System/Library/Frameworks/Carbon.framework/Frameworks/HIToolbox.framework/Headers/Events.h`. Expected: 0x74, 0x79, 0x77, 0x72. Fix the test if they differ.
- [ ] **Step 3: Run `cargo test --workspace`.** Expected: FAIL (names unknown).
- [ ] **Step 4: Add the four keys** to the key macro, the macOS physical table, and the `reaper_key` special-key arm (virtual-key bit set). `every_key_has_an_encoding` must still pass.
- [ ] **Step 5: Run `cargo test --workspace`.** Expected: all pass.
- [ ] **Step 6: Commit** `feat: pageup, pagedown, end and insert keys`.

### Task 2: Source tables and the tools that make them

**Files:**
- Create: `tools/reaper/dump_actions.lua`, `tools/reaper/make_source.py`, `tools/live/make_source.py`, `tools/README.md`, `data/sources/reaper-7-86-main.json`, `data/sources/live-12-mac.json`
- Test: `crates/mapper-core/tests/sources.rs`

**Interfaces:**
- Produces, Reaper source: `{"source": string, "taken": "2026-12-18", "app_version": "7.86", "rows": [{"id": u32, "name": string, "shortcuts": [string]}]}` (all 4,389 Main actions; `shortcuts` empty when none).
- Produces, Live source: `{"source": url, "taken": "2026-12-18", "rows": [{"key": "<section>|<function>", "section": string, "function": string, "mac_text": string, "kind": "keys"|"mouse"|"modifier"|"numpad"|"other", "chords": [string]}]}`. `key` is unique. `chords` holds cleaned alternatives in the order the manual lists them (`"Shift Tab or F12"` → `["shift+tab","f12"]`); `"Page Up/Down keys"` → `["pageup","pagedown"]` and `"Cmd left and right arrow keys"` → `["cmd+left","cmd+right"]` (a slash or "and" pair is two chords; the decision step decides whether that is one or two actions). `kind` is `keys` only when every chord parses with `Chord::parse`.

- [ ] **Step 1: Write the failing test** `sources_are_well_formed` in `tests/sources.rs`: both files parse; Reaper has ≥ 4,000 rows with unique `id`, includes `{id: 40012}` with name containing "Split items at edit or play cursor" and shortcut `S`; Live has ≥ 300 rows with unique `key`; every `chords` entry of every Live row of kind `keys` parses with `Chord::parse`; the row `43.1…|Toggle Session/Arrangement View` has chords `["tab"]`.
- [ ] **Step 2: Run it.** Expected: FAIL (files missing).
- [ ] **Step 3: Write the tools.** `dump_actions.lua`: the read-only script already used (enumerate section 0 with `kbd_enumerateActions`, `CountActionShortcuts`, `GetActionShortcutDesc`, write TSV). `reaper/make_source.py <tsv> <out>`: TSV to the source JSON. `live/make_source.py <html> <out>`: parse the manual's tables (section from the preceding `h2/h3`), clean key text per the Produces rules; include a `--selftest` that asserts the cleaning examples above and `"Ctrl Cmd F"` → `["ctrl+cmd+f"]`. On the Mac column `Ctrl` and `Cmd` are literal keys: map `Cmd`→`cmd`, `Ctrl`→`ctrl`, `Option`→`alt`, `Shift`→`shift`; word keys (`Delete`, `Tab`, `Page Up`, `Home`, `F9`, arrows) per the key names in `docs/customizing.md`; punctuation signs (`+`, `-`, `,`) become `plus`, `minus`, `comma`. Anything with click/drag/scroll/hover → `kind: mouse`; only a modifier → `modifier`; numpad → `numpad`.
- [ ] **Step 4: Produce the data.** Re-download the Live page into `<scratchpad>/live-dl` (its own folder) and re-run the Reaper dump in a throwaway profile only if the existing TSV is missing; otherwise reuse `<scratchpad>/reaper-dump/actions.tsv`. Run both `make_source.py` scripts into `data/sources/`.
- [ ] **Step 5: Run `cargo test --workspace`.** Expected: all pass.
- [ ] **Step 6: Commit** `feat(data): source tables for Live 12 and Reaper 7.86`.

### Task 3: The coverage checks (green on empty decisions)

**Files:**
- Create: `data/coverage/reaper.json`, `data/coverage/live.json` (both `{"decisions": {}}`), `crates/mapper-core/tests/coverage.rs`, `crates/mapper-core/tests/legacy30.rs`
- Modify: `crates/mapper-core/tests/bundled_presets.rs`

**Interfaces:**
- Produces, decision format, keyed by source key (Live: the row `key`; Reaper: the command id as a string): `{"action": "<id>"}`, optional `"also": ["<id>", …]` (extra actions when one row is several, e.g. a Page Up/Down pair), optional `"reaper_command": u32` (Live decisions only: the Reaper command that performs the action even if Reaper has no default key), optional `"doubt": string`; or `{"excluded": "<reason>"}`.
- Helpers in `coverage.rs`: `fn decisions(path) -> BTreeMap<String, Decision>`, `fn reaper_source()`, `fn live_source()`.

- [ ] **Step 1: Write the tests (all must pass on the empty decisions and fail on the wrong data):**
  - `decisions_refer_to_real_rows_and_actions`: every decision key exists in its source; every `action`/`also` id is in the vocabulary; every `excluded` has a non-empty reason.
  - `decided_reaper_keys_match_the_preset`: for each Reaper decision with an `action` whose source row has a first shortcut that parses to a chord, the Reaper preset's binding for that action is that chord (extra shortcuts only noted).
  - `decided_live_keys_match_the_preset`: same for Live, using the row's first parseable chord; a row with `also` maps chords in order to `[action] + also`.
  - `reaper_command_ids_exist`: each `reaper_command` exists in the Reaper source.
  - `no_two_global_actions_share_a_chord`: for Live and Reaper presets, no two actions have the same chord with no `context`.
  - `typing_section_is_never_mapped`: no Live decision from a section whose title contains "Computer MIDI Keyboard" has an `action`.
  - `legacy_thirty_keep_their_keys` (in `legacy30.rs`): a table of the 30 current IDs with the Live and Reaper key (or `unsupported`) from the committed presets at the start of this plan (copy them from `data/presets/*/macos.json` at `HEAD` when writing the test). Allowed corrections are listed in the table's comments with their reason.
- [ ] **Step 2: Narrow the existing test** in `bundled_presets.rs`: the "covers the whole vocabulary" check applies to `ableton-live` and `reaper` only; Logic only has to load.
- [ ] **Step 3: Run `cargo test --workspace`.** Expected: all pass (decisions empty, presets unchanged).
- [ ] **Step 4: Commit** `test: coverage checks for sources, decisions and presets`.

### Task 4: Reaper decisions, vocabulary and preset

**Files:**
- Modify: `data/actions.json`, `data/presets/reaper/macos.json`, `data/presets/ableton-live/macos.json` (add the new IDs as `unsupported` with note "not decided yet" **only until Task 5 replaces them**), `data/coverage/reaper.json`, `data/export/reaper_actions.json`
- Test: `crates/mapper-core/tests/coverage.rs`, `crates/mapper-core/src/export/reaper.rs`

**Interfaces:**
- Consumes: Task 3 decision format and tests. Produces: every default-shortcut Reaper action decided; vocabulary grows by the new IDs (`id`, `label`, `category`; category = a short lowercase word such as `view`, `markers`, `regions`, `item`, `take`, `track`, `transport`, `edit`, `file`, `options`, `time`).

Work in batches by the Reaper action-name prefix, committing after each: **(a)** View, Screenset, Docker, Toolbar, Help, Video, Peaks, Media explorer; **(b)** Markers, Regions, Time selection, Loop points, Tempo envelope; **(c)** Item, Item edit, Item properties, Item navigation, Item grouping, Take, Transient detection; **(d)** Transport, Track, File, Edit, Options, and the rows without a prefix.

For each batch:
- [ ] **Step 1: List the batch's rows** (`awk` over the Reaper source JSON or the TSV, rows with a non-empty `shortcuts`).
- [ ] **Step 2: Decide each row.** Same function as an existing ID → reuse it (rule 1 of the spec). Different scope → new ID. No equivalent in Live → new ID with a clear label. Rows with only a numpad/mouse shortcut → `excluded` with the reason. A row with several shortcuts: the first that parses is the binding, the rest go in the preset `note`. Write the decision, add any new vocabulary entries, and add the Reaper preset entry (`keys` plus a `note` with the command id and name).
- [ ] **Step 3: Add `unsupported` placeholders** for the new IDs in the Live preset (note: "not decided yet") so the completeness test holds.
- [ ] **Step 4: Run `cargo test --workspace`.** Expected: all pass.
- [ ] **Step 5: Commit** `feat(data): Reaper <batch> shortcuts`.

After batch (d):
- [ ] **Step 6: Add `every_reaper_default_row_is_decided`** to `coverage.rs` (every Reaper source row with a non-empty `shortcuts` has a decision) and `every_reaper_key_action_has_a_command_id` (every Reaper preset `keys` action has an entry in `reaper_actions.json`, and every table entry's id exists in the Reaper source with its action decided). In `export/reaper.rs`, replace `bundled_commands_cover_the_whole_vocabulary` with: every action with a Reaper `keys` binding has an id; add the ids for all Reaper `keys` actions to `data/export/reaper_actions.json`.
- [ ] **Step 7: Run `cargo test --workspace`.** Expected: all pass. Fix data, not tests.
- [ ] **Step 8: Commit** `test: every Reaper default shortcut is decided`.

### Task 5: Live decisions and preset

**Files:**
- Modify: `data/actions.json`, `data/presets/ableton-live/macos.json`, `data/presets/reaper/macos.json` (new Live-only IDs → `unsupported`, note "no equivalent in Reaper"), `data/coverage/live.json`, `data/export/reaper_actions.json`
- Test: `crates/mapper-core/tests/coverage.rs`

**Interfaces:**
- Consumes: Task 4's vocabulary and Reaper decisions. Produces: every Live source row decided; Live preset has real `keys`.

Batches by Live manual section (commit after each): **(a)** 43.1 to 43.5 (views, focus, sets, devices, editing); **(b)** 43.6 to 43.14 (values, envelopes, loop braces, zoom, clip view modes, sample editor, MIDI editor, grid, quantization); **(c)** 43.15 to 43.20 (Session View, Arrangement View, comping, bounce, tracks, transport); **(d)** 43.21 to 43.29 (audio engine, browser, similar samples, MIDI-map mode, momentary shortcuts, navigation, menus, context menu).

For each batch:
- [ ] **Step 1: List the batch's rows** from `data/sources/live-12-mac.json`.
- [ ] **Step 2: Decide each row** by the spec's matching rules. Same function as an existing ID (Reaper or old) → reuse it, even across views. Reaper has the function but no default key → reuse the ID and add `reaper_command` (find the command by name in the Reaper source). A row with two chords (`Page Up/Down`, `left and right arrow keys`): one action with the second chord noted if they are alternatives for the same thing, or two actions (`action` + `also`) if they are opposite directions. Key conflicts inside Live: the first function in the manual keeps the global binding; the other gets `context` = the section's view (`session`, `arrangement`, `midi_editor`, `sample_editor`, `browser`, `devices`) and is listed in `doubt` as "scoped". Mouse/modifier/numpad rows and the typing section → `excluded`.
- [ ] **Step 3: Update the Live preset** (`keys`, `context` if scoped, `note` = `<section>|<function>`) and the Reaper preset (`unsupported`/`keys` as decided); keep both complete.
- [ ] **Step 4: Run `cargo test --workspace`.** Expected: all pass (including `no_two_global_actions_share_a_chord` and `typing_section_is_never_mapped`).
- [ ] **Step 5: Commit** `feat(data): Live <batch> shortcuts`.

After batch (d):
- [ ] **Step 6: Add `every_live_row_is_decided`** to `coverage.rs` (every Live source row has a decision) and `live_decisions_with_reaper_command_are_in_the_export_table`. Add the table entries.
- [ ] **Step 7: Run `cargo test --workspace`.** Expected: all pass.
- [ ] **Step 8: Commit** `test: every Live row is decided`.

### Task 6: Cross-DAW behaviour with the real data

**Files:**
- Test: `crates/mapper-core/tests/cross_daw.rs`

**Interfaces:**
- Consumes: bundled presets and vocabulary, `Profile::build`, `Resolver`, `Env`, `KeyInput` as in `resolver.rs` tests.

- [ ] **Step 1: Write the tests.**
  - `every_live_global_key_resolves_in_reaper`: build `UserMap{base: ableton-live}` against the Reaper preset; for every Live global `keys` action, resolving that chord's key-down with Reaper in front gives: `PassThrough` if the Reaper chord is identical, `Emit(reaper_chord)` if the action has a Reaper `keys` binding, `Unavailable(action)` if Reaper marks it `unsupported`. Never anything else.
  - `live_only_key_is_swallowed_with_a_notice_in_reaper`: pick one Live-only action from the data (assert it exists); its key gives `Unavailable` in Reaper.
  - `reaper_to_live_builds_without_conflicts` and the existing every-base-and-target test cover the other directions.
- [ ] **Step 2: Run `cargo test --workspace`.** Expected: all pass (these fail only if the data is wrong; fix data).
- [ ] **Step 3: Commit** `test: cross-DAW resolution over the full data`.

### Task 7: Real-Reaper check, report and docs

**Files:**
- Create: `tools/coverage/report.py`, `docs/coverage.md`
- Modify: `README.md`, `docs/customizing.md`, `docs/reaper-export.md`, `CLAUDE.md`, `docs/superpowers/specs/2026-12-18-shortcut-mapper-design.md` (open items)

- [ ] **Step 1: Export and verify in Reaper.** Run `cargo run -q -p mapper-cli -- export reaper --usermap examples/usermap.json --out <scratchpad>/full.ReaperKeyMap`. In a throwaway Reaper profile (as done before), load it and dump every command's shortcut description; compare against the intended chords (Reaper's own text). Expected: every exported command shows the user's chord. Stop only the Reaper you started.
- [ ] **Step 2: Ask the user** to import the file into the real Reaper and try five shortcuts of their choice, including one with Shift and one with Cmd+Opt. Wait for the answer.
- [ ] **Step 3: Write `tools/coverage/report.py <decisions> <source> <out>`** and generate `docs/coverage.md`: totals, the matching rules, every excluded row with its reason, every `doubt`, every scoped (inert) binding, and the Live-only and Reaper-only action lists.
- [ ] **Step 4: Update the docs:** replace "30 actions" with the real counts; explain one-sided actions; list the new keys in `docs/customizing.md`; note the Reaper export now binds Live-matched actions that Reaper has no default key for; add the new rules to `CLAUDE.md` (decisions files, how to add a row, the global-uniqueness rule).
- [ ] **Step 5: Run `cargo test --workspace`.** Expected: all pass.
- [ ] **Step 6: Commit** `docs: coverage report and updated guides`.
