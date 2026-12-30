//! Inventory of Condor's external-facing public surfaces.
//!
//! Raw **public surface audit**: every primary or supporting crate, doc, or
//! capture surface Condor currently exposes, tagged by category, role, and
//! domain. This is the uncurated inventory that feeds API curation, the
//! benchmark scorecard, and the stability matrix — not a recommendation of
//! what consumers should call first (see `condor::solver_portfolio`).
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

use crate::consumer_surface_index::{
    BACKUP_ROUTES, BAY_DELAYS, CANONICAL_ASTAR_FIELD, COUNT_ESCAPES, COURIER_WALKS,
    DEPARTURE_WINDOWS, DOOR_CUTS, DOOR_VISITS, LOAD_SPLIT, MAPF_TARGET_ASSIGNMENT, PATROL_ROUTES,
    REPAIRABLE_ASTAR_FIELD, REROUTE_AFTER_CLOSURE, ROUTE_CLASSES, ROUTE_PINS, ROUTE_PREVIEWS,
    SHORTCUT_WAYPOINTS, TOLL_WINDOWS, TURN_BUDGET, TWO_STEP_DETOURS,
};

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
    /// Directed lane and turn routing.
    RoadRouting,
    /// Any-angle grid pathfinding.
    AnyAngleGrid,
    /// Exact polygonal pathfinding.
    ExactPolygonal,
    /// Repeated polygonal queries from a fixed source.
    RepeatedPolygonal,
    /// Exact navmesh routing.
    ExactNavmesh,
    /// Prepared routing for repeated navmesh queries.
    PreparedNavmesh,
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
            Self::RoadRouting => "road-routing",
            Self::AnyAngleGrid => "any-angle-grid",
            Self::ExactPolygonal => "exact-polygonal",
            Self::RepeatedPolygonal => "repeated-polygonal",
            Self::ExactNavmesh => "exact-navmesh",
            Self::PreparedNavmesh => "prepared-navmesh",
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
    evidence_id: Option<&'static str>,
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

    /// Returns the evidence identifier associated with the surface, if present.
    #[must_use]
    pub const fn evidence_id(self) -> Option<&'static str> {
        self.evidence_id
    }
}

const fn grid_specialist(name: &'static str, command: &'static str) -> PublicSurfaceAuditRow {
    PublicSurfaceAuditRow {
        surface_name: name,
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some(command),
        evidence_id: None,
    }
}

