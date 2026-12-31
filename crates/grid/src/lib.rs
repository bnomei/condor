//! Four-way and any-angle pathfinding, replanning and multi-agent routing on a [`Grid`].
//!
//! [`Pathfinder`] routes between open [`Point`] cells. [`AStar`] and [`Dijkstra`]
//! charge the entry cost of each cell after the start, while [`Bfs`] counts
//! hops. [`AnyAnglePathfinder`] instead connects [`Point2`] grid vertices
//! with straight segments and measures Euclidean length.
//!
//! # Choose a grid query
//!
//! | Need | Start with |
//! | --- | --- |
//! | Lowest total entry cost for one trip | [`AStar`] or [`Dijkstra`] via [`Pathfinder`] |
//! | Fewest hops regardless of entry costs | [`Bfs`] or [`BidirectionalBfs`] |
//! | Count cheapest walks or list a prefix | [`ShortestPathCount::count`] or [`AllOptimalPaths::enumerate`] |
//! | Count simple routes at each fare from the cheapest through eight more | [`FareMenu::count`] |
//! | Several loopless routes in price order | [`YenKShortest::k_shortest`] |
//! | Find single doors or pairs that cut every cheapest route | [`DoorCuts::find`] |
//! | Prepare two routes before one listed door fails | [`BackupRoutes::find`] or [`BackupRoutes::find_capped`] for a ceiling per route |
//! | Minimize direction changes at different fares | [`TurnBudget::build`] |
//! | Any-angle paths between grid vertices | [`AnyAnglePathfinder`] or [`PreparedAnyAngleGrid`] |
//! | Many queries over one static grid | [`PreprocessedGridBuilder`] |
//! | Fewest hops to a shared goal on a unit-cost grid | [`FlowFieldBuilder`] |
//! | Match uncapped A* across repeated rows or columns with varying endpoints | [`TerrainSkeleton`] |
//! | Independent previews of one trip | [`DoorAtlas`] for a fixed door list or [`EditBand`] for arbitrary edits |
//! | Keep player choices on a cheapest trip | [`RoutePins`] with [`RoutePin`] picks at game-owned [`RoutePost`]s |
//! | Find entry costs that preserve uncapped A* routes to one goal | [`TollWindows`] for all open starts |
//! | Match uncapped A* walks to a fixed goal | [`CanonicalAStarField`] on a weighted or unit-cost grid |
//! | Keep those walks current across batches of edits | [`RepairableAStarField`] |
//! | Inspect A* expansion ranks and caps as doors change | [`DoorVisits`] |
//! | Browse cheapest routes modulo equal-toll corner swaps | [`RouteClasses`] |
//! | Pause bookings while editing one walk into another | [`RouteEdit::prepare`] |
//! | Take exactly two extra steps without revisiting a cell | [`TwoStepDetours`] on a unit-cost grid |
//! | Spread cheapest routes across watched tiles | [`LoadSplit`] for orders sharing one depot |
//! | Changing costs or blocked cells | [`GridReplanner`] / [`InterpolatedGridReplanner`] |
//! | Multiple agents with fixed goals | [`MapfStarterPlanner`] |
//! | Fewest changed orders after one tile closes | [`reroute_after_closure`] |
//! | One new trip around fixed traffic | [`DepartureWindows`] for spawn times and earliest routes |
//! | Interchangeable goals | [`MapfTargetAssignment`] for hops, [`BayDelays`] for dated schedules |
//!
//! # Example
//!
//! ```
//! use condor_grid::{AStar, Cell, Grid, Pathfinder, Point, SearchRequest};
//!
//! let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
//! grid.set_cell(Point::new(1, 1), Cell::Blocked)
//!     .expect("point is in bounds");
//! let result = AStar.search(
//!     &grid,
//!     SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
//! ).expect("request is valid");
//! assert!(result.is_found());
//! ```

#![forbid(unsafe_code)]

pub mod algorithms;
pub mod any_angle;
pub mod flow_field;
pub mod grid;
pub mod hierarchical;
pub mod mapf;
mod mapf_target_assignment;
pub mod path;
pub mod point;
pub mod prepared_any_angle;
pub mod preprocessed_grid;
pub mod replanning;
pub mod search;

