//! The bundled data, end to end: a user whose keys are Live's, pressing them while Reaper is in front.

use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::chord::Chord;
use mapper_core::preset::{Binding, Preset};
use mapper_core::resolver::{Env, KeyInput, Outcome, Resolver};
use mapper_core::usermap::{Profile, UserMap};
use std::collections::HashMap;

fn presets() -> (Preset, Preset) {
    let all = all_presets();
    (all[0].clone(), all[1].clone())
}

/// Live, Reaper, Logic Pro, Pro Tools, Cubase, Studio Pro, FL Studio, Bitwig Studio, Reason (in that order).
fn all_presets() -> Vec<Preset> {
    let v = ActionVocab::bundled();
    [
        include_str!("../../../data/presets/ableton-live/macos.json"),
        include_str!("../../../data/presets/reaper/macos.json"),
        include_str!("../../../data/presets/logic-pro/macos.json"),
        include_str!("../../../data/presets/pro-tools/macos.json"),
        include_str!("../../../data/presets/cubase/macos.json"),
        include_str!("../../../data/presets/studio-pro/macos.json"),
        include_str!("../../../data/presets/fl-studio/macos.json"),
        include_str!("../../../data/presets/bitwig/macos.json"),
        include_str!("../../../data/presets/reason/macos.json"),
    ]
    .iter()
    .map(|j| Preset::load(j, &v).unwrap())
    .collect()
}

