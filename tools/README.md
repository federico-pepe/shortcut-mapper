# tools

`check.sh` is the check before a merge. `app/` builds, starts and releases the app (see `docs/signing.md`). The rest are one-off helpers that build the files in `data/sources/`. They are not part of the shipped program. Run Python with `-I`.

| Tool | Makes | How |
| --- | --- | --- |
| `reaper/dump_actions.lua` | A TSV of every REAPER Main-section action, its id and shortcuts | Run it inside REAPER (read-only). Set `SHORTCUT_MAPPER_DUMP` to the output path. Use a throwaway profile with `-cfgfile` to leave your own setup alone. |
| `reaper/make_source.py` | `data/sources/reaper-7-86-main.json` | `python3 -I tools/reaper/make_source.py ACTIONS.tsv OUT.json` |
| `live/make_source.py` | `data/sources/live-12-mac.json` | Save the Live 12 "Live Keyboard Shortcuts" manual page as HTML in its own folder, then `python3 -I tools/live/make_source.py PAGE.html OUT.json`. `--selftest` checks the key-text cleaning. |

The saved manual page is untrusted data. The script only parses it.

Logic Pro: `logic/make_source.py` makes `data/sources/logic-pro-mac.json`. Save the 27 Apple pages under "Key command tables" (see the `PAGES` list in the script for their ids) as `<id>.html` in their own folder, then `python3 -I tools/logic/make_source.py PAGES_DIR OUT.json`. `--selftest` checks the key-text cleaning. Apple's `𝍖` mark and `Enter (⌅)` mean the numeric keypad: those rows are kept as `keypad` with no chord. Rows with no key text are `none`.

Logic decisions: `decide.py logic` records them (same line format as Live; the key is `<page>|<function>`). Write lines by function name and resolve them with `python3 -I tools/logic/resolve_lines.py "Page A;Page B" < lines | python3 -I tools/coverage/decide.py logic`. After `sync.py --final`, `python3 -I tools/coverage/sync.py --final | python3 -I tools/logic/autoscope.py` scopes key conflicts by page order (the legacy 28 keys, then the earliest page, keep the global key). Run `sync.py --final` once more afterwards, because autoscope only patches the decision file.

Pro Tools: `protools/make_source.py` makes `data/sources/pro-tools-2025.6-mac.json` from Avid's "Pro Tools Shortcuts Guide" PDF (untrusted: download it into its own empty folder, outside the repo). The guide is a PDF, so two Swift scripts read it with PDFKit (part of macOS, nothing to install), and the Python tool does the rest:

```sh
swift tools/protools/pdf_lines.swift GUIDE.pdf 9 10 > t.tsv      # PDF pages, not printed pages (printed + 6)
swift tools/protools/pdf_lines.swift GUIDE.pdf 26 58 >> t.tsv
swift tools/protools/pdf_lines.swift GUIDE.pdf 9 58 WIDE > h.tsv  # the same pages as one column: section headings
python3 -I tools/protools/make_source.py t.tsv h.tsv data/sources/pro-tools-2025.6-mac.json
python3 -I tools/protools/make_source.py --selftest
```

`pdf_text.swift` prints the plain text of a PDF (for reading). `rows.py` turns the column lines into table rows: the guide's tables do not share column positions, so each table's columns come from its own header line. Kept: PDF pages 9 and 10 (global shortcuts), 26 to 58 (Dashboard, Edit and Mix windows, menus), and one row for Pro Tools Search from the text of page 14. Left out: Commands Keyboard Focus, dialogs, workspace, deck control and right-click tables (see `docs/superpowers/specs/2026-12-22-pro-tools-design.md`). Rows keep the Mac and the Windows text. A key and a mouse alternative in one cell keep the key. A row in a numeric keypad table is `keypad`. A star in the Mac text sets `system_conflict` (macOS uses the same key). Avid's typing mistakes are listed in `TYPOS` and `CELL_TYPOS`.

Cubase: `cubase/make_source.py` makes `data/sources/cubase-16-mac.json` from the "Default Key Commands" pages of Steinberg's Operation Manual (a PDF: untrusted, keep it in its own empty folder outside the repo; steinberg.help needs a browser to download it):

```sh
swift tools/cubase/pdf_lines.swift MANUAL.pdf 1510 1523 > lines.tsv
python3 -I tools/cubase/make_source.py lines.tsv data/sources/cubase-16-mac.json
python3 -I tools/cubase/make_source.py --selftest
```

The manual writes one text for both systems: `Ctrl/Cmd` is Command on a Mac and `Alt/Opt` is Option. `Return` is the main key and `Enter` is the one on the keypad. Keypad keys become `num1`, `nummultiply` and so on. A range such as "Set Marker 3 to 9" becomes one row per number. The tool stops when a key text has no function or a function has no key text.

Fender Studio Pro: `studio-pro/make_source.py` reads the two pages of Fender's Key Command Sheet (PDF) through `pdf/columns.swift`, which splits a page at the column borders that you give it:

```sh
swift tools/pdf/columns.swift SHEET.pdf 2 26,112,204,290,422,508,600,686,770 > p2.tsv
swift tools/pdf/columns.swift SHEET.pdf 1 26,112,196 > p1.tsv
python3 -I tools/studio-pro/make_source.py p2.tsv p1.tsv data/sources/studio-pro-8-mac.json
```

FL Studio: save the "Keyboard & Mouse Shortcuts" page of the online manual in its own folder, then `python3 -I tools/fl-studio/make_source.py PAGE.htm data/sources/fl-studio-mac.json`.

Bitwig: `bitwig/default-keys-6.1.10.txt` is a copy by hand of the app's own Shortcuts page. `python3 -I tools/bitwig/make_source.py data/sources/bitwig-6-mac.json` turns it into the source table.

Reason: save the Key Commands page of the Reason 14 manual (https://docs.reasonstudios.com/reason14/key-commands) in its own folder, then `python3 -I tools/reason/make_source.py PAGE.html data/sources/reason-14-mac.json`. A cell has the Mac keys left of the slash and the Windows keys right of it. The mouse tables are kept as `mouse` rows with no chord.

All four have `--selftest`.

Merging or renaming an action: change the decisions, add the old name to `data/renamed_actions.json`, then run `sync.py --final`. A Reaper command for an action with no default key goes in `data/coverage/reaper_extra_commands.json`.

Matching names: `python3 -I tools/coverage/suggest.py` lists pairs of actions in two DAWs that may be the same function, and Reaper commands that may do an action. For a new DAW, `--draft <daw> > lines.txt` writes a first set of `decide.py` lines. It compares names only, so a person checks every line: with `--score <daw>` you see how often a draft agrees with decisions that were already made (about 7 of 10 at `--min 0.8`).
