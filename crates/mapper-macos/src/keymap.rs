//! Non-printing keys (physical, from HIToolbox/Events.h) and CGEventFlags <-> modifier conversion.
//! Printable keys go through `layout::Layout` instead.

use mapper_core::chord::Mods;
use mapper_core::key::Key;

const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_ALT: u64 = 0x0008_0000;
const FLAG_COMMAND: u64 = 0x0010_0000;

/// Keycode of a key that does not depend on the keyboard layout (everything non-printing).
pub fn physical_keycode(key: Key) -> Option<u16> {
    use Key::*;
    Some(match key {
        Enter => 0x24, Tab => 0x30, Space => 0x31, Backspace => 0x33, Escape => 0x35,
        F17 => 0x40, F18 => 0x4F, F19 => 0x50, F20 => 0x5A,
        F5 => 0x60, F6 => 0x61, F7 => 0x62, F3 => 0x63, F8 => 0x64, F9 => 0x65, F11 => 0x67,
        F13 => 0x69, F16 => 0x6A, F14 => 0x6B, F10 => 0x6D, F12 => 0x6F, F15 => 0x71,
        Insert => 0x72, Home => 0x73, PageUp => 0x74, Delete => 0x75, End => 0x77, PageDown => 0x79,
        F4 => 0x76, F2 => 0x78, F1 => 0x7A,
        NumDecimal => 0x41, NumMultiply => 0x43, NumPlus => 0x45, NumDivide => 0x4B, NumEnter => 0x4C,
        NumMinus => 0x4E, NumEqual => 0x51,
        Num0 => 0x52, Num1 => 0x53, Num2 => 0x54, Num3 => 0x55, Num4 => 0x56, Num5 => 0x57, Num6 => 0x58,
        Num7 => 0x59, Num8 => 0x5B, Num9 => 0x5C,
        ArrowLeft => 0x7B, ArrowRight => 0x7C, ArrowDown => 0x7D, ArrowUp => 0x7E,
        _ => return None,
    })
}

/// The macOS keycode of the key at the US-keyboard position a browser `KeyboardEvent.code` names
/// (`"KeyZ"` is the key a US keyboard types Z with), for the printable main-block keys.
pub fn ansi_keycode_for_code(code: &str) -> Option<u16> {
    Some(match code {
        "KeyA" => 0x00, "KeyS" => 0x01, "KeyD" => 0x02, "KeyF" => 0x03, "KeyH" => 0x04, "KeyG" => 0x05,
        "KeyZ" => 0x06, "KeyX" => 0x07, "KeyC" => 0x08, "KeyV" => 0x09, "KeyB" => 0x0B, "KeyQ" => 0x0C,
        "KeyW" => 0x0D, "KeyE" => 0x0E, "KeyR" => 0x0F, "KeyY" => 0x10, "KeyT" => 0x11,
        "Digit1" => 0x12, "Digit2" => 0x13, "Digit3" => 0x14, "Digit4" => 0x15, "Digit6" => 0x16,
        "Digit5" => 0x17, "Equal" => 0x18, "Digit9" => 0x19, "Digit7" => 0x1A, "Minus" => 0x1B,
        "Digit8" => 0x1C, "Digit0" => 0x1D, "BracketRight" => 0x1E, "KeyO" => 0x1F, "KeyU" => 0x20,
        "BracketLeft" => 0x21, "KeyI" => 0x22, "KeyP" => 0x23, "KeyL" => 0x25, "KeyJ" => 0x26,
        "Quote" => 0x27, "KeyK" => 0x28, "Semicolon" => 0x29, "Backslash" => 0x2A, "Comma" => 0x2B,
        "Slash" => 0x2C, "KeyN" => 0x2D, "KeyM" => 0x2E, "Period" => 0x2F, "Backquote" => 0x32,
        _ => return None,
    })
}

