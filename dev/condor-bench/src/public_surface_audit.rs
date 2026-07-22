//! Inventory of Condor's external-facing public surfaces.
//!
//! Raw **public surface audit**: every primary or supporting crate, doc, or
//! capture surface Condor currently exposes, tagged by category, role, and
//! domain. This is the uncurated inventory that feeds API curation, the
//! benchmark scorecard, and the stability matrix — not a recommendation of
//! what consumers should call first (see [`crate::solver_portfolio`]).
//!
//! Static catalog only. Capture example regenerates the JSON artifact listed
//! on export-bearing rows.
//!
//! # Examples
//!
//! ```
//! use condor_bench::public_surface_audit::{PublicSurfaceAudit, PublicSurfaceRole};
//!
//! let primary_rows = PublicSurfaceAudit::catalog()
//!     .iter()
//!     .filter(|row| row.role() == PublicSurfaceRole::Primary)
//!     .count();
//!
//! assert!(primary_rows > 0);
//! ```

/// Category assigned to one audited public surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicSurfaceCategory {
    /// Problem-model trait or top-level API surface.
    ProblemModelApi,
    /// Direct solver type or builder.
    DirectSolverEntrypoint,
    /// Recommendation or selection surface.
    Recommendation,
    /// Discovery or catalog surface.
    Discovery,
    /// Human-oriented quick-reference surface.
    QuickReference,
    /// Capture or report surface.
    CaptureReport,
}

impl PublicSurfaceCategory {
    /// Returns the stable artifact slug for this category.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::ProblemModelApi => "problem-model-api",
            Self::DirectSolverEntrypoint => "direct-solver-entrypoint",
            Self::Recommendation => "recommendation",
            Self::Discovery => "discovery",
            Self::QuickReference => "quick-reference",
            Self::CaptureReport => "capture-report",
        }
    }
}

/// Whether an audited surface is primary or supporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicSurfaceRole {
    /// Primary public entrypoint or public-facing default.
    Primary,
    /// Supporting or secondary surface.
    Supporting,
}

impl PublicSurfaceRole {
    /// Returns the stable artifact slug for this role.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Supporting => "supporting",
        }
    }
}

/// Public problem domain represented in the audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicSurfaceDomain {
    /// Static grid search.
    Grid,
    /// Weighted grid search.
    WeightedGrid,
    /// Any-angle grid pathfinding.
    AnyAngleGrid,
    /// Exact polygonal pathfinding.
    ExactPolygonal,
    /// Repeated polygonal queries from a fixed source.
    RepeatedPolygonal,
    /// Exact navmesh routing.
    ExactNavmesh,
    /// Dynamic grid replanning.
    DynamicReplanning,
    /// Interpolated dynamic replanning.
    InterpolatedReplanning,
    /// Solver recommendation surfaces.
    SolverPortfolio,
    /// Discovery and catalog surfaces for external consumers.
    ConsumerDiscovery,
}

impl PublicSurfaceDomain {
    /// Returns the stable artifact slug for this domain.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::WeightedGrid => "weighted-grid",
            Self::AnyAngleGrid => "any-angle-grid",
            Self::ExactPolygonal => "exact-polygonal",
            Self::RepeatedPolygonal => "repeated-polygonal",
            Self::ExactNavmesh => "exact-navmesh",
            Self::DynamicReplanning => "dynamic-grid-replanning",
            Self::InterpolatedReplanning => "interpolated-replanning",
            Self::SolverPortfolio => "solver-portfolio",
            Self::ConsumerDiscovery => "consumer-discovery",
        }
    }
}

/// One row in the public-surface audit catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicSurfaceAuditRow {
    surface_name: &'static str,
    category: PublicSurfaceCategory,
    role: PublicSurfaceRole,
    domain: PublicSurfaceDomain,
    source_path: &'static str,
    primary_doc_path: &'static str,
    example_command: Option<&'static str>,
    artifact_path: Option<&'static str>,
}

impl PublicSurfaceAuditRow {
    /// Returns the audited surface name.
    #[must_use]
    pub const fn surface_name(self) -> &'static str {
        self.surface_name
    }

    /// Returns the audit category for this surface.
    #[must_use]
    pub const fn category(self) -> PublicSurfaceCategory {
        self.category
    }

    /// Returns whether the surface is primary or supporting.
    #[must_use]
    pub const fn role(self) -> PublicSurfaceRole {
        self.role
    }

    /// Returns the public domain for this surface.
    #[must_use]
    pub const fn domain(self) -> PublicSurfaceDomain {
        self.domain
    }

    /// Returns the source path where the surface is exposed.
    #[must_use]
    pub const fn source_path(self) -> &'static str {
        self.source_path
    }

    /// Returns the canonical documentation path for this surface.
    #[must_use]
    pub const fn primary_doc_path(self) -> &'static str {
        self.primary_doc_path
    }

    /// Returns the example command associated with the surface, if present.
    #[must_use]
    pub const fn example_command(self) -> Option<&'static str> {
        self.example_command
    }

    /// Returns the artifact path associated with the surface, if present.
    #[must_use]
    pub const fn artifact_path(self) -> Option<&'static str> {
        self.artifact_path
    }
}