fn resolver_for(base: &Preset, target: &Preset) -> Resolver {
    let v = ActionVocab::bundled();
    let um = UserMap::load(&format!(r#"{{"name":"x","base":"{}"}}"#, base.daw), &v).unwrap();
    let profile = Profile::build(&um, base, target.clone(), &v).unwrap_or_else(|e| panic!("{} -> {}: {e}", base.daw, target.daw));
    Resolver::new(HashMap::from([(target.daw.clone(), profile)]))
}

fn resolver_live_keys_in_reaper() -> Resolver {
    let all = all_presets();
    resolver_for(&all[0], &all[1])
}

fn press(r: &mut Resolver, chord: Chord) -> Outcome {
    press_in(r, "reaper", chord)
}

fn press_in(r: &mut Resolver, daw: &str, chord: Chord) -> Outcome {
    let env = Env { daw: Some(daw.into()), ..Env::default() };
    let down = KeyInput { chord: Some(chord), shifted: None, is_down: true, is_repeat: false, synthetic: false };
    let out = r.resolve(&down, &env);
    let up = KeyInput { is_down: false, ..down };
    r.resolve(&up, &env); // release, so the next press starts clean
    out
}

fn chord(s: &str) -> Chord {
    Chord::parse(s).unwrap()
}

#[test]
fn every_global_key_resolves_in_every_other_daw() {
    let all = all_presets();
    let mut checked = 0;
    for base in &all {
        for target in all.iter().filter(|t| t.daw != base.daw) {
            let mut r = resolver_for(base, target);
            for (action, binding) in &base.actions {
                let Binding::Keys { chord: key, context: None } = binding else { continue };
                let expected = match target.actions.get(action) {
                    Some(Binding::Keys { chord: native, .. }) if native == key => Outcome::PassThrough,
                    Some(Binding::Keys { chord: native, context: None }) => Outcome::Emit(*native),
                    Some(Binding::Fallback(f)) => Outcome::RunFallback(f.clone()),
                    // Plain navigation keys (Tab, arrows, Enter, Esc, ...) are left alone, never swallowed.
                    // A native key that works in one window only counts as unavailable.
                    Some(Binding::Keys { .. } | Binding::Unsupported { .. }) | None if key.stays_with_the_daw() => Outcome::PassThrough,
                    Some(Binding::Keys { .. } | Binding::Unsupported { .. }) | None => Outcome::Unavailable(action.clone()),
                };
                assert_eq!(
                    press_in(&mut r, &target.daw, *key),
                    expected,
                    "{action}: {} key {key} while {} is in front",
                    base.daw,
                    target.daw
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 1500, "only {checked} global keys were checked");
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
    // Cmd+M is Live's MIDI map mode; Reaper has nothing for it, and its own Cmd+M (mixer) must not fire.
    assert_eq!(press(&mut r, chord("cmd+m")), Outcome::Unavailable(ActionId::new("mode.toggle_midi_map")));
    // Tab is Live's Session/Arrangement toggle, but a plain navigation key stays Reaper's.
    assert_eq!(press(&mut r, chord("tab")), Outcome::PassThrough);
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
    assert_eq!(press(&mut r, chord("enter")), Outcome::PassThrough);
}

#[test]
fn every_ordered_pair_of_daws_builds_a_profile() {
    let all = all_presets();
    for base in &all {
        for target in all.iter().filter(|t| t.daw != base.daw) {
            resolver_for(base, target);
        }
    }
}

#[test]
fn a_shared_action_sends_logics_own_key() {
    let all = all_presets();
    let mut r = resolver_for(&all[1], &all[2]); // Reaper keys, Logic in front
    // Split: Reaper `s` -> Logic Cmd+T (Apple: "Split Regions/Events at Playhead Position").
    assert_eq!(press_in(&mut r, "logic-pro", chord("s")), Outcome::Emit(chord("cmd+t")));
}

#[test]
fn a_logic_only_key_is_swallowed_in_live_and_reaper() {
    let all = all_presets();
    // Logic's "Create Marker" is Option+' ; Live has no such action, so the key is swallowed with a notice.
    let mut r = resolver_for(&all[2], &all[0]);
    assert_eq!(
        press_in(&mut r, "ableton-live", chord("alt+quote")),
        Outcome::Unavailable(ActionId::new("marker.insert"))
    );
    let mut r = resolver_for(&all[2], &all[1]);
    // "Go to Left Locator" (Control-Shift-Comma) is Logic-only: Reaper has no such action.
    assert_eq!(
        press_in(&mut r, "reaper", chord("ctrl+shift+comma")),
        Outcome::Unavailable(ActionId::new("loop.go_to_start"))
    );
}

#[test]
fn review_fixes_pin_the_right_reaper_commands_and_keys() {
    let table: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/export/reaper_actions.json")).unwrap();
    let cmd = |a: &str| table["actions"][a].as_u64();
    // Live's Follow = Reaper "Toggle auto-view-scroll during playback"; Delete Time closes the gap.
    assert_eq!(cmd("view.toggle_follow"), Some(40036));
    assert_eq!(cmd("time.delete"), Some(40201));
    // Different scope or meaning: never share an ID (or a Reaper command) with a near match.
    assert_eq!(cmd("edit.rename"), None);
    let (live, _) = presets();
    for a in ["comping.show_take_lanes", "transport.continue_play"] {
        assert!(live.actions.contains_key(&ActionId::new(a)), "{a} should be its own action");
    }
    // `0` is Live's one "deactivate" function: the global key belongs to the item action.
    assert!(matches!(live.actions.get(&ActionId::new("clip.toggle_mute")), Some(Binding::Keys { context: None, .. })));
    assert!(matches!(live.actions.get(&ActionId::new("track.mute")), Some(Binding::Keys { context: Some(_), .. })));
}

#[test]
fn review_fixes_logic_keys_hold_the_right_actions() {
    let logic = &all_presets()[2];
    let key = |a: &str| match logic.actions.get(&ActionId::new(a)) {
        Some(Binding::Keys { chord, context }) => Some((chord.to_string(), context.clone())),
        _ => None,
    };
    // Shift+Up/Down extend the track selection (shared with Reaper); the MIDI note pickers are window-scoped.
    assert_eq!(key("track.extend_to_next"), Some(("shift+down".into(), None)));
    assert_eq!(key("track.extend_to_previous"), Some(("shift+up".into(), None)));
    assert!(matches!(key("midi.select_lowest"), Some((_, Some(_)))));
    assert!(matches!(key("midi.select_highest"), Some((_, Some(_)))));
    // Same function as Live and Reaper: Bounce = Render/Export, waveform zoom = peaks zoom, track zoom = track height.
    assert_eq!(key("file.render"), Some(("cmd+b".into(), None)));
    assert!(key("view.peaks_zoom_in").is_some() && key("view.peaks_zoom_out").is_some());
    assert!(key("view.track_height_increase").is_some() && key("view.track_height_decrease").is_some());
    // The Tool Menu letters only work while the Tool menu is open: they must not hold plain global keys.
    let vocab = ActionVocab::bundled();
    assert!(vocab.all().all(|d| !d.id.0.starts_with("tool.")), "tool.* actions should be gone");
}

#[test]
fn a_pass_key_reaches_the_front_daw() {
    let presets = all_presets();
    let um = UserMap::load(
        r#"{"name":"m","base":"ableton-live","pass_keys":["cmd+m"]}"#,
        &ActionVocab::bundled(),
    )
    .unwrap();
    let profile = Profile::build(&um, &presets[0], presets[1].clone(), &ActionVocab::bundled()).unwrap();
    let mut r = Resolver::new(std::collections::HashMap::from([(presets[1].daw.clone(), profile)]));
    // Without the setting Cmd+M (Live's MIDI map mode) is swallowed in Reaper; with it, Reaper keeps its own Cmd+M.
    assert_eq!(press_in(&mut r, &presets[1].daw, chord("cmd+m")), Outcome::PassThrough);
}

#[test]
fn a_shared_action_sends_pro_tools_own_key_and_back() {
    let all = all_presets();
    let (live, pro_tools) = (&all[0], &all[3]);
    // Loop toggle: Live Cmd+L -> Pro Tools Cmd+Shift+L (Avid: "Loop playback toggle"), and back.
    let mut r = resolver_for(live, pro_tools);
    assert_eq!(press_in(&mut r, "pro-tools", chord("cmd+l")), Outcome::Emit(chord("cmd+shift+l")));
    let mut r = resolver_for(pro_tools, live);
    assert_eq!(press_in(&mut r, "ableton-live", chord("cmd+shift+l")), Outcome::Emit(chord("cmd+l")));
}

#[test]
fn a_pro_tools_only_key_is_swallowed_in_live() {
    let all = all_presets();
    // Cmd+K is Pro Tools' "Pre/Post-Roll" toggle. Live has no such action, and its own Cmd+K must not fire.
    let mut r = resolver_for(&all[3], &all[0]);
    assert_eq!(
        press_in(&mut r, "ableton-live", chord("cmd+k")),
        Outcome::Unavailable(ActionId::new("transport.toggle_pre_post_roll"))
    );
}

#[test]
fn pro_tools_window_scoped_keys_never_reach_the_daw_in_front() {
    let pro_tools = &all_presets()[3];
    // Dashboard keys (Cmd+B toggles the bit depth there) are stored with their window and stay inert.
    assert!(matches!(
        pro_tools.actions.get(&ActionId::new("dashboard.toggle_bit_depth")),
        Some(Binding::Keys { context: Some(c), .. }) if c == "dashboard"
    ));
    // The plain arrow keys of the Dashboard list and the MIDI note editor are scoped too.
    for a in ["dashboard.list_up", "midi.select_next_note"] {
        assert!(
            matches!(pro_tools.actions.get(&ActionId::new(a)), Some(Binding::Keys { context: Some(_), .. })),
            "{a} must be window-scoped"
        );
    }
}

#[test]
fn lives_mixer_key_sends_pro_tools_mix_window_key() {
    let all = all_presets();
    // Live Cmd+Option+M (show/hide mixer) -> Pro Tools Cmd+= (Window > Mix, read from the menu of Pro Tools First 21.6).
    let mut r = resolver_for(&all[0], &all[3]);
    assert_eq!(press_in(&mut r, "pro-tools", chord("cmd+alt+m")), Outcome::Emit(chord("cmd+equal")));
}

/// One accepted match per group of functions; the whole list is in docs/reviews/2026-12-23-action-matches.md.
#[test]
fn reviewed_matches_send_the_other_daws_key() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("ableton-live", "cmd+shift+r", "pro-tools", "cmd+alt+b"), // render / bounce mix
        ("ableton-live", "z", "reaper", "cmd+pageup"),             // zoom to selection
        ("logic-pro", "p", "ableton-live", "cmd+alt+3"),           // piano roll / clip view
        ("reaper", "x", "pro-tools", "cmd+f"),                     // crossfade / fades
        ("pro-tools", "cmd+g", "logic-pro", "ctrl+cmd+g"),         // mix group
        ("pro-tools", "cmd+alt+shift+n", "logic-pro", "shift+cmd+g"), // folder / track stack
    ] {
        let mut r = resolver_for(get(from), get(to));
        match press_in(&mut r, to, chord(key)) {
            Outcome::Emit(c) => assert_eq!(c, chord(want), "{from} {key} in {to}"),
            other => panic!("{from} {key} in {to}: {other:?}"),
        }
    }
}

#[test]
fn a_pro_tools_mix_group_is_not_a_live_group_track() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    let mut r = resolver_for(get("pro-tools"), get("ableton-live"));
    let out = press_in(&mut r, "ableton-live", chord("cmd+g"));
    assert!(!matches!(out, Outcome::Emit(_) | Outcome::PassThrough), "{out:?}");
}

/// Cmd+Q is a macOS key, so a DAW's own shortcut guide may not list it. Without it in the preset the app would
/// swallow the key and the DAW could not be quit from the keyboard.
#[test]
fn cmd_q_quits_every_daw_whatever_the_base() {
    let all = all_presets();
    for from in &all {
        for to in &all {
            let out = press_in(&mut resolver_for(from, to), &to.daw, chord("cmd+q"));
            assert_eq!(out, Outcome::PassThrough, "{} keys in {}", from.daw, to.daw);
        }
        assert!(matches!(from.actions[&ActionId::new("file.quit_app")], Binding::Keys { .. }), "{}", from.daw);
    }
}

/// Keys from Steinberg's Cubase Pro 16 manual, against the other DAWs in both directions.
#[test]
fn cubase_keys_reach_the_other_daws_and_back() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("cubase", "alt+x", "ableton-live", "cmd+e"),        // split at cursor
        ("ableton-live", "cmd+e", "cubase", "alt+x"),
        ("cubase", "j", "logic-pro", "cmd+g"),               // snap
        ("logic-pro", "k", "cubase", "c"),                   // metronome
        ("reaper", "3", "cubase", "shift+3"),                // go to marker 3
        ("cubase", "f3", "pro-tools", "cmd+equal"),          // mixer
        ("ableton-live", "cmd+plus", "cubase", "h"),         // zoom in
        ("logic-pro", "ctrl+alt+cmd+d", "cubase", "cmd+shift+d"), // track alternative / track version
    ] {
        let mut r = resolver_for(get(from), get(to));
        match press_in(&mut r, to, chord(key)) {
            Outcome::Emit(c) => assert_eq!(c, chord(want), "{from} {key} in {to}"),
            other => panic!("{from} {key} in {to}: {other:?}"),
        }
    }
}

