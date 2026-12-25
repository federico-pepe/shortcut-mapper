# Roadmap and open items

What is not done yet, in the order we would do it. Keep this file true: remove an item when it ships.

## The plan (agreed with the owner on 2026-12-20)

The first beta (`v0.1.0-beta`) is out. This is the order of work after it, and why. Each phase gets its own design doc and plan in `docs/superpowers/` before any code (see `CLAUDE.md`, "How we work here").

| Phase | Work | Why here |
| --- | --- | --- |
| 0 | Beta feedback and fixes (runs all the time) | Real use shows what matters. Everything below can move when testers tell us something new. |
| 1 | Stability, and wider testing | The app sees every key press. A stuck key or a crash costs more trust than a missing feature. |
| 2 | Share keymaps (saved presets); launch at login; Edit menu; update check at launch | Makes the beta easier to run with colleagues. All of it is small. |
| 3 | More DAW presets on macOS (next: what testers ask for) | Best value for the effort: each DAW makes every user's keys work in one more place, and the method is proven. |
| 4 | Experiment: view-aware keys | Could switch on more than 550 keys that do nothing today. Uncertain, so it is a time-boxed experiment. |
| 5 | Windows: a spike first, then the port | The largest decision. It comes after more DAWs, so we know the presets before we multiply them by two platforms. |
| 6 | Menu items as actions (Live and Reaper first) | Most functions people use already have a key. Menu clicking is slower and depends on the menu language. |
| 7 | Linux (X11 only) | Last, and only if people ask. |

