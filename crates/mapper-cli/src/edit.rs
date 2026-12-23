//! Pure edits of a user map's JSON, validated the same way the engine builds profiles.

use crate::load_presets;
use mapper_core::actions::{replace_old_names, ActionId, ActionVocab};
use mapper_core::chord::Chord;
use mapper_core::preset::{Preset, NONE_BASE};
use mapper_core::usermap::{Profile, ProfileError, UserMap};
use serde_json::{Map, Value};
use std::path::Path;

/// One change to a user map. Deserialised from the app window's messages.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Edit {
    /// Give `action` the key `chord`. With `replace`, an action that already has that key loses it.
    SetKey { action: String, chord: String, #[serde(default)] replace: bool },
    /// Back to the base DAW's key (no override).
    Reset { action: String },
    /// No key at all for `action`.
    Remove { action: String },
    /// `"swallow"` or `"pass"`.
    SetOnUnavailable { value: String },
    /// A preset id, or `"none"`.
    SetBase { base: String },
    /// Start again from a preset's own keys: set `base` and drop every override. Settings stay.
    LoadPreset { base: String },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    #[error("unknown action `{0}`")]
    UnknownAction(String),
    #[error("not a valid key: {0}")]
    BadChord(String),
    #[error("`{chord}` is already used by `{other}`")]
    Conflict { chord: String, other: String },
    #[error("{0}")]
    Invalid(String),
}

/// Why a whole map failed to build; a conflict keeps both action names so the caller can pick the other one.
enum Problem {
    Conflict { chord: String, first: String, second: String },
    Other(String),
}

fn overrides_mut(map: &mut Map<String, Value>) -> Result<&mut Map<String, Value>, EditError> {
    map.entry("overrides")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| EditError::Invalid("`overrides` must be an object".into()))
}

fn check_action(vocab: &ActionVocab, action: &str) -> Result<(), EditError> {
    if vocab.contains(&ActionId::new(action)) {
        Ok(())
    } else {
        Err(EditError::UnknownAction(action.to_string()))
    }
}

/// Load the map and build a profile for every preset, exactly as the engine will.
fn validate(json: &str, presets: &[Preset], vocab: &ActionVocab) -> Result<(), Problem> {
    let um = UserMap::load(json, vocab).map_err(|e| Problem::Other(e.to_string()))?;
    let base = if um.base == NONE_BASE {
        Preset::none()
    } else {
        presets
            .iter()
            .find(|p| p.daw == um.base)
            .cloned()
            .ok_or_else(|| Problem::Other(format!("`{}` is not a known DAW", um.base)))?
    };
    for target in presets {
        match Profile::build(&um, &base, target.clone(), vocab) {
            Ok(_) => {}
            Err(ProfileError::Conflict { chord, first, second }) => {
                return Err(Problem::Conflict { chord: chord.to_string(), first: first.0, second: second.0 });
            }
            Err(e) => return Err(Problem::Other(e.to_string())),
        }
    }
    Ok(())
}

fn render(value: &Value) -> String {
    format!("{}\n", serde_json::to_string_pretty(value).expect("a JSON value serialises"))
}

/// Apply `edit` to the user-map JSON and return the new JSON. Nothing is written anywhere.
pub fn apply_edit(
    usermap_json: &str,
    edit: &Edit,
    presets: &[Preset],
    vocab: &ActionVocab,
) -> Result<String, EditError> {
    let mut value: Value = serde_json::from_str(usermap_json).map_err(|e| EditError::Invalid(e.to_string()))?;
    if !value.is_object() {
        return Err(EditError::Invalid("a user map must be a JSON object".into()));
    }
    // Before anything else: an old name can depend on the base, and the edit may change the base.
    replace_old_names(&mut value);
    let map = value.as_object_mut().expect("checked above");
    // (the action being changed, whether a conflicting action may lose its key)
    let mut acting: Option<(&str, bool)> = None;
    match edit {
        Edit::SetKey { action, chord, replace } => {
            check_action(vocab, action)?;
            let parsed = Chord::parse(chord).map_err(|e| EditError::BadChord(format!("{chord} ({e})")))?;
            overrides_mut(map)?.insert(action.clone(), Value::String(parsed.to_string()));
            acting = Some((action.as_str(), *replace));
        }
        Edit::Reset { action } => {
            check_action(vocab, action)?;
            overrides_mut(map)?.remove(action);
            acting = Some((action.as_str(), false));
        }
        Edit::Remove { action } => {
            check_action(vocab, action)?;
            overrides_mut(map)?.insert(action.clone(), Value::Null);
            acting = Some((action.as_str(), false));
        }
        Edit::SetOnUnavailable { value: v } => {
            if v != "swallow" && v != "pass" {
                return Err(EditError::Invalid(format!("`{v}` is not `swallow` or `pass`")));
            }
            map.insert("on_unavailable".into(), Value::String(v.clone()));
        }
        Edit::SetBase { base } => {
            map.insert("base".into(), Value::String(base.clone()));
        }
        Edit::LoadPreset { base } => {
            map.insert("base".into(), Value::String(base.clone()));
            map.remove("overrides");
        }
    }
    match validate(&render(&value), presets, vocab) {
        Ok(()) => Ok(render(&value)),
        Err(Problem::Other(m)) => Err(EditError::Invalid(m)),
        Err(Problem::Conflict { chord, first, second }) => {
            let (action, replace) = acting.unwrap_or(("", false));
            let other = if first == action { second } else { first };
            if !replace {
                return Err(EditError::Conflict { chord, other });
            }
            // The action that held the key loses it; the whole map is then checked again.
            let map = value.as_object_mut().expect("checked above");
            overrides_mut(map)?.insert(other.clone(), Value::Null);
            match validate(&render(&value), presets, vocab) {
                Ok(()) => Ok(render(&value)),
                Err(Problem::Other(m)) => Err(EditError::Invalid(m)),
                Err(Problem::Conflict { chord, first, second }) => {
                    Err(EditError::Conflict { chord, other: if first == action { second } else { first } })
                }
            }
        }
    }
}

