//! A key plus modifiers, e.g. `cmd+shift+s`.

use crate::key::Key;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Mods(pub u8);

impl Mods {
    pub const CMD: Mods = Mods(1);
    pub const CTRL: Mods = Mods(2);
    pub const ALT: Mods = Mods(4);
    pub const SHIFT: Mods = Mods(8);
    pub const NONE: Mods = Mods(0);

    pub fn contains(self, other: Mods) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for Mods {
    type Output = Mods;
    fn bitor(self, rhs: Mods) -> Mods {
        Mods(self.0 | rhs.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chord {
    pub key: Key,
    pub mods: Mods,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChordError {
    #[error("empty chord")]
    Empty,
    #[error("chord has modifiers but no key")]
    NoKey,
    #[error("unknown key `{0}`")]
    UnknownKey(String),
    #[error("chord has more than one non-modifier key")]
    MultipleKeys,
}

impl Chord {
    /// An unmodified navigation key: Tab, Enter, Escape, the arrows, Page Up/Down, Home or End.
    pub fn is_plain_navigation(&self) -> bool {
        self.mods == Mods::NONE
            && matches!(
                self.key,
                Key::Tab
                    | Key::Enter
                    | Key::Escape
                    | Key::ArrowLeft
                    | Key::ArrowRight
                    | Key::ArrowUp
                    | Key::ArrowDown
                    | Key::PageUp
                    | Key::PageDown
                    | Key::Home
                    | Key::End
            )
    }

    /// When the front DAW has no action for this key, is the key left alone instead of swallowed? True for plain
    /// navigation keys, so a Live-only function never takes basic navigation away from another DAW, and for
    /// unmodified keypad keys, so that typing numbers on the keypad keeps working. Also true for Cmd+Tab and
    /// Cmd+Shift+Tab, which switch apps on a Mac.
    pub fn stays_with_the_daw(&self) -> bool {
        let switches_apps = self.key == Key::Tab && (self.mods == Mods::CMD || self.mods == Mods::CMD | Mods::SHIFT);
        self.is_plain_navigation() || (self.mods == Mods::NONE && self.key.is_keypad()) || switches_apps
    }

    pub fn parse(s: &str) -> Result<Chord, ChordError> {
        let s = s.trim();
        if s.is_empty() {
            return Err(ChordError::Empty);
        }
        let mut mods = Mods::NONE;
        let mut key: Option<Key> = None;
        for token in s.split('+').map(str::trim) {
            let lower = token.to_ascii_lowercase();
            let modifier = match lower.as_str() {
                "cmd" | "command" | "meta" => Some(Mods::CMD),
                "ctrl" | "control" => Some(Mods::CTRL),
                "alt" | "option" | "opt" => Some(Mods::ALT),
                "shift" => Some(Mods::SHIFT),
                _ => None,
            };
            if let Some(m) = modifier {
                mods = mods | m;
            } else if let Some(k) = Key::from_name(token) {
                if key.replace(k).is_some() {
                    return Err(ChordError::MultipleKeys);
                }
            } else {
                return Err(ChordError::UnknownKey(token.to_string()));
            }
        }
        key.map(|key| Chord { key, mods }).ok_or(ChordError::NoKey)
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (m, name) in [
            (Mods::CMD, "cmd"),
            (Mods::CTRL, "ctrl"),
            (Mods::ALT, "alt"),
            (Mods::SHIFT, "shift"),
        ] {
            if self.mods.contains(m) {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cmd_shift_s() {
        let c = Chord::parse("cmd+shift+s").unwrap();
        assert_eq!(c, Chord { key: Key::KeyS, mods: Mods::CMD | Mods::SHIFT });
    }

    #[test]
    fn modifier_order_is_irrelevant() {
        assert_eq!(Chord::parse("shift+cmd+s").unwrap(), Chord::parse("cmd+shift+s").unwrap());
    }

    #[test]
    fn accepts_modifier_aliases() {
        let want = Chord { key: Key::KeyA, mods: Mods::CMD | Mods::CTRL | Mods::ALT };
        assert_eq!(Chord::parse("command+control+option+a").unwrap(), want);
        assert_eq!(Chord::parse("meta+ctrl+opt+a").unwrap(), want);
    }

    #[test]
    fn display_round_trips_for_every_key() {
        for &key in Key::ALL {
            let c = Chord { key, mods: Mods::CMD | Mods::SHIFT };
            assert_eq!(Chord::parse(&c.to_string()).unwrap(), c, "key {:?}", key);
        }
    }

    #[test]
    fn display_uses_canonical_modifier_order() {
        let c = Chord { key: Key::KeyS, mods: Mods::SHIFT | Mods::CMD | Mods::ALT | Mods::CTRL };
        assert_eq!(c.to_string(), "cmd+ctrl+alt+shift+s");
    }

    #[test]
    fn a_plain_keypad_key_is_left_alone_but_not_with_a_modifier() {
        assert!(Chord::parse("num1").unwrap().stays_with_the_daw());
        assert!(Chord::parse("numdecimal").unwrap().stays_with_the_daw());
        assert!(Chord::parse("tab").unwrap().stays_with_the_daw());
        assert!(!Chord::parse("cmd+num1").unwrap().stays_with_the_daw());
        assert!(!Chord::parse("1").unwrap().stays_with_the_daw());
    }

    #[test]
    fn rejects_unknown_key() {
        assert_eq!(Chord::parse("cmd+nope"), Err(ChordError::UnknownKey("nope".into())));
    }

    #[test]
    fn rejects_modifier_only() {
        assert_eq!(Chord::parse("cmd"), Err(ChordError::NoKey));
        assert_eq!(Chord::parse("cmd+shift"), Err(ChordError::NoKey));
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(Chord::parse(""), Err(ChordError::Empty));
        assert_eq!(Chord::parse("  "), Err(ChordError::Empty));
    }

    #[test]
    fn parses_plus_as_a_key() {
        assert_eq!(Chord::parse("cmd+plus").unwrap(), Chord { key: Key::Plus, mods: Mods::CMD });
    }

    #[test]
    fn rejects_two_keys() {
        assert_eq!(Chord::parse("a+b"), Err(ChordError::MultipleKeys));
    }
}
