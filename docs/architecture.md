# How it works

This page explains the parts of the code and why they are shaped this way. For the goals and the decisions we took, read the [design doc](superpowers/specs/2026-12-18-shortcut-mapper-design.md).

## The big idea

Most of the code is plain Rust that knows nothing about the operating system. It decides *what should happen*. A small layer per OS does the *touching*: it reads key presses, sends key presses, and asks which app is in front. Because of this split, the rules can be tested on any machine, and Windows and Linux can be added later without changing the rules.

```
 ┌──────────────────────────── mapper-core (no OS code) ───────────────────────────┐
 │  Key, Chord  ·  action list  ·  presets  ·  user map  ·  Profile  ·  Resolver   │
 └───────────────────────────────────────▲─────────────────────────────────────────┘
                                         │ KeyInput in, Outcome out
 ┌──────────────────── mapper-platform (traits + Engine) ──────────────────────────┐
 │  InputHook · Emitter · ActiveApp · Focus · MenuInvoker      Engine · FakePlatform│
 └───────────────────────────────────────▲─────────────────────────────────────────┘
                                         │ implemented by
 ┌────────────────────────── mapper-macos (macOS only) ────────────────────────────┐
 │  event tap · emitter · layout (TIS) · frontmost app · Accessibility · menu      │
 └─────────────────────────────────────────────────────────────────────────────────┘
        used by:  mapper-cli (command line)   mapper-tray (menu bar app)
```

## What happens when you press a key

1. The macOS **event tap** receives the key press before any app does.
2. If we sent the key ourselves (it carries our tag), it is ignored. This stops loops.
3. The **Engine** finds which app is in front and which DAW that is (using `app_ids` in the presets). If it is not a supported DAW, the key passes through.
4. If the tool is paused, the key passes through.
5. If the key is one of your keys, the Engine asks whether a text field has focus. If so, the key passes through. (This slow question is asked only for keys that are mapped.)
6. The **Resolver** looks up your key to get an action, then looks up that action in the front DAW's preset. It returns one of these results:

   | Outcome | Meaning |
   | --- | --- |
   | `PassThrough` | Leave the key alone. |
   | `Suppress` | Hide the key, send nothing. |
   | `Unavailable(action)` | The DAW has no shortcut. Tell the user once. |
   | `Emit(chord)` | Hide your key and send this native shortcut. |
   | `RunFallback` | Hide your key and click a menu item. |

7. The tap carries out the result. The key-up event is matched to the key-down, so a sent key is always released with the same key.
8. If the tap stops, or macOS turns it off, key-ups can be lost. In that case the Engine sends a key-up for every key it still holds down (`Engine::release_held`). It does the same when the handler panics and when you quit the app. No sent key stays stuck.

If the front DAW's shortcut is the same as the key you pressed, the key passes straight through.

## Layers: whose keys are whose

A `Profile` is built from four things: your user map, the **base** preset, the **target** preset and the action list.

- Your keys: base preset keys, with your overrides on top.
- What is sent: the target preset (the DAW in front).

So the Profile answers: "If the user presses this key while DAW X is in front, which action is that, and which shortcut does DAW X use for it?"

Built-in presets are never written to. Your choices live in your own file, so a preset update can never erase them.

## Keys are characters

Shortcuts in manuals are written as characters (`Cmd+-`). DAWs also match characters. A fixed table of key positions breaks on non-US keyboards: on the Italian layout, the `-` key sits where `/` is on a US keyboard.

So presets and user maps write printable keys as characters (`minus`, `z`). Only the macOS layer knows about key codes:

- **In:** key code → the character it types with no modifiers (using the active layout) → key name.
- **Out:** key name → key code on the active layout. If the character needs Shift, Shift is added, unless the front DAW's preset sets `shift_fallback` to `false` (Pro Tools, Cubase, Studio Pro, FL Studio, Bitwig and Reason do: Pro Tools reads the added Shift as another shortcut). Then the action is reported unavailable. If it cannot be typed even with Shift (for example `[` on Italian – Pro, which needs Option), the action is reported unavailable.

The layout is read again whenever it changes. macOS needs this done on the main thread, so the CLI and tray read it once at start and listen for changes.

Non-printing keys (space, enter, tab, backspace, delete, escape, home, arrows, F-keys, the numeric keypad) are physical and do not depend on the layout.

## The app

The menu bar app (`mapper-tray`) shows a window with a web view (`wry`). The page in `crates/mapper-tray/ui/` holds **no rules**: it shows what Rust sends and sends back what the tester did. Every request goes to `AppCore` in `mapper-cli` (`app.rs`), which is plain Rust and fully tested:

- `edit.rs`: changes to the user map. Each change is checked by building a profile for every DAW, so the editor accepts exactly what the engine accepts. Saves are atomic.
- `catalogue.rs`: the rows the editor shows (all actions, the common ones first, search).
- `webkey.rs`: a browser key event becomes a chord.
- `setup.rs`: the setup steps, the first user map, the text of the diagnostics.
- `activity.rs`: the recent notices, also written to a log file.
- `presets.rs`: your saved presets, one file each in the `keymaps` folder.
- `launch.rs`: the "Launch at login" file for macOS (a LaunchAgent).
- `update.rs`: the check for a newer release on GitHub. It is the only network use of the app.

`AppCore` saves a change in this order: it builds the profiles first, then saves the file, then sends the profiles. If a step fails, the file and the engine keep what they had.

An edit sends new profiles to the engine over a channel. The engine swaps them in before its next event, so there is no lock on the key path and a key that is held down still gets its release.

