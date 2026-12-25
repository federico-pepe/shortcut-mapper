# Customizing your shortcuts

You change your shortcuts by writing one small JSON file. You never edit the built-in presets.

## Where the file goes

| Item | Location |
| --- | --- |
| Your user map | `~/Library/Application Support/shortcut-mapper/usermap.json` |
| Pause switch | a file named `paused` in the same folder (`mapper-cli pause` makes it) |

Use `--usermap FILE` to load a map from somewhere else. Set `SHORTCUT_MAPPER_HOME` to move the whole folder.

## The user map

```json
{
  "name": "my-live-style",
  "base": "ableton-live",
  "note": "Start from Live's keys. Split is Ctrl+Shift+E everywhere.",
  "overrides": {
    "clip.split": "ctrl+shift+e"
  }
}
```

| Field | Needed | Meaning |
| --- | --- | --- |
| `name` | yes | A label for your map. |
| `base` | yes | The DAW whose default keys you start from: `ableton-live`, `bitwig`, `cubase`, `fl-studio`, `logic-pro`, `pro-tools`, `reaper`, `reason` or `studio-pro`. Use `none` to start with no keys at all. |
| `overrides` | no | Actions you want on a different key. A value of `null` means the action has no key. |
| `note` | no | Text for you. The tool ignores it. |

JSON has no comments, so use `note` instead.

### What "base" means

Your keys come from the **base** DAW. If `base` is `ableton-live`, then `Cmd+T` is "new audio track" in every DAW, because it is in Live.

The shortcut the tool **sends** comes from the DAW that is in front. In Reaper that is `Cmd+T` too. In Logic it is `Cmd+Option+A`.

### Rules

