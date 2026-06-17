#![forbid(unsafe_code)]
//! # Condor
//!
//! Condor is a pathfinding library with explicit public entrypoints for grids,
//! polygonal scenes, repeated polygonal queries, navmesh routing, and
//! replanning lanes.
//!
//! Start with [`SolverPortfolio`] if you want the current recommended surface
//! for a problem model, then move to the concrete solver or workflow type for
//! that model.
//!
//! Public-readiness surfaces such as [`BenchmarkScorecard`],
//! [`StabilityMatrix`], and [`ReleaseReadiness`] expose the current benchmark
//! coverage, support classification, and manual pre-release checklist without
//! changing solver semantics.
//!
//! # Examples
//!
//! Choose an endorsed surface for a problem model:
//!
//! ```
//! use condor::{SolverPortfolio, SolverUseCase};
//!
//! let recommendation = SolverPortfolio::recommend(SolverUseCase::ExactNavmeshRouting);
//! assert_eq!(recommendation.solver(), "TRAStarBuilder");
//! assert_eq!(recommendation.integration_surface(), "PreparedNavmeshBuilder");
//! ```
//!
//! Run a basic grid search:
//!
//! ```
//! use condor::{AStar, Cell, Grid, Pathfinder, Point, SearchRequest};
//!
//! let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
//! grid.set_cell(Point::new(2, 2), Cell::Blocked);
//!
//! let result = AStar.search(
//!     &grid,
//!     SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
//! );
//!
//! assert!(result.is_found());
//! ```

pub mod algorithms;
pub mod any_angle;
pub mod atlas;
pub mod benchmark_capture;
pub mod benchmark_scenario_pack;
pub mod benchmark_scorecard;
pub mod community_benchmark_atlas;
pub mod consumer_surface_index;
pub mod continuous;
pub mod grid;
pub mod hierarchical;
pub mod navmesh;
pub mod path;
pub mod point;
pub mod polyanya;
pub mod polygonal;
pub mod public_surface_audit;
pub mod release_readiness;
pub mod replanning;
pub mod replanning_capture_catalog;
pub mod search;
pub mod shortest_path_map;
pub mod solver_portfolio;
pub mod stability_matrix;
pub mod topological_fracture_search;
pub mod visibility_graph;