An action that Reaper has a command for but no default key (the metronome, for example) is filled from the tester's own `reaper-kb.ini`: `mapper-core::reaper_keymap` decodes the file (the inverse of the exporter's encoder) and `build_profiles` lays the keys over the *target* preset only, never the user's own keys, so they cannot cause a conflict. `AppCore` checks the file every few seconds and reloads when it changes.

The editor's **Load Preset** drop-down has two kinds of entries. A DAW's own keys use `Edit::LoadPreset`: it sets `base` and clears the overrides, after it copies unsaved changes to `usermap.backup.json`. A saved preset is a named copy of the user map in `keymaps/<name>.json`. `usermap.json` stays the active map, and the setting `active_preset` in `settings.json` says which saved preset it belongs to. While one is active, every change is also written to its file. The tray menu has a **Preset** item with the same choices (`AppCore::preset_menu`). When a choice there would lose unsaved changes or fails, the tray opens the window and the page makes the choice again (`window.__choose`), so the question and the error show there. The menu bar itself never shows text: notices go to Activity, and a newer release adds a dot to the icon (`with_update_dot`). "Hide actions this DAW doesn't have" is a filter in the `catalogue` command, and the Activity log stamps each line with local time and can be cleared.

The app is built into `DAW Shortcuts Mapper.app` by `tools/app/bundle.sh` (universal, signed with the project's own certificate when it is in the keychain, see [signing](signing.md)) and released by the GitHub Actions workflow `release.yml` (a manual run builds and signs without publishing) when a tag such as `v0.1.0-beta` is pushed.

A press with Shift has two names: Shift and `=` on a US keyboard is `cmd+shift+equal` and also `cmd+plus`. The Resolver looks for the first name, then the second.

If the key listener fails soon after it starts although both permissions are granted, the tray does not start it again by itself (`StartGate`). The user restarts the app, or changes a permission.

## The macOS layer

| File | Job |
| --- | --- |
| `hook.rs` | The event tap. Turns it back on after a time-out and tells the Engine to release held keys. Stops with a clear error if the permission is lost. Gives each key event its own autorelease pool. |
| `emitter.rs` | Builds and posts key events, tagged with our marker. |
| `layout.rs`, `layout_provider.rs` | The layout table and the live snapshot (`UCKeyTranslate`). |
| `keymap.rs` | Key codes for the 52 physical keys (17 of them on the keypad), and modifier conversion. |
| `active_app.rs` | The front app's bundle ID. |
| `focus.rs` | Is a text field focused? (Accessibility, with a short time-out.) |
| `menu.rs` | Click a menu item by path (Accessibility). Runs on a worker thread. |
| `menu_title.rs` | Orange text for a line of our own menu ("Update available"). |
| `ax.rs` | The shared Accessibility calls. |
| `permissions.rs` | Checks Accessibility and Input Monitoring. |
| `platform.rs` | Joins them into one `MacPlatform`. |

## Data and checks

- `data/actions.json`: the list of action names (1787).
- `data/renamed_actions.json`: old action names and what replaced them. `replace_old_names` (in `actions.rs`) applies it when a user map is loaded or edited, so an old map keeps working.
- `data/sources/`: the nine source tables the presets are built from (Live 12 manual rows, Reaper 7.86 action list, Apple's Logic Pro key-command tables, Avid's Pro Tools 2025.6 shortcuts guide, Steinberg's Cubase Pro 16 manual, Fender's Studio Pro 8 key sheet, the FL Studio online manual, the Shortcuts page of Bitwig Studio 6.1.10, the Reason 14 manual). Not used at run time.
- `data/coverage/{live,reaper,logic,pro-tools,cubase,studio-pro,fl-studio,bitwig,reason}.json`: one decision per source row: the action it maps to, or why it was left out. See [coverage](coverage.md).
- `data/presets/<daw>/<platform>.json`: one file per DAW and platform. Compiled into the program, and can be replaced with `--presets DIR`.
- `schemas/*.schema.json`: JSON Schemas for the action list, presets and user maps. Files are checked on load.
- `data/export/reaper_actions.json`: Reaper command IDs for the [export](reaper-export.md).
- `tools/`: one-off helpers that build the sources, record decisions, keep the presets in line with them, and write the report.

## Tests

- The Resolver and Profile are tested with plain fixtures (key in, outcome out).
- The Engine is tested with `FakePlatform`, which records what would be sent.
- The macOS key builder and layout code are tested with fixed layouts (US and Italian – Pro), so no real keyboard is needed.
- The CLI is tested by running the real binary.
- The Reaper encoder has a test table whose values were read back from a running Reaper.
- One manual test (ignored) checks Accessibility against Finder's menus.

## Adding a new DAW

1. Make a source table in `data/sources/` from the real app or its official manual, and add the DAW to `data/coverage/daws.json`. Find the bundle ID from the installed app.
2. Record a decision for every row and run `sync.py --final`, which writes `data/presets/<daw>/macos.json` (see `CLAUDE.md`, "Changing shortcut data"). `tools/coverage/suggest.py --draft` writes a first set of decisions to review.
3. Add the preset to the preset list in `crates/mapper-cli/src/lib.rs`, its display name to `DAW_NAMES` in `crates/mapper-cli/src/app.rs`, and the DAW to the bug form in `.github/ISSUE_TEMPLATE/bug_report.yml`.
4. Add it to the bundled-presets test in `crates/mapper-core/tests/bundled_presets.rs`.
5. Run `cargo test --workspace`.

## Adding a new OS

Write a crate that implements `InputHook`, `Emitter`, `ActiveApp`, and, as far as the OS allows, `Focus` and `MenuInvoker`. The core and the Engine need no changes. Expect these limits:

- **Windows:** a hook cannot see windows that run as administrator.
- **Linux:** start with X11. Wayland blocks global hooks.
