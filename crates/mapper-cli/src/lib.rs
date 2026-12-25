//! Loading, validation and wiring shared by the CLI commands and the tray app.

pub mod activity;
pub mod app;
pub mod catalogue;
pub mod edit;
pub mod launch;
pub mod presets;
pub mod setup;
pub mod update;
pub mod webkey;

use anyhow::{anyhow, bail, Context, Result};
use mapper_core::actions::ActionVocab;
use mapper_core::preset::{Preset, NONE_BASE};
use mapper_core::resolver::Resolver;
use mapper_core::usermap::{Profile, UserMap};
use mapper_core::actions::ActionId;
use mapper_core::chord::Chord;
use mapper_core::export::reaper::ReaperCommands;
use mapper_core::reaper_keymap::{local_keys, overlay_gaps, parse_keymap};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub const PLATFORM: &str = if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(target_os = "windows") {
    "windows"
} else {
    "linux"
};

const BUNDLED_PRESETS: [&str; 9] = [
    include_str!("../../../data/presets/ableton-live/macos.json"),
    include_str!("../../../data/presets/cubase/macos.json"),
    include_str!("../../../data/presets/studio-pro/macos.json"),
    include_str!("../../../data/presets/fl-studio/macos.json"),
    include_str!("../../../data/presets/bitwig/macos.json"),
    include_str!("../../../data/presets/logic-pro/macos.json"),
    include_str!("../../../data/presets/pro-tools/macos.json"),
    include_str!("../../../data/presets/reaper/macos.json"),
    include_str!("../../../data/presets/reason/macos.json"),
];

/// Where config lives; `SHORTCUT_MAPPER_HOME` overrides it (used by tests).
pub fn config_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("SHORTCUT_MAPPER_HOME") {
        return PathBuf::from(d);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/shortcut-mapper")
    } else {
        home.join(".config/shortcut-mapper")
    }
}

pub fn pause_file() -> PathBuf {
    config_dir().join("paused")
}

/// Built-in presets for this platform, overridden by `<dir>/<name>/<platform>.json` files.
pub fn load_presets(dir: Option<&Path>, vocab: &ActionVocab) -> Result<Vec<Preset>> {
    let mut presets: Vec<Preset> = Vec::new();
    for json in BUNDLED_PRESETS {
        let p = Preset::load(json, vocab).context("bundled preset is invalid")?;
        if p.platform == PLATFORM {
            presets.push(p);
        }
    }
    if let Some(dir) = dir {
        let entries = std::fs::read_dir(dir).with_context(|| format!("cannot read presets dir {}", dir.display()))?;
        for entry in entries.flatten() {
            let file = entry.path().join(format!("{PLATFORM}.json"));
            if !file.is_file() {
                continue;
            }
            let json = std::fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
            let p = Preset::load(&json, vocab).with_context(|| format!("invalid preset {}", file.display()))?;
            presets.retain(|existing| existing.daw != p.daw);
            presets.push(p);
        }
    }
    Ok(presets)
}

/// The preset a user map starts from; `none` is the empty base.
fn find_base(name: &str, presets: &[Preset]) -> Result<Preset> {
    if name == NONE_BASE {
        return Ok(Preset::none());
    }
    presets.iter().find(|p| p.daw == name).cloned().ok_or_else(|| {
        let mut names: Vec<&str> = presets.iter().map(|p| p.daw.as_str()).collect();
        names.sort();
        anyhow!("user map base `{}` is not a known preset; available: none, {}", name, names.join(", "))
    })
}

pub struct Loaded {
    pub name: String,
    pub resolver: Resolver,
    pub app_to_daw: HashMap<String, String>,
    /// DAWs whose preset turns the Shift fallback off (see `Preset::shift_fallback`).
    pub no_shift_fallback: std::collections::HashSet<String>,
}

/// Keys the tester bound in a DAW themselves, per DAW id: they fill gaps in that DAW's output.
pub type LocalKeys = HashMap<String, BTreeMap<ActionId, Chord>>;

