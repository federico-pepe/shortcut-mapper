# Unavailable-key setting Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let the user decide in the user map what happens to a key whose action the front DAW does not have.

**Architecture:** Three optional user-map fields are parsed into `UserMap`, copied into `Profile` by `Profile::build`, and read by `Resolver::resolve` in its unavailable branch. The default behaviour stays as it is today.

**Tech Stack:** Rust (`mapper-core`), JSON Schema (`schemas/usermap.schema.json`).

**Spec:** `docs/superpowers/specs/2026-12-19-unavailable-key-setting-design.md`

## Global Constraints

- Keys are chords as the existing `Chord::parse` reads them (`cmd+m`, `tab`).
- No existing user map changes behaviour: all three fields are optional.
- The schema keeps `additionalProperties: false`.
- Do not slow the event path: the new check is a hash lookup, done only for unavailable actions.
- Test first (RED, then GREEN). Run `cargo test --workspace` before saying it works. Stage explicit paths, never `git add -A`. Commit messages end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Review Focus

- A chord in both `pass_keys` and `swallow_keys` is a load error, not a silent winner (Task 1).
- A passed key's key-up also passes, and a swallowed key's key-up is swallowed, so no key sticks (Task 2).
- `swallow_keys` beats the plain-navigation rule (Task 2).
- A key whose action IS available is never affected by the lists (Task 2).
- An old user map without the fields still loads and behaves as before (Task 1).

---

### Task 1: Parse and carry the setting

**Files:**
- Modify: `schemas/usermap.schema.json`, `crates/mapper-core/src/usermap.rs`
- Test: unit tests in `crates/mapper-core/src/usermap.rs`

**Interfaces:**
- Produces:
  - `pub enum OnUnavailable { Swallow, Pass }` (`Default` = `Swallow`, `Debug, Clone, Copy, PartialEq, Eq`).
  - New `UserMap` fields: `on_unavailable: OnUnavailable`, `pass_keys: BTreeSet<Chord>`, `swallow_keys: BTreeSet<Chord>`.
  - New `UserMapError` variants: `BadSetting { field: &'static str, source: ChordError }` and `ChordInBothLists(Chord)`.
  - The same three fields on `Profile`, copied by `Profile::build`.

- [ ] **Step 1: Write the failing tests** in `usermap.rs` `mod tests`:
  - `usermap_without_the_new_fields_keeps_the_defaults`: load `{"name":"m","base":"ableton-live"}`; assert `on_unavailable == OnUnavailable::Swallow` and both sets empty.
  - `usermap_reads_the_unavailable_settings`: load with `"on_unavailable":"pass","pass_keys":["cmd+m"],"swallow_keys":["tab"]`; assert the values.
  - `usermap_rejects_a_bad_value_or_chord`: `"on_unavailable":"ignore"` gives `UserMapError::Schema`; `"pass_keys":["cmd+"]` gives `BadSetting { field: "pass_keys", .. }`.
  - `usermap_rejects_a_chord_in_both_lists`: `"pass_keys":["cmd+m"],"swallow_keys":["cmd+m"]` gives `ChordInBothLists(cmd+m)`.
  - `profile_carries_the_settings`: build a `Profile` from a user map with the fields; assert the profile has the same three values.
- [ ] **Step 2: Run** `cargo test -p mapper-core --lib usermap` — Expected: compile error or FAIL (fields missing).
- [ ] **Step 3: Implement** the schema properties (`on_unavailable` enum `["swallow","pass"]`, `pass_keys` and `swallow_keys` arrays of non-empty strings), the enum, the fields, parsing in `UserMap::load` (parse each chord, then reject any chord in both sets), and the copy in `Profile::build`. Fix any struct literal that no longer compiles.
- [ ] **Step 4: Run** `cargo test -p mapper-core --lib usermap` — Expected: PASS.
- [ ] **Step 5: Commit** `feat(usermap): on_unavailable, pass_keys and swallow_keys settings` (`git add schemas crates`).

### Task 2: Use the setting in the resolver

**Files:**
- Modify: `crates/mapper-core/src/resolver.rs`
- Test: unit tests in `resolver.rs`; one pin in `crates/mapper-core/tests/cross_daw.rs`

**Interfaces:**
- Consumes: the `Profile` fields from Task 1.
- Produces: `Resolver::resolve` follows the precedence below for an unavailable action (no signature change).

Precedence for an unavailable action: chord in `swallow_keys` → `Unavailable`; chord in `pass_keys` → `PassThrough`; `on_unavailable == Pass` → `PassThrough`; plain navigation key → `PassThrough`; otherwise `Unavailable`. Today's helper `resolve_with` in the resolver tests builds profiles from JSON; extend it (or add a sibling) to take a user-map JSON.

- [ ] **Step 1: Write the failing tests** in `resolver.rs` `mod tests`, using Live keys `cmd+m` (`mode.toggle_midi_map`), `tab`, `j` (`clip.consolidate`) and an empty Reaper preset:
  - `pass_keys_let_a_swallowed_key_through`: `pass_keys:["cmd+m"]` → `cmd+m` down and up are `PassThrough`; `j` is still `Unavailable`.
  - `on_unavailable_pass_lets_every_unavailable_key_through`: down and up of `cmd+m` and `j` are `PassThrough`.
  - `swallow_keys_beat_the_plain_navigation_rule`: `swallow_keys:["tab"]` → `tab` down is `Unavailable(view.toggle_session_arrangement)`, its up is `Suppress`.
  - `swallow_keys_beat_on_unavailable_pass`: `on_unavailable:"pass"`, `swallow_keys:["cmd+m"]` → `cmd+m` is `Unavailable`, `j` passes.
  - `the_lists_do_not_touch_an_available_action`: `pass_keys:["cmd+z"]` with `edit.undo` on `cmd+z` in both DAWs → still `PassThrough` as before; with `cmd+e` (split, Reaper `s`) in `pass_keys` the key still emits `s`.
- [ ] **Step 2: Run** `cargo test -p mapper-core --lib resolver` — Expected: FAIL on the new tests (setting ignored).
- [ ] **Step 3: Implement** the precedence in the unavailable arm of `Resolver::resolve`. Only the swallow path records `suppressed`, so a passed key leaves no state.
- [ ] **Step 4: Add the pin** in `cross_daw.rs`: `a_pass_key_reaches_the_front_daw`: user map based on Live with `pass_keys:["cmd+m"]`, resolver for target Reaper, `cmd+m` → `PassThrough`.
- [ ] **Step 5: Run** `cargo test --workspace` — Expected: all pass (previous 132 plus the new tests), 1 ignored.
- [ ] **Step 6: Docs and commit.** `docs/customizing.md` (new "Keys the front DAW cannot handle" section with an example), README one line, `CLAUDE.md` test count and rule 4, `docs/roadmap.md` (remove item 2, keep it as "done" nowhere). Commit `feat(resolver): honour on_unavailable, pass_keys and swallow_keys` (`git add crates docs README.md CLAUDE.md`).

## Self-review

- Spec coverage: fields, precedence, load errors, default unchanged and key-up handling each map to a test above. No gaps.
- Types match between tasks (`OnUnavailable`, `pass_keys`, `swallow_keys` on `UserMap` and `Profile`).
- Proportion: two tasks for a design of one page.
