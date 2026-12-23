//! Glue between a platform and the pure resolver.

use crate::traits::{ActiveApp, EmitError, Emitter, Focus, HookDecision, HookEvent, MenuInvoker};
use mapper_core::preset::{Fallback, Preset};
use mapper_core::resolver::{Env, KeyInput, Outcome, Resolver};
use mapper_core::usermap::Profile;
use mapper_core::actions::ActionId;
use mapper_core::key::Key;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

pub struct Engine<P> {
    resolver: Resolver,
    platform: P,
    app_to_daw: HashMap<String, String>,
    /// DAWs whose preset turns the Shift fallback off.
    no_shift_fallback: HashSet<String>,
    paused: Arc<AtomicBool>,
    notice: Box<dyn FnMut(&str) + Send>,
    noticed: HashSet<(String, ActionId)>,
    noticed_keys: HashSet<(String, String)>,
    reload_tx: Sender<HashMap<String, Profile>>,
    reload_rx: Receiver<HashMap<String, Profile>>,
    /// The DAW most recently seen in front, for bug reports. Written only when it changes.
    last_daw: Arc<Mutex<Option<String>>>,
    seen_daw: Option<String>,
    /// For each of the user's keys that is down: was Shift allowed when its native key went down? Repeats and
    /// the key-up use the same answer, whatever DAW is in front by then, or the native key stays stuck.
    shift_at_down: HashMap<Key, bool>,
}

/// Ids of the DAWs whose preset sets `shift_fallback` to false.
pub fn no_shift_fallback(presets: &[Preset]) -> HashSet<String> {
    presets.iter().filter(|p| !p.shift_fallback).map(|p| p.daw.clone()).collect()
}

/// Frontmost-app id -> DAW id, built from each preset's `app_ids`.
pub fn app_to_daw(presets: &[Preset]) -> HashMap<String, String> {
    presets
        .iter()
        .flat_map(|p| p.app_ids.iter().map(|a| (a.clone(), p.daw.clone())))
        .collect()
}

impl<P: ActiveApp + Focus + Emitter + MenuInvoker> Engine<P> {
    pub fn new(
        resolver: Resolver,
        platform: P,
        app_to_daw: HashMap<String, String>,
        paused: Arc<AtomicBool>,
    ) -> Engine<P> {
        let (reload_tx, reload_rx) = channel();
        Engine {
            resolver,
            platform,
            app_to_daw,
            no_shift_fallback: HashSet::new(),
            paused,
            notice: Box::new(|m| eprintln!("{m}")),
            noticed: HashSet::new(),
            noticed_keys: HashSet::new(),
            reload_tx,
            reload_rx,
            last_daw: Arc::new(Mutex::new(None)),
            seen_daw: None,
            shift_at_down: HashMap::new(),
        }
    }

    /// DAWs (by id) that must not get Shift added to a chord. See `no_shift_fallback`.
    pub fn with_no_shift_fallback(mut self, daws: HashSet<String>) -> Engine<P> {
        self.no_shift_fallback = daws;
        self
    }

    fn shift_fallback_for(&self, daw: Option<&str>) -> bool {
        daw.map_or(true, |d| !self.no_shift_fallback.contains(d))
    }

    /// The DAW most recently seen in front (none until one was).
    pub fn last_daw_handle(&self) -> Arc<Mutex<Option<String>>> {
        self.last_daw.clone()
    }

    /// Use a receiver made earlier, so edits can be sent before the engine starts.
    pub fn set_reload_receiver(&mut self, rx: Receiver<HashMap<String, Profile>>) {
        self.reload_rx = rx;
    }

    /// Send new profiles here when the user edits their map; the engine applies the newest one
    /// before its next event. Nothing is locked on the key path.
    pub fn reload_sender(&self) -> Sender<HashMap<String, Profile>> {
        self.reload_tx.clone()
    }

    /// Where user-facing notices go (default: stderr).
    pub fn set_notice_handler(&mut self, handler: Box<dyn FnMut(&str) + Send>) {
        self.notice = handler;
    }

    pub fn platform(&self) -> &P {
        &self.platform
    }

    /// What the hook reports: a key, or a reset after it lost events.
    pub fn handle_event(&mut self, event: HookEvent) -> HookDecision {
        match event {
            HookEvent::Key(input) => self.handle(input),
            HookEvent::Reset => {
                self.release_held();
                HookDecision::Pass
            }
        }
    }

