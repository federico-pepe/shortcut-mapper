//! The user's personal map and its layering over DAW presets.

use crate::actions::{ActionId, ActionVocab};
use crate::chord::{Chord, ChordError};
use crate::preset::Preset;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

const USERMAP_SCHEMA: &str = include_str!("../../../schemas/usermap.schema.json");

/// What to do with a key whose action the front DAW does not have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OnUnavailable {
    /// Swallow the key and show a one-time notice (plain navigation keys still pass through).
    #[default]
    Swallow,
    /// Leave the key alone so the front DAW handles it.
    Pass,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserMap {
    pub name: String,
    /// Preset id (its `daw` field) whose default keys the user starts from.
    pub base: String,
    pub overrides: BTreeMap<ActionId, Chord>,
    /// Actions whose key was removed: an override value of `null`.
    pub unbound: BTreeSet<ActionId>,
    pub on_unavailable: OnUnavailable,
    /// Chords that always reach the front DAW when their action is unavailable there.
    pub pass_keys: HashSet<Chord>,
    /// Chords that are always swallowed (with the notice) when their action is unavailable there.
    pub swallow_keys: HashSet<Chord>,
}

#[derive(Debug, thiserror::Error)]
pub enum UserMapError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("schema violation at {path}: {message}")]
    Schema { path: String, message: String },
    #[error("unknown action id `{0}`")]
    UnknownAction(ActionId),
    #[error("bad chord for `{action}`: {source}")]
    BadChord { action: ActionId, source: ChordError },
    #[error("bad chord in `{field}`: {source}")]
    BadSetting { field: &'static str, source: ChordError },
    #[error("key `{0}` is in both `pass_keys` and `swallow_keys`")]
    ChordInBothLists(Chord),
}

impl UserMap {
    pub fn load(json: &str, vocab: &ActionVocab) -> Result<UserMap, UserMapError> {
        #[derive(serde::Deserialize)]
        struct Raw {
            name: String,
            base: String,
            #[serde(default)]
            overrides: BTreeMap<String, Option<String>>,
            on_unavailable: Option<String>,
            #[serde(default)]
            pass_keys: Vec<String>,
            #[serde(default)]
            swallow_keys: Vec<String>,
        }
        let mut value: serde_json::Value = serde_json::from_str(json)?;
        crate::schema::validate(USERMAP_SCHEMA, &value)
            .map_err(|v| UserMapError::Schema { path: v.path, message: v.message })?;
        crate::actions::replace_old_names(&mut value);
        let raw: Raw = serde_json::from_value(value)?;
        let mut overrides = BTreeMap::new();
        let mut unbound = BTreeSet::new();
        for (name, keys) in raw.overrides {
            let id = ActionId(name);
            if !vocab.contains(&id) {
                return Err(UserMapError::UnknownAction(id));
            }
            let Some(keys) = keys else {
                unbound.insert(id);
                continue;
            };
            let chord = Chord::parse(&keys)
                .map_err(|source| UserMapError::BadChord { action: id.clone(), source })?;
            overrides.insert(id, chord);
        }
        let chords = |field: &'static str, list: Vec<String>| -> Result<HashSet<Chord>, UserMapError> {
            list.iter()
                .map(|c| Chord::parse(c).map_err(|source| UserMapError::BadSetting { field, source }))
                .collect()
        };
        let pass_keys = chords("pass_keys", raw.pass_keys)?;
        let swallow_keys = chords("swallow_keys", raw.swallow_keys)?;
        if let Some(both) = pass_keys.intersection(&swallow_keys).next() {
            return Err(UserMapError::ChordInBothLists(*both));
        }
        // The schema only lets "swallow" and "pass" through.
        let on_unavailable = match raw.on_unavailable.as_deref() {
            Some("pass") => OnUnavailable::Pass,
            _ => OnUnavailable::Swallow,
        };
        Ok(UserMap { name: raw.name, base: raw.base, overrides, unbound, on_unavailable, pass_keys, swallow_keys })
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    #[error("key `{chord}` is mapped to both `{first}` and `{second}`")]
    Conflict { chord: Chord, first: ActionId, second: ActionId },
    #[error("user map base `{wanted}` does not match base preset `{got}`")]
    BaseMismatch { wanted: String, got: String },
}

