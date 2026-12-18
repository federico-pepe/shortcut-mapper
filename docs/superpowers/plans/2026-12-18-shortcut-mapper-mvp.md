# Shortcut Mapper MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A macOS background tool that maps a user's personal shortcuts to DAW actions across Ableton Live, Logic Pro and Reaper, with a platform-neutral Rust core ready for Windows and Linux.

**Architecture:** A pure, OS-free core crate (action vocabulary, presets, user layer, resolver, exporters) driven by a small platform trait (`InputHook`, `Emitter`, `ActiveApp`, `Focus`, `MenuInvoker`). macOS is the only platform implementation in this plan. Shell is a CLI first, then a tray icon.

**Tech Stack:** Rust (stable), cargo workspace, `serde`/`serde_json`, `jsonschema`, `clap`, `thiserror`; macOS: `core-graphics`, `objc2`/`objc2-app-kit`, `accessibility-sys`; `tray-icon` for the tray.

**Spec:** `docs/superpowers/specs/2026-12-18-shortcut-mapper-design.md`

## Global Constraints

- Match keys by hardware keycode (physical key identity), never by character, so non-US layouts work.
- Act only when a supported DAW is frontmost; otherwise pass every key through untouched.
- Do not intercept while a text field has focus, or while paused.
- Config and presets are JSON validated by JSON Schema; no YAML. Optional `note` fields replace comments.
- Built-in presets are never edited in place; user changes live in a separate user-map file layered on top.
- Resolution order: user override, then base preset for the frontmost DAW, then pass-through.
- Synthetic keystrokes the tool emits are tagged and ignored by its own hook.
- Presets are per DAW, per platform, per DAW version range. Every default shortcut is verified against the DAW's current official documentation, not memory.
- `mapper-core` has no OS dependencies and no `cfg(target_os)`.
- MVP is macOS only, about 30 actions, DAWs: Live, Logic Pro, Reaper. Out of scope: MIDI, chords/sequences, marketplace, Wayland, signing.

## Review Focus

- Auto-repeat: a held remapped key repeats the output; key-up of a suppressed key-down is also suppressed (never a stray key-up).
- Modifier-only presses (Cmd, Shift alone) pass through and never trigger or break an action.
- Two actions mapped to the same user key: validation error naming both actions, not silent last-wins.
- User override sets an action to a key that is also another action's key: reported as a conflict.
- macOS disables an event tap that is slow or when permission is revoked: the tap is re-enabled or the tool exits with a clear message, never silently stops remapping.
- Non-US layout (Italian): a chord is stored by physical key, so `cmd+z` is the same physical key regardless of layout.

## File Structure

```
Cargo.toml                         workspace
schemas/{actions,preset,usermap}.schema.json
data/actions.json                  action vocabulary
data/presets/<daw>/<platform>.json built-in presets
crates/mapper-core/                key.rs chord.rs actions.rs preset.rs usermap.rs resolver.rs export/reaper.rs
crates/mapper-platform/            traits.rs fake.rs (test double) engine.rs
crates/mapper-macos/               hook.rs emitter.rs active_app.rs focus.rs menu.rs permissions.rs
crates/mapper-cli/                 main.rs
crates/mapper-tray/                main.rs
tests/fixtures/                    resolver fixtures (JSON)
```

---

### Task 1: Toolchain and workspace scaffold

**Files:** Create `Cargo.toml`, `crates/*/Cargo.toml`, `crates/*/src/lib.rs` (or `main.rs`), `rust-toolchain.toml` (stable), update `.gitignore`.

**Interfaces:** Produces: workspace with crates `mapper-core`, `mapper-platform`, `mapper-macos`, `mapper-cli`, `mapper-tray`; `mapper-core` depends on nothing OS-specific.

- [ ] **Step 1: Install Rust.** `cargo` is not installed. Ask the user before installing, then run `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y`. Verify `cargo --version`.
- [ ] **Step 2: Create the workspace and five empty crates.** `mapper-macos` and `mapper-tray` are gated with `#[cfg(target_os = "macos")]` at crate root.
- [ ] **Step 3: Verify.** Run `cargo build --workspace`; expected: success.
- [ ] **Step 4: Commit** `chore: scaffold cargo workspace`.

### Task 2: Physical keys and chords

**Files:** Create `crates/mapper-core/src/key.rs`, `chord.rs`; Test: same files (`#[cfg(test)]`).

