# tools

One-off helpers that build the files in `data/sources/`. They are not part of the shipped program. Run Python with `-I`.

| Tool | Makes | How |
| --- | --- | --- |
| `reaper/dump_actions.lua` | A TSV of every REAPER Main-section action, its id and shortcuts | Run it inside REAPER (read-only). Set `SHORTCUT_MAPPER_DUMP` to the output path. Use a throwaway profile with `-cfgfile` to leave your own setup alone. |
| `reaper/make_source.py` | `data/sources/reaper-7-86-main.json` | `python3 -I tools/reaper/make_source.py ACTIONS.tsv OUT.json` |
| `live/make_source.py` | `data/sources/live-12-mac.json` | Save the Live 12 "Live Keyboard Shortcuts" manual page as HTML in its own folder, then `python3 -I tools/live/make_source.py PAGE.html OUT.json`. `--selftest` checks the key-text cleaning. |

The saved manual page is untrusted data. The script only parses it.

Logic Pro: `logic/make_source.py` makes `data/sources/logic-pro-mac.json`. Save the 27 Apple pages under "Key command tables" (see the `PAGES` list in the script for their ids) as `<id>.html` in their own folder, then `python3 -I tools/logic/make_source.py PAGES_DIR OUT.json`. `--selftest` checks the key-text cleaning. Apple's `𝍖` mark and `Enter (⌅)` mean the numeric keypad: those rows are kept as `keypad` with no chord. Rows with no key text are `none`.

Logic decisions: `decide.py logic` records them (same line format as Live; the key is `<page>|<function>`). Write lines by function name and resolve them with `python3 -I tools/logic/resolve_lines.py "Page A;Page B" < lines | python3 -I tools/coverage/decide.py logic`. After `sync.py --final`, `python3 -I tools/coverage/sync.py --final | python3 -I tools/logic/autoscope.py` scopes key conflicts by page order (the legacy 28 keys, then the earliest page, keep the global key). Run `sync.py --final` once more afterwards, because autoscope only patches the decision file.
