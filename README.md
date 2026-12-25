# Shortcut Mapper

Use **one set of keyboard shortcuts in every DAW**.

Every DAW has its own shortcuts. If you know Ableton Live well, switching to Logic Pro or Reaper is painful. Your hands press the wrong keys.

Shortcut Mapper fixes this. You keep your own keys. The tool turns each key into an *action* (like "split clip"). Then it sends the shortcut that the DAW in front of you really uses.

> **Status: beta (0.1.4-beta).** It works on macOS with Ableton Live, Logic Pro, Pro Tools and Reaper. Cubase 16, Fender Studio Pro 8 (formerly Studio One), FL Studio, Bitwig Studio 6 and Reason 14 are new, and nobody has worked with them for long yet. Windows and Linux are planned but not built yet.

## For testers: the app

**DAW Shortcuts Mapper** is a menu bar app. You do not need Rust or a terminal.

1. Download the latest `.zip` from the [Releases page](https://github.com/federico-pepe/shortcut-mapper/releases), open it and move the app to Applications.
2. Right-click the app and choose **Open**. (It is not signed by Apple, so macOS asks once. If there is no Open button, run `xattr -dr com.apple.quarantine "/Applications/DAW Shortcuts Mapper.app"` in Terminal.)
3. Follow the setup: allow **Accessibility** and **Input Monitoring**, pick your main DAW, pick the keys you want.
4. Use **Edit shortcuts…** in the menu bar to change any key. It lists every action, with the common ones first, and there is a search box. The **Load Preset** drop-down starts again from another DAW's keys (Reaper's, for example) or from a preset that you saved under a name. The **Preset** item in the menu bar does the same. To share a preset, copy its file from the `keymaps` folder. "Hide actions this DAW doesn't have" tidies the list. If you bound your own key in Reaper to a function that has no default key, the app uses it.
5. Something wrong? Use **Send feedback** in the menu and paste what **Copy diagnostic info** gives you.

The app is not signed with an Apple certificate. Builds signed with the project's own certificate keep their permissions across updates; the first time you move to such a build, and after any build signed differently, macOS asks for the two permissions again. See [docs/signing.md](docs/signing.md). The setup window explains how. The full list of things to try is in [docs/beta-checklist.md](docs/beta-checklist.md).

The rest of this page is for people who build or change the tool.

## How it works

```
You press Ctrl+Shift+E
        │
        ▼
 "clip.split"        ← the action your key means
        │
        ▼
 Reaper is in front → send "S"   (Reaper's own split key)
 Logic is in front  → send "Cmd+T"
```

1. You pick a **base DAW**. Your keys start as that DAW's default keys.
2. You can **override** any action with your own key.
3. When you press a key, the tool finds the action. It then sends the native shortcut of the DAW that is in front.
4. Your original key is hidden, so the DAW never sees it.

The tool only acts when a supported DAW is in front. It does nothing in other apps. It also does nothing while you type in a text field.

## What you need