/// Write `json` to `path` without ever leaving a half-written file: write a temp file in the same folder, then rename it.
pub fn save_atomic(path: &Path, json: &str) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let tmp = dir.join(format!(".{}.tmp", path.file_name().and_then(|n| n.to_str()).unwrap_or("usermap")));
    {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(json.as_bytes())?;
        file.sync_all()?; // on disk before the rename, so a power loss never leaves an empty file
    }
    std::fs::rename(&tmp, path)
}

/// Read the user map at `path`, apply `edit`, and save it only if the edit is valid.
pub fn edit_file(path: &Path, edit: &Edit, presets: &[Preset], vocab: &ActionVocab) -> Result<(), EditError> {
    let json = std::fs::read_to_string(path)
        .map_err(|e| EditError::Invalid(format!("cannot read {}: {e}", path.display())))?;
    let out = apply_edit(&json, edit, presets, vocab)?;
    save_atomic(path, &out).map_err(|e| EditError::Invalid(format!("cannot save {}: {e}", path.display())))
}

/// Presets bundled with the app, for callers that only have the vocabulary.
pub fn bundled_presets(vocab: &ActionVocab) -> Vec<Preset> {
    load_presets(None, vocab).expect("bundled presets are valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocab() -> ActionVocab {
        ActionVocab::bundled()
    }
    fn presets() -> Vec<Preset> {
        load_presets(None, &vocab()).unwrap()
    }
    const LIVE_MAP: &str = r#"{"name":"m","base":"ableton-live"}"#;

    fn apply(json: &str, edit: Edit) -> Result<String, EditError> {
        apply_edit(json, &edit, &presets(), &vocab())
    }
    fn value(json: &str) -> serde_json::Value {
        serde_json::from_str(json).unwrap()
    }
    fn set(action: &str, chord: &str, replace: bool) -> Edit {
        Edit::SetKey { action: action.into(), chord: chord.into(), replace }
    }
    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("dsm-edit-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn an_edit_replaces_old_action_names_so_no_action_is_in_the_file_twice() {
        let v = vocab();
        let old = r#"{"name":"m","base":"pro-tools","overrides":{"track.group":"ctrl+k","file.bounce_mix":"ctrl+j"}}"#;
        let edit = Edit::Remove { action: "file.render".into() };
        let out: Value = serde_json::from_str(&apply_edit(old, &edit, &bundled_presets(&v), &v).unwrap()).unwrap();
        assert_eq!(out["overrides"], serde_json::json!({"group.create": "ctrl+k", "file.render": null}));
        // Changing the base must not change what an old name meant.
        let edit = Edit::SetBase { base: "ableton-live".into() };
        let out: Value = serde_json::from_str(&apply_edit(old, &edit, &bundled_presets(&v), &v).unwrap()).unwrap();
        assert_eq!(out["overrides"]["group.create"], "ctrl+k");
    }

    #[test]
    fn set_key_adds_an_override() {
        let out = apply(LIVE_MAP, set("clip.split", "ctrl+alt+shift+k", false)).unwrap();
        assert_eq!(value(&out)["overrides"]["clip.split"], "ctrl+alt+shift+k");
        assert_eq!(value(&out)["name"], "m");
    }

    #[test]
    fn reset_removes_the_override_and_the_unbind() {
        let with = apply(LIVE_MAP, set("clip.split", "ctrl+alt+shift+k", false)).unwrap();
        let out = apply(&with, Edit::Reset { action: "clip.split".into() }).unwrap();
        assert!(value(&out)["overrides"].get("clip.split").is_none());
        let removed = apply(LIVE_MAP, Edit::Remove { action: "clip.split".into() }).unwrap();
        let out = apply(&removed, Edit::Reset { action: "clip.split".into() }).unwrap();
        assert!(value(&out)["overrides"].get("clip.split").is_none());
    }

    #[test]
    fn a_reset_that_conflicts_names_the_other_action() {
        // clip.split moves away, edit.undo takes Live's split key, then resetting clip.split would clash.
        let moved = apply(LIVE_MAP, set("clip.split", "ctrl+alt+shift+k", false)).unwrap();
        let taken = apply(&moved, set("edit.undo", "cmd+e", false)).unwrap();
        match apply(&taken, Edit::Reset { action: "clip.split".into() }).unwrap_err() {
            EditError::Conflict { chord, other } => {
                assert_eq!(chord, "cmd+e");
                assert_eq!(other, "edit.undo", "not the action being reset");
            }
            e => panic!("wrong error {e:?}"),
        }
    }

    #[test]
    fn remove_writes_null() {
        let out = apply(LIVE_MAP, Edit::Remove { action: "clip.split".into() }).unwrap();
        assert!(value(&out)["overrides"]["clip.split"].is_null());
        assert!(UserMap::load(&out, &vocab()).unwrap().unbound.contains(&ActionId::new("clip.split")));
    }

    #[test]
    fn conflict_names_the_other_action_and_leaves_input_untouched() {
        // cmd+z is Live's undo.
        let err = apply(LIVE_MAP, set("clip.split", "cmd+z", false)).unwrap_err();
        match err {
            EditError::Conflict { chord, other } => {
                assert_eq!(chord, "cmd+z");
                assert_eq!(other, "edit.undo");
            }
            e => panic!("wrong error {e:?}"),
        }
    }

    #[test]
    fn conflict_with_replace_unbinds_the_other_action_and_sets_the_key() {
        let out = apply(LIVE_MAP, set("clip.split", "cmd+z", true)).unwrap();
        let v = value(&out);
        assert_eq!(v["overrides"]["clip.split"], "cmd+z");
        assert!(v["overrides"]["edit.undo"].is_null());
        assert!(v["overrides"].as_object().unwrap().contains_key("edit.undo"));
    }

    #[test]
    fn bad_chord_and_unknown_action_are_errors() {
        assert!(matches!(apply(LIVE_MAP, set("clip.split", "cmd+", false)), Err(EditError::BadChord(_))));
        assert!(matches!(apply(LIVE_MAP, set("clip.teleport", "ctrl+k", false)), Err(EditError::UnknownAction(_))));
        assert!(matches!(apply(LIVE_MAP, Edit::Reset { action: "nope.nope".into() }), Err(EditError::UnknownAction(_))));
        assert!(matches!(apply(LIVE_MAP, Edit::SetBase { base: "not-a-daw".into() }), Err(EditError::Invalid(_))));
        assert!(matches!(
            apply(LIVE_MAP, Edit::SetOnUnavailable { value: "ignore".into() }),
            Err(EditError::Invalid(_))
        ));
    }

    #[test]
    fn load_preset_sets_the_base_and_clears_overrides_but_keeps_settings() {
        let custom = r#"{"name":"x","base":"ableton-live","overrides":{"clip.split":"ctrl+alt+shift+k","edit.undo":null},
            "on_unavailable":"pass","pass_keys":["cmd+j"]}"#;
        let out = apply(custom, Edit::LoadPreset { base: "reaper".into() }).unwrap();
        let um = UserMap::load(&out, &vocab()).unwrap();
        assert_eq!(um.base, "reaper");
        assert!(um.overrides.is_empty() && um.unbound.is_empty(), "the original keys are back");
        assert_eq!(um.on_unavailable, mapper_core::usermap::OnUnavailable::Pass, "settings stay");
        assert_eq!(um.pass_keys.len(), 1);
        let empty = apply(custom, Edit::LoadPreset { base: "none".into() }).unwrap();
        assert_eq!(UserMap::load(&empty, &vocab()).unwrap().base, "none");
    }

    #[test]
    fn load_preset_rejects_an_unknown_base() {
        assert!(matches!(apply(LIVE_MAP, Edit::LoadPreset { base: "not-a-daw".into() }), Err(EditError::Invalid(_))));
    }

    #[test]
    fn set_base_and_on_unavailable_round_trip() {
        let out = apply(LIVE_MAP, Edit::SetBase { base: "none".into() }).unwrap();
        assert_eq!(UserMap::load(&out, &vocab()).unwrap().base, "none");
        let out = apply(&out, Edit::SetOnUnavailable { value: "pass".into() }).unwrap();
        let um = UserMap::load(&out, &vocab()).unwrap();
        assert_eq!(um.on_unavailable, mapper_core::usermap::OnUnavailable::Pass);
    }

    #[test]
    fn save_atomic_replaces_the_file_and_leaves_no_temp_file() {
        let dir = temp_dir("atomic");
        let path = dir.join("usermap.json");
        std::fs::write(&path, "old").unwrap();
        save_atomic(&path, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, vec![std::ffi::OsString::from("usermap.json")]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_failed_edit_does_not_change_the_saved_file() {
        let dir = temp_dir("failed");
        let path = dir.join("usermap.json");
        std::fs::write(&path, LIVE_MAP).unwrap();
        let before = std::fs::read(&path).unwrap();
        assert!(edit_file(&path, &set("clip.split", "cmd+z", false), &presets(), &vocab()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        edit_file(&path, &set("clip.split", "ctrl+alt+shift+k", false), &presets(), &vocab()).unwrap();
        assert_ne!(std::fs::read(&path).unwrap(), before);
        std::fs::remove_dir_all(&dir).ok();
    }
}
