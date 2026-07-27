//! LDtk 1.5.3 schema vendoring, compatibility repairs, and source revisions.
//!
//! Validates project/level JSON against the checked-in schema, applies narrow
//! compatibility repairs for known LDtk shape drift, and captures
//! [`SourceRevision`] (len, mtime, SHA-256) so saves can detect on-disk races.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::SystemTime,
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::DocumentError;

/// Canonical on-disk identity used for conflict detection before save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRevision {
    /// Absolute or session path of the watched file.
    pub path: PathBuf,
    /// Byte length at capture time.
    pub len: u64,
    /// Filesystem mtime when available.
    pub modified: Option<SystemTime>,
    /// SHA-256 of exact file bytes at capture time.
    pub sha256: [u8; 32],
}

impl SourceRevision {
    /// Reads path metadata and hashes exact bytes.
    pub fn capture(path: &Path) -> Result<Self, DocumentError> {
        let bytes = fs::read(path).map_err(|source| DocumentError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let meta = fs::metadata(path).map_err(|source| DocumentError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(Self {
            path: path.to_path_buf(),
            len: meta.len(),
            modified: meta.modified().ok(),
            sha256: hash_bytes(&bytes),
        })
    }

    /// Re-reads the path and reports whether content still matches this revision.
    pub fn matches_disk(&self) -> Result<bool, DocumentError> {
        let current = Self::capture(&self.path)?;
        let modified_matches = match (self.modified, current.modified) {
            (Some(expected), Some(actual)) => expected == actual,
            _ => true,
        };
        Ok(current.sha256 == self.sha256 && current.len == self.len && modified_matches)
    }

    /// Lowercase hex encoding of the content digest for conflict diagnostics.
    pub fn sha256_hex(&self) -> String {
        self.sha256.iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// SHA-256 digest of exact file bytes used by `SourceRevision` and the schema pin.
pub fn hash_bytes(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Expected pinned digest for the vendored 1.5.3 schema.
pub const SCHEMA_SHA256_HEX: &str =
    "b96ca8a106d12c5bf8aa42da223a4ceb02e93dcfbb0d1b49fbbaeb9959264bda";

const SCHEMA_JSON: &str = include_str!("../../schemas/ldtk-1.5.3.json");

fn repaired_project_schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| {
        assert_eq!(
            hex::encode(hash_bytes(SCHEMA_JSON.as_bytes())),
            SCHEMA_SHA256_HEX,
            "vendored LDtk schema digest mismatch"
        );
        let mut schema: Value =
            serde_json::from_str(SCHEMA_JSON).expect("vendored LDtk schema is valid JSON");
        apply_compatibility_repairs(&mut schema);
        schema
    })
}

fn repaired_level_schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| {
        let project = repaired_project_schema().clone();
        // External .ldtkl roots are Level documents.
        let level = project
            .pointer("/otherTypes/Level")
            .cloned()
            .unwrap_or_else(|| project.clone());
        // Wrap so draft-07 validators accept a standalone schema object.
        json!({
            "$schema": "http://json-schema.org/draft-07/schema#",
            "title": "LDtk 1.5.3 external Level",
            "definitions": project.get("definitions").cloned().unwrap_or(json!({})),
            "otherTypes": project.get("otherTypes").cloned().unwrap_or(json!({})),
            "allOf": [ level ]
        })
    })
}

/// Confirmed 1.5.3 compatibility repairs from the frozen handoff.
fn apply_compatibility_repairs(schema: &mut Value) {
    // The vendored export names the draft-07 meta-schema using an HTTPS URI
    // that jsonschema treats as a remote resource. Normalize only the
    // meta-schema identifier so validation remains offline and shape-neutral.
    if let Some(root) = schema.as_object_mut() {
        root.insert(
            "$schema".into(),
            Value::String("http://json-schema.org/draft-07/schema#".into()),
        );
    }

    // EntityPreview is present in 1.5.3 exports but may be missing from older enum lists.
    if let Some(modes) = schema
        .pointer_mut("/LdtkJsonRoot/definitions/FieldDefinition/properties/editorDisplayMode/enum")
        && let Some(arr) = modes.as_array_mut()
    {
        let has = arr.iter().any(|v| v.as_str() == Some("EntityPreview"));
        if !has {
            arr.push(Value::String("EntityPreview".into()));
        }
    }
    // Also repair alternate FieldDef paths used by some schema layouts.
    repair_enum_add(schema, "EntityPreview");

    // Accept generated Level.__header__ objects on root and level documents.
    inject_header_property(schema);
}

fn repair_enum_add(schema: &mut Value, value: &str) {
    fn walk(node: &mut Value, value: &str) {
        match node {
            Value::Object(map) => {
                if let Some(Value::Array(arr)) = map.get_mut("enum") {
                    let looks_like_display_mode = arr.iter().any(|v| {
                        matches!(
                            v.as_str(),
                            Some("Hidden" | "ValueOnly" | "NameAndValue" | "EntityName")
                        )
                    });
                    if looks_like_display_mode && !arr.iter().any(|v| v.as_str() == Some(value)) {
                        arr.push(Value::String(value.into()));
                    }
                }
                for child in map.values_mut() {
                    walk(child, value);
                }
            }
            Value::Array(arr) => {
                for child in arr {
                    walk(child, value);
                }
            }
            _ => {}
        }
    }
    walk(schema, value);
}

fn inject_header_property(schema: &mut Value) {
    fn inject(obj: &mut serde_json::Map<String, Value>) {
        let props = obj
            .entry("properties")
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        if let Some(props) = props.as_object_mut() {
            props.entry("__header__".to_string()).or_insert_with(|| {
                json!({
                    "type": "object",
                    "additionalProperties": true
                })
            });
        }
    }

    if let Some(Value::Object(root)) = schema.get_mut("LdtkJsonRoot") {
        inject(root);
    }
    if let Some(Value::Object(other)) = schema.get_mut("otherTypes")
        && let Some(Value::Object(level)) = other.get_mut("Level")
    {
        inject(level);
    }
    // Walk definitions for Level-like objects.
    if let Some(Value::Object(defs)) = schema.get_mut("definitions") {
        for (key, value) in defs.iter_mut() {
            if key.contains("Level")
                && let Value::Object(obj) = value
            {
                inject(obj);
            }
        }
    }
}

/// Validates a root project document against the repaired 1.5.3 schema.
pub fn validate_project_value(value: &Value) -> Result<(), DocumentError> {
    validate_with(repaired_project_schema(), value)
}

/// Validates an external level document against `#/otherTypes/Level`.
pub fn validate_level_value(value: &Value) -> Result<(), DocumentError> {
    validate_with(repaired_level_schema(), value)
}

fn validate_with(schema: &Value, instance: &Value) -> Result<(), DocumentError> {
    let validator = jsonschema::options()
        .with_draft(jsonschema::Draft::Draft7)
        .should_validate_formats(false)
        .build(schema)
        .map_err(|err| DocumentError::Schema(err.to_string()))?;
    let errors: Vec<String> = validator
        .iter_errors(instance)
        .take(8)
        .map(|err| format!("{}: {}", err.instance_path, err))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(DocumentError::Schema(errors.join("; ")))
    }
}

/// Tiny hex encoder so we do not need an extra crate for the schema pin check.
mod hex {
    /// Lowercase hex digest of a fixed 32-byte SHA-256 pin.
    pub fn encode(bytes: [u8; 32]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendored_schema_digest_matches_pin() {
        assert_eq!(
            hex::encode(hash_bytes(SCHEMA_JSON.as_bytes())),
            SCHEMA_SHA256_HEX
        );
    }
}