const PUBLIC_SURFACE_AUDIT_CATALOG: [PublicSurfaceAuditRow; 33] = [
    PublicSurfaceAuditRow {
        surface_name: "Pathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "AnyAnglePathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "PolygonPathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "NavmeshPathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "ContinuousShortestPathMap",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::RepeatedPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "GridReplanner",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::DynamicReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "InterpolatedGridReplanner",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "InterpolatedMovingGoalReplanner",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "PreparedNavmeshBuilder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Bfs",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "AStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "BidirectionalBfs",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Dijkstra",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::WeightedGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "JumpPointSearch",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "JpsPlusBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "docs/jps-plus-v0.md",
        example_command: Some("cargo run --example capture_jps_plus_report"),
        artifact_path: Some("target/condor/benchmark-reports/jps-plus-story-v0.json"),
    },
    PublicSurfaceAuditRow {
        surface_name: "FlowFieldBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "docs/flow-field-foundation-v0.md",
        example_command: Some("cargo run --example capture_flow_field_report"),
        artifact_path: Some("target/condor/benchmark-reports/flow-field-story-v0.json"),
    },
    PublicSurfaceAuditRow {
        surface_name: "RectangularSymmetryReduction",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "ThetaStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "LazyThetaStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Anya",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "LifelongPlanningAStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::DynamicReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "DStarLite",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::DynamicReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "FieldDStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "VisibilityGraph",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "TopologicalFractureSearch",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ExactPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Polyanya",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "TRAStarBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "TRAStarWaypointDatabasePolicyProfileBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "SolverPortfolio::recommend",
        category: PublicSurfaceCategory::Recommendation,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::SolverPortfolio,
        source_path: "src/solver_portfolio.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example solver_portfolio_api"),
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "SolverPortfolio::catalog",
        category: PublicSurfaceCategory::QuickReference,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::SolverPortfolio,
        source_path: "src/solver_portfolio.rs",
        primary_doc_path: "docs/solver-portfolio-integration-guide-v0.md",
        example_command: Some("cargo run --example solver_portfolio_catalog"),
        artifact_path: Some("target/condor/solver-portfolios/solver-portfolio-catalog-v0.json"),
    },
    PublicSurfaceAuditRow {
        surface_name: "Solver portfolio integration guide",
        category: PublicSurfaceCategory::QuickReference,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::SolverPortfolio,
        source_path: "docs/solver-portfolio-integration-guide-v0.md",
        primary_doc_path: "docs/solver-portfolio-integration-guide-v0.md",
        example_command: Some("cargo run --example solver_portfolio_integration_guide"),
        artifact_path: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog",
        category: PublicSurfaceCategory::Discovery,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ConsumerDiscovery,
        source_path: "dev/condor-bench/src/consumer_surface_index.rs",
        primary_doc_path: "docs/consumer-surface-index-v0.md",
        example_command: Some("cargo run -p condor-bench --example capture_consumer_surface_index"),
        artifact_path: Some("target/condor/catalogs/consumer-surface-index-v0.json"),
    },
    PublicSurfaceAuditRow {
        surface_name: "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog",
        category: PublicSurfaceCategory::CaptureReport,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "dev/condor-bench/src/replanning_capture_catalog.rs",
        primary_doc_path: "docs/interpolated-replanning-capture-catalog-v0.md",
        example_command: Some(
            "cargo run -p condor-bench --example capture_interpolated_replanning_capture_catalog",
        ),
        artifact_path: Some("target/condor/replanning/interpolated-replanning-capture-catalog-v0.json"),
    },
];

/// Static inventory over Condor's external-facing public surfaces.
///
/// # Examples
///
/// ```
/// use condor_bench::public_surface_audit::{PublicSurfaceAudit, PublicSurfaceDomain};
///
/// assert!(PublicSurfaceAudit::catalog()
///     .iter()
///     .any(|row| row.domain() == PublicSurfaceDomain::ExactNavmesh));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PublicSurfaceAudit;

impl PublicSurfaceAudit {
    /// Returns the static public-surface audit catalog.
    #[must_use]
    pub const fn catalog() -> &'static [PublicSurfaceAuditRow] {
        &PUBLIC_SURFACE_AUDIT_CATALOG
    }
}
