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
