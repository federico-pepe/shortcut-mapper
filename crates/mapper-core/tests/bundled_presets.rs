use mapper_core::actions::ActionVocab;
use mapper_core::preset::Preset;
use mapper_core::usermap::{Profile, UserMap};

const PRESETS: [(&str, &str); 3] = [
    ("reaper", include_str!("../../../data/presets/reaper/macos.json")),
    ("ableton-live", include_str!("../../../data/presets/ableton-live/macos.json")),
    ("logic-pro", include_str!("../../../data/presets/logic-pro/macos.json")),
];

#[test]
fn bundled_presets_load_and_cover_vocab() {
    let vocab = ActionVocab::bundled();
    for (daw, json) in PRESETS {
        let p = Preset::load(json, &vocab).unwrap_or_else(|e| panic!("{daw}: {e}"));
        assert_eq!(p.daw, daw);
        assert_eq!(p.platform, "macos");
        // Live and Reaper must list every action. Logic is a partial preset: an action it does not
        // list resolves to `Unavailable`.
        if daw != "logic-pro" {
            for def in vocab.all() {
                assert!(p.actions.contains_key(&def.id), "{daw} is missing {}", def.id);
            }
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
