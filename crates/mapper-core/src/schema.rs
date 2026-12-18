//! JSON Schema validation shared by vocabulary, presets and user maps.

use serde_json::Value;

/// A schema violation: JSON path of the offending value plus a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaViolation {
    pub path: String,
    pub message: String,
}

pub(crate) fn validate(schema_src: &str, instance: &Value) -> Result<(), SchemaViolation> {
    let schema: Value = serde_json::from_str(schema_src).expect("bundled schema is valid JSON");
    let validator = jsonschema::validator_for(&schema).expect("bundled schema compiles");
    match validator.validate(instance) {
        Ok(()) => Ok(()),
        Err(e) => {
            let path = e.instance_path.to_string();
            Err(SchemaViolation {
                path: if path.is_empty() { "/".into() } else { path },
                message: e.to_string(),
            })
        }
    }
}
