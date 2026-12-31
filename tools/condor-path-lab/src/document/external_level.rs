//! Resolves project-relative `.ldtkl` paths and reads external level bodies.
//! [`super::WorldSession::open`] checks each body's identity against its header.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use serde_json::Value;

use super::{DocumentError, SourceRevision, schema::validate_level_value};

/// Resolves an existing `externalRelPath` under the canonical project directory.
///
/// Rejects empty, rooted, prefixed, or parent-relative paths and symlinks that
/// resolve outside the project directory at the time of the check.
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

/// Reads and schema-checks the level at the supplied path, then captures its
/// revision in a separate read. Call [`canonicalize_external_path`] first for
/// an `externalRelPath` from a project header.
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
