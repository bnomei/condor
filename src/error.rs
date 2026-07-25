//! Root-owned structured errors for embedded polygon-pack loading.
//!
//! # Facade role
//!
//! This module is **root-owned** on the public facade (not a re-export from an
//! owner crate). [`crate::polygonal`] uses it to preserve typed parser,
//! validation, and oracle failures while loading embedded public polygon packs.
//! Domain build errors it wraps (`GridBuildError`, `PolygonValidationError`,
//! `NavmeshValidationError`, …) remain owned by their domain crates.
//!
//! # Error layers
//!
//! Pack loading surfaces errors at two layers:
//! - [`ArtifactLoadError`] is the **public load boundary**: which embedded pack
//!   family failed while preserving the concrete source chain.
//! - [`ArtifactDataError`] is the **data/contract failure**: I/O, parse, domain build,
//!   or a typed [`ArtifactContractError`] when a decoded payload violates its schema.
//!
//! Prefer matching on the load-boundary family at API edges, then drill into
//! `ArtifactDataError::Contract` / [`ArtifactContractError::kind`] for stable
//! machine-readable categories without string-parsing display text.
//!
//! The public loader is gated by `polygonal`; nested source variants also follow
//! their domain feature requirements.

use crate::polygonal::PolygonValidationError;
#[cfg(feature = "grid")]
use crate::{FlowFieldBuildError, GridBuildError, GridEditError, GridSearchError};
#[cfg(feature = "navmesh")]
use crate::{
    PreparedNavmeshBuildError,
    navmesh::{DynamicNavmeshError, NavmeshValidationError},
};

