//! Error model for harness-owned fixture and corpus loading.
//!
//! [`CorpusError`] is the single fallible boundary for embedded TOML/binary corpora. Loaders
//! map parse failures, format-version mismatches, and field-level contract violations into
//! stable constructors so bench and test surfaces can report without depending on each domain's
//! private error graph. Domain wrappers (`any_angle`, `replanning`, …) are identity renames that
//! keep call sites readable at the domain boundary.
//!
//! Do not use this type for runtime search failures outside corpus materialization, and do not
//! serialize it into capture-report JSON (reports use plain strings / structured fields instead).

use std::{
    num::{ParseFloatError, ParseIntError},
    string::FromUtf8Error,
};

use condor_geometry::PolygonValidationError;
use condor_grid::{FlowFieldBuildError, GridBuildError, GridEditError, GridSearchError};
use condor_navmesh::{DynamicNavmeshError, NavmeshValidationError, PreparedNavmeshBuildError};

/// Optional position of a corpus-contract violation within an embedded fixture.
///
/// Prefer [`Self::NONE`] when the failure is pack-global (empty `pack_id`, bad version). Use
/// index/row/column constructors when pointing at a list entry or grid cell in a diagnostic.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArtifactContractLocation {
    pub index: Option<usize>,
    pub row: Option<usize>,
    pub column: Option<usize>,
}

impl ArtifactContractLocation {
    /// No list/cell position (pack-level or field-level only).
    pub const NONE: Self = Self {
        index: None,
        row: None,
        column: None,
    };

    /// Positions the failure at a zero-based collection index.
    pub const fn index(index: usize) -> Self {
        Self {
            index: Some(index),
            row: None,
            column: None,
        }
    }

    /// Positions the failure at a zero-based row (maps, grids).
    pub const fn row(row: usize) -> Self {
        Self {
            index: None,
            row: Some(row),
            column: None,
        }
    }

    /// Positions the failure at a zero-based row and column.
    pub const fn row_column(row: usize, column: usize) -> Self {
        Self {
            index: None,
            row: Some(row),
            column: Some(column),
        }
    }
}

/// Context-rich failure while parsing or materializing an owned corpus.
///
/// The detail is boxed so fixture loaders can return it without inflating their
/// result type across the bench boundary.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct CorpusError(Box<CorpusErrorKind>);

#[derive(Debug, thiserror::Error)]
enum CorpusErrorKind {
    #[error("unsupported {artifact} format version '{value}'")]
    UnsupportedVersion { artifact: String, value: String },
    #[error("{artifact} is missing required field '{field}'")]
    MissingRequiredField { artifact: String, field: String },
    #[error("{artifact} has an empty identifier field '{field}'")]
    EmptyIdentifier { artifact: String, field: String },
    #[error("{artifact} has an empty collection '{field}'")]
    EmptyCollection { artifact: String, field: String },
    #[error("{artifact} field '{field}' is out of bounds at {location:?}: {value}")]
    OutOfBounds {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("{artifact} has invalid value for '{field}' at {location:?}: {value}")]
    InvalidValue {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("{artifact} has invalid reference for '{field}' at {location:?}: {value}")]
    InvalidReference {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("{artifact} has inconsistent '{field}' at {location:?}: {value}")]
    InconsistentData {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("failed to parse corpus TOML: {0}")]
    Toml(toml::de::Error),
    #[error("failed to read corpus data: {0}")]
    Io(std::io::Error),
    #[error("invalid UTF-8 corpus data: {0}")]
    Utf8(FromUtf8Error),
    #[error("invalid integer in corpus data: {0}")]
    Integer(ParseIntError),
    #[error("invalid float in corpus data: {0}")]
    Float(ParseFloatError),
    #[error("invalid grid corpus dimensions: {0}")]
    GridBuild(GridBuildError),
    #[error("invalid grid corpus edit: {0}")]
    GridEdit(GridEditError),
    #[error("invalid grid corpus search: {0}")]
    GridSearch(GridSearchError),
    #[error("invalid flow-field corpus: {0}")]
    FlowField(FlowFieldBuildError),
    #[error("invalid polygon corpus: {0}")]
    PolygonValidation(PolygonValidationError),
    #[error("invalid navmesh corpus: {0}")]
    NavmeshValidation(NavmeshValidationError),
    #[error("invalid dynamic navmesh corpus: {0}")]
    DynamicNavmesh(DynamicNavmeshError),
    #[error("invalid prepared navmesh corpus: {0}")]
    PreparedNavmesh(PreparedNavmeshBuildError),
}

