//! Parse, validation, and construction errors from fixture loaders.
//!
//! Loaders use [`CorpusError`] for both `ArtifactLoadError` and `ArtifactDataError`.

use std::{
    num::{ParseFloatError, ParseIntError},
    string::FromUtf8Error,
};

use condor_geometry::PolygonValidationError;
use condor_grid::{FlowFieldBuildError, GridBuildError, GridEditError, GridSearchError};
use condor_navmesh::{DynamicNavmeshError, NavmeshValidationError, PreparedNavmeshBuildError};

/// Zero-based list or grid position within a fixture, not a TOML source location.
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

/// Failure while parsing a manifest or building its runtime inputs.
///
/// Constructors supply the artifact name and field location for contract
/// violations. Domain adapters such as [`Self::atlas`] and [`Self::benchmark`]
/// pass errors through `map_err` unchanged, without adding a domain tag.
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

    /// A required field is missing or blank.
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

    /// A coordinate, index, or size falls outside the loader's allowed range.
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

    /// A value conflicts with another field or a pack constraint.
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

    /// An identifier or index does not resolve to an entry in the pack.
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

    pub const fn atlas(source: Self) -> Self {
        source
    }

    pub const fn benchmark(source: Self) -> Self {
        source
    }

    pub const fn flow_field(source: Self) -> Self {
        source
    }

    pub const fn polygon(source: Self) -> Self {
        source
    }

    pub const fn any_angle(source: Self) -> Self {
        source
    }

    pub const fn mapf(source: Self) -> Self {
        source
    }

    pub const fn replanning(source: Self) -> Self {
        source
    }

    /// Replanning pack consistency failure without a specific trace or cell position.
    pub fn invalid_replanning(
        artifact: impl Into<String>,
        field: impl Into<String>,
        value: impl ToString,
    ) -> Self {
        Self::inconsistent_data(artifact, field, ArtifactContractLocation::NONE, value)
    }

    /// Passes a nested loader error to the enclosing pack without changing its diagnostic.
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
