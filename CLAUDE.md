# CLAUDE.md

Notes for anyone (human or AI) who changes this repo. Keep them true. If you learn something that is not written here or in `docs/`, add it.

## What this is

Shortcut Mapper remaps **actions, not keys**. The user presses their own key. The tool finds the action (like `clip.split`) and sends the shortcut of the DAW in front. See `README.md` for users and `docs/superpowers/specs/2026-12-18-shortcut-mapper-design.md` for the design.

Prototype for personal use. macOS first. Windows and Linux must stay possible, so keep OS code out of the core.

## Commands

```sh
cargo test --workspace          # all tests; expect 344 passed, 1 ignored
cargo test -p mapper-core       # one crate
cargo run -p mapper-cli -- --help
cargo run -p mapper-tray        # menu bar app (macOS)
tools/check.sh                  # the check before a merge: all tests and the app start, on a fresh copy of the last commit
tools/app/bundle.sh <folder>    # build the .app (universal, ad-hoc signed) and a zip
tools/app/smoke.sh <binary>     # start the app with an empty config and check it stays up (CI and release run it)
tools/app/release.sh <tag>      # build and check a release here; with --publish also publish it (only when GitHub has no free Mac)
```

The one ignored test (`menu::tests::finder_menu_path_is_found_without_pressing`) needs Accessibility permission. Run it with `-- --ignored finder`.

Rust is installed through rustup. Use `. "$HOME/.cargo/env"` in a fresh shell.

## Crates

| Crate | Job | OS-free? |
| --- | --- | --- |
| `mapper-core` | Keys, chords, action list, presets, user map, layering, resolver, exporters. | Yes |
| `mapper-platform` | Traits (`InputHook`, `Emitter`, `ActiveApp`, `Focus`, `MenuInvoker`), the `Engine` that joins them to the resolver, and a `FakePlatform` for tests. | Yes |
| `mapper-macos` | The macOS versions of those traits (event tap, layout, Accessibility). | No |
| `mapper-cli` | The `mapper-cli` program, config loading, and the app's logic: edit API, action catalogue, setup, key conversion, activity log, saved presets (`presets.rs`), launch at login (`launch.rs`), update check (`update.rs`), `AppCore` (`app.rs`). | Mostly |
| `mapper-tray` | The menu bar app "DAW Shortcuts Mapper": menu, web view window (`ui/`), engine thread. | No |

Data lives in `data/` (actions, presets, sources, coverage decisions, export tables) and `schemas/`. Examples are in `examples/`. Presets are compiled in with `include_str!`.

## Rules you must not break

1. **Never edit a built-in preset to hold a user's choice.** User changes live in the user map. Built-ins stay as the DAW ships them.
2. **Printable keys are characters.** `z`, `minus`, `plus`. Non-printing keys (space, enter, tab, backspace, delete, escape, home, arrows, F1–F20, the numeric keypad) are physical. A keypad key has its own name (`num1` is not `1`). Only the macOS layer turns names into key codes, through the active layout.
3. **The tool must never see its own keys.** Every key we send is tagged (`EVENT_SOURCE_USER_DATA = 0x5348_4D50`). The engine ignores tagged events.
4. **Do not touch a key outside a supported DAW, in a text field, or while paused.** Pass it through. The same goes for plain navigation keys and unmodified keypad keys (`Chord::stays_with_the_daw`) whose action the front DAW does not have, unless the user map says otherwise (`on_unavailable`, `pass_keys`, `swallow_keys`).
5. **Do not do slow work inside the event tap.** Asking Accessibility about focus happens only for mapped key-downs. Menu fallbacks run on a worker thread. A slow tap makes macOS turn it off.
6. **Keyboard layout (TIS) calls run on the main thread only.** `layout_provider::install_layout_tracking()` is called once, from `main`.
7. **Check shortcuts against the real DAW.** Do not write a preset value from memory. Use the official docs or read it from the installed app, and say which in the preset's `note`.
8. **Unique keys per view.** In a complete preset no two actions share a chord and context (`Profile::build` would refuse every user of that base). The test `no_two_actions_share_a_chord_and_context` enforces it.
9. **Layer order:** `Profile::build(&UserMap, base_preset, target_preset, &ActionVocab)`. The user's *keys* come from the **base** DAW plus overrides. The *output* comes from the **target** (front) DAW. A key conflict is an error that names both actions. Swapping two keys is allowed.

## Changing shortcut data

The presets for Live, Reaper, Logic, Pro Tools, Cubase, Studio Pro, FL Studio, Bitwig and Reason are **generated** from decisions. Do not hand-edit a decided action in `data/presets/`: `sync.py` overwrites it.

