# Reaper export

Reaper can import a keymap file. So for Reaper you do not need the remapper running. You write your shortcuts into a file once, and Reaper uses them by itself. There is no delay and nothing runs in the background.

## Use it

```sh
mapper-cli export reaper --usermap usermap.json --out my-reaper.ReaperKeyMap
```

Then in Reaper:

1. Open **Actions → Show action list…**
2. Click **Key map… → Import…** and pick the file.

Tip: export your current keymap first (**Key map… → Export**), so you can go back.

The command prints one line telling you how many actions it skipped. An action is skipped if Reaper has no command for it (many Live-only functions) or if its key only applies in one Live view. Add `--verbose` to list them.

## What the export does and does not do

- It **adds** your keys. It writes one `KEY` line for each action in your map.
- It does **not** remove Reaper's own default keys. A keymap file cannot do that. If you moved split from `S` to `Ctrl+Shift+E`, then `S` still splits too. Delete the old key in the action list if you want it gone.
- Do not run the remapper in Reaper at the same time. Reaper already handles your keys.

## The file format

Reaper keymap files are plain text. One line binds one key:

```
KEY <modifiers> <key code> <command id> <section>
```

| Part | Meaning |
| --- | --- |
| `modifiers` | Add up the values below. |
| `key code` | An ASCII code for characters, or a special code for other keys. |
| `command id` | Reaper's number for the action (for example `40012` is split). |
| `section` | `0` is the main window. We only write `0`. |

### Modifier values

| Value | Key |
| --- | --- |
| 4 | Shift |
| 8 | Cmd |
| 16 | Option |
| 32 | Control |
| 1 | "Virtual key" marker. See below. |

### The marker value (1)

The marker is set for special keys (space, enter, tab, escape, backspace, home, end, page up, page down, insert, delete, arrows, F-keys). It must **also** be set for any chord that uses Shift, Option or Control.

Reaper shows both forms the same way, for example "Cmd+Shift+E". But only the form with the marker works when you press the keys:

```
KEY 12 69 40012 0     ← shows "Cmd+Shift+E" but does not fire
KEY 13 69 40012 0     ← works
```

We found this because Reaper's own default `Cmd+Shift+Z` stopped working after an import, while a shortcut added by hand worked. Reaper saved the hand-made one with value 13. Cmd-only chords do not need the marker.

Shift, Option and Control with punctuation keys are set the same way, but we have only checked letters, Shift, and Cmd+Option.

### Key codes

| Key | Code |
| --- | --- |
| Letters | uppercase ASCII (`A` = 65 … `Z` = 90) |
| Digits | ASCII (`0` = 48 … `9` = 57) |
| Punctuation | ASCII of the character (`-` = 45, `=` = 61, `[` = 91, …) |
| F1 … F20 | 112 … 131 |
| Space, Enter, Tab, Escape, Backspace | 32, 13, 9, 27, 8 |
| Home, End | 63268, 63267 |
| Page Up, Page Down | 63265, 63266 |
| Insert | 63277 |
| Left, Up, Right, Down | 63269, 63270, 63271, 63272 |
| Delete (forward) | 63278 |

Because characters use ASCII, the file does not depend on your keyboard layout.

## Command IDs

The IDs are in `data/export/reaper_actions.json`, matched by name to our actions. Every action with a Reaper key has one, and so does every Live function that Reaper has a command for, even without a default key. They come from Reaper 7.86's own action list. Some examples:

| Action | ID | Reaper name |
| --- | --- | --- |
| `transport.play_stop` | 40044 | Transport: Play/stop |
| `clip.split` | 40012 | Item: Split items at edit or play cursor (select right) |
| `edit.undo` | 40029 | Edit: Undo |
| `track.new_audio` | 40001 | Track: Insert new track |

IDs can change between Reaper versions. Re-check them when you update the table.

## How we found all this

We did not guess. We asked Reaper.

1. A small, read-only Reaper script (`kbd_enumerateActions`, `GetActionShortcutDesc`) listed all 4,389 actions with their IDs and shortcuts.
2. We wrote test keymaps into a throwaway Reaper profile and read back how Reaper described every modifier value and key code.
3. We imported a generated file into the real Reaper and pressed the keys. That found the marker problem, which reading back could not show.

Two things we tried that **did not** work, so do not try them again:

- A line with command `0` (`KEY 0 87 0 0`) does not remove a default.
- Binding the old key to the "No-op (no action)" command (65535) does not remove it either.

## Code

- `crates/mapper-core/src/export/reaper.rs`: the encoder (`reaper_key`) and `export_reaper`.
- `data/export/reaper_actions.json`: the command ID table.
- `crates/mapper-cli`: the `export reaper` command.
- Tests in the same files check each encoding against values read back from a running Reaper.
