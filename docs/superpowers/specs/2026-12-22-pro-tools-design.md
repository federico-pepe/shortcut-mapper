# Pro Tools preset (design)

Step A of `docs/superpowers/plans/2026-12-22-more-daw-presets.md`. It follows `docs/superpowers/specs/2026-12-22-platform-presets-design.md`: one preset file per DAW per platform, so this work produces `data/presets/pro-tools/macos.json` only.

## Source

- Avid, "Pro Tools Shortcuts Guide", version 2025.6, created 2025-05-20, REV A. URL: https://resources.avid.com/SupportFiles/PT/Pro_Tools_Shortcuts_2025.6.pdf. It was downloaded on 2026-12-22 into `~/Downloads/protools-source/`, outside the repo. It is untrusted data.
- Pro Tools is not installed on this Mac. Every value comes from the guide, and the preset's `note` says so (rule 7). The bundle id is not checked on a real install, as with Logic. We do not write an id from memory.
- The guide has 90 pages. Each shortcut table has three columns: Action, Mac and Windows. We read the Mac column only.
- Avid may change a key between versions. The preset's `version` is `2025.6`. A user with an older Pro Tools may see keys that differ.

## What the guide holds

| Section | Pages | Decision for the first preset |
| --- | --- | --- |
| 2 Global keyboard shortcuts | 3 to 4 | In scope. Most rows are mouse or parameter changes and become `x` with a reason. |
| 3 Commands Keyboard Focus | 5 to 7 | Out of scope. See below. |
| 4 Pro Tools Search | 8 | In scope. One row, `Control+Shift+S`. |
| 5 Custom keyboard shortcuts | 9 to 19 | Out of scope. It describes the shortcut editor, not keys. The default menu key list at the end of this section needs a check against section 8. |
| 6 Dashboard | 20 | In scope. |
| 7 Edit window and Mix window | 21 to 45 | In scope. It is the core of the preset. |
| 8 Menus | 46 to 52 | In scope. |
| 9 Dialog windows | 53 to 61 | Out of scope. These keys work only inside one dialog. |
| 10 Workspace | 62 to 66 | Undecided. If the table has about 10 key rows or more, it is in scope with the `workspace` context. Otherwise it is out. When the table is read, decide. |
| 11 Deck control and Satellite | 67 | Out of scope. It needs hardware. |
| 12 Right-click shortcuts | 68 to 83 | Out of scope. They are mouse actions. |

### Commands Keyboard Focus is out of scope

Pro Tools has a mode, "Commands Keyboard Focus", where single letter and number keys run edit and play commands. The mode is on only after the user clicks the a to z button or presses `Command+Option+1`. When the mode is off, the same keys type or do something else.

The engine cannot know whether the mode is on. If the preset held these keys, the tool sends a plain key such as `r` or `3` while the mode is off, and Pro Tools does the wrong thing. So the preset leaves them out. Each row gets `x` with the reason "needs Commands Keyboard Focus". A user who wants these functions can bind a modified key in Pro Tools and use it as an override. This is a known gap and goes in `docs/roadmap.md` under the view-aware keys experiment, because it is the same kind of problem: a key whose meaning depends on state that the tool cannot read.

### Alternate shortcut presets

Pro Tools can import alternate key sets (Logic Pro, Cubase, FL Studio, Live, Reaper, Studio One and others) from its Setup menu. The preset follows the default Pro Tools key set that the guide documents. A user who runs another set in Pro Tools gets the wrong keys, because we do not read their key file. This is the same limit as Live and Logic (see "Known limits" in `docs/roadmap.md`). The README and `docs/customizing.md` say so.

## Reading the PDF

PDFKit (part of macOS) reads the PDF, so nothing needs installing. `tools/protools/pdf_text.swift` prints the plain text of each page. The plain text is not enough, because a table row has cells of different heights. The extractor joins all lines of the Action cell, then the Mac cell, then the Windows cell, and nothing marks where one row ends. For example, a play row and its note about Ultimate software cannot be told apart from the text alone.

So the table reader needs positions. The plan is:
1. Extend the Swift tool to print each line of text with its x and y position on the page (PDFKit gives a bounding box for each line, through the page selection API).
2. A Python tool (`tools/protools/make_source.py`, standard library only) reads that output. It sorts lines into the three columns by x position. When an Action line begins below the bottom of every line of the previous row, a new row starts.
3. A cell can wrap over several lines, so the reader joins the lines of one cell with a space.
4. `--selftest` holds at least 12 real rows copied from the guide, including the rows with `or` and the rows with a footnote star (`*`).
5. The tool checks itself. For each page, we count the rows by eye, and the test fails if the tool finds a different number. This is the only protection against a silent column mistake, so it is not optional.

