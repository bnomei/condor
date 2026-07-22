//! Grid-domain substrate for discrete pathfinding.
//!
//! The public facade re-exports these types for compatibility while this crate
//! owns their implementation.

#![forbid(unsafe_code)]

pub mod algorithms;
pub mod any_angle;
pub mod flow_field;
pub mod grid;
pub mod hierarchical;
pub mod mapf;
pub mod path;
pub mod point;
pub mod prepared_any_angle;
pub mod preprocessed_grid;
pub mod replanning;
pub mod search;

pub use algorithms::anya::{Anya, AnyaDiagnostics, AnyaInspection};
pub use algorithms::astar::{AStar, AStarDiagnostics, AStarInspection};
pub use algorithms::bfs::Bfs;
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
pub use algorithms::dijkstra::Dijkstra;
pub use algorithms::hpa_star::{HPAStarBuilder, PreparedHPAStar};
pub use algorithms::jps_plus::{JpsPlusBuilder, PreparedJpsPlus};
pub use algorithms::jump_point_search::{
    JumpPointSearch, JumpPointSearchDiagnostics, JumpPointSearchInspection,
};
pub use algorithms::lazy_theta_star::LazyThetaStar;
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
pub use algorithms::subgoal_graph::{PreparedSubgoalGraph, SubgoalGraphBuilder};
pub use algorithms::theta_star::ThetaStar;
pub use any_angle::{
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats, has_line_of_sight,
};
pub use condor_core::Point2;
pub use flow_field::{FlowDirection, FlowFieldBuildError, FlowFieldBuilder, PreparedFlowField};
pub use grid::{Cell, Grid, GridBuildError, GridBuilder, GridEditError, GridStorage};
pub use hierarchical::{
    HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid,
};
pub use mapf::{
    MapfAgent, MapfAgentPath, MapfConflict, MapfObjective, MapfPlan, MapfPlanMetrics, MapfProblem,
    MapfStarterPlanner, MapfStarterPlannerFailure, MapfStarterPlannerOutcome,
    MapfStarterPlannerResult, MapfValidationReport,
};
pub use path::{Path, PathBuildError};
pub use point::Point;
pub use prepared_any_angle::{
    PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT, PREPARED_ANY_ANGLE_DEFAULT_BENCHMARK_NODE_BUDGET,
    PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET, PREPARED_ANY_ANGLE_NODE_BUDGET,
    PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET, PreparedAnyAngleBenchmarkAdmission,
    PreparedAnyAngleBuildDiagnostics, PreparedAnyAngleGrid, PreparedAnyAngleGridBuildError,
    PreparedAnyAngleGridBuilder, PreparedAnyAngleQueryDiagnostics,
};
pub use preprocessed_grid::{
    PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
    PreprocessedGridMetadata, StaticPreparedGrid, StaticPreparedGridBuilder,
};
pub use replanning::{
    GridReplanner, InterpolatedExpectedKind, InterpolatedGridReplanner,
    InterpolatedMovingGoalReplanner, InterpolatedPath, InterpolatedPathBuildError,
    InterpolatedPathOutcome, InterpolatedPathOutcomeKind, InterpolatedPathOutcomeRef,
    InterpolatedQueryResult, InterpolatedSearchError, InterpolatedSearchOutcome,
    InterpolatedSearchRequest, InterpolatedSearchResult, InterpolatedSearchStats,
    InterpolatedTraversalCostModel, best_fallback_interpolated_path,
    best_partial_interpolated_path, interpolated_path_cost, interpolated_segment_cost,
    query_interpolated_grid,
};
pub use search::{
    GridSearchError, Pathfinder, SearchOutcome, SearchPathCost, SearchRequest, SearchResult,
    SearchStats, SearchVisitStats,
};
