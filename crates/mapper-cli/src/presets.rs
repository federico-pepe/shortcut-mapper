//! Saved presets: named copies of a user map, one file each in `<config dir>/keymaps/`.
//! The active map is still `usermap.json`; this module only knows the folder.

use crate::edit::save_atomic;
use mapper_core::actions::ActionVocab;
use mapper_core::usermap::UserMap;
use serde_json::Value;
use std::path::{Path, PathBuf};

const MAX_NAME: usize = 60;

/// One file in the `keymaps` folder, as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SavedPreset {
    pub name: String,
    pub base: String,
    /// Why the file cannot be used, if it cannot.
    pub problem: Option<String>,
}

fn folder(dir: &Path) -> PathBuf {
    dir.join("keymaps")
}

fn file(dir: &Path, name: &str) -> PathBuf {
    folder(dir).join(format!("{name}.json"))
}

/// The trimmed name, or why it is refused: letters, digits, spaces, `-` and `_`, 1 to 60 characters.
pub fn valid_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("give the preset a name".into());
    }
    if name.chars().count() > MAX_NAME {
        return Err(format!("the name can have at most {MAX_NAME} characters"));
    }
    if !name.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_') {
        return Err("use only letters, digits, spaces, - and _ in the name".into());
    }
    Ok(name.to_string())
}

fn names_on_disk(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder(dir)) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                return None;
            }
            path.file_stem().and_then(|s| s.to_str()).filter(|s| !s.starts_with('.')).map(String::from)
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// Every preset file, sorted by name. A file that is not a valid user map is listed with its problem.
pub fn list(dir: &Path, vocab: &ActionVocab) -> Vec<SavedPreset> {
    names_on_disk(dir)
        .into_iter()
        .map(|name| {
            let loaded = std::fs::read_to_string(file(dir, &name))
                .map_err(|e| format!("cannot read the file: {e}"))
                .and_then(|json| UserMap::load(&json, vocab).map_err(|e| e.to_string()));
            match loaded {
                Ok(um) => SavedPreset { name, base: um.base, problem: None },
                Err(problem) => SavedPreset { name, base: String::new(), problem: Some(problem) },
            }
        })
        .collect()
}

/// The text of a preset file.
pub fn read(dir: &Path, name: &str) -> Result<String, String> {
    let name = valid_name(name)?;
    std::fs::read_to_string(file(dir, &name)).map_err(|_| format!("there is no preset called \"{name}\""))
}

/// The same map with its `name` field set.
fn with_name(json: &str, name: &str) -> Result<String, String> {
    let mut value: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let map = value.as_object_mut().ok_or("a user map must be a JSON object")?;
    map.insert("name".into(), Value::String(name.to_string()));
    Ok(format!("{}\n", serde_json::to_string_pretty(&value).expect("a JSON value serialises")))
}

fn clash(dir: &Path, name: &str) -> Option<String> {
    names_on_disk(dir).into_iter().find(|n| n.to_lowercase() == name.to_lowercase() && n != name)
}

/// Write `json` as the preset `name` (replacing a preset of the same name). Returns the text written.
pub fn save(dir: &Path, name: &str, json: &str) -> Result<String, String> {
    let name = valid_name(name)?;
    if let Some(other) = clash(dir, &name) {
        return Err(format!("a preset called \"{other}\" already exists"));
    }
    let text = with_name(json, &name)?;
    std::fs::create_dir_all(folder(dir)).map_err(|e| format!("cannot create the keymaps folder: {e}"))?;
    save_atomic(&file(dir, &name), &text).map_err(|e| format!("cannot save the preset: {e}"))?;
    Ok(text)
}

pub fn rename(dir: &Path, from: &str, to: &str) -> Result<String, String> {
    let to = valid_name(to)?;
    let json = read(dir, from)?;
    let from = valid_name(from)?;
    if names_on_disk(dir).iter().any(|n| n.to_lowercase() == to.to_lowercase() && *n != from) {
        return Err(format!("a preset called \"{to}\" already exists"));
    }
    let text = with_name(&json, &to)?;
    // Write under the old name, then move. Never "write the new file, delete the old one": when only the case
    // changes, a case-insensitive disk has one file for both names, and the delete would take the preset with it.
    save_atomic(&file(dir, &from), &text).map_err(|e| format!("cannot save the preset: {e}"))?;
    std::fs::rename(file(dir, &from), file(dir, &to)).map_err(|e| format!("cannot rename the preset: {e}"))?;
    Ok(to)
}

