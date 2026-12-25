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

#[test]
fn cubase_source_is_well_formed() {
    let s = load("cubase-16-mac.json");
    let rows = s["rows"].as_array().unwrap();
    assert!(rows.len() >= 240, "{} rows", rows.len());
    let mut keys = std::collections::HashSet::new();
    for r in rows {
        let key = r["key"].as_str().unwrap();
        assert!(keys.insert(key), "duplicate {key}");
        assert!(!r["mac_text"].as_str().unwrap().is_empty(), "{key} has no key text");
        let chords = r["chords"].as_array().unwrap();
        assert_eq!(r["kind"] == "keys", !chords.is_empty(), "{key}");
        for c in chords {
            assert!(Chord::parse(c.as_str().unwrap()).is_ok(), "{key}: {c}");
        }
    }
    let row = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}"));
    // The manual has 25 categories: a lost page would lose some.
    let pages: std::collections::HashSet<_> = rows.iter().map(|r| r["page"].as_str().unwrap()).collect();
    assert_eq!(pages.len(), 25, "{pages:?}");
    assert_eq!(row("Transport|Start/Stop")["chords"], serde_json::json!(["space"]));
    assert_eq!(row("Edit|Undo")["chords"], serde_json::json!(["cmd+z"]));
    assert_eq!(row("Edit|Primary Parameter: Decrease")["chords"], serde_json::json!(["cmd+shift+down"]));
    assert_eq!(row("Window Zones|Show/Hide Lower Zone")["chords"], serde_json::json!(["cmd+alt+e", "cmd+alt+b"]));
    assert_eq!(row("Transport|Enter Right Locator")["chords"], serde_json::json!(["shift+r"]));
    assert_eq!(row("Transport|Exchange Time Formats")["chords"], serde_json::json!(["period"]));
    assert_eq!(row("Transport|Record")["chords"], serde_json::json!(["nummultiply"]));
    assert_eq!(row("Transport|Set Marker 3")["chords"], serde_json::json!(["cmd+3", "cmd+num3"]), "the main key first");
    assert_eq!(row("Workspaces|Workspace 9")["chords"], serde_json::json!(["alt+num9"]));
    assert_eq!(row("Transport|Start")["chords"], serde_json::json!(["numenter"]), "Cubase writes Return for the main key and Enter for the keypad");
}

#[test]
fn studio_pro_source_is_well_formed() {
    let rows = well_formed_rows("studio-pro-8-mac.json", 170);
    let chords = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}"))["chords"].clone();
    // The sheet has 17 sections: a lost column would lose some.
    assert_eq!(rows.iter().map(|r| r["page"].as_str().unwrap()).collect::<std::collections::HashSet<_>>().len(), 17);
    assert_eq!(chords("Transport|Toggle Start"), serde_json::json!(["space"]));
    assert_eq!(chords("Edit|Undo"), serde_json::json!(["cmd+z"]), "Ctrl on the sheet is Command on a Mac");
    assert_eq!(chords("Edit|Nudge Bar Back"), serde_json::json!(["cmd+alt+left"]), "the arrows are pictures in the PDF");
    assert_eq!(chords("File|Save New Version"), serde_json::json!(["cmd+alt+shift+s"]));
    assert_eq!(chords("Marker|Insert"), serde_json::json!(["y"]), "a Mac has no Insert key: the manual says Y");
    assert_eq!(chords("Zoom|Zoom to Selection Horizontally"), serde_json::json!(["alt+s"]), "the last row of the sheet");
}

#[test]
fn fl_studio_source_is_well_formed() {
    let rows = well_formed_rows("fl-studio-mac.json", 400);
    let row = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}")).clone();
    assert_eq!(rows.iter().map(|r| r["page"].as_str().unwrap()).collect::<std::collections::HashSet<_>>().len(), 12);
    assert_eq!(row("Record/Playback/Transport|Start/Stop Playback")["chords"], serde_json::json!(["space"]));
    assert_eq!(row("Playlist|Duplicate selection to the right")["chords"], serde_json::json!(["cmd+b"]));
    assert_eq!(row("Pattern Selector (Numpad)|Next pattern")["chords"], serde_json::json!(["numplus"]));
    assert_eq!(row("Playlist|Change the selected track (down-arrow)")["chords"], serde_json::json!(["cmd+down"]), "one row per key");
    assert_eq!(row("Playlist|Zoom at the mouse cursor position")["kind"], "mouse");
}

#[test]
fn bitwig_source_is_well_formed() {
    let rows = well_formed_rows("bitwig-6-mac.json", 280);
    let row = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}")).clone();
    assert_eq!(row("File|Quit")["chords"], serde_json::json!(["cmd+q", "alt+f4"]));
    assert_eq!(row("General|Larger Beat Grid")["chords"], serde_json::json!(["period"]));
    assert_eq!(row("General|Larger Beat Grid Subdivision")["chords"], serde_json::json!(["alt+comma"]), "the other way round, as in the app");
    assert_eq!(row("Browser|Toggle Show Favorites")["kind"], "other", "no key name for *");
}

#[test]
fn reason_source_is_well_formed() {
    let rows = well_formed_rows("reason-14-mac.json", 240);
    let row = |key: &str| rows.iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no row {key}")).clone();
    assert_eq!(row("General|Import Audio File")["chords"], serde_json::json!(["cmd+alt+i"]), "the Mac keys, not Shift+Ctrl+I");
    assert_eq!(row("Sequencer|Move Loop range one bar to the left")["chords"], serde_json::json!(["alt+shift+up"]));
    assert_eq!(row("Transport|Record")["chords"], serde_json::json!(["cmd+enter", "nummultiply"]));
    assert_eq!(row("Sequencer Audio Edit Mode|Select Speaker tool")["chords"], serde_json::json!(["i"]));
    assert_eq!(row("General|Exit (Windows only)")["kind"], "windows");
}

/// What every source table made by a `make_source.py` must hold: unique rows with a key text and chords that parse.
fn well_formed_rows(file: &str, at_least: usize) -> Vec<serde_json::Value> {
    let rows = load(file)["rows"].as_array().unwrap().clone();
    assert!(rows.len() >= at_least, "{} rows", rows.len());
    let mut keys = std::collections::HashSet::new();
    for r in &rows {
        let key = r["key"].as_str().unwrap();
        assert!(keys.insert(key.to_string()), "duplicate {key}");
        assert!(!r["mac_text"].as_str().unwrap().is_empty(), "{key} has no key text");
        let chords = r["chords"].as_array().unwrap();
        assert_eq!(r["kind"] == "keys", !chords.is_empty(), "{key}");
        for c in chords {
            assert!(Chord::parse(c.as_str().unwrap()).is_ok(), "{key}: {c}");
        }
    }
    rows
}
