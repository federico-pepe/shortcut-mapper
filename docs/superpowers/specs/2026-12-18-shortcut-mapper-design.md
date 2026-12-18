# Universal DAW Shortcut Mapper: Design

Status: draft for approval. Source: HANDOFF.md plus the kickoff conversation (2026-12-18).

## Intent and why

Every DAW has its own shortcuts and few allow full customization. Someone fluent in Ableton Live loses basic muscle memory (new track, split, loop) when switching to Logic, Reaper and others. The tool lets a user keep **one personal set of shortcuts across every DAW** by remapping **actions, not keys**: the user presses their own key, the tool resolves it to a DAW-agnostic action, and the frontmost DAW performs it.

This is a prototype for the author's own use. It may be released later if it works well, so choices should not block that, but release polish (signing, installers, marketplace) is not a goal now.

## Goals

- One personal action-to-key map applied across DAWs.
- Built-in presets per DAW that mirror that DAW's default shortcuts, versioned per DAW release and updatable when a DAW changes.
- Full user customization, layered on top of built-ins, so preset updates never overwrite user changes.
- Presets and user maps are plain JSON that anyone can hand-edit, validated by JSON Schema.
- Cross-platform architecture (macOS, Windows, Linux) from day one; macOS is proven first.

## Non-goals (for now)

MIDI controller mapping, multi-key chord sequences, a preset marketplace, release packaging and signing, Wayland support.

## Anti-goals (a failure even if it technically works)

- Hijacking keys while the user types in a text field or when a non-DAW app is frontmost.
- Editing built-in presets in place (user changes must survive preset updates).
- Key loops or double-firing caused by the tool seeing its own emitted keystrokes.
- A core that only works on one OS.

## Constraints

- Match keys by **hardware keycode**, not character, so non-US layouts (e.g. Italian) work.
- Act only when a supported DAW is frontmost; pass everything else through untouched.
- macOS needs Accessibility and Input Monitoring permissions. Windows hooks cannot see elevated (admin) windows. Wayland blocks global hooks and active-window queries.
- Logic Pro is macOS-only and Live has no Linux build, so presets are per DAW *and* per platform.

## Approaches considered

- **A. One Rust core with thin per-OS input layers** (CGEventTap / Windows low-level hook / evdev+uinput), CLI or tray first, Tauri settings UI later. One codebase for resolver, presets and export; per-OS interception written once each.
- **B. Native per OS** (Swift, C#/C++, C/Rust). Best OS integration, three codebases. Too heavy for a prototype.
- **C. Electron/Node with a global-hook library.** Fastest to show, but such libraries mostly cannot suppress the original key, which is the core requirement.

**Chosen: A** (agreed in conversation), with macOS proven first and Windows/Linux added behind a platform interface.

## Design

### Components

1. **Core (Rust, platform-neutral):** action vocabulary, preset and user-map loading, schema validation, layer merging, resolver (key event + frontmost app + context -> output), native keymap exporters.
2. **Platform layer (trait/interface, one implementation per OS):**
   - `InputHook`: capture key events with hardware keycode and modifiers, with the ability to suppress.
   - `Emitter`: send synthetic keystrokes, **tagged** so the hook ignores them.
   - `ActiveApp`: identify the frontmost application.
   - `Focus` (best effort): detect text-field focus.
   - `MenuInvoker`: fallback to invoke a menu item (macOS Accessibility API first).
3. **Shell:** a CLI for the prototype (run, validate, export, list actions); a tray icon with on/off and pause toggle next; a Tauri settings UI later.

### Data

- **Action vocabulary:** one JSON file of about 100-150 IDs (`transport.play_stop`, `clip.split`, ...). The MVP implements about 30.
- **Built-in presets:** one JSON file per DAW, per platform, per DAW version range, shipped as data separate from the binary so they can be updated without a code release.
- **User layer:** a separate JSON file that names a base preset and overrides individual actions. It is never merged into the built-in file on disk.
- **Resolution order:** user override, then the base preset for the frontmost DAW, then pass-through.

Preset (draft):

```json
{
  "$schema": "https://example.invalid/schemas/preset.v1.json",
  "daw": "reaper",
  "version": "7.x",
  "platform": "macos",
  "actions": {
    "track.new_audio": { "keys": "cmd+t" },
    "clip.split": { "keys": "s", "context": "arrangement" },
    "view.toggle_browser": {
      "fallback": { "type": "menu", "path": ["View", "Media Explorer"] }
    },
    "edit.ripple": { "unsupported": true, "note": "No equivalent in this DAW" }
  }
}
```

User map (draft):

```json
{
  "$schema": "https://example.invalid/schemas/usermap.v1.json",
  "name": "my-live-style",
  "base": "ableton-live",
  "overrides": { "clip.split": "cmd+e" }
}
```

JSON was chosen over YAML for universal tooling, JSON Schema validation and autocomplete, and no YAML parsing quirks. Comments are replaced by optional `note` fields.

### Runtime flow

Key event -> ignore if tagged (our own emission) -> `ActiveApp` selects the preset, or pass through if not a supported DAW -> skip if text-field focus or paused -> look up key in the user map to get an action -> look up that action in the DAW preset -> emit the native keystroke (tagged), or run the fallback, or pass through if `unsupported` -> suppress the original key.

### Native keymap export

For DAWs that import keymaps, generate the native file from the user map instead of intercepting. **Reaper first** as the proof (no hook, zero latency). Candidates later: Cubase, Logic, Studio One.

### MVP scope

- macOS only; Live, Logic Pro, Reaper.
- About 30 actions: transport, track create/delete, basic edit (split, duplicate, undo/redo, save), zoom.
- CLI first, then tray with on/off and pause.
- Reaper keymap export.
- Resolver tests driven by fixtures (key -> action -> output).
- Each preset default is verified against the DAW's current official documentation, not memory.

## Left to the builder

Rust crate layout and key-code table design, exact JSON Schema contents, the chord/context syntax, how fixtures are organized, the text-field detection heuristic, and the preset update/download mechanism.

## Open items (not blocking the MVP)

- Preset distribution (repo of versioned JSON files vs bundled-only) once release is considered.
- Windows and Linux timelines; Linux starts with X11.
- Re-scan or import of a user's customized DAW keymap.

## Calls I made (flag any you disagree with)

- Plain JSON with `note` fields rather than JSONC/JSON5.
- Presets as data files separate from the binary, keyed by platform and DAW version range.
- Tagged synthetic events as the loop-prevention mechanism.
- CLI before tray before Tauri UI.
- Spec not committed because the directory is not a git repo.