/// Cubase has Record, Cycle and Go to Project Start only on the numeric keypad.
#[test]
fn cubase_keypad_functions_work_from_and_to_the_other_daws() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("ableton-live", "f9", "cubase", "nummultiply"), // record
        ("ableton-live", "cmd+l", "cubase", "numdivide"), // loop
        ("logic-pro", "enter", "cubase", "numdecimal"),  // go to start
        ("cubase", "nummultiply", "ableton-live", "f9"),
        ("cubase", "numdivide", "reaper", "r"),
        ("cubase", "cmd+num1", "ableton-live", "cmd+f10"), // left locator / loop start
    ] {
        assert_eq!(press_in(&mut resolver_for(get(from), get(to)), to, chord(key)), Outcome::Emit(chord(want)), "{from} {key} in {to}");
    }
}

#[test]
fn typing_numbers_on_the_keypad_keeps_working() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    // No action in Live for these Cubase keys, so Live gets the number.
    let mut r = resolver_for(get("cubase"), get("ableton-live"));
    for key in ["num0", "num1", "num2", "num3", "num9", "numenter"] {
        assert_eq!(press_in(&mut r, "ableton-live", chord(key)), Outcome::PassThrough, "{key}");
    }
    // With the keys of a DAW whose preset has no keypad keys, the keypad is never touched.
    let mut r = resolver_for(get("ableton-live"), get("cubase"));
    for key in ["num1", "nummultiply", "cmd+num1"] {
        assert_eq!(press_in(&mut r, "cubase", chord(key)), Outcome::PassThrough, "{key}");
    }
}

