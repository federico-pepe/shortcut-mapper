# Your own Reaper keys Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans (native).

**Goal:** Fill Reaper's no-default-key gaps from the tester's own `reaper-kb.ini`.
**Architecture:** parser and overlay in `mapper-core`; reading, live refresh and editor display in `mapper-cli`/`mapper-tray`.
**Tech Stack:** Rust, plain JS page.
**Spec:** `docs/superpowers/specs/2026-12-19-local-reaper-keys-design.md`

## Global Constraints
- Never edit a built-in preset; overlay in memory only. Option A: only `Binding::Unsupported` entries are filled.
- Tests must not read the real `~/Library/Application Support/REAPER`. Stage explicit paths; never `examples/usermap-swap.json`. Commit trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Review Focus
1. A key the tester bound over a Reaper default or a menu fallback is NOT used.
2. A garbled or huge file never breaks loading (lines skipped, no panic).
3. A key in the file can never make `Profile::build` fail.
4. The file is re-read when it changes and an unchanged file causes no reload.
5. No file contents reach activity log, diagnostics or errors.

### Task 1: Parse and overlay (mapper-core)
**Files:** Create `crates/mapper-core/src/reaper_keymap.rs`; modify `crates/mapper-core/src/lib.rs`, `crates/mapper-core/src/export/reaper.rs` (`ReaperCommands::iter`).
**Interfaces:** `parse_keymap(&str) -> BTreeMap<u32, Chord>`; `local_keys(&ReaperCommands, &BTreeMap<u32, Chord>) -> BTreeMap<ActionId, Chord>`; `overlay_gaps(&Preset, &BTreeMap<ActionId, Chord>) -> (Preset, BTreeSet<ActionId>)` (the set names the filled actions).
- [ ] Tests: `parse_reads_the_users_metronome_line` (`KEY 0 79 40364 0` → o); round trip `parse(export_reaper line of reaper_key(chord)) == chord` for letters, digits, punctuation, F-keys, arrows, Space with every modifier mix; `parse_skips_other_sections_and_garbage` (section 1, `SCR`, `ACT`, comments, bad numbers, unknown mod bits, mouse-like codes); `first_binding_per_command_wins`.
- [ ] Tests: `overlay_fills_only_unsupported` (Keys and Fallback entries unchanged, Unsupported with a local key becomes Keys, reported in the returned set); `local_keys_needs_a_command_id`.
- [ ] Implement; commit `feat(core): read the tester's own Reaper keys`.

### Task 2: Use them (mapper-cli)
**Files:** `crates/mapper-cli/src/lib.rs`, `app.rs`, `catalogue.rs`, `main.rs` if needed.
**Interfaces:** `pub type LocalKeys = HashMap<String, BTreeMap<ActionId, Chord>>`; `reaper_keymap_path() -> Option<PathBuf>`; `read_local_keys(path: Option<&Path>, vocab) -> LocalKeys`; `build_profiles(json, presets, vocab, local: &LocalKeys)`; `AppCore::set_local_keys_path(Option<PathBuf>)`, `AppCore::refresh_local_keys() -> bool`; `Native::Key { key, local }`.
- [ ] Tests: `build_profiles_uses_the_local_key_for_a_gap` (Live base, Reaper target: pressing Live's `o` resolves to Emit(o) via local key; without local → Unavailable); `a_local_key_never_creates_a_conflict` (local key equal to another user key still builds); `a_default_key_is_not_replaced_by_a_local_one`.
- [ ] Tests (app.rs): `refresh_local_keys_reloads_only_when_the_file_changed` (temp kb file; first call true and sends profiles; second false and sends nothing; rewrite file → true); `catalogue_marks_local_keys` (`native.local == true` for the metronome in reaper); `a_missing_or_broken_file_is_fine`.
- [ ] Implement; `load_all` reads the default path; commit `feat(cli): send the tester's own Reaper keys for actions Reaper has no default key for`.

### Task 3: Tray, page, docs
**Files:** `crates/mapper-tray/src/main.rs`, `ui/app.js`, `docs/customizing.md`, `docs/beta-checklist.md`, `CLAUDE.md`.
- [ ] Tray: `core.set_local_keys_path(reaper_keymap_path())` at start and a 5-second thread calling `refresh_local_keys()`.
- [ ] Page: `nativeText` adds " (your own Reaper key)" when `n.local`.
- [ ] Docs, checklist lines, test count; `cargo test --workspace`; `tools/app/bundle.sh`; commit `feat(app): show and follow the tester's own Reaper keys`.