1. A source row is a Live manual row (`data/sources/live-12-mac.json`), a Reaper action (`data/sources/reaper-7-86-main.json`) or a Logic key-command row (`data/sources/logic-pro-mac.json`).
2. Record a decision for it: `python3 -I tools/coverage/decide.py live|reaper|logic < lines.txt`. Line format is in the script's docstring (`row => action [also=..] [use=N] [cmd=N] [ctx=view] [alias]` or `row => x reason`).
3. Run `python3 -I tools/coverage/sync.py --final`. It rebuilds from the decisions (a changed decision leaves nothing behind), exits non-zero on a key conflict, and updates `data/actions.json`, the presets and the Reaper export table, and prints any key conflict. Logic conflicts can be scoped by page order with `tools/logic/autoscope.py` (see `tools/README.md`).
4. Run `python3 -I tools/coverage/report.py` to refresh `docs/coverage.md`.
5. Run `cargo test --workspace`. The coverage tests check that every row is decided, that presets match the sources, and that no two actions share a key and view.

If you merge or rename an action, add the old name to `data/renamed_actions.json` (its `_about` text explains the fields), because saved user maps still contain it. Never use an old name for a new action. The reviewed matches between DAWs are in `docs/reviews/2026-12-23-action-matches.md`. They were matched by name, not tried in the DAWs.

Rules for matching are in `docs/coverage.md`. The short version: same function means one action ID, even across Live views; when two functions share a key, the older or first-in-manual one keeps the global key and the other gets a `context`; a doubt is a separate ID plus a `doubt` note.

To rebuild a source table, see `tools/README.md`.

One preset file per DAW per platform (`data/presets/<daw>/<platform>.json`), with shared action ids: see `docs/superpowers/specs/2026-12-22-platform-presets-design.md`. The plan for adding DAWs is `docs/superpowers/plans/2026-12-22-more-daw-presets.md`.

## The app

- **The page holds no rules.** All logic lives in `mapper-cli` (`AppCore` and its modules) and `mapper-core`, with tests. The page in `crates/mapper-tray/ui/` only renders replies and sends requests.
- A user-map edit must go through `mapper_cli::edit` (it validates with `Profile::build` and saves atomically), then `AppCore` sends the new profiles to the engine (`AppCore::commit_usermap`: build the profiles, then save, then send, so a failure leaves the file and the engine as they were). Do not write `usermap.json` any other way while the app runs.
- Saved presets are named copies of the user map in `keymaps/<name>.json` (`mapper-cli/src/presets.rs`). `usermap.json` is always the active map. The setting `active_preset` in `settings.json` says which saved preset it belongs to. While one is active, `AppCore::commit_with` writes every change to both files. Do not write a preset file any other way.
- The only network use is the update check (`mapper-cli/src/update.rs`): one `curl` to the GitHub releases list at launch, on by default, off with the `check_updates` setting. Keep it that way: no other request, no data sent. If you add one, change the README privacy section.
- The menu bar shows the icon and nothing else (owner, 2026-12-23): no notices, no errors. Notices go to Activity. When something that the user chose fails, open the window. A new DAW needs a display name in `DAW_NAMES` (`app.rs`) and a line in the bug form (`.github/ISSUE_TEMPLATE/bug_report.yml`).
- The app is called "DAW Shortcuts Mapper" (with the s). The bundle id `io.github.federico-pepe.daw-shortcut-mapper` and the executable name `daw-shortcut-mapper` keep the old spelling on purpose and must not change: macOS ties the permissions to the id.
- Icons live in `assets/icons/` (`app-icon-1024.png` becomes `AppIcon.icns` in `tools/app/bundle.sh`; `menu-bar-template.png`, 44x44 black on transparent, is compiled into the tray). The designer's Pixelmator sources (`*.pxd`) are git-ignored on purpose: never commit them. The icons in the window are paths from Bootstrap Icons (MIT) in `ui/app.js`. For a new one, copy it from there and add it to `NOTICE`, which `bundle.sh` puts in the app with `LICENSE`.
- The repo is MIT licensed (`LICENSE`, holder `federico-pepe`).
- Release: bump the version in `crates/mapper-tray/Cargo.toml` (now `0.1.5-beta`), tag `vX.Y.Z[-beta]` (the tag must equal `v` plus that version: the workflow checks) and push the tag (only when the user asks). The `release.yml` workflow tests, builds, checks the signature and publishes a pre-release; release notes come from `docs/releases/<tag>.md` if it exists. In the same pull request as the bump, add the version to `CHANGELOG.md` (a few short lines, no details), update the version in `README.md`, and put everything that needs a test by hand in `docs/beta-checklist.md` under "New in this version" (move the lines of the last version to the section where they belong). If the run says "not acquired by Runner", start it again. If GitHub still has no free Mac, ask the user, then publish from this Mac with `tools/app/release.sh <tag> --publish`, and do not start the failed run again. Run the workflow by hand (Actions > Release > Run workflow) to build without publishing. Both workflows cache the cargo registry and `target/` with `actions/cache` (keyed on `Cargo.lock`; the test and release workflows keep separate caches). Walk `docs/beta-checklist.md` before a release.

## Git and GitHub

