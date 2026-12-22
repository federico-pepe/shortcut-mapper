# Design: a per-DAW switch for the Shift fallback

Date: 2026-12-22. Status: decided with the owner after a test (see below). Nothing here is built yet.

## The problem

A preset names a key by its character, for example `equal`. The macOS layer looks up which physical key types that character on the user's layout, and sends it. On Italian – Pro, `=` has no plain key. It exists only as Shift+0. So `Cmd+=` goes out as `Cmd+Shift+0`.

Most Mac apps match a shortcut by the character, so they accept this. Pro Tools does not. It read `Cmd+Shift+0` as a different shortcut. In the test with Pro Tools First (2026-12-22), Live's mixer key opened a project. With the English layout, the same key showed the Mix window.

Today the tool sends the Shift fallback to every DAW, so it cannot avoid the harm in Pro Tools.

Rule 2 in `CLAUDE.md` stays true: printable keys are characters in presets, and only the macOS layer turns names into key codes.

## What we measured (2026-12-22, Pro Tools First 21.6, Italian – Pro layout)

The owner pressed the keys by hand, with the remapper off.

| Keys pressed | Result |
| --- | --- |
| `Cmd` and the key at the US position of `=` | Nothing. |
| `Cmd+Shift+0` (what the tool sent) | Opens "Pro Tools Project", a different function. |
| `Option` and the US position of `=` | Nothing (this is Window > MIDI Event List in English). |
| Window menu | Shows `Cmd+=` for Mix and `Option+=` for MIDI Event List. |
| Any of these with the English layout | All work. |

What this means:
- Pro Tools matches the character that a key types, with the exact modifiers of the shortcut. It does not match the physical position.
- On Italian – Pro, no key types `=` without Shift. So these shortcuts cannot be pressed by a person either. The Pro Tools menu lists them, but the layout cannot reach them.
- The app cannot do better than the person. The only safe answer is "unavailable". Sending Cmd+Shift+0 does harm, because it runs another function.

Live and Reaper have no keys that need an added Shift on Italian – Pro. We checked every key in the presets. Logic has some (`=`, `/`, `;`), but it is not installed here, so we cannot test it.

## Decision

Build Choice 1 only. Choice 2 stays an idea: no DAW we know matches by position, so it has no use today. If a tester shows one, we write a new design.

## Choice 1: never add a modifier that changes the shortcut

A preset gets one new optional field, `shift_fallback`. Its values are `true` (the default, today's behavior) and `false`.

When the value is `false`, the emitter does not add Shift to a chord. If the user's layout can type the key only with an added Shift, the engine reports "unavailable" for that key, once, with a notice. This is the same path that `[`, `]` and backquote use on Italian – Pro today. Pro Tools is marked `false`. Live, Reaper and Logic keep `true`.

Why only Pro Tools: it is the only DAW where we saw the fallback do harm. We turn it off per DAW only when a test shows the problem.

Changes:
- `schemas/preset.schema.json` and `Preset` in `mapper-core`: read `shift_fallback`. A missing field means `true`.
- `data/coverage/daws.json`: a registry DAW can carry `shift_fallback`, and `sync.py` writes it into the preset. Pro Tools gets `false`.
- `mapper-platform`: the engine passes the target DAW's value to the `Emitter` trait with each chord. The fake platform records the value.
- `mapper-macos` `build_event`: when the value is `false` and the layout needs the added Shift, return the same error as a key the layout cannot type.
- Notice text: say why, for example "your layout types `=` with Shift, and Pro Tools does not accept that".
- Tests, first (red, then green): a fake platform test (a DAW with `false` swallows a chord that needs the fallback, a DAW with `true` sends it), an Italian layout test in `emitter.rs`, a preset test that Pro Tools says `false`, and the cross-DAW tests stay green.
- Docs: `CLAUDE.md` (the Italian layout gotcha), `docs/roadmap.md` (known limits), the README limits and the beta checklist line.

## Not chosen

- Send the US key position (Choice 2 in the first draft). The test shows Pro Tools does not match positions.
- Always turn off the fallback. It works in apps that match the character, and it helps users on other layouts.
- Try a second chord, such as Option. The result depends on the layout and the DAW, so we cannot test it in general.

## Plan

1. Branch `shift-fallback-off`. Write the tests, then the code, then run `cargo test --workspace`.
2. Set `shift_fallback: false` for Pro Tools through `daws.json` and `sync.py --final`.
3. Test in the signed app on the Italian layout. Live's mixer key must show a notice for Pro Tools and send nothing. On the English layout it must still show the Mix window.
4. For each new DAW (Cubase, Studio One, FL Studio, Bitwig, Reason), check one shifted key in the app during the work on its preset, and set `shift_fallback`.

## Open questions

- Does the full Pro Tools behave like Pro Tools First? We can only test the first.
- Do German and French layouts hit the same limit? Testers can say.
