//! The bundled data, end to end: a user whose keys are Live's, pressing them while Reaper is in front.

use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::chord::Chord;
use mapper_core::preset::{Binding, Preset};
use mapper_core::resolver::{Env, KeyInput, Outcome, Resolver};
use mapper_core::usermap::{Profile, UserMap};
use std::collections::HashMap;

fn presets() -> (Preset, Preset) {
    let v = ActionVocab::bundled();
    (
        Preset::load(include_str!("../../../data/presets/ableton-live/macos.json"), &v).unwrap(),
        Preset::load(include_str!("../../../data/presets/reaper/macos.json"), &v).unwrap(),
    )
}

fn resolver_live_keys_in_reaper() -> Resolver {
    let v = ActionVocab::bundled();
    let (live, reaper) = presets();
    let um = UserMap::load(r#"{"name":"live-keys","base":"ableton-live"}"#, &v).unwrap();
    let profile = Profile::build(&um, &live, reaper, &v).unwrap();
    Resolver::new(HashMap::from([("reaper".to_string(), profile)]))
}

fn press(r: &mut Resolver, chord: Chord) -> Outcome {
    let env = Env { daw: Some("reaper".into()), ..Env::default() };
    let down = KeyInput { chord: Some(chord), is_down: true, is_repeat: false, synthetic: false };
    let out = r.resolve(&down, &env);
    let up = KeyInput { is_down: false, ..down };
    r.resolve(&up, &env); // release, so the next press starts clean
    out
}

fn chord(s: &str) -> Chord {
    Chord::parse(s).unwrap()
}

#[test]
fn every_live_global_key_resolves_in_reaper_to_the_right_thing() {
    let (live, reaper) = presets();
    let mut r = resolver_live_keys_in_reaper();
    let mut checked = 0;
    for (action, binding) in &live.actions {
        let Binding::Keys { chord: key, context: None } = binding else { continue };
        let expected = match reaper.actions.get(action) {
            Some(Binding::Keys { chord: native, .. }) if native == key => Outcome::PassThrough,
            Some(Binding::Keys { chord: native, .. }) => Outcome::Emit(*native),
            Some(Binding::Fallback(f)) => Outcome::RunFallback(f.clone()),
            Some(Binding::Unsupported { .. }) | None => Outcome::Unavailable(action.clone()),
        };
        assert_eq!(press(&mut r, *key), expected, "{action}: Live key {key} while Reaper is in front");
        checked += 1;
    }
    assert!(checked > 150, "only {checked} global Live keys were checked");
}

#[test]
fn a_shared_action_sends_reapers_own_key() {
    let mut r = resolver_live_keys_in_reaper();
    assert_eq!(press(&mut r, chord("cmd+e")), Outcome::Emit(chord("s")), "split: Live cmd+e -> Reaper s");
    assert_eq!(press(&mut r, chord("cmd+shift+i")), Outcome::Unavailable(ActionId::new("transient.insert")));
}

#[test]
fn a_live_only_key_is_swallowed_with_a_notice_not_sent_on() {
    let mut r = resolver_live_keys_in_reaper();
    // Tab toggles Session/Arrangement View in Live; Reaper has nothing for it (its own Tab is a different action).
    assert_eq!(press(&mut r, chord("tab")), Outcome::Unavailable(ActionId::new("view.toggle_session_arrangement")));
}

#[test]
fn view_scoped_keys_stay_inert_and_the_global_action_wins() {
    let (live, _) = presets();
    // Live uses Enter to launch a clip (Session View only) and to load a browser item (global here).
    assert!(matches!(
        live.actions.get(&ActionId::new("session.launch_clip")),
        Some(Binding::Keys { context: Some(c), .. }) if c == "session"
    ));
    let mut r = resolver_live_keys_in_reaper();
    assert_eq!(press(&mut r, chord("enter")), Outcome::Unavailable(ActionId::new("browser.load_selected_device")));
}

#[test]
fn a_reaper_user_can_target_live_and_every_pair_builds() {
    let v = ActionVocab::bundled();
    let (live, reaper) = presets();
    for (base, target) in [(&reaper, &live), (&live, &reaper)] {
        let um = UserMap::load(&format!(r#"{{"name":"x","base":"{}"}}"#, base.daw), &v).unwrap();
        Profile::build(&um, base, target.clone(), &v).unwrap_or_else(|e| panic!("{} -> {}: {e}", base.daw, target.daw));
    }
}
