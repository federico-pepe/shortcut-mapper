//! Export a user's keys as a REAPER `.ReaperKeyMap` file (Main section).
//!
//! Line format `KEY <mod> <code> <command id> 0`, decoded from REAPER 7.86 itself:
//! mod bits 4=Shift 8=Cmd 16=Opt 32=Control, plus bit 1 for "virtual key" codes (special keys, and any
//! chord using Shift, Opt or Control).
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

    /// Every action with its REAPER command id.
    pub fn iter(&self) -> impl Iterator<Item = (&ActionId, u32)> {
        self.0.iter().map(|(a, id)| (a, *id))
    }
}

/// `(modifier bits, key code)` exactly as written on a `KEY` line. `None` for a keypad key: how REAPER writes those
/// is not verified, and with a modifier some codes would be the same as another key's (keypad 0 and backquote).
pub fn reaper_key(chord: Chord) -> Option<(u32, u32)> {
    use crate::key::Key::*;
    if chord.key.is_keypad() {
        return None;
    }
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
        End => (true, 63267),
        PageUp => (true, 63265),
        PageDown => (true, 63266),
        Insert => (true, 63277),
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
    // Verified in REAPER: a Shift chord only matches when bit 1 is set (REAPER wrote 13, not 12, for a
    // hand-added Cmd+Shift+E). Opt and Ctrl change the typed character too, so they get it as well.
    let changes_character = chord.mods.contains(Mods::SHIFT) || chord.mods.contains(Mods::ALT) || chord.mods.contains(Mods::CTRL);
    Some((m | (virtual_key || changes_character) as u32, code))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub text: String,
    /// Actions that could not be exported, with the reason.
    pub skipped: Vec<(ActionId, String)>,
}

/// One `KEY` line per user key. REAPER's own default keys stay active: a keymap file cannot
/// unbind them (verified: neither `KEY m c 0 0` nor a no-op binding removes a default).
pub fn export_reaper(profile: &Profile, commands: &ReaperCommands) -> Export {
    let mut lines: BTreeSet<(u32, u32, u32)> = BTreeSet::new(); // (command id, mod, code); id 0 = clear
    let mut skipped: BTreeMap<ActionId, String> = BTreeMap::new();

    for ((chord, context), action) in &profile.user_keys {
        if context.is_some() {
            skipped.insert(action.clone(), "context-scoped keys cannot be exported".to_string());
            continue;
        }
        let Some(id) = commands.get(action) else {
            skipped.insert(action.clone(), "no REAPER command id for this action".to_string());
            continue;
        };
        let Some((m, code)) = reaper_key(*chord) else {
            skipped.insert(action.clone(), "keypad keys cannot be exported yet".to_string());
            continue;
        };
        lines.insert((id, m, code));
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
    fn every_action_with_a_reaper_key_has_a_command_id() {
        let v = ActionVocab::bundled();
        let reaper = Preset::load(include_str!("../../../../data/presets/reaper/macos.json"), &v).unwrap();
        let cmds = ReaperCommands::bundled();
        for (id, binding) in &reaper.actions {
            if matches!(binding, crate::preset::Binding::Keys { .. }) {
                assert!(cmds.get(id).is_some(), "no REAPER command id for {id}");
            }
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
            ("cmd+shift+s", 13, 83),
            ("ctrl+alt+a", 49, 65),
            ("cmd+alt+b", 25, 66),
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
            ("pageup", 1, 63265),
            ("pagedown", 1, 63266),
            ("end", 1, 63267),
            ("insert", 1, 63277),
            ("delete", 1, 63278),
        ] {
            assert_eq!(reaper_key(chord(c)), Some((m, code)), "{c}");
        }
    }

    #[test]
    fn every_key_but_the_keypad_has_an_encoding() {
        for &key in crate::key::Key::ALL {
            let encoded = reaper_key(Chord { key, mods: crate::chord::Mods::NONE });
            assert_eq!(encoded.is_none(), key.is_keypad(), "{key:?}");
            let Some((m, code)) = encoded else { continue };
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
        let e = export_reaper(&profile(r#"{"clip.split":"ctrl+shift+e"}"#), &ReaperCommands::bundled());
        assert!(e.text.lines().any(|l| l == "KEY 37 69 40012 0"), "{}", e.text);
        assert!(e.text.lines().any(|l| l == "KEY 8 90 40029 0"), "undo keeps cmd+z");
        assert!(e.text.lines().all(|l| l.starts_with("KEY ")));
    }

    #[test]
    fn export_is_deterministic_and_sorted() {
        let p = profile(r#"{"clip.split":"ctrl+shift+e"}"#);
        let a = export_reaper(&p, &ReaperCommands::bundled());
        let b = export_reaper(&p, &ReaperCommands::bundled());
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
        let e = export_reaper(&profile("{}"), &cmds);
        assert_eq!(e.text.lines().count(), 1);
        assert!(e.skipped.iter().any(|(id, why)| id.0 == "clip.split" && why.contains("command id")));
    }

    #[test]
    fn export_never_writes_unbind_lines() {
        // REAPER ignores `KEY m c 0 0` (and a no-op binding) for its own defaults, so we do not pretend.
        for um in [r#"{"clip.split":"ctrl+shift+e"}"#, r#"{"edit.undo":"ctrl+shift+e","clip.split":"cmd+z"}"#] {
            let e = export_reaper(&profile(um), &ReaperCommands::bundled());
            assert!(!e.text.lines().any(|l| l.ends_with(" 0 0")), "{}", e.text);
        }
    }

    #[test]
    fn a_keypad_key_is_skipped_and_reported() {
        let e = export_reaper(&profile(r#"{"clip.split":"num5"}"#), &ReaperCommands::bundled());
        let reason = e.skipped.iter().find(|(a, _)| *a == ActionId::new("clip.split")).map(|(_, r)| r.as_str());
        assert_eq!(reason, Some("keypad keys cannot be exported yet"));
    }

    #[test]
    fn swapped_keys_are_both_exported() {
        let e = export_reaper(&profile(r#"{"edit.undo":"ctrl+shift+e","clip.split":"cmd+z"}"#), &ReaperCommands::bundled());
        assert!(e.text.lines().any(|l| l == "KEY 8 90 40012 0"));
        assert!(e.text.lines().any(|l| l == "KEY 37 69 40029 0"));
    }
}