- A Mac. (Windows and Linux are not supported yet.)
- [Rust](https://rustup.rs) (the repo pins the stable toolchain).
- Two macOS permissions for your terminal or the tray app:
  - **Accessibility**
  - **Input Monitoring**

  Set them in *System Settings → Privacy & Security*.

## Install and build

```sh
git clone https://github.com/federico-pepe/shortcut-mapper.git
cd shortcut-mapper
cargo build --release
```

## Quick start

1. Check that the example map is valid:

   ```sh
   cargo run -p mapper-cli -- validate examples/usermap.json
   ```

2. Copy it to the config folder:

   ```sh
   mkdir -p "$HOME/Library/Application Support/shortcut-mapper"
   cp examples/usermap.json "$HOME/Library/Application Support/shortcut-mapper/usermap.json"
   ```

3. Start the remapper:

   ```sh
   cargo run -p mapper-cli -- run
   ```

   Press `Ctrl-C` to stop it. Or use the menu bar app instead:

   ```sh
   cargo run -p mapper-tray
   ```

4. Open a supported DAW and press one of your keys.

You can pause and resume from another terminal:

```sh
cargo run -p mapper-cli -- pause
cargo run -p mapper-cli -- resume
```

## Commands

| Command | What it does |
| --- | --- |
| `mapper-cli run` | Start the remapper. |
| `mapper-cli pause` / `resume` | Turn remapping off and on while it runs. |
| `mapper-cli validate FILE` | Check a user map, preset or action list against its schema. |
| `mapper-cli list-actions` | Print every action name. |
| `mapper-cli layout` | Show how each printable key maps to your keyboard layout. |
| `mapper-cli export reaper --out FILE` | Write a Reaper keymap file. See [Reaper export](docs/reaper-export.md). |

`run` and `export` accept `--usermap FILE` (default: `usermap.json` in the config folder) and `--presets DIR`.

## Make your own shortcuts

Your shortcuts live in one small JSON file:

```json
{
  "name": "my-live-style",
  "base": "ableton-live",
  "overrides": {
    "clip.split": "ctrl+shift+e"
  }
}
```

- `base` is the DAW whose keys you start from.
- `overrides` changes single actions.

Read the full guide: [Customizing your shortcuts](docs/customizing.md).

## How much is covered

The tool knows **1787 actions**. They come from every keyboard shortcut in the Ableton Live 12 manual (Mac), every default shortcut in Reaper 7.86, every key command in Apple's Logic Pro key-command tables, the Pro Tools 2025.6 shortcuts guide, the default key commands in the Cubase Pro 16 manual, Fender's key sheet for Studio Pro 8, the shortcuts page of the FL Studio manual, the default keyboard mappings of Bitwig Studio 6.1.10, and the Key Commands chapter of the Reason 14 manual. Where DAWs do the same or nearly the same thing, they share one action name. These matches were made by comparing names, and most were [not tried in the DAWs yet](docs/reviews/2026-12-23-action-matches.md). Where a DAW has no such function, it marks the action `unsupported`: the key does nothing, and the editor has a note under **Activity**.

Many keys do different jobs in different views or windows. The tool does not know which view is open, so one function holds the key and the others are stored but not used yet (about 70 in Live, about 220 in Logic, 110 in Pro Tools, 120 in FL Studio, 40 in Bitwig and 14 in Reason). See the [coverage report](docs/coverage.md) for the numbers, what was left out and why.

## Supported DAWs

| DAW | Version checked | Notes |
| --- | --- | --- |
| Ableton Live | 12 | Every keyboard shortcut in the manual (Mac column). |
| Reaper | 7.86 | Every default shortcut in the Main section, read from the installed app. Can also be exported as a keymap file. |
| Logic Pro | 13 docs | Every key command in Apple's key-command tables (numeric-keypad keys and the Step Input Keyboard are left out). Not tested in the real app: there is no Logic install here. |
| Pro Tools | 2025.6 guide | Every key in Avid's Pro Tools Shortcuts Guide for the Mac, except the mouse actions, the numeric keypad and the single-key "Commands Keyboard Focus" mode. Works with Pro Tools and Pro Tools First. Menu keys checked in Pro Tools First 21.6 (see below). The rest is not tested in the real app. The app ids are `com.avid.ProTools` (not checked) and `com.avid.ProToolsFirst` (checked). Of the 56 menu items with a key in Pro Tools First, 48 match the preset. The other 8 are macOS keys (Quit, Close Window), numeric keypad keys that the menu shows as plain digits (Window menu, Elastic and MIDI Real-Time Properties) and one key that only needs a different spelling in the check. Pro Tools First has fewer functions than the full version, so some keys may not exist there. |
| Cubase | Pro 16 manual | Every default key command in Steinberg's Operation Manual, with the numeric keypad (Cubase uses it for Record, Cycle and the locators). You do not need a keypad to reach them with another DAW's keys. Not tested in the real app yet. |
| Fender Studio Pro | 8 key sheet | Formerly PreSonus Studio One. Every key in Fender's Key Command Sheet with a clear Mac key, corrected with the online manual. Not tested in the real app yet. |
| FL Studio | Online manual, December 2026 | Every key on the manual's shortcuts page with a clear Mac key. Keys of the Mixer, Channel Rack, Piano roll, Browser and Event Editor are stored but not used yet, unless the Playlist has the same function. If "Typing keyboard to piano keyboard" is on in FL Studio, single letters play notes. Not tested in the real app yet. |
| Bitwig Studio | 6.1.10 | Every default key on the Shortcuts page of the installed app, except keys that only move a selection. The most common ones were also tried with Live's keys. Version 5 has some other keys. |
| Reason | 14 manual | Every Mac key in the Key Commands chapter of the manual, except keys that only move a selection, dialog buttons and the On-screen Piano Keys. Keys of single devices are stored but not used yet. Not tested in the real app yet. |

Some actions have no shortcut in a DAW. When you press such a key, the key is ignored and a note appears once under **Activity** in the editor. The exception is plain navigation keys (Tab, Enter, Esc, the arrows, Page Up/Down, Home and End) the numeric keypad without a modifier, and Cmd+Tab and Cmd+Shift+Tab: these are left alone by default, so the front DAW keeps its own use of them. You can change this per key in your user map (see [customizing](docs/customizing.md#keys-the-front-daw-cannot-handle)).

## Keyboards that are not US

Key names are **characters**, not key positions. So `minus` means "the key that types `-` on your keyboard". The tool reads your active layout and follows it when you switch layouts. It is tested on *Italian – Pro*.

One limit: characters that need the Option key (for example `[` on the Italian layout) cannot be sent. The tool tells you once and ignores the key. The same happens in Pro Tools, Cubase, Studio Pro, FL Studio, Bitwig and Reason for keys that the layout types only with Shift (for example `Cmd+=` on the Italian layout): Pro Tools reads the added Shift as another shortcut, and the others probably do too, so the tool sends nothing. Those keys cannot be pressed by hand on that layout either.

## More documentation

- [Changelog](CHANGELOG.md): the main changes in each version.
- [Customizing your shortcuts](docs/customizing.md): the file formats and all key and action names.
- [How it works](docs/architecture.md): the parts of the code and the rules behind them.
- [Reaper export](docs/reaper-export.md): how the keymap file works, and what we learned about Reaper.
- [Coverage report](docs/coverage.md): what is covered, what was left out, and the doubts.
- [Roadmap](docs/roadmap.md): what is not done yet.
- [Design](docs/superpowers/specs/2026-12-18-shortcut-mapper-design.md): goals, non-goals and decisions.
- [CLAUDE.md](CLAUDE.md): notes for people (and AI helpers) who work on the code.

## Run the tests

```sh
cargo test --workspace
```

One test is marked *ignored*. It needs a real Accessibility permission. Run it by hand with `cargo test -p mapper-macos -- --ignored finder`.

## Known limits

- macOS only.
- View-specific keys (for example "only in Session View") are stored but not used yet. The tool cannot tell which view is open.
- You cannot remove a Reaper default key with a keymap file. Delete it in Reaper's action list.
- The bundle IDs of Logic Pro, Pro Tools (`com.avid.ProTools`), Cubase (`com.steinberg.cubase16`), Fender Studio Pro (`com.presonus.studioone2`), FL Studio (`com.image-line.flstudio`) and Reason (`se.propellerheads.reason`) are not checked against a real install.

## Privacy

The app has to see your key presses, so here is exactly what it does with them.

- It looks at each key press once, to find the action for it. It does not record, store or send what you type, and it leaves keys alone in text fields and in apps that are not a supported DAW.
- It makes one network request. A few seconds after it starts, it asks GitHub for the list of releases (`https://api.github.com/repos/federico-pepe/shortcut-mapper/releases`). It uses the `curl` program that comes with macOS. The request has no personal data and no name except the program name. GitHub sees your IP address, as with any web request. If a newer version exists, the menu bar icon gets a dot and the menu says so. The app does not download or install anything. To turn the request off, clear **Look for updates at launch** in the menu. The app saves this choice in `settings.json`.
- It opens a GitHub page in your browser when you choose **Send feedback** or **Check for updates**.
- Files it keeps, all in `~/Library/Application Support/shortcut-mapper/`: your shortcuts (`usermap.json`, plus `usermap.backup.json` after loading a preset), your saved presets (the `keymaps` folder), a few settings (`settings.json`), and `activity.log` with recent notices such as "`clip.consolidate` has no binding in reaper" (action names and DAW names, never typed text).
- If you use Reaper, the app reads your own Reaper keymap (`reaper-kb.ini`) on your Mac, to find keys you bound yourself. Nothing from it is logged or sent.
- **Copy diagnostic info** puts text on your clipboard only when you ask. It has the app and macOS versions, the two permissions, your main DAW, a short sample of your keyboard layout and the DAW in front. It does not list your shortcuts. You paste it into a bug report yourself.

## License

The code and original files in this repository are under the [MIT License](LICENSE). The shortcut names and keys in `data/` describe other companies' products (Ableton Live, Reaper, Logic Pro, Pro Tools, Cubase, Fender Studio Pro, FL Studio, Bitwig Studio, Reason) and come from their public documentation (for Reaper, from the app's own action list); the MIT license does not give you rights to those products or their documentation. Names and trademarks belong to their owners, and this project is not affiliated with them. Where each table comes from is in [`data/ATTRIBUTION.md`](data/ATTRIBUTION.md), and the notice is in [`NOTICE`](NOTICE).

The icons in the app window come from [Bootstrap Icons](https://icons.getbootstrap.com), Copyright (c) 2019-2024 The Bootstrap Authors, under the MIT License. The full license text is in [`NOTICE`](NOTICE).