Decisions behind this order:
- **Presets before Windows.** More DAWs and more tests first, then the platform work (owner's call, 2026-12-20).
- **Menu items after presets and Windows.** Menu clicks need Accessibility, are slower than keys, and break when a DAW runs in a language other than English, because menu titles change. We wait until testers tell us which functions they miss. Logic cannot be checked here.
- **Linux last.** Wayland does not let normal apps watch global keys, so Linux means X11 only at first.
- **Windows needs a decision on preset data first.** Every DAW preset has a macOS file. Windows needs its own keys (Ctrl instead of Cmd, and other differences), so the data work doubles. See phase 3 and phase 5.

### Phase 0: beta feedback and fixes

Ongoing. `CHANGELOG.md` lists what each version brought. Invite 3 to 5 Ableton colleagues first, then other musicians. Read the GitHub issues (two forms exist: something does not work, an idea). Walk `docs/beta-checklist.md` on every release. Fix what testers find before starting a new phase, unless it is small.

### Phase 1: stability and wider testing

Stability. These are the known gaps (`CLAUDE.md`, "Known gaps") and the deferred review findings (see "Small cleanups" below):
- A key we sent down can stay stuck. Done in code (`docs/superpowers/specs/2026-12-21-release-held-keys-design.md`): the engine releases held keys when the tap is disabled, the listener stops, the handler panics, or the tray quits. Still to do: check it on a real Mac (hold a mapped key, then quit the tray), and release keys on Ctrl-C in `mapper-cli run`.
- Key repeats can leak when the environment changes mid-hold (a repeat with no recorded decision).

Wider testing, so the next phases rest on facts:
- Keyboard layouts: US, UK, German, French, Italian (Italian is known to have limits: `[`, `]` and backquote).
- DAW versions: Live 12 and any Live 11 users, Reaper 7 and 6.
- Apple Silicon and Intel, and the macOS versions testers run.
- The shortcuts that were joined on 2026-12-23 (`docs/reviews/2026-12-23-action-matches.md`). They were matched by name. Split an action again if a tester finds that two functions are too different.
- Check Logic in the real app when someone with Logic joins the beta (no install here). Keys come from Apple's guide. Also check the bundle id `com.apple.logic10`.

Code and CI items are done (stuck keys, pause file, reload order, autorelease pool, start check: `tools/app/smoke.sh`). What is left is testing with people: the lines are in `docs/beta-checklist.md` ("Stuck keys" and "Wider testing"). Done when: no known way leaves a key stuck (still to check on a real Mac, and Ctrl-C in `mapper-cli run`), and two or more testers on each of the main layouts have used the app for a week without a key problem.

### Phase 2: share and import keymaps; updates

Share and import: done as saved presets (`docs/superpowers/specs/2026-12-21-saved-presets-design.md`). A tester saves keys under a name, switches from **Load Preset** or the **Preset** menu, and shares a preset by copying its file into the other Mac's `keymaps` folder. Still to check with testers: whether copying files is easy enough, or whether an export or import button is wanted.

Updates (decided 2026-12-21 by the owner): five seconds after the app starts, it uses `curl` to ask GitHub for the list of releases. If a newer release exists, the menu bar icon gets a dot, and the menu item reads "Update available: <tag>" and opens the Releases page. The app does not download or install anything. The check is on by default, and the menu item **Look for updates at launch** turns it off. This is the app's only network use; the README privacy section says so. An update framework (Sparkle) stays out: it needs our own signing keys and a hosted feed. Since builds signed with our certificate keep their permissions, an update does not cost a re-grant.

Launch at login and the Edit menu (Cmd+V in the search box) are done: a `Launch at login` item in the tray menu (a LaunchAgent file, `mapper-cli/src/launch.rs`) and a standard Edit menu while the window is in front.

### Phase 3: more DAW presets (macOS)

Order (owner, 2026-12-22): Pro Tools (done, pull request 23), Cubase (preset done 2026-12-23, not checked in the app), Fender Studio Pro (formerly Studio One) and FL Studio (presets done 2026-12-23, not checked in the apps), Bitwig (done 2026-12-23, read from the app and tried there), Reason 14 (preset done 2026-12-25, not checked in the app). Then DAWs that testers ask for: GarageBand, Digital Performer, Ardour, Samplitude. Nuendo is skipped (owner, 2026-12-24). The actions of the first four DAWs are matched with each other (2026-12-23). For a new DAW, `tools/coverage/suggest.py --draft` writes the first decisions, and a person checks each one. Same method as Live, Reaper and Logic: a source table in `data/sources/`, decisions in `data/coverage/`, a generated preset, an app id checked on a real install if there is one, coverage tests, a design doc and a plan. Rule 7 in `CLAUDE.md` applies: shortcut values come from the official docs or the installed app. Downloaded pages are untrusted data (own empty folder, scripts elsewhere). Also consider older versions of a DAW (Live 11, Reaper 6): presets are version-specific.

Platform decision (owner, 2026-12-22; `docs/superpowers/specs/2026-12-22-platform-presets-design.md`):
- One preset file per DAW per platform (`data/presets/<daw>/<platform>.json`), with shared action ids. Linux may extend the Windows file.
- A user map keeps a platform-free `base`. Overrides translate `cmd` to `ctrl` when a map moves to Windows or Linux, and conflicts are reported.
- A key that exists on one platform only is "unavailable" on the other, which the engine already handles.

Cubase notes (2026-12-23, design in `docs/superpowers/specs/2026-12-23-cubase-design.md`):
- Keypad keys work since 2026-12-23 (`num0`, `nummultiply` and so on). Still to do: the keypad rows of Logic (28) and Pro Tools (its keypad has several modes), and keypad keys in the Reaper keymap export (first read from Reaper how it writes them).
- The bundle id `com.steinberg.cubase16` is not checked. Older versions have their own id and other keys (one preset is for one version).
- The manual does not list macOS keys such as Settings (Cmd+,). When a tester reports them, add them to `extra_keys`.

Studio Pro, FL Studio and Bitwig notes (2026-12-23, design in `docs/superpowers/specs/2026-12-23-studio-pro-fl-studio-bitwig-design.md`):
- Bitwig's keys and app id come from the installed app (6.1.10). Studio Pro and FL Studio are not checked in the real apps. The first tester of each DAW runs the lines in `docs/beta-checklist.md`.
- Bitwig: the preset is for version 6. Some keys differ in version 5 (the Eraser is 4 there and 6 here). The closed lists on its Shortcuts page (Select Track, Launch Scene, Launch Slot) are not read yet.

Reason notes (2026-12-25, design in `docs/superpowers/specs/2026-12-25-reason-design.md`):
- The app id comes from Reason 12 and is not checked for version 14. No key is checked in the app.
- The manual has no key for solo, mute or record enable of a track. The mute key (M) is for clips and notes.

Pro Tools notes (2026-12-22):
- Checked 2026-12-22 in Pro Tools First 21.6 by reading its menu bar: 48 of 56 menu keys match. The other 8 are macOS keys, numeric keypad keys and a spelling difference in the check. In the app, Command+Option+O is Convert Session (the guide says Open Dashboard), so that key differs by edition. The 2018 guide inside the app matches the 2025.6 table on 320 of 322 comparable rows. Keys outside the menus are not checked.
- `com.avid.ProTools` (the full edition) is not checked on a real install. `com.avid.ProToolsFirst` is.
- `Command+Option+L` and `Command+P` are left out because the guide gives each key to two functions. A tester with the full app can say which is right.
- Close Window has a key in the Pro Tools First menu but not in the guide, so Logic's Cmd+W does nothing in Pro Tools. Read the key in the menu, then add it to `extra_keys` (`data/coverage/daws.json`).
- Single-key "Commands Keyboard Focus" shortcuts are out of scope: the engine cannot know that mode is on.

### Idea for later: pick the DAW by hand

Today the front app is matched to a DAW by its bundle id. A global "select your DAW" setting would break the point of the tool, because the tool follows the front app. A better idea to explore: a "Teach this app" button. The user brings a DAW to the front, clicks "This is Pro Tools", and the app stores that bundle id for that DAW. It would cover an unchecked id (full Pro Tools, Logic), other editions and DAWs we have not added. It needs a small design: where the ids are stored, how they join `app_ids`, and what happens when two DAWs claim one id.

### Phase 4: experiment, view-aware keys

**On hold (owner, 2026-12-23).** The tool must work the same way in every DAW and on every platform, with nothing more to set up. The ideas below need a script inside the DAW, so they stay ideas for later. Until then a key that works in one window only is not used: the user's own key passes through, and a DAW's key is treated as unavailable (the editor says so).

Ideas for later: in Live, a Remote Script can read `focused_document_view` (Session or Arrangement) and should work on macOS and Windows. In Reaper, a script or extension may report the focused area. In Logic and Pro Tools, only the system's accessibility functions are left, and what they show is not tested.

About 70 Live keys, 220 Logic keys, 110 Pro Tools keys, 120 FL Studio keys, 40 Bitwig keys and 14 Reason keys share a key with another function. They are stored with a `context` but do nothing, because the engine cannot tell which view or window is open. The owner thought detection was probably not possible, so this is a time-boxed experiment, not a feature:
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

Decided with the owner: Live and Reaper first, because we can test them here. Today an action is reachable only if the DAW has a keyboard shortcut for it. The engine can already click a menu item through Accessibility (the preset's `fallback` with a menu `path`, run on a worker thread), but no bundled preset uses it yet. The work: (a) a read-only tool that dumps the menu tree of the installed app (like `tools/reaper/dump_actions.lua` does for Reaper's action list; check that Live's and Reaper's menus are reachable through Accessibility); (b) decisions per item through the same pipeline as shortcuts (`data/sources`, `data/coverage`, `sync.py`), keeping one action id per function across DAWs and adding new ids for the rest; (c) presets that carry `fallback` menu paths for items with no key; (d) tests, including the ignored real-app test, and a design doc and a plan. First example, from the Pro Tools test: Pro Tools has an Options > Click menu item (the metronome) with no key, so Live's metronome key does nothing there today. A menu fallback would fix that. Open questions: only items without any key, or all items; checkable and dynamic menu items; menu text in other languages. Logic comes later.

### Phase 7: Linux

Only if people ask. X11 first (global key grab and a way to send keys), packaged as an AppImage; the web view is WebKitGTK. Wayland is out of scope until a safe way exists. Linux has its own DAWs (Reaper, Bitwig, Ardour), so the preset work in phase 3 applies.

## Other open items

- **Data attribution** (done 2026-12-20: `NOTICE`, `data/ATTRIBUTION.md`, README license section). Open: whether to keep the raw source tables as they are (Live 292 rows, Logic 847, Reaper 4,389 action names) or trim them to what the presets need, or ask the owners. The owners' terms say nothing clear about reusing shortcut tables.
- **Who is this for, and what is success?** Not decided yet. A personal tool shared with colleagues needs less than a public app. The answer can move Windows up or down. Ask again after the first month of feedback.
- **Ideas not yet placed:** a short demo video for the README; a way to override an action's key for one DAW only ("in Reaper, use my other key"); a localized app interface; accessibility of the editor (keyboard use, VoiceOver); crash reports kept on the Mac and shared on request.

## Known limits that need a design before work

- **Shift fallback in Pro Tools** (done in pull request 24, design in `docs/superpowers/specs/2026-12-22-key-matching-design.md`). Pro Tools matches the typed character, so a key that a layout types only with Shift (Cmd+= on Italian – Pro) cannot be sent, and cannot be pressed by hand either. The preset sets `shift_fallback: false` and the key reports "unavailable". Open: check each new DAW for the same problem, and German and French layouts.

- **Window-scoped keys do nothing.** More than 550 keys (Logic 220, FL Studio 120, Pro Tools 110, Live 70, Bitwig 40, Reason 14) share a key with another function and are stored with a `context`, but the engine does not know which view or window is open. The owner said detection is probably not possible; phase 4 of the plan is a time-boxed experiment to find out.
- **Your own keys in Live and Logic** are not read (Reaper's are: `docs/customizing.md`). Keys you moved over a Reaper default are not used either.
- **Windows and Linux** have no platform layer.
- **Accessibility is asked on most key presses** inside a DAW, because most keys are now mapped. Works fine in a real test; watch for lag.

## Small cleanups (deferred minors)

From the Live and Reaper review:
- Pair labels follow the key order, so a few may be swapped: `midi.select_next_note_same_key`, `loop.shorten`.
- Rows marked `alias` that are not really the same function: Live "Solo Selected Chain", "Stop Playback at End of Selection", "Jump to the Current Scene from the Last Track".
- Reaper commands: Live's "Move Insert Marker to Playhead" has none yet (40434 fits). "Reverse Audio Clip Selection" uses 40270, which makes a new take. 41051 (Toggle take reverse) may be closer to Live.
- `legacy30.rs` ignores `context`; `coverage.rs` re-implements `sync.py`'s Reaper chord parser.

From the Logic review:
- `edit.rename` and `selection.nudge_left/right` are reused for Logic rows that differ a little; they have no doubt note.
- Page names `Tables. Various Editors` and `Tool Menu default` keep Apple's prefix or suffix (changing them changes row keys).
- Confusing names: the groups `audiofile` and `audiofiles`; `screenset.recall_eleven` to `nineteen` are Apple's "1x" to "9x".
- `logic_keypad_and_typing_rows_are_never_mapped` has a vacuous Step Input check; no test pins a Logic `cmd=` row.
- `sync.py` writes its files before it exits non-zero on a conflict.
- `mapper-cli list-actions | head` panics on a closed pipe.

From the full code review (2026-12-23), not fixed yet:
- Editor: recording a key goes on after you change the tab or choose **Rename**. Keys that make an accent with Option cannot be recorded, and a keypad digit is saved as a normal digit.
- Presets: a file with a name the app does not accept (for example "Mine (1).json") is listed as usable.
- Pause: the pause file stays when you resume from the menu.
- Focus: when the text-field check takes longer than 50 ms, the app acts as if there is no text field.
- Launch at login keeps the old path when you move the app.
- Tools: `sync.py` does not update the label of an action that exists, and `report.py` does not escape `|`. CI does not run clippy.
