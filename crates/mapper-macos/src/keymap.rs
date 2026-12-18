//! Physical key <-> macOS virtual keycode (ANSI layout positions, from HIToolbox/Events.h)
//! and CGEventFlags <-> modifier conversion.

use mapper_core::chord::Mods;
use mapper_core::key::Key;

const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_ALT: u64 = 0x0008_0000;
const FLAG_COMMAND: u64 = 0x0010_0000;

pub fn key_to_keycode(key: Key) -> u16 {
    use Key::*;
    match key {
        KeyA => 0x00, KeyS => 0x01, KeyD => 0x02, KeyF => 0x03, KeyH => 0x04, KeyG => 0x05,
        KeyZ => 0x06, KeyX => 0x07, KeyC => 0x08, KeyV => 0x09, KeyB => 0x0B, KeyQ => 0x0C,
        KeyW => 0x0D, KeyE => 0x0E, KeyR => 0x0F, KeyY => 0x10, KeyT => 0x11,
        Digit1 => 0x12, Digit2 => 0x13, Digit3 => 0x14, Digit4 => 0x15, Digit6 => 0x16,
        Digit5 => 0x17, Equal => 0x18, Digit9 => 0x19, Digit7 => 0x1A, Minus => 0x1B,
        Digit8 => 0x1C, Digit0 => 0x1D, BracketRight => 0x1E, KeyO => 0x1F, KeyU => 0x20,
        BracketLeft => 0x21, KeyI => 0x22, KeyP => 0x23, Enter => 0x24, KeyL => 0x25,
        KeyJ => 0x26, Quote => 0x27, KeyK => 0x28, Semicolon => 0x29, Backslash => 0x2A,
        Comma => 0x2B, Slash => 0x2C, KeyN => 0x2D, KeyM => 0x2E, Period => 0x2F,
        Tab => 0x30, Space => 0x31, Backquote => 0x32, Backspace => 0x33, Escape => 0x35,
        F17 => 0x40, F18 => 0x4F, F19 => 0x50, F20 => 0x5A,
        F5 => 0x60, F6 => 0x61, F7 => 0x62, F3 => 0x63, F8 => 0x64, F9 => 0x65, F11 => 0x67,
        F13 => 0x69, F16 => 0x6A, F14 => 0x6B, F10 => 0x6D, F12 => 0x6F, F15 => 0x71,
        Home => 0x73, Delete => 0x75, F4 => 0x76, F2 => 0x78, F1 => 0x7A,
        ArrowLeft => 0x7B, ArrowRight => 0x7C, ArrowDown => 0x7D, ArrowUp => 0x7E,
    }
}

pub fn keycode_to_key(code: u16) -> Option<Key> {
    Key::ALL.iter().copied().find(|k| key_to_keycode(*k) == code)
}

pub fn mods_from_flags(flags: u64) -> Mods {
    let mut m = Mods::NONE;
    if flags & FLAG_COMMAND != 0 { m = m | Mods::CMD; }
    if flags & FLAG_CONTROL != 0 { m = m | Mods::CTRL; }
    if flags & FLAG_ALT != 0 { m = m | Mods::ALT; }
    if flags & FLAG_SHIFT != 0 { m = m | Mods::SHIFT; }
    m
}

pub fn flags_from_mods(mods: Mods) -> u64 {
    let mut f = 0;
    if mods.contains(Mods::CMD) { f |= FLAG_COMMAND; }
    if mods.contains(Mods::CTRL) { f |= FLAG_CONTROL; }
    if mods.contains(Mods::ALT) { f |= FLAG_ALT; }
    if mods.contains(Mods::SHIFT) { f |= FLAG_SHIFT; }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn keycode_round_trips_for_every_key() {
        for &k in Key::ALL {
            assert_eq!(keycode_to_key(key_to_keycode(k)), Some(k), "{k:?}");
        }
    }

    #[test]
    fn keycodes_are_unique() {
        let codes: HashSet<u16> = Key::ALL.iter().map(|k| key_to_keycode(*k)).collect();
        assert_eq!(codes.len(), Key::ALL.len());
    }

    #[test]
    fn spot_values_match_events_h() {
        assert_eq!(key_to_keycode(Key::KeyA), 0x00);
        assert_eq!(key_to_keycode(Key::KeyZ), 0x06);
        assert_eq!(key_to_keycode(Key::Enter), 0x24);
        assert_eq!(key_to_keycode(Key::Backspace), 0x33); // kVK_Delete (the ⌫ key)
        assert_eq!(key_to_keycode(Key::Delete), 0x75); // kVK_ForwardDelete
        assert_eq!(key_to_keycode(Key::ArrowUp), 0x7E);
    }

    #[test]
    fn unknown_keycode_is_none() {
        assert_eq!(keycode_to_key(0x37), None); // kVK_Command, a modifier
    }

    #[test]
    fn flags_round_trip_and_ignore_unrelated_bits() {
        let all = Mods::CMD | Mods::CTRL | Mods::ALT | Mods::SHIFT;
        assert_eq!(mods_from_flags(flags_from_mods(all)), all);
        assert_eq!(mods_from_flags(0x0001_0000 /* caps lock */), Mods::NONE);
        assert_eq!(mods_from_flags(FLAG_COMMAND | 0x20), Mods::CMD);
    }
}