/// Keys from Fender's Studio Pro 8 sheet and manual, against the other DAWs in both directions.
#[test]
fn studio_pro_keys_reach_the_other_daws_and_back() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("studio-pro", "alt+x", "ableton-live", "cmd+e"), // split at cursor
        ("ableton-live", "cmd+e", "studio-pro", "alt+x"),
        ("ableton-live", "cmd+d", "studio-pro", "d"),     // duplicate
        ("ableton-live", "f9", "studio-pro", "nummultiply"), // record
        ("studio-pro", "n", "logic-pro", "cmd+g"),        // snap
        ("reaper", "3", "studio-pro", "num5"),            // marker 3 is keypad 5 in Studio Pro
        ("studio-pro", "y", "reaper", "m"),               // insert marker
        ("cubase", "f3", "studio-pro", "f3"),             // mixer: the same key
    ] {
        let mut r = resolver_for(get(from), get(to));
        let want = if key == want { Outcome::PassThrough } else { Outcome::Emit(chord(want)) };
        assert_eq!(press_in(&mut r, to, chord(key)), want, "{from} {key} in {to}");
    }
}

/// Cmd+Tab switches apps on a Mac. Reaper lists it for its docker tabs, but with Reaper's keys it must still switch
/// apps when another DAW is in front.
#[test]
fn the_app_switcher_keys_are_never_swallowed() {
    let all = all_presets();
    for base in &all {
        for front in &all {
            let mut r = resolver_for(base, front);
            for key in ["cmd+tab", "cmd+shift+tab"] {
                assert_eq!(press_in(&mut r, &front.daw, chord(key)), Outcome::PassThrough, "{} keys, {} in front: {key}", base.daw, front.daw);
            }
        }
    }
}