pub use algorithms::anya::Anya;
pub use algorithms::astar::AStar;
pub use algorithms::bfs::Bfs;
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
pub use algorithms::channel_search::ChannelSearch;
pub use algorithms::d_star_lite::DStarLite;
pub use algorithms::dijkstra::Dijkstra;
pub use algorithms::field_d_star::FieldDStar;
pub use algorithms::hpastar::HPAStarBuilder;
pub use algorithms::jump_point_search::JumpPointSearch;
pub use algorithms::lazy_theta_star::LazyThetaStar;
pub use algorithms::lifelong_planning_astar::LifelongPlanningAStar;
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
pub use algorithms::ta_star::TAStar;
pub use algorithms::theta_star::ThetaStar;
pub use algorithms::tra_star::{
    PreparedTRAStar, PreparedTRAStarPortalTransitionCache,
    PreparedTRAStarWaypointDatabaseAdaptiveLru, PreparedTRAStarWaypointDatabaseCostAwareEviction,
    PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold,
    PreparedTRAStarWaypointDatabaseFixedDemotionRule,
    PreparedTRAStarWaypointDatabaseFixedPromotionRule, PreparedTRAStarWaypointDatabaseLazyQuery,
    PreparedTRAStarWaypointDatabasePolicyProfile, PreparedTRAStarWaypointDatabaseStatic,
    PreparedTRAStarWaypointDatabaseTwoTierLru, TRAStarBuilder, TRAStarPortalTransitionCacheBuilder,
    TRAStarWaypointDatabaseAdaptiveLruBuilder, TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabaseFixedPromotionRuleBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
    TRAStarWaypointDatabasePolicyProfile, TRAStarWaypointDatabasePolicyProfileBuilder,
    TRAStarWaypointDatabaseStaticBuilder, TRAStarWaypointDatabaseTwoTierLruBuilder,
};
pub use any_angle::{
    AnyAngleBenchmarkPack, AnyAngleBenchmarkScenario, AnyAnglePath, AnyAnglePathBuildError,
    AnyAnglePathfinder, AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats,
    load_any_angle_benchmark_pack,
};
pub use benchmark_scenario_pack::{
    BenchmarkScenario, BenchmarkScenarioPack, ScenarioPackKind, load_atlas_scenario_pack,
    load_community_benchmark_derived_scenario_pack, load_scenario_pack,
    load_weighted_scenario_pack,
};
#[doc(inline)]
pub use benchmark_scorecard::{BenchmarkScorecard, BenchmarkScorecardRow, CoverageStatus};
#[doc(inline)]
pub use community_benchmark_atlas::{
    COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH, CommunityBenchmarkAtlas,
    CommunityBenchmarkDerivationMode, CommunityBenchmarkFamily, CommunityBenchmarkScenarioRow,
};
#[doc(inline)]
pub use consumer_surface_index::{
    ConsumerSurfaceDomain, ConsumerSurfaceEntry, ConsumerSurfaceIndex, ConsumerSurfaceKind,
};
pub use continuous::{
    PolygonPath, PolygonPathBuildError, PolygonPathfinder, PolygonSearchResult, PolygonSearchStats,
};
pub use grid::{Cell, Grid, GridBuildError, GridTraversalCostError};
pub use hierarchical::{
    HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid,
};
pub use navmesh::{
    Navmesh, NavmeshBenchmarkPack, NavmeshBenchmarkScenario, NavmeshCell, NavmeshFixture,
    NavmeshFixtureOracle, NavmeshFixturePack, NavmeshPath, NavmeshPathfinder, NavmeshPortal,
    NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, NavmeshSearchStats, PreparedNavmesh,
    PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
    load_practical_navmesh_fixture_pack,
};
pub use path::{Path, PathBuildError};
pub use point::Point;
pub use polyanya::Polyanya;
pub use polygonal::{
    NoPathProof, Point2, Polygon, PolygonScene, PolygonSceneFixture, PolygonSceneOracle,
    PolygonScenePack, PolygonSearchRequest, SeparationAxis, WorldBounds, load_polygon_scene_pack,
};
#[doc(inline)]
pub use public_surface_audit::{
    PublicSurfaceAudit, PublicSurfaceAuditRow, PublicSurfaceCategory, PublicSurfaceDomain,
    PublicSurfaceRole,
};
#[doc(inline)]
pub use release_readiness::{ReleaseGateStatus, ReleaseReadiness, ReleaseReadinessGate};
pub use replanning::{GridReplanner, ReplanTrace, TraceStep, UpdateTrace, load_replan_trace_pack};
pub use replanning::{
    InterpolatedExpectedKind, InterpolatedFallbackTrace, InterpolatedFallbackTracePack,
    InterpolatedFallbackTraceStep, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner,
    InterpolatedMovingGoalTrace, InterpolatedMovingGoalTracePack, InterpolatedMovingGoalTraceStep,
    InterpolatedPartialPathTrace, InterpolatedPartialPathTracePack,
    InterpolatedPartialPathTraceStep, InterpolatedPath, InterpolatedPathBuildError,
    InterpolatedPathOutcomeKind, InterpolatedPathOutcomeRef, InterpolatedQueryResult,
    InterpolatedReplanTrace, InterpolatedSearchRequest, InterpolatedSearchResult,
    InterpolatedSearchStats, InterpolatedTraceStep, InterpolatedTraversalCostModel,
    InterpolatedUpdateTracePack, best_fallback_interpolated_path, best_partial_interpolated_path,
    interpolated_path_cost, interpolated_segment_cost,
    load_interpolated_fallback_replan_trace_pack, load_interpolated_moving_goal_replan_trace_pack,
    load_interpolated_partial_path_replan_trace_pack, load_interpolated_replan_trace_pack,
    query_interpolated_grid,
};
#[doc(inline)]
pub use replanning_capture_catalog::{
    InterpolatedReplanningCaptureCatalog, InterpolatedReplanningCaptureFamily,
    InterpolatedReplanningCaptureStage, InterpolatedReplanningCaptureSurface,
};
pub use search::{Pathfinder, SearchRequest, SearchResult, SearchStats};
pub use shortest_path_map::{
    ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuildError,
    PolygonShortestPathMapBuilder, PreparedContinuousShortestPathMap,
};
#[doc(inline)]
pub use solver_portfolio::{
    SolverPortfolio, SolverPortfolioRecommendation, SolverRecommendationStatus, SolverSurface,
    SolverUseCase,
};
#[doc(inline)]
pub use stability_matrix::{StabilityClass, StabilityMatrix, StabilityMatrixRow};
pub use topological_fracture_search::TopologicalFractureSearch;
pub use visibility_graph::VisibilityGraph;