If the position data does not give clean rows, the fall back is to type the rows of the guide by hand into the source file. That is slow, so we try the reader first and decide after a trial on pages 21 and 22.

## Source row format

The same shape as the other sources:

`{"rows":[{"key":"<section>|<action>","page":str,"function":str,"mac_text":str,"windows_text":str,"kind":"keys|keypad|mouse|modifier|other","chords":[str]}]}`

- `key` must be unique. Append ` (2)` for a repeated action in one section.
- `windows_text` is kept for the later Windows file and is not used now.
- Chord words follow Avid's text: `Command`, `Control`, `Option`, `Shift`, `Spacebar`, `Backslash (\)`, `Period (.)`, `Return`, `Delete`, arrow names, `F1` to `F12`, and `numeric keypad`. Avid writes `Control` for the Mac Control key and `Start` for the Windows key, so no mapping from `Control` to another modifier is needed on Mac.
- A cell with `or` gives several chords, in order. The first is the main key. Example: `Command+J, or Option+Spacebar`.
- A cell that is a mouse action (`Command-click on track Solo`) is `mouse` with no chords.
- A key on the numeric keypad is `keypad` with no chords. A star (`*`) in a cell marks a note that the guide explains in the page footnote. The reader keeps the note text so that a person can check it, and does not use the note as a chord.
- Anything the cleaner does not understand is `other` with no chords. It never guesses.

## Matching to action ids

Rules are in `docs/coverage.md`. Points specific to Pro Tools:
- When the function is the same, transport, edit, zoom, marker and automation rows reuse an existing id (for example start and stop playback, undo, loop playback).
- Pro Tools has functions that Live, Reaper and Logic lack (for example "Dynamic Transport", "Pre-roll toggle", "TrackPunch"). They get new ids and are `unsupported` in the other three DAWs.
- Rows marked "Pro Tools Ultimate only" or "Complete Production Toolkit only" are decided like other rows. The note records the edition. A key that does nothing in the user's edition does nothing, and that is safe.
- Where Pro Tools offers two keys for one action (`Command+J, or Option+Spacebar`), the first is the main key in the preset. The second is recorded in a `note`, because a preset action holds one chord.
- When two functions share a key in different windows (for example in the Edit and Mix windows), the rule in the plan applies: the function in the shared list keeps the global key, and the other gets a `context`. Context-scoped keys do nothing yet, so this costs a user those functions until the experiment in phase 4 is done.

## Tests

In the order red, then green:
1. `pro_tools_source_is_well_formed` in `sources.rs`: the file exists, there are at least as many rows as the page-count check expects, keys are unique, every chord parses with `Chord::parse`, `keys` rows have at least one chord, `keypad` and `mouse` rows have none, and three spot checks hold. The spot checks are `Playback|Start/stop playback` = `space`, `Recording|Stop record and discard recording take (not undoable)` = `cmd+period`, and `Playback|Loop playback toggle` = `cmd+shift+l`.
2. The coverage test: every source row has a decision, the preset matches the sources, and no two actions share a chord and context.
3. The cross-DAW test: every pair with Pro Tools builds a profile, and play and undo map in both directions.
4. A front app with the Pro Tools id resolves the Pro Tools profile. This test needs the id, so it waits until we have a checked id or we agree to a marked-unchecked one with the owner.

## Answers to the open questions (2026-12-22)

- The bundle id. The preset lists both `com.avid.ProToolsFirst` (checked on a real install, version 21.6.0.101) and `com.avid.ProTools` (the full Pro Tools, not checked). The id of the full app comes from the signing identifier of the helper apps inside Pro Tools First and from SoundFlow users. A tester with the full app confirms it with Copy diagnostic info (`docs/beta-checklist.md`). A "Teach this app" button is a later idea in `docs/roadmap.md`.
- Workspace shortcuts are not in the first preset.
- Mix and Edit window rows: the Mac keys were compared with the menus of Pro Tools First. `Cmd+=` is Window > Mix, so Live's mixer key uses it. 48 of 56 menu keys match the preset, and the 8 others are explained in `docs/roadmap.md`.
