# HANDOFF: Universal DAW Shortcut Mapper

## Goal

Build a background tool that lets a user keep **one personal set of keyboard shortcuts across every DAW**. The user presses their own key; the tool figures out which *action* it means, then makes the frontmost DAW perform it (by sending that DAW's native shortcut, or by another route where there is no shortcut).

Motivation: every DAW has its own shortcuts and few allow full customization. Someone who knows Ableton Live's shortcuts is stuck on basic things (new track, split clip, loop) when switching to Logic, Cubase, Reaper, etc.

Core idea: **remap actions, not keys.**

## Architecture

1. **Canonical action vocabulary** (about 100-150 DAW-agnostic IDs), for example:
   `transport.play_stop`, `transport.record`, `transport.loop_toggle`, `track.new_audio`, `track.new_midi`, `track.delete`, `clip.split`, `clip.duplicate`, `edit.undo`, `edit.redo`, `view.zoom_in`, `view.toggle_browser`, `file.save`.
2. **DAW presets** (data files, one per DAW): map each action ID to that DAW's native keystroke, optionally scoped by context (arrangement, piano roll, mixer). Community-contributable.
3. **User map**: action ID -> the key the user wants. Can start from a preset (e.g. "Ableton Live defaults") and be edited.
4. **Runtime**:
   - Detect the frontmost app and select its preset.
   - Intercept the key, resolve it to an action via the user map, look up the target DAW's native shortcut, and emit it (suppress the original key).
   - If the DAW has no shortcut for the action, use a fallback: menu-item invocation via the accessibility API, or DAW scripting (ReaScript, Max for Live, AppleScript).
5. **Native keymap export (preferred where possible)**: for DAWs that import keymaps (Reaper, Cubase, Logic, Studio One), generate their native keymap file from the user map. No hook and zero latency. Use runtime interception only for DAWs that cannot import.

## Key technical points

- Match keys by **hardware keycode**, not character, so non-US layouts (e.g. Italian) work.
- Handle modifier combos and, later, multi-key sequences.
- macOS: CGEventTap (Karabiner-Elements style); needs Accessibility and Input Monitoring permissions. Windows: low-level keyboard hook (AutoHotkey style). macOS first.
- Only act when a supported DAW is frontmost; pass keys through untouched otherwise.
- Do not intercept while the user is typing in a text field (rename dialogs, search boxes). Detect focus where possible or offer a pause toggle.

## Known difficulties

- **No equivalent**: some actions are absent or behave differently in the target DAW. Presets must mark these as `unsupported` or give a fallback.
- **Context sensitivity**: the same key means different things in different views.
- **Users who customized their DAW**: provide a way to re-scan or edit the preset.
- **DAW updates** may change shortcuts: version presets per DAW release.

## Suggested preset schema (draft)

```yaml
daw: reaper
version: "7.x"
platform: macos
actions:
  track.new_audio: { keys: "cmd+t" }
  clip.split:      { keys: "s", context: arrangement }
  transport.loop_toggle: { keys: "r" }
  view.toggle_browser:
    fallback: { type: menu, path: ["View", "Media Explorer"] }
  edit.ripple:     { unsupported: true }
```

User map:

```yaml
name: my-live-style
base: ableton-live
overrides:
  clip.split: "cmd+e"
```

## MVP scope

- Platform: **macOS only**.
- Stack suggestion: Swift (native event tap + menu bar app) or Rust + Tauri. Decide at kickoff.
- ~30 core actions: transport, track creation/deletion, basic edit (split, duplicate, undo/redo, save), zoom.
- DAWs: **Ableton Live, Logic Pro, Reaper**.
- Config in YAML/JSON, plus a minimal UI (menu bar app) to view and edit the user map and toggle the tool on/off.
- Reaper: also implement native keymap export as the first proof of the "export" route.

## Suggested first steps for Claude Code

1. Pick the stack and scaffold the project (menu bar app, config loader).
2. Define the action vocabulary file and the preset/user-map schemas, with validation.
3. Write the three presets for the ~30 core actions (verify each default shortcut against the DAW's current documentation; do not rely on memory).
4. Implement the event tap: frontmost-app detection, key -> action -> native key translation, pass-through otherwise.
5. Add the menu-item fallback via the accessibility API.
6. Add Reaper keymap export.
7. Basic editing UI and tests for the resolver (key -> action -> output) with fixtures.

## Open questions

- Native Swift vs Rust/Tauri?
- Windows support timeline?
- How to ship community presets (repo of YAML files, versioned)?
- How to detect text-field focus reliably so shortcuts are not hijacked while typing?

## Out of scope for now

MIDI controller mapping, Linux, multi-key chord sequences, a preset marketplace.