/// Keys from the FL Studio manual, against the other DAWs in both directions.
#[test]
fn fl_studio_keys_reach_the_other_daws_and_back() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("ableton-live", "cmd+z", "fl-studio", "cmd+alt+z"), // step by step: FL's Cmd+Z would redo the second time
        ("ableton-live", "f9", "fl-studio", "r"),            // record
        ("ableton-live", "cmd+d", "fl-studio", "cmd+b"),     // duplicate
        ("ableton-live", "cmd+alt+m", "fl-studio", "f9"),    // mixer
        ("fl-studio", "f9", "ableton-live", "cmd+alt+m"),
        ("fl-studio", "cmd+m", "logic-pro", "k"),            // metronome
        ("fl-studio", "shift+q", "cubase", "q"),             // quantize
    ] {
        assert_eq!(press_in(&mut resolver_for(get(from), get(to)), to, chord(key)), Outcome::Emit(chord(want)), "{from} {key} in {to}");
    }
    // In FL Studio Esc closes a window. In another DAW it must stay Esc and never close the project window.
    for front in all.iter().filter(|p| p.daw != "fl-studio") {
        for key in ["escape", "cmd+z"] {
            let got = press_in(&mut resolver_for(get("fl-studio"), front), &front.daw, chord(key));
            assert_eq!(got, Outcome::PassThrough, "{key} in {}", front.daw);
        }
    }
    // The Mixer's `s` (solo) is another tool in the Playlist, so it is not sent.
    let got = press_in(&mut resolver_for(get("pro-tools"), get("fl-studio")), "fl-studio", chord("shift+s"));
    assert_eq!(got, Outcome::Unavailable(ActionId::new("track.solo")));
}

