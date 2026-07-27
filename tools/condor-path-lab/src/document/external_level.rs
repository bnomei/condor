//! External `.ldtkl` path canonicalization and loading.
//!
//! Resolves `externalRelPath` relative to the project directory with hard escape
//! guards (no absolute paths, no `..`), validates level JSON against the vendored
//! LDtk 1.5.3 schema, and returns bytes plus a [`SourceRevision`] for conflict
//! detection on save.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use serde_json::Value;

use super::{DocumentError, SourceRevision, schema::validate_level_value};

/// Resolves `externalRelPath` relative to the project directory with hard escape guards.
pub fn canonicalize_external_path(
    project_dir: &Path,
    external_rel_path: &str,
) -> Result<PathBuf, DocumentError> {
    if external_rel_path.is_empty() {
        return Err(DocumentError::Semantic("externalRelPath is empty".into()));
    }
    let rel = Path::new(external_rel_path);
    if rel.is_absolute() {
        return Err(DocumentError::Semantic(format!(
            "absolute externalRelPath is rejected: {external_rel_path}"
        )));
    }
    for component in rel.components() {
        match component {
            Component::ParentDir => {
                return Err(DocumentError::Semantic(format!(
                    "externalRelPath must not contain '..': {external_rel_path}"
                )));
            }
            Component::Prefix(_) | Component::RootDir => {
                return Err(DocumentError::Semantic(format!(
                    "externalRelPath must be a relative path: {external_rel_path}"
                )));
            }
            Component::CurDir | Component::Normal(_) => {}
        }
    }

    let project_dir = fs::canonicalize(project_dir).map_err(|source| DocumentError::Io {
        path: project_dir.to_path_buf(),
        source,
    })?;
    let joined = project_dir.join(rel);
    // External levels are loaded, never created. Canonicalizing the final
    // existing file closes both directory and symlink escape routes.
    let canonical = fs::canonicalize(&joined).map_err(|source| DocumentError::Io {
        path: joined.clone(),
        source,
    })?;

    if !canonical.starts_with(&project_dir) {
        return Err(DocumentError::Semantic(format!(
            "external path escapes project directory: {}",
            canonical.display()
        )));
    }
    Ok(canonical)
}

/// Loads an external level JSON document and captures its source revision.
pub fn load_external_level(path: &Path) -> Result<(Value, SourceRevision), DocumentError> {
    let bytes = fs::read(path).map_err(|source| DocumentError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|source| DocumentError::Json {
        path: path.to_path_buf(),
        source,
    })?;
    validate_level_value(&value)?;
    let revision = SourceRevision::capture(path)?;
    Ok((value, revision))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn rejects_parent_and_absolute_paths() {
        let dir = std::env::temp_dir().join("condor-path-lab-ext-test");
        let _ = fs::create_dir_all(&dir);
        assert!(canonicalize_external_path(&dir, "../x.ldtkl").is_err());
        assert!(canonicalize_external_path(&dir, "/tmp/x.ldtkl").is_err());
    }
}
