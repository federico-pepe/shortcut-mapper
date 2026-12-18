//! The original 30 Logic Pro keys (from the first preset, before full coverage) must not change.
//! Source for each: Apple's Logic Pro User Guide key command tables.

use mapper_core::actions::{ActionId, ActionVocab};
use mapper_core::preset::{Binding, Preset};

const LEGACY: &[(&str, &str)] = &[
    ("transport.play_stop", "space"),
    ("transport.record", "r"),
    ("transport.loop_toggle", "c"),
    ("transport.rewind", "enter"),
    ("transport.metronome_toggle", "k"),
    ("track.new_audio", "cmd+alt+a"),
    ("track.new_midi", "cmd+alt+s"),
    ("track.delete", "cmd+backspace"),
    ("track.duplicate", "cmd+d"),
    ("track.mute", "m"),
    ("track.solo", "s"),
    ("track.arm", "ctrl+r"),
    ("clip.split", "cmd+t"),
    ("clip.duplicate", "unsupported"),
    ("clip.delete", "unsupported"),
    ("clip.consolidate", "cmd+j"),
    ("clip.quantize", "q"),
    ("edit.undo", "cmd+z"),
    ("edit.redo", "cmd+shift+z"),
    ("edit.cut", "cmd+x"),
    ("edit.copy", "cmd+c"),
    ("edit.paste", "cmd+v"),
    ("edit.select_all", "cmd+a"),
    ("file.save", "cmd+s"),
    ("file.new", "cmd+n"),
    ("file.open", "cmd+o"),
    ("view.zoom_in", "cmd+right"),
    ("view.zoom_out", "cmd+left"),
    ("view.toggle_browser", "b"),
    ("view.toggle_mixer", "x"),
];

#[test]
fn legacy_thirty_logic_keys_are_unchanged_and_global() {
    let logic = Preset::load(include_str!("../../../data/presets/logic-pro/macos.json"), &ActionVocab::bundled()).unwrap();
    assert_eq!(LEGACY.len(), 30);
    for (id, want) in LEGACY {
        let got = match logic.actions.get(&ActionId::new(id)) {
            Some(Binding::Keys { chord, context: None }) => chord.to_string(),
            Some(Binding::Keys { chord, context: Some(c) }) => panic!("{id} is scoped to {c} ({chord})"),
            Some(Binding::Unsupported { .. }) => "unsupported".to_string(),
            other => panic!("{id}: {other:?}"),
        };
        assert_eq!(&got, want, "Logic key for {id}");
    }
}
