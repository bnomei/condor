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
//! Project support catalogs, capture reports, and readiness checklists live in
//! their modules rather than the crate-root import surface.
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
//! grid.set_cell(Point::new(2, 2), Cell::Blocked)
//!     .expect("point is in bounds");
//!
//! let result = AStar.search(
//!     &grid,
//!     SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
//! ).expect("request is valid");
//!
//! assert!(result.is_found());
//! ```

pub mod algorithms;
#[path = "../crates/grid/src/any_angle_impl.rs"]
pub mod any_angle;
pub mod any_angle_benchmark_report;
pub(crate) mod any_angle_geometry;
pub mod atlas;
pub mod benchmark_capture;
pub mod benchmark_scenario_pack;
#[path = "../crates/geometry/src/continuous_impl.rs"]
pub mod continuous;
pub mod error;
#[path = "../crates/grid/src/flow_field_impl.rs"]
pub mod flow_field;
pub mod grid;
pub mod grid_generators;
pub mod hierarchical;
#[path = "../crates/grid/src/mapf_impl.rs"]
pub mod mapf;
pub mod navmesh;
pub mod path;
pub mod point;
pub mod polyanya;
pub mod polygonal;
#[path = "../crates/grid/src/prepared_any_angle_impl.rs"]
pub mod prepared_any_angle;
#[path = "../crates/grid/src/preprocessed_grid_impl.rs"]
pub mod preprocessed_grid;
#[path = "../crates/grid/src/replanning_impl.rs"]
pub mod replanning;
pub mod search;
#[path = "../crates/geometry/src/shortest_path_map_impl.rs"]
pub mod shortest_path_map;
pub mod solver_portfolio;
#[path = "../crates/geometry/src/topological_fracture_search_impl.rs"]
pub mod topological_fracture_search;
#[path = "../crates/geometry/src/visibility_graph_impl.rs"]
pub mod visibility_graph;

pub use algorithms::anya::{Anya, AnyaDiagnostics, AnyaInspection};
pub use algorithms::astar::AStar;
pub use algorithms::bfs::Bfs;
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
pub use algorithms::channel_search::ChannelSearch;
pub use algorithms::d_star_lite::DStarLite;
pub use algorithms::dijkstra::Dijkstra;
pub use algorithms::field_d_star::FieldDStar;
pub use algorithms::hpastar::{HPAStarBuilder, PreparedHPAStar};
pub use algorithms::jps_plus::{JpsPlusBuilder, PreparedJpsPlus};
pub use algorithms::jump_point_search::JumpPointSearch;
pub use algorithms::lazy_theta_star::LazyThetaStar;
pub use algorithms::lifelong_planning_astar::LifelongPlanningAStar;
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
pub use algorithms::subgoal_graph::{PreparedSubgoalGraph, SubgoalGraphBuilder};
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
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats,
};
pub use continuous::{
    PolygonPath, PolygonPathBuildError, PolygonPathfinder, PolygonSearchError, PolygonSearchResult,
    PolygonSearchStats,
};
pub use error::{
    ArtifactContractError, ArtifactContractKind, ArtifactContractLocation, ArtifactDataError,
    ArtifactLoadError,
};
pub use flow_field::{
    FlowDirection, FlowFieldBuildError, FlowFieldBuilder, FlowFieldScenario, FlowFieldStoryPack,
    PreparedFlowField, load_flow_field_story_pack,
};
pub use grid::{Cell, Grid, GridBuildError, GridBuilder, GridEditError, GridStorage};
pub use hierarchical::{
    HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid,
};
pub use mapf::{
    MapfAgent, MapfAgentPath, MapfConflict, MapfFixture, MapfFixturePack, MapfFixtureProvenance,
    MapfObjective, MapfPlan, MapfPlanMetrics, MapfProblem, MapfStarterPlanner,
    MapfStarterPlannerFailure, MapfStarterPlannerOutcome, MapfStarterPlannerResult,
    MapfValidationReport, load_mapf_fixture_pack,
};
pub use navmesh::{
    DynamicNavmeshPortalKey, DynamicNavmeshQueryExpectation, DynamicNavmeshQueryOutcomeKind,
    DynamicNavmeshState, DynamicNavmeshUpdate, DynamicNavmeshUpdateStep, DynamicNavmeshUpdateTrace,
    DynamicNavmeshUpdateTracePack, DynamicPreparedNavmeshQuery,
    DynamicPreparedNavmeshQueryMetadata, DynamicPreparedNavmeshQueryResult,
    DynamicPreparedNavmeshRebuildStatus, Navmesh, NavmeshCell, NavmeshPath, NavmeshPathfinder,
    NavmeshPortal, NavmeshQuery, NavmeshQueryResult, NavmeshSearchError, NavmeshSearchResult,
    NavmeshSearchStats, PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder,
    StaticPreparedNavmesh, StaticPreparedNavmeshBuilder, load_dynamic_navmesh_update_trace_pack,
};
pub use path::{Path, PathBuildError};
pub use point::Point;
pub use polyanya::Polyanya;
pub use polygonal::{
    NoPathProof, Point2, Polygon, PolygonEndpoint, PolygonScene, PolygonScenePack,
    PolygonScenePackKind, PolygonSearchRequest, PolygonValidationError, SeparationAxis,
    WorldBounds, load_polygon_scene_pack, load_polygon_scene_stress_pack,
};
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
pub use replanning::GridReplanner;
pub use replanning::{
    InterpolatedExpectedKind, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner,
    InterpolatedPath, InterpolatedPathBuildError, InterpolatedPathOutcome,
    InterpolatedPathOutcomeKind, InterpolatedPathOutcomeRef, InterpolatedQueryResult,
    InterpolatedSearchError, InterpolatedSearchOutcome, InterpolatedSearchRequest,
    InterpolatedSearchResult, InterpolatedSearchStats, InterpolatedTraversalCostModel,
    StoryReplanPack, StoryReplanTrace, best_fallback_interpolated_path,
    best_partial_interpolated_path, interpolated_path_cost, interpolated_segment_cost,
    load_replan_story_pack, query_interpolated_grid,
};
pub use search::{
    GridSearchError, Pathfinder, SearchOutcome, SearchPathCost, SearchRequest, SearchResult,
    SearchStats, SearchVisitStats,
};
pub use shortest_path_map::{
    ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuildError,
    PolygonShortestPathMapBuilder, PreparedContinuousShortestPathMap,
};
#[doc(inline)]
pub use solver_portfolio::{
    SolverPortfolio, SolverPortfolioRecommendation, SolverRecommendationStatus, SolverSurface,
    SolverUseCase,
};
pub use topological_fracture_search::{TfsDiagnostics, TfsInspection, TopologicalFractureSearch};
pub use visibility_graph::VisibilityGraph;
