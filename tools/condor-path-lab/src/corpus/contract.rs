//! Hard LevelContract and soft LevelMeta field contracts for corpus LDtk levels.
//!
//! Committed levels stamp these as schema-native LDtk level fields. Unmanaged
//! documents without `CorpusSchemaVersion` use conservative legacy inference.
//! Soft metadata is never a hard compatibility input.

use serde::{Deserialize, Serialize};

/// Contract version stamped into `CorpusSchemaVersion`.
pub const CORPUS_SCHEMA_VERSION: i32 = 1;

/// Authored geometry representation for a corpus level (exactly one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ProjectedGeometryKind {
    /// Discrete IntGrid → `condor_grid::Grid`.
    Grid,
    /// Obstacle entities → continuous polygon scene.
    Polygon,
    /// NavCell/NavPortal entities → navmesh.
    Navmesh,
}

impl ProjectedGeometryKind {
    /// Stable LDtk LocalEnum value identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::Polygon => "Polygon",
            Self::Navmesh => "Navmesh",
        }
    }
}

/// How agents on a level are executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ExecutionMode {
    /// One independent start→goal query per Agent.
    IndependentQueries,
    /// Multi-agent batch sharing a common goal (flow-field style).
    SharedGoalBatch,
    /// Joint multi-agent pathfinding (MAPF starter).
    JointMapf,
}

impl ExecutionMode {
    /// PascalCase LDtk LocalEnum identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IndependentQueries => "IndependentQueries",
            Self::SharedGoalBatch => "SharedGoalBatch",
            Self::JointMapf => "JointMapf",
        }
    }
}

/// Endpoint coordinate space for Agent/Goal requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum EndpointSpace {
    /// Integer cell coordinates; cell-mode solvers snap through grid projection.
    Cell,
    /// Continuous coordinates in grid space (any-angle source requests).
    GridContinuous,
    /// Continuous coordinates in source units (polygon/navmesh affine frame).
    SourceUnits,
}

impl EndpointSpace {
    /// PascalCase LDtk LocalEnum identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cell => "Cell",
            Self::GridContinuous => "GridContinuous",
            Self::SourceUnits => "SourceUnits",
        }
    }
}

/// Hard run contract for a corpus level (`LevelContract` fields).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelContract {
    /// Must equal [`CORPUS_SCHEMA_VERSION`] for contract-stamped levels.
    pub corpus_schema_version: i32,
    /// Which geometry projection the level materializes.
    pub projection_kind: ProjectedGeometryKind,
    /// How agents on this level are executed by Path Lab solvers.
    pub execution_mode: ExecutionMode,
    /// Coordinate space of Agent/Goal fields.
    pub endpoint_space: EndpointSpace,
    /// Continuous affine scale; required when endpoint/geometry needs it.
    pub source_units_per_pixel: Option<f64>,
    /// Source-space origin X mapped to LDtk pixel (0,0) under the affine.
    pub source_origin_x: Option<f64>,
    /// Source-space origin Y mapped to LDtk pixel (0,0) under the affine.
    pub source_origin_y: Option<f64>,
}

impl LevelContract {
    /// Returns true when this is a recognized contract version.
    pub fn is_supported_version(&self) -> bool {
        self.corpus_schema_version == CORPUS_SCHEMA_VERSION
    }

    /// Continuous polygon/navmesh frames require a complete finite affine.
    /// Grid-continuous any-angle endpoints use PlanarX/Y without this affine.
    pub fn requires_affine_frame(&self) -> bool {
        matches!(self.endpoint_space, EndpointSpace::SourceUnits)
            || matches!(
                self.projection_kind,
                ProjectedGeometryKind::Polygon | ProjectedGeometryKind::Navmesh
            )
    }
}

/// Soft display / ranking intent (`LevelMeta` fields). Not hard compatibility.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelMeta {
    /// Originating harness pack id.
    pub pack_id: String,
    /// Soft harness provenance kind.
    pub harness_kind: HarnessKind,
    /// Preferred Path Lab family / corpus folder name.
    pub primary_family: PrimaryFamily,
    /// Optional recommended solver id (runtime Auto soft-warns if missing).
    pub recommended_solver: Option<String>,
    /// Free-form notes for inspectors; never a hard gate.
    pub notes: Option<String>,
}

/// Harness provenance kind stamped into soft metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum HarnessKind {
    /// Moving AI / atlas map provenance.
    Map,
    /// Scenario pack row provenance.
    Scenario,
    /// Hand-authored fixture provenance.
    Fixture,
    /// Continuous polygon scene provenance.
    Scene,
    /// Replanning trace initial state provenance.
    TraceInitial,
}

impl HarnessKind {
    /// PascalCase LDtk LocalEnum identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Map => "Map",
            Self::Scenario => "Scenario",
            Self::Fixture => "Fixture",
            Self::Scene => "Scene",
            Self::TraceInitial => "TraceInitial",
        }
    }
}

/// Path Lab family preference (soft). Also names committed corpus project folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PrimaryFamily {
    /// Discrete grid solvers and corpus folder `grid/`.
    Grid,
    /// Any-angle grid solvers and corpus folder `any-angle/`.
    AnyAngle,
    /// Continuous polygon solvers and corpus folder `polygon/`.
    Polygon,
    /// Navmesh solvers and corpus folder `navmesh/`.
    Navmesh,
    /// Multi-agent starters and corpus folder `mapf/`.
    Mapf,
    /// Incremental replanners and corpus folder `replanning/`.
    Replanning,
}

impl PrimaryFamily {
    /// Kebab-case corpus folder name under `corpus/`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::AnyAngle => "any-angle",
            Self::Polygon => "polygon",
            Self::Navmesh => "navmesh",
            Self::Mapf => "mapf",
            Self::Replanning => "replanning",
        }
    }

    /// All families that receive a committed project tree.
    pub const ALL: [PrimaryFamily; 6] = [
        Self::Grid,
        Self::AnyAngle,
        Self::Polygon,
        Self::Navmesh,
        Self::Mapf,
        Self::Replanning,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_schema_version_is_one() {
        assert_eq!(CORPUS_SCHEMA_VERSION, 1);
    }

    #[test]
    fn primary_family_folder_names_are_stable() {
        assert_eq!(PrimaryFamily::AnyAngle.as_str(), "any-angle");
        assert_eq!(PrimaryFamily::ALL.len(), 6);
    }
}
