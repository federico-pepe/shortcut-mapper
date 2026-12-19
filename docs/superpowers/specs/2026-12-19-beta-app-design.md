# Beta app (design)

Status: user answered the open questions on 2026-12-19; plan next. Decisions marked **(user)** were made by the user in conversation. Everything marked **(my call)** is a proposal.

## Why

Shortcut Mapper works, but only for someone who can use a terminal: build with Rust, write a JSON user map by hand, run `mapper-cli`. The user wants to put it in the hands of beta testers (Ableton colleagues, other musicians, friends) and learn from them before adding more DAWs. **(user)**

So the next step is a real Mac app a non-technical musician can download, set up and use, and a way for testers to change their own shortcuts without editing a file.

## Success

A tester who has never seen the repo can, in about five minutes and without a terminal: download the app, grant the two macOS permissions, say which DAW they use and which keys they want, change one shortcut (for example "split") in a window, and see it work in their DAW (and in a second DAW if they have one). When something goes wrong they can report it on GitHub with the information we need.

## Goals

- A downloadable `.app`, built and published by a GitHub Actions workflow. **(user)**
- A first-run flow: set up permissions, pick your main DAW, pick the keymap you want. **(user)**
- A window to create and customise your own mappings. It lists all actions, is searchable, and shows the common ones first. **(user)** Custom keys must also work without mapping from another DAW: a Live-only user changes Live's own keys. **(user)** (The engine already supports this: base and front DAW are the same preset.)
- Changes apply at once, with no restart. **(my call)**
- The unavailable-key setting (swallow or pass) is reachable in the app. **(my call: the global switch only; the key lists stay in the file)**
- Feedback goes through GitHub for now. **(user)** The app helps: a menu item opens a new issue, and a button copies diagnostic information.

## Non-goals

- Notarization, an Apple Developer account, the Mac App Store. **(user: there is no account)**
- Automatic updates. The app shows its version and a "Check for updates" item that opens the releases page. **(my call)**
- Windows and Linux UI, new DAWs (Reason comes after this), telemetry, a Discord integration, "launch at login".
- Editing context-scoped keys, per-key swallow/pass lists in the UI, key detection by DAW view. These are known gaps.

## Anti-goals

- A tester must never be stuck with a swallowed key and no explanation. A setting that silently breaks their DAW is a failure even if it is "working as designed".
- No hidden network traffic. The app talks to nobody. Diagnostic information is copied by the tester, never sent.
- The app must not slow the key path. UI work happens off the event tap thread (CLAUDE.md rules 5 and 6 still hold).

## Constraints

- macOS only, the existing Rust code base (`mapper-core`, `mapper-platform`, `mapper-macos`, `mapper-cli`, `mapper-tray`). OS code stays out of the core.
- Unsigned build: the app is ad-hoc signed at best, so macOS shows a warning on first open. The README tells testers to right-click and choose Open, or to remove the quarantine flag. macOS may also ask testers to grant the permissions again after an update, because each build has a different signature. This is a belief, not yet verified; the first task of the plan is a small test of it. **(my call)**
- Rule 1 of CLAUDE.md: built-in presets are never edited to hold a user's choice. The app writes only the user map.
- Rule 2: printable keys are characters. A key pressed in the window is recorded as the character it types on the tester's layout, and non-printing keys by their physical name, using the same chord names as `Chord::parse`.
- Tests that touch the config folder set `SHORTCUT_MAPPER_HOME`.

## Approaches

How the window is built:

1. **A web view window inside the existing tray app (chosen by the user).** The page is plain HTML/JS shown with `wry`, the web view that goes with `tao`, which the tray already uses. Rust owns all logic and data; the page is thin.
2. A native Rust toolkit (egui or iced). Rejected: a weaker search box and text input, and a large dependency around the event loop we already have.
3. A separate SwiftUI app driving the Rust engine. Rejected: a second toolchain and a bridge, and it closes the door on Windows and Linux.
4. Tauri. Rejected: it replaces the event loop and is a heavy migration for little gain.

## Design

### The app and its release

- `mapper-tray` becomes the app: an `.app` bundle (menu bar app, no Dock icon) with its own bundle id and version. A script builds the bundle; a GitHub Actions workflow on a version tag runs the tests, builds, ad-hoc signs, zips and attaches the file to a GitHub Release. **(my call)**
- Install notes for testers live in the README: download, move to Applications, right-click and Open (or `xattr -dr com.apple.quarantine`), grant the permissions.
- Where releases and issues live must be reachable by testers (see open question 1).

### First run and the menu

- Menu bar item with: Enabled, Paused, Edit shortcuts…, Open config folder, Copy diagnostic info, Send feedback (opens a new GitHub issue), Check for updates (opens the releases page), version line, Quit.
- On first start (no `usermap.json`) or when a permission is missing, the app opens the setup window:
  1. Welcome (one sentence: remaps actions, not keys).
  2. Permissions: Accessibility and Input Monitoring, each with its state (granted or not, checked live) and a button that opens the right System Settings pane. The step finishes when both are granted. If macOS needs a restart of the app after a grant, the page says so and offers a Restart button.
  3. Your DAW: Live, Reaper or Logic Pro. This is the DAW the tester uses most.
  4. Your keys: "Use my DAW's keys" (default), "Use another DAW's keys" (pick one), or "Start empty".
  5. Done: opens the shortcut editor.
- The setup writes `usermap.json` (name, base, no overrides) and starts the engine.

### The shortcut editor

