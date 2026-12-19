//! Loading, validation and wiring shared by the CLI commands and the tray app.

pub mod activity;
pub mod app;
pub mod catalogue;
pub mod edit;
pub mod setup;
pub mod webkey;

use anyhow::{anyhow, bail, Context, Result};
use mapper_core::actions::ActionVocab;
use mapper_core::preset::{Preset, NONE_BASE};
use mapper_core::resolver::Resolver;
use mapper_core::usermap::{Profile, UserMap};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const PLATFORM: &str = if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(target_os = "windows") {
    "windows"
} else {
    "linux"
};

const BUNDLED_PRESETS: [&str; 3] = [
    include_str!("../../../data/presets/ableton-live/macos.json"),
    include_str!("../../../data/presets/logic-pro/macos.json"),
    include_str!("../../../data/presets/reaper/macos.json"),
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
}

/// The user map's name and one profile per DAW preset (the mapping for each DAW being in front).
pub fn build_profiles(
    usermap_json: &str,
    presets: &[Preset],
    vocab: &ActionVocab,
) -> Result<(String, HashMap<String, Profile>)> {
    let um = UserMap::load(usermap_json, vocab).context("invalid user map")?;
    let base = find_base(&um.base, presets)?;
    let mut profiles = HashMap::new();
    for target in presets {
        let profile = Profile::build(&um, &base, target.clone(), vocab)
            .with_context(|| format!("building the mapping for {}", target.daw))?;
        profiles.insert(target.daw.clone(), profile);
    }
    Ok((um.name, profiles))
}

pub fn load_all(usermap_path: &Path, presets_dir: Option<&Path>) -> Result<Loaded> {
    let vocab = ActionVocab::bundled();
    let json = std::fs::read_to_string(usermap_path)
        .with_context(|| format!("cannot read user map {}", usermap_path.display()))?;
    let presets = load_presets(presets_dir, &vocab)?;
    let (name, profiles) =
        build_profiles(&json, &presets, &vocab).with_context(|| format!("user map {}", usermap_path.display()))?;
    Ok(Loaded {
        name,
        resolver: Resolver::new(profiles),
        app_to_daw: mapper_platform::engine::app_to_daw(&presets),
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
    fn load_all_accepts_base_none() {
        let dir = std::env::temp_dir().join(format!("dsm-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("usermap.json");
        std::fs::write(&path, r#"{"name":"m","base":"none","overrides":{"clip.split":"ctrl+k"}}"#).unwrap();
        let mut loaded = load_all(&path, None).unwrap();
        let input = KeyInput {
            chord: Some(Chord::parse("ctrl+k").unwrap()),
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
        let mut loaded = load_all(&path, None).unwrap();
        let input = KeyInput {
            chord: Some(Chord::parse("ctrl+shift+e").unwrap()),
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
