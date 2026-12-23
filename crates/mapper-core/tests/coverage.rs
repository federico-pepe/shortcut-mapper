//! Checks that the sources, the decisions files and the presets agree with each other.
//!
//! Decision files: `data/coverage/{reaper,live}.json`, `{"decisions": {<source key>: <decision>}}`.
//! A decision is `{"action": id, "also": [id..], "use": n, "reaper_command": n, "doubt": text}` or
//! `{"excluded": reason}`. `use` picks which parseable shortcut/chord of the row is the binding (default 0).

use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::chord::Chord;
use mapper_core::preset::{Binding, Preset};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

fn read(rel: &str) -> Value {
    let path = format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn decisions(daw: &str) -> BTreeMap<String, Value> {
    read(&format!("data/coverage/{daw}.json"))["decisions"]
        .as_object()
        .expect("decisions object")
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn presets() -> (Preset, Preset) {
    let v = ActionVocab::bundled();
    let live = Preset::load(include_str!("../../../data/presets/ableton-live/macos.json"), &v).unwrap();
    let reaper = Preset::load(include_str!("../../../data/presets/reaper/macos.json"), &v).unwrap();
    (live, reaper)
}

fn logic_preset() -> Preset {
    Preset::load(include_str!("../../../data/presets/logic-pro/macos.json"), &ActionVocab::bundled()).unwrap()
}

fn rows_by_key(file: &str) -> HashMap<String, Value> {
    read(file)["rows"].as_array().unwrap().iter().map(|r| (r["key"].as_str().unwrap().to_string(), r.clone())).collect()
}

/// REAPER's display text for one shortcut -> chord. `None` for numpad and anything we cannot name.
fn reaper_chord(text: &str) -> Option<Chord> {
    let mut rest = text;
    let mut mods: Vec<&str> = Vec::new();
    loop {
        let before = rest;
        for (prefix, name) in [("Cmd+", "cmd"), ("Opt+", "alt"), ("Shift+", "shift"), ("Control+", "ctrl")] {
            if let Some(r) = rest.strip_prefix(prefix) {
                mods.push(name);
                rest = r;
            }
        }
        if rest == before {
            break;
        }
    }
    let key = match rest {
        "Space" => "space",
        "Return" => "enter",
        "Tab" => "tab",
        "Backspace" => "backspace",
        "ESC" => "escape",
        "Delete" => "delete",
        "Home" => "home",
        "End" => "end",
        "Page Up" => "pageup",
        "Page Down" => "pagedown",
        "Insert" => "insert",
        "Left" => "left",
        "Right" => "right",
        "Up" => "up",
        "Down" => "down",
        "-" => "minus",
        "+" => "plus",
        "=" => "equal",
        "," => "comma",
        "." => "period",
        "/" => "slash",
        "\\" => "backslash",
        ";" => "semicolon",
        "'" => "quote",
        "`" => "backquote",
        "[" => "bracketleft",
        "]" => "bracketright",
        s if s.len() == 1 && s.chars().all(|c| c.is_ascii_alphanumeric()) => return parse(&mods, &s.to_lowercase()),
        s if s.len() >= 2 && s.starts_with('F') && s[1..].chars().all(|c| c.is_ascii_digit()) => {
            return parse(&mods, &s.to_lowercase())
        }
        _ => return None,
    };
    parse(&mods, key)
}

fn parse(mods: &[&str], key: &str) -> Option<Chord> {
    let mut parts: Vec<&str> = mods.to_vec();
    parts.push(key);
    Chord::parse(&parts.join("+")).ok()
}

fn bound_chord(p: &Preset, id: &str) -> Option<Chord> {
    match p.actions.get(&ActionId::new(id)) {
        Some(Binding::Keys { chord, .. }) => Some(*chord),
        _ => None,
    }
}

fn use_index(d: &Value) -> usize {
    d["use"].as_u64().unwrap_or(0) as usize
}

#[test]
fn decisions_refer_to_real_rows_and_actions() {
    let vocab = ActionVocab::bundled();
    let reaper_rows: HashMap<String, ()> = read("data/sources/reaper-7-86-main.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].to_string(), ()))
        .collect();
    let live_rows: HashMap<String, ()> = read("data/sources/live-12-mac.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["key"].as_str().unwrap().to_string(), ()))
        .collect();
    for (daw, rows) in [("reaper", &reaper_rows), ("live", &live_rows)] {
        for (key, d) in decisions(daw) {
            assert!(rows.contains_key(&key), "{daw}: decision for unknown source row `{key}`");
            if let Some(reason) = d.get("excluded") {
                assert!(!reason.as_str().unwrap_or("").trim().is_empty(), "{daw}: `{key}` excluded without a reason");
            } else {
                let mut ids = vec![d["action"].as_str().unwrap_or_else(|| panic!("{daw}: `{key}` has neither action nor excluded"))];
                ids.extend(d["also"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()));
                for id in ids {
                    assert!(vocab.contains(&ActionId::new(id)), "{daw}: `{key}` names unknown action {id}");
                }
            }
        }
    }
}

#[test]
fn decided_reaper_keys_match_the_preset() {
    let (_, reaper) = presets();
    let rows: HashMap<String, Value> = read("data/sources/reaper-7-86-main.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].to_string(), r.clone()))
        .collect();
    for (key, d) in decisions("reaper") {
        let Some(action) = d["action"].as_str() else { continue };
        let parsed: Vec<Chord> =
            rows[&key]["shortcuts"].as_array().unwrap().iter().filter_map(|s| reaper_chord(s.as_str().unwrap())).collect();
        let want = parsed.get(use_index(&d)).unwrap_or_else(|| panic!("reaper `{key}` ({action}): no usable shortcut at index {}", use_index(&d)));
        assert_eq!(bound_chord(&reaper, action), Some(*want), "reaper preset key for {action} (command {key})");
    }
}

#[test]
fn decided_live_keys_match_the_preset() {
    let (live, _) = presets();
    let rows: HashMap<String, Value> = read("data/sources/live-12-mac.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["key"].as_str().unwrap().to_string(), r.clone()))
        .collect();
    for (key, d) in decisions("live") {
        let Some(action) = d["action"].as_str() else { continue };
        if d["alias"] == true {
            continue; // same function as another row in a different view; its key is not the binding
        }
        let chords: Vec<Chord> =
            rows[&key]["chords"].as_array().unwrap().iter().map(|c| Chord::parse(c.as_str().unwrap()).unwrap()).collect();
        let also: Vec<&str> = d["also"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()).collect();
        if also.is_empty() {
            let want = chords.get(use_index(&d)).unwrap_or_else(|| panic!("live `{key}` ({action}): no chord at index {}", use_index(&d)));
            assert_eq!(bound_chord(&live, action), Some(*want), "live preset key for {action} (row {key})");
        } else {
            // A pair row: chords in manual order map to `action`, then each `also`.
            let ids: Vec<&str> = std::iter::once(action).chain(also.iter().copied()).collect();
            assert_eq!(ids.len(), chords.len().min(ids.len()), "live `{key}`: more actions than chords");
            for (id, chord) in ids.iter().zip(&chords) {
                assert_eq!(bound_chord(&live, id), Some(*chord), "live preset key for {id} (row {key})");
            }
        }
    }
}

#[test]
fn reaper_command_ids_exist() {
    let ids: std::collections::HashSet<u64> = read("data/sources/reaper-7-86-main.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_u64().unwrap())
        .collect();
    for (key, d) in decisions("live") {
        if let Some(id) = d.get("reaper_command") {
            assert!(ids.contains(&id.as_u64().unwrap()), "live `{key}`: unknown Reaper command {id}");
        }
    }
}

#[test]
fn no_two_actions_share_a_chord_and_context() {
    // `Profile::build` rejects two actions on the same (chord, context), so a complete preset must not have any.
    let (live, reaper) = presets();
    let logic = logic_preset();
    let extra: Vec<(String, Preset)> = registry().iter().map(|d| (d["id"].as_str().unwrap().to_string(), registry_preset(d))).collect();
    let mut all: Vec<(&str, &Preset)> = vec![("ableton-live", &live), ("reaper", &reaper), ("logic-pro", &logic)];
    all.extend(extra.iter().map(|(n, p)| (n.as_str(), p)));
    for (name, p) in all {
        let mut seen: HashMap<(Chord, Option<String>), &ActionId> = HashMap::new();
        for (id, b) in &p.actions {
            if let Binding::Keys { chord, context } = b {
                if let Some(other) = seen.insert((*chord, context.clone()), id) {
                    panic!("{name}: {other} and {id} both use {chord} in context {context:?}");
                }
            }
        }
    }
}

#[test]
fn typing_keys_are_never_mapped() {
    // The Computer MIDI Keyboard section uses plain letters to play notes. Mapping them would hijack typing
    // in other DAWs. Rows there with a modifier (for example Cmd+M) are ordinary shortcuts and may be mapped.
    let rows: HashMap<String, Value> = read("data/sources/live-12-mac.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["key"].as_str().unwrap().to_string(), r.clone()))
        .collect();
    for (key, d) in decisions("live") {
        if !key.contains("Computer MIDI Keyboard") || d.get("action").is_none() {
            continue;
        }
        for c in rows[&key]["chords"].as_array().unwrap() {
            let chord = Chord::parse(c.as_str().unwrap()).unwrap();
            assert!(chord.mods != mapper_core::chord::Mods::NONE, "`{key}` maps a plain typing key ({c})");
        }
    }
}

#[test]
fn every_reaper_default_row_is_decided() {
    let decided = decisions("reaper");
    let missing: Vec<String> = read("data/sources/reaper-7-86-main.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| !r["shortcuts"].as_array().unwrap().is_empty())
        .map(|r| r["id"].to_string())
        .filter(|id| !decided.contains_key(id))
        .collect();
    assert!(missing.is_empty(), "undecided Reaper rows with a default shortcut: {missing:?}");
}

#[test]
fn every_reaper_key_action_has_a_command_id_that_exists() {
    let (_, reaper) = presets();
    let table = read("data/export/reaper_actions.json");
    let table = table["actions"].as_object().unwrap();
    let ids: std::collections::HashSet<u64> = read("data/sources/reaper-7-86-main.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_u64().unwrap())
        .collect();
    for (id, b) in &reaper.actions {
        if matches!(b, Binding::Keys { .. }) {
            assert!(table.contains_key(&id.0), "no Reaper command id for {id}");
        }
    }
    for (action, cmd) in table {
        assert!(ids.contains(&cmd.as_u64().unwrap()), "{action}: command {cmd} is not in the Reaper source");
    }
}

#[test]
fn every_live_row_is_decided() {
    let decided = decisions("live");
    let missing: Vec<String> = read("data/sources/live-12-mac.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["key"].as_str().unwrap().to_string())
        .filter(|k| !decided.contains_key(k))
        .collect();
    assert!(missing.is_empty(), "undecided Live rows: {missing:?}");
}

#[test]
fn live_commands_are_in_the_export_table() {
    let table = read("data/export/reaper_actions.json");
    let table = table["actions"].as_object().unwrap();
    for (key, d) in decisions("live") {
        if let (Some(action), Some(cmd)) = (d["action"].as_str(), d.get("reaper_command")) {
            assert_eq!(table.get(action), Some(cmd), "live `{key}`: export table entry for {action}");
        }
    }
}

#[test]
fn logic_decisions_refer_to_real_rows_and_actions() {
    let vocab = ActionVocab::bundled();
    let rows = rows_by_key("data/sources/logic-pro-mac.json");
    for (key, d) in decisions("logic") {
        assert!(rows.contains_key(&key), "logic: decision for unknown source row `{key}`");
        if let Some(reason) = d.get("excluded") {
            assert!(!reason.as_str().unwrap_or("").trim().is_empty(), "logic: `{key}` excluded without a reason");
        } else {
            let mut ids = vec![d["action"].as_str().unwrap_or_else(|| panic!("logic: `{key}` has neither action nor excluded"))];
            ids.extend(d["also"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()));
            for id in ids {
                assert!(vocab.contains(&ActionId::new(id)), "logic: `{key}` names unknown action {id}");
            }
        }
        if let Some(cmd) = d.get("reaper_command") {
            let ids: std::collections::HashSet<u64> = read("data/sources/reaper-7-86-main.json")["rows"]
                .as_array().unwrap().iter().map(|r| r["id"].as_u64().unwrap()).collect();
            assert!(ids.contains(&cmd.as_u64().unwrap()), "logic `{key}`: unknown Reaper command {cmd}");
        }
    }
}

#[test]
fn decided_logic_keys_match_the_preset() {
    let logic = logic_preset();
    let rows = rows_by_key("data/sources/logic-pro-mac.json");
    for (key, d) in decisions("logic") {
        let Some(action) = d["action"].as_str() else { continue };
        if d["alias"] == true {
            continue;
        }
        let chords: Vec<Chord> = rows[&key]["chords"].as_array().unwrap().iter().map(|c| Chord::parse(c.as_str().unwrap()).unwrap()).collect();
        let also: Vec<&str> = d["also"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()).collect();
        let ids: Vec<&str> = std::iter::once(action).chain(also.iter().copied()).collect();
        for (i, id) in ids.iter().enumerate() {
            let want = if ids.len() == 1 { chords.get(use_index(&d)) } else { chords.get(i) };
            let want = want.unwrap_or_else(|| panic!("logic `{key}` ({id}): no chord to bind"));
            assert_eq!(bound_chord(&logic, id), Some(*want), "logic preset key for {id} (row {key})");
            if let Some(ctx) = d["context"].as_str() {
                assert!(matches!(logic.actions.get(&ActionId::new(id)), Some(Binding::Keys { context: Some(c), .. }) if c == ctx),
                    "logic: {id} should be scoped to {ctx}");
            }
        }
    }
}

#[test]
fn logic_keypad_and_typing_rows_are_never_mapped() {
    let rows = rows_by_key("data/sources/logic-pro-mac.json");
    for (key, d) in decisions("logic") {
        if d.get("action").is_none() {
            continue;
        }
        let kind = rows[&key]["kind"].as_str().unwrap();
        assert!(kind == "keys", "logic `{key}` maps a `{kind}` row");
        let page = rows[&key]["page"].as_str().unwrap();
        if page.contains("Step Input Keyboard") || page.contains("Caps Lock") {
            for c in rows[&key]["chords"].as_array().unwrap() {
                let chord = Chord::parse(c.as_str().unwrap()).unwrap();
                assert!(chord.mods != mapper_core::chord::Mods::NONE, "`{key}` maps a plain typing key ({c})");
            }
        }
    }
}

#[test]
fn every_logic_row_is_decided() {
    let decided = decisions("logic");
    let missing: Vec<String> = read("data/sources/logic-pro-mac.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["kind"] == "keys")
        .map(|r| r["key"].as_str().unwrap().to_string())
        .filter(|k| !decided.contains_key(k))
        .collect();
    assert!(missing.is_empty(), "{} undecided Logic rows with a key, first: {:?}", missing.len(), &missing[..missing.len().min(8)]);
}

// ---- DAWs listed in data/coverage/daws.json (generated like Logic, with one set of tests for all of them) ----

fn registry() -> Vec<Value> {
    read("data/coverage/daws.json")["daws"].as_array().expect("daws list").clone()
}

fn registry_decisions(daw: &Value) -> BTreeMap<String, Value> {
    read(daw["decisions"].as_str().unwrap())["decisions"]
        .as_object()
        .expect("decisions object")
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn registry_preset(daw: &Value) -> Preset {
    let path = format!("{}/../../{}", env!("CARGO_MANIFEST_DIR"), daw["preset"].as_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Preset::load(&json, &ActionVocab::bundled()).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn registry_daws_are_complete_presets_named_by_the_registry() {
    let vocab = ActionVocab::bundled();
    for daw in registry() {
        let id = daw["id"].as_str().unwrap();
        let p = registry_preset(&daw);
        assert_eq!(p.daw, id);
        assert_eq!(p.platform, daw["platform"].as_str().unwrap());
        assert_eq!(p.version, daw["version"].as_str().unwrap());
        assert_eq!(p.shift_fallback, daw["shift_fallback"].as_bool().unwrap_or(true), "{id}: shift_fallback differs from the registry");
        for def in vocab.all() {
            assert!(p.actions.contains_key(&def.id), "{id} is missing {}", def.id);
        }
    }
}

#[test]
fn registry_decisions_refer_to_real_rows_and_actions() {
    let vocab = ActionVocab::bundled();
    for daw in registry() {
        let id = daw["id"].as_str().unwrap();
        let rows = rows_by_key(daw["source"].as_str().unwrap());
        for (key, d) in registry_decisions(&daw) {
            assert!(rows.contains_key(&key), "{id}: decision for unknown source row `{key}`");
            if let Some(reason) = d.get("excluded") {
                assert!(!reason.as_str().unwrap_or("").trim().is_empty(), "{id}: `{key}` excluded without a reason");
            } else {
                let mut ids = vec![d["action"].as_str().unwrap_or_else(|| panic!("{id}: `{key}` has neither action nor excluded"))];
                ids.extend(d["also"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()));
                for a in ids {
                    assert!(vocab.contains(&ActionId::new(a)), "{id}: `{key}` names unknown action {a}");
                }
            }
        }
    }
}

#[test]
fn decided_registry_keys_match_the_presets() {
    for daw in registry() {
        let id = daw["id"].as_str().unwrap();
        let preset = registry_preset(&daw);
        let rows = rows_by_key(daw["source"].as_str().unwrap());
        for (key, d) in registry_decisions(&daw) {
            let Some(action) = d["action"].as_str() else { continue };
            if d["alias"] == true {
                continue;
            }
            let chords: Vec<Chord> = rows[&key]["chords"].as_array().unwrap().iter().map(|c| Chord::parse(c.as_str().unwrap()).unwrap()).collect();
            let also: Vec<&str> = d["also"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()).collect();
            let ids: Vec<&str> = std::iter::once(action).chain(also.iter().copied()).collect();
            for (i, a) in ids.iter().enumerate() {
                let want = if ids.len() == 1 { chords.get(use_index(&d)) } else { chords.get(i) };
                let want = want.unwrap_or_else(|| panic!("{id} `{key}` ({a}): no chord to bind"));
                assert_eq!(bound_chord(&preset, a), Some(*want), "{id} preset key for {a} (row {key})");
                if let Some(ctx) = d["context"].as_str() {
                    assert!(matches!(preset.actions.get(&ActionId::new(a)), Some(Binding::Keys { context: Some(c), .. }) if c == ctx),
                        "{id}: {a} should be scoped to {ctx}");
                }
            }
        }
    }
}

#[test]
fn registry_rows_that_are_not_key_presses_are_never_mapped() {
    for daw in registry() {
        let id = daw["id"].as_str().unwrap();
        let rows = rows_by_key(daw["source"].as_str().unwrap());
        for (key, d) in registry_decisions(&daw) {
            if d.get("action").is_some() {
                let kind = rows[&key]["kind"].as_str().unwrap();
                assert!(kind == "keys", "{id} `{key}` maps a `{kind}` row");
            }
        }
    }
}

#[test]
fn every_registry_row_that_needs_a_decision_has_one() {
    for daw in registry() {
        let id = daw["id"].as_str().unwrap();
        let kinds: Vec<&str> = daw["decide_kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
        let decided = registry_decisions(&daw);
        let missing: Vec<String> = read(daw["source"].as_str().unwrap())["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| kinds.contains(&r["kind"].as_str().unwrap()))
            .map(|r| r["key"].as_str().unwrap().to_string())
            .filter(|k| !decided.contains_key(k))
            .collect();
        assert!(missing.is_empty(), "{id}: {} undecided rows, first: {:?}", missing.len(), &missing[..missing.len().min(8)]);
    }
}

#[test]
fn renamed_actions_point_from_unused_names_to_real_actions() {
    let vocab = ActionVocab::bundled();
    let doc = read("data/renamed_actions.json");
    for (old, r) in doc["renamed"].as_object().unwrap() {
        assert!(!vocab.contains(&ActionId::new(old)), "{old} is still an action");
        let targets = std::iter::once(&r["to"]).chain(r["to_for_base"].as_object().into_iter().flat_map(|m| m.values()));
        for to in targets {
            assert!(vocab.contains(&ActionId::new(to.as_str().unwrap())), "{old} -> unknown action {to}");
        }
    }
}

#[test]
fn extra_reaper_commands_are_in_the_export_table() {
    let table = read("data/export/reaper_actions.json");
    for (action, cmd) in read("data/coverage/reaper_extra_commands.json")["commands"].as_object().unwrap() {
        assert_eq!(&table["actions"][action], cmd, "{action}");
    }
}
