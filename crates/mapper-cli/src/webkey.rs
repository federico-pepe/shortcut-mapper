//! Turn a browser key event (from the shortcut editor's page) into a chord.

use mapper_core::chord::Chord;
use mapper_core::key::Key;

/// The fields of a browser `KeyboardEvent` the editor sends.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebKey {
    pub key: String,
    pub code: String,
    #[serde(default)]
    pub meta: bool,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
}

/// `Ok(None)` for a modifier pressed alone (keep waiting); `Err` with a message for a key that cannot be recorded.
pub fn chord_from_web(k: &WebKey) -> Result<Option<Chord>, String> {
    const MODIFIERS: [&str; 8] = ["Meta", "Control", "Alt", "Shift", "CapsLock", "Fn", "AltGraph", "OS"];
    if MODIFIERS.contains(&k.key.as_str()) {
        return Ok(None);
    }
    let mut parts: Vec<&str> = Vec::new();
    if k.meta {
        parts.push("cmd");
    }
    if k.ctrl {
        parts.push("ctrl");
    }
    if k.alt {
        parts.push("alt");
    }
    if k.shift {
        parts.push("shift");
    }
    let name = key_name(k)?;
    parts.push(&name);
    Chord::parse(&parts.join("+")).map(Some).map_err(|e| format!("{e}"))
}

const FILE_HINT: &str = "this key cannot be recorded with Option or Shift here; you can type it into your user map file instead";

/// The chord's key name for the page's key event.
fn key_name(k: &WebKey) -> Result<String, String> {
    // Keys that do not type a character are named by the browser.
    let named = match k.key.as_str() {
        " " => Some("space"),
        "Enter" => Some("enter"),
        "Tab" => Some("tab"),
        "Backspace" => Some("backspace"),
        "Delete" => Some("delete"),
        "Escape" => Some("escape"),
        "Home" => Some("home"),
        "End" => Some("end"),
        "PageUp" => Some("pageup"),
        "PageDown" => Some("pagedown"),
        "Insert" => Some("insert"),
        "ArrowLeft" => Some("left"),
        "ArrowRight" => Some("right"),
        "ArrowUp" => Some("up"),
        "ArrowDown" => Some("down"),
        _ => None,
    };
    if let Some(n) = named {
        return Ok(n.to_string());
    }
    if let Some(n) = k.key.strip_prefix('F').filter(|n| n.parse::<u8>().is_ok_and(|n| (1..=20).contains(&n))) {
        return Ok(format!("f{n}"));
    }
    let mut chars = k.key.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return Err(format!("`{}` is not a key we can use in a shortcut", k.key));
    };
    // With Option or Shift held the typed character is not the key's own (Option+Z types an Omega, Shift+1 a
    // bang), so letters and digits are taken from the physical key; other keys cannot be told apart.
    if k.alt || k.shift {
        if c.is_ascii_alphabetic() && !k.alt {
            return Ok(c.to_ascii_lowercase().to_string());
        }
        if let Some(l) = k.code.strip_prefix("Key").filter(|l| l.len() == 1) {
            return Ok(l.to_ascii_lowercase());
        }
        if let Some(d) = k.code.strip_prefix("Digit").filter(|d| d.len() == 1) {
            return Ok(d.to_string());
        }
        return Err(FILE_HINT.to_string());
    }
    Key::from_char(c)
        .map(|key| key.name().to_string())
        .ok_or_else(|| format!("`{c}` is not a key we can use in a shortcut"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(key: &str, code: &str, mods: &str) -> WebKey {
        WebKey {
            key: key.into(),
            code: code.into(),
            meta: mods.contains('m'),
            ctrl: mods.contains('c'),
            alt: mods.contains('a'),
            shift: mods.contains('s'),
        }
    }
    fn chord(k: WebKey) -> String {
        chord_from_web(&k).unwrap().unwrap().to_string()
    }

    #[test]
    fn meta_s_is_cmd_s() {
        assert_eq!(chord(k("s", "KeyS", "m")), "cmd+s");
        assert_eq!(chord(k("S", "KeyS", "ms")), "cmd+shift+s", "shifted letters are lowercase");
    }

    #[test]
    fn shift_arrow_is_shift_up() {
        assert_eq!(chord(k("ArrowUp", "ArrowUp", "s")), "shift+up");
        assert_eq!(chord(k("PageDown", "PageDown", "")), "pagedown");
    }

    #[test]
    fn modifier_only_is_none() {
        for key in ["Meta", "Control", "Alt", "Shift", "CapsLock", "Fn"] {
            assert_eq!(chord_from_web(&k(key, "", "")).unwrap(), None, "{key}");
        }
    }

    #[test]
    fn option_letters_and_digits_use_the_physical_key() {
        assert_eq!(chord(k("Ω", "KeyZ", "a")), "alt+z");
        assert_eq!(chord(k("¡", "Digit1", "a")), "alt+1");
        assert_eq!(chord(k("1", "Digit1", "s")), "shift+1");
        assert_eq!(chord(k("!", "Digit1", "s")), "shift+1", "shifted digits use the physical key");
    }

    #[test]
    fn option_or_shift_punctuation_is_a_clear_error() {
        let e = chord_from_web(&k("–", "Minus", "a")).unwrap_err();
        assert!(e.contains("user map"), "tells the tester what to do: {e}");
        assert!(chord_from_web(&k(":", "Semicolon", "s")).is_err());
    }

    #[test]
    fn punctuation_uses_the_typed_character_not_the_code() {
        // On an Italian layout the minus key sits where a US keyboard has Slash.
        assert_eq!(chord(k("-", "Slash", "m")), "cmd+minus");
        assert_eq!(chord(k("+", "BracketRight", "m")), "cmd+plus");
        assert_eq!(chord(k(",", "Comma", "")), "comma");
    }

    #[test]
    fn named_keys_and_function_keys() {
        assert_eq!(chord(k("F5", "F5", "")), "f5");
        assert_eq!(chord(k("F20", "F20", "m")), "cmd+f20");
        assert_eq!(chord(k("Escape", "Escape", "")), "escape");
        assert_eq!(chord(k(" ", "Space", "")), "space");
        assert_eq!(chord(k("Enter", "Enter", "c")), "ctrl+enter");
        assert_eq!(chord(k("Backspace", "Backspace", "")), "backspace");
        assert_eq!(chord(k("Delete", "Delete", "")), "delete");
        assert_eq!(chord(k("Tab", "Tab", "s")), "shift+tab");
    }

    #[test]
    fn unknown_or_unnamed_keys_are_errors() {
        assert!(chord_from_web(&k("ò", "Semicolon", "")).is_err());
        assert!(chord_from_web(&k("MediaPlayPause", "MediaPlayPause", "")).is_err());
        assert!(chord_from_web(&k("Dead", "Quote", "")).is_err());
    }
}
