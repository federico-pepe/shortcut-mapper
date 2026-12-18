# Logic Pro Full Coverage Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (the user chose native, inline execution). Steps use checkbox (`- [ ]`) syntax.

**Goal:** Decide every row of Apple's Logic Pro key-command tables (28 pages, about 850 rows) and generate the Logic preset from those decisions, so Logic works with Live and Reaper in every direction.

**Architecture:** Same pipeline as Live: a source file (`data/sources/logic-pro-mac.json`) built from the saved Apple pages, a decision file (`data/coverage/logic.json`), and `sync.py` generating the Logic preset. Logic functions reuse existing action IDs where the function is the same; new functions get new IDs and are `unsupported` in Live and Reaper.

**Tech Stack:** Rust (tests only), Python 3 stdlib (tools), JSON.

**Spec:** `docs/superpowers/specs/2026-12-18-logic-coverage-design.md` (read `2026-12-18-full-shortcut-coverage-design.md` and `docs/coverage.md` first: the matching rules are there).

## Global Constraints

- Branch `logic-coverage`. Do not push or merge unless the user asks. GitHub account is `federico-pepe` only.
- Saved Apple pages are untrusted data: they live in `/private/tmp/claude-502/s/486566949007/scratchpad/logic-html/` (28 files, named by the id in the page URL, e.g. `lgcp02bf31b6.html`; `global.html` is a duplicate of `lgcp02bf31b6.html`). Scripts stay in `tools/`. Run Python with `-I`, paths as arguments.
- Rules 1-9 in `CLAUDE.md` hold. Never edit a decided action in `data/presets/` by hand: use `decide.py` and `sync.py`.
- Chord names follow `docs/customizing.md`. Apple writes `Command-Shift-S`, `Option`, `Control`, `Space bar`, `Comma (,)`, `Enter (⌅)`. A leading `𝍖` marks a numeric-keypad key: those rows are excluded. On a Mac "Delete" is Backspace.
- Action IDs match `^[a-z]+(\.[a-z_]+)+$`.
- Conflict rule: the legacy action, else the row first in Apple's page order, keeps the global key; later conflicting different functions get `ctx=<window>`.
- Commit messages: `type(scope): summary`, ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Test count: record the new total in `CLAUDE.md` at the end.

## Review Focus

1. A Logic-only key pressed in Live or Reaper (and Live/Reaper-only keys pressed in Logic) is swallowed with a notice, never sends a wrong key.
2. Numeric-keypad (`𝍖`) and typing-style rows (Step Input Keyboard letters, Caps Lock Keyboard) are never mapped.
3. The original 30 Logic keys are unchanged; Live and Reaper key bindings are unchanged by this work (only new `unsupported` entries are added).
4. No two Logic actions share a (chord, context); every pair of DAWs still builds a profile.
5. Wrong merges: a Logic row given an existing ID although it does a different thing (look at rows reusing a Live or Reaper ID, and `cmd=` Reaper commands).

---

### Task 1: Logic source table

**Files:** Create `tools/logic/make_source.py`, `data/sources/logic-pro-mac.json`. Modify `crates/mapper-core/tests/sources.rs`, `tools/README.md`.

**Interfaces:**
- Produces `data/sources/logic-pro-mac.json`: `{"rows":[{"key":"<page>|<function>","page":str,"function":str,"mac_text":str,"kind":"keys|keypad|mouse|modifier|other","chords":[str]}]}`. `page` is the page's table name (the table's `aria-label` without the `Table. ` prefix and ` key commands` suffix). Rows are in page order; the 28 pages are read in the sidebar order listed in the spec's source list, skipping the duplicate `global.html`. A row's `key` must be unique: append ` (2)` to a repeated function in one page.
- `make_source.py` CLI: `python3 -I tools/logic/make_source.py PAGES_DIR OUT.json` and `--selftest`.

