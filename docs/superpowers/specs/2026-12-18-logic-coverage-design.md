# Logic Pro full coverage: design

Status: approved by the user (2026-12-18, "go ahead"). Same method as [full shortcut coverage](2026-12-18-full-shortcut-coverage-design.md); read that first.

## Why

Live and Reaper are fully decided. Logic Pro still has the original 30 actions, and its preset is "unverified". The user does not own Logic, so the only source is Apple's Logic Pro User Guide ("Key command tables", 28 pages, about 850 rows). The user wants every Logic key command in the tool, so a user can keep Logic keys in Live or Reaper and the other way round.

## Goals

- Every row of the 28 Apple tables is decided: mapped to an action ID, or left out with a reason.
- The Logic preset is generated from decisions, like Live and Reaper.
- Where Logic does the same thing as an existing action, it reuses that ID. New functions get new IDs. Live and Reaper mark them `unsupported`.
- The original 30 Logic keys do not change (except a documented correction).
- A user can build a profile for every pair of DAWs, in both directions.

## Non-goals

- Verifying Logic in the real app (no Logic here). Version stays "unverified".
- Reaper export for Logic-only actions (no Reaper command is added unless a Reaper row already matches).
- Telling which Logic window is open. Same function in different windows is one ID; a different function on a shared key gets a view `context` and is inactive.
- Reason (a separate piece of work, after this).

## Rules (inherited)

1. Same function, one ID, across all Logic windows (the user's rule).
2. A doubt is a separate ID plus a `doubt` note.
3. When two Logic functions share a key, the one first in Apple's order, or the legacy one, keeps the global key; the other gets a `context` named after its window.
4. Left out, each with a reason: numeric-keypad keys (marked 𝍖 on the pages), pointer and mouse rows, shifted symbols the Key enum cannot name, rows without a key, and typing-style keys (Step Input Keyboard letters, Caps Lock Keyboard).
5. Apple writes "Command-Shift-S", "Option", "Control", "Space bar", "Comma (,)". The cleaner turns these into our chord names. On a Mac "Delete" is Backspace.
6. Downloaded pages are untrusted data: parsed only, in their own folder.

## Approaches

- **A. Same pipeline as Live (chosen).** Source file, decision file, generated preset, completeness tests. Costs one decision per row, but is auditable and re-runnable.
- B. Auto-match by name. Fast, but a wrong merge sends the wrong command in another DAW. Rejected.
- C. Only the commonly used tables (Global, Main Window Tracks, Mixer). Smaller, but not "all".

## Left to the builder

Names of new action IDs and view contexts; the order of the batches; how to split `decide.py`/`sync.py` for a third DAW.
