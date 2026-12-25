//! The app window's brain: one JSON request in, one JSON reply out. No OS code, so it is tested here.

use crate::activity::ActivityLog;
use crate::catalogue;
use crate::edit::{apply_edit, save_atomic, Edit, EditError};
use crate::presets;
use crate::setup::{diagnostics, initial_usermap, setup_needed, DiagInfo, KeyStart};
use crate::webkey::{chord_from_web, WebKey};
use crate::{build_profiles, load_presets, read_local_keys, LocalKeys};
use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::key::Key;
use mapper_core::preset::{Preset, NONE_BASE};
use mapper_core::usermap::{OnUnavailable, Profile, UserMap};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

pub const FEEDBACK_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/issues/new/choose";
pub const RELEASES_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/releases";
const AUTHOR_URL: &str = "https://github.com/federico-pepe";
const SOURCE_URL: &str = "https://github.com/federico-pepe/shortcut-mapper";
const LICENSES_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/blob/main/NOTICE";

fn file_stamp(path: &std::path::Path) -> Option<(std::time::SystemTime, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// How each DAW is called in the menu and on the page.
const DAW_NAMES: [(&str, &str); 9] = [
    ("ableton-live", "Ableton Live"),
    ("bitwig", "Bitwig Studio"),
    ("cubase", "Cubase"),
    ("studio-pro", "Fender Studio Pro"),
    ("fl-studio", "FL Studio"),
    ("logic-pro", "Logic Pro"),
    ("pro-tools", "Pro Tools"),
    ("reaper", "Reaper"),
    ("reason", "Reason"),
];

/// The display name of a DAW id (the id itself when it has none).
pub fn daw_name(id: &str) -> &str {
    DAW_NAMES.iter().find(|(d, _)| *d == id).map_or(id, |(_, name)| name)
}

/// What a `PresetChoice` value starts with when it is a saved preset; other values are a DAW id or `none`.
/// The page uses the same values in its "Load Preset" list.
const SAVED_PREFIX: &str = "preset:";

/// One line of the tray's Preset menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetChoice {
    pub label: String,
    pub value: String,
    pub checked: bool,
}

/// The tray's Preset menu: the saved presets that can be used, then each DAW's own keys and an empty set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetMenu {
    pub saved: Vec<PresetChoice>,
    pub daws: Vec<PresetChoice>,
}

/// The request that loads the keys a `PresetChoice` stands for. It is refused with `needs_discard` when unsaved
/// changes would be lost.
pub fn preset_request(value: &str) -> Value {
    match value.strip_prefix(SAVED_PREFIX) {
        Some(name) => json!({"cmd": "switch_preset", "name": name}),
        None => json!({"cmd": "load_preset", "base": value}),
    }
}

pub struct AppCore {
    config_dir: PathBuf,
    reload: Sender<HashMap<String, Profile>>,
    activity: ActivityLog,
    permissions: Box<dyn Fn() -> (bool, bool) + Send>,
    version: String,
    presets: Vec<Preset>,
    vocab: ActionVocab,
    /// The tester's own keys in other DAWs, and the file they come from (size and time when last read).
    local: LocalKeys,
    local_path: Option<PathBuf>,
    local_stamp: Option<(std::time::SystemTime, u64)>,
    /// Why the key listener is not running, if it stopped (the page shows it with a way out).
    engine_error: Option<String>,
    /// Which key sits at the position a browser key `code` names, on the tester's layout.
    key_lookup: Box<dyn Fn(&str) -> Option<Key> + Send>,
    /// Filled in by the tray: facts only the OS knows.
    pub macos_version: String,
    pub layout: String,
    /// The DAW the engine saw in front most recently (the engine writes it).
    pub last_daw: Arc<Mutex<Option<String>>>,
}

impl AppCore {
    pub fn new(
        config_dir: PathBuf,
        reload: Sender<HashMap<String, Profile>>,
        activity: ActivityLog,
        permissions: Box<dyn Fn() -> (bool, bool) + Send>,
        version: String,
    ) -> AppCore {
        let vocab = ActionVocab::bundled();
        let presets = load_presets(None, &vocab).expect("bundled presets are valid");
        AppCore {
            config_dir,
            reload,
            activity,
            permissions,
            version,
            presets,
            vocab,
            local: LocalKeys::new(),
            local_path: None,
            local_stamp: None,
            engine_error: None,
            key_lookup: Box::new(Key::from_code),
            macos_version: String::new(),
            layout: String::new(),
            last_daw: Arc::new(Mutex::new(None)),
        }
    }

    /// Where the tester's own Reaper keymap is (none: do not look). Reads it now; the engine is told by
    /// the next `refresh_local_keys` or reload.
    pub fn set_local_keys_path(&mut self, path: Option<PathBuf>) {
        self.local_path = path;
        self.local_stamp = self.local_path.as_deref().and_then(file_stamp);
        self.local = read_local_keys(self.local_path.as_deref());
    }

    /// Re-read the keymap if the file changed. Returns true when the keys changed and the engine was sent
    /// new profiles. Cheap when nothing changed (one `stat`).
    pub fn refresh_local_keys(&mut self) -> bool {
        let stamp = self.local_path.as_deref().and_then(file_stamp);
        if stamp == self.local_stamp {
            return false;
        }
        self.local_stamp = stamp;
        let fresh = read_local_keys(self.local_path.as_deref());
        if fresh == self.local {
            return false;
        }
        self.local = fresh;
        match self.read_usermap() {
            Ok(json) => self.reload_engine(&json).is_ok(),
            Err(_) => false, // no user map yet: the first setup builds the profiles with these keys
        }
    }

    /// Record (or clear) the reason the key listener stopped.
    pub fn set_engine_error(&mut self, error: Option<String>) {
        self.engine_error = error;
    }

    /// Use another channel to reach the engine (after the key listener was restarted).
    pub fn set_reload_sender(&mut self, reload: Sender<HashMap<String, Profile>>) {
        self.reload = reload;
    }

    /// How to find the key at a browser key position on the tester's layout (the default is the US layout).
    pub fn set_key_lookup(&mut self, lookup: Box<dyn Fn(&str) -> Option<Key> + Send>) {
        self.key_lookup = lookup;
    }

    fn usermap_path(&self) -> PathBuf {
        self.config_dir.join("usermap.json")
    }

    fn settings_path(&self) -> PathBuf {
        self.config_dir.join("settings.json")
    }

    /// `settings.json` as an object (empty when missing or unreadable).
    fn read_settings(&self) -> serde_json::Map<String, Value> {
        std::fs::read_to_string(self.settings_path())
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default()
    }

    /// Change one setting and keep the others.
    fn write_setting(&self, key: &str, value: Value) -> Result<(), String> {
        let mut settings = self.read_settings();
        settings.insert(key.to_string(), value);
        std::fs::create_dir_all(&self.config_dir).map_err(|e| format!("cannot create the config folder: {e}"))?;
        save_atomic(&self.settings_path(), &format!("{}\n", Value::Object(settings)))
            .map_err(|e| format!("cannot save: {e}"))
    }

    fn main_daw(&self) -> Option<String> {
        self.read_settings().get("main_daw")?.as_str().map(String::from)
    }