/// Concrete parser, I/O, validation, or materialization failure behind a loader.
///
/// Domain build failures (`GridBuild`, `NavmeshValidation`, …) and
/// [`ArtifactContractError`] (via [`Self::Contract`]) both live here so loaders
/// can unify transport/format errors with payload-contract violations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ArtifactDataError {
    #[error("I/O failure: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("invalid integer: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
    #[error("invalid floating-point number: {0}")]
    ParseFloat(#[from] std::num::ParseFloatError),
    #[error("invalid TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[cfg(feature = "grid")]
    #[error("grid construction failed: {0}")]
    GridBuild(#[from] GridBuildError),
    #[cfg(feature = "grid")]
    #[error("grid edit failed: {0}")]
    GridEdit(#[from] GridEditError),
    #[cfg(feature = "grid")]
    #[error("grid search failed: {0}")]
    GridSearch(#[from] GridSearchError),
    #[error("polygon validation failed: {0}")]
    PolygonValidation(#[from] PolygonValidationError),
    #[cfg(feature = "navmesh")]
    #[error("navmesh validation failed: {0}")]
    NavmeshValidation(#[from] NavmeshValidationError),
    #[cfg(feature = "navmesh")]
    #[error("dynamic navmesh validation failed: {0}")]
    DynamicNavmesh(#[from] DynamicNavmeshError),
    #[cfg(feature = "navmesh")]
    #[error("prepared navmesh construction failed: {0}")]
    PreparedNavmesh(#[from] PreparedNavmeshBuildError),
    #[cfg(feature = "grid")]
    #[error("flow-field construction failed: {0}")]
    FlowField(#[from] FlowFieldBuildError),
    #[error(transparent)]
    Contract(Box<ArtifactContractError>),
}

/// Stable category for decoded artifact contract violations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArtifactContractKind {
    UnsupportedVersion,
    MissingRequiredField,
    EmptyIdentifier,
    EmptyCollection,
    OutOfBounds,
    InvalidReference,
    InconsistentData,
    InvalidValue,
}

/// Typed artifact-contract failure with machine-readable identity and values.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ArtifactContractError {
    #[error("unsupported {field} {value} for {artifact}")]
    UnsupportedVersion {
        artifact: String,
        field: String,
        value: String,
    },
    #[error("{artifact} is missing required field {field}")]
    MissingRequiredField { artifact: String, field: String },
    #[error("{artifact} has an empty identifier in {field}")]
    EmptyIdentifier { artifact: String, field: String },
    #[error("{artifact} has an empty collection in {field}")]
    EmptyCollection { artifact: String, field: String },
    #[error("{artifact} field {field} is out of bounds at {location:?}: {value}")]
    OutOfBounds {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("{artifact} field {field} has an invalid reference at {location:?}: {value}")]
    InvalidReference {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("{artifact} fields are inconsistent at {location:?}: {field}={value}")]
    InconsistentData {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
    #[error("{artifact} field {field} has invalid value at {location:?}: {value}")]
    InvalidValue {
        artifact: String,
        field: String,
        location: ArtifactContractLocation,
        value: String,
    },
}

/// Optional position of a contract violation within a decoded artifact.
///
/// Fields are independent hints (list index and/or grid row/column). Absent
/// coordinates mean the violation is artifact-wide or the loader did not attach
/// a finer location.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArtifactContractLocation {
    pub index: Option<usize>,
    pub row: Option<usize>,
    pub column: Option<usize>,
}

impl ArtifactContractLocation {
    /// No positional context (artifact-wide or unspecified).
    pub const NONE: Self = Self {
        index: None,
        row: None,
        column: None,
    };

    /// Violation at a single collection index (scenario list, portal list, …).
    pub const fn index(index: usize) -> Self {
        Self {
            index: Some(index),
            row: None,
            column: None,
        }
    }

    /// Violation on a map/grid row without a column.
    pub const fn row(row: usize) -> Self {
        Self {
            index: None,
            row: Some(row),
            column: None,
        }
    }

    /// Violation at a map/grid cell (`row`, `column`).
    pub const fn row_column(row: usize, column: usize) -> Self {
        Self {
            index: None,
            row: Some(row),
            column: Some(column),
        }
    }
}

impl ArtifactContractError {
    /// Stable category for this error, independent of field names and display text.
    ///
    /// Use for routing, metrics, and fixture assertions without matching every
    /// payload-bearing variant arm.
    pub const fn kind(&self) -> ArtifactContractKind {
        match self {
            Self::UnsupportedVersion { .. } => ArtifactContractKind::UnsupportedVersion,
            Self::MissingRequiredField { .. } => ArtifactContractKind::MissingRequiredField,
            Self::EmptyIdentifier { .. } => ArtifactContractKind::EmptyIdentifier,
            Self::EmptyCollection { .. } => ArtifactContractKind::EmptyCollection,
            Self::OutOfBounds { .. } => ArtifactContractKind::OutOfBounds,
            Self::InvalidReference { .. } => ArtifactContractKind::InvalidReference,
            Self::InconsistentData { .. } => ArtifactContractKind::InconsistentData,
            Self::InvalidValue { .. } => ArtifactContractKind::InvalidValue,
        }
    }
}

impl ArtifactDataError {
    /// Contract factory: unsupported `format_version` for a named artifact pack.
    pub(crate) fn unsupported_version(artifact: impl Into<String>, value: impl ToString) -> Self {
        Self::Contract(Box::new(ArtifactContractError::UnsupportedVersion {
            artifact: artifact.into(),
            field: "format_version".into(),
            value: value.to_string(),
        }))
    }

    /// Contract factory: required schema field absent from a decoded pack.
    pub(crate) fn missing_required_field(
        artifact: impl Into<String>,
        field: impl Into<String>,
    ) -> Self {
        Self::Contract(Box::new(ArtifactContractError::MissingRequiredField {
            artifact: artifact.into(),
            field: field.into(),
        }))
    }

    /// Contract factory: identifier field present but empty/whitespace-only.
    pub(crate) fn empty_identifier(artifact: impl Into<String>, field: impl Into<String>) -> Self {
        Self::Contract(Box::new(ArtifactContractError::EmptyIdentifier {
            artifact: artifact.into(),
            field: field.into(),
        }))
    }

    /// Contract factory: field value points at a missing or foreign entity.
    pub(crate) fn invalid_reference(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::Contract(Box::new(ArtifactContractError::InvalidReference {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        }))
    }

    /// Contract factory: related fields disagree at an optional location.
    pub(crate) fn inconsistent_data(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::Contract(Box::new(ArtifactContractError::InconsistentData {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        }))
    }

    /// Contract factory: field present but not a legal domain value.
    pub(crate) fn invalid_value(
        artifact: impl Into<String>,
        field: impl Into<String>,
        location: ArtifactContractLocation,
        value: impl ToString,
    ) -> Self {
        Self::Contract(Box::new(ArtifactContractError::InvalidValue {
            artifact: artifact.into(),
            field: field.into(),
            location,
            value: value.to_string(),
        }))
    }
}

/// Public loading boundary: identifies the artifact family and preserves its source.
///
/// Variants name the **loader surface** (atlas maps, benchmark packs, story/fixture
/// packs for polygon/navmesh/MAPF/replanning/any-angle, …). The nested
/// [`ArtifactDataError`] holds parse, I/O, materialization, or contract detail.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ArtifactLoadError {
    #[error("failed to load Moving AI atlas data: {source}")]
    Atlas {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load benchmark scenario data: {source}")]
    Benchmark {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load polygon scene data: {source}")]
    Polygon {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load navmesh data: {source}")]
    Navmesh {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load flow-field data: {source}")]
    FlowField {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load MAPF data: {source}")]
    Mapf {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load replanning data: {source}")]
    Replanning {
        #[source]
        source: ArtifactDataError,
    },
    #[error("failed to load any-angle benchmark data: {source}")]
    AnyAngle {
        #[source]
        source: ArtifactDataError,
    },
}

impl ArtifactLoadError {
    /// Load-boundary factory for the polygon pack family.
    pub(crate) const fn polygon(source: ArtifactDataError) -> Self {
        Self::Polygon { source }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{
        ArtifactContractError, ArtifactContractLocation, ArtifactDataError, ArtifactLoadError,
    };

    #[test]
    fn benchmark_toml_error_preserves_concrete_source_chain() {
        let parse_error = toml::from_str::<u32>("not = [valid").unwrap_err();
        let error = ArtifactLoadError::Benchmark {
            source: parse_error.into(),
        };

        assert!(matches!(
            &error,
            ArtifactLoadError::Benchmark {
                source: ArtifactDataError::Toml(_)
            }
        ));
        let data_source = error
            .source()
            .expect("loader error should expose data source");
        assert!(
            data_source.source().is_some(),
            "TOML source should be chained"
        );
    }

    #[test]
    fn unsupported_version_exposes_exact_typed_data() {
        let error = ArtifactDataError::unsupported_version("benchmark pack", 7);
        let ArtifactDataError::Contract(contract) = error else {
            panic!("expected contract error");
        };
        assert_eq!(
            *contract,
            ArtifactContractError::UnsupportedVersion {
                artifact: "benchmark pack".into(),
                field: "format_version".into(),
                value: "7".into(),
            }
        );
    }

    #[test]
    fn empty_identifier_exposes_exact_typed_data() {
        let error = ArtifactDataError::empty_identifier("benchmark pack", "pack_id");
        let ArtifactDataError::Contract(contract) = error else {
            panic!("expected contract error");
        };
        assert_eq!(
            *contract,
            ArtifactContractError::EmptyIdentifier {
                artifact: "benchmark pack".into(),
                field: "pack_id".into(),
            }
        );
    }

    #[test]
    fn missing_field_exposes_exact_typed_data() {
        let error = ArtifactDataError::missing_required_field("scenario-1", "source_map");
        let ArtifactDataError::Contract(contract) = error else {
            panic!("expected contract error");
        };
        assert_eq!(
            *contract,
            ArtifactContractError::MissingRequiredField {
                artifact: "scenario-1".into(),
                field: "source_map".into(),
            }
        );
    }

    #[test]
    fn invalid_reference_exposes_exact_typed_data() {
        let error = ArtifactDataError::invalid_reference(
            "mesh-1",
            "portals.left",
            ArtifactContractLocation::index(3),
            "missing-cell",
        );
        let ArtifactDataError::Contract(contract) = error else {
            panic!("expected contract error");
        };
        assert_eq!(
            *contract,
            ArtifactContractError::InvalidReference {
                artifact: "mesh-1".into(),
                field: "portals.left".into(),
                location: ArtifactContractLocation::index(3),
                value: "missing-cell".into(),
            }
        );
    }

    #[test]
    fn invalid_value_exposes_exact_typed_data() {
        let error = ArtifactDataError::invalid_value(
            "scenario-1",
            "movement_model",
            ArtifactContractLocation::NONE,
            "hex",
        );
        let ArtifactDataError::Contract(contract) = error else {
            panic!("expected contract error");
        };
        assert_eq!(
            *contract,
            ArtifactContractError::InvalidValue {
                artifact: "scenario-1".into(),
                field: "movement_model".into(),
                location: ArtifactContractLocation::NONE,
                value: "hex".into(),
            }
        );
    }
}