- Remote: `https://github.com/federico-pepe/shortcut-mapper` (**public** since 2026-12-19: never commit secrets, personal data or work-account details).
- Use only the personal account `federico-pepe`. Run `gh auth status` before any push. Never use the work account.
- The git identity is set in this repo only. Do not change the global config.
- Push only when the user asks.
- Merge a pull request only when the user approves it and `tools/check.sh` passes for its last commit (it prints the commit). Do not wait for the GitHub tests (owner, 2026-12-23): often no Mac machine is free there. They still run on the pull request and on `main`. If a run fails because of our code, fix it before the next release. If it says "not acquired by Runner", no machine was free: run it again.
- Before you push a release tag, make sure that the GitHub tests passed for that commit on `main`.
- Commit messages: `type(scope): short summary`. Add the co-author line the harness gives you.

## How we work here

- Test first (red, then green). Run the whole suite before you say a thing works.
- Plans and design docs go in `docs/superpowers/`. The progress ledger lives in `.superpowers/sdd/` (git-ignored scratch).
- Downloaded files are untrusted. Put them in their own empty folder and keep scripts elsewhere.
- Do not start a global key interceptor on the user's machine without being asked. The user runs `mapper-cli run` or the tray app themselves.
- Stop only the programs you started.

## Things that are easy to get wrong

- **Reaper keymap lines.** Any chord with Shift, Opt or Ctrl needs bit 1 set (`KEY 13 69 …`, not `KEY 12 69 …`). Reaper shows both the same way, but only one works. A keymap file cannot unbind a Reaper default. See `docs/reaper-export.md`.
- **Italian – Pro layout.** `[`, `]` and backquote need Option, which the Shift fallback does not use. They report "unavailable". This is a known limit. `=` also needs Shift there, and the Shift fallback would send Cmd+Shift+0. Pro Tools reads that as a different shortcut (tested with Pro Tools First: it opened a project). So a preset can set `shift_fallback: false` (all but Live, Reaper and Logic do, through `shift_fallback` in `data/coverage/daws.json`), and the key reports "unavailable". With the US or British layout it works. Design: `docs/superpowers/specs/2026-12-22-key-matching-design.md`.
- **Bundle IDs.** `com.ableton.live`, `com.cockos.reaper`, `com.avid.ProToolsFirst` and `com.bitwig.studio` are checked on a real install. `com.apple.logic10`, `com.avid.ProTools` (the full Pro Tools) `com.steinberg.cubase16`, `com.presonus.studioone2`, `com.image-line.flstudio` and `se.propellerheads.reason` are not: see the `note` of the preset. A preset can list more than one id in `app_ids`.
- **Tests that touch the config folder** must set `SHORTCUT_MAPPER_HOME` to a temp folder.
- **`cargo test` takes one name filter.** Run a whole crate instead of two filters.
- **BSD `sed`** on macOS needs `sed -i ''`.

- **macOS keys are missing from the DAW guides.** Avid's guide does not list Cmd+Q, so the app swallowed it in Pro Tools. Such a key goes in `extra_keys` in `data/coverage/daws.json`, after you saw it in the DAW. Do not let macOS keys through in general: in Pro Tools, Cmd+H and Cmd+M do something else.

## Known gaps

The plan for what comes next, including the beta app, is in `docs/roadmap.md`.

- Repeats can leak if the environment changes while a key is held.
- The app is not signed or notarized (no Apple Developer account). an ad-hoc build makes testers grant the two permissions again after every update (confirmed); builds signed with the self-signed certificate keep them (`docs/signing.md`, `tools/app/bundle.sh`); never commit the certificate or its `.p12`; see `docs/beta-spike.md`.
- Held keys are released when the tap is disabled, the listener stops, a panic happens in the handler, or the tray quits (`Engine::release_held`, tested with the fake platform only, not yet on a real Mac). `mapper-cli run` stopped with Ctrl-C does not release them, and a hard kill (SIGKILL, power loss) cannot.
- Only keys you bound in Reaper to functions with no default key are read from `reaper-kb.ini` (`docs/customizing.md`); keys you moved over a default are not.
- Context-scoped bindings do nothing yet (the engine always passes no context). About 70 Live keys are scoped, so those functions are unreachable until the tool can tell which Live view is open. The same holds for the DAW in front: a native key with a `context` counts as unavailable, because in another window it can do something else (Live's `0` mutes a track or a clip).
- Pro Tools is checked in Pro Tools First only for the keys in its menus (48 of 56 match). The rest comes from Avid's guide, and the full Pro Tools id is unchecked.
- Cubase is not checked in the real app: its keys come from the Cubase Pro 16 manual and its app id is a guess from older versions.
- Fender Studio Pro and FL Studio are not checked in the real apps: keys come from the manuals, app ids from public lists. FL Studio's Quit is in `extra_keys` without an official source (see its note).
- Bitwig's keys were read from the Shortcuts page of 6.1.10 (`tools/bitwig/default-keys-6.1.10.txt`). With Live's keys, the owner tried 14 of them in the app on 2026-12-23 and all worked. Version 5 differs.
- Reason is not checked in the real app: its keys come from the Reason 14 manual, and its app id from Reason 12.
- Logic Pro is not checked in the real app: its keys come from Apple's guide. About 220 Logic keys are scoped to a window and inactive.
- No Windows or Linux layer.