pub fn delete(dir: &Path, name: &str) -> Result<(), String> {
    let name = valid_name(name)?;
    std::fs::remove_file(file(dir, &name)).map_err(|_| format!("there is no preset called \"{name}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = r#"{"name":"m","base":"reaper"}"#;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dsm-presets-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_follow_the_rules() {
        assert_eq!(valid_name("  My keys-2_x ").unwrap(), "My keys-2_x");
        for bad in ["", "   ", "a/b", "..", ".hidden", "a\0b", "a.b", &"x".repeat(61)] {
            assert!(valid_name(bad).is_err(), "{bad:?} must be refused");
        }
        assert!(valid_name(&"x".repeat(60)).is_ok());
    }

    #[test]
    fn save_then_list_and_read_back() {
        let d = temp("save");
        let text = save(&d, "Mine", MAP).unwrap();
        assert!(text.contains("\"name\": \"Mine\""), "the name field follows the file name");
        let all = list(&d, &ActionVocab::bundled());
        assert_eq!(all, vec![SavedPreset { name: "Mine".into(), base: "reaper".into(), problem: None }]);
        assert_eq!(read(&d, "Mine").unwrap(), text);
        assert!(save(&d, "Mine", MAP).is_ok(), "saving again under the same name replaces it");
    }

    #[test]
    fn a_name_that_differs_only_in_case_is_refused() {
        let d = temp("case");
        save(&d, "mine", MAP).unwrap();
        assert!(save(&d, "Mine", MAP).unwrap_err().contains("mine"));
    }

    #[test]
    fn a_bad_file_is_listed_with_its_problem_and_does_not_hide_the_others() {
        let d = temp("bad");
        save(&d, "Good", MAP).unwrap();
        std::fs::write(folder(&d).join("Bad.json"), "not json").unwrap();
        std::fs::write(folder(&d).join("notes.txt"), "ignored").unwrap();
        let all = list(&d, &ActionVocab::bundled());
        assert_eq!(all.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), vec!["Bad", "Good"]);
        assert!(all[0].problem.is_some() && all[1].problem.is_none());
    }

    #[test]
    fn a_file_is_listed_under_its_file_name_even_if_its_name_field_differs() {
        let d = temp("name-field");
        std::fs::create_dir_all(folder(&d)).unwrap();
        std::fs::write(folder(&d).join("Copied.json"), MAP).unwrap();
        assert_eq!(list(&d, &ActionVocab::bundled())[0].name, "Copied");
    }

    #[test]
    fn rename_moves_the_file_and_rewrites_its_name_field() {
        let d = temp("rename");
        save(&d, "One", MAP).unwrap();
        save(&d, "Two", MAP).unwrap();
        assert_eq!(rename(&d, "One", "Three").unwrap(), "Three");
        assert!(read(&d, "One").is_err());
        assert!(read(&d, "Three").unwrap().contains("\"name\": \"Three\""));
        assert!(rename(&d, "Three", "two").is_err(), "a name that is taken, in any case");
        assert_eq!(rename(&d, "Three", "THREE").unwrap(), "THREE", "a change of case only is allowed");
        // On a case-insensitive disk (the macOS default) both names are one file: it must survive.
        assert!(read(&d, "THREE").unwrap().contains("\"THREE\""), "the preset is still there, with its new name");
        assert_eq!(names_on_disk(&d).iter().filter(|n| n.to_lowercase() == "three").collect::<Vec<_>>(), ["THREE"]);
    }

    #[test]
    fn delete_removes_the_file_and_a_missing_name_is_an_error() {
        let d = temp("delete");
        save(&d, "One", MAP).unwrap();
        delete(&d, "One").unwrap();
        assert!(list(&d, &ActionVocab::bundled()).is_empty());
        assert!(delete(&d, "One").is_err());
        assert!(read(&d, "../usermap").is_err(), "a path is not a name");
    }
}
