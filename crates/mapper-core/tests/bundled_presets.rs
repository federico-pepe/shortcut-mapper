use mapper_core::actions::ActionVocab;
use mapper_core::preset::Preset;
use mapper_core::usermap::{Profile, UserMap};

const PRESETS: [(&str, &str); 9] = [
    ("reaper", include_str!("../../../data/presets/reaper/macos.json")),
    ("ableton-live", include_str!("../../../data/presets/ableton-live/macos.json")),
    ("logic-pro", include_str!("../../../data/presets/logic-pro/macos.json")),
    ("pro-tools", include_str!("../../../data/presets/pro-tools/macos.json")),
    ("cubase", include_str!("../../../data/presets/cubase/macos.json")),
    ("studio-pro", include_str!("../../../data/presets/studio-pro/macos.json")),
    ("fl-studio", include_str!("../../../data/presets/fl-studio/macos.json")),
    ("bitwig", include_str!("../../../data/presets/bitwig/macos.json")),
    ("reason", include_str!("../../../data/presets/reason/macos.json")),
];

#[test]
fn bundled_presets_load_and_cover_vocab() {
    let vocab = ActionVocab::bundled();
    for (daw, json) in PRESETS {
        let p = Preset::load(json, &vocab).unwrap_or_else(|e| panic!("{daw}: {e}"));
        assert_eq!(p.daw, daw);
        assert_eq!(p.platform, "macos");
        for def in vocab.all() {
            assert!(p.actions.contains_key(&def.id), "{daw} is missing {}", def.id);
        }
    }
}

#[test]
fn every_bundled_preset_works_as_a_user_base_without_conflicts() {
    let vocab = ActionVocab::bundled();
    let presets: Vec<Preset> = PRESETS.iter().map(|(_, j)| Preset::load(j, &vocab).unwrap()).collect();
    for base in &presets {
        let um = UserMap::load(&format!(r#"{{"name":"x","base":"{}"}}"#, base.daw), &vocab).unwrap();
        for target in &presets {
            Profile::build(&um, base, target.clone(), &vocab)
                .unwrap_or_else(|e| panic!("{} -> {}: {e}", base.daw, target.daw));
        }
    }
}

/// Every preset file lives at `data/presets/<daw>/<platform>.json`, and the path says what the file holds.
/// See `docs/superpowers/specs/2026-12-22-platform-presets-design.md`.
#[test]
fn preset_files_are_named_by_daw_and_platform() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/presets");
    let mut seen = 0;
    for daw_dir in std::fs::read_dir(&root).unwrap() {
        let daw_dir = daw_dir.unwrap().path();
        assert!(daw_dir.is_dir(), "{} is not a folder", daw_dir.display());
        for file in std::fs::read_dir(&daw_dir).unwrap() {
            let file = file.unwrap().path();
            assert_eq!(file.extension().and_then(|e| e.to_str()), Some("json"), "{}", file.display());
            let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            let folder = daw_dir.file_name().unwrap().to_str().unwrap();
            let platform = file.file_stem().unwrap().to_str().unwrap();
            assert_eq!(value["daw"], folder, "{}: `daw` must equal the folder name", file.display());
            assert_eq!(value["platform"], platform, "{}: `platform` must equal the file name", file.display());
            seen += 1;
        }
    }
    assert!(seen >= 3, "found only {seen} preset files");
}
