//! Export a user's keys as a REAPER `.ReaperKeyMap` file (Main section).
//!
//! Line format `KEY <mod> <code> <command id> 0`, decoded from REAPER 7.86 itself:
//! mod bits 4=Shift 8=Cmd 16=Opt 32=Control, plus bit 1 for "virtual key" codes (special keys).
//! Printable keys are ASCII character codes, so the file does not depend on the keyboard layout.

use crate::actions::{ActionId, ActionVocab};
use crate::chord::{Chord, Mods};
use crate::usermap::Profile;
use std::collections::{BTreeMap, BTreeSet};

const BUNDLED_COMMANDS: &str = include_str!("../../../../data/export/reaper_actions.json");

#[derive(Debug, Clone)]
pub struct ReaperCommands(BTreeMap<ActionId, u32>);

#[derive(Debug, thiserror::Error)]
pub enum CommandsError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown action id `{0}`")]
    UnknownAction(ActionId),
}

impl ReaperCommands {
    pub fn load(json: &str, vocab: &ActionVocab) -> Result<ReaperCommands, CommandsError> {
        #[derive(serde::Deserialize)]
        struct File {
            actions: BTreeMap<String, u32>,
        }
        let file: File = serde_json::from_str(json)?;
        let mut map = BTreeMap::new();
        for (name, id) in file.actions {
            let action = ActionId(name);
            if !vocab.contains(&action) {
                return Err(CommandsError::UnknownAction(action));
            }
            map.insert(action, id);
        }
        Ok(ReaperCommands(map))
    }

    pub fn bundled() -> ReaperCommands {
        ReaperCommands::load(BUNDLED_COMMANDS, &ActionVocab::bundled()).expect("bundled REAPER command table is valid")
    }

    pub fn get(&self, id: &ActionId) -> Option<u32> {
        self.0.get(id).copied()
    }
}

/// `(modifier bits, key code)` exactly as written on a `KEY` line.
pub fn reaper_key(chord: Chord) -> (u32, u32) {
    use crate::key::Key::*;
    let mut m = 0;
    if chord.mods.contains(Mods::SHIFT) { m |= 4; }
    if chord.mods.contains(Mods::CMD) { m |= 8; }
    if chord.mods.contains(Mods::ALT) { m |= 16; }
    if chord.mods.contains(Mods::CTRL) { m |= 32; }
    // Special keys use REAPER's virtual-key codes and set bit 1; characters are plain ASCII.
    let (virtual_key, code) = match chord.key {
        Space => (true, 32),
        Enter => (true, 13),
        Tab => (true, 9),
        Escape => (true, 27),
        Backspace => (true, 8),
        Home => (true, 63268),
        Delete => (true, 63278),
        ArrowLeft => (true, 63269),
        ArrowUp => (true, 63270),
        ArrowRight => (true, 63271),
        ArrowDown => (true, 63272),
        Minus => (false, '-' as u32),
        Plus => (false, '+' as u32),
        Equal => (false, '=' as u32),
        BracketLeft => (false, '[' as u32),
        BracketRight => (false, ']' as u32),
        Comma => (false, ',' as u32),
        Period => (false, '.' as u32),
        Slash => (false, '/' as u32),
        Backslash => (false, '\\' as u32),
        Semicolon => (false, ';' as u32),
        Quote => (false, '\'' as u32),
        Backquote => (false, '`' as u32),
        key => {
            let name = key.name();
            if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
                (true, 111 + n) // F1 = 112
            } else {
                // letters (uppercase ASCII) and digits
                (false, name.chars().next().expect("key name").to_ascii_uppercase() as u32)
            }
        }
    };
    (m | virtual_key as u32, code)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub text: String,
    /// Actions that could not be exported, with the reason.
    pub skipped: Vec<(ActionId, String)>,
}

