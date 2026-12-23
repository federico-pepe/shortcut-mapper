//! Physical keys, named like the W3C `KeyboardEvent.code` set.
//! Keys are identified by hardware position, never by the character they type.

macro_rules! keys {
    ($($variant:ident => $name:expr),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Key { $($variant),+ }

        impl Key {
            /// Every key, for exhaustive tests and keycode tables.
            pub const ALL: &'static [Key] = &[$(Key::$variant),+];

            /// Canonical lowercase name used in JSON chords (e.g. `"s"`, `"f5"`, `"space"`).
            pub fn name(self) -> &'static str {
                match self { $(Key::$variant => $name),+ }
            }

            /// Look up by canonical name (case-insensitive).
            pub fn from_name(s: &str) -> Option<Key> {
                let s = s.to_ascii_lowercase();
                match s.as_str() { $($name => Some(Key::$variant),)+ _ => None }
            }
        }
    };
}

keys! {
    KeyA => "a", KeyB => "b", KeyC => "c", KeyD => "d", KeyE => "e", KeyF => "f",
    KeyG => "g", KeyH => "h", KeyI => "i", KeyJ => "j", KeyK => "k", KeyL => "l",
    KeyM => "m", KeyN => "n", KeyO => "o", KeyP => "p", KeyQ => "q", KeyR => "r",
    KeyS => "s", KeyT => "t", KeyU => "u", KeyV => "v", KeyW => "w", KeyX => "x",
    KeyY => "y", KeyZ => "z",
    Digit0 => "0", Digit1 => "1", Digit2 => "2", Digit3 => "3", Digit4 => "4",
    Digit5 => "5", Digit6 => "6", Digit7 => "7", Digit8 => "8", Digit9 => "9",
    Space => "space", Enter => "enter", Tab => "tab", Backspace => "backspace",
    Delete => "delete", Escape => "escape", Home => "home",
    End => "end", PageUp => "pageup", PageDown => "pagedown", Insert => "insert",
    ArrowLeft => "left", ArrowRight => "right", ArrowUp => "up", ArrowDown => "down",
    F1 => "f1", F2 => "f2", F3 => "f3", F4 => "f4", F5 => "f5", F6 => "f6",
    F7 => "f7", F8 => "f8", F9 => "f9", F10 => "f10", F11 => "f11", F12 => "f12",
    F13 => "f13", F14 => "f14", F15 => "f15", F16 => "f16", F17 => "f17",
    F18 => "f18", F19 => "f19", F20 => "f20",
    Minus => "minus", Plus => "plus", Equal => "equal", BracketLeft => "bracketleft",
    BracketRight => "bracketright", Comma => "comma", Period => "period",
    Slash => "slash", Backslash => "backslash", Semicolon => "semicolon",
    Quote => "quote", Backquote => "backquote",
    Num0 => "num0", Num1 => "num1", Num2 => "num2", Num3 => "num3", Num4 => "num4",
    Num5 => "num5", Num6 => "num6", Num7 => "num7", Num8 => "num8", Num9 => "num9",
    NumMultiply => "nummultiply", NumDivide => "numdivide", NumPlus => "numplus", NumMinus => "numminus",
    NumDecimal => "numdecimal", NumEnter => "numenter", NumEqual => "numequal",
}

impl Key {
    /// A key of the numeric keypad. DAWs use these for other functions than the main keys with the same character.
    pub fn is_keypad(self) -> bool {
        use Key::*;
        matches!(
            self,
            Num0 | Num1 | Num2 | Num3 | Num4 | Num5 | Num6 | Num7 | Num8 | Num9 | NumMultiply | NumDivide | NumPlus
                | NumMinus | NumDecimal | NumEnter | NumEqual
        )
    }

