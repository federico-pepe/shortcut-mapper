//! Built-in DAW presets: which native key (or fallback) performs each action.

use crate::actions::{ActionId, ActionVocab};
use crate::chord::{Chord, ChordError};
use std::collections::BTreeMap;

const PRESET_SCHEMA: &str = include_str!("../../../schemas/preset.schema.json");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fallback {
    Menu { path: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    Keys { chord: Chord, context: Option<String> },
    Fallback(Fallback),
    Unsupported { note: Option<String> },
}

/// The `base` of a user map that starts with no keys at all: every key comes from its overrides.
pub const NONE_BASE: &str = "none";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    pub daw: String,
    pub version: String,
    pub platform: String,
    pub app_ids: Vec<String>,
    /// May the emitter add Shift to a chord when the user's layout types the key only with Shift?
    /// `false` for a DAW that reads the result as another shortcut (Pro Tools). Default `true`.
    pub shift_fallback: bool,
    pub actions: BTreeMap<ActionId, Binding>,
}

#[derive(Debug, thiserror::Error)]
pub enum PresetError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("schema violation at {path}: {message}")]
    Schema { path: String, message: String },
    #[error("unknown action id `{0}`")]
    UnknownAction(ActionId),
    #[error("bad chord for `{action}`: {source}")]
    BadChord { action: ActionId, source: ChordError },
}

fn yes() -> bool {
    true
}

#[derive(serde::Deserialize)]
struct RawPreset {
    daw: String,
    version: String,
    platform: String,
    #[serde(default)]
    app_ids: Vec<String>,
    #[serde(default = "yes")]
    shift_fallback: bool,
    actions: BTreeMap<String, RawBinding>,
}

#[derive(serde::Deserialize)]
struct RawBinding {
    keys: Option<String>,
    context: Option<String>,
    fallback: Option<RawFallback>,
    note: Option<String>,
}

#[derive(serde::Deserialize)]
struct RawFallback {
    path: Vec<String>,
}

impl Preset {
    pub fn load(json: &str, vocab: &ActionVocab) -> Result<Preset, PresetError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        crate::schema::validate(PRESET_SCHEMA, &value)
            .map_err(|v| PresetError::Schema { path: v.path, message: v.message })?;
        let raw: RawPreset = serde_json::from_value(value)?;
        let mut actions = BTreeMap::new();
        for (name, b) in raw.actions {
            let id = ActionId(name);
            if !vocab.contains(&id) {
                return Err(PresetError::UnknownAction(id));
            }
            let binding = if let Some(keys) = b.keys {
                let chord = Chord::parse(&keys)
                    .map_err(|source| PresetError::BadChord { action: id.clone(), source })?;
                Binding::Keys { chord, context: b.context }
            } else if let Some(f) = b.fallback {
                Binding::Fallback(Fallback::Menu { path: f.path })
            } else {
                Binding::Unsupported { note: b.note }
            };
            actions.insert(id, binding);
        }
        Ok(Preset {
            daw: raw.daw,
            version: raw.version,
            platform: raw.platform,
            app_ids: raw.app_ids,
            shift_fallback: raw.shift_fallback,
            actions,
        })
    }

    /// The empty base for `base: "none"`: no keys, no actions.
    pub fn none() -> Preset {
        Preset {
            daw: NONE_BASE.to_string(),
            version: String::new(),
            platform: String::new(),
            app_ids: Vec::new(),
            shift_fallback: true,
            actions: BTreeMap::new(),
        }
    }

    /// The chord (and context) that performs `id` natively, if it is a key binding.
    pub fn chord_for(&self, id: &ActionId) -> Option<(Chord, Option<String>)> {
        match self.actions.get(id) {
            Some(Binding::Keys { chord, context }) => Some((*chord, context.clone())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocab() -> ActionVocab {
        ActionVocab::bundled()
    }

    #[test]
    fn preset_accepts_keys_menu_fallback_and_unsupported() {
        let json = r#"{
          "daw": "reaper", "version": "7.x", "platform": "macos",
          "app_ids": ["com.cockos.reaper"],
          "actions": {
            "track.new_audio": { "keys": "cmd+t" },
            "clip.split": { "keys": "s", "context": "arrangement" },
            "view.toggle_browser": { "fallback": { "type": "menu", "path": ["View", "Media Explorer"] } },
            "clip.consolidate": { "unsupported": true, "note": "none" }
          }}"#;
        let p = Preset::load(json, &vocab()).unwrap();
        assert_eq!(p.daw, "reaper");
        assert_eq!(p.app_ids, vec!["com.cockos.reaper"]);
        assert_eq!(
            p.chord_for(&ActionId::new("clip.split")),
            Some((Chord::parse("s").unwrap(), Some("arrangement".into())))
        );
        assert!(matches!(
            p.actions[&ActionId::new("view.toggle_browser")],
            Binding::Fallback(Fallback::Menu { .. })
        ));
        assert!(matches!(p.actions[&ActionId::new("clip.consolidate")], Binding::Unsupported { .. }));
    }

    #[test]
    fn shift_fallback_is_on_unless_the_preset_turns_it_off() {
        let on = r#"{"daw":"x","version":"1","platform":"macos","actions":{"edit.undo":{"keys":"cmd+z"}}}"#;
        assert!(Preset::load(on, &vocab()).unwrap().shift_fallback);
        let off = r#"{"daw":"x","version":"1","platform":"macos","shift_fallback":false,"actions":{"edit.undo":{"keys":"cmd+z"}}}"#;
        assert!(!Preset::load(off, &vocab()).unwrap().shift_fallback);
        assert!(Preset::none().shift_fallback);
    }

    #[test]
    fn preset_rejects_unknown_action_id() {
        let json = r#"{"daw":"x","version":"1","platform":"macos","actions":{"transport.teleport":{"keys":"t"}}}"#;
        assert!(matches!(Preset::load(json, &vocab()), Err(PresetError::UnknownAction(id)) if id.0 == "transport.teleport"));
    }

    #[test]
    fn preset_rejects_schema_violation_with_path() {
        let json = r#"{"daw":"x","version":"1","platform":"macos","actions":{"edit.undo":{"keys":"cmd+z","bogus":1}}}"#;
        assert!(matches!(Preset::load(json, &vocab()), Err(PresetError::Schema { .. })));
    }

    #[test]
    fn preset_rejects_bad_chord_naming_the_action() {
        let json = r#"{"daw":"x","version":"1","platform":"macos","actions":{"edit.undo":{"keys":"cmd+nope"}}}"#;
        assert!(matches!(Preset::load(json, &vocab()), Err(PresetError::BadChord { action, .. }) if action.0 == "edit.undo"));
    }
}