/// What the user presses -> action, plus the target DAW's preset that performs it.
#[derive(Debug, Clone)]
pub struct Profile {
    pub user_keys: HashMap<(Chord, Option<String>), ActionId>,
    pub preset: Preset,
    pub on_unavailable: OnUnavailable,
    pub pass_keys: HashSet<Chord>,
    pub swallow_keys: HashSet<Chord>,
}

impl Profile {
    /// `base` supplies the user's starting keys (it must be the preset named by
    /// `user.base`); `target` is the DAW that will perform the actions.
    pub fn build(
        user: &UserMap,
        base: &Preset,
        target: Preset,
        _vocab: &ActionVocab,
    ) -> Result<Profile, ProfileError> {
        if user.base != base.daw {
            return Err(ProfileError::BaseMismatch { wanted: user.base.clone(), got: base.daw.clone() });
        }
        // Effective user key per action: override if present, else the base preset's own key.
        // Overrides keep the context of the base binding so a context-scoped key stays scoped.
        let mut effective: BTreeMap<ActionId, (Chord, Option<String>)> = BTreeMap::new();
        for id in base.actions.keys() {
            if let Some(entry) = base.chord_for(id) {
                effective.insert(id.clone(), entry);
            }
        }
        for id in &user.unbound {
            effective.remove(id);
        }
        for (id, chord) in &user.overrides {
            let context = base.chord_for(id).and_then(|(_, ctx)| ctx);
            effective.insert(id.clone(), (*chord, context));
        }
        let mut user_keys: HashMap<(Chord, Option<String>), ActionId> = HashMap::new();
        for (id, (chord, context)) in effective {
            if let Some(first) = user_keys.insert((chord, context), id.clone()) {
                return Err(ProfileError::Conflict { chord, first, second: id });
            }
        }
        Ok(Profile {
            user_keys,
            preset: target,
            on_unavailable: user.on_unavailable,
            pass_keys: user.pass_keys.clone(),
            swallow_keys: user.swallow_keys.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocab() -> ActionVocab {
        ActionVocab::bundled()
    }
    fn live() -> Preset {
        Preset::load(
            r#"{"daw":"ableton-live","version":"12","platform":"macos","actions":{
                "edit.undo":{"keys":"cmd+z"},"clip.split":{"keys":"cmd+e"},"track.new_audio":{"keys":"cmd+t"}}}"#,
            &vocab(),
        )
        .unwrap()
    }
    fn reaper() -> Preset {
        Preset::load(
            r#"{"daw":"reaper","version":"7","platform":"macos","actions":{
                "edit.undo":{"keys":"cmd+z"},"clip.split":{"keys":"s"},"track.new_audio":{"keys":"cmd+shift+t"}}}"#,
            &vocab(),
        )
        .unwrap()
    }
    fn usermap(overrides: &str) -> UserMap {
        UserMap::load(&format!(r#"{{"name":"mine","base":"ableton-live","overrides":{overrides}}}"#), &vocab()).unwrap()
    }
    fn key(s: &str) -> (Chord, Option<String>) {
        (Chord::parse(s).unwrap(), None)
    }

    #[test]
    fn usermap_rejects_unknown_action() {
        let json = r#"{"name":"m","base":"ableton-live","overrides":{"transport.teleport":"cmd+t"}}"#;
        assert!(matches!(UserMap::load(json, &vocab()), Err(UserMapError::UnknownAction(_))));
    }

    fn load(extra: &str) -> Result<UserMap, UserMapError> {
        UserMap::load(&format!(r#"{{"name":"m","base":"ableton-live"{extra}}}"#), &vocab())
    }

    fn old_names(base: &str, overrides: &str) -> UserMap {
        UserMap::load(&format!(r#"{{"name":"m","base":"{base}","overrides":{overrides}}}"#), &vocab()).unwrap()
    }

    #[test]
    fn an_old_action_name_loads_as_the_current_one() {
        let um = old_names("ableton-live", r#"{"file.bounce_mix":"ctrl+k"}"#);
        assert_eq!(um.overrides, BTreeMap::from([(ActionId::new("file.render"), Chord::parse("ctrl+k").unwrap())]));
    }

    #[test]
    fn an_old_name_with_two_meanings_follows_the_base() {
        let id = |base| old_names(base, r#"{"track.group":"ctrl+k"}"#).overrides.into_keys().next().unwrap().0;
        assert_eq!(id("pro-tools"), "group.create");
        assert_eq!(id("ableton-live"), "track.new_group_track");
    }

    #[test]
    fn a_key_removed_under_an_old_name_stays_removed_only_where_it_had_one() {
        // Only Pro Tools had a key for the old name, so only there did the removal do anything.
        let old = r#"{"file.bounce_mix":null}"#;
        assert!(old_names("pro-tools", old).unbound.contains(&ActionId::new("file.render")));
        assert!(old_names("ableton-live", old).unbound.is_empty());
    }

    #[test]
    fn the_current_name_wins_over_an_old_one_but_a_key_wins_over_no_key() {
        let both = old_names("ableton-live", r#"{"file.bounce_mix":"ctrl+k","file.render":"ctrl+j"}"#);
        assert_eq!(both.overrides[&ActionId::new("file.render")], Chord::parse("ctrl+j").unwrap());
        let removed = old_names("ableton-live", r#"{"file.bounce_mix":"ctrl+k","file.render":null}"#);
        assert_eq!(removed.overrides[&ActionId::new("file.render")], Chord::parse("ctrl+k").unwrap());
        assert!(removed.unbound.is_empty());
    }

    #[test]
    fn usermap_without_the_new_fields_keeps_the_defaults() {
        let um = load("").unwrap();
        assert_eq!(um.on_unavailable, OnUnavailable::Swallow);
        assert!(um.pass_keys.is_empty() && um.swallow_keys.is_empty());
    }

    #[test]
    fn usermap_reads_the_unavailable_settings() {
        let um = load(r#","on_unavailable":"pass","pass_keys":["cmd+m"],"swallow_keys":["tab"]"#).unwrap();
        assert_eq!(um.on_unavailable, OnUnavailable::Pass);
        assert_eq!(um.pass_keys, HashSet::from([Chord::parse("cmd+m").unwrap()]));
        assert_eq!(um.swallow_keys, HashSet::from([Chord::parse("tab").unwrap()]));
    }

    #[test]
    fn usermap_rejects_a_bad_value_or_chord() {
        assert!(matches!(load(r#","on_unavailable":"ignore""#), Err(UserMapError::Schema { .. })));
        assert!(matches!(
            load(r#","pass_keys":["cmd+"]"#),
            Err(UserMapError::BadSetting { field: "pass_keys", .. })
        ));
        assert!(matches!(
            load(r#","swallow_keys":["nope"]"#),
            Err(UserMapError::BadSetting { field: "swallow_keys", .. })
        ));
    }

    #[test]
    fn usermap_rejects_a_chord_in_both_lists() {
        let err = load(r#","pass_keys":["cmd+m"],"swallow_keys":["cmd+m"]"#).unwrap_err();
        assert!(matches!(err, UserMapError::ChordInBothLists(c) if c == Chord::parse("cmd+m").unwrap()));
    }

    #[test]
    fn profile_carries_the_settings() {
        let um = load(r#","on_unavailable":"pass","pass_keys":["cmd+m"],"swallow_keys":["tab"]"#).unwrap();
        let p = Profile::build(&um, &live(), reaper(), &vocab()).unwrap();
        assert_eq!(p.on_unavailable, OnUnavailable::Pass);
        assert!(p.pass_keys.contains(&Chord::parse("cmd+m").unwrap()));
        assert!(p.swallow_keys.contains(&Chord::parse("tab").unwrap()));
    }

    #[test]
    fn null_override_unbinds_the_base_key() {
        let um = UserMap::load(
            r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":null}}"#,
            &vocab(),
        )
        .unwrap();
        assert!(um.unbound.contains(&ActionId::new("clip.split")));
        let p = Profile::build(&um, &live(), reaper(), &vocab()).unwrap();
        assert!(!p.user_keys.contains_key(&key("cmd+e")), "the unbound key is free");
        assert_eq!(p.user_keys[&key("cmd+z")], ActionId::new("edit.undo"));
        // The freed key can be given to another action without a conflict.
        let um = UserMap::load(
            r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":null,"edit.undo":"cmd+e"}}"#,
            &vocab(),
        )
        .unwrap();
        assert!(Profile::build(&um, &live(), reaper(), &vocab()).is_ok());
    }

    #[test]
    fn base_none_has_only_override_keys() {
        let um = UserMap::load(
            r#"{"name":"m","base":"none","overrides":{"clip.split":"ctrl+k"}}"#,
            &vocab(),
        )
        .unwrap();
        let p = Profile::build(&um, &Preset::none(), reaper(), &vocab()).unwrap();
        assert_eq!(p.user_keys.len(), 1);
        assert_eq!(p.user_keys[&key("ctrl+k")], ActionId::new("clip.split"));
    }

    #[test]
    fn none_base_builds_for_every_bundled_target() {
        let um = UserMap::load(r#"{"name":"m","base":"none"}"#, &vocab()).unwrap();
        for json in [
            include_str!("../../../data/presets/ableton-live/macos.json"),
            include_str!("../../../data/presets/reaper/macos.json"),
            include_str!("../../../data/presets/logic-pro/macos.json"),
        ] {
            let target = Preset::load(json, &vocab()).unwrap();
            let p = Profile::build(&um, &Preset::none(), target, &vocab()).unwrap();
            assert!(p.user_keys.is_empty());
        }
    }

    #[test]
    fn unmodified_usermap_maps_each_key_to_itself() {
        let p = Profile::build(&usermap("{}"), &live(), live(), &vocab()).unwrap();
        assert_eq!(p.user_keys[&key("cmd+e")], ActionId::new("clip.split"));
        assert_eq!(p.user_keys[&key("cmd+z")], ActionId::new("edit.undo"));
        assert_eq!(p.user_keys.len(), 3);
    }

    #[test]
    fn usermap_override_replaces_base_key() {
        let p = Profile::build(&usermap(r#"{"clip.split":"cmd+d"}"#), &live(), reaper(), &vocab()).unwrap();
        assert_eq!(p.user_keys[&key("cmd+d")], ActionId::new("clip.split"));
        assert!(!p.user_keys.contains_key(&key("cmd+e")));
        assert_eq!(p.preset.daw, "reaper");
    }

    #[test]
    fn duplicate_user_key_is_conflict_error_naming_both_actions() {
        let um = usermap(r#"{"clip.split":"cmd+d","track.new_audio":"cmd+d"}"#);
        match Profile::build(&um, &live(), reaper(), &vocab()).unwrap_err() {
            ProfileError::Conflict { first, second, .. } => {
                let mut names = [first.0, second.0];
                names.sort();
                assert_eq!(names, ["clip.split", "track.new_audio"]);
            }
            e => panic!("wrong error {e:?}"),
        }
    }

    #[test]
    fn override_colliding_with_other_actions_base_key_is_conflict() {
        let um = usermap(r#"{"edit.undo":"cmd+e"}"#); // cmd+e still belongs to clip.split
        assert!(matches!(
            Profile::build(&um, &live(), reaper(), &vocab()),
            Err(ProfileError::Conflict { .. })
        ));
    }

    #[test]
    fn swapping_two_keys_is_not_a_conflict() {
        let um = usermap(r#"{"edit.undo":"cmd+e","clip.split":"cmd+z"}"#);
        let p = Profile::build(&um, &live(), reaper(), &vocab()).unwrap();
        assert_eq!(p.user_keys[&key("cmd+e")], ActionId::new("edit.undo"));
        assert_eq!(p.user_keys[&key("cmd+z")], ActionId::new("clip.split"));
    }

    #[test]
    fn base_mismatch_is_an_error() {
        let um = UserMap::load(r#"{"name":"m","base":"logic-pro"}"#, &vocab()).unwrap();
        assert!(matches!(
            Profile::build(&um, &live(), reaper(), &vocab()),
            Err(ProfileError::BaseMismatch { .. })
        ));
    }
}
