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
        ArrowLeft => 0x7B, ArrowRight => 0x7C, ArrowDown => 0x7D, ArrowUp => 0x7E,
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
        assert_eq!(seen.len(), 35, "Enter/Tab/Space/Backspace/Escape, F1-F20, Home, End, PageUp, PageDown, Insert, Delete, 4 arrows");
    }

    #[test]
    fn spot_values_match_events_h() {
        assert_eq!(physical_keycode(Key::PageUp), Some(0x74));
        assert_eq!(physical_keycode(Key::PageDown), Some(0x79));
        assert_eq!(physical_keycode(Key::End), Some(0x77));
        assert_eq!(physical_keycode(Key::Insert), Some(0x72)); // kVK_Help, the PC Insert key
        assert_eq!(physical_keycode(Key::Enter), Some(0x24));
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