    /// Show technical details (action ids) in the editor.
    /// Whether the app may ask GitHub for the newest release at launch (on until the tester turns it off).
    pub fn check_updates(&self) -> bool {
        self.read_settings().get("check_updates").and_then(Value::as_bool).unwrap_or(true)
    }

    fn advanced(&self) -> bool {
        self.read_settings().get("advanced").and_then(Value::as_bool).unwrap_or(false)
    }

    fn read_usermap(&self) -> Result<String, String> {
        std::fs::read_to_string(self.usermap_path()).map_err(|_| "there is no user map yet: finish the setup first".to_string())
    }

    /// Build the profiles for the saved user map and hand them to the engine.
    fn reload_engine(&self, usermap_json: &str) -> Result<(), String> {
        let (_, profiles) = build_profiles(usermap_json, &self.presets, &self.vocab, &self.local).map_err(|e| format!("{e:#}"))?;
        // The engine may not be running yet (first setup); that is fine.
        let _ = self.reload.send(profiles);
        Ok(())
    }

    /// Save a new user map and hand its profiles to the engine, in an order that cannot leave the two
    /// disagreeing: build the profiles first (a failure changes nothing), then save, then send.
    fn commit_usermap(&self, json: &str) -> Result<(), String> {
        self.commit_with(json, self.active_preset().as_deref())
    }

    /// The saved preset the active map belongs to, if its file is still there.
    fn active_preset(&self) -> Option<String> {
        let name = self.read_settings().get("active_preset")?.as_str()?.to_string();
        presets::read(&self.config_dir, &name).ok().map(|_| name)
    }

    /// What the tray's Preset menu shows. Nothing is checked while there are changes that no preset holds.
    pub fn preset_menu(&self) -> PresetMenu {
        let active = self.active_preset();
        let saved = presets::list(&self.config_dir, &self.vocab)
            .into_iter()
            .filter(|p| p.problem.is_none())
            .map(|p| PresetChoice { checked: active.as_ref() == Some(&p.name), value: format!("{SAVED_PREFIX}{}", p.name), label: p.name })
            .collect();
        let base = match self.read_usermap() {
            Ok(json) if active.is_none() && !self.has_unsaved_changes(&json) => {
                UserMap::load(&json, &self.vocab).ok().map(|um| um.base)
            }
            _ => None,
        };
        let daw = |id: &str, label: &str| PresetChoice { label: label.into(), value: id.into(), checked: base.as_deref() == Some(id) };
        let mut daws: Vec<PresetChoice> = self.daw_ids().iter().map(|id| daw(id, daw_name(id))).collect();
        daws.push(daw(NONE_BASE, "Empty (no keys)"));
        PresetMenu { saved, daws }
    }

    /// `commit_usermap`, saying which saved preset (if any) the map belongs to: that preset's file gets the
    /// same text, so a saved preset always holds its latest keys. Nothing is written if the map does not build.
    fn commit_with(&self, json: &str, preset: Option<&str>) -> Result<(), String> {
        let (_, profiles) = build_profiles(json, &self.presets, &self.vocab, &self.local).map_err(|e| format!("{e:#}"))?;
        std::fs::create_dir_all(&self.config_dir).map_err(|e| format!("cannot create the config folder: {e}"))?;
        let saved;
        let json = match preset {
            Some(name) => {
                saved = presets::save(&self.config_dir, name, json)?;
                saved.as_str()
            }
            None => json,
        };
        save_atomic(&self.usermap_path(), json).map_err(|e| format!("cannot save: {e}"))?;
        // The engine may not be running yet (first setup); that is fine.
        let _ = self.reload.send(profiles);
        Ok(())
    }

    /// True when the map has keys the tester changed (overrides or removed keys).
    fn has_unsaved_changes(&self, usermap_json: &str) -> bool {
        UserMap::load(usermap_json, &self.vocab).map(|um| !um.overrides.is_empty() || !um.unbound.is_empty()).unwrap_or(true)
    }

    /// True when switching to a saved preset would lose something: the preset brings its own settings, so
    /// they count here as well (loading a DAW's keys keeps them).
    fn switch_loses_changes(&self, usermap_json: &str) -> bool {
        let has_settings = |um: UserMap| {
            um.on_unavailable != OnUnavailable::default() || !um.pass_keys.is_empty() || !um.swallow_keys.is_empty()
        };
        self.active_preset().is_none()
            && (self.has_unsaved_changes(usermap_json) || UserMap::load(usermap_json, &self.vocab).map(has_settings).unwrap_or(true))
    }

    /// Keep a map that is about to be replaced recoverable by hand. There is one backup file, so call this
    /// only when something would really be lost.
    fn write_backup(&self, old_json: &str) -> Result<(), String> {
        save_atomic(&self.config_dir.join("usermap.backup.json"), old_json).map_err(|e| format!("cannot save the backup: {e}"))
    }

    /// Put another map in place of the active one. While that happens no preset is active: if a step fails or
    /// the app is killed, a later edit must not write the new map into the file of the preset that was active.
    fn replace_map(&self, json: &str, preset: Option<&str>) -> Result<(), String> {
        let before = self.active_preset();
        self.write_setting("active_preset", Value::Null)?;
        if let Err(e) = self.commit_with(json, preset) {
            // Nothing was replaced, so the old preset still holds the active map.
            let _ = self.write_setting("active_preset", json!(before));
            return Err(e);
        }
        match preset {
            Some(name) => self.write_setting("active_preset", json!(name)),
            None => Ok(()),
        }
    }

