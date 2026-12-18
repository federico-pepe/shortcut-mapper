//! Posting tagged synthetic key events.

use crate::keymap::{flags_from_mods, key_to_keycode};
use crate::EVENT_TAG;
use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation, EventField};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use mapper_core::chord::Chord;
use mapper_platform::traits::Emitter;

pub struct MacEmitter;

/// Build (without posting) the tagged event for `chord`.
pub fn build_event(chord: Chord, is_down: bool, is_repeat: bool) -> Option<CGEvent> {
    // A private source keeps physically held modifiers out of the event; flags are explicit.
    let source = CGEventSource::new(CGEventSourceStateID::Private).ok()?;
    let event = CGEvent::new_keyboard_event(source, key_to_keycode(chord.key), is_down).ok()?;
    event.set_flags(CGEventFlags::from_bits_retain(flags_from_mods(chord.mods)));
    event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, EVENT_TAG);
    event.set_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT, is_repeat as i64);
    Some(event)
}

impl Emitter for MacEmitter {
    fn emit(&self, chord: Chord, is_down: bool, is_repeat: bool) {
        match build_event(chord, is_down, is_repeat) {
            Some(e) => e.post(CGEventTapLocation::HID),
            None => eprintln!("could not build key event for {chord}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::mods_from_flags;

    #[test]
    fn emitter_events_carry_tag_keycode_and_flags() {
        let chord = Chord::parse("cmd+shift+s").unwrap();
        let e = build_event(chord, true, false).expect("event builds without permissions");
        assert_eq!(e.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA), EVENT_TAG);
        assert_eq!(e.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE), 0x01);
        assert_eq!(mods_from_flags(e.get_flags().bits()), chord.mods);
    }

    #[test]
    fn repeat_flag_is_set_on_emitted_event() {
        let chord = Chord::parse("s").unwrap();
        let rep = build_event(chord, true, true).unwrap();
        let first = build_event(chord, true, false).unwrap();
        assert_eq!(rep.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT), 1);
        assert_eq!(first.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT), 0);
    }

    #[test]
    fn key_up_event_is_also_tagged() {
        let e = build_event(Chord::parse("s").unwrap(), false, false).unwrap();
        assert_eq!(e.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA), EVENT_TAG);
    }
}
