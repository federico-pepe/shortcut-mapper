# Design: keys that a DAW matches by physical position

Date: 2026-12-22. Status: draft for the owner. Nothing here is built yet.

## The problem

A preset names a key by its character, for example `equal`. The macOS layer looks up which physical key types that character on the user's layout, and sends it. On Italian – Pro, `=` has no plain key. It exists only as Shift+0. So `Cmd+=` goes out as `Cmd+Shift+0`.

Most Mac apps match a shortcut by the character, so they accept this. Pro Tools does not. It read `Cmd+Shift+0` as a different shortcut. In the test with Pro Tools First (2026-12-22), Live's mixer key opened a project. With the English layout, the same key showed the Mix window.

Today the tool cannot tell which kind of app is in front, so it cannot choose.

Rule 2 in `CLAUDE.md` stays true: printable keys are characters in presets, and only the macOS layer turns names into key codes.

## What we do not know yet

We do not know, for each DAW, whether it matches the character or the physical key. We also do not know which physical key a Pro Tools user on an Italian layout presses for `Cmd+=`. The two numbers below decide how much of this design we need.

Step 0 of the plan measures them. Until then, this design is a plan, not a promise.

## Choice 1: say "unavailable" instead of sending a different shortcut

A preset gets one new optional field, `key_match`. Its values are `character` (the default, today's behavior) and `physical`.

For a `physical` DAW, the emitter does not add Shift to a chord. If the user's layout can type the key only with an added Shift, the engine reports "unavailable" for that key, once, with a notice. This is the same path that `[`, `]` and backquote use on Italian – Pro today.

Why this first: it is small, it never sends the wrong shortcut, and it only changes DAWs that we mark `physical`. Live, Reaper and Logic keep their behavior.

Changes:
- `schemas/preset.schema.json` and `Preset` in `mapper-core`: read `key_match`. A missing field means `character`.
- `data/coverage/daws.json`: each registry DAW can carry `key_match`, and `sync.py` writes it into the preset. The three older DAWs are written by `sync.py` too, so they get `character` by the same path.
- `mapper-platform`: the engine passes the target DAW's mode to the `Emitter` trait with each chord. The fake platform records the mode.
- `mapper-macos` `build_event`: when the mode is `physical` and the layout needs the added Shift, return the same error as a key the layout cannot type.
- Tests: the fake platform test (a `physical` DAW swallows a chord that needs the Shift fallback, a `character` DAW sends it), an Italian layout test in `emitter.rs`, a preset test that Pro Tools says `physical`, and the cross-DAW tests stay green.

## Choice 2: send the key at its US position

Once Choice 1 exists, a `physical` DAW has a better answer than "unavailable". The manual of such a DAW describes keys by their US keyboard labels. So `=` in the Pro Tools guide means the key at the US position of `=` (key code `0x18`). The emitter can send that code directly, on any layout.

This needs no new chord syntax. In `physical` mode, the emitter ignores the layout table for printable keys and uses a fixed table from character to US key code (`kVK_ANSI_*`). The mode is the only switch.

What the user sees: nothing changes in the editor. The user's own keys are still characters. Only the output differs.

Changes:
- `mapper-macos`: a fixed US table (it already exists in test form as the `US` fixture in `layout.rs`, so we move it into the real code).
- `build_event`: when the mode is `physical`, use the US code. Add Shift only when the US layout adds it (for example `+`).
- Tests: Italian layout plus a `physical` DAW sends `0x18` with Cmd and no Shift. A `character` DAW is unchanged.

Risks:
- On an ISO hardware keyboard, the US position of `=` may not be where the user expects. Key code `0x18` is the same on every Mac keyboard, but the printed label differs. We test only on this machine's keyboard, which is ANSI hardware with the Italian – Pro layout.
- Some DAWs mix both ways: a few keys match by character and the rest by position. If we find one, `key_match` moves from the preset to a single key, and we write a new design for that.
- A DAW may change how it matches between versions. The `version` field in the preset says which version we checked.

## Not chosen

- Always send the US position for every DAW. It breaks the character rule and it changes behavior in apps that work today.
- Add the missing modifier by trying a second chord, such as Option. The result depends on the layout and the DAW, so we cannot test it in general.

## Plan

Step 0, measure (needs the owner, with the Italian layout):
1. In Pro Tools First, find which physical key triggers Window > Mix with Cmd on the Italian – Pro layout. Write down the label on the key.
2. In Live and Reaper, send `Cmd+Shift+0` from the app on the Italian layout and see whether a shortcut that Live or Reaper defines as `Cmd+=` fires. Live's zoom in is a good test (`Cmd+=`).
3. Record the result for each DAW as `character` or `physical` in `docs/coverage.md` or the preset note.

Step 1, Choice 1, test first (red, then green). One branch, `key-match-unavailable`. Then a release note and a roadmap update.

Step 2, Choice 2. If Step 0 shows that a physical key exists, build it on one branch, `key-match-physical`.

Step 3, apply to each new DAW (Cubase, Studio One, FL Studio, Bitwig, Reason): during the source table work, note in the preset whether the DAW matches by character or position, and set `key_match`.

## Open questions

- Does Pro Tools First behave the same as the full Pro Tools? We can only test the first.
- What do the owner and testers see in the window for a key that is "unavailable" only because of the layout? Today the editor shows "not available" without a reason. A short reason such as "your layout types `=` with Shift" can help. We decide when we build Choice 1.
- Do other layouts (German, French) hit the same limit? The roadmap says Italian only. Step 0 can ask testers.