    /// Every DAW that has a preset, in the order of the names that the user sees.
    fn daw_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.presets.iter().map(|p| p.daw.clone()).collect();
        ids.sort_by_key(|id| daw_name(id).to_lowercase());
        ids
    }

    /// Handle one request from the page. Never panics on bad input.
    pub fn handle(&mut self, request: &str) -> String {
        let reply = match serde_json::from_str::<Value>(request) {
            Ok(req) => match self.dispatch(&req) {
                Ok(mut v) => {
                    v["ok"] = Value::Bool(true);
                    v
                }
                Err(e) => e,
            },
            Err(e) => json!({"ok": false, "error": format!("not valid JSON: {e}")}),
        };
        reply.to_string()
    }

    fn dispatch(&mut self, req: &Value) -> Result<Value, Value> {
        let fail = |msg: String| json!({"ok": false, "error": msg});
        let cmd = req["cmd"].as_str().ok_or_else(|| fail("the request has no `cmd`".into()))?;
        match cmd {
            "state" => {
                let (acc, im) = (self.permissions)();
                let has_usermap = self.usermap_path().is_file();
                let mut customized = false;
                let (base, on_unavailable) = match self.read_usermap().ok().and_then(|j| UserMap::load(&j, &self.vocab).ok()) {
                    Some(um) => (
                        {
                            customized = !um.overrides.is_empty() || !um.unbound.is_empty();
                            Some(um.base)
                        },
                        match um.on_unavailable {
                            OnUnavailable::Pass => "pass",
                            OnUnavailable::Swallow => "swallow",
                        },
                    ),
                    None => (None, "swallow"),
                };
                let active_preset = self.active_preset();
                // A saved preset keeps every change, so nothing is "unsaved" while one is active.
                let customized = customized && active_preset.is_none();
                Ok(json!({
                    "presets": presets::list(&self.config_dir, &self.vocab),
                    "active_preset": active_preset,
                    "setup_step": setup_needed(has_usermap, acc, im),
                    "permissions": {"accessibility": acc, "input_monitoring": im},
                    "has_usermap": has_usermap,
                    "base": base,
                    "customized": customized,
                    "on_unavailable": on_unavailable,
                    "main_daw": self.main_daw(),
                    "advanced": self.advanced(),
                    "check_updates": self.check_updates(),
                    "daws": self.daw_ids(),
                    "daw_names": DAW_NAMES.iter().map(|(id, name)| (id.to_string(), json!(name))).collect::<serde_json::Map<_, _>>(),
                    "engine_error": self.engine_error,
                    "version": self.version,
                }))
            }
            "catalogue" => {
                let json = self.read_usermap().map_err(fail)?;
                let daw = req["daw"]
                    .as_str()
                    .map(String::from)
                    .or_else(|| self.main_daw())
                    .or_else(|| self.daw_ids().into_iter().next())
                    .ok_or_else(|| fail("no DAW presets".into()))?;
                let rows = catalogue::rows(&json, &self.presets, &self.vocab, &daw, &self.local).map_err(fail)?;
                let query = req["query"].as_str().unwrap_or("");
                let mut found = catalogue::search(&rows, query);
                if req["hide_unavailable"].as_bool().unwrap_or(false) {
                    found.retain(|r| r.native != catalogue::Native::Unavailable);
                }
                Ok(json!({"daw": daw, "rows": found}))
            }
            "edit" => {
                let edit: Edit = serde_json::from_value(req["edit"].clone()).map_err(|e| fail(format!("bad edit: {e}")))?;
                let old = self.read_usermap().map_err(fail)?;
                match apply_edit(&old, &edit, &self.presets, &self.vocab) {
                    Ok(new) => {
                        self.commit_usermap(&new).map_err(fail)?;
                        Ok(json!({}))
                    }
                    Err(EditError::Conflict { chord, other }) => {
                        let label = self
                            .vocab
                            .all()
                            .find(|d| d.id == ActionId::new(&other))
                            .map(|d| d.label.clone())
                            .unwrap_or_else(|| other.clone());
                        Err(json!({
                            "ok": false,
                            "error": format!("`{chord}` is already used by \"{label}\""),
                            "conflict": {"chord": chord, "other": other, "other_label": label},
                        }))
                    }
                    Err(e) => Err(fail(e.to_string())),
                }
            }
            "record" => {
                let key: WebKey = serde_json::from_value(req["key"].clone()).map_err(|e| fail(format!("bad key: {e}")))?;
                match chord_from_web(&key, &*self.key_lookup) {
                    Ok(chord) => Ok(json!({"chord": chord.map(|c| c.to_string())})),
                    Err(e) => Err(fail(e)),
                }
            }
            "setup_apply" => {
                let main_daw = req["main_daw"].as_str().ok_or_else(|| fail("`main_daw` is missing".into()))?;
                if !self.presets.iter().any(|p| p.daw == main_daw) {
                    return Err(fail(format!("`{main_daw}` is not a known DAW")));
                }
                let start: KeyStart =
                    serde_json::from_value(req["start"].clone()).map_err(|e| fail(format!("bad `start`: {e}")))?;
                if let KeyStart::Other { daw } = &start {
                    if !self.presets.iter().any(|p| &p.daw == daw) {
                        return Err(fail(format!("`{daw}` is not a known DAW")));
                    }
                }
                if self.usermap_path().exists() && req["force"] != Value::Bool(true) {
                    return Err(fail("a user map already exists; it was not replaced".into()));
                }
                let json = initial_usermap(main_daw, &start);
                // The engine must never run a map that is not on disk, and the file must never hold a map the engine cannot build.
                self.replace_map(&json, None).map_err(fail)?;
                self.write_setting("main_daw", json!(main_daw)).map_err(fail)?;
                Ok(json!({}))
            }
            "diagnostics" => {
                let (accessibility, input_monitoring) = (self.permissions)();
                let um = self.read_usermap().ok().and_then(|j| UserMap::load(&j, &self.vocab).ok());
                let info = DiagInfo {
                    app_version: self.version.clone(),
                    macos_version: self.macos_version.clone(),
                    accessibility,
                    input_monitoring,
                    base: um.as_ref().map(|u| u.base.clone()).unwrap_or_else(|| "none yet".into()),
                    front_daw: self.last_daw.lock().expect("last daw lock").clone(),
                    override_count: um.as_ref().map(|u| u.overrides.len() + u.unbound.len()).unwrap_or(0),
                    layout: self.layout.clone(),
                    notices: self.activity.recent(),
                };
                Ok(json!({"text": diagnostics(&info)}))
            }
            "activity" => Ok(json!({"entries": self.activity.recent()})),
            "load_preset" => {
                let base = req["base"].as_str().ok_or_else(|| fail("missing `base`".into()))?;
                let old = self.read_usermap().map_err(fail)?;
                let new = apply_edit(&old, &Edit::LoadPreset { base: base.to_string() }, &self.presets, &self.vocab)
                    .map_err(|e| fail(e.to_string()))?;
                // Keys held by a saved preset are already kept; only unsaved changes need a question and a backup.
                if self.active_preset().is_none() && self.has_unsaved_changes(&old) {
                    if req["discard"] != Value::Bool(true) {
                        return Err(json!({"ok": false, "needs_discard": true,
                            "error": "your current keys are not saved as a preset; they would be replaced"}));
                    }
                    self.write_backup(&old).map_err(fail)?;
                }
                self.replace_map(&new, None).map_err(fail)?;
                Ok(json!({}))
            }
            "save_preset" => {
                let name = req["name"].as_str().ok_or_else(|| fail("missing `name`".into()))?;
                let name = presets::valid_name(name).map_err(fail)?;
                if presets::list(&self.config_dir, &self.vocab).iter().any(|p| p.name.to_lowercase() == name.to_lowercase()) {
                    return Err(fail(format!("a preset called \"{name}\" already exists")));
                }
                let current = self.read_usermap().map_err(fail)?;
                self.commit_with(&current, Some(&name)).map_err(fail)?;
                self.write_setting("active_preset", json!(name)).map_err(fail)?;
                Ok(json!({}))
            }
            "switch_preset" => {
                let name = req["name"].as_str().ok_or_else(|| fail("missing `name`".into()))?;
                let text = presets::read(&self.config_dir, name).map_err(fail)?;
                let name = presets::valid_name(name).map_err(fail)?;
                let old = self.read_usermap().map_err(fail)?;
                let loses_changes = self.switch_loses_changes(&old);
                if loses_changes && req["discard"] != Value::Bool(true) {
                    return Err(json!({"ok": false, "needs_discard": true,
                        "error": "your current keys and settings are not saved as a preset; they would be replaced"}));
                }
                // Build first: a preset that does not build changes nothing, not even the backup.
                build_profiles(&text, &self.presets, &self.vocab, &self.local)
                    .map_err(|e| fail(format!("the preset \"{name}\" cannot be used: {e:#}")))?;
                if loses_changes {
                    self.write_backup(&old).map_err(fail)?;
                }
                self.replace_map(&text, Some(&name)).map_err(fail)?;
                Ok(json!({}))
            }
            "rename_preset" => {
                let (from, to) = (req["name"].as_str(), req["to"].as_str());
                let (Some(from), Some(to)) = (from, to) else { return Err(fail("missing `name` or `to`".into())) };
                let was_active = self.active_preset().as_deref() == Some(from.trim());
                let new = presets::rename(&self.config_dir, from, to).map_err(fail)?;
                if was_active {
                    // The active preset's file moved: follow it.
                    self.write_setting("active_preset", json!(new)).map_err(fail)?;
                }
                Ok(json!({}))
            }
            "delete_preset" => {
                let name = req["name"].as_str().ok_or_else(|| fail("missing `name`".into()))?;
                let was_active = self.active_preset().as_deref() == Some(name);
                presets::delete(&self.config_dir, name).map_err(fail)?;
                if was_active {
                    self.write_setting("active_preset", Value::Null).map_err(fail)?;
                }
                Ok(json!({}))
            }
            "set_setting" => match (req["key"].as_str(), req["value"].as_bool()) {
                (Some(key @ ("advanced" | "check_updates")), Some(on)) => {
                    self.write_setting(key, json!(on)).map_err(fail)?;
                    Ok(json!({}))
                }
                _ => Err(fail("unknown setting or wrong value".into())),
            },
            "activity_clear" => {
                self.activity.clear();
                Ok(json!({}))
            }
            "open_url" => match req["which"].as_str() {
                Some("feedback") => Ok(json!({"url": FEEDBACK_URL})),
                Some("releases") => Ok(json!({"url": RELEASES_URL})),
                Some("author") => Ok(json!({"url": AUTHOR_URL})),
                Some("source") => Ok(json!({"url": SOURCE_URL})),
                Some("licenses") => Ok(json!({"url": LICENSES_URL})),
                _ => Err(fail("unknown link".into())),
            },
            other => Err(fail(format!("unknown command `{other}`"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mapper_core::chord::Chord;
    use std::sync::mpsc::{channel, Receiver};

    struct Fixture {
        core: AppCore,
        rx: Receiver<HashMap<String, Profile>>,
        dir: PathBuf,
    }

    fn fixture(name: &str, perms: (bool, bool)) -> Fixture {
        let dir = std::env::temp_dir().join(format!("dsm-app-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, rx) = channel();
        let core = AppCore::new(dir.clone(), tx, ActivityLog::new(None, 20), Box::new(move || perms), "0.1.0".into());
        Fixture { core, rx, dir }
    }
    fn call(f: &mut Fixture, req: Value) -> Value {
        serde_json::from_str(&f.core.handle(&req.to_string())).expect("replies are JSON")
    }
    fn setup(f: &mut Fixture) {
        let r = call(f, json!({"cmd":"setup_apply","main_daw":"ableton-live","start":{"type":"mine"}}));
        assert_eq!(r["ok"], true, "{r}");
    }

    #[test]
    fn state_asks_for_permissions_first() {
        let mut f = fixture("state", (false, false));
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["setup_step"], "permissions");
        let mut g = fixture("state2", (true, true));
        assert_eq!(call(&mut g, json!({"cmd":"state"}))["setup_step"], "daw");
        setup(&mut g);
        let s = call(&mut g, json!({"cmd":"state"}));
        assert!(s["setup_step"].is_null());
        assert_eq!(s["base"], "ableton-live");
        assert_eq!(s["main_daw"], "ableton-live");
        assert_eq!(s["version"], "0.1.0");
        assert!(s["daws"].as_array().unwrap().iter().any(|d| d == "reaper"));
        assert_eq!(s["permissions"]["accessibility"], true);
    }

    #[test]
    fn setup_apply_writes_a_valid_usermap_and_sends_profiles() {
        let mut f = fixture("setup", (true, true));
        setup(&mut f);
        let json = std::fs::read_to_string(f.dir.join("usermap.json")).unwrap();
        assert_eq!(UserMap::load(&json, &ActionVocab::bundled()).unwrap().base, "ableton-live");
        let profiles = f.rx.try_recv().expect("profiles were sent to the engine");
        assert!(profiles.contains_key("reaper") && profiles.contains_key("logic-pro"));
        let settings = std::fs::read_to_string(f.dir.join("settings.json")).unwrap();
        assert!(settings.contains("ableton-live"));
        // A second setup must not silently replace the tester's map.
        let again = call(&mut f, json!({"cmd":"setup_apply","main_daw":"reaper","start":{"type":"empty"}}));
        assert_eq!(again["ok"], false);
        assert_eq!(std::fs::read_to_string(f.dir.join("usermap.json")).unwrap(), json);
        let forced = call(&mut f, json!({"cmd":"setup_apply","main_daw":"reaper","start":{"type":"empty"},"force":true}));
        assert_eq!(forced["ok"], true);
        assert!(std::fs::read_to_string(f.dir.join("usermap.json")).unwrap().contains("none"));
    }

    #[test]
    fn setup_apply_rejects_an_unknown_daw() {
        let mut f = fixture("baddaw", (true, true));
        let r = call(&mut f, json!({"cmd":"setup_apply","main_daw":"not-a-daw","start":{"type":"mine"}}));
        assert_eq!(r["ok"], false);
        assert!(!f.dir.join("usermap.json").exists());
    }

    #[test]
    fn edit_set_key_saves_and_reloads() {
        let mut f = fixture("edit", (true, true));
        setup(&mut f);
        f.rx.try_recv().unwrap();
        let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"ctrl+alt+shift+k"}}));
        assert_eq!(r["ok"], true, "{r}");
        assert!(std::fs::read_to_string(f.dir.join("usermap.json")).unwrap().contains("ctrl+alt+shift+k"));
        let profiles = f.rx.try_recv().expect("the engine got new profiles");
        let key = (Chord::parse("ctrl+alt+shift+k").unwrap(), None);
        assert_eq!(profiles["reaper"].user_keys[&key].0, "clip.split");
    }

    #[test]
    fn edit_conflict_returns_an_error_and_keeps_the_file() {
        let mut f = fixture("conflict", (true, true));
        setup(&mut f);
        f.rx.try_recv().unwrap();
        let before = std::fs::read(f.dir.join("usermap.json")).unwrap();
        let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"cmd+z"}}));
        assert_eq!(r["ok"], false);
        assert_eq!(r["conflict"]["other"], "edit.undo");
        assert_eq!(std::fs::read(f.dir.join("usermap.json")).unwrap(), before);
        assert!(f.rx.try_recv().is_err(), "nothing was sent to the engine");
        let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"cmd+z","replace":true}}));
        assert_eq!(r["ok"], true, "{r}");
        assert!(f.rx.try_recv().is_ok());
    }

    fn kb_file(f: &Fixture, text: &str) -> PathBuf {
        let p = f.dir.join("reaper-kb.ini");
        std::fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn refresh_local_keys_reloads_only_when_the_file_changed() {
        let mut f = fixture("local", (true, true));
        setup(&mut f);
        let p = kb_file(&f, "KEY 0 79 40364 0\n");
        f.core.set_local_keys_path(Some(p.clone()));
        while f.rx.try_recv().is_ok() {}
        assert!(!f.core.refresh_local_keys(), "nothing changed since the path was set");
        assert!(f.rx.try_recv().is_err());
        std::fs::write(&p, "KEY 0 79 40364 0\nKEY 8 85 40316 0\n").unwrap();
        assert!(f.core.refresh_local_keys(), "the file changed");
        assert!(f.rx.try_recv().is_ok(), "new profiles reached the engine");
        assert!(!f.core.refresh_local_keys(), "and only once");
        // A touched file with the same keys changes nothing for the engine.
        std::fs::write(&p, "KEY 0 79 40364 0\nKEY 8 85 40316 0\n# same keys, longer\n").unwrap();
        assert!(!f.core.refresh_local_keys());
        assert!(f.rx.try_recv().is_err());
    }

    #[test]
    fn catalogue_marks_local_keys() {
        let mut f = fixture("local-cat", (true, true));
        setup(&mut f);
        let before = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","query":"metronome"}));
        assert_eq!(before["rows"][0]["native"]["kind"], "unavailable");
        let p = kb_file(&f, "KEY 0 79 40364 0\n");
        f.core.set_local_keys_path(Some(p));
        let after = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","query":"metronome"}));
        assert_eq!(after["rows"][0]["native"]["key"], "o");
        assert_eq!(after["rows"][0]["native"]["local"], true);
    }

    #[test]
    fn a_missing_or_broken_local_file_is_fine() {
        let mut f = fixture("local-bad", (true, true));
        setup(&mut f);
        f.core.set_local_keys_path(Some(f.dir.join("does-not-exist.ini")));
        assert!(!f.core.refresh_local_keys());
        let p = kb_file(&f, "\u{0}\u{1}not a keymap at all\nKEY nonsense\n");
        f.core.set_local_keys_path(Some(p));
        assert!(!f.core.refresh_local_keys());
        assert_eq!(call(&mut f, json!({"cmd":"catalogue","daw":"reaper"}))["ok"], true);
    }

    #[test]
    fn advanced_mode_defaults_off_and_persists_next_to_the_main_daw() {
        let mut f = fixture("advanced", (true, true));
        setup(&mut f);
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["advanced"], false);
        let r = call(&mut f, json!({"cmd":"set_setting","key":"advanced","value":true}));
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["advanced"], true);
        let file = std::fs::read_to_string(f.dir.join("settings.json")).unwrap();
        assert!(file.contains("advanced") && file.contains("ableton-live"), "{file}");
        // A new setup keeps the tester's other settings.
        let again = call(&mut f, json!({"cmd":"setup_apply","main_daw":"reaper","start":{"type":"empty"},"force":true}));
        assert_eq!(again["ok"], true);
        let s = call(&mut f, json!({"cmd":"state"}));
        assert_eq!(s["advanced"], true);
        assert_eq!(s["main_daw"], "reaper");
        let off = call(&mut f, json!({"cmd":"set_setting","key":"advanced","value":false}));
        assert_eq!(off["ok"], true);
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["advanced"], false);
    }

    #[test]
    fn the_update_check_is_on_until_the_tester_turns_it_off() {
        let mut f = fixture("check-updates", (true, true));
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["check_updates"], true);
        assert!(f.core.check_updates());
        assert_eq!(call(&mut f, json!({"cmd":"set_setting","key":"check_updates","value":false}))["ok"], true);
        assert!(!f.core.check_updates());
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["check_updates"], false);
        assert_eq!(call(&mut f, json!({"cmd":"set_setting","key":"check_updates","value":"no"}))["ok"], false);
    }

    #[test]
    fn only_known_settings_with_the_right_type_are_accepted() {
        let mut f = fixture("setting-bad", (true, true));
        setup(&mut f);
        assert_eq!(call(&mut f, json!({"cmd":"set_setting","key":"main_daw","value":"reaper"}))["ok"], false);
        assert_eq!(call(&mut f, json!({"cmd":"set_setting","key":"advanced","value":"yes"}))["ok"], false);
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["main_daw"], "ableton-live");
    }

    #[test]
    fn hide_unavailable_drops_rows_the_shown_daw_lacks() {
        let mut f = fixture("hide", (true, true));
        setup(&mut f);
        let all = call(&mut f, json!({"cmd":"catalogue","daw":"reaper"}));
        let shown = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","hide_unavailable":true}));
        let (all, shown) = (all["rows"].as_array().unwrap(), shown["rows"].as_array().unwrap());
        assert!(shown.len() < all.len(), "{} vs {}", shown.len(), all.len());
        assert!(shown.iter().all(|r| r["native"]["kind"] != "unavailable"));
        assert!(all.iter().any(|r| r["id"] == "clip.quantize" && r["native"]["kind"] == "unavailable"));
        assert!(!shown.iter().any(|r| r["id"] == "clip.quantize"));
        let off = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","hide_unavailable":false}));
        assert_eq!(off["rows"].as_array().unwrap().len(), all.len(), "off means everything");
    }

    #[test]
    fn hide_unavailable_combines_with_a_query() {
        let mut f = fixture("hide-q", (true, true));
        setup(&mut f);
        let with = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","query":"highlight scale"}));
        assert!(!with["rows"].as_array().unwrap().is_empty());
        let hidden = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","query":"highlight scale","hide_unavailable":true}));
        assert!(hidden["rows"].as_array().unwrap().is_empty());
    }

    #[test]
    fn catalogue_returns_all_rows_and_filters_by_query() {
        let mut f = fixture("catalogue", (true, true));
        setup(&mut f);
        let all = call(&mut f, json!({"cmd":"catalogue"}));
        let n = all["rows"].as_array().unwrap().len();
        assert_eq!(n, ActionVocab::bundled().all().count());
        assert_eq!(all["daw"], "ableton-live", "defaults to the main DAW");
        let some = call(&mut f, json!({"cmd":"catalogue","query":"split","daw":"reaper"}));
        let rows = some["rows"].as_array().unwrap();
        assert!(!rows.is_empty() && rows.len() < n);
        assert_eq!(some["daw"], "reaper");
        assert_eq!(call(&mut f, json!({"cmd":"catalogue","daw":"nope"}))["ok"], false);
    }

    #[test]
    fn record_returns_a_chord_or_an_error() {
        let mut f = fixture("record", (true, true));
        let r = call(&mut f, json!({"cmd":"record","key":{"key":"s","code":"KeyS","meta":true}}));
        assert_eq!(r["chord"], "cmd+s");
        let wait = call(&mut f, json!({"cmd":"record","key":{"key":"Shift","code":"ShiftLeft","shift":true}}));
        assert_eq!(wait["ok"], true);
        assert!(wait["chord"].is_null());
        assert_eq!(call(&mut f, json!({"cmd":"record","key":{"key":"–","code":"Minus","alt":true}}))["chord"], "alt+minus");
        f.core.set_key_lookup(Box::new(|_| None));
        let bad = call(&mut f, json!({"cmd":"record","key":{"key":"–","code":"Minus","alt":true}}));
        assert_eq!(bad["ok"], false);
    }

    #[test]
    fn open_url_only_knows_its_own_links() {
        let mut f = fixture("url", (true, true));
        assert_eq!(call(&mut f, json!({"cmd":"open_url","which":"feedback"}))["url"], FEEDBACK_URL);
        assert_eq!(call(&mut f, json!({"cmd":"open_url","which":"releases"}))["url"], RELEASES_URL);
        for which in ["author", "source", "licenses"] {
            let url = call(&mut f, json!({"cmd":"open_url","which":which}))["url"].as_str().unwrap_or_default().to_string();
            assert!(url.starts_with("https://github.com/federico-pepe"), "{which}: {url}");
        }
        assert_eq!(call(&mut f, json!({"cmd":"open_url","which":"https://evil.example"}))["ok"], false);
    }

    #[test]
    fn diagnostics_and_activity() {
        let mut f = fixture("diag", (true, true));
        setup(&mut f);
        f.core.activity.push("`x.y` has no binding in reaper");
        f.core.macos_version = "26.0".into();
        let d = call(&mut f, json!({"cmd":"diagnostics"}));
        let text = d["text"].as_str().unwrap();
        assert!(text.contains("0.1.0") && text.contains("26.0") && text.contains("x.y"));
        assert!(!text.contains("cmd+"));
        let a = call(&mut f, json!({"cmd":"activity"}));
        assert!(a["entries"][0].as_str().unwrap().ends_with("  `x.y` has no binding in reaper"));
        let cleared = call(&mut f, json!({"cmd":"activity_clear"}));
        assert_eq!(cleared["ok"], true);
        assert!(call(&mut f, json!({"cmd":"activity"}))["entries"].as_array().unwrap().is_empty());
    }

    fn edit_split(f: &mut Fixture) {
        let r = call(f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"ctrl+alt+shift+k"}}));
        assert_eq!(r["ok"], true);
    }

    #[test]
    fn state_says_when_the_map_is_customized() {
        let mut f = fixture("customized", (true, true));
        setup(&mut f);
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["customized"], false);
        edit_split(&mut f);
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["customized"], true);
        call(&mut f, json!({"cmd":"edit","edit":{"type":"reset","action":"clip.split"}}));
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["customized"], false);
        call(&mut f, json!({"cmd":"edit","edit":{"type":"remove","action":"clip.split"}}));
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["customized"], true, "a removed key is a change too");
    }

    #[test]
    fn load_preset_backs_up_a_customized_map_and_reloads_the_engine() {
        let mut f = fixture("load", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        let before = std::fs::read_to_string(f.dir.join("usermap.json")).unwrap();
        while f.rx.try_recv().is_ok() {}
        let r = call(&mut f, json!({"cmd":"load_preset","base":"reaper"}));
        assert_eq!((r["ok"].clone(), r["needs_discard"].clone()), (json!(false), json!(true)), "it asks first");
        assert_eq!(std::fs::read_to_string(f.dir.join("usermap.json")).unwrap(), before);
        let r = call(&mut f, json!({"cmd":"load_preset","base":"reaper","discard":true}));
        assert_eq!(r["ok"], true);
        assert_eq!(std::fs::read_to_string(f.dir.join("usermap.backup.json")).unwrap(), before);
        let now = std::fs::read_to_string(f.dir.join("usermap.json")).unwrap();
        assert_eq!(UserMap::load(&now, &ActionVocab::bundled()).unwrap().base, "reaper");
        let s = call(&mut f, json!({"cmd":"state"}));
        assert_eq!(s["customized"], false);
        assert_eq!(s["base"], "reaper");
        assert!(f.rx.try_recv().is_ok(), "the engine got the new profiles");
    }

    #[test]
    fn load_preset_with_nothing_to_lose_writes_no_backup() {
        let mut f = fixture("load-clean", (true, true));
        setup(&mut f);
        assert_eq!(call(&mut f, json!({"cmd":"load_preset","base":"none"}))["ok"], true);
        assert!(!f.dir.join("usermap.backup.json").exists());
    }

    #[test]
    fn a_failed_load_changes_nothing() {
        let mut f = fixture("load-bad", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        let before = std::fs::read_to_string(f.dir.join("usermap.json")).unwrap();
        let r = call(&mut f, json!({"cmd":"load_preset","base":"not-a-daw"}));
        assert_eq!(r["ok"], false);
        assert_eq!(std::fs::read_to_string(f.dir.join("usermap.json")).unwrap(), before);
        assert!(!f.dir.join("usermap.backup.json").exists());
    }

    #[test]
    fn conflict_reply_has_the_other_actions_label() {
        let mut f = fixture("label", (true, true));
        setup(&mut f);
        let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"cmd+z"}}));
        assert_eq!(r["conflict"]["other_label"], "Undo");
    }

    #[test]
    fn state_reports_an_engine_error_until_it_is_cleared() {
        let mut f = fixture("engine-error", (true, true));
        assert!(call(&mut f, json!({"cmd":"state"}))["engine_error"].is_null());
        f.core.set_engine_error(Some("the event tap could not start".into()));
        assert_eq!(call(&mut f, json!({"cmd":"state"}))["engine_error"], "the event tap could not start");
        f.core.set_engine_error(None);
        assert!(call(&mut f, json!({"cmd":"state"}))["engine_error"].is_null());
    }

    #[test]
    fn a_new_reload_sender_receives_later_edits() {
        let mut f = fixture("new-sender", (true, true));
        setup(&mut f);
        f.rx.try_recv().unwrap();
        let (tx2, rx2) = channel();
        f.core.set_reload_sender(tx2);
        let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"ctrl+alt+shift+k"}}));
        assert_eq!(r["ok"], true);
        assert!(rx2.try_recv().is_ok(), "the new engine hears about the edit");
        assert!(f.rx.try_recv().is_err(), "the old channel is not used any more");
    }

    #[test]
    fn setup_apply_does_not_reload_the_engine_when_saving_fails() {
        let blocker = std::env::temp_dir().join(format!("dsm-app-blocker-{}", std::process::id()));
        std::fs::write(&blocker, "a file, not a folder").unwrap();
        let (tx, rx) = channel();
        let mut core = AppCore::new(blocker.join("config"), tx, ActivityLog::new(None, 5), Box::new(|| (true, true)), "0.1.0".into());
        let reply: Value = serde_json::from_str(
            &core.handle(&json!({"cmd":"setup_apply","main_daw":"ableton-live","start":{"type":"mine"}}).to_string()),
        )
        .unwrap();
        assert_eq!(reply["ok"], false);
        assert!(rx.try_recv().is_err(), "the engine must not run a map that is not on disk");
        std::fs::remove_file(&blocker).ok();
    }

    #[test]
    fn a_failed_save_leaves_the_file_and_the_engine_as_they_were() {
        use std::os::unix::fs::PermissionsExt;
        let mut f = fixture("save-fails", (true, true));
        setup(&mut f);
        f.rx.try_recv().unwrap();
        let before = std::fs::read_to_string(f.dir.join("usermap.json")).unwrap();
        // A folder nobody can write to: the temp file for the atomic save cannot be created.
        std::fs::set_permissions(&f.dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":"ctrl+alt+shift+k"}}));
        std::fs::set_permissions(&f.dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        if std::fs::write(f.dir.join("probe"), "x").is_ok() && r["ok"] == true {
            return; // running as a user that ignores folder permissions (root): nothing to check
        }
        assert_eq!(r["ok"], false);
        assert_eq!(std::fs::read_to_string(f.dir.join("usermap.json")).unwrap(), before);
        assert!(f.rx.try_recv().is_err(), "the engine keeps the map it has");
    }

    fn conflicting_preset_file(f: &Fixture, name: &str) {
        std::fs::create_dir_all(f.dir.join("keymaps")).unwrap();
        // Live's cmd+z is undo: giving it to split too is a conflict.
        std::fs::write(
            f.dir.join("keymaps").join(format!("{name}.json")),
            r#"{"name":"x","base":"ableton-live","overrides":{"clip.split":"cmd+z"}}"#,
        )
        .unwrap();
    }
    fn read_file(f: &Fixture, rel: &str) -> String {
        std::fs::read_to_string(f.dir.join(rel)).unwrap()
    }
    fn setting(f: &mut Fixture) -> Value {
        call(f, json!({"cmd":"state"}))["active_preset"].clone()
    }

    #[test]
    fn saving_a_preset_lists_it_and_makes_it_active() {
        let mut f = fixture("preset-save", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        assert_eq!(call(&mut f, json!({"cmd":"save_preset","name":"Mine"}))["ok"], true);
        let s = call(&mut f, json!({"cmd":"state"}));
        assert_eq!(s["active_preset"], "Mine");
        assert_eq!(s["presets"][0]["name"], "Mine");
        assert_eq!(s["customized"], false, "a saved preset keeps its changes");
        assert_eq!(read_file(&f, "usermap.json"), read_file(&f, "keymaps/Mine.json"));
        assert_eq!(call(&mut f, json!({"cmd":"save_preset","name":"mine"}))["ok"], false, "the name is taken");
        assert_eq!(call(&mut f, json!({"cmd":"save_preset","name":"a/b"}))["ok"], false);
    }

    #[test]
    fn an_edit_with_an_active_preset_updates_its_file_and_one_without_makes_no_file() {
        let mut f = fixture("preset-edit", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        assert!(!f.dir.join("keymaps").exists(), "no preset, no file");
        call(&mut f, json!({"cmd":"save_preset","name":"Mine"}));
        for key in ["ctrl+alt+shift+j", "ctrl+alt+shift+h"] {
            let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"clip.split","chord":key}}));
            assert_eq!(r["ok"], true);
            assert_eq!(read_file(&f, "usermap.json"), read_file(&f, "keymaps/Mine.json"));
        }
        assert!(read_file(&f, "keymaps/Mine.json").contains("ctrl+alt+shift+h"));
    }

    #[test]
    fn switching_loads_the_preset_sends_profiles_and_sets_it_active() {
        let mut f = fixture("preset-switch", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        call(&mut f, json!({"cmd":"save_preset","name":"A"}));
        call(&mut f, json!({"cmd":"load_preset","base":"reaper"}));
        assert_eq!(setting(&mut f), Value::Null, "DAW keys leave no preset active");
        while f.rx.try_recv().is_ok() {}
        let r = call(&mut f, json!({"cmd":"switch_preset","name":"A"}));
        assert_eq!(r["ok"], true, "{r}");
        assert!(f.rx.try_recv().is_ok(), "the engine hears about it");
        assert_eq!(setting(&mut f), "A");
        assert!(read_file(&f, "usermap.json").contains("ctrl+alt+shift+k"));
        assert!(!f.dir.join("usermap.backup.json").exists(), "nothing unsaved was lost");
    }

    #[test]
    fn a_preset_that_does_not_build_changes_nothing() {
        let mut f = fixture("preset-conflict", (true, true));
        setup(&mut f);
        conflicting_preset_file(&f, "Clash");
        while f.rx.try_recv().is_ok() {}
        let before = read_file(&f, "usermap.json");
        let r = call(&mut f, json!({"cmd":"switch_preset","name":"Clash"}));
        assert_eq!(r["ok"], false);
        let msg = r["error"].as_str().unwrap();
        assert!(msg.contains("clip.split") && msg.contains("edit.undo"), "both actions are named: {msg}");
        assert_eq!(read_file(&f, "usermap.json"), before);
        assert!(f.rx.try_recv().is_err());
        assert_eq!(setting(&mut f), Value::Null);
        let s = call(&mut f, json!({"cmd":"state"}));
        assert!(s["presets"][0]["problem"].is_null(), "it parses; only the build fails");
    }

    #[test]
    fn switching_away_from_unsaved_changes_asks_then_backs_up() {
        let mut f = fixture("preset-discard", (true, true));
        setup(&mut f);
        call(&mut f, json!({"cmd":"save_preset","name":"A"}));
        call(&mut f, json!({"cmd":"load_preset","base":"reaper"}));
        edit_split(&mut f);
        let r = call(&mut f, json!({"cmd":"switch_preset","name":"A"}));
        assert_eq!((r["ok"].clone(), r["needs_discard"].clone()), (json!(false), json!(true)));
        assert!(!f.dir.join("usermap.backup.json").exists());
        let r = call(&mut f, json!({"cmd":"switch_preset","name":"A","discard":true}));
        assert_eq!(r["ok"], true, "{r}");
        assert!(read_file(&f, "usermap.backup.json").contains("ctrl+alt+shift+k"));
    }

    #[test]
    fn switching_away_from_settings_no_preset_holds_asks_then_backs_up() {
        for extra in [r#""on_unavailable":"pass""#, r#""pass_keys":["cmd+m"]"#, r#""swallow_keys":["tab"]"#] {
            let mut f = fixture("preset-settings", (true, true));
            setup(&mut f);
            call(&mut f, json!({"cmd":"save_preset","name":"A"}));
            call(&mut f, json!({"cmd":"load_preset","base":"reaper"}));
            let map = format!(r#"{{"name":"m","base":"reaper",{extra}}}"#);
            std::fs::write(f.dir.join("usermap.json"), &map).unwrap();
            let r = call(&mut f, json!({"cmd":"switch_preset","name":"A"}));
            assert_eq!(r["needs_discard"], true, "{extra}: {r}");
            assert_eq!(read_file(&f, "usermap.json"), map);
            assert_eq!(call(&mut f, json!({"cmd":"switch_preset","name":"A","discard":true}))["ok"], true);
            assert_eq!(read_file(&f, "usermap.backup.json"), map);
        }
    }

    #[test]
    fn loading_daw_keys_keeps_the_settings_so_they_need_no_backup() {
        // The backup is one file: writing it when nothing is lost would replace a backup that matters.
        let mut f = fixture("load-settings", (true, true));
        setup(&mut f);
        call(&mut f, json!({"cmd":"edit","edit":{"type":"set_on_unavailable","value":"pass"}}));
        assert_eq!(call(&mut f, json!({"cmd":"load_preset","base":"reaper"}))["ok"], true);
        assert!(read_file(&f, "usermap.json").contains("pass"));
        assert!(!f.dir.join("usermap.backup.json").exists());
    }

    /// While this folder exists, `settings.json` can be read but not saved (its temp file cannot be made).
    fn block_settings(f: &Fixture) -> PathBuf {
        let blocker = f.dir.join(".settings.json.tmp");
        std::fs::create_dir(&blocker).unwrap();
        blocker
    }

    #[test]
    fn a_load_or_switch_that_stops_half_way_never_overwrites_a_saved_preset() {
        for request in [json!({"cmd":"load_preset","base":"reaper"}), json!({"cmd":"switch_preset","name":"B"}),
            json!({"cmd":"setup_apply","main_daw":"reaper","start":{"type":"mine"},"force":true})] {
            let mut f = fixture("half-way", (true, true));
            setup(&mut f);
            edit_split(&mut f);
            call(&mut f, json!({"cmd":"save_preset","name":"A"}));
            std::fs::write(f.dir.join("keymaps/B.json"), r#"{"name":"B","base":"reaper"}"#).unwrap();
            let blocker = block_settings(&f);
            assert_eq!(call(&mut f, request.clone())["ok"], false, "{request}");
            std::fs::remove_dir(blocker).unwrap();
            let r = call(&mut f, json!({"cmd":"edit","edit":{"type":"set_key","action":"edit.undo","chord":"ctrl+alt+shift+u"}}));
            assert_eq!(r["ok"], true, "{r}");
            let a = read_file(&f, "keymaps/A.json");
            assert!(a.contains("ableton-live") && a.contains("ctrl+alt+shift+k"), "{request} damaged preset A: {a}");
        }
    }

    #[test]
    fn rename_follows_the_active_preset_and_delete_clears_it() {
        let mut f = fixture("preset-rename", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        call(&mut f, json!({"cmd":"save_preset","name":"One"}));
        let keys = read_file(&f, "usermap.json");
        assert_eq!(call(&mut f, json!({"cmd":"rename_preset","name":"One","to":"Two"}))["ok"], true);
        assert_eq!(setting(&mut f), "Two");
        assert_eq!(call(&mut f, json!({"cmd":"delete_preset","name":"Two"}))["ok"], true);
        assert_eq!(setting(&mut f), Value::Null);
        assert_eq!(read_file(&f, "usermap.json"), keys, "the active map is untouched");
        assert_eq!(call(&mut f, json!({"cmd":"delete_preset","name":"Two"}))["ok"], false);
    }

    #[test]
    fn a_copied_in_file_shows_up_and_a_garbage_file_is_a_problem_not_a_crash() {
        let mut f = fixture("preset-copied", (true, true));
        setup(&mut f);
        std::fs::create_dir_all(f.dir.join("keymaps")).unwrap();
        std::fs::write(f.dir.join("keymaps/Friend.json"), r#"{"name":"f","base":"reaper"}"#).unwrap();
        std::fs::write(f.dir.join("keymaps/Junk.json"), "not json").unwrap();
        let s = call(&mut f, json!({"cmd":"state"}));
        let list = s["presets"].as_array().unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|p| p["name"] == "Friend" && p["problem"].is_null()));
        assert!(list.iter().any(|p| p["name"] == "Junk" && !p["problem"].is_null()));
        assert_eq!(call(&mut f, json!({"cmd":"switch_preset","name":"Junk"}))["ok"], false);
        assert_eq!(call(&mut f, json!({"cmd":"switch_preset","name":"Friend","discard":true}))["ok"], true);
        let menu = f.core.preset_menu();
        assert_eq!(menu.saved, [PresetChoice { label: "Friend".into(), value: "preset:Friend".into(), checked: true }]);
    }

    /// The label of the checked item, in the whole Preset menu (never more than one).
    fn checked(f: &Fixture) -> Option<String> {
        let menu = f.core.preset_menu();
        let on: Vec<String> = menu.saved.into_iter().chain(menu.daws).filter(|c| c.checked).map(|c| c.label).collect();
        assert!(on.len() <= 1, "{on:?}");
        on.into_iter().next()
    }

    #[test]
    fn the_preset_menu_lists_every_daw_and_checks_the_keys_in_use() {
        let mut f = fixture("menu", (true, true));
        assert_eq!(checked(&f), None, "no user map yet");
        setup(&mut f);
        let labels: Vec<String> = f.core.preset_menu().daws.into_iter().map(|c| c.label).collect();
        assert_eq!(labels, ["Ableton Live", "Bitwig Studio", "Cubase", "Fender Studio Pro", "FL Studio", "Logic Pro", "Pro Tools", "Reaper", "Reason", "Empty (no keys)"]);
        assert_eq!(checked(&f).as_deref(), Some("Ableton Live"));
        edit_split(&mut f);
        assert_eq!(checked(&f), None, "changed keys are no longer Live's own");
        call(&mut f, json!({"cmd":"save_preset","name":"A"}));
        assert_eq!(checked(&f).as_deref(), Some("A"));
        assert_eq!(call(&mut f, preset_request("pro-tools"))["ok"], true);
        assert_eq!(checked(&f).as_deref(), Some("Pro Tools"));
        assert_eq!(call(&mut f, preset_request("none"))["ok"], true);
        assert_eq!(checked(&f).as_deref(), Some("Empty (no keys)"));
        assert_eq!(call(&mut f, preset_request("preset:A"))["ok"], true);
        assert_eq!(checked(&f).as_deref(), Some("A"));
    }

    #[test]
    fn a_choice_in_the_preset_menu_never_drops_unsaved_changes() {
        let mut f = fixture("menu-unsaved", (true, true));
        setup(&mut f);
        edit_split(&mut f);
        let before = read_file(&f, "usermap.json");
        for choice in f.core.preset_menu().daws {
            let r = call(&mut f, preset_request(&choice.value));
            assert_eq!(r["needs_discard"], true, "{}: {r}", choice.label);
        }
        assert_eq!(read_file(&f, "usermap.json"), before);
    }

    #[test]
    fn every_daw_has_a_display_name_and_the_page_gets_it() {
        let mut f = fixture("names", (true, true));
        let s = call(&mut f, json!({"cmd":"state"}));
        for daw in s["daws"].as_array().unwrap() {
            let id = daw.as_str().unwrap();
            assert_ne!(daw_name(id), id, "add {id} to DAW_NAMES");
            assert_eq!(s["daw_names"][id], daw_name(id));
        }
    }

    #[test]
    fn diagnostics_show_the_layout_and_the_last_daw() {
        let mut f = fixture("diag2", (true, true));
        setup(&mut f);
        f.core.layout = "Q=q W=w Y=z".into();
        *f.core.last_daw.lock().unwrap() = Some("reaper".into());
        let text = call(&mut f, json!({"cmd":"diagnostics"}))["text"].as_str().unwrap().to_string();
        assert!(text.contains("Y=z") && text.contains("reaper"), "{text}");
    }

    #[test]
    fn record_uses_the_installed_key_lookup() {
        let mut f = fixture("lookup", (true, true));
        f.core.set_key_lookup(Box::new(|code| if code == "KeyZ" { Some(mapper_core::key::Key::KeyY) } else { None }));
        let r = call(&mut f, json!({"cmd":"record","key":{"key":"Ω","code":"KeyZ","alt":true}}));
        assert_eq!(r["chord"], "alt+y");
    }

    #[test]
    fn bad_requests_are_errors_not_panics() {
        let mut f = fixture("bad", (true, true));
        assert_eq!(call(&mut f, json!({"cmd":"teleport"}))["ok"], false);
        assert_eq!(call(&mut f, json!({"nothing":1}))["ok"], false);
        assert_eq!(call(&mut f, json!({"cmd":"edit"}))["ok"], false);
        let raw: Value = serde_json::from_str(&f.core.handle("not json {")).unwrap();
        assert_eq!(raw["ok"], false);
    }
}
