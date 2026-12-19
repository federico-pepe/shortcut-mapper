//! First-run setup: which step comes next, the first user map, and the diagnostics text testers copy into an issue.

use mapper_core::preset::NONE_BASE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    Permissions,
    Daw,
    Keys,
}

impl SetupStep {
    /// The step after this one, or `None` when setup is finished.
    pub fn next(self) -> Option<SetupStep> {
        match self {
            SetupStep::Permissions => Some(SetupStep::Daw),
            SetupStep::Daw => Some(SetupStep::Keys),
            SetupStep::Keys => None,
        }
    }
}

/// What to show at start: `None` when the tester is ready to go.
pub fn setup_needed(has_usermap: bool, accessibility: bool, input_monitoring: bool) -> Option<SetupStep> {
    if !accessibility || !input_monitoring {
        Some(SetupStep::Permissions)
    } else if !has_usermap {
        Some(SetupStep::Daw)
    } else {
        None
    }
}

/// Where the tester's first keys come from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum KeyStart {
    /// The main DAW's own keys.
    Mine,
    /// Another DAW's keys (its preset id).
    Other { daw: String },
    /// No keys: the tester sets every one.
    Empty,
}

/// The first `usermap.json` for a tester.
pub fn initial_usermap(main_daw: &str, start: &KeyStart) -> String {
    let base = match start {
        KeyStart::Mine => main_daw,
        KeyStart::Other { daw } => daw,
        KeyStart::Empty => NONE_BASE,
    };
    let value = serde_json::json!({ "name": "my-shortcuts", "base": base });
    format!("{}\n", serde_json::to_string_pretty(&value).expect("a JSON value serialises"))
}

/// Facts a tester copies into a GitHub issue. Never includes the tester's key list.
#[derive(Debug, Clone)]
pub struct DiagInfo {
    pub app_version: String,
    pub macos_version: String,
    pub accessibility: bool,
    pub input_monitoring: bool,
    pub base: String,
    pub front_daw: Option<String>,
    pub override_count: usize,
    pub layout: String,
    pub notices: Vec<String>,
}

pub fn diagnostics(d: &DiagInfo) -> String {
    let yes = |b: bool| if b { "yes" } else { "no" };
    let mut text = format!(
        "DAW Shortcuts Mapper {}\nmacOS: {}\nAccessibility: {}\nInput Monitoring: {}\nBase: {}\nDAW in front: {}\nChanged keys: {}\nKeyboard layout: {}\n",
        d.app_version,
        d.macos_version,
        yes(d.accessibility),
        yes(d.input_monitoring),
        d.base,
        d.front_daw.as_deref().unwrap_or("none"),
        d.override_count,
        d.layout,
    );
    if !d.notices.is_empty() {
        text.push_str("Recent notices:\n");
        for n in &d.notices {
            text.push_str(&format!("- {n}\n"));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use mapper_core::actions::ActionVocab;
    use mapper_core::usermap::UserMap;

    #[test]
    fn permissions_come_first() {
        assert_eq!(setup_needed(false, false, true), Some(SetupStep::Permissions));
        assert_eq!(setup_needed(true, true, false), Some(SetupStep::Permissions), "even with a user map");
        assert_eq!(setup_needed(true, false, false), Some(SetupStep::Permissions));
    }

    #[test]
    fn no_usermap_asks_for_daw_then_keys() {
        assert_eq!(setup_needed(false, true, true), Some(SetupStep::Daw));
        assert_eq!(SetupStep::Permissions.next(), Some(SetupStep::Daw));
        assert_eq!(SetupStep::Daw.next(), Some(SetupStep::Keys));
        assert_eq!(SetupStep::Keys.next(), None);
    }

    #[test]
    fn ready_when_everything_exists() {
        assert_eq!(setup_needed(true, true, true), None);
    }

    #[test]
    fn initial_usermap_for_each_start_loads_and_validates() {
        let v = ActionVocab::bundled();
        let bases = [
            (KeyStart::Mine, "ableton-live"),
            (KeyStart::Other { daw: "reaper".into() }, "reaper"),
            (KeyStart::Empty, "none"),
        ];
        for (start, base) in bases {
            let json = initial_usermap("ableton-live", &start);
            let um = UserMap::load(&json, &v).unwrap_or_else(|e| panic!("{start:?}: {e}"));
            assert_eq!(um.base, base);
            assert!(um.overrides.is_empty() && um.unbound.is_empty());
        }
    }

    #[test]
    fn diagnostics_has_version_and_state_but_no_key_list() {
        let d = DiagInfo {
            app_version: "0.1.0".into(),
            macos_version: "26.0".into(),
            accessibility: true,
            input_monitoring: false,
            base: "ableton-live".into(),
            front_daw: Some("reaper".into()),
            override_count: 3,
            layout: "Italian - Pro".into(),
            notices: vec!["`mode.toggle_midi_map` has no binding in reaper".into()],
        };
        let text = diagnostics(&d);
        for want in ["0.1.0", "26.0", "Accessibility: yes", "Input Monitoring: no", "ableton-live", "reaper", "3", "Italian - Pro", "mode.toggle_midi_map"] {
            assert!(text.contains(want), "missing `{want}` in:\n{text}");
        }
        assert!(!text.contains("cmd+"), "no key list");
    }
}
