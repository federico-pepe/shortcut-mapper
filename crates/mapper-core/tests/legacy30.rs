//! The first 30 actions keep their keys. Values copied from the committed presets before the
//! full-coverage work. A change here needs a reason written next to the row.

use mapper_core::actions::ActionId;
use mapper_core::preset::{Binding, Preset};

/// (action, Live key or "unsupported", Reaper key or "unsupported")
const LEGACY: [(&str, &str, &str); 30] = [
    ("transport.play_stop", "space", "space"),
    ("transport.record", "f9", "cmd+r"),
    ("transport.loop_toggle", "cmd+l", "r"),
    ("transport.rewind", "home", "w"),
    ("transport.metronome_toggle", "o", "unsupported"),
    ("track.new_audio", "cmd+t", "cmd+t"),
    ("track.new_midi", "cmd+shift+t", "unsupported"),
    // Correction (full coverage): the Live manual lists Delete on a track title bar (context track_title_bar).
    ("track.delete", "backspace", "unsupported"),
    ("track.duplicate", "unsupported", "unsupported"),
    // Correction (full coverage): the Live manual lists 0 for "Deactivate Selected Track" (the track activator = mute).
    ("track.mute", "0", "unsupported"),
    ("track.solo", "s", "unsupported"),
    ("track.arm", "c", "unsupported"),
    ("clip.split", "cmd+e", "s"),
    ("clip.duplicate", "cmd+d", "cmd+d"),
    ("clip.delete", "backspace", "backspace"),
    // Reviewed match (2026-12-23, B1): Reaper's "Glue items within time selection" has a default key.
    ("clip.consolidate", "cmd+j", "cmd+shift+g"),
    ("clip.quantize", "cmd+u", "unsupported"),
    ("edit.undo", "cmd+z", "cmd+z"),
    ("edit.redo", "cmd+shift+z", "cmd+shift+z"),
    ("edit.cut", "cmd+x", "cmd+x"),
    ("edit.copy", "cmd+c", "cmd+c"),
    ("edit.paste", "cmd+v", "cmd+v"),
    ("edit.select_all", "cmd+a", "cmd+a"),
    ("file.save", "cmd+s", "cmd+s"),
    ("file.new", "cmd+n", "cmd+n"),
    ("file.open", "cmd+o", "cmd+o"),
    ("view.zoom_in", "cmd+plus", "up"),
    ("view.zoom_out", "cmd+minus", "down"),
    ("view.toggle_browser", "cmd+alt+b", "cmd+alt+x"),
    ("view.toggle_mixer", "cmd+alt+m", "cmd+m"),
];

fn shown(p: &Preset, id: &str) -> String {
    match p.actions.get(&ActionId::new(id)) {
        Some(Binding::Keys { chord, .. }) => chord.to_string(),
        Some(Binding::Unsupported { .. }) => "unsupported".to_string(),
        Some(Binding::Fallback(_)) => "fallback".to_string(),
        None => "missing".to_string(),
    }
}

#[test]
fn legacy_thirty_keep_their_keys() {
    let v = mapper_core::actions::ActionVocab::bundled();
    let live = Preset::load(include_str!("../../../data/presets/ableton-live/macos.json"), &v).unwrap();
    let reaper = Preset::load(include_str!("../../../data/presets/reaper/macos.json"), &v).unwrap();
    for (id, want_live, want_reaper) in LEGACY {
        assert_eq!(shown(&live, id), want_live, "Live key for {id}");
        assert_eq!(shown(&reaper, id), want_reaper, "Reaper key for {id}");
    }
}