#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod mapf_flow_bounds;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod mapf_room_priorities;

pub use algorithms::anya::{Anya, AnyaDiagnostics, AnyaInspection};
pub use algorithms::astar::{AStar, AStarDiagnostics, AStarInspection};
pub use algorithms::astar_all_optimal::{AllOptimalPaths, AllOptimalPathsResult};
pub use algorithms::astar_arrow_repair::RepairableAStarField;
pub use algorithms::astar_arrows::CanonicalAStarField;
pub use algorithms::astar_arrows::load_split::{LoadSplit, LoadSplitError, LoadSplitPlan};
pub use algorithms::astar_arrows::toll_windows::{TollPreview, TollSlider, TollWindows};
pub use algorithms::astar_door_atlas::{DoorAtlas, DoorAtlasError};
pub use algorithms::bfs::Bfs;
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
pub use algorithms::classes::{RouteClassCount, RouteClassError, RouteClasses};
pub use algorithms::detours::{DetourCount, DetourError, DetourRank, TwoStepDetours};
pub use algorithms::dijkstra::Dijkstra;
pub use algorithms::door_pairs::{DoorCuts, DoorCutsError};
pub use algorithms::door_visits::{DoorVisitQuote, DoorVisits, DoorVisitsError};
pub use algorithms::edit_band::{EditBand, EditBandError, EditBandRoute};
pub use algorithms::hpa_star::{HPAStarBuilder, PreparedHPAStar};
pub use algorithms::jps_plus::{JpsPlusBuilder, PreparedJpsPlus};
pub use algorithms::jump_point_search::{
    JumpPointSearch, JumpPointSearchDiagnostics, JumpPointSearchInspection,
};
pub use algorithms::lazy_theta_star::LazyThetaStar;
pub use algorithms::posted_routes::{BackupRoutes, BackupRoutesError};
pub use algorithms::price_menu::{FareCount, FareError, FareLimits, FareMenu};
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
pub use algorithms::route_pins::{RoutePin, RoutePinError, RoutePins, RoutePost};
pub use algorithms::route_reservations::{
    Booking, BookingBlock, Clearance, RouteEdit, RouteEditError, RouteEditLimits,
};
pub use algorithms::shortest_path_count::{
    OptimalPathCount, OptimalPathCountResult, ShortestPathCount,
};
pub use algorithms::subgoal_graph::{PreparedSubgoalGraph, SubgoalGraphBuilder};
pub use algorithms::terrain_skeleton::TerrainSkeleton;
pub use algorithms::theta_star::ThetaStar;
pub use algorithms::turn_budget::{TurnBudget, TurnBudgetError};
pub use algorithms::yen_k_shortest::{KShortestPathsResult, YenKShortest};
pub use any_angle::{
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats, ShortcutError,
    WaypointShortcut, has_line_of_sight, shortcut_waypoints,
};
pub use condor_core::Point2;
pub use flow_field::{FlowDirection, FlowFieldBuildError, FlowFieldBuilder, PreparedFlowField};
pub use grid::{Cell, Grid, GridBuildError, GridBuilder, GridEditError, GridStorage};
pub use hierarchical::{
    HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid,
};
pub use mapf::{
    BayDelayError, BayDelays, BayRescue, DepartureError, DepartureRange, DepartureWindows,
    MapfAgent, MapfAgentPath, MapfConflict, MapfObjective, MapfPlan, MapfPlanMetrics, MapfProblem,
    MapfStarterPlanner, MapfStarterPlannerFailure, MapfStarterPlannerOutcome,
    MapfStarterPlannerResult, MapfTargetAssignment, MapfValidationReport, Reroute, RerouteError,
    TargetAssignment, TargetAssignmentError, reroute_after_closure,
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
    BudgetExhausted, BudgetWatch, GridSearchError, Pathfinder, SearchBudget, SearchOutcome,
    SearchPathCost, SearchRequest, SearchResult, SearchStats, SearchVisitStats,
};
