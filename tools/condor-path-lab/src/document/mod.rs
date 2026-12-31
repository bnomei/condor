//! Editing and assignment for a single LDtk 1.5.3 world.
//!
//! [`WorldSession`] owns project and level JSON, patch history, and save conflicts.
//! [`ActiveSurface`] exposes the level and its optional [`crate::corpus`] fields
//! to [`crate::projection`] without handing out mutable document access.

mod assignment;
mod external_level;
mod ldtk;
mod patch;
mod schema;

pub use assignment::{
    AssignmentConfig, AssignmentError, AssignmentState, ResolvedGoal, reroll_assignment_seed,
    resolve_assignments,
};
pub use external_level::{canonicalize_external_path, load_external_level};
pub use ldtk::{
    ActiveSurface, EntityView, FieldView, IntGridValueMapping, LevelHandle, LevelStorage, Rgb,
    SurfaceKey, TerrainClass, TerrainKind, WorldScope, WorldSession, resolve_project_path,
};
pub use patch::{DocumentPatch, PatchHistory, apply_patch, invert_patch};
pub use schema::{SourceRevision, validate_level_value, validate_project_value};

use std::{fmt, io, path::PathBuf};

/// Project, level, and assignment failures shared by the TUI and headless runner.
#[derive(Debug)]
pub enum DocumentError {
    /// Filesystem read/write failure at `path`.
    Io { path: PathBuf, source: io::Error },
    /// JSON parse/serialize failure at `path`.
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    /// LDtk schema validation failed.
    Schema(String),
    /// Document or edit violates a Path Lab constraint outside the JSON schema.
    Semantic(String),
    /// Unsupported `jsonVersion` (Path Lab requires `"1.5.3"`).
    Version { found: String },
    /// More than one explicit world; Path Lab accepts only root levels or one world.
    MultiWorld { count: usize },
    /// The dirty file's revision differs from the one recorded by the session.
    Conflict { path: PathBuf, detail: String },
    /// Level switch blocked while another document buffer is dirty.
    DirtySwitch,
    /// No project path resolved for load/save.
    MissingProjectPath,
    /// External editor launch or handshake failed.
    ExternalEditor(String),
    /// Agent→Goal assignment could not resolve a participant.
    Assignment(AssignmentError),
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "io error for {}: {source}", path.display()),
            Self::Json { path, source } => {
                write!(f, "json error for {}: {source}", path.display())
            }
            Self::Schema(msg) => write!(f, "schema validation failed: {msg}"),
            Self::Semantic(msg) => write!(f, "semantic validation failed: {msg}"),
            Self::Version { found } => write!(
                f,
                "unsupported LDtk jsonVersion {found:?}; Path Lab requires \"1.5.3\""
            ),
            Self::MultiWorld { count } => write!(
                f,
                "project has {count} explicit worlds; Path Lab accepts only an implicit root or exactly one world"
            ),
            Self::Conflict { path, detail } => {
                write!(f, "external conflict for {}: {detail}", path.display())
            }
            Self::DirtySwitch => write!(
                f,
                "another document is dirty; save or discard before switching levels"
            ),
            Self::MissingProjectPath => write!(
                f,
                "no project path: pass WORLD.LDTK, set CONDOR_PATH_LAB_WORLD, or provide ./world.ldtk"
            ),
            Self::ExternalEditor(msg) => write!(f, "external editor: {msg}"),
            Self::Assignment(err) => write!(f, "assignment: {err}"),
        }
    }
}

impl std::error::Error for DocumentError {}

impl From<AssignmentError> for DocumentError {
    fn from(value: AssignmentError) -> Self {
        Self::Assignment(value)
    }
}