/// Where Reaper keeps the tester's keymap. `SHORTCUT_MAPPER_REAPER_KB` overrides it; with
/// `SHORTCUT_MAPPER_HOME` set (tests) there is none, so a test never reads a real Reaper setup.
pub fn reaper_keymap_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("SHORTCUT_MAPPER_REAPER_KB") {
        return Some(PathBuf::from(p));
    }
    if std::env::var_os("SHORTCUT_MAPPER_HOME").is_some() {
        return None;
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    if cfg!(target_os = "macos") {
        Some(home.join("Library/Application Support/REAPER/reaper-kb.ini"))
    } else {
        Some(home.join(".config/REAPER/reaper-kb.ini"))
    }
}

/// Read the tester's own keys. A missing, unreadable, oversized or garbled file gives no keys; its text
/// is never kept or reported.
pub fn read_local_keys(reaper_kb: Option<&Path>) -> LocalKeys {
    const MAX_BYTES: u64 = 4_000_000;
    let mut out = LocalKeys::new();
    let Some(path) = reaper_kb else { return out };
    // One read, capped: a size check followed by a separate read could be fooled by a file that grows in between.
    let Ok(file) = std::fs::File::open(path) else { return out };
    let mut bytes = Vec::new();
    if std::io::Read::read_to_end(&mut std::io::Read::take(file, MAX_BYTES + 1), &mut bytes).is_err()
        || bytes.len() as u64 > MAX_BYTES
    {
        return out;
    }
    let keys = local_keys(&ReaperCommands::bundled(), &parse_keymap(&String::from_utf8_lossy(&bytes)));
    if !keys.is_empty() {
        out.insert("reaper".to_string(), keys);
    }
    out
}

/// The user map's name and one profile per DAW preset (the mapping for each DAW being in front).
pub fn build_profiles(
    usermap_json: &str,
    presets: &[Preset],
    vocab: &ActionVocab,
    local: &LocalKeys,
) -> Result<(String, HashMap<String, Profile>)> {
    let um = UserMap::load(usermap_json, vocab).context("invalid user map")?;
    let base = find_base(&um.base, presets)?;
    let mut profiles = HashMap::new();
    for preset in presets {
        // The tester's own keys only fill the output side (the DAW in front), never the user's own keys,
        // so they can not create a conflict.
        let target = match local.get(&preset.daw) {
            Some(keys) => overlay_gaps(preset, keys).0,
            None => preset.clone(),
        };
        let profile = Profile::build(&um, &base, target, vocab)
            .with_context(|| format!("building the mapping for {}", preset.daw))?;
        profiles.insert(preset.daw.clone(), profile);
    }
    Ok((um.name, profiles))
}

pub fn load_all(usermap_path: &Path, presets_dir: Option<&Path>) -> Result<Loaded> {
    load_all_with(usermap_path, presets_dir, &read_local_keys(reaper_keymap_path().as_deref()))
}

/// `load_all` with the tester's own keys given (tests pass none, so they never read a real Reaper setup).
pub fn load_all_with(usermap_path: &Path, presets_dir: Option<&Path>, local: &LocalKeys) -> Result<Loaded> {
    let vocab = ActionVocab::bundled();
    let json = std::fs::read_to_string(usermap_path)
        .with_context(|| format!("cannot read user map {}", usermap_path.display()))?;
    let presets = load_presets(presets_dir, &vocab)?;
    let (name, profiles) =
        build_profiles(&json, &presets, &vocab, local).with_context(|| format!("user map {}", usermap_path.display()))?;
    Ok(Loaded {
        name,
        resolver: Resolver::new(profiles),
        app_to_daw: mapper_platform::engine::app_to_daw(&presets),
        no_shift_fallback: mapper_platform::engine::no_shift_fallback(&presets),
    })
}

