use mapper_core::chord::Chord;
use serde_json::Value;

fn load(name: &str) -> Value {
    let path = format!("{}/../../data/sources/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn sources_are_well_formed() {
    let reaper = load("reaper-7-86-main.json");
    let rows = reaper["rows"].as_array().expect("reaper rows");
    assert!(rows.len() >= 4000, "reaper rows: {}", rows.len());
    let mut ids = std::collections::HashSet::new();
    for r in rows {
        assert!(ids.insert(r["id"].as_u64().expect("numeric id")), "duplicate reaper id {}", r["id"]);
    }
    let split = rows.iter().find(|r| r["id"] == 40012).expect("40012");
    assert!(split["name"].as_str().unwrap().contains("Split items at edit or play cursor"));
    assert_eq!(split["shortcuts"][0], "S");

    let live = load("live-12-mac.json");
    let rows = live["rows"].as_array().expect("live rows");
    assert!(rows.len() >= 280, "live rows: {}", rows.len());
    let mut keys = std::collections::HashSet::new();
    for r in rows {
        let key = r["key"].as_str().unwrap();
        assert!(keys.insert(key.to_string()), "duplicate live key {key}");
        if r["kind"] == "keys" {
            let chords = r["chords"].as_array().unwrap();
            assert!(!chords.is_empty(), "{key}: kind keys without chords");
            for c in chords {
                Chord::parse(c.as_str().unwrap()).unwrap_or_else(|e| panic!("{key}: bad chord {c}: {e}"));
            }
        }
    }
    let toggle = rows.iter().find(|r| r["function"] == "Toggle Session/Arrangement View").expect("toggle row");
    assert!(toggle["key"].as_str().unwrap().starts_with("43.1 "));
    assert_eq!(toggle["chords"], serde_json::json!(["tab"]));
}

#[test]
fn logic_source_is_well_formed() {
    let logic = load("logic-pro-mac.json");
    let rows = logic["rows"].as_array().expect("logic rows");
    assert!(rows.len() >= 800, "logic rows: {}", rows.len());
    let mut keys = std::collections::HashSet::new();
    for r in rows {
        let key = r["key"].as_str().unwrap();
        assert!(keys.insert(key.to_string()), "duplicate logic key {key}");
        let chords = r["chords"].as_array().unwrap();
        match r["kind"].as_str().unwrap() {
            "keys" => {
                assert!(!chords.is_empty(), "{key}: kind keys without chords");
                for c in chords {
                    Chord::parse(c.as_str().unwrap()).unwrap_or_else(|e| panic!("{key}: bad chord {c}: {e}"));
                }
            }
            "keypad" => {
                assert!(chords.is_empty(), "{key}: keypad row with chords");
                assert!(r["mac_text"].as_str().unwrap().contains('𝍖') || r["mac_text"].as_str().unwrap().contains('⌅'));
            }
            _ => assert!(chords.is_empty(), "{key}: non-key row with chords"),
        }
    }
    let chords_of = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}"))["chords"].clone();
    assert_eq!(chords_of("Global Commands|Play or Stop"), serde_json::json!(["space"]));
    assert_eq!(chords_of("Global Commands|Record"), serde_json::json!(["r"]));
    assert_eq!(
        chords_of("Global Commands|Discard Recording and Return to Last Play Position"),
        serde_json::json!(["cmd+period"])
    );
    assert_eq!(chords_of("Global Commands|Go to Beginning"), serde_json::json!(["enter"]));
    let stop = rows.iter().find(|r| r["key"] == "Global Commands|Stop").unwrap();
    assert_eq!(stop["kind"], "keypad");
}

#[test]
fn pro_tools_source_is_well_formed() {
    let src = load("pro-tools-2025.6-mac.json");
    let rows = src["rows"].as_array().expect("pro tools rows");
    assert!(rows.len() >= 300, "pro tools rows: {}", rows.len());
    let mut keys = std::collections::HashSet::new();
    for r in rows {
        let key = r["key"].as_str().unwrap();
        assert!(keys.insert(key.to_string()), "duplicate pro tools key {key}");
        assert!(r["page"].as_u64().is_some(), "{key}: no page");
        assert!(r["windows_text"].is_string(), "{key}: no windows_text");
        let chords = r["chords"].as_array().unwrap();
        match r["kind"].as_str().unwrap() {
            "keys" => {
                assert!(!chords.is_empty(), "{key}: kind keys without chords");
                for c in chords {
                    Chord::parse(c.as_str().unwrap()).unwrap_or_else(|e| panic!("{key}: bad chord {c}: {e}"));
                }
            }
            _ => assert!(chords.is_empty(), "{key}: non-key row with chords"),
        }
    }
    let row = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}")).clone();
    assert_eq!(row("Playback|Start/stop playback")["chords"], serde_json::json!(["space"]));
    assert_eq!(
        row("Recording|Stop record and discard recording take (not undoable)")["chords"],
        serde_json::json!(["cmd+period"])
    );
    // A key and a mouse alternative in one cell: only the key is kept.
    assert_eq!(row("Playback|Loop playback toggle")["chords"], serde_json::json!(["cmd+shift+l"]));
    // Two key alternatives keep the guide's order.
    assert_eq!(
        row("Playback|Enable/disable online playback")["chords"],
        serde_json::json!(["cmd+j", "alt+space"])
    );
    assert_eq!(row("Playback|Solo-safe track")["kind"], "mouse");
    // The star marks a key that macOS also uses.
    assert_eq!(row("Recording|Enable/disable online record")["system_conflict"], true);
}