/// Keys from the Shortcuts page of Bitwig Studio 6, against the other DAWs.
#[test]
fn bitwig_keys_reach_the_other_daws_and_back() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("ableton-live", "cmd+2", "bitwig", "comma"),          // a wider grid
        ("ableton-live", "cmd+alt+b", "bitwig", "alt+b"),      // browser
        ("ableton-live", "alt+shift+f", "bitwig", "shift+f"),  // follow
        ("bitwig", "s", "ableton-live", "cmd+4"),              // snap
        ("bitwig", "shift+down", "reaper", "cmd+alt+shift+down"),
        ("reaper", "s", "bitwig", "cmd+e"),                    // split
        ("fl-studio", "cmd+b", "bitwig", "cmd+d"),             // duplicate
        ("ableton-live", "o", "bitwig", "c"),                  // metronome
        ("ableton-live", "cmd+u", "bitwig", "q"),              // quantize
        ("ableton-live", "cmd+t", "bitwig", "cmd+shift+t"),    // new audio track
        ("cubase", "5", "bitwig", "6"),                        // eraser: 4 in Bitwig 5
        ("bitwig", "m", "ableton-live", "cmd+alt+m"),          // mixer
    ] {
        assert_eq!(press_in(&mut resolver_for(get(from), get(to)), to, chord(key)), Outcome::Emit(chord(want)), "{from} {key} in {to}");
    }
    for key in ["cmd+h", "cmd+shift+x", "cmd+z", "cmd+shift+z", "cmd+s", "cmd+shift+s", "cmd+n", "cmd+o", "cmd+comma"] {
        let got = press_in(&mut resolver_for(get("ableton-live"), get("bitwig")), "bitwig", chord(key));
        assert_eq!(got, Outcome::PassThrough, "{key}");
    }
}

/// Keys from the Reason 14 manual, against the other DAWs in both directions.
#[test]
fn reason_keys_reach_the_other_daws_and_back() {
    let all = all_presets();
    let get = |id: &str| all.iter().find(|p| p.daw == id).unwrap();
    for (from, key, to, want) in [
        ("ableton-live", "f9", "reason", "cmd+enter"),        // record: works without a keypad
        ("ableton-live", "cmd+e", "reason", "alt+x"),         // split: Cmd+E creates an effect in Reason
        ("ableton-live", "cmd+u", "reason", "cmd+k"),         // quantize
        ("ableton-live", "cmd+plus", "reason", "h"),          // zoom in: Cmd and + needs Shift on many layouts
        ("ableton-live", "cmd+shift+z", "reason", "cmd+y"),   // redo
        ("ableton-live", "cmd+alt+m", "reason", "f5"),        // mixer
        ("cubase", "num0", "reason", "shift+enter"),          // stop
        ("logic-pro", "shift+cmd+period", "reason", "alt+down"), // loop to the right: the page gives the down arrow
        ("reason", "alt+x", "ableton-live", "cmd+e"),
        ("reason", "c", "logic-pro", "k"),                    // metronome
        ("reason", "e", "bitwig", "6"),                       // eraser
    ] {
        assert_eq!(press_in(&mut resolver_for(get(from), get(to)), to, chord(key)), Outcome::Emit(chord(want)), "{from} {key} in {to}");
    }
    for key in ["cmd+z", "cmd+s", "cmd+q", "cmd+h", "cmd+d", "cmd+t", "cmd+comma"] {
        let got = press_in(&mut resolver_for(get("ableton-live"), get("reason")), "reason", chord(key));
        assert_eq!(got, Outcome::PassThrough, "{key}");
    }
}

/// Esc closes dialogs everywhere, so no DAW's keys may turn it into something else.
#[test]
fn escape_is_never_replaced_by_another_key() {
    let all = all_presets();
    for from in &all {
        for to in &all {
            let out = press_in(&mut resolver_for(from, to), &to.daw, chord("escape"));
            assert!(!matches!(out, Outcome::Emit(_)), "{} keys in {}: {out:?}", from.daw, to.daw);
        }
    }
}
