# Roadmap and open items

What is not done yet, in the order we would do it. Keep this file true: remove an item when it ships.

## The plan (agreed with the owner on 2026-12-20)

The first beta (`v0.1.0-beta`) is out. This is the order of work after it, and why. Each phase gets its own design doc and plan in `docs/superpowers/` before any code (see `CLAUDE.md`, "How we work here").

| Phase | Work | Why here |
| --- | --- | --- |
| 0 | Beta feedback and fixes (runs all the time) | Real use shows what matters. Everything below can move when testers tell us something new. |
| 1 | Stability, and wider testing | The app sees every key press. A stuck key or a crash costs more trust than a missing feature. |
| 2 | Share and import keymaps; a better way to get updates | Makes the beta easier to run with colleagues. Both are small. |
| 3 | More DAW presets on macOS, starting with Reason | Best value for the effort: each DAW makes every user's keys work in one more place, and the method is proven. |
| 4 | Experiment: view-aware keys | Could switch on about 290 keys that do nothing today. Uncertain, so it is a time-boxed experiment. |
| 5 | Windows: a spike first, then the port | The largest decision. It comes after more DAWs, so we know the presets before we multiply them by two platforms. |
| 6 | Menu items as actions (Live and Reaper first) | Most functions people use already have a key. Menu clicking is slower and depends on the menu language. |
| 7 | Linux (X11 only) | Last, and only if people ask. |

