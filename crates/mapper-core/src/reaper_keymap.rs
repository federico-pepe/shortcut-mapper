//! The tester's own REAPER keys, read from `reaper-kb.ini` (Main section), to fill the gaps where
//! REAPER has a command but no default key. Pure functions: finding and reading the file is the caller's job.

use crate::actions::ActionId;
use crate::chord::{Chord, Mods};
use crate::export::reaper::{reaper_key, ReaperCommands};
use crate::key::Key;
use crate::preset::{Binding, Preset};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

/// REAPER's key code for each key, built from the exporter's own encoder so the two cannot drift:
/// code -> (key, whether the key needs the "virtual key" bit).
fn code_table() -> &'static HashMap<u32, (Key, bool)> {
    static TABLE: OnceLock<HashMap<u32, (Key, bool)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = HashMap::new();
        for &key in Key::ALL {
            let Some((m, code)) = reaper_key(Chord { key, mods: Mods::NONE }) else { continue };
            t.insert(code, (key, m & 1 == 1));
        }
        t
    })
}

fn decode(mods: u32, code: u32) -> Option<Chord> {
    if mods & !(1 | 4 | 8 | 16 | 32) != 0 {
        return None;
    }
    let (key, needs_virtual) = *code_table().get(&code)?;
    // Exactly the lines the exporter writes: bit 1 only for special keys and for chords with Shift, Opt
    // or Ctrl. Anything else is not a line REAPER fires as we read it (keypad 0 is virtual key 0x60 with
    // bit 1, not the backquote key; a Shift chord without bit 1 does not fire).
    let expected_virtual = needs_virtual || mods & (4 | 16 | 32) != 0;
    if (mods & 1 != 0) != expected_virtual {
        return None;
    }
    let mut m = Mods::NONE;
    if mods & 4 != 0 { m = m | Mods::SHIFT; }
    if mods & 8 != 0 { m = m | Mods::CMD; }
    if mods & 16 != 0 { m = m | Mods::ALT; }
    if mods & 32 != 0 { m = m | Mods::CTRL; }
    Some(Chord { key, mods: m })
}

/// The key bound to each command in the Main section: `KEY <mods> <code> <command id> 0` lines.
/// The first line for a command wins. Anything that is not a plain key line (other sections, scripts,
/// comments, codes this tool has no name for, garbage) is skipped.
pub fn parse_keymap(text: &str) -> BTreeMap<u32, Chord> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let mut t = line.split_whitespace();
        if t.next() != Some("KEY") {
            continue;
        }
        let nums: Vec<Option<u32>> = t.take(4).map(|x| x.parse().ok()).collect();
        let [Some(mods), Some(code), Some(command), Some(0)] = nums[..] else { continue };
        if let Some(chord) = decode(mods, code) {
            out.entry(command).or_insert(chord);
        }
    }
    out
}

/// The tester's keys for the actions that REAPER has a command for.
pub fn local_keys(commands: &ReaperCommands, parsed: &BTreeMap<u32, Chord>) -> BTreeMap<ActionId, Chord> {
    commands
        .iter()
        .filter_map(|(action, id)| parsed.get(&id).map(|chord| (action.clone(), *chord)))
        .collect()
}

