//! Printable keys by character, resolved through the active keyboard layout.
//!
//! A `Layout` is a snapshot: building one needs the OS (see `layout_provider`), but this
//! table is pure so it can be tested with fake layouts.

use crate::keymap::{physical_key, physical_keycode};
use mapper_core::key::Key;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// The key a character belongs to (`'+'` -> `Key::Plus`); letters are case-insensitive.
pub fn key_for_char(c: char) -> Option<Key> {
    Key::from_char(c)
}

/// `char_for(keycode, shift)`: the character that physical key types with (or without) Shift.
pub type CharFor<'a> = &'a dyn Fn(u16, bool) -> Option<char>;

/// Main-block keycodes that can type printable characters (0x0A is the ISO extra key).
const PRINTABLE_CODES: std::ops::RangeInclusive<u16> = 0x00..=0x32;

#[derive(Debug, Clone, Default)]
pub struct Layout {
    by_code: HashMap<u16, Key>,
    by_key: HashMap<Key, (u16, bool)>,
    /// What a keycode types with Shift, when that is another key than without (`=` types `+`).
    shifted_by_code: HashMap<u16, Key>,
}

impl Layout {
    pub fn build(char_for: CharFor) -> Layout {
        let mut layout = Layout::default();
        for &key in Key::ALL {
            if let Some(code) = physical_keycode(key) {
                layout.by_code.insert(code, key);
                layout.by_key.insert(key, (code, false));
            }
        }
        // Plain characters first so a key typed unshifted never loses to a shifted one.
        for code in PRINTABLE_CODES {
            if physical_key(code).is_some() {
                continue;
            }
            if let Some(key) = char_for(code, false).and_then(key_for_char) {
                layout.by_code.entry(code).or_insert(key);
                layout.by_key.entry(key).or_insert((code, false));
            }
        }
        for code in PRINTABLE_CODES {
            if physical_key(code).is_some() {
                continue;
            }
            if let Some(key) = char_for(code, true).and_then(key_for_char) {
                layout.by_key.entry(key).or_insert((code, true));
                if layout.by_code.get(&code) != Some(&key) {
                    layout.shifted_by_code.insert(code, key);
                }
            }
        }
        layout
    }

    /// A short description for bug reports: what a few telling keys type (Q, W, Y, Z, A, M and the key right of L).
    pub fn describe(&self) -> String {
        let probes = [("Q", 0x0C), ("W", 0x0D), ("Y", 0x10), ("Z", 0x06), ("A", 0x00), ("M", 0x2E), (";", 0x29)];
        let parts: Vec<String> = probes
            .iter()
            .map(|(us, code)| match self.by_code.get(code) {
                Some(key) => format!("{us}={}", key.name()),
                None => format!("{us}=?"),
            })
            .collect();
        parts.join(" ")
    }

    /// The key a physical keycode types with no modifiers (non-printing keys are layout-free).
    pub fn key_for_keycode(&self, code: u16) -> Option<Key> {
        self.by_code.get(&code).copied()
    }

    /// The key whose character a keycode types with Shift, if that is another key than without Shift.
    pub fn shifted_key_for_keycode(&self, code: u16) -> Option<Key> {
        self.shifted_by_code.get(&code).copied()
    }

    /// `(keycode, needs_shift)` that produces `key`, or `None` if this layout cannot type it.
    pub fn keycode_for(&self, key: Key) -> Option<(u16, bool)> {
        self.by_key.get(&key).copied()
    }
}

/// The current layout, shared between the thread that refreshes it and the tap/emitter threads.
#[derive(Clone)]
pub struct SharedLayout(Arc<RwLock<Arc<Layout>>>);

impl SharedLayout {
    pub fn new(layout: Layout) -> SharedLayout {
        SharedLayout(Arc::new(RwLock::new(Arc::new(layout))))
    }

    pub fn snapshot(&self) -> Arc<Layout> {
        self.0.read().expect("layout lock").clone()
    }