impl CorpusError {
    fn contract(kind: CorpusErrorKind) -> Self {
        Self(Box::new(kind))
    }

    /// Fixture declared a `format_version` this loader does not understand.
    pub fn unsupported_version(artifact: impl Into<String>, value: impl ToString) -> Self {
        Self::contract(CorpusErrorKind::UnsupportedVersion {
            artifact: artifact.into(),
            value: value.to_string(),
        })
    }

    /// Required TOML/JSON field absent after parse.
    pub fn missing_required_field(artifact: impl Into<String>, field: impl Into<String>) -> Self {
        Self::contract(CorpusErrorKind::MissingRequiredField {
            artifact: artifact.into(),
            field: field.into(),
        })
    }

    /// Identifier field present but empty after trim.
    pub fn empty_identifier(artifact: impl Into<String>, field: impl Into<String>) -> Self {
        Self::contract(CorpusErrorKind::EmptyIdentifier {
            artifact: artifact.into(),
            field: field.into(),
        })
    }

    /// Collection that must be non-empty for the pack contract.
    pub fn empty_collection(artifact: impl Into<String>, field: impl Into<String>) -> Self {
        Self::contract(CorpusErrorKind::EmptyCollection {
            artifact: artifact.into(),
            field: field.into(),
        })
    }

    /// Index or coordinate outside the declared grid/mesh bounds.
    pub fn out_of_bounds(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::contract(CorpusErrorKind::OutOfBounds {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        })
    }

    /// Cross-field inconsistency (counts, lengths, story-pack minima, …).
    pub fn inconsistent_data(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::contract(CorpusErrorKind::InconsistentData {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        })
    }

    /// Field present but not one of the allowed values for this contract.
    pub fn invalid_value(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::contract(CorpusErrorKind::InvalidValue {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        })
    }

    /// Named reference (map key, cell id, …) that does not resolve in the pack.
    pub fn invalid_reference(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::contract(CorpusErrorKind::InvalidReference {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        })
    }

    /// Domain tag for atlas load failures (identity wrapper for readable `?` maps).
    pub const fn atlas(source: Self) -> Self {
        source
    }

    /// Domain tag for benchmark scenario-pack failures.
    pub const fn benchmark(source: Self) -> Self {
        source
    }

    /// Domain tag for flow-field pack failures.
    pub const fn flow_field(source: Self) -> Self {
        source
    }

    /// Domain tag for polygonal scene pack failures.
    pub const fn polygon(source: Self) -> Self {
        source
    }

    /// Domain tag for any-angle pack / correctness failures.
    pub const fn any_angle(source: Self) -> Self {
        source
    }

    /// Domain tag for MAPF fixture failures.
    pub const fn mapf(source: Self) -> Self {
        source
    }

    /// Domain tag for replanning trace pack failures.
    pub const fn replanning(source: Self) -> Self {
        source
    }

    /// Replanning pack consistency failure without a row/column locus.
    pub fn invalid_replanning(
        artifact: impl Into<String>,
        field: impl Into<String>,
        value: impl ToString,
    ) -> Self {
        Self::inconsistent_data(artifact, field, ArtifactContractLocation::NONE, value)
    }

    /// Historical alias: returns `self` unchanged (callers that once split load vs data errors).
    pub fn into_data(self) -> Self {
        self
    }
}

macro_rules! corpus_from {
    ($type:ty, $variant:ident) => {
        impl From<$type> for CorpusError {
            fn from(source: $type) -> Self {
                Self::contract(CorpusErrorKind::$variant(source))
            }
        }
    };
}

corpus_from!(toml::de::Error, Toml);
corpus_from!(std::io::Error, Io);
corpus_from!(FromUtf8Error, Utf8);
corpus_from!(ParseIntError, Integer);
corpus_from!(ParseFloatError, Float);
corpus_from!(GridBuildError, GridBuild);
corpus_from!(GridEditError, GridEdit);
corpus_from!(GridSearchError, GridSearch);
corpus_from!(FlowFieldBuildError, FlowField);
corpus_from!(PolygonValidationError, PolygonValidation);
corpus_from!(NavmeshValidationError, NavmeshValidation);
corpus_from!(DynamicNavmeshError, DynamicNavmesh);
corpus_from!(PreparedNavmeshBuildError, PreparedNavmesh);