**Interfaces:** Produces:
- `enum Key` (physical keys named like the W3C `KeyboardEvent.code` set: `KeyA`..`KeyZ`, `Digit0`..`Digit9`, `Space`, `Enter`, `Tab`, `Backspace`, `Delete`, `Escape`, arrows, `F1`..`F20`, `Minus`, `Equal`, `BracketLeft`, `BracketRight`, `Comma`, `Period`, `Slash`, `Backslash`, `Semicolon`, `Quote`, `Backquote`).
- `struct Mods(u8)` bitflags `CMD, CTRL, ALT, SHIFT`.
- `struct Chord { key: Key, mods: Mods }` with `Chord::parse(&str) -> Result<Chord, ChordError>` and `Display` that round-trips.

- [ ] **Step 1: Failing tests:** `parses_cmd_shift_s` (`"cmd+shift+s"` == `Chord{KeyS, CMD|SHIFT}`), `modifier_order_is_irrelevant` (`"shift+cmd+s"` equals it), `display_round_trips_for_every_key`, `rejects_unknown_key` (`"cmd+nope"` is `Err(ChordError::UnknownKey)`), `rejects_modifier_only` (`"cmd"` is `Err(ChordError::NoKey)`), `rejects_empty`.
- [ ] **Step 2: Run** `cargo test -p mapper-core chord`; expect FAIL.
- [ ] **Step 3: Implement** the types above. Aliases accepted when parsing: `cmd`/`command`/`meta`, `ctrl`/`control`, `alt`/`option`/`opt`, letters/digits by their plain name. Canonical `Display` order: `cmd+ctrl+alt+shift+<key>`.
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat(core): physical keys and chord parsing`.

### Task 3: Action vocabulary

**Files:** Create `data/actions.json`, `schemas/actions.schema.json`, `crates/mapper-core/src/actions.rs`.

**Interfaces:** Produces: `struct ActionId(String)`, `struct ActionVocab`, `ActionVocab::load(&str) -> Result<ActionVocab, VocabError>`, `ActionVocab::contains(&ActionId) -> bool`, `ActionVocab::all() -> impl Iterator<Item=&ActionDef>`; `ActionDef { id, label, category }`.

- [ ] **Step 1: Failing tests:** `loads_bundled_vocab` (include_str of `data/actions.json`, at least 30 actions), `ids_are_dotted_lowercase` (regex `^[a-z]+(\.[a-z_]+)+$` for all), `rejects_duplicate_ids`, `contains_known_and_rejects_unknown`.
- [ ] **Step 2: Run** `cargo test -p mapper-core actions`; expect FAIL.
- [ ] **Step 3: Write `data/actions.json`** with these 30 MVP actions: `transport.play_stop`, `transport.record`, `transport.loop_toggle`, `transport.rewind`, `transport.metronome_toggle`, `track.new_audio`, `track.new_midi`, `track.delete`, `track.duplicate`, `track.mute`, `track.solo`, `track.arm`, `clip.split`, `clip.duplicate`, `clip.delete`, `clip.consolidate`, `clip.quantize`, `edit.undo`, `edit.redo`, `edit.cut`, `edit.copy`, `edit.paste`, `edit.select_all`, `file.save`, `file.new`, `file.open`, `view.zoom_in`, `view.zoom_out`, `view.toggle_browser`, `view.toggle_mixer`. Then the schema and `actions.rs`.
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat(core): action vocabulary`.

### Task 4: Presets and user map with layering

**Files:** Create `schemas/preset.schema.json`, `schemas/usermap.schema.json`, `crates/mapper-core/src/preset.rs`, `usermap.rs`.

**Interfaces:**
- Consumes: `Chord`, `ActionVocab`, `ActionId`.
- Produces:
  - `struct Preset { daw, version, platform, actions: Map<ActionId, Binding> }`
  - `enum Binding { Keys{chord: Chord, context: Option<String>}, Fallback(Fallback), Unsupported{note: Option<String>} }`
  - `enum Fallback { Menu{ path: Vec<String> } }`
  - `struct UserMap { name, base, overrides: Map<ActionId, Chord> }`
  - `Preset::load(&str, &ActionVocab) -> Result<Preset, PresetError>` (rejects unknown action IDs and schema violations)
  - `UserMap::load(&str, &ActionVocab) -> Result<UserMap, UserMapError>`
  - `struct Profile { user_keys: Map<Chord, ActionId>, preset: Preset }` built by `Profile::build(&UserMap, Preset, &ActionVocab) -> Result<Profile, ProfileError>`. The user's key for an action is the override if present, else the base preset's own chord for it (so an untouched map is a no-op).