/// Validate a preset, user map or vocabulary file; returns a one-line description.
pub fn validate_file(path: &Path) -> Result<String> {
    let json = std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&json).context("invalid JSON")?;
    let vocab = ActionVocab::bundled();
    if value.get("daw").is_some() {
        let p = Preset::load(&json, &vocab)?;
        Ok(format!("ok: preset {} {} ({}, {} actions)", p.daw, p.version, p.platform, p.actions.len()))
    } else if value.get("base").is_some() {
        let um = UserMap::load(&json, &vocab)?;
        Ok(format!("ok: user map `{}` based on {} ({} overrides)", um.name, um.base, um.overrides.len()))
    } else if value.get("actions").is_some() {
        let v = ActionVocab::load(&json)?;
        Ok(format!("ok: action vocabulary ({} actions)", v.all().count()))
    } else {
        bail!("not a preset (`daw`), user map (`base`) or action vocabulary (`actions`)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mapper_core::chord::Chord;
    use mapper_core::resolver::{Env, KeyInput, Outcome};

    #[test]
    fn every_generated_daw_is_bundled_and_found_by_its_app_ids() {
        let registry: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/coverage/daws.json")).unwrap();
        let presets = load_presets(None, &ActionVocab::bundled()).unwrap();
        let by_app = mapper_platform::engine::app_to_daw(&presets);
        for daw in registry["daws"].as_array().unwrap() {
            let id = daw["id"].as_str().unwrap();
            let p = presets.iter().find(|p| p.daw == id).unwrap_or_else(|| panic!("{id} is not compiled in"));
            for app in daw["app_ids"].as_array().unwrap() {
                assert_eq!(by_app.get(app.as_str().unwrap()).map(String::as_str), Some(id), "{app} should find {id}");
            }
            assert_eq!(p.app_ids.len(), daw["app_ids"].as_array().unwrap().len());
        }
    }

    #[test]
    fn some_daws_turn_the_shift_fallback_off() {
        let presets = load_presets(None, &ActionVocab::bundled()).unwrap();
        let off = mapper_platform::engine::no_shift_fallback(&presets);
        // Tested 2026-12-22 on the Italian layout: Pro Tools reads Cmd+Shift+0 as another shortcut. Cubase is not
        // tested, but it has other functions on Shift and a number (Shift+1 to 9 go to a marker).
        // Studio Pro is not tested either: it has a function on nearly every key, also with Shift.
        assert_eq!(off, std::collections::HashSet::from(["cubase", "pro-tools", "studio-pro", "fl-studio", "bitwig", "reason"].map(String::from)));
    }

    #[test]
    fn both_pro_tools_editions_find_the_pro_tools_preset() {
        let presets = load_presets(None, &ActionVocab::bundled()).unwrap();
        let by_app = mapper_platform::engine::app_to_daw(&presets);
        // Pro Tools First is checked on a real install. The full Pro Tools id is not (see the preset note).
        assert_eq!(by_app.get("com.avid.ProToolsFirst").map(String::as_str), Some("pro-tools"));
        assert_eq!(by_app.get("com.avid.ProTools").map(String::as_str), Some("pro-tools"));
    }

    #[test]
    fn an_oversized_keymap_gives_no_keys_and_a_normal_one_does() {
        let dir = std::env::temp_dir().join(format!("dsm-kb-size-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let line = "KEY 0 79 40364 0\n";
        let small = dir.join("small.ini");
        std::fs::write(&small, line).unwrap();
        let big = dir.join("big.ini");
        std::fs::write(&big, format!("{line}{}", "#".repeat(4_000_001))).unwrap();
        assert!(!read_local_keys(Some(&small)).is_empty(), "a normal file is read");
        assert!(read_local_keys(Some(&big)).is_empty(), "a file over the cap is ignored");
        std::fs::remove_dir_all(&dir).ok();
    }

    fn local(pairs: &[(&str, &str)]) -> LocalKeys {
        let mut m = std::collections::BTreeMap::new();
        for (id, key) in pairs {
            m.insert(mapper_core::actions::ActionId::new(id), Chord::parse(key).unwrap());
        }
        HashMap::from([("reaper".to_string(), m)])
    }

    fn press(profiles: &HashMap<String, Profile>, daw: &str, key: &str) -> Outcome {
        let mut r = Resolver::new(profiles.clone());
        let input = KeyInput { chord: Some(Chord::parse(key).unwrap()), shifted: None, is_down: true, is_repeat: false, synthetic: false };
        r.resolve(&input, &Env { daw: Some(daw.into()), ..Env::default() })
    }

    const LIVE: &str = r#"{"name":"m","base":"ableton-live"}"#;

    #[test]
    fn a_local_key_fills_a_gap_in_the_output() {
        let presets = load_presets(None, &ActionVocab::bundled()).unwrap();
        let vocab = ActionVocab::bundled();
        let metro = mapper_core::actions::ActionId::new("transport.metronome_toggle");
        let l = local(&[("transport.metronome_toggle", "o")]);
        // Live's own O: without the tester's key it is swallowed; with it, Reaper's O is left to Reaper.
        let (_, without) = build_profiles(LIVE, &presets, &vocab, &LocalKeys::new()).unwrap();
        assert_eq!(press(&without, "reaper", "o"), Outcome::Unavailable(metro));
        let (_, with) = build_profiles(LIVE, &presets, &vocab, &l).unwrap();
        assert_eq!(press(&with, "reaper", "o"), Outcome::PassThrough, "the key already is Reaper's key");
        // From another user key the tool sends the tester's key.
        let moved = r#"{"name":"m","base":"ableton-live","overrides":{"transport.metronome_toggle":"ctrl+shift+m"}}"#;
        let (_, with) = build_profiles(moved, &presets, &vocab, &l).unwrap();
        assert_eq!(press(&with, "reaper", "ctrl+shift+m"), Outcome::Emit(Chord::parse("o").unwrap()));
        assert_eq!(press(&with, "ableton-live", "ctrl+shift+m"), Outcome::Emit(Chord::parse("o").unwrap()), "Live is unchanged");
    }

    #[test]
    fn a_local_key_never_creates_a_conflict_and_never_replaces_a_default() {
        let presets = load_presets(None, &ActionVocab::bundled()).unwrap();
        // The local key equals another action's Reaper key: only the output side, so nothing can clash.
        let l = local(&[("transport.metronome_toggle", "cmd+z"), ("edit.undo", "ctrl+z")]);
        let map = r#"{"name":"m","base":"ableton-live","overrides":{"edit.undo":"ctrl+shift+u"}}"#;
        let (_, p) = build_profiles(map, &presets, &ActionVocab::bundled(), &l).unwrap();
        assert_eq!(press(&p, "reaper", "ctrl+shift+u"), Outcome::Emit(Chord::parse("cmd+z").unwrap()), "undo keeps Reaper's default");
    }

    #[test]
    fn load_all_accepts_base_none() {
        let dir = std::env::temp_dir().join(format!("dsm-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("usermap.json");
        std::fs::write(&path, r#"{"name":"m","base":"none","overrides":{"clip.split":"ctrl+k"}}"#).unwrap();
        let mut loaded = load_all_with(&path, None, &LocalKeys::new()).unwrap();
        let input = KeyInput {
            chord: Some(Chord::parse("ctrl+k").unwrap()), shifted: None,
            is_down: true,
            is_repeat: false,
            synthetic: false,
        };
        let env = Env { daw: Some("reaper".into()), ..Env::default() };
        assert_eq!(loaded.resolver.resolve(&input, &env), Outcome::Emit(Chord::parse("s").unwrap()));
        assert!(export_reaper_for(&path, None).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn example_usermap_maps_split_to_reapers_native_key() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/usermap.json");
        let mut loaded = load_all_with(&path, None, &LocalKeys::new()).unwrap();
        let input = KeyInput {
            chord: Some(Chord::parse("ctrl+shift+e").unwrap()), shifted: None,
            is_down: true,
            is_repeat: false,
            synthetic: false,
        };
        let env = Env { daw: Some("reaper".into()), ..Env::default() };
        assert_eq!(loaded.resolver.resolve(&input, &env), Outcome::Emit(Chord::parse("s").unwrap()));
        assert_eq!(loaded.app_to_daw["com.cockos.reaper"], "reaper");
    }
}

/// Build the REAPER keymap export for a user map (all other presets come from `presets_dir` or the bundled set).
pub fn export_reaper_for(
    usermap_path: &Path,
    presets_dir: Option<&Path>,
) -> Result<mapper_core::export::reaper::Export> {
    let vocab = ActionVocab::bundled();
    let json = std::fs::read_to_string(usermap_path)
        .with_context(|| format!("cannot read user map {}", usermap_path.display()))?;
    let um = UserMap::load(&json, &vocab).with_context(|| format!("invalid user map {}", usermap_path.display()))?;
    let presets = load_presets(presets_dir, &vocab)?;
    let find = |name: &str| {
        presets.iter().find(|p| p.daw == name).ok_or_else(|| anyhow!("no preset named `{name}`"))
    };
    let base = if um.base == NONE_BASE { Preset::none() } else { find(&um.base)?.clone() };
    let target = find("reaper")?;
    let profile = Profile::build(&um, &base, target.clone(), &vocab).context("building the mapping for reaper")?;
    Ok(mapper_core::export::reaper::export_reaper(
        &profile,
        &mapper_core::export::reaper::ReaperCommands::bundled(),
    ))
}
