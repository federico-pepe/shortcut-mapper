# Saved presets Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let a tester save the current keys under a name, switch between saved presets from the **Load Preset** drop-down and a **Preset** menu bar submenu, and share a preset by copying its file.

**Architecture:** A new OS-free module `mapper-cli/src/presets.rs` owns the folder `keymaps/` (names, list, save, load, rename, delete). `AppCore` adds commands and an `active_preset` setting, and writes edits through to the active preset. The page and the tray only render `state` and send commands.

**Tech Stack:** Rust (`mapper-cli`, `mapper-tray`), the web page in `crates/mapper-tray/ui/`, `serde_json`.

**Spec:** `docs/superpowers/specs/2026-12-21-saved-presets-design.md`

## Global Constraints

- `usermap.json` stays the active map. The engine and `mapper-cli run` are unchanged.
- Every write goes through `AppCore::commit_usermap` (build profiles, save, send) or `save_atomic`.
- Names: letters, digits, spaces, `-`, `_`; 1 to 60 characters; two names that differ only in case are the same name.
- The page holds no rules (`CLAUDE.md`). No new drop-down: reuse **Load Preset**. The submenu is called **Preset**.
- Tests that touch the config folder use a temp folder. Run the whole suite before each commit. Commit trailer: `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Review Focus

- A hand-copied file with a key conflict: switching fails with both action names, and the file, the engine and `active_preset` stay as they were (Task 2).
- A file in `keymaps/` that is not JSON, or has a different `name` than its file: it is listed with a problem and does not break the list (Task 1).
- A name with `/`, `..` or a leading dot: refused (Task 1).
- Deleting or renaming the active preset: `usermap.json` is untouched; `active_preset` follows or clears (Task 2).
- Two edits in a row on an active preset: the file always equals `usermap.json` (Task 2).

---

### Task 1: `presets.rs` (the folder)

**Files:** Create `crates/mapper-cli/src/presets.rs`; modify `crates/mapper-cli/src/lib.rs` (`pub mod presets;`).

**Interfaces:**
- Produces:
  - `pub fn valid_name(name: &str) -> Result<String, String>`: trimmed name, or the reason.
  - `pub struct SavedPreset { pub name: String, pub base: String, pub problem: Option<String> }` (serde `Serialize`).
  - `pub fn list(dir: &Path, vocab: &ActionVocab) -> Vec<SavedPreset>`: sorted by name, case-insensitive; `dir` is the config folder (the module adds `keymaps/`).
  - `pub fn save(dir: &Path, name: &str, json: &str) -> Result<String, String>`: writes `keymaps/<name>.json` with the `name` field set to the name; returns the written JSON. Refuses a name that exists in another case.
  - `pub fn read(dir: &Path, name: &str) -> Result<String, String>`; `pub fn rename(dir, from, to) -> Result<(), String>`; `pub fn delete(dir, name) -> Result<(), String>`.

- [ ] **Step 1: Write failing tests** in `presets.rs`: `valid_name` accepts `My keys-2_x`, refuses empty, 61 characters, `a/b`, `..`, `.hidden`, `a\0b`; `save` then `list` returns the name and base; `save` of `Mine` when `mine` exists is an error; a file `keymaps/bad.json` with text `not json` is listed with `problem: Some(..)`; a file whose JSON `name` differs from its file name is listed under the file name; `rename` moves the file and rewrites its `name` field; `delete` removes it; `read` of a missing name is an error.
- [ ] **Step 2:** Run `cargo test -p mapper-cli presets` and see it fail.
- [ ] **Step 3:** Implement. Use `crate::edit::save_atomic` for writes; set the `name` field with `serde_json`. A listed problem comes from `UserMap::load`.
- [ ] **Step 4:** Run `cargo test -p mapper-cli presets`: pass.
- [ ] **Step 5:** Commit `feat(presets): the keymaps folder`.

### Task 2: `AppCore` commands

**Files:** Modify `crates/mapper-cli/src/app.rs`.

**Interfaces:**
- Consumes: Task 1 functions; `commit_usermap`, `read_settings`, `write_setting`.
- Produces: commands `save_preset {name}`, `switch_preset {name}`, `rename_preset {name, to}`, `delete_preset {name}`; `state` gains `presets: [{name, base, problem}]` and `active_preset: string|null`; a pub `fn preset_names(&self) -> (Vec<String>, Option<String>)` for the tray.
- Behavior: `commit_usermap` also writes `keymaps/<active>.json` when a saved preset is active (and that file exists). `load_preset` (DAW keys) clears `active_preset`. `switch_preset` builds first, then commits, then sets the setting. `state.customized` is false while a saved preset is active.

- [ ] **Step 1: Write failing tests** (fixture helpers already in `app.rs` tests): save then `state` lists it and `active_preset` equals it; edit with an active preset updates both files byte for byte; edit with none active creates no file; switch to a saved preset sends profiles on `f.rx` and writes `usermap.json`; switch to a copied file whose overrides give two actions the same key returns `ok:false`, with both action names in the error, and file, channel and setting unchanged; switching away from an unsaved customized map is refused unless the request has `"discard": true`, and then writes `usermap.backup.json`; switching away from an active saved preset needs no flag and writes no backup; rename of the active preset updates `active_preset`; delete of the active preset clears it and leaves `usermap.json`; `load_preset` clears `active_preset`.
- [ ] **Step 2:** Run `cargo test -p mapper-cli app::` and see them fail.
- [ ] **Step 3:** Implement. Reply errors use the existing `fail(...)` helper.
- [ ] **Step 4:** Run the whole suite: pass.
- [ ] **Step 5:** Commit `feat(app): saved presets commands`.

### Task 3: The page

**Files:** Modify `crates/mapper-tray/ui/app.js`, `style.css` if needed.

- [ ] **Step 1:** In `fillKeys`, add a group "My presets" (an `optgroup`) above the DAW keys, one option per `state.presets` (a problem preset is disabled and shows its reason in the label), selected when `state.active_preset` equals it; add a last option "Save current keys as…".
- [ ] **Step 2:** `chooseKeys`: a saved preset sends `switch_preset` (with `discard` after the existing "Replace my changes" dialog when `state.customized`); "Save current keys as…" shows an inline name field in the notice area and sends `save_preset`; show the reply error in `message`.
- [ ] **Step 3:** While `state.active_preset` is set, show **Rename** and **Delete** buttons next to the drop-down (a small inline field for the new name; delete asks first).
- [ ] **Step 4:** Check by hand with `cargo run -p mapper-tray` and a temp `SHORTCUT_MAPPER_HOME`: save, switch, rename, delete, a dropped-in file, a bad file. The engine does not start without a map and permissions, so no key listener runs.
- [ ] **Step 5:** Commit `feat(ui): saved presets in the Load Preset list`.

### Task 4: The Preset submenu

**Files:** Modify `crates/mapper-tray/src/main.rs`.

- [ ] **Step 1:** Add a `Submenu` "Preset" between **Edit shortcuts…** and **Open config folder**, filled from `AppCore::preset_names()`: one `CheckMenuItem` per preset (check on the active one), or a disabled "No saved presets".
- [ ] **Step 2:** A `UserEvent::PresetsChanged` rebuilds the items. The existing five-second thread sends it when the list or the active name changed since the last look (a pure helper `presets_changed(last: &(Vec<String>, Option<String>), now: &(..)) -> bool`, with a unit test).
- [ ] **Step 3:** Choosing an item calls `switch_preset` through `tray_command`; on error it shows the reason as a notice. An open editor window refreshes (`window.__refresh`).
- [ ] **Step 4:** Run the whole suite; build the app; start it with a temp home and check the submenu by eye.
- [ ] **Step 5:** Commit `feat(tray): Preset submenu`.

### Task 5: Docs

**Files:** `docs/customizing.md` (a "Share your keymap" section: copy `keymaps/<name>.json`), `docs/beta-checklist.md` (lines for save, switch, rename, delete, share by copying, a bad file, the submenu), `CLAUDE.md` (test count; one line on `keymaps/` and `active_preset`), `docs/roadmap.md` (phase 2: share is done; updates, launch at login and the Edit menu remain), the spec's status line.

- [ ] **Step 1:** Edit the files. Keep language simple.
- [ ] **Step 2:** Run the suite, commit `docs: saved presets`, open one PR for Tasks 1 to 5, wait for CI, merge.
