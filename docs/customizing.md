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
  "note": "Start from Live's keys. Split is Cmd+Shift+E everywhere.",
  "overrides": {
    "clip.split": "cmd+shift+e"
  }
}
```

| Field | Needed | Meaning |
| --- | --- | --- |
| `name` | yes | A label for your map. |
| `base` | yes | The DAW whose default keys you start from: `ableton-live`, `logic-pro` or `reaper`. |
| `overrides` | no | Actions you want on a different key. |
| `note` | no | Text for you. The tool ignores it. |

JSON has no comments, so use `note` instead.

### What "base" means

Your keys come from the **base** DAW. If `base` is `ableton-live`, then `Cmd+T` is "new audio track" in every DAW, because it is in Live.

The shortcut the tool **sends** comes from the DAW that is in front. In Reaper that is `Cmd+T` too. In Logic it is `Cmd+Option+A`.

### Rules

- Two actions cannot share one key. The tool stops with an error that names both actions.
- You may **swap** two keys. For example, give `edit.undo` the key that `clip.split` had, and the other way round.
- If the DAW in front already uses your key for the same action, the key passes straight through.
- If the DAW in front has no shortcut for an action, you see a notice once and the key is ignored.

### Check your file

```sh
mapper-cli validate usermap.json
```

It checks the file against `schemas/usermap.schema.json`. Editors that understand JSON Schema can use the same file for hints. The `$schema` line in `examples/usermap.json` shows how.

## Writing a key

A key is written as modifiers and a key, joined with `+`:

```
cmd+shift+e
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
| Other keys | `space` `enter` `tab` `backspace` `delete` `escape` `home` `left` `right` `up` `down` |
| Function keys | `f1` to `f20` |

### Letters and punctuation are characters

`minus` means "the key that types `-` on your keyboard". It is **not** a fixed spot on the keyboard. This keeps your shortcuts right on Italian, German, French and other layouts. Switch layouts and the tool follows.

If a character cannot be typed on your layout (even with Shift), the action is reported as unavailable. Run `mapper-cli layout` to see what your layout can type.

Space, enter, tab, backspace, delete, escape, home, the arrows and the function keys are physical keys. They do not change with the layout.

## Actions

Run `mapper-cli list-actions` for the live list. The names come from `data/actions.json`.

| Group | Actions |
| --- | --- |
| Transport | `transport.play_stop` `transport.record` `transport.loop_toggle` `transport.rewind` `transport.metronome_toggle` |
| Track | `track.new_audio` `track.new_midi` `track.delete` `track.duplicate` `track.mute` `track.solo` `track.arm` |
| Clip | `clip.split` `clip.duplicate` `clip.delete` `clip.consolidate` `clip.quantize` |
| Edit | `edit.undo` `edit.redo` `edit.cut` `edit.copy` `edit.paste` `edit.select_all` |
| File | `file.save` `file.new` `file.open` |
| View | `view.zoom_in` `view.zoom_out` `view.toggle_browser` `view.toggle_mixer` |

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
