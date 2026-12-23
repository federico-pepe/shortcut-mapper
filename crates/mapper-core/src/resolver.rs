//! Pure key -> action -> native-key resolution. No OS access.

use crate::actions::ActionId;
use crate::chord::Chord;
use crate::key::Key;
use crate::preset::{Binding, Fallback};
use crate::usermap::{OnUnavailable, Profile};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyInput {
    /// `None` for modifier-only events (Cmd, Shift pressed alone).
    pub chord: Option<Chord>,
    /// The same press named by the character Shift types: Shift and `=` on a US keyboard is `shift+equal`
    /// (`chord`) and also `plus`. `None` when Shift is up or types nothing we have a name for.
    pub shifted: Option<Chord>,
    pub is_down: bool,
    pub is_repeat: bool,
    /// True for events this tool emitted itself; the engine ignores them.
    pub synthetic: bool,
}

impl KeyInput {
    /// The names of this press, in the order they are looked up.
    fn names(&self) -> impl Iterator<Item = Chord> {
        [self.chord, self.shifted].into_iter().flatten()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Env {
    /// Id of the frontmost supported DAW (a `Preset::daw`), if any.
    pub daw: Option<String>,
    pub context: Option<String>,
    pub text_focus: bool,
    pub paused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    PassThrough,
    /// Swallow the original event, emit nothing.
    Suppress,
    /// Swallow the event because the target DAW has no key for this action, or one that works in
    /// a single window only.
    Unavailable(ActionId),
    /// Swallow the original event and emit this native chord (down or up, as the input).
    Emit(Chord),
    RunFallback(Fallback),
}

pub struct Resolver {
    profiles: HashMap<String, Profile>,
    /// Physical keys whose key-down we swallowed; value is the native chord to release.
    suppressed: HashMap<Key, Option<Chord>>,
}

/// For a key whose action the front DAW lacks: should the key reach the DAW instead of being swallowed?
/// Order: `swallow_keys`, then `pass_keys`, then `on_unavailable`, then plain navigation and keypad keys.
fn passes_when_unavailable(profile: &Profile, chord: &Chord) -> bool {
    if profile.swallow_keys.contains(chord) {
        return false;
    }
    profile.pass_keys.contains(chord) || profile.on_unavailable == OnUnavailable::Pass || chord.stays_with_the_daw()
}

impl Resolver {
    /// True if `chord` is one of the user's keys for `daw` (used to skip slow checks otherwise).
    pub fn is_mapped(&self, daw: &str, chord: &Chord, context: Option<&str>) -> bool {
        let Some(profile) = self.profiles.get(daw) else { return false };
        context.is_some_and(|c| profile.user_keys.contains_key(&(*chord, Some(c.to_string()))))
            || profile.user_keys.contains_key(&(*chord, None))
    }

    /// `is_mapped` for a key press, by either of its names.
    pub fn is_mapped_input(&self, daw: &str, input: &KeyInput, context: Option<&str>) -> bool {
        input.names().any(|c| self.is_mapped(daw, &c, context))
    }

    /// Swap in new profiles (the user edited their map). Keys that are held down keep their release.
    pub fn replace_profiles(&mut self, profiles: HashMap<String, Profile>) {
        self.profiles = profiles;
    }

    /// Take the native chords whose key-down we sent and whose key-up has not come yet, each with the
    /// user's key that holds it. The
    /// caller must send their key-ups (the hook stopped, so the real key-ups will never reach us).
    /// All decisions are forgotten, so the next press starts fresh.
    pub fn take_held(&mut self) -> Vec<(Key, Chord)> {
        self.suppressed.drain().filter_map(|(key, native)| native.map(|n| (key, n))).collect()
    }

    pub fn new(profiles: HashMap<String, Profile>) -> Resolver {
        Resolver { profiles, suppressed: HashMap::new() }
    }

    pub fn resolve(&mut self, input: &KeyInput, env: &Env) -> Outcome {
        let Some(chord) = input.chord else {
            return Outcome::PassThrough;
        };

        // A key-up always follows its key-down, even if the user paused or switched
        // apps mid-press; otherwise a native key would stay stuck down.
        if !input.is_down {
            return match self.suppressed.remove(&chord.key) {
                Some(Some(native)) => Outcome::Emit(native),
                Some(None) => Outcome::Suppress,
                None => Outcome::PassThrough,
            };
        }

        // A repeat of a key we already decided about keeps that decision, whatever has changed since
        // (an edit, a pause, another app in front): otherwise the raw key leaks or the native key sticks.
        if input.is_repeat {
            if let Some(decision) = self.suppressed.get(&chord.key) {
                return match decision {
                    Some(native) => Outcome::Emit(*native),
                    None => Outcome::Suppress,
                };
            }
        }

        // A fresh press means any earlier key-down for this key is over; a key-up that
        // never reached us must not make this press's key-up look suppressed.
        if !input.is_repeat {
            self.suppressed.remove(&chord.key);
        }

        if env.paused || env.text_focus {
            return Outcome::PassThrough;
        }
        let Some(profile) = env.daw.as_ref().and_then(|daw| self.profiles.get(daw)) else {
            return Outcome::PassThrough;
        };

        let lookup = |name: Chord| {
            let scoped = env.context.clone().and_then(|ctx| profile.user_keys.get(&(name, Some(ctx))));
            scoped.or_else(|| profile.user_keys.get(&(name, None))).map(|action| (name, action))
        };
        let Some((name, action)) = input.names().find_map(lookup) else {
            return Outcome::PassThrough;
        };

        match profile.preset.actions.get(action) {
            // The target DAW already uses this very key for the action: leave the event alone.
            Some(Binding::Keys { chord: native, .. }) if input.names().any(|n| n == *native) => Outcome::PassThrough,
            // A native key that works in one window only is not sent when we do not know that window is in
            // front: elsewhere the DAW may use the same key for something else (Live's `0`, `backspace`).
            Some(Binding::Keys { chord: native, context: window })
                if window.is_none() || *window == env.context =>
            {
                self.suppressed.insert(chord.key, Some(*native));
                Outcome::Emit(*native)
            }
            Some(Binding::Fallback(f)) => {
                self.suppressed.insert(chord.key, None);
                if input.is_repeat {
                    Outcome::Suppress
                } else {
                    Outcome::RunFallback(f.clone())
                }
            }
            Some(Binding::Keys { .. } | Binding::Unsupported { .. }) | None if passes_when_unavailable(profile, &name) => Outcome::PassThrough,
            Some(Binding::Keys { .. } | Binding::Unsupported { .. }) | None => {
                self.suppressed.insert(chord.key, None);
                Outcome::Unavailable(action.clone())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::ActionVocab;
    use crate::preset::Preset;
    use crate::usermap::UserMap;

    fn chord(s: &str) -> Chord {
        Chord::parse(s).unwrap()
    }
    fn down(s: &str) -> KeyInput {
        KeyInput { chord: Some(chord(s)), shifted: None, is_down: true, is_repeat: false, synthetic: false }
    }
    fn up(s: &str) -> KeyInput {
        KeyInput { chord: Some(chord(s)), shifted: None, is_down: false, is_repeat: false, synthetic: false }
    }
    fn env() -> Env {
        Env { daw: Some("reaper".into()), ..Env::default() }
    }

    /// User starts from Live keys, overrides split to cmd+d, and targets Reaper.
    fn resolver_with(live_json: &str, reaper_json: &str) -> Resolver {
        let v = ActionVocab::bundled();
        let live = Preset::load(live_json, &v).unwrap();
        let reaper = Preset::load(reaper_json, &v).unwrap();
        let um = UserMap::load(
            r#"{"name":"m","base":"ableton-live","overrides":{"clip.split":"cmd+d"}}"#,
            &v,
        )
        .unwrap();
        let profile = Profile::build(&um, &live, reaper, &v).unwrap();
        Resolver::new(HashMap::from([("reaper".to_string(), profile)]))
    }
    const LIVE: &str = r#"{"daw":"ableton-live","version":"12","platform":"macos","actions":{
        "edit.undo":{"keys":"cmd+z"},"clip.split":{"keys":"cmd+e"},"track.new_audio":{"keys":"cmd+t"},
        "view.toggle_browser":{"keys":"cmd+alt+b"},"clip.consolidate":{"keys":"cmd+j"}}}"#;
    const REAPER: &str = r#"{"daw":"reaper","version":"7","platform":"macos","actions":{
        "edit.undo":{"keys":"cmd+z"},"clip.split":{"keys":"s"},"track.new_audio":{"keys":"cmd+shift+t"},
        "view.toggle_browser":{"fallback":{"type":"menu","path":["View","Media Explorer"]}},
        "clip.consolidate":{"unsupported":true}}}"#;
    fn resolver() -> Resolver {
        resolver_with(LIVE, REAPER)
    }
    /// Live keys on `cmd+m`, `tab`, `j`, `cmd+z`, `cmd+e`; Reaper has only undo (`cmd+z`) and split (`s`).
    fn setting_resolver(extra: &str) -> Resolver {
        let v = ActionVocab::bundled();
        let live = Preset::load(
            r#"{"daw":"ableton-live","version":"12","platform":"macos","actions":{
            "mode.toggle_midi_map":{"keys":"cmd+m"},"view.toggle_session_arrangement":{"keys":"tab"},
            "clip.consolidate":{"keys":"j"},"edit.undo":{"keys":"cmd+z"},"clip.split":{"keys":"cmd+e"}}}"#,
            &v,
        )
        .unwrap();
        let reaper = Preset::load(
            r#"{"daw":"reaper","version":"7","platform":"macos","actions":{
            "edit.undo":{"keys":"cmd+z"},"clip.split":{"keys":"s"}}}"#,
            &v,
        )
        .unwrap();
        let um = UserMap::load(&format!(r#"{{"name":"m","base":"ableton-live"{extra}}}"#), &v).unwrap();
        let profile = Profile::build(&um, &live, reaper, &v).unwrap();
        Resolver::new(HashMap::from([("reaper".to_string(), profile)]))
    }

    #[test]
    fn held_key_still_releases_after_replace_profiles() {
        let mut r = resolver(); // user key cmd+d = split, Reaper's native key is `s`
        assert_eq!(r.resolve(&down("cmd+d"), &env()), Outcome::Emit(chord("s")));
        // The user edits their map while the key is held: the new map has nothing for Reaper.
        r.replace_profiles(HashMap::new());
        assert_eq!(r.resolve(&up("cmd+d"), &env()), Outcome::Emit(chord("s")), "the native key must be released");
        // And the new (empty) set of profiles is in force for the next press.
        assert_eq!(r.resolve(&down("cmd+d"), &env()), Outcome::PassThrough);
    }

    fn repeat(s: &str) -> KeyInput {
        KeyInput { is_repeat: true, ..down(s) }
    }

    #[test]
    fn a_repeat_follows_the_decision_made_at_key_down_even_after_a_reload() {
        let mut r = resolver(); // user key cmd+d = split, Reaper's native key is `s`
        assert_eq!(r.resolve(&down("cmd+d"), &env()), Outcome::Emit(chord("s")));
        r.replace_profiles(HashMap::new());
        assert_eq!(r.resolve(&repeat("cmd+d"), &env()), Outcome::Emit(chord("s")), "no leak of the raw key");
        assert_eq!(r.resolve(&up("cmd+d"), &env()), Outcome::Emit(chord("s")));
    }

    #[test]
    fn a_repeat_keeps_its_decision_while_paused_or_after_the_daw_changes() {
        let mut r = resolver();
        assert_eq!(r.resolve(&down("cmd+d"), &env()), Outcome::Emit(chord("s")));
        let paused = Env { paused: true, ..env() };
        assert_eq!(r.resolve(&repeat("cmd+d"), &paused), Outcome::Emit(chord("s")));
        let elsewhere = Env { daw: Some("somewhere-else".into()), ..env() };
        assert_eq!(r.resolve(&repeat("cmd+d"), &elsewhere), Outcome::Emit(chord("s")));
    }

    #[test]
    fn a_repeat_of_a_swallowed_key_stays_swallowed() {
        let mut r = resolver();
        assert_eq!(r.resolve(&down("cmd+j"), &env()), Outcome::Unavailable(ActionId::new("clip.consolidate")));
        assert_eq!(r.resolve(&repeat("cmd+j"), &env()), Outcome::Suppress);
        assert_eq!(r.resolve(&up("cmd+j"), &env()), Outcome::Suppress);
    }

    #[test]
    fn pass_keys_let_a_swallowed_key_through() {
        let mut r = setting_resolver(r#","pass_keys":["cmd+m"]"#);
        assert_eq!(r.resolve(&down("cmd+m"), &env()), Outcome::PassThrough);
        assert_eq!(r.resolve(&up("cmd+m"), &env()), Outcome::PassThrough);
        assert_eq!(r.resolve(&down("j"), &env()), Outcome::Unavailable(ActionId::new("clip.consolidate")));
    }

    #[test]
    fn on_unavailable_pass_lets_every_unavailable_key_through() {
        let mut r = setting_resolver(r#","on_unavailable":"pass""#);
        for k in ["cmd+m", "j"] {
            assert_eq!(r.resolve(&down(k), &env()), Outcome::PassThrough, "{k} down");
            assert_eq!(r.resolve(&up(k), &env()), Outcome::PassThrough, "{k} up");
        }
    }

    #[test]
    fn swallow_keys_beat_the_plain_navigation_rule() {
        let mut r = setting_resolver(r#","swallow_keys":["tab"]"#);
        assert_eq!(
            r.resolve(&down("tab"), &env()),
            Outcome::Unavailable(ActionId::new("view.toggle_session_arrangement"))
        );
        assert_eq!(r.resolve(&up("tab"), &env()), Outcome::Suppress);
    }

    #[test]
    fn swallow_keys_beat_on_unavailable_pass() {
        let mut r = setting_resolver(r#","on_unavailable":"pass","swallow_keys":["cmd+m"]"#);
        assert_eq!(r.resolve(&down("cmd+m"), &env()), Outcome::Unavailable(ActionId::new("mode.toggle_midi_map")));
        assert_eq!(r.resolve(&down("j"), &env()), Outcome::PassThrough);
    }

    #[test]
    fn the_lists_do_not_touch_an_available_action() {
        let mut r = setting_resolver(r#","swallow_keys":["cmd+z","cmd+e"]"#);
        // Even listed in swallow_keys, undo (same key in both DAWs) is left alone and split still becomes Reaper's `s`.
        assert_eq!(r.resolve(&down("cmd+z"), &env()), Outcome::PassThrough);
        assert_eq!(r.resolve(&down("cmd+e"), &env()), Outcome::Emit(chord("s")));
    }

    #[test]
    fn passes_through_when_no_daw() {
        let env = Env { daw: None, ..env() };
        assert_eq!(resolver().resolve(&down("cmd+d"), &env), Outcome::PassThrough);
    }

    #[test]
    fn passes_through_when_paused() {
        let env = Env { paused: true, ..env() };
        assert_eq!(resolver().resolve(&down("cmd+d"), &env), Outcome::PassThrough);
    }

    #[test]
    fn passes_through_when_text_focus() {
        let env = Env { text_focus: true, ..env() };
        assert_eq!(resolver().resolve(&down("cmd+d"), &env), Outcome::PassThrough);
    }

    #[test]
    fn emits_native_chord_for_mapped_key() {
        assert_eq!(resolver().resolve(&down("cmd+d"), &env()), Outcome::Emit(chord("s")));
    }

    #[test]
    fn repeat_emits_again() {
        let mut r = resolver();
        r.resolve(&down("cmd+d"), &env());
        let rep = KeyInput { is_repeat: true, ..down("cmd+d") };
        assert_eq!(r.resolve(&rep, &env()), Outcome::Emit(chord("s")));
    }

    #[test]
    fn key_up_of_suppressed_down_is_suppressed() {
        let mut r = resolver();
        r.resolve(&down("cmd+d"), &env());
        // User released Cmd first, so the key-up chord has different modifiers.
        assert_eq!(r.resolve(&up("d"), &env()), Outcome::Emit(chord("s")));
        // Swallowed-with-no-output keys also get their key-up swallowed.
        r.resolve(&down("cmd+j"), &env());
        assert_eq!(r.resolve(&up("cmd+j"), &env()), Outcome::Suppress);
    }

    #[test]
    fn key_up_without_prior_down_passes_through() {
        assert_eq!(resolver().resolve(&up("cmd+d"), &env()), Outcome::PassThrough);
    }

    #[test]
    fn key_up_is_still_suppressed_after_pause_toggled_mid_press() {
        let mut r = resolver();
        r.resolve(&down("cmd+d"), &env());
        let paused = Env { paused: true, ..env() };
        assert_eq!(r.resolve(&up("cmd+d"), &paused), Outcome::Emit(chord("s")));
    }

    #[test]
    fn unmapped_key_passes_through() {
        assert_eq!(resolver().resolve(&down("cmd+shift+q"), &env()), Outcome::PassThrough);
    }

    #[test]
    fn unsupported_action_suppresses_without_emit() {
        let mut r = resolver();
        assert_eq!(r.resolve(&down("cmd+j"), &env()), Outcome::Unavailable(ActionId::new("clip.consolidate")));
        // Its key-up is swallowed silently so no stray key-up reaches the app.
        assert_eq!(r.resolve(&up("cmd+j"), &env()), Outcome::Suppress);
    }

    #[test]
    fn plain_navigation_keys_pass_through_when_the_action_is_unavailable() {
        // Live-only actions on Tab, Esc, Enter and the arrows must not take those keys away from the front DAW.
        let live = r#"{"daw":"ableton-live","version":"12","platform":"macos","actions":{
            "view.toggle_session_arrangement":{"keys":"tab"},"window.close_dialog":{"keys":"escape"},
            "session.launch_clip":{"keys":"enter"},"value.increment":{"keys":"up"},"loop.nudge_left":{"keys":"left"},
            "session.scenes_page_down":{"keys":"pagedown"},"mode.toggle_midi_map":{"keys":"cmd+m"},
            "midi.velocity_up":{"keys":"shift+up"},"clip.consolidate":{"keys":"j"}}}"#;
        let reaper = r#"{"daw":"reaper","version":"7","platform":"macos","actions":{}}"#;
        let mut r = resolver_with(live, reaper);
        for key in ["tab", "escape", "enter", "up", "left", "pagedown"] {
            assert_eq!(r.resolve(&down(key), &env()), Outcome::PassThrough, "{key} down");
            assert_eq!(r.resolve(&up(key), &env()), Outcome::PassThrough, "{key} up");
        }
        // Anything else, including a modified navigation key, is still swallowed with a notice.
        assert_eq!(r.resolve(&down("cmd+m"), &env()), Outcome::Unavailable(ActionId::new("mode.toggle_midi_map")));
        assert_eq!(r.resolve(&down("shift+up"), &env()), Outcome::Unavailable(ActionId::new("midi.velocity_up")));
        assert_eq!(r.resolve(&down("j"), &env()), Outcome::Unavailable(ActionId::new("clip.consolidate")));
    }

    #[test]
    fn menu_fallback_returns_run_fallback_once_not_on_repeat() {
        let mut r = resolver();
        let want = Outcome::RunFallback(Fallback::Menu { path: vec!["View".into(), "Media Explorer".into()] });
        assert_eq!(r.resolve(&down("cmd+alt+b"), &env()), want);
        let rep = KeyInput { is_repeat: true, ..down("cmd+alt+b") };
        assert_eq!(r.resolve(&rep, &env()), Outcome::Suppress);
    }

    #[test]
    fn context_scoped_binding_only_matches_that_context() {
        let live = LIVE.replace(r#""clip.split":{"keys":"cmd+e"}"#, r#""clip.split":{"keys":"cmd+e","context":"arrangement"}"#);
        let mut r = resolver_with(&live, REAPER);
        // The override cmd+d inherits the base binding's context.
        let mut e = env();
        assert_eq!(r.resolve(&down("cmd+d"), &e), Outcome::PassThrough);
        e.context = Some("mixer".into());
        assert_eq!(r.resolve(&down("cmd+d"), &e), Outcome::PassThrough);
        e.context = Some("arrangement".into());
        assert_eq!(r.resolve(&down("cmd+d"), &e), Outcome::Emit(chord("s")));
    }

    #[test]
    fn a_target_key_that_works_in_one_window_only_is_not_sent_elsewhere() {
        // `s` splits only in the arrangement there: anywhere else it may do something different.
        let reaper = REAPER.replace(r#""clip.split":{"keys":"s"}"#, r#""clip.split":{"keys":"s","context":"arrangement"}"#);
        let mut r = resolver_with(LIVE, &reaper);
        assert_eq!(r.resolve(&down("cmd+d"), &env()), Outcome::Unavailable(ActionId::new("clip.split")));
        assert_eq!(r.resolve(&up("cmd+d"), &env()), Outcome::Suppress);
        let there = Env { context: Some("arrangement".into()), ..env() };
        assert_eq!(r.resolve(&down("cmd+d"), &there), Outcome::Emit(chord("s")));
    }

    #[test]
    fn a_window_scoped_target_key_that_is_the_pressed_key_is_left_alone() {
        let reaper = REAPER.replace(r#""clip.split":{"keys":"s"}"#, r#""clip.split":{"keys":"cmd+d","context":"arrangement"}"#);
        assert_eq!(resolver_with(LIVE, &reaper).resolve(&down("cmd+d"), &env()), Outcome::PassThrough);
    }

    #[test]
    fn stale_suppressed_entry_does_not_swallow_a_later_plain_key_up() {
        let mut r = resolver();
        // Hold cmd+d in Reaper; the key-up never reaches us (tap timed out, etc.).
        r.resolve(&down("cmd+d"), &env());
        // Later the user types a plain `d` in a non-DAW app.
        let elsewhere = Env { daw: None, ..env() };
        assert_eq!(r.resolve(&down("d"), &elsewhere), Outcome::PassThrough);
        assert_eq!(r.resolve(&up("d"), &elsewhere), Outcome::PassThrough);
    }

    #[test]
    fn identity_mapping_passes_through_untouched() {
        // cmd+z is the same key in Live (user's base) and Reaper (target).
        let mut r = resolver();
        assert_eq!(r.resolve(&down("cmd+z"), &env()), Outcome::PassThrough);
        assert_eq!(r.resolve(&up("cmd+z"), &env()), Outcome::PassThrough);
    }

    #[test]
    fn is_mapped_reports_only_keys_that_resolve_to_an_action() {
        let r = resolver();
        assert!(r.is_mapped("reaper", &chord("cmd+d"), None));
        assert!(!r.is_mapped("reaper", &chord("cmd+shift+q"), None));
        assert!(!r.is_mapped("logic-pro", &chord("cmd+d"), None));
    }

    #[test]
    fn take_held_returns_native_keys_still_down_and_forgets_them() {
        let mut r = resolver();
        assert_eq!(r.resolve(&down("cmd+d"), &env()), Outcome::Emit(chord("s")));
        assert_eq!(r.take_held(), vec![(chord("cmd+d").key, chord("s"))]);
        assert!(r.take_held().is_empty(), "taken once");
        assert_eq!(r.resolve(&up("cmd+d"), &env()), Outcome::PassThrough, "the old decision is gone");
    }

    #[test]
    fn take_held_skips_keys_swallowed_without_a_native_key() {
        let mut r = resolver();
        // A menu fallback and an unavailable action swallow the key but hold no native key.
        r.resolve(&down("cmd+alt+b"), &env());
        r.resolve(&down("cmd+j"), &env());
        assert!(r.take_held().is_empty());
    }

    /// Shift and the `=` key on a US keyboard, with Cmd: it types `+`.
    fn cmd_plus_on_us(is_down: bool) -> KeyInput {
        KeyInput { chord: Some(chord("cmd+shift+equal")), shifted: Some(chord("cmd+plus")), is_down, is_repeat: false, synthetic: false }
    }

    #[test]
    fn a_key_typed_with_shift_matches_the_character_it_types() {
        let live = LIVE.replace(r#""edit.undo":{"keys":"cmd+z"}"#, r#""edit.undo":{"keys":"cmd+plus"}"#);
        let mut r = resolver_with(&live, REAPER);
        assert!(r.is_mapped_input("reaper", &cmd_plus_on_us(true), None));
        assert_eq!(r.resolve(&cmd_plus_on_us(true), &env()), Outcome::Emit(chord("cmd+z")));
        // Shift is already up when the key comes up: the native key is released all the same.
        assert_eq!(r.resolve(&up("cmd+equal"), &env()), Outcome::Emit(chord("cmd+z")));
    }

    #[test]
    fn the_key_with_shift_spelled_out_wins_over_the_character_it_types() {
        let live = LIVE
            .replace(r#""edit.undo":{"keys":"cmd+z"}"#, r#""edit.undo":{"keys":"cmd+plus"}"#)
            .replace(r#""track.new_audio":{"keys":"cmd+t"}"#, r#""track.new_audio":{"keys":"cmd+shift+equal"}"#);
        assert_eq!(resolver_with(&live, REAPER).resolve(&cmd_plus_on_us(true), &env()), Outcome::Emit(chord("cmd+shift+t")));
    }

    #[test]
    fn a_key_typed_with_shift_is_left_alone_when_the_daw_has_the_same_key() {
        let live = LIVE.replace(r#""edit.undo":{"keys":"cmd+z"}"#, r#""edit.undo":{"keys":"cmd+plus"}"#);
        let reaper = REAPER.replace(r#""edit.undo":{"keys":"cmd+z"}"#, r#""edit.undo":{"keys":"cmd+plus"}"#);
        assert_eq!(resolver_with(&live, &reaper).resolve(&cmd_plus_on_us(true), &env()), Outcome::PassThrough);
    }

    #[test]
    fn lone_modifier_passes_through() {
        let input = KeyInput { chord: None, shifted: None, is_down: true, is_repeat: false, synthetic: false };
        assert_eq!(resolver().resolve(&input, &env()), Outcome::PassThrough);
    }
}