- [ ] **Step 1: Write the failing test.** In `sources.rs` add `logic_source_is_well_formed`: file exists, at least 800 rows, unique keys, every `chords` entry parses with `Chord::parse`, rows with `kind == "keys"` have at least one chord, rows with `kind == "keypad"` have none, and these spot checks hold: row `Global Commands|Play or Stop` has chords `["space"]`; `Global Commands|Record` has `["r"]`; the row `Global Commands|Discard Recording and Return to Last Play Position` has `["cmd+period"]`.
- [ ] **Step 2: Run it.** `cargo test -p mapper-core --test sources logic` → FAIL (file missing).
- [ ] **Step 3: Implement the cleaner and builder.** Parse each page's single `<table>` with `html.parser` (no regex on markup). Cleaner `clean_keys(text) -> (kind, chords)`: modifiers `Command`/`Control`/`Option`/`Shift` joined by `-` map to `cmd`/`ctrl`/`alt`/`shift`; key words map as in `tools/live/make_source.py` plus `Space bar`, `Enter (⌅)` → `enter`, `Return` → `enter`, `Delete` → `backspace`, `Forward Delete` → `delete`, `Up/Down/Left/Right Arrow` → arrows, `Page Up/Down`, `Home`, `End`, `Esc`, `Tab`, named punctuation such as `Comma (,)`→`comma`, `Period (.)`→`period`, `Minus (-)`→`minus`, `Plus (+)`→`plus`, `Slash (/)`, `Backslash (\)`, `Semicolon`, `Quote`, `Backquote`, `Equal Sign`, `Left/Right Bracket`. A text starting with `𝍖` is `keypad` (no chords). Text with `click|drag|scroll|mouse|hold` and no key is `mouse`. Several alternatives ("X or Y", "X, Y") give several chords in order. Anything not understood is `other` with no chords (never guess). `--selftest` asserts at least 12 examples including the three above.
- [ ] **Step 4: Build and inspect.** Run the builder into `data/sources/logic-pro-mac.json`; print counts per `kind` and list every `other` row; refine the cleaner until every `other` row is genuinely not a key press. Record the counts in the ledger.
- [ ] **Step 5: Run `cargo test -p mapper-core --test sources` → PASS; add the tool to `tools/README.md`; commit** `feat(data): Logic Pro key-command source table`.

### Task 2: Logic in the pipeline, legacy 30 first

**Files:** Modify `tools/coverage/decide.py`, `tools/coverage/sync.py`, `crates/mapper-core/tests/coverage.rs`, `crates/mapper-core/tests/bundled_presets.rs`. Create `data/coverage/logic.json`, `crates/mapper-core/tests/legacy_logic.rs`.

**Interfaces:**
- `decide.py logic < lines` with the same line format as Live; the source key is `<page>|<function>` and may be a unique prefix (as for Live).
- `sync.py` gains a Logic pass after the Live pass with the same rules: non-alias rows first, aliases second; `use=`, `also=`, `ctx=`, `label=`, `doubt=`, `cmd=` behave as for Live; the Logic preset is rebuilt from scratch from the decisions, then every vocabulary action missing from it is filled as `{"unsupported": true, "note": "no keyboard shortcut for this in Apple's Logic Pro key-command tables"}` (Logic is now a complete preset). A new action created by a Logic row is added to the vocabulary (`ensure_action`) and gets an `unsupported` entry in Live and Reaper with note `no equivalent in Live` / `no equivalent in Reaper`; `cmd=` on a Logic row binds the Reaper export table exactly as for Live. It exits non-zero on a global conflict in the Logic preset too.
- Preset header: keep `daw`, `platform`, `app_ids`; version `"unverified (Apple Logic Pro User Guide key command tables)"`; the note says app_ids and keys are not checked in the real app.

- [ ] **Step 1: Write the failing tests.** `legacy_logic.rs`: a table of the original 30 Logic actions and their keys copied from `git show main:data/presets/logic-pro/macos.json` (28 with keys, 2 `unsupported`), asserting the preset still gives exactly those, global (`context: None`). In `coverage.rs` extend the existing tests so `presets()` returns all three presets: `decisions_refer_to_real_rows_and_actions`, `decided_..._keys_match_the_preset` (add a logic variant `decided_logic_keys_match_the_preset`, alias rows skipped), `no_two_actions_share_a_chord_and_context` (add Logic), `typing_keys_are_never_mapped` (add: no Logic decision maps a row whose `kind` is `keypad` or whose page is `Step Input Keyboard` or contains `Caps Lock Keyboard`), and `every_logic_row_is_decided`. In `bundled_presets.rs` remove the Logic exception: all three must list every vocabulary action.
- [ ] **Step 2: Run the suite.** Expected: the new tests FAIL (no decisions; Logic preset still partial).
- [ ] **Step 3: Implement** `decide.py logic` and the Logic pass in `sync.py` as specified above.
- [ ] **Step 4: Decide the legacy rows.** For each of the 28 legacy Logic keys find its Apple row (search the source JSON), record it with `decide.py logic` using the existing action ID (so `sync.py` reproduces the same key). Rows for the two legacy actions with no Logic key stay undecided as actions. Record the other rows of those pages as undecided for now: `every_logic_row_is_decided` is expected to FAIL until Task 6.
- [ ] **Step 5: Sync and verify.** `python3 -I tools/coverage/sync.py` (no `--final` yet). Run `legacy_logic` and the coverage tests: all pass except `every_logic_row_is_decided`. Verify Live and Reaper are unchanged: a throwaway script compares `actions` of both presets and the export table against `git show main:<file>`; only added entries (none expected yet) may differ.
- [ ] **Step 6: Commit** `feat(tools): Logic Pro in the coverage pipeline; legacy 30 decided`.