/// One `KEY` line per user key. With `clear_defaults`, also unbinds the target's own default
/// key for each remapped action (the convention used by REAPER's sample keymaps).
pub fn export_reaper(profile: &Profile, commands: &ReaperCommands, clear_defaults: bool) -> Export {
    let mut lines: BTreeSet<(u32, u32, u32)> = BTreeSet::new(); // (command id, mod, code); id 0 = clear
    let mut skipped: BTreeMap<ActionId, String> = BTreeMap::new();
    let mut user_chords: BTreeSet<(u32, u32)> = BTreeSet::new();

    for ((chord, context), action) in &profile.user_keys {
        if context.is_some() {
            skipped.insert(action.clone(), "context-scoped keys cannot be exported".to_string());
            continue;
        }
        let Some(id) = commands.get(action) else {
            skipped.insert(action.clone(), "no REAPER command id for this action".to_string());
            continue;
        };
        let (m, code) = reaper_key(*chord);
        user_chords.insert((m, code));
        lines.insert((id, m, code));
    }

    if clear_defaults {
        for (action, native) in &profile.preset.actions {
            let Some((native_chord, _)) = profile.preset.chord_for(action) else {
                let _ = native;
                continue;
            };
            let user_key = profile.user_keys.iter().find(|(_, a)| *a == action).map(|((c, _), _)| *c);
            let moved = user_key.is_some_and(|c| c != native_chord);
            let key = reaper_key(native_chord);
            if moved && !user_chords.contains(&key) {
                lines.insert((0, key.0, key.1));
            }
        }
    }

    let text = lines.iter().map(|(id, m, code)| format!("KEY {m} {code} {id} 0\n")).collect();
    Export { text, skipped: skipped.into_iter().collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset::Preset;
    use crate::usermap::UserMap;

    fn chord(s: &str) -> Chord {
        Chord::parse(s).unwrap()
    }

    #[test]
    fn bundled_commands_cover_the_whole_vocabulary() {
        let cmds = ReaperCommands::bundled();
        for def in ActionVocab::bundled().all() {
            assert!(cmds.get(&def.id).is_some(), "no REAPER command id for {}", def.id);
        }
        assert_eq!(cmds.get(&ActionId::new("clip.split")), Some(40012));
    }

    #[test]
    fn commands_reject_unknown_action_ids() {
        let json = r#"{"actions":{"transport.teleport":1}}"#;
        assert!(matches!(ReaperCommands::load(json, &ActionVocab::bundled()), Err(CommandsError::UnknownAction(_))));
    }

    #[test]
    fn key_encoding_matches_what_reaper_decoded() {
        // (chord, mod, code) — each pair was read back from a running REAPER 7.86.
        for (c, m, code) in [
            ("cmd+shift+s", 12, 83),
            ("ctrl+alt+a", 48, 65),
            ("cmd+z", 8, 90),
            ("5", 0, 53),
            ("plus", 0, 43),
            ("cmd+minus", 8, 45),
            ("equal", 0, 61),
            ("bracketleft", 0, 91),
            ("backquote", 0, 96),
            ("space", 1, 32),
            ("enter", 1, 13),
            ("tab", 1, 9),
            ("escape", 1, 27),
            ("backspace", 1, 8),
            ("shift+f1", 5, 112),
            ("f13", 1, 124),
            ("f20", 1, 131),
            ("left", 1, 63269),
            ("up", 1, 63270),
            ("right", 1, 63271),
            ("down", 1, 63272),
            ("home", 1, 63268),
            ("delete", 1, 63278),
        ] {
            assert_eq!(reaper_key(chord(c)), (m, code), "{c}");
        }
    }

    #[test]
    fn every_key_has_an_encoding() {
        for &key in crate::key::Key::ALL {
            let (m, code) = reaper_key(Chord { key, mods: crate::chord::Mods::NONE });
            assert!(code > 0 && m <= 1, "{key:?}");
        }
    }

    fn profile(overrides: &str) -> Profile {
        let v = ActionVocab::bundled();
        let live = Preset::load(include_str!("../../../../data/presets/ableton-live/macos.json"), &v).unwrap();
        let reaper = Preset::load(include_str!("../../../../data/presets/reaper/macos.json"), &v).unwrap();
        let um = UserMap::load(&format!(r#"{{"name":"t","base":"ableton-live","overrides":{overrides}}}"#), &v).unwrap();
        Profile::build(&um, &live, reaper, &v).unwrap()
    }

    #[test]
    fn exports_one_key_line_per_user_key() {
        let e = export_reaper(&profile(r#"{"clip.split":"cmd+shift+e"}"#), &ReaperCommands::bundled(), false);
        assert!(e.text.lines().any(|l| l == "KEY 12 69 40012 0"), "{}", e.text);
        assert!(e.text.lines().any(|l| l == "KEY 8 90 40029 0"), "undo keeps cmd+z");
        assert!(e.text.lines().all(|l| l.starts_with("KEY ")));
    }

    #[test]
    fn export_is_deterministic_and_sorted() {
        let p = profile(r#"{"clip.split":"cmd+shift+e"}"#);
        let a = export_reaper(&p, &ReaperCommands::bundled(), true);
        let b = export_reaper(&p, &ReaperCommands::bundled(), true);
        assert_eq!(a, b);
        let ids: Vec<u32> = a.text.lines().filter_map(|l| l.split(' ').nth(3)?.parse().ok()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn actions_without_a_command_id_are_skipped_and_reported() {
        let v = ActionVocab::bundled();
        let cmds = ReaperCommands::load(r#"{"actions":{"edit.undo":40029}}"#, &v).unwrap();
        let e = export_reaper(&profile("{}"), &cmds, false);
        assert_eq!(e.text.lines().count(), 1);
        assert!(e.skipped.iter().any(|(id, why)| id.0 == "clip.split" && why.contains("command id")));
    }

    #[test]
    fn clear_defaults_unbinds_the_old_native_key_unless_another_action_uses_it() {
        let e = export_reaper(&profile(r#"{"clip.split":"cmd+shift+e"}"#), &ReaperCommands::bundled(), true);
        // Reaper zooms in on Up; the Live-based user zooms with cmd+plus, so Up is cleared.
        assert!(e.text.lines().any(|l| l == "KEY 1 63270 0 0"), "{}", e.text);
        // Reaper's native split key `s` is the user's Solo key (as in Live): it must NOT be cleared.
        assert!(!e.text.lines().any(|l| l == "KEY 0 83 0 0"), "{}", e.text);
        assert!(e.text.lines().any(|l| l == "KEY 0 83 7 0"), "solo keeps s");
        // Clear lines come before the bindings that may reuse a key.
        let all: Vec<&str> = e.text.lines().collect();
        let first_bind = all.iter().position(|l| !l.ends_with(" 0 0")).unwrap();
        let last_clear = all.iter().rposition(|l| l.ends_with(" 0 0")).unwrap();
        assert!(last_clear < first_bind);
    }

    #[test]
    fn swapped_keys_are_never_cleared() {
        let e = export_reaper(&profile(r#"{"edit.undo":"cmd+shift+e","clip.split":"cmd+z"}"#), &ReaperCommands::bundled(), true);
        assert!(!e.text.lines().any(|l| l == "KEY 8 90 0 0"), "cmd+z is now split's key");
        assert!(e.text.lines().any(|l| l == "KEY 8 90 40012 0"));
    }

    #[test]
    fn no_clear_lines_without_the_flag() {
        let e = export_reaper(&profile(r#"{"clip.split":"cmd+shift+e"}"#), &ReaperCommands::bundled(), false);
        assert!(!e.text.lines().any(|l| l.ends_with(" 0 0")));
    }
}