    /// The key at the US-keyboard position a browser `KeyboardEvent.code` names (`"KeyZ"`, `"Digit3"`,
    /// `"Minus"`), for the printable main-block keys and the numeric keypad. This is a *position*, not a typed character:
    /// on another layout the key there may type something else.
    pub fn from_code(code: &str) -> Option<Key> {
        if let Some(letter) = code.strip_prefix("Key").filter(|l| l.len() == 1) {
            return Key::from_name(letter);
        }
        if let Some(digit) = code.strip_prefix("Digit").filter(|d| d.len() == 1) {
            return Key::from_name(digit);
        }
        if let Some(digit) = code.strip_prefix("Numpad").filter(|d| d.len() == 1) {
            return Key::from_name(&format!("num{digit}"));
        }
        Some(match code {
            "NumpadMultiply" => Key::NumMultiply,
            "NumpadDivide" => Key::NumDivide,
            "NumpadAdd" => Key::NumPlus,
            "NumpadSubtract" => Key::NumMinus,
            "NumpadDecimal" => Key::NumDecimal,
            "NumpadEnter" => Key::NumEnter,
            "NumpadEqual" => Key::NumEqual,
            "Minus" => Key::Minus,
            "Equal" => Key::Equal,
            "BracketLeft" => Key::BracketLeft,
            "BracketRight" => Key::BracketRight,
            "Semicolon" => Key::Semicolon,
            "Quote" => Key::Quote,
            "Backquote" => Key::Backquote,
            "Backslash" => Key::Backslash,
            "Comma" => Key::Comma,
            "Period" => Key::Period,
            "Slash" => Key::Slash,
            _ => return None,
        })
    }

    /// The key a typed character belongs to (`'+'` is `Key::Plus`, `'-'` is `Key::Minus`); letters are
    /// case-insensitive. `None` for characters we have no key name for.
    pub fn from_char(c: char) -> Option<Key> {
        let c = c.to_ascii_lowercase();
        if let Some(k) = Key::from_name(&c.to_string()) {
            return Some(k); // letters and digits are named by themselves
        }
        Some(match c {
            '-' => Key::Minus,
            '+' => Key::Plus,
            '=' => Key::Equal,
            '[' => Key::BracketLeft,
            ']' => Key::BracketRight,
            ',' => Key::Comma,
            '.' => Key::Period,
            '/' => Key::Slash,
            '\\' => Key::Backslash,
            ';' => Key::Semicolon,
            '\'' => Key::Quote,
            '`' => Key::Backquote,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w3c_codes_name_the_us_position() {
        assert_eq!(Key::from_code("KeyZ"), Some(Key::KeyZ));
        assert_eq!(Key::from_code("Digit3"), Some(Key::Digit3));
        assert_eq!(Key::from_code("Minus"), Some(Key::Minus));
        assert_eq!(Key::from_code("Semicolon"), Some(Key::Semicolon));
        assert_eq!(Key::from_code("BracketLeft"), Some(Key::BracketLeft));
        assert_eq!(Key::from_code("IntlBackslash"), None);
        assert_eq!(Key::from_code("Enter"), None, "only printable positions");
    }

    #[test]
    fn characters_map_to_their_keys() {
        assert_eq!(Key::from_char('Z'), Some(Key::KeyZ));
        assert_eq!(Key::from_char('7'), Some(Key::Digit7));
        assert_eq!(Key::from_char('-'), Some(Key::Minus));
        assert_eq!(Key::from_char('+'), Some(Key::Plus));
        assert_eq!(Key::from_char('\''), Some(Key::Quote));
        assert_eq!(Key::from_char('ò'), None);
        assert_eq!(Key::from_char('!'), None);
    }

    #[test]
    fn keypad_keys_have_their_own_names_and_codes() {
        for (code, name) in [("Numpad0", "num0"), ("Numpad9", "num9"), ("NumpadMultiply", "nummultiply"), ("NumpadDivide", "numdivide"),
            ("NumpadAdd", "numplus"), ("NumpadSubtract", "numminus"), ("NumpadDecimal", "numdecimal"), ("NumpadEnter", "numenter"),
            ("NumpadEqual", "numequal")] {
            let key = Key::from_code(code).unwrap_or_else(|| panic!("{code}"));
            assert_eq!(key.name(), name);
            assert_eq!(Key::from_name(name), Some(key));
            assert!(key.is_keypad());
        }
        assert_eq!(Key::ALL.iter().filter(|k| k.is_keypad()).count(), 17);
        assert!(!Key::Digit1.is_keypad() && !Key::Enter.is_keypad());
        assert_eq!(Key::from_char('1'), Some(Key::Digit1), "a typed character is never a keypad key");
    }

    #[test]
    fn navigation_keys_have_names_that_round_trip() {
        for (name, key) in [("pageup", Key::PageUp), ("pagedown", Key::PageDown), ("end", Key::End), ("insert", Key::Insert)] {
            assert_eq!(Key::from_name(name), Some(key));
            assert_eq!(key.name(), name);
        }
    }
}