- Two actions cannot share one key. The tool stops with an error that names both actions. Live already uses many keys, so check the [coverage report](coverage.md) before you choose one. If your override hits a key Live uses for something else, you get this error and can pick another key.
- You may **swap** two keys. For example, give `edit.undo` the key that `clip.split` had, and the other way round.
- If the DAW in front already uses your key for the same action, the key passes straight through.
- If the DAW in front has no shortcut for an action, the key is ignored and a notice appears once under **Activity** in the editor. Plain navigation keys (Tab, Enter, Esc, the arrows, Page Up/Down, Home, End), keypad keys without a modifier, and Cmd+Tab and Cmd+Shift+Tab are the exception: they pass through to the DAW unchanged. You can change this in your user map: see [Keys the front DAW cannot handle](#keys-the-front-daw-cannot-handle).

### Check your file

```sh
mapper-cli validate usermap.json
```

It checks the file against `schemas/usermap.schema.json`. Editors that understand JSON Schema can use the same file for hints. The `$schema` line in `examples/usermap.json` shows how.

## Writing a key

A key is written as modifiers and a key, joined with `+`:

```
ctrl+shift+e
ctrl+alt+a
space
f9
```

Case does not matter.

**Modifiers:** `cmd` (also `command`, `meta`), `ctrl` (`control`), `alt` (`option`, `opt`), `shift`.

**Keys:**

| Group | Names |
| --- | --- |
| Letters and digits | `a` to `z`, `0` to `9` |
| Punctuation | `minus` `plus` `equal` `comma` `period` `slash` `backslash` `semicolon` `quote` `backquote` `bracketleft` `bracketright` |
| Other keys | `space` `enter` `tab` `backspace` `delete` `escape` `home` `end` `pageup` `pagedown` `insert` `left` `right` `up` `down` |
| Function keys | `f1` to `f20` |
| Numeric keypad | `num0` to `num9` `nummultiply` `numdivide` `numplus` `numminus` `numdecimal` `numenter` `numequal` |

### Letters and punctuation are characters

`minus` means "the key that types `-` on your keyboard". It is **not** a fixed spot on the keyboard. This keeps your shortcuts right on Italian, German, French and other layouts. Switch layouts and the tool follows.

If a character cannot be typed on your layout (even with Shift), the action is reported as unavailable. Run `mapper-cli layout` to see what your layout can type.

Space, enter, tab, backspace, delete, escape, home, end, page up, page down, insert, the arrows, the function keys and the numeric keypad are physical keys. They do not change with the layout.

A keypad key is not the same as the main key with that character: `num1` is not `1`. Cubase uses the keypad for Record, Cycle and the locators. The Reaper keymap export leaves keypad keys out and says so.

## Actions

There are **1787 actions**. Run `mapper-cli list-actions` for the full list. The names come from `data/actions.json`. The first part of a name is its group:

`arrangement` (3), `audio` (12), `audiofile` (41), `audiofiles` (15), `automation` (48), `browser` (48), `channel` (7), `clip` (151), `comping` (5), `cursor` (15), `curve` (6), `dashboard` (16), `device` (7), `docker` (1), `edit` (142), `editor` (6), `environment` (22), `event` (18), `file` (38), `focus` (23), `grid` (12), `group` (12), `help` (7), `lane` (29), `library` (5), `loop` (22), `lyrics` (1), `marker` (63), `midi` (127), `mixer` (54), `mode` (2), `nudge` (9), `options` (10), `punch` (8), `quantize` (5), `region` (11), `remote` (10), `sample` (4), `sampler` (19), `score` (46), `screenset` (27), `selection` (20), `sequencer` (152), `session` (32), `take` (19), `tempo` (22), `time` (10), `toolbar` (1), `track` (87), `transient` (3), `transport` (61), `value` (12), `view` (129), `warp` (6), `window` (126).

Examples: `clip.split`, `transport.play_stop`, `track.new_audio`, `edit.undo`, `view.toggle_mixer`, `marker.go_to_one`, `session.launch_clip`.

A newer version of the app can replace an action name, for example when two actions become one. A map with an old name still works. The app writes the new name the next time you change a key. The old names are in `data/renamed_actions.json`. If your map had a key for both of the joined actions, the key under the current name stays.

Each action has a label in `data/actions.json`. The [coverage report](coverage.md) lists which actions exist in only one DAW and which have a key in both.

## Presets

A preset says which shortcut a DAW uses for each action. Presets are in `data/presets/<daw>/<platform>.json`.

```json
{
  "daw": "reaper",
  "version": "7.86",
  "platform": "macos",
  "app_ids": ["com.cockos.reaper"],
  "note": "Where these values came from.",
  "actions": {
    "clip.split":  { "keys": "s", "note": "Item: Split items at edit or play cursor (40012)" },
    "track.mute":  { "unsupported": true, "note": "No default shortcut in this DAW." },
    "view.toggle_browser": {
      "fallback": { "type": "menu", "path": ["View", "Media Explorer"] }
    }
  }
}
```

| Field | Meaning |
| --- | --- |
| `daw` | Name used in `base`. |
| `version` | The DAW version you checked the keys against. |
| `platform` | `macos` for now. |
| `app_ids` | The app's bundle IDs. This is how the tool knows which DAW is in front. |
| `shift_fallback` | Optional. `false` means the tool never adds Shift to a chord for this DAW when your layout types the key only with Shift. The key is reported unavailable instead. The default is `true`. |
| `actions` | One entry per action. |

Each action entry is one of three kinds:

- `keys`: send this shortcut. You may add `context` (not used yet) and `note`.
- `fallback`: no shortcut exists, so click a menu item. `path` lists the menu names from the top.
- `unsupported: true`: the DAW cannot do this, or has no default key.

### Add or change a preset

To correct a built-in value for yourself, put a file in a folder and point to it:

```
my-presets/
  reaper/
    macos.json
```

```sh
mapper-cli run --presets my-presets
```

A file there replaces the built-in preset with the same `daw` name. Start by copying the built-in file from `data/presets/`.

To add a new DAW, add a preset file that names its `app_ids`. Only actions found in `data/actions.json` are allowed.

**Always check a shortcut in the real DAW or its official manual.** Say where it came from in `note`.

## The shortcut editor (the app)

The menu bar app has a window, **Edit shortcuts…**, that writes this file for you. It lists every action (the common ones first, with a search box), shows your key, and has **Change**, **Reset** and **Remove** buttons. **Change** listens for the next key you press. If the key is used by another action, the editor says which one and offers to take it from there.

What the buttons write: **Change** adds an entry to `overrides`; **Reset** deletes the entry; **Remove** writes `null`. The first setup writes `base` (your DAW, another DAW, or `none`). The editor never changes the built-in presets.

The **Load Preset** drop-down at the top picks whose keys you press. It lists your saved presets first (see "Saved presets and sharing" below). Then it lists the DAW keys: Ableton Live, Bitwig Studio, Cubase, Fender Studio Pro, FL Studio, Logic Pro, Pro Tools, Reaper, Reason or Empty.

A DAW's own keys write `base` and remove every override. Once you change a key, the drop-down reads "My preset (based on …)". If you pick a DAW again, its original keys come back. This discards your overrides, so the editor asks first if no saved preset holds them. It copies your old file to `usermap.backup.json` in the config folder. The app keeps one backup and overwrites it each time. To get your keys back, copy the backup over `usermap.json` while the app is closed. Your `on_unavailable`, `pass_keys` and `swallow_keys` settings stay.

**Settings > Advanced mode** shows the technical action ids (such as `transport.play_stop`) under each action; they are hidden by default. The choice is saved in `settings.json`.

**Show …** only changes which DAW's keys are listed under each action. "Hide actions this DAW doesn't have" removes the actions that DAW lacks from the list.

The editor applies every change at once. You do not need to restart the app.

## Your own Reaper keys

Reaper has 57 functions in our list that have no key in its default keymap (for example "Toggle metronome"). Each of them has a key in at least one other DAW. If you bound a key to such a function in Reaper yourself, the app reads it from `~/Library/Application Support/REAPER/reaper-kb.ini` and sends that key. The editor shows it as "(your own key in Reaper)". The file is only read on your Mac; nothing from it is logged or sent anywhere.

Only gaps are filled: a key you moved away from one of Reaper's own defaults is not used (Reaper's default key is still what the app sends), and scripts, custom actions and mouse or MIDI bindings are ignored. The app notices a changed file within a few seconds. To use another file, set `SHORTCUT_MAPPER_REAPER_KB` to its path.