- [ ] **Step 1: Failing tests:** `preset_rejects_unknown_action_id`, `preset_rejects_schema_violation`, `preset_accepts_menu_fallback_and_unsupported`, `usermap_override_replaces_base_key`, `unmodified_usermap_maps_each_key_to_itself`, `duplicate_user_key_is_conflict_error` (error names both actions), `override_colliding_with_other_action_is_conflict`.
- [ ] **Step 2: Run** `cargo test -p mapper-core preset usermap`; expect FAIL.
- [ ] **Step 3: Implement** types and `Profile::build`. Validate JSON against the schema with `jsonschema` before deserializing so errors point at the JSON path.
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat(core): presets, user map and layering`.

### Task 5: Resolver

**Files:** Create `crates/mapper-core/src/resolver.rs`, `tests/fixtures/resolver/*.json`.

**Interfaces:**
- Consumes: `Profile`, `Chord`, `Binding`.
- Produces:
  - `struct KeyInput { chord: Chord, is_down: bool, is_repeat: bool }`
  - `struct Env { daw: Option<String>, context: Option<String>, text_focus: bool, paused: bool }`
  - `enum Outcome { PassThrough, Suppress, Emit(Chord), RunFallback(Fallback) }`
  - `struct Resolver { profiles: Map<String, Profile> }`, `Resolver::resolve(&mut self, &KeyInput, &Env) -> Outcome`.
  - `Resolver` tracks suppressed-key-down state so the matching key-up is also suppressed.

- [ ] **Step 1: Failing tests (fixture-driven plus named):** `passes_through_when_no_daw`, `passes_through_when_paused`, `passes_through_when_text_focus`, `emits_native_chord_for_mapped_key`, `repeat_emits_again`, `key_up_of_suppressed_down_is_suppressed`, `unmapped_key_passes_through`, `unsupported_action_suppresses_without_emit`, `menu_fallback_returns_run_fallback`, `context_scoped_binding_only_matches_that_context`, `lone_modifier_passes_through`.
- [ ] **Step 2: Run** `cargo test -p mapper-core resolver`; expect FAIL.
- [ ] **Step 3: Implement** `Resolver::resolve`. Emit/Suppress cases also record the key in the suppressed set for its key-up.
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat(core): key to action to native-key resolver`.

### Task 6: Built-in presets for Reaper, Live, Logic

**Files:** Create `data/presets/{reaper,ableton-live,logic-pro}/macos.json`; Test: `crates/mapper-core/tests/bundled_presets.rs`.

**Interfaces:** Consumes `Preset::load`, `ActionVocab`.

- [ ] **Step 1: Failing test:** `bundled_presets_load_and_cover_vocab` loads each file with the bundled vocab and asserts every one of the 30 MVP actions is present as `Keys`, `Fallback` or `Unsupported` (none missing).
- [ ] **Step 2: Run** `cargo test -p mapper-core bundled_presets`; expect FAIL.
- [ ] **Step 3: Write the three presets.** For each action, find the shortcut in the DAW's current official manual (Reaper: the REAPER user guide / default keymap; Live: the Ableton Live manual's keyboard shortcuts appendix; Logic: Apple's Logic Pro key commands reference). Record the doc URL and version in the preset's `note`. Where the docs give no default shortcut, use a menu `Fallback` or `Unsupported`. Do not fill values from memory; if a value can't be verified, mark it `Unsupported` with a note saying so.
- [ ] **Step 4: Run** the test; expect PASS.
- [ ] **Step 5: Commit** `feat(data): reaper, live and logic macOS presets`.

### Task 7: Platform traits, fake platform and engine

**Files:** Create `crates/mapper-platform/src/{traits.rs,fake.rs,engine.rs}`.

**Interfaces:**
- Consumes: `Resolver`, `KeyInput`, `Env`, `Outcome`.
- Produces:
  - `trait ActiveApp { fn frontmost(&self) -> Option<AppId>; }` with `struct AppId(String)` (bundle id on macOS)
  - `trait Focus { fn text_focused(&self) -> bool; }`
  - `trait Emitter { fn emit(&self, chord: Chord, is_down: bool); }` (events tagged)
  - `trait MenuInvoker { fn invoke(&self, app: &AppId, path: &[String]) -> Result<(), MenuError>; }`
  - `trait InputHook { fn run(&mut self, handler: &mut dyn FnMut(KeyInput) -> HookDecision); }`, `enum HookDecision { Pass, Suppress }`
  - `struct Engine` wiring these plus `Resolver`, a `paused: AtomicBool`, and `app_to_daw: Map<AppId, String>`; `Engine::handle(&mut self, KeyInput) -> HookDecision`.
  - `FakePlatform` implementing all traits, recording emitted chords.

- [ ] **Step 1: Failing tests (using `FakePlatform`):** `mapped_key_in_daw_emits_and_suppresses`, `key_outside_daw_passes`, `fallback_invokes_menu`, `emitted_tagged_events_are_ignored` (feed an input flagged `synthetic: true`; expect `Pass` and no emit), `pause_toggle_stops_remapping`.
- [ ] **Step 2: Run** `cargo test -p mapper-platform`; expect FAIL.
- [ ] **Step 3: Implement** traits, fake and `Engine::handle`. Add `synthetic: bool` to `KeyInput` (update Task 5 construction sites).
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat(platform): platform traits and engine`.

### Task 8: macOS hook, emitter, active app

**Files:** Create `crates/mapper-macos/src/{hook.rs,emitter.rs,active_app.rs,permissions.rs,keymap.rs}`.

**Interfaces:**
- Consumes: the traits from Task 7, `Key`, `Chord`.
- Produces: `MacHook`, `MacEmitter`, `MacActiveApp` implementing the traits; `fn keycode_to_key(u16) -> Option<Key>` and `fn key_to_keycode(Key) -> u16` (ANSI virtual keycodes, physical identity); `fn check_permissions() -> PermissionStatus { accessibility: bool, input_monitoring: bool }`.

- [ ] **Step 1: Failing unit tests:** `keycode_round_trips_for_every_key`, `emitter_events_carry_tag` (build the CGEvent without posting; assert the user-data field equals the tool's tag constant).
- [ ] **Step 2: Run** `cargo test -p mapper-macos`; expect FAIL.
- [ ] **Step 3: Implement.** Hook: `CGEventTap` at `kCGSessionEventTap`, head-insert, listening to key down/up/flags-changed; on `TapDisabledByTimeout`/`ByUserInput` re-enable the tap and log it; mark events whose source user-data equals the tag as `synthetic`. Emitter posts tagged CGEvents. ActiveApp uses `NSWorkspace.frontmostApplication.bundleIdentifier`. If permissions are missing, `run` returns an error naming the missing permission instead of silently doing nothing.
- [ ] **Step 4: Run** the unit tests; expect PASS. **Manual check** (macOS GUI, needs permissions): `cargo run -p mapper-cli -- run --usermap examples/usermap.json` with Reaper frontmost; a remapped key performs the native action and the original key does nothing; in TextEdit nothing is remapped.
- [ ] **Step 5: Commit** `feat(macos): event tap, emitter and active-app detection`.

### Task 9: CLI

**Files:** Create `crates/mapper-cli/src/main.rs`, `examples/usermap.json`; Test: `crates/mapper-cli/tests/cli.rs`.

**Interfaces:** Produces subcommands: `validate <file>` (preset or usermap; exit code 0/1 with JSON path errors), `list-actions`, `run --usermap <file> [--presets <dir>]`, `export reaper --usermap <file> --out <path>` (wired in Task 12), `pause`/`resume` via a control file in the user config dir.

- [ ] **Step 1: Failing tests (assert_cmd):** `validate_accepts_bundled_preset`, `validate_rejects_bad_preset_with_path`, `list_actions_prints_30_ids`, `run_without_permissions_prints_actionable_error` (macOS only, gated).
- [ ] **Step 2: Run** `cargo test -p mapper-cli`; expect FAIL.
- [ ] **Step 3: Implement** with `clap`. User data dir: `~/Library/Application Support/shortcut-mapper/` on macOS; `usermap.json` there is the default. Bundled data is embedded with `include_str!`; a `--presets` dir, if given, overrides bundled presets of the same DAW.
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat(cli): validate, list-actions and run`.

### Task 10: Menu-item fallback (macOS Accessibility)

**Files:** Create `crates/mapper-macos/src/menu.rs`.

**Interfaces:** Consumes `MenuInvoker`. Produces `MacMenuInvoker`.

- [ ] **Step 1: Failing test:** `menu_path_lookup_matches_titles_case_sensitively` against a pure helper `find_path(&MenuTree, &[String]) -> Option<NodeId>` with a fake tree; plus `missing_item_returns_menu_error`.
- [ ] **Step 2: Run** `cargo test -p mapper-macos menu`; expect FAIL.
- [ ] **Step 3: Implement** the pure helper, then the AX walk (`AXUIElementCreateApplication` -> `AXMenuBar` -> children by `AXTitle`) and `AXPress` on the target item.
- [ ] **Step 4: Run** the tests; expect PASS. **Manual check:** a preset binding with `fallback.menu` (`["View","Media Explorer"]` in Reaper) opens the item.
- [ ] **Step 5: Commit** `feat(macos): menu-item fallback via accessibility`.

### Task 11: Text-field focus detection and pause

**Files:** Create `crates/mapper-macos/src/focus.rs`; modify `crates/mapper-platform/src/engine.rs`.

**Interfaces:** Consumes `Focus`. Produces `MacFocus`.

- [ ] **Step 1: Failing test:** `role_is_text_input` for pure helper `is_text_role(&str) -> bool` (true for `AXTextField`, `AXTextArea`, `AXComboBox`, `AXSearchField`; false for `AXButton`, `AXGroup`).
- [ ] **Step 2: Run** `cargo test -p mapper-macos focus`; expect FAIL.
- [ ] **Step 3: Implement** the helper and `MacFocus` using `AXFocusedUIElement` of the system-wide element and `AXRole`. If the query fails or times out, treat as not focused (keys keep working) and log once.
- [ ] **Step 4: Run** the tests; expect PASS. **Manual check:** in Reaper's rename-track dialog typing is not remapped; the CLI `pause` command also stops remapping.
- [ ] **Step 5: Commit** `feat(macos): text-field focus detection`.

### Task 12: Reaper keymap export

**Files:** Create `crates/mapper-core/src/export/reaper.rs`; Test: same file plus `tests/fixtures/export/reaper_expected.ReaperKeyMap`.

**Interfaces:** Consumes `Profile`. Produces `fn export_reaper(&Profile, &ReaperActionTable) -> String` where `ReaperActionTable` maps `ActionId` to Reaper command IDs (data file `data/export/reaper_actions.json`).

- [ ] **Step 1: Look up the `.ReaperKeyMap` format and the numeric command IDs for the 30 actions** in Reaper's official documentation (Actions list / keymap file format). Record sources in the data file's `note`. If a command ID can't be verified, leave that action out of the table and list it in the export report.
- [ ] **Step 2: Failing tests:** `exports_override_as_key_line` (golden file compare for a small user map), `skips_unsupported_and_reports`, `export_is_deterministic`.
- [ ] **Step 3: Run** `cargo test -p mapper-core export`; expect FAIL.
- [ ] **Step 4: Implement** `export_reaper` and the `export reaper` CLI subcommand. **Manual check:** import the generated file in Reaper (Actions > Show action list > Import) and confirm a remapped key performs the action with the tool not running.
- [ ] **Step 5: Run** the tests; expect PASS. **Commit** `feat(export): reaper keymap export`.

### Task 13: Tray app

**Files:** Create `crates/mapper-tray/src/main.rs`.

**Interfaces:** Consumes `Engine`, macOS platform types. Produces a menu bar item with: Enabled toggle, Pause toggle, Open config folder, Quit.

- [ ] **Step 1: Failing test:** `toggle_state_maps_to_engine_flags` against a pure `TrayState` struct (`enabled`, `paused`) and `TrayState::apply(&Engine)`.
- [ ] **Step 2: Run** `cargo test -p mapper-tray`; expect FAIL.
- [ ] **Step 3: Implement** with `tray-icon`; the engine runs on a background thread, the tray on the main thread.
- [ ] **Step 4: Run** the test; expect PASS. **Manual check:** the toggle stops and resumes remapping live.
- [ ] **Step 5: Commit** `feat(tray): menu bar app with enable and pause`.

---

## Self-Review

- **Spec coverage:** action vocabulary (T3), JSON presets/user map/layering (T4), resolver and pass-through rules (T5), built-in presets (T6), tagged emission and engine (T7, T8), macOS permissions and tap recovery (T8), menu fallback (T10), text-field and pause (T11), Reaper export (T12), CLI then tray (T9, T13), cross-platform core boundary (Global Constraints, T7). Not covered by design: Windows/Linux layers, Tauri UI, preset update mechanism, re-scan of customized DAW keymaps (all listed as later in the spec).
- **Type consistency:** `KeyInput` gains `synthetic` in T7 and T5 call sites are updated there. `Outcome::RunFallback(Fallback)` matches `Binding::Fallback`. `AppId` is defined in T7 and used by `MenuInvoker`.
- **Risks to verify early:** T6 and T12 depend on documentation lookups that may leave some actions as `Unsupported`; T8 needs macOS Accessibility and Input Monitoring grants for manual checks.
