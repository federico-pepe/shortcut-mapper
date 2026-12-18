# tools

One-off helpers that build the files in `data/sources/`. They are not part of the shipped program. Run Python with `-I`.

| Tool | Makes | How |
| --- | --- | --- |
| `reaper/dump_actions.lua` | A TSV of every REAPER Main-section action, its id and shortcuts | Run it inside REAPER (read-only). Set `SHORTCUT_MAPPER_DUMP` to the output path. Use a throwaway profile with `-cfgfile` to leave your own setup alone. |
| `reaper/make_source.py` | `data/sources/reaper-7-86-main.json` | `python3 -I tools/reaper/make_source.py ACTIONS.tsv OUT.json` |
| `live/make_source.py` | `data/sources/live-12-mac.json` | Save the Live 12 "Live Keyboard Shortcuts" manual page as HTML in its own folder, then `python3 -I tools/live/make_source.py PAGE.html OUT.json`. `--selftest` checks the key-text cleaning. |

The saved manual page is untrusted data. The script only parses it.
