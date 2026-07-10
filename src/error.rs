//! Structured load errors for manifests, fixtures, and story packs.
//!
//! Loaders use [`ArtifactLoadError`] so callers can distinguish parse failures,
//! contract validation, and materialization stages without stringly-typed I/O.

/// Failure while decoding or materializing a named Condor data artifact.
///
/// The artifact name identifies the public loading boundary while parse variants
/// preserve their concrete decoder sources.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ArtifactLoadError {
    /// A TOML manifest could not be decoded.
    #[error("failed to parse {artifact} TOML: {source}")]
    Toml {
        /// Stable human-readable artifact kind.
        artifact: &'static str,
        /// TOML decoder failure.
        #[source]
        source: toml::de::Error,
    },
    /// A JSON artifact could not be decoded.
    #[error("failed to parse {artifact} JSON: {source}")]
    Json {
        /// Stable human-readable artifact kind.
        artifact: &'static str,
        /// JSON decoder failure.
        #[source]
        source: serde_json::Error,
    },
    /// Decoded data violated a stable artifact contract.
    #[error("invalid {artifact}: {detail}")]
    InvalidData {
        /// Stable human-readable artifact kind.
        artifact: &'static str,
        /// Actionable validation detail.
        detail: String,
    },
    /// Decoded data failed during a named materialization stage.
    #[error("failed to materialize {artifact} during {stage}: {detail}")]
    Materialization {
        /// Stable human-readable artifact kind.
        artifact: &'static str,
        /// Stable stage identifier, such as `scenario` or `fixture`.
        stage: &'static str,
        /// Actionable domain failure detail.
        detail: String,
    },
}

impl ArtifactLoadError {
    pub(crate) fn toml(artifact: &'static str, source: toml::de::Error) -> Self {
        Self::Toml { artifact, source }
    }

    pub(crate) fn invalid(artifact: &'static str, detail: impl Into<String>) -> Self {
        Self::InvalidData {
            artifact,
            detail: detail.into(),
        }
    }

    pub(crate) fn materialization(
        artifact: &'static str,
        stage: &'static str,
        source: Box<dyn std::error::Error>,
    ) -> Self {
        Self::Materialization {
            artifact,
            stage,
            detail: source.to_string(),
        }
    }
}
