# Layout-Aware Keys Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox syntax.

**Goal:** Printable keys in presets and user maps name a character; the macOS layer converts to/from the physical key using the active keyboard layout, so punctuation and non-QWERTY letters work (verified against Italian - Pro).

**Architecture:** A pure `Layout` table in `mapper-macos` is built from an injected `char_for(keycode, shift) -> Option<char>`; a `LayoutProvider` snapshots the real layout on the main thread (TIS is main-thread-only) and refreshes on the input-source-changed notification; hook and emitter only read the shared snapshot.

**Spec:** `docs/superpowers/specs/2026-12-18-shortcut-mapper-design.md` (Constraints: keys named by keycap character)

## Global Constraints

- `mapper-core` stays OS-free; only `Key::Plus` is added there.
- Non-printing keys (Space, Enter, Tab, Backspace, Delete, Escape, Home, arrows, F1-F20) stay physical.
- Layout translation never runs TIS calls on the event-tap thread.
- A key name with no producer on the active layout makes the action unavailable (one-time notice), never a wrong key.

## Review Focus

- Letters/digits behave exactly as before on Italian - Pro (keycodes unchanged).
- Layout switched while running: next key uses the new layout.
- Character produced only with Shift (Italian `=`): emitted with Shift added to the modifiers.
- Unproducible character (Italian `[`): notice, key swallowed, nothing emitted.

---

### Task A: `Key::Plus` and character lookup

**Files:** Modify `crates/mapper-core/src/key.rs`; Test in `chord.rs`.
**Produces:** `Key::Plus` (name `"plus"`).
- [ ] Failing test `parses_plus_as_a_key` (`"cmd+plus"` == `Chord{Plus, CMD}`); run; implement; run.
- [ ] Commit.

### Task B: Pure `Layout` table

**Files:** Create `crates/mapper-macos/src/layout.rs`; modify `keymap.rs` (non-printing keys only).
**Produces:**
- `fn key_for_char(c: char) -> Option<Key>` (letters, digits, `- = [ ] , . / \ ; ' \` +`)
- `struct Layout`; `Layout::build(char_for: &dyn Fn(u16, bool) -> Option<char>) -> Layout`
- `Layout::key_for_keycode(u16) -> Option<Key>` (plain character; non-printing via the static table)
- `Layout::keycode_for(Key) -> Option<(u16, bool)>` (keycode, needs_shift)
- [ ] Tests with fake tables: US (`plus` = shift+0x18, `minus` 0x1B), Italian - Pro from the probe (`minus` -> 0x2C, `plus` -> 0x1E plain, `equal` -> 0x1D shift, `bracketleft` -> None), QWERTZ (`z` at 0x10); non-printing keys unchanged; every non-printing key round-trips.
- [ ] Implement; run; commit.

### Task C: Hook and emitter use the layout; unavailable keys are reported

**Files:** Modify `hook.rs`, `emitter.rs`, `platform.rs`, `crates/mapper-platform/src/{traits,fake,engine}.rs`.
**Produces:** `Emitter::emit(..) -> Result<(), EmitError>` (`EmitError::KeyUnavailable(Key)`); `build_event(chord, is_down, is_repeat, &Layout) -> Result<CGEvent, EmitError>` adding Shift when needed.
- [ ] Failing tests: engine `unproducible_key_is_reported_once_and_swallowed`; emitter `shift_is_added_when_layout_needs_it` and `unproducible_key_is_an_error`.
- [ ] Implement; run suite; commit.

### Task D: Live snapshot, change observer, `layout` command

**Files:** Create `crates/mapper-macos/src/layout_provider.rs`; modify `mapper-cli`, `mapper-tray`.
**Produces:** `LayoutProvider::install_on_main_thread() -> LayoutProvider` (clone-able handle; `snapshot() -> Arc<Layout>`), `mapper-cli layout` printing each printable key's keycode/shift or `unavailable`.
- [ ] CLI test: `layout_command_lists_every_printable_key` (runs on this Mac; asserts `a` present).
- [ ] Implement TIS + `UCKeyTranslate` snapshot, distributed-notification observer; wire CLI (before `run`) and tray (before the event loop).
- [ ] Manual: `mapper-cli layout` shows `minus 0x2c`, `plus 0x1e` on Italian - Pro.
- [ ] Commit.

### Task E: Live zoom presets use characters

**Files:** Modify `data/presets/ableton-live/macos.json`.
- [ ] Change `view.zoom_in` to `cmd+plus`; keep `cmd+minus`; update notes; bundled-preset tests stay green; commit.
