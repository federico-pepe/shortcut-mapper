//! The app window's brain: one JSON request in, one JSON reply out. No OS code, so it is tested here.

use crate::activity::ActivityLog;
use crate::catalogue;
use crate::edit::{apply_edit, save_atomic, Edit, EditError};
use crate::setup::{diagnostics, initial_usermap, setup_needed, DiagInfo, KeyStart};
use crate::webkey::{chord_from_web, WebKey};
use crate::{build_profiles, load_presets, read_local_keys, LocalKeys};
use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::key::Key;
use mapper_core::preset::Preset;
use mapper_core::usermap::{Profile, UserMap};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

pub const FEEDBACK_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/issues/new/choose";
pub const RELEASES_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/releases";

fn file_stamp(path: &std::path::Path) -> Option<(std::time::SystemTime, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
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
        let (_, profiles) = build_profiles(json, &self.presets, &self.vocab, &self.local).map_err(|e| format!("{e:#}"))?;
        std::fs::create_dir_all(&self.config_dir).map_err(|e| format!("cannot create the config folder: {e}"))?;
        save_atomic(&self.usermap_path(), json).map_err(|e| format!("cannot save: {e}"))?;
        // The engine may not be running yet (first setup); that is fine.
        let _ = self.reload.send(profiles);
        Ok(())
    }

    fn daw_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.presets.iter().map(|p| p.daw.clone()).collect();
        ids.sort();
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
                            mapper_core::usermap::OnUnavailable::Pass => "pass",
                            mapper_core::usermap::OnUnavailable::Swallow => "swallow",
                        },
                    ),
                    None => (None, "swallow"),
                };
                Ok(json!({
                    "setup_step": setup_needed(has_usermap, acc, im),
                    "permissions": {"accessibility": acc, "input_monitoring": im},
                    "has_usermap": has_usermap,
                    "base": base,
                    "customized": customized,
                    "on_unavailable": on_unavailable,
                    "main_daw": self.main_daw(),
                    "advanced": self.advanced(),
                    "daws": self.daw_ids(),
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
                self.commit_usermap(&json).map_err(fail)?;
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
                let customized = UserMap::load(&old, &self.vocab)
                    .map(|um| !um.overrides.is_empty() || !um.unbound.is_empty())
                    .unwrap_or(true);
                if customized {
                    // The tester's own keys stay recoverable by hand: one backup, written before the replace.
                    save_atomic(&self.config_dir.join("usermap.backup.json"), &old)
                        .map_err(|e| fail(format!("cannot save the backup: {e}")))?;
                }
                self.commit_usermap(&new).map_err(fail)?;
                Ok(json!({}))
            }
            "set_setting" => match (req["key"].as_str(), req["value"].as_bool()) {
                (Some("advanced"), Some(on)) => {
                    self.write_setting("advanced", json!(on)).map_err(fail)?;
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
        let r = call(&mut f, json!({"cmd":"setup_apply","main_daw":"cubase","start":{"type":"mine"}}));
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
        assert!(all.iter().any(|r| r["id"] == "clip.consolidate" && r["native"]["kind"] == "unavailable"));
        assert!(!shown.iter().any(|r| r["id"] == "clip.consolidate"));
        let off = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","hide_unavailable":false}));
        assert_eq!(off["rows"].as_array().unwrap().len(), all.len(), "off means everything");
    }

    #[test]
    fn hide_unavailable_combines_with_a_query() {
        let mut f = fixture("hide-q", (true, true));
        setup(&mut f);
        let with = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","query":"consolidate"}));
        assert!(!with["rows"].as_array().unwrap().is_empty());
        let hidden = call(&mut f, json!({"cmd":"catalogue","daw":"reaper","query":"consolidate","hide_unavailable":true}));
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
    fn open_url_only_knows_feedback_and_releases() {
        let mut f = fixture("url", (true, true));
        assert_eq!(call(&mut f, json!({"cmd":"open_url","which":"feedback"}))["url"], FEEDBACK_URL);
        assert_eq!(call(&mut f, json!({"cmd":"open_url","which":"releases"}))["url"], RELEASES_URL);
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