Decisions behind this order:
- **Presets before Windows.** More DAWs and more tests first, then the platform work (owner's call, 2026-12-20).
- **Menu items after presets and Windows.** Menu clicks need Accessibility, are slower than keys, and break when a DAW runs in a language other than English, because menu titles change. We wait until testers tell us which functions they miss. Logic cannot be checked here.
- **Linux last.** Wayland does not let normal apps watch global keys, so Linux means X11 only at first.
- **Windows needs a decision on preset data first.** Every DAW preset has a macOS file. Windows needs its own keys (Ctrl instead of Cmd, and other differences), so the data work doubles. See phase 3 and phase 5.

### Phase 0: beta feedback and fixes

Ongoing. Tag `v0.1.0-beta` is published (`docs/releases/v0.1.0-beta.md`). Invite 3 to 5 Ableton colleagues first, then other musicians. Read the GitHub issues (two forms exist: something does not work, an idea). Walk `docs/beta-checklist.md` on every release. Fix what testers find before starting a new phase, unless it is small.

### Phase 1: stability and wider testing

Stability. These are the known gaps (`CLAUDE.md`, "Known gaps") and the deferred review findings (see "Small cleanups" below):
- A key we sent down can stay stuck. Done in code (`docs/superpowers/specs/2026-12-21-release-held-keys-design.md`): the engine releases held keys when the tap is disabled, the listener stops, the handler panics, or the tray quits. Still to do: check it on a real Mac (hold a mapped key, then quit the tray), and release keys on Ctrl-C in `mapper-cli run`.
- Key repeats can leak when the environment changes mid-hold (a repeat with no recorded decision).
- No autorelease pool in the event callback.
- The tray ignores the pause file (`mapper-cli pause`).
- After a failed reload, the editor and the engine can disagree. Reading `reaper-kb.ini` has a size check and a read that are separate steps.

Wider testing, so the next phases rest on facts:
- Keyboard layouts: US, UK, German, French, Italian (Italian is known to have limits: `[`, `]` and backquote).
- DAW versions: Live 12 and any Live 11 users, Reaper 7 and 6.
- Apple Silicon and Intel, and the macOS versions testers run.
- Check Logic in the real app when someone with Logic joins the beta (no install here). Keys come from Apple's guide. Also check the bundle id `com.apple.logic10`.
- An automated check that the built app starts (no permissions needed up to the setup page), so a broken bundle is caught in CI.

Done when: no known way leaves a key stuck, and two or more testers on each of the main layouts have used the app for a week without a key problem.

### Phase 2: share and import keymaps; updates

Share and import. A tester exports their keymap to a file and a colleague imports it. Design questions: the file format (reuse `usermap.json`), validation (`Profile::build` must accept it; the edit path in `mapper_cli::edit` stays the only writer), what to do when the colleague's base DAW differs, and what an import does to their current keys (back up first, like loading a preset).

Updates. Today **Check for updates** opens the Releases page. Options for the design: (a) keep it manual; (b) the app asks GitHub for the latest version, only if the tester agrees (this would be the first network use, so the README privacy section changes); (c) an update framework such as Sparkle (needs our own signing keys and a hosted feed, not an Apple account). Since builds signed with our certificate keep their permissions, an update does not cost a re-grant. Also decide: launch at login, and an Edit menu so Cmd+V works in the search box.

### Phase 3: more DAW presets (macOS)

Reason first (the owner asked for it). Source: https://docs.reasonstudios.com/reason13/key-commands. Then one or two DAWs that testers ask for. Candidates: Cubase or Nuendo, Pro Tools, Studio One, Bitwig, FL Studio, Digital Performer, Ardour. Same method as Live, Reaper and Logic: a source table in `data/sources/`, decisions in `data/coverage/`, a generated preset, an app id checked on a real install if there is one, coverage tests, a design doc and a plan. Rule 7 in `CLAUDE.md` applies: shortcut values come from the official docs or the installed app. Downloaded pages are untrusted data (own empty folder, scripts elsewhere). Also consider older versions of a DAW (Live 11, Reaper 6): presets are version-specific.

Before adding many DAWs, decide how presets handle platforms, so the work is not redone for Windows:
- Presets live in `data/presets/<daw>/<platform>.json` already; the `platform` field exists. Decide whether Windows keys are a second file per DAW or a mapping rule.
- A user's keys are written with `cmd`. On Windows the matching modifier is `ctrl`. Decide how a keymap made on a Mac works on Windows (for example a neutral "primary" modifier), and what happens to Windows-only and Mac-only keys.
- Keep one action id per function across DAWs and platforms.

### Phase 4: experiment, view-aware keys

About 70 Live keys and about 220 Logic keys share a key with another function. They are stored with a `context` but do nothing, because the engine cannot tell which view or window is open. The owner thought detection was probably not possible, so this is a time-boxed experiment, not a feature:
- Live: a Remote Script (Python, installed into Live's MIDI Remote Scripts folder) may be able to read the focused view and report it to the app over a local connection. To verify.
- Reaper: a script or extension may report which window has focus (arrange, MIDI editor, mixer). To verify.
- Logic: probably no way. Check later.
- Cost to a tester: they must install a script. Decide if that is acceptable.

Done when: we know, with a working demo or a clear no, whether Live can report its view fast and reliably.

### Phase 5: Windows

First a spike, then the port. The spike must prove, on a real Windows machine (we need one to test on), that a key press in Reaper or Live is caught, remapped and sent back as the other DAW's key. The parts, mapped to the traits in `mapper-platform`:
- `InputHook`: a low-level keyboard hook. `Emitter`: `SendInput`, tagged so the tool ignores its own keys (rule 3).
- `ActiveApp`: the foreground window's program name. `Focus` and `MenuInvoker`: UI Automation.
- Keyboard layout: the Windows layout APIs, run on the right thread (rule 6 has a macOS version of this).
- The tray app and window: `tao`, `tray-icon` and `wry` already support Windows (the web view is WebView2).
- Packaging: a zip or installer. We have no code-signing certificate that SmartScreen trusts, so testers see a warning, like the macOS one. A self-signed certificate does not help here.
- CI: run the core tests on a Windows runner.
- Presets and keymaps: see the platform decision in phase 3. Logic Pro does not exist on Windows.

Then the port: the preset data per DAW, the setup text for the permissions Windows needs (none like macOS), and the beta checklist for Windows.

### Phase 6: menu items as actions (Live and Reaper first)

Decided with the owner: Live and Reaper first, because we can test them here. Today an action is reachable only if the DAW has a keyboard shortcut for it. The engine can already click a menu item through Accessibility (the preset's `fallback` with a menu `path`, run on a worker thread), but no bundled preset uses it yet. The work: (a) a read-only tool that dumps the menu tree of the installed app (like `tools/reaper/dump_actions.lua` does for Reaper's action list; check that Live's and Reaper's menus are reachable through Accessibility); (b) decisions per item through the same pipeline as shortcuts (`data/sources`, `data/coverage`, `sync.py`), keeping one action id per function across DAWs and adding new ids for the rest; (c) presets that carry `fallback` menu paths for items with no key; (d) tests, including the ignored real-app test, and a design doc and a plan. Open questions: only items without any key, or all items; checkable and dynamic menu items; menu text in other languages. Logic comes later.

### Phase 7: Linux

Only if people ask. X11 first (global key grab and a way to send keys), packaged as an AppImage; the web view is WebKitGTK. Wayland is out of scope until a safe way exists. Linux has its own DAWs (Reaper, Bitwig, Ardour), so the preset work in phase 3 applies.

## Other open items

- **Data attribution** (done 2026-12-20: `NOTICE`, `data/ATTRIBUTION.md`, README license section). Open: whether to keep the raw source tables as they are (Live 292 rows, Logic 847, Reaper 4,389 action names) or trim them to what the presets need, or ask the owners. The owners' terms say nothing clear about reusing shortcut tables.
- **Who is this for, and what is success?** Not decided yet. A personal tool shared with colleagues needs less than a public app. The answer can move Windows up or down. Ask again after the first month of feedback.
- **Ideas not yet placed:** a short demo video for the README; a way to override an action's key for one DAW only ("in Reaper, use my other key"); a localized app interface; accessibility of the editor (keyboard use, VoiceOver); crash reports kept on the Mac and shared on request.

## Known limits that need a design before work

- **Window-scoped keys do nothing.** About 70 Live and about 220 Logic keys share a key with another function and are stored with a `context`, but the engine does not know which view or window is open. The owner said detection is probably not possible; phase 4 of the plan is a time-boxed experiment to find out.
- **Your own keys in Live and Logic** are not read (Reaper's are: `docs/customizing.md`). Keys you moved over a Reaper default are not used either.
- **Windows and Linux** have no platform layer.
- **Accessibility is asked on most key presses** inside a DAW, because most keys are now mapped. Works fine in a real test; watch for lag.

## Small cleanups (deferred minors)

From the Live and Reaper review:
- Pair labels follow the key order, so a few may be swapped: `midi.select_next_note_same_key`, `loop.shorten`.
- Rows marked `alias` that are not really the same function: Live "Solo Selected Chain", "Stop Playback at End of Selection", "Jump to the Current Scene from the Last Track".
- Missing `cmd=` Reaper commands: Live "Reverse Audio Clip Selection" (41051), "Insert MIDI clip" (40214), "Move Insert Marker to Playhead" (40434).
- `legacy30.rs` ignores `context`; `coverage.rs` re-implements `sync.py`'s Reaper chord parser.

From the Logic review:
- No `cmd=` Reaper commands on Logic rows, so Logic-only functions that Reaper offers (for example go to loop start) are unsupported in the Reaper export.
- `edit.rename` and `selection.nudge_left/right` are reused for Logic rows that differ a little; they have no doubt note.
- Page names `Tables. Various Editors` and `Tool Menu default` keep Apple's prefix or suffix (changing them changes row keys).
- Confusing names: the groups `audiofile` and `audiofiles`; `screenset.recall_eleven` to `nineteen` are Apple's "1x" to "9x".
- `logic_keypad_and_typing_rows_are_never_mapped` has a vacuous Step Input check; no test pins a Live-to-Logic key or a Logic `cmd=` row.
- `sync.py` writes its files before it exits non-zero on a conflict.
- `mapper-cli list-actions | head` panics on a closed pipe.