/// A copy of `preset` where an action it marks `unsupported` gets the tester's own key, if there is one.
/// Keys and menu fallbacks are never replaced. Also returns which actions were filled.
pub fn overlay_gaps(preset: &Preset, local: &BTreeMap<ActionId, Chord>) -> (Preset, BTreeSet<ActionId>) {
    let mut out = preset.clone();
    let mut filled = BTreeSet::new();
    for (id, binding) in out.actions.iter_mut() {
        if let (Binding::Unsupported { .. }, Some(chord)) = (&*binding, local.get(id)) {
            *binding = Binding::Keys { chord: *chord, context: None };
            filled.insert(id.clone());
        }
    }
    (out, filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{ActionId, ActionVocab};
    use crate::chord::{Chord, Mods};
    use crate::export::reaper::{reaper_key, ReaperCommands};
    use crate::key::Key;
    use crate::preset::{Binding, Preset};

    fn chord(s: &str) -> Chord {
        Chord::parse(s).unwrap()
    }

    #[test]
    fn parse_reads_the_users_metronome_line() {
        let text = "KEY 0 79 40364 0\t\t # Main : O : Options: Toggle metronome\n";
        assert_eq!(parse_keymap(text).get(&40364), Some(&chord("o")));
    }

    #[test]
    fn every_key_and_modifier_mix_round_trips_through_the_exporter_encoding() {
        let mut checked = 0;
        for &key in Key::ALL {
            for bits in 0..16u8 {
                let mut mods = Mods::NONE;
                if bits & 1 != 0 { mods = mods | Mods::CMD; }
                if bits & 2 != 0 { mods = mods | Mods::CTRL; }
                if bits & 4 != 0 { mods = mods | Mods::ALT; }
                if bits & 8 != 0 { mods = mods | Mods::SHIFT; }
                let c = Chord { key, mods };
                let Some((m, code)) = reaper_key(c) else { continue }; // keypad keys are not read or written
                let parsed = parse_keymap(&format!("KEY {m} {code} 1234 0\n"));
                assert_eq!(parsed.get(&1234), Some(&c), "{c}");
                checked += 1;
            }
        }
        assert!(checked > 500);
    }

    #[test]
    fn the_users_real_default_overrides_decode() {
        // Lines as REAPER wrote them: Space is virtual, F9 is virtual, Cmd+Opt+M is plain letters.
        let text = "KEY 1 32 40044 0\nKEY 1 120 1013 0\nKEY 25 77 40078 0\nKEY 13 84 40701 0\n";
        let p = parse_keymap(text);
        assert_eq!(p[&40044], chord("space"));
        assert_eq!(p[&1013], chord("f9"));
        assert_eq!(p[&40078], chord("cmd+alt+m"));
        assert_eq!(p[&40701], chord("cmd+shift+t"));
    }

    #[test]
    fn lines_reaper_would_not_fire_or_would_read_differently_are_skipped() {
        // Keypad 0 is virtual key 0x60 with bit 1: it is not the backquote key.
        // A Shift/Opt/Ctrl chord without bit 1 does not fire in Reaper (docs/reaper-export.md).
        let text = "KEY 1 96 40010 0\nKEY 9 96 40011 0\nKEY 12 84 40012 0\nKEY 24 77 40013 0\nKEY 4 65 40014 0\nKEY 8 96 40015 0\n";
        let p = parse_keymap(text);
        assert_eq!(p.len(), 1, "{p:?}");
        assert_eq!(p[&40015], chord("cmd+backquote"), "a plain Cmd chord has no bit 1");
    }

    #[test]
    fn parse_skips_other_sections_and_garbage() {
        let text = "SCR 4 0 RSabc \"Custom: x.lua\" x.lua\nACT 0 0 \"id\" \"name\" 40001\nKEY 0 79 40364 1\nKEY 0 79\nKEY x y z 0\n\
                    KEY 64 79 40001 0\nKEY 0 5 40002 0\nKEY 0 99999999999 40003 0\n# a comment\n\n\u{0}\u{1}binary\nKEY 0 80 40005 0\n";
        let p = parse_keymap(text);
        assert_eq!(p.len(), 1, "{p:?}");
        assert_eq!(p[&40005], chord("p"));
    }

    #[test]
    fn first_binding_per_command_wins() {
        let p = parse_keymap("KEY 0 79 40364 0\nKEY 0 80 40364 0\n");
        assert_eq!(p[&40364], chord("o"));
    }

    fn reaper_with(actions: &str) -> Preset {
        Preset::load(
            &format!(r#"{{"daw":"reaper","version":"7","platform":"macos","actions":{{{actions}}}}}"#),
            &ActionVocab::bundled(),
        )
        .unwrap()
    }

    #[test]
    fn local_keys_needs_a_command_id() {
        let commands = ReaperCommands::bundled();
        let id = ActionId::new("transport.metronome_toggle");
        assert_eq!(commands.get(&id), Some(40364));
        let mut parsed = parse_keymap("KEY 0 79 40364 0\nKEY 0 81 99999 0\n");
        let local = local_keys(&commands, &parsed);
        assert_eq!(local.get(&id), Some(&chord("o")));
        assert_eq!(local.len(), 1, "an id the table does not know is ignored");
        parsed.clear();
        assert!(local_keys(&commands, &parsed).is_empty());
    }

    #[test]
    fn overlay_fills_only_unsupported() {
        let preset = reaper_with(
            r#""transport.metronome_toggle":{"unsupported":true,"note":"no default key"},
               "edit.undo":{"keys":"cmd+z"},
               "edit.redo":{"fallback":{"type":"menu","path":["View","Media Explorer"]}},
               "clip.consolidate":{"unsupported":true}"#,
        );
        let mut local = std::collections::BTreeMap::new();
        for (id, key) in [
            ("transport.metronome_toggle", "o"),
            ("edit.undo", "ctrl+z"),
            ("edit.redo", "cmd+alt+b"),
        ] {
            local.insert(ActionId::new(id), chord(key));
        }
        let (out, filled) = overlay_gaps(&preset, &local);
        let get = |p: &Preset, id: &str| p.actions.get(&ActionId::new(id)).cloned().unwrap();
        assert_eq!(get(&out, "transport.metronome_toggle"), Binding::Keys { chord: chord("o"), context: None });
        assert_eq!(get(&out, "edit.undo"), get(&preset, "edit.undo"), "a default key stays");
        assert_eq!(get(&out, "edit.redo"), get(&preset, "edit.redo"), "a menu fallback stays");
        assert_eq!(get(&out, "clip.consolidate"), get(&preset, "clip.consolidate"), "no local key, still unsupported");
        assert_eq!(filled.into_iter().collect::<Vec<_>>(), vec![ActionId::new("transport.metronome_toggle")]);
        assert_eq!(preset.actions.len(), out.actions.len());
    }
}