pub fn physical_key(code: u16) -> Option<Key> {
    Key::ALL.iter().copied().find(|k| physical_keycode(*k) == Some(code))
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
mod ansi_tests {
    use super::*;
    use crate::layout::fixtures::{layout_from, US};

    #[test]
    fn the_ansi_table_agrees_with_the_us_layout() {
        // On a US layout, the key at the position a code names types exactly the character of that key.
        let us = layout_from(US);
        let mut checked = 0;
        for code in [
            "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG", "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM",
            "KeyN", "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU", "KeyV", "KeyW", "KeyX", "KeyY", "KeyZ",
            "Digit0", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9",
            "Minus", "Equal", "BracketLeft", "BracketRight", "Semicolon", "Quote", "Backquote", "Backslash",
            "Comma", "Period", "Slash",
        ] {
            let kc = ansi_keycode_for_code(code).unwrap_or_else(|| panic!("no keycode for {code}"));
            assert_eq!(us.key_for_keycode(kc), Key::from_code(code), "{code}");
            checked += 1;
        }
        assert_eq!(checked, 47);
        assert_eq!(ansi_keycode_for_code("IntlBackslash"), None);
    }

    #[test]
    fn on_a_qwertz_layout_the_position_gives_the_other_letter() {
        // German: the key at the US Z position types Y.
        let table: Vec<(u16, char, char)> =
            US.iter().map(|&(c, p, s)| match c { 0x06 => (c, 'y', 'Y'), 0x10 => (c, 'z', 'Z'), _ => (c, p, s) }).collect();
        let l = layout_from(&table);
        assert_eq!(l.key_for_keycode(ansi_keycode_for_code("KeyZ").unwrap()), Some(Key::KeyY));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn physical_keys_round_trip_and_are_unique() {
        let mut seen = HashSet::new();
        for &k in Key::ALL {
            if let Some(code) = physical_keycode(k) {
                assert_eq!(physical_key(code), Some(k), "{k:?}");
                assert!(seen.insert(code), "duplicate keycode {code:#x}");
            }
        }
        assert_eq!(seen.len(), 52, "17 keypad keys, Enter/Tab/Space/Backspace/Escape, F1-F20, Home, End, PageUp, PageDown, Insert, Delete, 4 arrows");
    }

    #[test]
    fn spot_values_match_events_h() {
        assert_eq!(physical_keycode(Key::PageUp), Some(0x74));
        assert_eq!(physical_keycode(Key::PageDown), Some(0x79));
        assert_eq!(physical_keycode(Key::End), Some(0x77));
        assert_eq!(physical_keycode(Key::Insert), Some(0x72)); // kVK_Help, the PC Insert key
        assert_eq!(physical_keycode(Key::Enter), Some(0x24));
        assert_eq!(physical_keycode(Key::NumEnter), Some(0x4C));
        assert_eq!(physical_keycode(Key::NumMultiply), Some(0x43));
        assert_eq!(physical_keycode(Key::Num7), Some(0x59));
        assert_eq!(physical_keycode(Key::Num8), Some(0x5B), "0x5A is F20");
        assert_eq!(physical_keycode(Key::Backspace), Some(0x33)); // kVK_Delete (the backspace key)
        assert_eq!(physical_keycode(Key::Delete), Some(0x75)); // kVK_ForwardDelete
        assert_eq!(physical_keycode(Key::ArrowUp), Some(0x7E));
        assert_eq!(physical_keycode(Key::KeyA), None, "printable keys depend on the layout");
    }

    #[test]
    fn modifier_keycode_is_not_a_key() {
        assert_eq!(physical_key(0x37), None); // kVK_Command
    }

    #[test]
    fn flags_round_trip_and_ignore_unrelated_bits() {
        let all = Mods::CMD | Mods::CTRL | Mods::ALT | Mods::SHIFT;
        assert_eq!(mods_from_flags(flags_from_mods(all)), all);
        assert_eq!(mods_from_flags(0x0001_0000 /* caps lock */), Mods::NONE);
        assert_eq!(mods_from_flags(FLAG_COMMAND | 0x20), Mods::CMD);
    }
}
