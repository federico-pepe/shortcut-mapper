# Universal DAW Shortcut Mapper: Design

Status: approved and built (macOS MVP, 2026-12-18). Source: HANDOFF.md plus the kickoff conversation. For how to use and change the result, see `README.md` and `docs/`.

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

- **Keys are named by what is printed on the keycap, resolved through the active keyboard layout** (revised 2026-12-18; the original rule was "match by hardware keycode, not character"). Non-printing keys (Space, Enter, Tab, arrows, F-keys, Escape, Delete, Home) are physical. Printable keys (letters, digits, punctuation) in presets and user maps name a *character* (`z`, `minus`, `plus`); the platform layer converts to and from the physical key using the layout that is active when the key is pressed or emitted. Why: shortcuts in DAW manuals are written as characters, and DAWs match characters, so a US-position table breaks on punctuation under the Italian - Pro layout (its `-` key sits at the US `/` position, `+` at the US `]` position) and on QWERTZ/AZERTY letters. Letters and digits already match on Italian - Pro.
  - **Input:** keycode -> character produced with no modifiers under the active layout -> key name. A keycode with no named character (dead or unnamed keys) passes through untouched.
  - **Output:** key name -> keycode under the active layout. If the character is not on a plain key, try it with Shift; if it still cannot be produced, the action is reported as unavailable (the same one-time notice as an unsupported action) and the key is swallowed.
  - The layout is re-read when it changes, not once at start-up.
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
   - `InputHook`: capture key events (keycode, modifiers, and the key's character under the active layout), with the ability to suppress.
   - `Emitter`: send synthetic keystrokes, **tagged** so the hook ignores them, translating each key name through the active layout.
   - `Layout` (new): converts between key names and physical keycodes for the active layout; macOS uses `UCKeyTranslate`.
   - `ActiveApp`: identify the frontmost application.
   - `Focus` (best effort): detect text-field focus.
   - `MenuInvoker`: fallback to invoke a menu item (macOS Accessibility API first).
3. **Shell:** a CLI for the prototype (run, validate, export, list actions); a tray icon with on/off and pause toggle next; a Tauri settings UI later.

### Data

- **Action vocabulary:** one JSON file of about 100-150 IDs (`transport.play_stop`, `clip.split`, ...). The MVP implemented about 30; the full-coverage work grew it to 400+ (see `docs/coverage.md`).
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
- About 30 actions in the MVP (later grown, see above): transport, track create/delete, basic edit (split, duplicate, undo/redo, save), zoom.
- CLI first, then tray with on/off and pause.
- Reaper keymap export.
- Resolver tests driven by fixtures (key -> action -> output).
- Each preset default is verified against the DAW's current official documentation, not memory.

## Left to the builder

Rust crate layout and key-code table design, exact JSON Schema contents, the chord/context syntax, how fixtures are organized, the text-field detection heuristic, and the preset update/download mechanism.

## Open items (not blocking the MVP)

- Characters that need Option (e.g. `[` on Italian - Pro) are not produced by the Shift fallback; they are reported unavailable until we decide whether to add Option to the fallback.
- Live's zoom shortcuts are written as `Cmd+` and `Cmd-` in the manual; the presets will name the `plus` and `minus` characters.

- Preset distribution (repo of versioned JSON files vs bundled-only) once release is considered.
- Windows and Linux timelines; Linux starts with X11.
- Re-scan or import of a user's customized DAW keymap.
- Logic Pro: bundle ID (`com.apple.logic10`) and shortcuts are not yet checked in the real app.
- Native export for other DAWs (Cubase, Logic, Studio One).

## Calls I made (flag any you disagree with)

- Character-based key naming with layout translation at the macOS boundary (Approach A, chosen by the user on 2026-12-18) replaces pure hardware-keycode matching.

- Plain JSON with `note` fields rather than JSONC/JSON5.
- Presets as data files separate from the binary, keyed by platform and DAW version range.
- Tagged synthetic events as the loop-prevention mechanism.
- CLI before tray before Tauri UI.
- Reaper export result: a keymap file adds keys but cannot remove Reaper's defaults, and shifted chords need the virtual-key bit. Details in `docs/reaper-export.md`.
