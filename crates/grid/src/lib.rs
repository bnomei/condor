//! Grid-domain owner crate for discrete pathfinding substrate.
//!
//! This domain crate owns the map model ([`Grid`]), discrete and any-angle search
//! contracts ([`Pathfinder`], [`AnyAnglePathfinder`]), prepared / preprocessed
//! multi-query maps, flow fields, hierarchical abstracts, MAPF starter surface,
//! and incremental replanning traits. Algorithm implementations live under
//! [`algorithms`]; root re-exports form the curated consumer surface that the
//! public facade (`condor-for-games` / lib `condor`) mirrors for compatibility.
//!
//! **Not** polygonal / navmesh routing — those live in sibling domain crates.
//! This owner crate depends on neutral core contracts, never on the public
//! facade; corpus conformance and capture evidence live in private developer
//! packages.
//!
//! # Choose a grid surface
//!
//! | Need | Start with |
//! | --- | --- |
//! | One static 4-connected query | [`AStar`] via [`Pathfinder`] |
//! | Count cheapest walks or list a prefix | [`ShortestPathCount::count`] or [`AllOptimalPaths::enumerate`] |
//! | Count simple routes at each fare from the cheapest through eight more | [`FareMenu::count`] |
//! | Several loopless routes in price order | [`YenKShortest::k_shortest`] |
//! | Which door closures eliminate every cheapest route? | [`DoorCuts::find`] |
//! | Prepare two routes before one listed door fails | [`BackupRoutes::find`] or [`BackupRoutes::find_capped`] for a ceiling per route |
//! | Minimize direction changes at different fares | [`TurnBudget::build`] |
//! | Straight-line paths through a grid | [`AnyAnglePathfinder`] implementations |
//! | Many queries over one static grid | [`PreprocessedGridBuilder`] or a domain-specific prepared builder |
//! | Match A* across repeated rows or columns with varying endpoints | [`TerrainSkeleton`] |
//! | Independent previews of one trip | [`DoorAtlas`] for a fixed door list or [`EditBand`] for arbitrary edits |
//! | Keep player choices on a cheapest trip | [`RoutePins`] with [`RoutePin`] picks at game-owned [`RoutePost`]s |
//! | Reprice one cell without changing routes to a goal | [`TollWindows`] for all open starts |
//! | Match uncapped A* walks to a fixed goal | [`CanonicalAStarField`] on a weighted or unit-cost grid |
//! | Keep those walks current across batches of edits | [`RepairableAStarField`] |
//! | Inspect A* expansion ranks and caps as doors change | [`DoorVisits`] |
//! | Browse cheapest routes modulo equal-toll corner swaps | [`RouteClasses`] |
//! | Pause bookings while editing one walk into another | [`RouteEdit::prepare`] |
//! | Take exactly two extra steps without revisiting a tile | [`TwoStepDetours`] on a unit grid |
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
/// Any-angle pathfinder trait and continuous-on-grid request/result contracts.
pub mod any_angle;
pub mod flow_field;
pub mod grid;
/// Hierarchical abstract-grid layers for multi-level search.
pub mod hierarchical;
/// Multi-agent planning, validation and interchangeable targets.
pub mod mapf;
mod mapf_target_assignment;
/// Discrete path reconstruction and path cost types.
pub mod path;
/// Integer cell coordinates for the discrete grid lane.
pub mod point;
/// Prepared any-angle visibility graphs over static grids.
pub mod prepared_any_angle;
/// Preprocessed static multi-query grid search substrates.
pub mod preprocessed_grid;
/// Incremental grid replanning and interpolated continuous-on-grid routes.
pub mod replanning;
/// Online [`Pathfinder`] trait, search request, budget, and outcome contracts.
pub mod search;

// Private, not-ready MAPF-family candidates beside their mature family.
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