- One window with a search box, a "common first" section, and all other actions grouped by area (the part of the id before the dot, shown with a readable name). Search matches the label and the id.
- Each row: label, the tester's current key, a **Change** button, a **Reset** button (back to the base DAW's key) and, if the action has a key, a **Remove** button.
- **Change** records the next key combination the tester presses. Escape cancels. The page converts the browser key event into a chord string; Rust parses it with `Chord::parse` and rejects what it cannot.
- A key already used by another action is shown as a conflict with that action's name and two choices: replace (the other action loses its key) or cancel. A swap is allowed by changing both rows.
- "Common" actions come from a small list in `data/` (about 40 ids: play/stop, record, undo, redo, cut, copy, paste, split, duplicate, delete, select all, save, new track, zoom, loop and so on). **(my call)** The list is data, not code.
- A row also shows, for the DAW in front or the one the tester picks in a drop-down, the native key that will be sent, or "not available in <DAW>", so the tester understands what the mapping does.
- All edits go through Rust: the page sends "set key for action", "reset", "remove"; Rust validates, saves `usermap.json` atomically and rebuilds the resolver.

### Data and engine changes

- **Removing a key.** Today a user map cannot unbind an action (a known gap). The editor needs it, both for "Remove" and for "replace". **(my call)** An override value of `null` means "no key". The schema, `UserMap` and `Profile::build` learn it.
- **Starting empty.** `base` may be `"none"`: no base keys, every key comes from overrides. `Profile::build` takes an optional base. **(my call)**
- **Live reload.** The engine runs on its own thread with a CFRunLoop. A channel carries a new `Resolver` to it; the engine swaps it between events, so there is no lock on the key path. **(my call)**
- **Notices.** Today a notice goes to stderr, which a double-clicked app does not have. Notices go to the app instead: the menu bar item shows the last notice for a short time, the editor has an "Activity" list with recent notices, and everything is also appended to a log file in the config folder. No system notifications in the first version. **(my call)**
- **Pause.** The tray already ignores the pause file (a known gap); the menu's Paused item is the control.

### Feedback and diagnostics

- "Send feedback" opens a new GitHub issue in the browser.
- "Copy diagnostic information" copies: app version, macOS version, permission states, the base DAW, the front DAW detected, the number of overrides, the last notices, and the keyboard layout name. It never copies the user map's key list or anything else personal unless the tester adds it.

### Testing

- All logic that can be pure is pure and tested first: converting a browser key event to a chord, the setup state machine, applying an edit to a user map and saving it, the conflict check, null overrides, base `"none"`, and the engine's resolver swap with the fake platform.
- The page is kept thin so a manual checklist covers it: the first-run flow, a key change that works in a real DAW, a conflict, search, reset and remove, the permission states.
- CI runs `cargo test --workspace` and builds the app on a macOS runner. The release workflow is checked by pushing a test tag to a private branch before the first real release.

## Calls made after the builder check (my calls, mark any you disagree with)

- **Permissions and the signature.** The first plan task is a spike: build an ad-hoc signed `.app`, grant both permissions, rebuild, and see what macOS does. If a grant is lost after an update, version 1 accepts it: the setup page detects missing permissions at every start and walks the tester through re-granting, including how to remove a stale entry. A stable self-signed certificate in CI is out of scope for version 1. The page must not trust `AXIsProcessTrusted` alone: the engine's own start-up error (the event tap fails to start) also sends the tester back to the permissions step.
- **Recording a key.** The page records the key first. If the spike shows WKWebView gives wrong values (Option on the Italian layout, dead keys, Fn keys), recording moves into Rust, using the layout-aware key reader the engine already has. The page and Rust talk by one message, "recorded chord", so the change stays local.
- **The engine and the app's own windows.** Shortcut Mapper is not a supported DAW, so rule 4 already passes every key through while its window is in front. The plan adds a test that says so.
- **Editing with `base: "none"`.** The editor lists every action. An action without a key shows "no key". "Reset" means "go back to the base DAW's key", and under `none` that means no key. The "native key that will be sent" column uses the DAW chosen in a drop-down, which defaults to the tester's main DAW; an action the chosen DAW lacks shows "not available in <DAW>".
- **Conflicts.** The editor does not invent its own rule. It applies the change and runs `Profile::build` for every DAW; whatever that accepts is accepted, and a conflict error names both actions. Context-scoped keys are shown as "only in <window>, inactive" and do not conflict with the same key used globally, exactly as in `Profile::build`.
- **Swallowed keys.** The default stays "swallow", as in the engine today. The last step of setup says which keys will be swallowed and where to change it. A swallowed key shows its notice in the menu bar item for ten seconds and stays in the Activity list.
- **Platform floor.** macOS 12 (Monterey) or later, a universal (arm64 and x86_64) build from a macOS runner.
- **CLI and tray.** The tray app is the front end for testers. `mapper-cli` stays for development and for the Reaper keymap export. Config loading and live reload live in the shared `mapper-cli` library so neither duplicates the other. The pause file behaves as it does today (the tray ignores it).

## Decisions from the user

1. **The repository is public** (done on 2026-12-19, after a scan found no secrets, emails or work details). Releases and Issues live in this repository. **(user)**
2. **The app is called "DAW Shortcut Mapper".** **(user)** Bundle id (my derivation, now fixed): `io.github.federico-pepe.daw-shortcut-mapper`. It must not change after the first beta, because it is the permission identity.

## Follow-ups from going public

- There is no `LICENSE` file yet. Without one, the code is public but all rights are reserved. Choosing a license is the user's decision.
- The shortcut tables in `data/sources/` come from the Live manual, Reaper's action list and Apple's Logic guide. Each preset note names its source. Check how the owners want these used before the first public announcement.

## Left to the builder

The window sizes and look, the exact page structure, how the web view and the key-recording page talk to Rust (the message format), how the app bundle is assembled, the universal (arm64 + x86_64) build, how permission states are queried, the readable names of action groups, and the wording of every message.