const PUBLIC_SURFACE_AUDIT_CATALOG: [PublicSurfaceAuditRow; 57] = [
    PublicSurfaceAuditRow {
        surface_name: "RoadGraph",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::RoadRouting,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some("just test-road-example"),
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Pathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "AnyAnglePathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "PolygonPathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "NavmeshPathfinder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "ContinuousShortestPathMap",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::RepeatedPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "GridReplanner",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::DynamicReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "InterpolatedGridReplanner",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "InterpolatedMovingGoalReplanner",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "PreparedNavmeshBuilder",
        category: PublicSurfaceCategory::ProblemModelApi,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::PreparedNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Bfs",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "AStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "BidirectionalBfs",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Dijkstra",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::WeightedGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "RoadDijkstra",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::RoadRouting,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some("just test-road-example"),
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "JumpPointSearch",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "JpsPlusBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example capture_jps_plus_report"),
        evidence_id: Some("benchmark-report:jps-plus-story-v0"),
    },
    PublicSurfaceAuditRow {
        surface_name: "FlowFieldBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example capture_flow_field_report"),
        evidence_id: Some("benchmark-report:flow-field-story-v0"),
    },
    PublicSurfaceAuditRow {
        surface_name: "RectangularSymmetryReduction",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::Grid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    grid_specialist("DoorAtlas", ROUTE_PREVIEWS),
    grid_specialist("EditBand", ROUTE_PREVIEWS),
    grid_specialist("RoutePins", ROUTE_PINS),
    grid_specialist("TollWindows", TOLL_WINDOWS),
    grid_specialist("YenKShortest", PATROL_ROUTES),
    grid_specialist("DoorCuts", DOOR_CUTS),
    grid_specialist("TurnBudget", TURN_BUDGET),
    grid_specialist("BackupRoutes", BACKUP_ROUTES),
    grid_specialist("CanonicalAStarField", CANONICAL_ASTAR_FIELD),
    grid_specialist("LoadSplit", LOAD_SPLIT),
    grid_specialist("RepairableAStarField", REPAIRABLE_ASTAR_FIELD),
    grid_specialist("DoorVisits", DOOR_VISITS),
    grid_specialist("ShortestPathCount", COUNT_ESCAPES),
    grid_specialist("AllOptimalPaths", COURIER_WALKS),
    grid_specialist("RouteClasses", ROUTE_CLASSES),
    grid_specialist("TwoStepDetours", TWO_STEP_DETOURS),
    grid_specialist("MapfTargetAssignment", MAPF_TARGET_ASSIGNMENT),
    grid_specialist("BayDelays", BAY_DELAYS),
    grid_specialist("DepartureWindows", DEPARTURE_WINDOWS),
    PublicSurfaceAuditRow {
        domain: PublicSurfaceDomain::AnyAngleGrid,
        ..grid_specialist("shortcut_waypoints", SHORTCUT_WAYPOINTS)
    },
    grid_specialist("reroute_after_closure", REROUTE_AFTER_CLOSURE),
    PublicSurfaceAuditRow {
        surface_name: "ThetaStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "LazyThetaStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Anya",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::AnyAngleGrid,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "LifelongPlanningAStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::DynamicReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "DStarLite",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::DynamicReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "FieldDStar",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "VisibilityGraph",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "TopologicalFractureSearch",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ExactPolygonal,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "Polyanya",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Primary,
        domain: PublicSurfaceDomain::ExactNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example navmesh_pathfinding"),
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "PolyanyaBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::PreparedNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example navmesh_pathfinding"),
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "TRAStarBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::PreparedNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "README.md",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "TRAStarWaypointDatabasePolicyProfileBuilder",
        category: PublicSurfaceCategory::DirectSolverEntrypoint,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::PreparedNavmesh,
        source_path: "src/lib.rs",
        primary_doc_path: "src/lib.rs",
        example_command: None,
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "SolverPortfolio::recommend",
        category: PublicSurfaceCategory::Recommendation,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::SolverPortfolio,
        source_path: "src/solver_portfolio.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example solver_selection"),
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "SolverPortfolio::catalog",
        category: PublicSurfaceCategory::QuickReference,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::SolverPortfolio,
        source_path: "src/solver_portfolio.rs",
        primary_doc_path: "README.md",
        example_command: Some(
            "cargo run -p condor-bench --example inspect_solver_portfolio_catalog",
        ),
        evidence_id: Some("solver-portfolio-catalog:solver-portfolio-catalog-v0"),
    },
    PublicSurfaceAuditRow {
        surface_name: "Solver selection guide",
        category: PublicSurfaceCategory::QuickReference,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::SolverPortfolio,
        source_path: "examples/solver_selection.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run --example solver_selection"),
        evidence_id: None,
    },
    PublicSurfaceAuditRow {
        surface_name: "condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog",
        category: PublicSurfaceCategory::Discovery,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::ConsumerDiscovery,
        source_path: "dev/condor-bench/src/consumer_surface_index.rs",
        primary_doc_path: "README.md",
        example_command: Some("cargo run -p condor-bench --example capture_consumer_surface_index"),
        evidence_id: Some("catalog:consumer-surface-index-v0"),
    },
    PublicSurfaceAuditRow {
        surface_name: "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog",
        category: PublicSurfaceCategory::CaptureReport,
        role: PublicSurfaceRole::Supporting,
        domain: PublicSurfaceDomain::InterpolatedReplanning,
        source_path: "dev/condor-bench/src/replanning_capture_catalog.rs",
        primary_doc_path: "README.md",
        example_command: Some(
            "cargo run -p condor-bench --example capture_interpolated_replanning_catalog",
        ),
        evidence_id: Some("replanning-catalog:interpolated-replanning-capture-catalog-v0"),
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