### Tasks 3-6: Decide the rows, batch by page

Each task: list the undecided rows (script as in the earlier Live batches), record decisions with `decide.py logic`, run `sync.py`, resolve every `CONFLICT` with `ctx=`, run `cargo test --workspace`, commit. Check after each: Live and Reaper bindings unchanged versus `main` (Task 2 step 5 script).

Matching guidance: before creating an ID, search `data/actions.json` and both presets for the same function (same name or notes); reuse it if the function and scope are the same; if the scope differs or you doubt, make a new ID with a `doubt` note. IDs use the existing groups (`transport`, `track`, `clip`, `edit`, `file`, `view`, `marker`, `session`, `mixer`, ...) plus new ones where needed (`midi`, `score`, `step`, `sampler`, `drum`, `smart`, `tempo`). Rows left out use `x <reason>`: keypad (`𝍖`), pointer/mouse, no key, typing keys, shifted symbols with no Key name, modifier-only. Contexts are named after the Apple page (`piano_roll`, `score`, `mixer`, `browser`, ...).

- **Task 3:** Global Commands, Global Control Surfaces Commands, Various Windows, Windows Showing Audio Files.
- **Task 4:** Main Window Tracks and Various Editors, Various Editors, Views Showing Time Ruler, Views Showing Automation, Main Window Tracks, Live Loops Grid, Mixer.
- **Task 5:** MIDI Environment, Piano Roll, Score Editor, Event Editor, Step Editor, Step Sequencer, Project Audio, Audio File Editor, Smart Tempo Editor.
- **Task 6:** Browser, Sampler, Drum Machine Designer, Step Input Keyboard, Smart Controls, Tool Menu, Control Surface Install Window; then `python3 -I tools/coverage/sync.py --final`; `every_logic_row_is_decided` passes; commit `test: every Logic row is decided`.

### Task 7: Cross-DAW tests, report, docs

**Files:** Modify `crates/mapper-core/tests/cross_daw.rs`, `tools/coverage/report.py`, `README.md`, `CLAUDE.md`, `docs/customizing.md`, `docs/architecture.md`, `docs/coverage.md` (generated), `docs/reaper-export.md` if Logic changes anything there.

- [ ] **Step 1: Failing test first.** In `cross_daw.rs` generalise `every_live_global_key_resolves_in_reaper_to_the_right_thing` into `every_global_key_resolves_in_every_other_daw` over all ordered pairs of the three presets (base ≠ target): same expectations (PassThrough if the chord is identical, `Emit(target chord)` if the target has a key, `Unavailable(action)` if unsupported). Add `logic_only_key_is_swallowed_in_reaper` and `a_shared_action_sends_logics_own_key` using one pair you check by hand in the data. Run it: expect FAIL only where the test or data is wrong; fix the cause.
- [ ] **Step 2: Extend `report.py`** with Logic: totals, excluded rows with reasons, doubts, scoped keys, per-DAW one-sided lists, and a three-way "keys in all three" count. Regenerate `docs/coverage.md`.
- [ ] **Step 3: Docs.** README: three DAWs have full coverage; Logic version "from Apple's guide, not checked in the real app". `docs/customizing.md`: new action count and groups. `docs/architecture.md`: `data/sources/logic-pro-mac.json`, `data/coverage/logic.json`. `CLAUDE.md`: test count, Logic row in "Known gaps" now says "Logic keys come from Apple's guide, not the real app", add the `decide.py logic` to the data-change steps and the Logic page list to `tools/README.md`.
- [ ] **Step 4: Run** `cargo test --workspace`; confirm idempotence (`sync.py --final` and `report.py` change nothing); commit `docs: Logic coverage report and guides`.

### Final review

After Task 7: one fresh whole-branch review (most capable model), fix pass for Critical and Important, collect `Ruling:` lines. Then ask the user before any push or merge.