## Keys the front DAW cannot handle

Sometimes you press a key whose action the DAW in front does not have. By default the key is swallowed and a notice appears once under **Activity** in the editor. Plain navigation keys (Tab, Enter, Esc, the arrows, Page Up/Down, Home, End), keypad keys without a modifier, and Cmd+Tab and Cmd+Shift+Tab are the exception: they always pass through.

Three optional settings in your user map change this:

```json
{
  "name": "my-live-style",
  "base": "ableton-live",
  "on_unavailable": "swallow",
  "pass_keys": ["cmd+m"],
  "swallow_keys": ["tab"]
}
```

- `on_unavailable`: `"swallow"` (the default) or `"pass"`. With `"pass"`, every such key reaches the DAW in front.
- `pass_keys`: keys that always reach the DAW in front, even with `"swallow"`.
- `swallow_keys`: keys that are always swallowed with the notice when the DAW in front lacks the action, even plain navigation keys.

The order is: `swallow_keys`, then `pass_keys`, then `on_unavailable`, then the navigation rule. A key in both lists is an error. These settings never change a key whose action the DAW does have.

## Saved presets and sharing

Your changes can be kept under a name, so you can try a different set of keys and go back. In **Edit shortcuts…**, open **Load Preset** and choose "Save current keys as…". Type a name (letters, digits, spaces, `-` and `_`, up to 60 characters) and save. The preset now shows in the list, and in the **Preset** item of the menu bar menu, where you can switch with one click. That menu also lists the keys of each DAW and an empty set. If you have changes that no preset holds, the editor opens and asks first.

While a saved preset is active, every change you make is also written to its file, so the preset always holds your latest keys. **Rename** and **Delete** appear next to the drop-down while one is active. Deleting a preset does not change your keys. Loading a DAW's own keys, or finishing the setup again, leaves no preset active, so it never changes a saved one.

A saved preset is one file in the `keymaps` folder of the config folder: `~/Library/Application Support/shortcut-mapper/keymaps/<name>.json`. The format is the same as `usermap.json`, and the file names its base DAW, so it works for a colleague with any starting DAW.

To share a preset, send the file. To use a file you got, put it in the `keymaps` folder (**Open config folder** in the menu). It appears in the list within a few seconds, or when you open the editor again. If a file cannot be used, the list shows it with the reason, and the app keeps your current keys. A common reason is that two actions in the file share one key.

If you switch to a preset while you have changes that no preset holds, the editor asks first and copies your keys to `usermap.backup.json`.
