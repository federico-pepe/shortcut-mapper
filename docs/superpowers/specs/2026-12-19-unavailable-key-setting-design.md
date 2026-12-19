# Unavailable-key setting (short design)

Status: approved by the user on 2026-12-19.

## Why

With a Live base about 135 Live-only keys are swallowed in Reaper. A real-key test showed that is the main annoyance. Plain navigation keys now pass through (`Chord::is_plain_navigation`), but the user cannot choose for other keys, for example let Cmd+M reach Reaper.

## Goals

- The user decides, in the user map, what happens to a key whose action the front DAW does not have.
- The default stays as today, so no existing user map changes behaviour.
- The data shape is simple enough that a settings window can drive it later (the beta app).

## Non-goals

- No per-action option (chords are what the user presses).
- No settings window yet.
- No change to the notice text.

## Approaches

1. **Three optional user-map fields** (chosen): `on_unavailable`, `pass_keys`, `swallow_keys`. Small, file-based, testable in the resolver.
2. A per-action `"unavailable": "pass"` map. Rejected: the action may have no key in the target, and the user thinks in keys.
3. A global flag only. Rejected: too blunt, Cmd+M would pass with everything else.

## Design

User map (all optional):

- `on_unavailable`: `"swallow"` (default) or `"pass"`.
- `pass_keys`: list of chords that always reach the front DAW when the action is unavailable.
- `swallow_keys`: list of chords that are always swallowed with the notice, even plain navigation keys.

Precedence for a key whose action is unavailable in the front DAW:

1. chord in `swallow_keys` -> swallow with notice
2. chord in `pass_keys` -> pass through, no notice
3. `on_unavailable` is `"pass"` -> pass through, no notice
4. plain navigation key -> pass through, no notice
5. otherwise -> swallow with notice

Load errors: an unknown chord, a chord listed in both lists, a value other than `swallow` or `pass`. The schema rejects unknown fields as before.

Pass-through leaves no suppressed key-up state, so the key-up also passes. Only the resolver, `UserMap`, `Profile` and the schema change.

## Left to the builder

Names of the new `UserMap` and `Profile` fields; docs (`customizing.md`, `roadmap.md`, `README.md`).

## Next after this

The app step (separate brainstorm). Constraint from the user: no Apple Developer account, so the app is not notarized; releases are built by a GitHub Actions workflow (testers open it with right-click > Open or remove the quarantine flag).