    /// Send a key-up for every native key we sent down and never released, and forget them.
    /// Call it when the hook stops, loses events, or the engine panics: the real key-ups will
    /// not reach us, so the DAW would see the key held down. Returns how many keys it released.
    pub fn release_held(&mut self) -> usize {
        let held = self.resolver.take_held();
        for (key, chord) in &held {
            let shift_fallback = self.shift_at_down.get(key).copied().unwrap_or(true);
            let _ = self.platform.emit(*chord, false, false, shift_fallback);
        }
        self.shift_at_down.clear();
        held.len()
    }

    pub fn handle(&mut self, input: KeyInput) -> HookDecision {
        // Apply the newest pending edit of the user's map (older ones are skipped).
        if let Some(profiles) = self.reload_rx.try_iter().last() {
            self.resolver.replace_profiles(profiles);
        }
        // Our own emitted events come back through the hook; never re-map them.
        if input.synthetic {
            return HookDecision::Pass;
        }
        let app = self.platform.frontmost();
        let daw = app.as_ref().and_then(|a| self.app_to_daw.get(&a.0)).cloned();
        if daw.is_some() && daw != self.seen_daw {
            self.seen_daw = daw.clone();
            *self.last_daw.lock().expect("last daw lock") = daw.clone();
        }
        // Focus detection is a slow cross-process call made inside the system-wide tap, so
        // only ask when it can matter: a key-down for a key the user actually mapped.
        let text_focus = match (&daw, &input.chord) {
            (Some(daw), Some(chord)) if input.is_down && self.resolver.is_mapped(daw, chord, None) => {
                self.platform.text_focused()
            }
            _ => false,
        };
        let env = Env {
            daw,
            context: None,
            text_focus,
            paused: self.paused.load(Ordering::SeqCst),
        };
        match self.resolver.resolve(&input, &env) {
            Outcome::PassThrough => HookDecision::Pass,
            Outcome::Suppress => HookDecision::Suppress,
            Outcome::Unavailable(action) => {
                // Tell the user once why their key does nothing, instead of failing silently.
                let daw = env.daw.clone().unwrap_or_default();
                if self.noticed.insert((daw.clone(), action.clone())) {
                    (self.notice)(&format!("`{action}` has no key in {daw} that works in every window; its key does nothing there."));
                }
                HookDecision::Suppress
            }
            Outcome::Emit(chord) => {
                let now = self.shift_fallback_for(env.daw.as_deref());
                let shift_fallback = match input.chord.map(|c| c.key) {
                    Some(key) if !input.is_down => self.shift_at_down.remove(&key).unwrap_or(now),
                    Some(key) if input.is_repeat => *self.shift_at_down.entry(key).or_insert(now),
                    Some(key) => {
                        self.shift_at_down.insert(key, now);
                        now
                    }
                    None => now,
                };
                match self.platform.emit(chord, input.is_down, input.is_repeat, shift_fallback) {
                    Err(EmitError::KeyUnavailable(key)) => {
                        let daw = env.daw.clone().unwrap_or_default();
                        if self.noticed_keys.insert((daw.clone(), key.clone())) {
                            (self.notice)(&format!(
                                "`{key}` cannot be typed on the active keyboard layout, so actions that need it are skipped in {daw}."
                            ));
                        }
                    }
                    Err(EmitError::NeedsShift(key)) => {
                        let daw = env.daw.clone().unwrap_or_default();
                        if self.noticed_keys.insert((daw.clone(), key.clone())) {
                            (self.notice)(&format!(
                                "`{key}` needs Shift on the active keyboard layout, and {daw} reads that as another shortcut, so actions that need it are skipped in {daw}."
                            ));
                        }
                    }
                    Ok(()) => {}
                }
                HookDecision::Suppress
            }
            Outcome::RunFallback(Fallback::Menu { path }) => {
                if let Some(app) = app {
                    if let Err(e) = self.platform.invoke(&app, &path) {
                        eprintln!("menu fallback failed: {e}");
                    }
                }
                HookDecision::Suppress
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakePlatform;
    use mapper_core::actions::ActionVocab;
    use mapper_core::chord::Chord;
    use mapper_core::usermap::{Profile, UserMap};

    fn chord(s: &str) -> Chord {
        Chord::parse(s).unwrap()
    }
    fn key(s: &str, is_down: bool) -> KeyInput {
        KeyInput { chord: Some(chord(s)), is_down, is_repeat: false, synthetic: false }
    }

    fn engine(app: &str, live_json: &str, reaper_json: &str) -> (Engine<FakePlatform>, Arc<AtomicBool>) {
        let v = ActionVocab::bundled();
        let live = Preset::load(live_json, &v).unwrap();
        let reaper = Preset::load(reaper_json, &v).unwrap();
        let um = UserMap::load(r#"{"name":"m","base":"ableton-live"}"#, &v).unwrap();
        let profile = Profile::build(&um, &live, reaper.clone(), &v).unwrap();
        let resolver = Resolver::new(HashMap::from([("reaper".to_string(), profile)]));
        let map = app_to_daw(&[live, reaper]);
        let paused = Arc::new(AtomicBool::new(false));
        (Engine::new(resolver, FakePlatform::with_frontmost(app), map, paused.clone()), paused)
    }

    const LIVE: &str = r#"{"daw":"ableton-live","version":"12","platform":"macos","app_ids":["com.ableton.live"],
        "actions":{"clip.split":{"keys":"cmd+e"},"view.toggle_browser":{"keys":"cmd+alt+b"}}}"#;
    const REAPER: &str = r#"{"daw":"reaper","version":"7","platform":"macos","app_ids":["com.cockos.reaper"],
        "actions":{"clip.split":{"keys":"s"},
          "view.toggle_browser":{"fallback":{"type":"menu","path":["View","Media Explorer"]}}}}"#;

    #[test]
    fn mapped_key_in_daw_emits_and_suppresses() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Suppress);
        assert_eq!(e.handle(key("cmd+e", false)), HookDecision::Suppress);
        assert_eq!(e.platform().emitted(), vec![(chord("s"), true), (chord("s"), false)]);
    }