    pub fn set(&self, layout: Layout) {
        *self.0.write().expect("layout lock") = Arc::new(layout);
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    /// (keycode, plain, shifted) for the US ANSI layout's printable main block.
    pub const US: &[(u16, char, char)] = &[
        (0x00, 'a', 'A'), (0x01, 's', 'S'), (0x02, 'd', 'D'), (0x03, 'f', 'F'), (0x04, 'h', 'H'),
        (0x05, 'g', 'G'), (0x06, 'z', 'Z'), (0x07, 'x', 'X'), (0x08, 'c', 'C'), (0x09, 'v', 'V'),
        (0x0B, 'b', 'B'), (0x0C, 'q', 'Q'), (0x0D, 'w', 'W'), (0x0E, 'e', 'E'), (0x0F, 'r', 'R'),
        (0x10, 'y', 'Y'), (0x11, 't', 'T'), (0x12, '1', '!'), (0x13, '2', '@'), (0x14, '3', '#'),
        (0x15, '4', '$'), (0x16, '6', '^'), (0x17, '5', '%'), (0x18, '=', '+'), (0x19, '9', '('),
        (0x1A, '7', '&'), (0x1B, '-', '_'), (0x1C, '8', '*'), (0x1D, '0', ')'), (0x1E, ']', '}'),
        (0x1F, 'o', 'O'), (0x20, 'u', 'U'), (0x21, '[', '{'), (0x22, 'i', 'I'), (0x23, 'p', 'P'),
        (0x25, 'l', 'L'), (0x26, 'j', 'J'), (0x27, '\'', '"'), (0x28, 'k', 'K'), (0x29, ';', ':'),
        (0x2A, '\\', '|'), (0x2B, ',', '<'), (0x2C, '/', '?'), (0x2D, 'n', 'N'), (0x2E, 'm', 'M'),
        (0x2F, '.', '>'), (0x32, '`', '~'),
    ];

    /// Italian - Pro, as probed on a real Mac: punctuation moves, letters/digits do not.
    pub fn italian_pro() -> Vec<(u16, char, char)> {
        let mut t: Vec<(u16, char, char)> = US.to_vec();
        for (code, plain, shifted) in [
            (0x1B, '\'', '?'), (0x18, 'ì', '^'), (0x21, 'è', 'é'), (0x1E, '+', '*'), (0x2B, ',', ';'),
            (0x2F, '.', ':'), (0x2C, '-', '_'), (0x2A, 'ù', '§'), (0x29, 'ò', 'ç'), (0x27, 'à', '°'),
            (0x32, '<', '>'), (0x1D, '0', '='), (0x12, '1', '!'), (0x13, '2', '"'), (0x14, '3', '£'),
            (0x15, '4', '$'), (0x17, '5', '%'), (0x16, '6', '&'), (0x1A, '7', '/'), (0x1C, '8', '('),
            (0x19, '9', ')'),
        ] {
            t.iter_mut().find(|e| e.0 == code).map(|e| *e = (code, plain, shifted));
        }
        t
    }

    pub fn layout_from(table: &[(u16, char, char)]) -> Layout {
        let table = table.to_vec();
        Layout::build(&move |code, shift| {
            table.iter().find(|e| e.0 == code).map(|e| if shift { e.2 } else { e.1 })
        })
    }

}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

    #[test]
    fn key_for_char_covers_letters_digits_and_punctuation() {
        assert_eq!(key_for_char('a'), Some(Key::KeyA));
        assert_eq!(key_for_char('Z'), Some(Key::KeyZ));
        assert_eq!(key_for_char('7'), Some(Key::Digit7));
        assert_eq!(key_for_char('+'), Some(Key::Plus));
        assert_eq!(key_for_char('-'), Some(Key::Minus));
        assert_eq!(key_for_char('['), Some(Key::BracketLeft));
        assert_eq!(key_for_char('ì'), None);
    }

    #[test]
    fn every_key_is_either_physical_or_typed_by_a_character() {
        for &k in Key::ALL {
            let by_char = ('\u{20}'..='\u{7e}').any(|c| key_for_char(c) == Some(k));
            assert!(physical_keycode(k).is_some() ^ by_char, "{k:?} must be exactly one of physical/printable");
        }
    }

    #[test]
    fn us_layout_matches_the_old_hardware_table() {
        let l = layout_from(US);
        assert_eq!(l.keycode_for(Key::KeyA), Some((0x00, false)));
        assert_eq!(l.keycode_for(Key::Minus), Some((0x1B, false)));
        assert_eq!(l.keycode_for(Key::Equal), Some((0x18, false)));
        assert_eq!(l.key_for_keycode(0x06), Some(Key::KeyZ));
    }

    #[test]
    fn describe_shows_what_the_telling_keys_type() {
        assert_eq!(layout_from(US).describe(), "Q=q W=w Y=y Z=z A=a M=m ;=semicolon");
        let it = layout_from(&italian_pro()).describe();
        assert!(it.contains("Z=z") && it.contains(";=?"), "{it}");
    }

    #[test]
    fn plus_needs_shift_on_us() {
        assert_eq!(layout_from(US).keycode_for(Key::Plus), Some((0x18, true)));
    }

    #[test]
    fn italian_pro_punctuation_moves_but_letters_do_not() {
        let l = layout_from(&italian_pro());
        assert_eq!(l.keycode_for(Key::Minus), Some((0x2C, false)), "- sits at the US slash position");
        assert_eq!(l.keycode_for(Key::Plus), Some((0x1E, false)), "+ is its own key");
        assert_eq!(l.keycode_for(Key::KeyZ), Some((0x06, false)));
        assert_eq!(l.key_for_keycode(0x2C), Some(Key::Minus));
        assert_eq!(l.key_for_keycode(0x1B), Some(Key::Quote), "the old minus position now types an apostrophe");
        assert_eq!(l.key_for_keycode(0x32), None, "the `<` key has no named character");
    }

    #[test]
    fn italian_equal_is_shift_zero() {
        assert_eq!(layout_from(&italian_pro()).keycode_for(Key::Equal), Some((0x1D, true)));
    }

    #[test]
    fn unproducible_character_has_no_keycode() {
        // `[` needs Option on Italian - Pro, which the Shift fallback does not try.
        assert_eq!(layout_from(&italian_pro()).keycode_for(Key::BracketLeft), None);
    }

    #[test]
    fn qwertz_letters_follow_the_layout() {
        let mut t = US.to_vec();
        for e in t.iter_mut() {
            if e.0 == 0x06 { *e = (0x06, 'y', 'Y'); }
            if e.0 == 0x10 { *e = (0x10, 'z', 'Z'); }
        }
        let l = layout_from(&t);
        assert_eq!(l.keycode_for(Key::KeyZ), Some((0x10, false)));
        assert_eq!(l.key_for_keycode(0x06), Some(Key::KeyY));
    }

    #[test]
    fn non_printing_keys_are_layout_free() {
        let l = layout_from(&italian_pro());
        assert_eq!(l.keycode_for(Key::Space), Some((0x31, false)));
        assert_eq!(l.key_for_keycode(0x7E), Some(Key::ArrowUp));
    }
}
