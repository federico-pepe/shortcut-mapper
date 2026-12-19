//! The app window's brain: one JSON request in, one JSON reply out. No OS code, so it is tested here.

use crate::activity::ActivityLog;
use crate::catalogue;
use crate::edit::{edit_file, save_atomic, Edit, EditError};
use crate::setup::{diagnostics, initial_usermap, setup_needed, DiagInfo, KeyStart};
use crate::webkey::{chord_from_web, WebKey};
use crate::{build_profiles, load_presets};
use mapper_core::actions::ActionVocab;
use mapper_core::preset::Preset;
use mapper_core::usermap::{Profile, UserMap};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

pub const FEEDBACK_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/issues/new";
pub const RELEASES_URL: &str = "https://github.com/federico-pepe/shortcut-mapper/releases";

pub struct AppCore {
    config_dir: PathBuf,
    reload: Sender<HashMap<String, Profile>>,
    activity: ActivityLog,
    permissions: Box<dyn Fn() -> (bool, bool) + Send>,
    version: String,
    presets: Vec<Preset>,
    vocab: ActionVocab,
    /// Filled in by the tray: facts only the OS knows.
    pub macos_version: String,
    pub layout: String,
    pub front_daw: Option<String>,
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
            macos_version: String::new(),
            layout: String::new(),
            front_daw: None,
        }
    }

    fn usermap_path(&self) -> PathBuf {
        self.config_dir.join("usermap.json")
    }

    fn settings_path(&self) -> PathBuf {
        self.config_dir.join("settings.json")
    }

    fn main_daw(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.settings_path()).ok()?;
        let v: Value = serde_json::from_str(&text).ok()?;
        v["main_daw"].as_str().map(String::from)
    }

    fn read_usermap(&self) -> Result<String, String> {
        std::fs::read_to_string(self.usermap_path()).map_err(|_| "there is no user map yet: finish the setup first".to_string())
    }

    /// Build the profiles for the saved user map and hand them to the engine.
    fn reload_engine(&self, usermap_json: &str) -> Result<(), String> {
        let (_, profiles) = build_profiles(usermap_json, &self.presets, &self.vocab).map_err(|e| format!("{e:#}"))?;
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
                let (base, on_unavailable) = match self.read_usermap().ok().and_then(|j| UserMap::load(&j, &self.vocab).ok()) {
                    Some(um) => (
                        Some(um.base),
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
                    "on_unavailable": on_unavailable,
                    "main_daw": self.main_daw(),
                    "daws": self.daw_ids(),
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
                let rows = catalogue::rows(&json, &self.presets, &self.vocab, &daw).map_err(fail)?;
                let query = req["query"].as_str().unwrap_or("");
                let found = catalogue::search(&rows, query);
                Ok(json!({"daw": daw, "rows": found}))
            }
            "edit" => {
                let edit: Edit = serde_json::from_value(req["edit"].clone()).map_err(|e| fail(format!("bad edit: {e}")))?;
                match edit_file(&self.usermap_path(), &edit, &self.presets, &self.vocab) {
                    Ok(()) => {
                        let json = self.read_usermap().map_err(fail)?;
                        self.reload_engine(&json).map_err(fail)?;
                        Ok(json!({}))
                    }
                    Err(EditError::Conflict { chord, other }) => Err(json!({
                        "ok": false,
                        "error": format!("`{chord}` is already used by `{other}`"),
                        "conflict": {"chord": chord, "other": other},
                    })),
                    Err(e) => Err(fail(e.to_string())),
                }
            }
            "record" => {
                let key: WebKey = serde_json::from_value(req["key"].clone()).map_err(|e| fail(format!("bad key: {e}")))?;
                match chord_from_web(&key) {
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
                self.reload_engine(&json).map_err(fail)?;
                std::fs::create_dir_all(&self.config_dir).map_err(|e| fail(format!("cannot create the config folder: {e}")))?;
                save_atomic(&self.usermap_path(), &json).map_err(|e| fail(format!("cannot save: {e}")))?;
                let settings = format!("{}\n", json!({"main_daw": main_daw}));
                save_atomic(&self.settings_path(), &settings).map_err(|e| fail(format!("cannot save: {e}")))?;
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
                    front_daw: self.front_daw.clone(),
                    override_count: um.as_ref().map(|u| u.overrides.len() + u.unbound.len()).unwrap_or(0),
                    layout: self.layout.clone(),
                    notices: self.activity.recent(),
                };
                Ok(json!({"text": diagnostics(&info)}))
            }
            "activity" => Ok(json!({"entries": self.activity.recent()})),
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
        assert_eq!(a["entries"][0], "`x.y` has no binding in reaper");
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