    const REAPER_STRICT: &str = r#"{"daw":"reaper","version":"7","platform":"macos","app_ids":["com.cockos.reaper"],
        "shift_fallback":false,"actions":{"clip.split":{"keys":"equal"}}}"#;
    const REAPER_EQUAL: &str = r#"{"daw":"reaper","version":"7","platform":"macos","app_ids":["com.cockos.reaper"],
        "actions":{"clip.split":{"keys":"equal"}}}"#;

    fn notices(e: &mut Engine<FakePlatform>) -> Arc<Mutex<Vec<String>>> {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        e.set_notice_handler(Box::new(move |m| sink.lock().unwrap().push(m.to_string())));
        seen
    }

    fn shifted_engine(reaper_json: &str) -> Engine<FakePlatform> {
        let (e, _) = engine("com.cockos.reaper", LIVE, reaper_json);
        let off = no_shift_fallback(&[Preset::load(reaper_json, &ActionVocab::bundled()).unwrap()]);
        let e = e.with_no_shift_fallback(off);
        e.platform().needs_shift.lock().unwrap().insert(chord("equal").key);
        e
    }

    #[test]
    fn a_daw_with_the_shift_fallback_off_skips_a_key_that_needs_shift_and_says_why() {
        let mut e = shifted_engine(REAPER_STRICT);
        let seen = notices(&mut e);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Suppress, "the user's key is not leaked to the DAW");
        assert_eq!(e.handle(key("cmd+e", false)), HookDecision::Suppress);
        assert!(e.platform().emitted().is_empty(), "no other shortcut is sent");
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1, "one notice, not one per press: {seen:?}");
        assert!(seen[0].contains("needs Shift") && seen[0].contains("reaper"), "{}", seen[0]);
    }

    #[test]
    fn a_daw_that_allows_the_shift_fallback_still_gets_the_key() {
        let mut e = shifted_engine(REAPER_EQUAL);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Suppress);
        assert_eq!(e.platform().emitted(), vec![(chord("equal"), true)]);
    }

    /// Reaper adds Shift to `equal`; Logic (standing in for any strict DAW) does not.
    fn engine_with_a_strict_second_daw() -> Engine<FakePlatform> {
        let v = ActionVocab::bundled();
        let live = Preset::load(LIVE, &v).unwrap();
        let reaper = Preset::load(REAPER_EQUAL, &v).unwrap();
        let strict = Preset::load(&REAPER_STRICT.replace(r#""reaper""#, r#""logic-pro""#).replace("com.cockos.reaper", "strict"), &v).unwrap();
        let um = UserMap::load(r#"{"name":"m","base":"ableton-live"}"#, &v).unwrap();
        let build = |p: &Preset| Profile::build(&um, &live, p.clone(), &v).unwrap();
        let resolver = Resolver::new(HashMap::from([("reaper".into(), build(&reaper)), ("logic-pro".into(), build(&strict))]));
        let all = [live.clone(), reaper, strict];
        let e = Engine::new(resolver, FakePlatform::with_frontmost("com.cockos.reaper"), app_to_daw(&all), Arc::new(AtomicBool::new(false)))
            .with_no_shift_fallback(no_shift_fallback(&all));
        e.platform().needs_shift.lock().unwrap().insert(chord("equal").key);
        e
    }
    fn bring_to_front(e: &Engine<FakePlatform>, app: &str) {
        *e.platform().frontmost.lock().unwrap() = Some(crate::traits::AppId(app.into()));
    }

    #[test]
    fn a_key_sent_with_shift_is_released_after_switching_to_a_daw_that_refuses_shift() {
        let mut e = engine_with_a_strict_second_daw();
        let seen = notices(&mut e);
        e.handle(key("cmd+e", true));
        bring_to_front(&e, "strict");
        assert_eq!(e.handle(key("cmd+e", false)), HookDecision::Suppress);
        assert_eq!(e.platform().emitted(), vec![(chord("equal"), true), (chord("equal"), false)]);
        assert!(seen.lock().unwrap().is_empty(), "nothing was skipped, so nothing to report");
    }

    #[test]
    fn release_held_releases_a_key_sent_with_shift_whatever_daw_is_in_front() {
        let mut e = engine_with_a_strict_second_daw();
        e.handle(key("cmd+e", true));
        bring_to_front(&e, "strict");
        e.handle(key("cmd+shift+q", true)); // the engine now knows the strict DAW is in front
        e.release_held();
        assert_eq!(e.platform().emitted(), vec![(chord("equal"), true), (chord("equal"), false)]);
    }

    #[test]
    fn the_set_of_strict_daws_comes_from_the_presets() {
        let v = ActionVocab::bundled();
        let strict = Preset::load(REAPER_STRICT, &v).unwrap();
        let loose = Preset::load(LIVE, &v).unwrap();
        assert_eq!(no_shift_fallback(&[strict, loose]), HashSet::from(["reaper".to_string()]));
    }

    #[test]
    fn key_outside_daw_passes() {
        let (mut e, _) = engine("com.apple.TextEdit", LIVE, REAPER);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Pass);
        assert!(e.platform().emitted().is_empty());
    }

    #[test]
    fn text_focus_in_daw_passes() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        *e.platform().text_focus.lock().unwrap() = true;
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Pass);
    }

    #[test]
    fn fallback_invokes_menu() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        assert_eq!(e.handle(key("cmd+alt+b", true)), HookDecision::Suppress);
        let calls = e.platform().menu_calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0 .0, "com.cockos.reaper");
        assert_eq!(calls[0].1, vec!["View", "Media Explorer"]);
    }

    fn profiles(user_map: &str) -> HashMap<String, Profile> {
        let v = ActionVocab::bundled();
        let live = Preset::load(LIVE, &v).unwrap();
        let reaper = Preset::load(REAPER, &v).unwrap();
        let um = UserMap::load(user_map, &v).unwrap();
        HashMap::from([("reaper".to_string(), Profile::build(&um, &live, reaper, &v).unwrap())])
    }

    #[test]
    fn engine_applies_a_reload_between_events() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Suppress);
        assert_eq!(e.handle(key("cmd+e", false)), HookDecision::Suppress);
        let new = profiles(r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":"cmd+d"}}"#);
        e.reload_sender().send(new).unwrap();
        assert_eq!(e.handle(key("cmd+d", true)), HookDecision::Suppress, "the new key works at once");
        assert_eq!(e.handle(key("cmd+d", false)), HookDecision::Suppress);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Pass, "the old key is free again");
    }

    #[test]
    fn an_external_reload_receiver_can_be_used_and_holds_edits_made_before_the_engine_started() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        let (tx, rx) = std::sync::mpsc::channel();
        // The app edits the map before the engine exists; the edit waits in the channel.
        tx.send(profiles(r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":"cmd+d"}}"#)).unwrap();
        e.set_reload_receiver(rx);
        assert_eq!(e.handle(key("cmd+d", true)), HookDecision::Suppress);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Pass);
    }

    #[test]
    fn the_last_daw_handle_follows_the_front_daw() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        let handle = e.last_daw_handle();
        assert_eq!(*handle.lock().unwrap(), None);
        e.handle(key("cmd+shift+q", true));
        assert_eq!(handle.lock().unwrap().as_deref(), Some("reaper"));
    }

    #[test]
    fn the_newest_of_several_reloads_wins() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        let tx = e.reload_sender();
        tx.send(profiles(r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":"cmd+d"}}"#)).unwrap();
        tx.send(profiles(r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":"cmd+j"}}"#)).unwrap();
        assert_eq!(e.handle(key("cmd+j", true)), HookDecision::Suppress);
        assert_eq!(e.handle(key("cmd+d", true)), HookDecision::Pass);
    }

    #[test]
    fn keys_pass_while_the_apps_own_window_is_in_front() {
        // The app is not a DAW, so even a mapped key must reach its own window untouched.
        let (mut e, _) = engine("io.github.federico-pepe.daw-shortcut-mapper", LIVE, REAPER);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Pass);
        assert!(e.platform().emitted().is_empty());
    }

    #[test]
    fn emitted_tagged_events_are_ignored() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        let input = KeyInput { synthetic: true, ..key("cmd+e", true) };
        assert_eq!(e.handle(input), HookDecision::Pass);
        assert!(e.platform().emitted().is_empty());
    }

    #[test]
    fn key_up_does_not_query_focus() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        e.handle(key("cmd+e", true));
        let before = e.platform().focus_queries.load(Ordering::SeqCst);
        e.handle(key("cmd+e", false));
        assert_eq!(e.platform().focus_queries.load(Ordering::SeqCst), before);
    }

    #[test]
    fn unmapped_key_does_not_query_focus() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        assert_eq!(e.handle(key("cmd+shift+q", true)), HookDecision::Pass);
        assert_eq!(e.platform().focus_queries.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn repeat_flag_is_forwarded_to_the_emitter() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        e.handle(key("cmd+e", true));
        e.handle(KeyInput { is_repeat: true, ..key("cmd+e", true) });
        assert_eq!(*e.platform().emitted_repeats.lock().unwrap(), vec![false, true]);
    }

    #[test]
    fn unavailable_action_is_reported_once_per_daw_and_action() {
        let live = LIVE.replace(r#""view.toggle_browser":{"keys":"cmd+alt+b"}"#, r#""view.toggle_browser":{"keys":"cmd+alt+b"},"clip.consolidate":{"keys":"cmd+j"}"#);
        let reaper = REAPER.replace(r#""clip.split""#, r#""clip.consolidate":{"unsupported":true},"clip.split""#);
        let (mut e, _) = engine("com.cockos.reaper", &live, &reaper);
        let notices = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let sink = notices.clone();
        e.set_notice_handler(Box::new(move |m| sink.lock().unwrap().push(m.to_string())));
        for _ in 0..3 {
            assert_eq!(e.handle(key("cmd+j", true)), HookDecision::Suppress);
            e.handle(key("cmd+j", false));
        }
        let got = notices.lock().unwrap().clone();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("clip.consolidate") && got[0].contains("reaper"), "{got:?}");
    }

    #[test]
    fn unproducible_key_is_reported_once_and_swallowed() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        e.platform().untypable.lock().unwrap().insert(mapper_core::key::Key::KeyS);
        let notices = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let sink = notices.clone();
        e.set_notice_handler(Box::new(move |m| sink.lock().unwrap().push(m.to_string())));
        for _ in 0..2 {
            assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Suppress);
            assert_eq!(e.handle(key("cmd+e", false)), HookDecision::Suppress);
        }
        assert!(e.platform().emitted().is_empty(), "nothing wrong is typed");
        let got = notices.lock().unwrap().clone();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains('s') && got[0].contains("keyboard layout"), "{got:?}");
    }

    #[test]
    fn release_held_sends_a_key_up_for_a_key_still_down() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        e.handle(key("cmd+e", true));
        assert_eq!(e.release_held(), 1);
        assert_eq!(e.platform().emitted(), vec![(chord("s"), true), (chord("s"), false)]);
        assert_eq!(e.release_held(), 0, "released once");
        assert_eq!(e.platform().emitted().len(), 2);
    }

    #[test]
    fn release_held_does_nothing_after_a_normal_key_up() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        e.handle(key("cmd+e", true));
        e.handle(key("cmd+e", false));
        assert_eq!(e.release_held(), 0);
        assert_eq!(e.platform().emitted().len(), 2);
    }

    #[test]
    fn a_hook_reset_releases_held_keys() {
        // macOS turned the tap off while the key was down: its key-up will never come.
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        e.handle_event(HookEvent::Key(key("cmd+e", true)));
        assert_eq!(e.handle_event(HookEvent::Reset), HookDecision::Pass);
        assert_eq!(e.platform().emitted().last(), Some(&(chord("s"), false)));
    }

    #[test]
    fn a_key_event_through_handle_event_behaves_like_handle() {
        let (mut e, _) = engine("com.cockos.reaper", LIVE, REAPER);
        assert_eq!(e.handle_event(HookEvent::Key(key("cmd+e", true))), HookDecision::Suppress);
    }

    #[test]
    fn pause_toggle_stops_remapping() {
        let (mut e, paused) = engine("com.cockos.reaper", LIVE, REAPER);
        paused.store(true, Ordering::SeqCst);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Pass);
        paused.store(false, Ordering::SeqCst);
        assert_eq!(e.handle(key("cmd+e", true)), HookDecision::Suppress);
    }
}
