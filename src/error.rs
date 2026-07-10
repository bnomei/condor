//! Structured load errors for manifests, fixtures, and story packs.

use crate::{
    FlowFieldBuildError, GridBuildError, GridEditError, GridSearchError, PreparedNavmeshBuildError,
    navmesh::{DynamicNavmeshError, NavmeshValidationError},
    polygonal::PolygonValidationError,
};

/// Concrete parser, I/O, validation, or materialization failure behind a loader.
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
    #[error("grid construction failed: {0}")]
    GridBuild(#[from] GridBuildError),
    #[error("grid edit failed: {0}")]
    GridEdit(#[from] GridEditError),
    #[error("grid search failed: {0}")]
    GridSearch(#[from] GridSearchError),
    #[error("polygon validation failed: {0}")]
    PolygonValidation(#[from] PolygonValidationError),
    #[error("navmesh validation failed: {0}")]
    NavmeshValidation(#[from] NavmeshValidationError),
    #[error("dynamic navmesh validation failed: {0}")]
    DynamicNavmesh(#[from] DynamicNavmeshError),
    #[error("prepared navmesh construction failed: {0}")]
    PreparedNavmesh(#[from] PreparedNavmeshBuildError),
    #[error("flow-field construction failed: {0}")]
    FlowField(#[from] FlowFieldBuildError),
    #[error("artifact contract violation ({kind:?}): {context}")]
    Contract {
        kind: ArtifactContractKind,
        context: String,
    },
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

impl ArtifactDataError {
    pub(crate) fn contract(kind: ArtifactContractKind, context: impl Into<String>) -> Self {
        Self::Contract {
            kind,
            context: context.into(),
        }
    }
}

/// Public loading boundary that identifies the artifact family and preserves its source.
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
    pub(crate) fn invalid_replanning(_artifact: &'static str, detail: impl Into<String>) -> Self {
        Self::replanning(ArtifactDataError::contract(
            ArtifactContractKind::InconsistentData,
            detail,
        ))
    }

    pub(crate) fn invalid_benchmark(_artifact: &'static str, detail: impl Into<String>) -> Self {
        Self::benchmark(ArtifactDataError::contract(
            ArtifactContractKind::InconsistentData,
            detail,
        ))
    }
    pub(crate) const fn atlas(source: ArtifactDataError) -> Self {
        Self::Atlas { source }
    }

    pub(crate) const fn benchmark(source: ArtifactDataError) -> Self {
        Self::Benchmark { source }
    }

    pub(crate) const fn polygon(source: ArtifactDataError) -> Self {
        Self::Polygon { source }
    }

    pub(crate) const fn navmesh(source: ArtifactDataError) -> Self {
        Self::Navmesh { source }
    }

    pub(crate) const fn flow_field(source: ArtifactDataError) -> Self {
        Self::FlowField { source }
    }

    pub(crate) const fn mapf(source: ArtifactDataError) -> Self {
        Self::Mapf { source }
    }

    pub(crate) const fn replanning(source: ArtifactDataError) -> Self {
        Self::Replanning { source }
    }

    pub(crate) const fn any_angle(source: ArtifactDataError) -> Self {
        Self::AnyAngle { source }
    }

    pub(crate) fn into_data(self) -> ArtifactDataError {
        match self {
            Self::Atlas { source }
            | Self::Benchmark { source }
            | Self::Polygon { source }
            | Self::Navmesh { source }
            | Self::FlowField { source }
            | Self::Mapf { source }
            | Self::Replanning { source }
            | Self::AnyAngle { source } => source,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{ArtifactDataError, ArtifactLoadError};

    #[test]
    fn benchmark_toml_error_preserves_concrete_source_chain() {
        let parse_error = toml::from_str::<u32>("not = [valid").unwrap_err();
        let error = ArtifactLoadError::benchmark(parse_error.into());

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
    fn contract_failures_expose_a_stable_matchable_kind() {
        let error = ArtifactLoadError::benchmark(ArtifactDataError::contract(
            super::ArtifactContractKind::EmptyIdentifier,
            "benchmark pack id",
        ));

        assert!(matches!(
            error,
            ArtifactLoadError::Benchmark {
                source: ArtifactDataError::Contract {
                    kind: super::ArtifactContractKind::EmptyIdentifier,
                    ..
                }
            }
        ));
    }
}
