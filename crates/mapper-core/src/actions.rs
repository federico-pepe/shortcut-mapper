//! The canonical, DAW-agnostic action vocabulary.

use std::collections::HashSet;

const ACTIONS_SCHEMA: &str = include_str!("../../../schemas/actions.schema.json");
pub const BUNDLED_VOCAB: &str = include_str!("../../../data/actions.json");

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct ActionId(pub String);

impl ActionId {
    pub fn new(s: &str) -> ActionId {
        ActionId(s.to_string())
    }
}

impl std::fmt::Display for ActionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ActionDef {
    pub id: ActionId,
    pub label: String,
    pub category: String,
}

#[derive(Debug, thiserror::Error)]
pub enum VocabError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("schema violation at {path}: {message}")]
    Schema { path: String, message: String },
    #[error("duplicate action id `{0}`")]
    Duplicate(ActionId),
}

#[derive(Debug, Clone)]
pub struct ActionVocab {
    defs: Vec<ActionDef>,
    ids: HashSet<ActionId>,
}

impl ActionVocab {
    pub fn load(json: &str) -> Result<ActionVocab, VocabError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        crate::schema::validate(ACTIONS_SCHEMA, &value)
            .map_err(|v| VocabError::Schema { path: v.path, message: v.message })?;
        #[derive(serde::Deserialize)]
        struct File {
            actions: Vec<ActionDef>,
        }
        let file: File = serde_json::from_value(value)?;
        let mut ids = HashSet::new();
        for def in &file.actions {
            if !ids.insert(def.id.clone()) {
                return Err(VocabError::Duplicate(def.id.clone()));
            }
        }
        Ok(ActionVocab { defs: file.actions, ids })
    }

    pub fn bundled() -> ActionVocab {
        ActionVocab::load(BUNDLED_VOCAB).expect("bundled vocabulary is valid")
    }

    pub fn contains(&self, id: &ActionId) -> bool {
        self.ids.contains(id)
    }

    pub fn all(&self) -> impl Iterator<Item = &ActionDef> {
        self.defs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_bundled_vocab() {
        let v = ActionVocab::load(BUNDLED_VOCAB).unwrap();
        assert!(v.all().count() >= 30);
    }

    #[test]
    fn ids_are_dotted_lowercase() {
        for a in ActionVocab::bundled().all() {
            let ok = a.id.0.split('.').count() >= 2
                && a.id.0.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c == '_'));
            assert!(ok, "bad id {}", a.id);
        }
    }

    #[test]
    fn rejects_duplicate_ids() {
        let json = r#"{"actions":[
            {"id":"edit.undo","label":"Undo","category":"edit"},
            {"id":"edit.undo","label":"Undo again","category":"edit"}]}"#;
        assert!(matches!(ActionVocab::load(json), Err(VocabError::Duplicate(id)) if id.0 == "edit.undo"));
    }

    #[test]
    fn rejects_malformed_id_via_schema() {
        let json = r#"{"actions":[{"id":"Edit-Undo","label":"Undo","category":"edit"}]}"#;
        assert!(matches!(ActionVocab::load(json), Err(VocabError::Schema { .. })));
    }

    #[test]
    fn contains_known_and_rejects_unknown() {
        let v = ActionVocab::bundled();
        assert!(v.contains(&ActionId::new("transport.play_stop")));
        assert!(!v.contains(&ActionId::new("transport.teleport")));
    }
}
