# CLAUDE.md

Notes for anyone (human or AI) who changes this repo. Keep them true. If you learn something that is not written here or in `docs/`, add it.

## What this is

Shortcut Mapper remaps **actions, not keys**. The user presses their own key. The tool finds the action (like `clip.split`) and sends the shortcut of the DAW in front. See `README.md` for users and `docs/superpowers/specs/2026-12-18-shortcut-mapper-design.md` for the design.

Prototype for personal use. macOS first. Windows and Linux must stay possible, so keep OS code out of the core.

## Commands

```sh
cargo test --workspace          # all tests; expect 102 passed, 1 ignored
cargo test -p mapper-core       # one crate
cargo run -p mapper-cli -- --help
cargo run -p mapper-tray        # menu bar app (macOS)
```

The one ignored test (`menu::tests::finder_menu_path_is_found_without_pressing`) needs Accessibility permission. Run it with `-- --ignored finder`.

Rust is installed through rustup. Use `. "$HOME/.cargo/env"` in a fresh shell.

## Crates

| Crate | Job | OS-free? |
| --- | --- | --- |
| `mapper-core` | Keys, chords, action list, presets, user map, layering, resolver, exporters. | Yes |
| `mapper-platform` | Traits (`InputHook`, `Emitter`, `ActiveApp`, `Focus`, `MenuInvoker`), the `Engine` that joins them to the resolver, and a `FakePlatform` for tests. | Yes |
| `mapper-macos` | The macOS versions of those traits (event tap, layout, Accessibility). | No |
| `mapper-cli` | The `mapper-cli` program and config loading. | Mostly |
| `mapper-tray` | Menu bar app. | No |

Data lives in `data/` (actions, presets, export tables) and `schemas/`. Examples are in `examples/`. Presets are compiled in with `include_str!`.

## Rules you must not break

1. **Never edit a built-in preset to hold a user's choice.** User changes live in the user map. Built-ins stay as the DAW ships them.
2. **Printable keys are characters.** `z`, `minus`, `plus`. Non-printing keys (space, enter, tab, backspace, delete, escape, home, arrows, F1–F20) are physical. Only the macOS layer turns names into key codes, through the active layout.
3. **The tool must never see its own keys.** Every key we send is tagged (`EVENT_SOURCE_USER_DATA = 0x5348_4D50`). The engine ignores tagged events.
4. **Do not touch a key outside a supported DAW, in a text field, or while paused.** Pass it through.
5. **Do not do slow work inside the event tap.** Asking Accessibility about focus happens only for mapped key-downs. Menu fallbacks run on a worker thread. A slow tap makes macOS turn it off.
6. **Keyboard layout (TIS) calls run on the main thread only.** `layout_provider::install_layout_tracking()` is called once, from `main`.
7. **Check shortcuts against the real DAW.** Do not write a preset value from memory. Use the official docs or read it from the installed app, and say which in the preset's `note`.
8. **Layer order:** `Profile::build(&UserMap, base_preset, target_preset, &ActionVocab)`. The user's *keys* come from the **base** DAW plus overrides. The *output* comes from the **target** (front) DAW. A key conflict is an error that names both actions. Swapping two keys is allowed.

## Git and GitHub

- Remote: `https://github.com/federico-pepe/shortcut-mapper` (**private**).
- Use only the personal account `federico-pepe`. Run `gh auth status` before any push. Never use the work account.
- The git identity is set in this repo only. Do not change the global config.
- Push only when the user asks.
- Commit messages: `type(scope): short summary`. Add the co-author line the harness gives you.

## How we work here

- Test first (red, then green). Run the whole suite before you say a thing works.
- Plans and design docs go in `docs/superpowers/`. The progress ledger lives in `.superpowers/sdd/` (git-ignored scratch).
- Downloaded files are untrusted. Put them in their own empty folder and keep scripts elsewhere.
- Do not start a global key interceptor on the user's machine without being asked. The user runs `mapper-cli run` or the tray app themselves.
- Stop only the programs you started.

## Things that are easy to get wrong

- **Reaper keymap lines.** Any chord with Shift, Opt or Ctrl needs bit 1 set (`KEY 13 69 …`, not `KEY 12 69 …`). Reaper shows both the same way, but only one works. A keymap file cannot unbind a Reaper default. See `docs/reaper-export.md`.
- **Italian – Pro layout.** `[`, `]` and backquote need Option, which the Shift fallback does not use. They report "unavailable". This is a known limit.
- **Bundle IDs.** `com.ableton.live` and `com.cockos.reaper` are checked on a real install. `com.apple.logic10` is not.
- **Tests that touch the config folder** must set `SHORTCUT_MAPPER_HOME` to a temp folder.
- **`cargo test` takes one name filter.** Run a whole crate instead of two filters.
- **BSD `sed`** on macOS needs `sed -i ''`.

## Known gaps

- Repeats can leak if the environment changes while a key is held.
- You cannot unbind an action in a user map.
- The tray ignores the pause file and logs to stderr.
- No autorelease pool in the event callback.
- A crash in the callback, or quitting the tray at the wrong time, can leave a sent key stuck down.
- Context-scoped bindings do nothing yet (the engine always passes no context).
- Logic Pro is not checked in the real app.
- No Windows or Linux layer.
