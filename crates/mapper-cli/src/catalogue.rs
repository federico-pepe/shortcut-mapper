//! The list of actions the shortcut editor shows: every action, the tester's key, and what the DAW in front would receive.

use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::preset::{Binding, Fallback, Preset, NONE_BASE};
use crate::LocalKeys;
use mapper_core::reaper_keymap::overlay_gaps;
use mapper_core::usermap::UserMap;

const COMMON: &str = include_str!("../../../data/common_actions.json");

/// What the target DAW does for an action.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Native {
    /// `local`: the tester's own key in that DAW (not the DAW's default).
    /// `window`: the one window it works in, when the app therefore does not send it.
    Key { key: String, local: bool, window: Option<String> },
    Menu { path: Vec<String> },
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Row {
    pub id: String,
    pub label: String,
    pub group: String,
    pub group_name: String,
    pub common: bool,
    /// The tester's key for this action, if any.
    pub key: Option<String>,
    /// The window or view the key is limited to (such keys are stored but not active yet).
    pub context: Option<String>,
    /// True when the key is the base DAW's own (no override, not removed).
    pub is_default: bool,
    pub native: Native,
}

/// A readable name for an action group (the part of the id before the dot).
pub fn group_name(category: &str) -> String {
    match category {
        "audiofile" => "Audio File Editor".into(),
        "audiofiles" => "Project Audio".into(),
        "midi" => "MIDI".into(),
        other => {
            let spaced = other.replace('_', " ");
            let mut chars = spaced.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

fn common_ids() -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(COMMON).expect("common_actions.json is valid JSON");
    v["ids"].as_array().expect("ids is an array").iter().filter_map(|i| i.as_str().map(String::from)).collect()
}

/// Every action, with the tester's key and what `target_daw` would receive. Common actions come first, in the
/// list's order; the rest are sorted by group name, then label.
pub fn rows(
    usermap_json: &str,
    presets: &[Preset],
    vocab: &ActionVocab,
    target_daw: &str,
    local: &LocalKeys,
) -> Result<Vec<Row>, String> {
    let um = UserMap::load(usermap_json, vocab).map_err(|e| e.to_string())?;
    let base = if um.base == NONE_BASE {
        Preset::none()
    } else {
        presets
            .iter()
            .find(|p| p.daw == um.base)
            .cloned()
            .ok_or_else(|| format!("`{}` is not a known DAW", um.base))?
    };
    let target = presets
        .iter()
        .find(|p| p.daw == target_daw)
        .ok_or_else(|| format!("`{target_daw}` is not a known DAW"))?;
    let (target, filled) = match local.get(target_daw) {
        Some(keys) => overlay_gaps(target, keys),
        None => (target.clone(), Default::default()),
    };
    let common = common_ids();

    let mut rows: Vec<Row> = vocab
        .all()
        .map(|def| {
            let id: &ActionId = &def.id;
            let (key, context, is_default) = if um.unbound.contains(id) {
                (None, None, false)
            } else if let Some(chord) = um.overrides.get(id) {
                // An override keeps the context of the base binding, exactly as Profile::build does.
                let ctx = base.chord_for(id).and_then(|(_, c)| c);
                (Some(chord.to_string()), ctx, false)
            } else {
                match base.chord_for(id) {
                    Some((chord, ctx)) => (Some(chord.to_string()), ctx, true),
                    None => (None, None, true),
                }
            };
            let native = match target.actions.get(id) {
                Some(Binding::Keys { chord, context }) => {
                    let native = chord.to_string();
                    // The resolver leaves the press alone when it already is the DAW's key, so no warning then.
                    let window = context.clone().filter(|_| key.as_ref() != Some(&native));
                    Native::Key { key: native, local: filled.contains(id), window }
                }
                Some(Binding::Fallback(Fallback::Menu { path })) => Native::Menu { path: path.clone() },
                Some(Binding::Unsupported { .. }) | None => Native::Unavailable,
            };
            Row {
                id: id.0.clone(),
                label: def.label.clone(),
                group: def.category.clone(),
                group_name: group_name(&def.category),
                common: common.contains(&id.0),
                key,
                context,
                is_default,
                native,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        let pos = |r: &Row| common.iter().position(|c| *c == r.id);
        match (pos(a), pos(b)) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => (&a.group_name, &a.label).cmp(&(&b.group_name, &b.label)),
        }
    });
    Ok(rows)
}

/// Rows that match `query` (case-insensitive) in the label, id, group name or key. An empty query returns all.
pub fn search<'a>(rows: &'a [Row], query: &str) -> Vec<&'a Row> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return rows.iter().collect();
    }
    rows.iter()
        .filter(|r| {
            r.label.to_lowercase().contains(&q)
                || r.id.to_lowercase().contains(&q)
                || r.group_name.to_lowercase().contains(&q)
                || r.key.as_deref().is_some_and(|k| k.to_lowercase().contains(&q))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load_presets;

    fn vocab() -> ActionVocab {
        ActionVocab::bundled()
    }
    fn presets() -> Vec<Preset> {
        load_presets(None, &vocab()).unwrap()
    }
    const LIVE_MAP: &str = r#"{"name":"m","base":"ableton-live"}"#;
    fn rows_for(json: &str, daw: &str) -> Vec<Row> {
        rows(json, &presets(), &vocab(), daw, &LocalKeys::new()).unwrap()
    }

    #[test]
    fn a_local_key_shows_as_the_native_key_and_is_marked() {
        let id = mapper_core::actions::ActionId::new("transport.metronome_toggle");
        let mut keys = std::collections::BTreeMap::new();
        keys.insert(id, mapper_core::chord::Chord::parse("o").unwrap());
        let local: LocalKeys = std::collections::HashMap::from([("reaper".to_string(), keys)]);
        let rs = rows(LIVE_MAP, &presets(), &vocab(), "reaper", &local).unwrap();
        assert_eq!(find(&rs, "transport.metronome_toggle").native, Native::Key { key: "o".into(), local: true, window: None });
        assert_eq!(find(&rs, "clip.split").native, Native::Key { key: "s".into(), local: false, window: None });
        let live = rows(LIVE_MAP, &presets(), &vocab(), "ableton-live", &local).unwrap();
        assert_eq!(find(&live, "transport.metronome_toggle").native, Native::Key { key: "o".into(), local: false, window: None });
        assert_eq!(find(&rows_for(LIVE_MAP, "reaper"), "transport.metronome_toggle").native, Native::Unavailable);
    }
    fn find<'a>(rows: &'a [Row], id: &str) -> &'a Row {
        rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no row {id}"))
    }

    #[test]
    fn every_common_id_exists_in_the_vocabulary() {
        let v = vocab();
        let ids = common_ids();
        assert!(ids.len() >= 30, "a useful common list");
        for id in &ids {
            assert!(v.contains(&ActionId::new(id)), "common id `{id}` is not an action");
        }
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "no duplicates");
    }

    #[test]
    fn rows_lists_every_action_with_common_first() {
        let r = rows_for(LIVE_MAP, "reaper");
        assert_eq!(r.len(), vocab().all().count());
        let n = common_ids().len();
        assert!(r[..n].iter().all(|x| x.common), "the common ones come first");
        assert!(r[n..].iter().all(|x| !x.common));
        assert_eq!(r[0].id, common_ids()[0], "in the list's order");
        let rest: Vec<_> = r[n..].iter().map(|x| (x.group_name.clone(), x.label.clone())).collect();
        let mut sorted = rest.clone();
        sorted.sort();
        assert_eq!(rest, sorted, "the rest is sorted by group, then label");
    }

    #[test]
    fn a_scoped_key_is_marked_with_its_context() {
        let live = presets().into_iter().find(|p| p.daw == "ableton-live").unwrap();
        let (id, ctx) = live
            .actions
            .keys()
            .find_map(|id| live.chord_for(id).and_then(|(_, c)| c.map(|c| (id.0.clone(), c))))
            .expect("Live has scoped keys");
        let r = rows_for(LIVE_MAP, "ableton-live");
        assert_eq!(find(&r, &id).context.as_deref(), Some(ctx.as_str()));
        assert_eq!(find(&r, "clip.split").context, None);
    }

    #[test]
    fn native_shows_the_target_daws_key_or_unavailable() {
        let r = rows_for(LIVE_MAP, "reaper");
        assert_eq!(find(&r, "clip.split").native, Native::Key { key: "s".into(), local: false, window: None });
        assert_eq!(find(&r, "loop.go_to_start").native, Native::Unavailable, "a Logic-only action");
        let l = rows_for(LIVE_MAP, "ableton-live");
        assert_eq!(find(&l, "clip.split").native, Native::Key { key: "cmd+e".into(), local: false, window: None });
    }

    #[test]
    fn a_native_key_for_one_window_only_says_so() {
        let r = rows(r#"{"name":"m","base":"logic-pro"}"#, &presets(), &vocab(), "ableton-live", &LocalKeys::new()).unwrap();
        // Logic's `m` mutes a track. Live's `0` does that with a track selected only; the app does not send it.
        assert!(matches!(&find(&r, "track.mute").native, Native::Key { key, window: Some(w), .. } if key == "0" && w == "tracks"));
        assert!(matches!(&find(&r, "edit.undo").native, Native::Key { window: None, .. }));
    }

    #[test]
    fn overrides_and_removals_are_reflected() {
        let json = r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":"ctrl+alt+shift+k","edit.undo":null}}"#;
        let r = rows_for(json, "reaper");
        let split = find(&r, "clip.split");
        assert_eq!(split.key.as_deref(), Some("ctrl+alt+shift+k"));
        assert!(!split.is_default);
        let undo = find(&r, "edit.undo");
        assert_eq!(undo.key, None);
        assert!(!undo.is_default);
        let redo = find(&r, "edit.redo");
        assert!(redo.is_default && redo.key.is_some());
    }

    #[test]
    fn a_none_base_shows_no_default_keys() {
        let r = rows_for(r#"{"name":"m","base":"none","overrides":{"clip.split":"ctrl+k"}}"#, "reaper");
        assert_eq!(r.iter().filter(|x| x.key.is_some()).count(), 1);
        assert_eq!(find(&r, "clip.split").key.as_deref(), Some("ctrl+k"));
    }

    #[test]
    fn unknown_daws_are_errors() {
        assert!(rows(LIVE_MAP, &presets(), &vocab(), "nope", &LocalKeys::new()).is_err());
        assert!(rows(r#"{"name":"m","base":"nope"}"#, &presets(), &vocab(), "reaper", &LocalKeys::new()).is_err());
    }

    #[test]
    fn search_matches_label_id_group_and_key() {
        let r = rows_for(LIVE_MAP, "reaper");
        assert_eq!(search(&r, "").len(), r.len());
        assert!(search(&r, "SPLIT").iter().any(|x| x.id == "clip.split"), "label, case-insensitive");
        assert!(search(&r, "clip.split").iter().any(|x| x.id == "clip.split"), "id");
        assert!(search(&r, "transport").iter().any(|x| x.id == "transport.play_stop"), "group");
        assert!(search(&r, "cmd+e").iter().any(|x| x.id == "clip.split"), "key");
        assert!(search(&r, "zzzzqq").is_empty());
    }

    #[test]
    fn group_names_are_readable_for_every_category() {
        for def in vocab().all() {
            let n = group_name(&def.category);
            assert!(!n.is_empty() && !n.contains('_'), "bad group name `{n}` for {}", def.category);
            assert!(n.chars().next().unwrap().is_uppercase() || n.chars().next().unwrap().is_numeric());
        }
        assert_eq!(group_name("audiofile"), "Audio File Editor");
        assert_eq!(group_name("transport"), "Transport");
    }
}
