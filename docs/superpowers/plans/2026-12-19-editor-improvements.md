# Editor improvements Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (native). Steps use checkbox syntax.

**Goal:** Key set picker with "My preset", hide-unavailable checkbox, timestamped and clearable activity log.

**Architecture:** All rules in `mapper-cli` (`edit.rs`, `catalogue.rs`, `activity.rs`, `app.rs`); the page only renders and sends requests.

**Tech Stack:** Rust, serde_json, chrono (feature `clock` only), plain JS page.

**Spec:** `docs/superpowers/specs/2026-12-19-editor-improvements-design.md`

## Global Constraints

- Never edit a built-in preset; user changes live in the user map (CLAUDE.md rule 1).
- The page holds no rules. Tests that touch the config folder set `SHORTCUT_MAPPER_HOME` or use a temp dir.
- Commit messages `type(scope): summary`, ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Stage explicit paths; never `examples/usermap-swap.json`.

## Review Focus

1. Loading a preset while a mapped key is held still releases the key (reuses the reload path; unchanged).
2. A failed or unknown-base load leaves `usermap.json` unchanged and writes no backup.
3. The backup is written before the file is replaced, and only when there is something to lose.
4. Clearing the log while the engine thread is pushing never panics or deadlocks (single mutex).
5. A hand-edited log file with old `[HH:MM:SS]` lines is truncated cleanly by Clear.

---

### Task 1: Timestamped, clearable activity log

**Files:** Modify `crates/mapper-cli/Cargo.toml`, `crates/mapper-cli/src/activity.rs`, `crates/mapper-cli/src/app.rs`.

**Interfaces:** Produces `ActivityLog::clear(&self)`; `recent()` lines are `"YYYY-MM-DD HH:MM:SS  message"`; `AppCore` command `activity_clear` → `{ok:true}`.

- [ ] Test `stamp_formats_like_a_console_log`: a `FixedOffset` +01:00 date-time of 2026-12-19 14:03:22 gives `"2026-12-19 14:03:22"`.
- [ ] Test `entries_and_file_lines_carry_a_timestamp`: after `push("hello")`, `recent()[0]` matches `^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d  hello$` (check with manual char tests) and the file line equals it plus `\n`.
- [ ] Test `clear_empties_the_list_and_the_file`.
- [ ] Test (app.rs) `activity_clear_command_empties_the_list`.
- [ ] Update the existing activity tests that compared raw messages.
- [ ] Implement with `chrono` (`default-features = false, features = ["clock"]`); `fn stamp<Tz: TimeZone>(dt: DateTime<Tz>) -> String where Tz::Offset: Display`.
- [ ] Run `cargo test -p mapper-cli`; commit `feat(cli): timestamped activity log with clear`.

### Task 2: Load a DAW's preset ("My preset")

**Files:** Modify `crates/mapper-cli/src/edit.rs`, `crates/mapper-cli/src/app.rs`.

**Interfaces:** Produces `Edit::LoadPreset { base: String }`; `AppCore` command `load_preset {base}` → `{ok}` / `{ok:false,error}`; `state.customized: bool`; file `usermap.backup.json`.

- [ ] Test (edit.rs) `load_preset_sets_the_base_and_clears_overrides_but_keeps_settings`: a map with overrides, an unbound action, `on_unavailable: "pass"`, `pass_keys` → after load, base changed, `overrides` empty, settings intact; result validates.
- [ ] Test (edit.rs) `load_preset_rejects_an_unknown_base`.
- [ ] Test (app.rs) `load_preset_backs_up_a_customized_map_and_reloads_the_engine`: after a `set_key` edit, `load_preset reaper` → `usermap.backup.json` equals the old file, new base is `reaper`, `state.customized` is false, profiles reached the engine channel.
- [ ] Test (app.rs) `load_preset_with_nothing_to_lose_writes_no_backup` and `a_failed_load_changes_nothing` (unknown base: file bytes equal, no backup).
- [ ] Test (app.rs) `state_says_when_the_map_is_customized` (false after setup, true after one edit, false after load).
- [ ] Implement. `customized` = overrides non-empty (use `UserMap` fields; `unbound` counts).
- [ ] Run `cargo test -p mapper-cli`; commit `feat(cli): load a DAW preset as the starting keys`.

### Task 3: Hide unavailable actions

**Files:** Modify `crates/mapper-cli/src/catalogue.rs`, `crates/mapper-cli/src/app.rs`.

**Interfaces:** `catalogue` request accepts `hide_unavailable: bool`; `catalogue::search` unchanged; new `catalogue::available_only(rows: &[Row]) -> Vec<&Row>` or a filter parameter.

- [ ] Test (app.rs) `hide_unavailable_drops_rows_the_shown_daw_lacks`: with `daw: "reaper"`, the row count is less than all rows, every returned row's `native.kind` is not `unavailable`, and a known Live-only action is gone; without the flag the count is the full vocabulary.
- [ ] Test `hide_unavailable_combines_with_a_query`.
- [ ] Implement; commit `feat(cli): hide actions the shown DAW does not have`.

### Task 4: The page, docs and a new build

**Files:** Modify `crates/mapper-tray/ui/app.js`, `crates/mapper-tray/ui/style.css`, `docs/beta-checklist.md`, `docs/customizing.md`, `CLAUDE.md` (test count).

- [ ] Page: a "Keys" dropdown (DAWs + Empty) beside "Show …"; label "My preset (based on X)" when `state.customized`; picking asks in the page first if customized, then calls `load_preset`; "Hide actions this DAW doesn't have" checkbox sends `hide_unavailable`; Activity tab shows the lines and a "Clear all" button.
- [ ] Docs: checklist lines for each feature; `customizing.md` explains the backup file and "My preset"; CLAUDE.md test count from a fresh run.
- [ ] `cargo test --workspace`; `node --check` on `app.js`; rebuild with `tools/app/bundle.sh`; commit `feat(app): key set picker, hide unavailable and activity clear in the editor`.
