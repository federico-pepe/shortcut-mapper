//! Posting tagged synthetic key events.

use crate::keymap::flags_from_mods;
use crate::layout::{Layout, SharedLayout};
use crate::EVENT_TAG;
use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation, EventField};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use mapper_core::chord::{Chord, Mods};
use mapper_platform::traits::{EmitError, Emitter};

pub struct MacEmitter {
    layout: SharedLayout,
}

impl MacEmitter {
    pub fn new(layout: SharedLayout) -> MacEmitter {
        MacEmitter { layout }
    }
}

/// Build (without posting) the tagged event for `chord`.
pub fn build_event(
    chord: Chord,
    is_down: bool,
    is_repeat: bool,
    layout: &Layout,
    shift_fallback: bool,
) -> Result<CGEvent, EmitError> {
    // A private source keeps physically held modifiers out of the event; flags are explicit.
    let unavailable = || EmitError::KeyUnavailable(chord.key.name().to_string());
    let source = CGEventSource::new(CGEventSourceStateID::Private).map_err(|_| unavailable())?;
    let (keycode, needs_shift) = layout.keycode_for(chord.key).ok_or_else(unavailable)?;
    // Some DAWs read the added Shift as another shortcut: say so instead of sending it.
    if needs_shift && !shift_fallback {
        return Err(EmitError::NeedsShift(chord.key.name().to_string()));
    }
    let event = CGEvent::new_keyboard_event(source, keycode, is_down).map_err(|_| unavailable())?;
    // A character typed with Shift on this layout (Italian `=`) needs Shift added to the chord.
    let mods = if needs_shift { chord.mods | Mods::SHIFT } else { chord.mods };
    let mut flags = CGEventFlags::from_bits_retain(flags_from_mods(mods));
    if chord.key.is_keypad() {
        // A real keypad key carries this flag, and apps can use it to tell keypad 1 from the 1 above the letters.
        flags |= CGEventFlags::CGEventFlagNumericPad;
    }
    event.set_flags(flags);
    event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, EVENT_TAG);
    event.set_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT, is_repeat as i64);
    Ok(event)
}

impl Emitter for MacEmitter {
    fn emit(&self, chord: Chord, is_down: bool, is_repeat: bool, shift_fallback: bool) -> Result<(), EmitError> {
        let event = build_event(chord, is_down, is_repeat, &self.layout.snapshot(), shift_fallback)?;
        event.post(CGEventTapLocation::HID);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::mods_from_flags;
    use crate::layout::fixtures::{italian_pro, layout_from, US};

    #[test]
    fn emitter_events_carry_tag_keycode_and_flags() {
        let chord = Chord::parse("cmd+shift+s").unwrap();
        let e = build_event(chord, true, false, &layout_from(US), true).expect("event builds without permissions");
        assert_eq!(e.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA), EVENT_TAG);
        assert_eq!(e.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE), 0x01);
        assert_eq!(mods_from_flags(e.get_flags().bits()), chord.mods);
    }

    #[test]
    fn repeat_flag_is_set_on_emitted_event() {
        let chord = Chord::parse("s").unwrap();
        let rep = build_event(chord, true, true, &layout_from(US), true).unwrap();
        let first = build_event(chord, true, false, &layout_from(US), true).unwrap();
        assert_eq!(rep.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT), 1);
        assert_eq!(first.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT), 0);
    }

    #[test]
    fn keypad_events_say_that_they_come_from_the_keypad() {
        let flags = |c: &str| {
            let e = build_event(Chord::parse(c).unwrap(), true, false, &layout_from(US), false).unwrap();
            (e.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE), e.get_flags())
        };
        let (code, f) = flags("cmd+num1");
        assert_eq!(code, 0x53);
        assert!(f.contains(CGEventFlags::CGEventFlagNumericPad | CGEventFlags::CGEventFlagCommand));
        assert!(!flags("cmd+1").1.contains(CGEventFlags::CGEventFlagNumericPad));
    }

    fn italian() -> Layout {
        layout_from(&italian_pro())
    }

    #[test]
    fn shift_is_added_when_layout_needs_it() {
        // Italian `=` is Shift+0: cmd+equal must go out as cmd+shift on the 0 key.
        let e = build_event(Chord::parse("cmd+equal").unwrap(), true, false, &italian(), true).unwrap();
        assert_eq!(e.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE), 0x1D);
        assert_eq!(mods_from_flags(e.get_flags().bits()), Chord::parse("cmd+shift+a").unwrap().mods);
    }

    #[test]
    fn a_daw_that_refuses_the_shift_fallback_gets_no_event_for_a_shifted_key() {
        let r = build_event(Chord::parse("cmd+equal").unwrap(), true, false, &italian(), false);
        assert_eq!(r.err(), Some(EmitError::NeedsShift("equal".into())));
        // Keys with no added Shift are unaffected, and so is a layout where `=` is a plain key.
        assert!(build_event(Chord::parse("cmd+plus").unwrap(), true, false, &italian(), false).is_ok());
        assert!(build_event(Chord::parse("cmd+equal").unwrap(), true, false, &layout_from(US), false).is_ok());
    }

    #[test]
    fn plus_on_italian_is_a_plain_key() {
        let e = build_event(Chord::parse("cmd+plus").unwrap(), true, false, &italian(), true).unwrap();
        assert_eq!(e.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE), 0x1E);
        assert_eq!(mods_from_flags(e.get_flags().bits()), Chord::parse("cmd+a").unwrap().mods);
    }

    #[test]
    fn minus_on_italian_uses_the_moved_key() {
        let e = build_event(Chord::parse("cmd+minus").unwrap(), true, false, &italian(), true).unwrap();
        assert_eq!(e.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE), 0x2C);
    }

    #[test]
    fn unproducible_key_is_an_error() {
        let r = build_event(Chord::parse("cmd+bracketleft").unwrap(), true, false, &italian(), true);
        assert_eq!(r.err(), Some(EmitError::KeyUnavailable("bracketleft".into())));
    }

    #[test]
    fn key_up_event_is_also_tagged() {
        let e = build_event(Chord::parse("s").unwrap(), false, false, &layout_from(US), true).unwrap();
        assert_eq!(e.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA), EVENT_TAG);
    }
}
