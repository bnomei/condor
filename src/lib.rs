#![forbid(unsafe_code)]
//! # Condor
//!
//! Condor is a pathfinding library with explicit public entrypoints for grids,
//! polygonal scenes, repeated polygonal queries, navmesh routing, and
//! replanning lanes.
//!
//! The published package is `condor-for-games`; the Rust library name is
//! `condor` (`cargo add condor-for-games --rename condor`). This crate is the
//! **public facade**: it curates feature-gated re-exports from owner crates
//! (`core`, `geometry`, `grid`, `navmesh`) and owns a small set of root contracts
//! ([`solver_portfolio`], polygonal pack adapters, artifact error types).
//! Application code should depend on `condor`, not on implementation crates
//! directly.
//!
//! Start with [`SolverPortfolio`] if you want the current recommended surface
//! for a problem model, then move to the concrete solver or workflow type for
//! that model. Project support catalogs, capture reports, and readiness
//! checklists live outside this curated import surface.
//!
//! # Problem models
//!
//! | Model | Build and query with | How it relates to the other lanes |
//! | --- | --- | --- |
//! | Discrete grid | [`Grid`], [`SearchRequest`], [`Pathfinder`] | Cell-based static, any-angle, prepared, replanning, and MAPF work |
//! | Continuous free space | [`PolygonScene`], [`PolygonSearchRequest`], [`PolygonPathfinder`] | Uses world-coordinate [`Point2`] values and Euclidean polyline paths |
//! | Navmesh | [`Navmesh`], [`NavmeshPathfinder`], [`PreparedNavmeshBuilder`] | Reuses the continuous `Point2` / polygon-path vocabulary over convex cells and portals |
//! | Shared outcome | [`SearchOutcome`] | Online searches distinguish invalid requests (`Err`) from computed found/no-path outcomes with stats |
//! | Search budget | [`SearchBudget`] on online requests | Optional `max_expansions` / `max_duration`; default unlimited; exhaustion is `Err`, not no-path |
//!
//! The grid and continuous/navmesh lanes deliberately use their own request and
//! path types. Choose the model that matches the caller's world representation;
//! [`SolverPortfolio`] maps that choice to the endorsed public entrypoint.
//!
//! # Features
//!
//! | Feature | Surface |
//! | --- | --- |
//! | `grid` | Grids, static search, ranked routes, turn budgets, backup routes, door cuts, any-angle, preprocessed grids, MAPF, replanning, fixed-trip previews, door visits, route pins, toll windows and shared-goal routing |
//! | `polygonal` | Continuous polygon scenes, visibility / SPM / TFS solvers, artifact errors |
//! | `navmesh` | Navmesh substrate and routing (implies `polygonal`) |
//! | `polyanya` | Exact online and prepared Polyanya routing (implies `navmesh`) |
//! | `full` | All of the above (**default**) |
//!
//! # Add Condor to an application
//!
//! Give the dependency the library name so application code can use
//! `condor::{AStar, Grid, ...}` directly:
//!
//! ```bash
//! cargo add condor-for-games --rename condor
//! ```
//!
//! ```toml
//! [dependencies]
//! condor = { package = "condor-for-games", version = "0.7.2", default-features = false, features = ["grid"] }
//! ```
//!
//! Omit the feature settings when you want Condor's complete curated surface;
//! `full` is the default.
//!
//! # Examples
//!
//! Choose an endorsed surface for a problem model. The catalog is always
//! available; calling `Polyanya` requires the `polyanya` feature. For repeated
//! queries, `PolyanyaBuilder` reuses the mesh indexes for exact search.
//! `TRAStarBuilder` optimizes within a chosen corridor instead.
//!
//! ```
//! use condor::{SolverPortfolio, SolverUseCase};
//!
//! let recommendation = SolverPortfolio::recommend(SolverUseCase::ExactNavmeshRouting);
//! assert_eq!(recommendation.solver(), "Polyanya");
//! assert_eq!(recommendation.integration_surface(), "NavmeshPathfinder");
//! ```
//!
//! Run a grid-only A* search:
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
//!
//! ## Reuse one terrain view (`grid`, checkout only)
//!
//! Try [`TerrainSkeleton`] for changing endpoints on a static grid with long
//! runs of identical rows or columns. Reuse the view across queries, then
//! rebuild after edits. [`TerrainSkeleton::query`] matches unlimited [`AStar`]
//! down to the order of the cells. Prefer A* for short detours, fragmented
//! maps or search budgets. See `examples/terrain_skeleton.rs`.
//!
//! ```
//! use condor::{Point, TerrainSkeleton};
//!
//! let grid = condor::grid![".........", "999999999", "........."]?;
//! let terrain = TerrainSkeleton::new(&grid);
//! let start = Point::new(0, 0);
//! assert_eq!(terrain.query(start, Point::new(8, 2))?.unwrap().cost(), 18);
//! assert_eq!(terrain.query(start, Point::new(8, 0))?.unwrap().cost(), 8);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Count and play cheapest walks (`grid`, checkout only)
//!
//! [`ShortestPathCount::count`] gives an [`OptimalPathCount`] without
//! constructing walks. Each cheapest point sequence counts separately,
//! even when a corner swap connects two walks. Counts saturate at `u64::MAX`,
//! so that value is a lower bound. See `examples/count_escapes.rs`.
//!
//! [`AllOptimalPaths::enumerate`] returns up to `max_paths` walks (default
//! 64), all at that price. It follows predecessors depth first from the goal
//! in `+y`, `-y`, `+x`, `-x` order. A full list may be a prefix: compare its
//! length with the exact count as in `examples/courier_walks.rs`. A zero cap
//! validates endpoints then gives `NoPath` without searching. Output costs
//! memory and time but no extra visits. See [`OptimalPathCountResult`] and
//! [`AllOptimalPathsResult`].
//!
//! ## Count routes by exact fare (`grid`, checkout only)
//!
//! [`FareMenu::count`] counts ordered four-way routes without repeated tiles
//! at the minimum `u128` fare and each of the next eight fares. Pay for every
//! entry after the free start. Only `FareCount::Exact(0)` rules out a fare.
//! [`FareCount::AboveCap`] means strictly more than the per-fare cap, even at
//! zero or `u128::MAX`. `Ok(None)` proves disconnection. [`FareError`] reports
//! invalid endpoints, insufficient storage or exhausted work without partial
//! results. [`FareLimits`] bounds scratch and search work, not elapsed time.
//! Rerun after edits. See `examples/exact_fares.rs`.
//!
//! ## Pause bookings during a route edit (`grid`, checkout only)
//!
//! [`RouteEdit::prepare`] checks whether equal-toll corner swaps connect two
//! simple four-way walks, even if neither is cheapest. [`RouteEdit::clearance`]
//! checks a fresh slice of [`Booking`] records against the fixed pair. Each
//! [`BookingBlock`] forbids this courier's cell or directed departure at a
//! zero-based walk tick. The courier parks at the goal. [`Clearance`] reports
//! both walks' hits, the least set to pause for every shortest script and the
//! edit count. Request [`RouteEdit::script`] only for playback. Afterward,
//! keep replacement hits paused. [`RouteEditLimits`] bounds walk lengths,
//! edits and records. Only [`RouteEditError::DifferentClass`] proves that no
//! script exists. See `examples/route_clearance.rs`.
//!
//! ## Rank patrols (`grid`, checkout only)
//!
//! [`YenKShortest::k_shortest`] returns up to `k` distinct loopless routes
//! in price order. The first matches unlimited [`Dijkstra`] steps and cost.
//! A shared [`SearchBudget`] can stop the whole request. Only the reported
//! visit count saturates at `usize::MAX`. Routes above that price are skipped.
//! With `k = 0`, valid endpoints yield `NoPath` without a search.
//! See [`KShortestPathsResult`] and `examples/patrol_routes.rs`.
//!
//! ## Browse routes by shape or length (`grid`, checkout only)
//!
//! [`RouteClasses::build`] borrows a weighted grid for one goal. For each
//! start, [`RouteClassCount`] counts cheapest choices up to `u64::MAX`.
//! Equal-toll corner swaps connect walks in the same class. Select one
//! representative by zero-based `(x, y)` sequence order. [`RouteClassError`]
//! distinguishes invalid endpoints from failure to reserve index or path
//! storage. See `examples/route_classes.rs`.
//!
//! [`TwoStepDetours::build`] borrows a unit grid for one trip. It indexes
//! simple walks exactly two moves longer than shortest in zero-based left,
//! right, up, down order. [`DetourCount`] reports strict excess over the
//! prefix, [`DetourRank`] identifies a played walk and [`DetourError`] reports
//! preparation failures. See `examples/two_step_detours.rs`. Rebuild either
//! index after edits. Ranks belong to one snapshot and trip.
//!
//! ## Spend fewer turns (`grid`, checkout only)
//!
//! [`TurnBudget::build`] prepares one four-way trip for many wallets. Read
//! `(fare, bends)` from [`TurnBudget::breakpoints`] in rising fare order or use
//! [`TurnBudget::route`] for an owned [`Path`] with the fewest affordable
//! bends, then the lowest fare. Pay for each entry after the free start.
//! `None` means no fare fits, including disconnection or overflow above
//! `usize::MAX`. [`TurnBudgetError`] reports invalid endpoints, a label limit
//! (including seed and goals) or a storage failure. Rebuild after edits.
//! See `examples/turn_budget.rs`.
//!
//! ## Print two backup routes (`grid`, checkout only)
//!
//! [`BackupRoutes::find`] minimizes the sum of two four-way fares before
//! one listed door fails. Supply distinct open doors off both endpoints.
//! Only these doors are exclusive: the walks can share all other cells.
//! Each fare and the total use `u128`. Choose a surviving walk after the
//! closure. [`BackupRoutes::find_capped`] minimizes the sum subject to the
//! same inclusive ceiling on each fare. Its search can take exponential time
//! in the door count. Set a node allowance and retry with more on
//! [`BackupRoutesError::NodeLimit`]. Only `Ok(None)` proves no pair fits.
//! Both queries report invalid input and storage failure separately.
//! Recompute for a new map, trip or list.
//! See `examples/backup_routes.rs`.
//!
//! ## Plan door repairs (`grid`, checkout only)
//!
//! [`DoorCuts::find`] checks *all* cheapest routes, even when the `u128`
//! price exceeds `usize::MAX`. A single door or minimal pair may force a
//! detour or disconnect the trip. `None` means already disconnected.
//! Pass distinct open doors in order and a pair limit. [`DoorCutsError`]
//! reports invalid input or refusal without partial output. Rerun after
//! edits. See `examples/door_cuts.rs`.
//!
//! ## Preview a fixed four-way trip (`grid`)
//!
//! These previews are available in this checkout, not in the released
//! `condor-for-games` 0.7.2. Preparation takes time and memory. Reuse the
//! prepared instance across proposals for the same trip.
//!
//! Choose [`DoorAtlas`] for an owned snapshot and a complete list of door
//! states in construction order. It matches unlimited [`AStar`] steps and
//! `usize` cost exactly, including ties and absence on overflow. Choose
//! [`EditBand`] for independent absolute writes on a borrowed base. The last
//! write per cell wins, and any cheapest owned route with a `u128` cost is
//! valid. Neither preview takes a budget or reports visits.
//!
//! ```
//! use condor::{DoorAtlas, EditBand, Point};
//! use std::num::NonZeroUsize;
//!
//! let base = condor::grid![".#."]?;
//! let [start, gate, goal] = [0, 1, 2].map(|x| Point::new(x, 0));
//! let atlas = DoorAtlas::new(&base, start, goal, &[gate])?;
//! let mut band = EditBand::new(&base, start, goal)?;
//! let toll = Some(NonZeroUsize::MAX);
//! assert_eq!(atlas.query(&[toll])?, None);
//! assert_eq!(band.preview(&[(gate, toll)])?,
//!            Some((usize::MAX as u128 + 1, vec![start, gate, goal])));
//! assert_eq!(band.preview(&[])?, None);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Inspect A* visits after door edits (`grid`, checkout only)
//!
//! [`DoorVisits`] owns a grid for one trip with one to eight doors. Supply every
//! door state in order on each [`edit`](DoorVisits::edit). [`DoorVisitsError`] reports
//! invalid input. A [`DoorVisitQuote`] gives the uncapped count, one-based
//! live expansion locations and exact results under expansion caps. A missing
//! price means disconnection. A missing **quote** requires fresh [`AStar`]
//! on [`DoorVisits::grid`] with the same cap. Budget exhaustion alone does
//! not prove disconnection. See `examples/door_visits.rs`.
//!
//! ## Keep player choices or check a toll (`grid`, checkout only)
//!
//! These preparations borrow the grid. Rebuild after edits, including undo.
//! Paths are owned, the start is free, and exact `usize::MAX` costs fit.
//! Neither takes a search budget or reports expansion counts.
//!
//! - [`RoutePins`] keeps [`RoutePin`] choices from displayed walks for one
//!   directed trip without paying extra. The game resolves each [`RoutePost`]
//!   by key and changes its generation on movement or replacement. Handle a
//!   [`RoutePinError`] before deciding whether to drop a choice.
//! - [`TollWindows`] fixes the goal. A [`TollSlider`] gives the inclusive
//!   prices for one open cell that keep every start's unlimited [`AStar`]
//!   steps or absence. A [`TollPreview`] reprices those steps, returning
//!   `Ok(None)` for disconnection or a cost above `usize::MAX`. Outside the
//!   range you get an affected start, not a new path. Even an accepted toll
//!   can make a different, player-chosen walk more expensive than the minimum.
//!   Recheck saved choices on the edited map.
//!
//! ## Route many orders to one depot (`grid`, checkout only)
//!
//! - [`CanonicalAStarField`] owns a static snapshot. Build once for one open
//!   goal, then [`query`](CanonicalAStarField::query) from many starts to get
//!   unlimited [`AStar`] steps and prices, including weighted ties. Rebuild
//!   after edits or a goal change. [`FlowFieldBuilder`] requires unit costs
//!   and uses its own tie order. See `examples/canonical_astar_field.rs`.
//! - [`RepairableAStarField`] owns a snapshot for one in-bounds goal that can
//!   close and reopen. [`apply`](RepairableAStarField::apply) accepts ordered
//!   batches of edits atomically. The last write per cell wins. Query after
//!   each batch for fresh uncapped A* steps and prices, including changed
//!   walks at equal cost. See `examples/repairable_astar_field.rs`.
//! - [`LoadSplit`] borrows the grid. Fix an open depot and watched tiles, then
//!   [`dispatch`](LoadSplit::dispatch) batches of orders by ID. [`LoadSplitPlan`]
//!   minimizes peak watched load among cheapest routes. Ties can differ from
//!   A*. Routes can overlap. A [`LoadSplitError`] rejects the whole batch;
//!   correct it and retry. See `examples/load_split.rs`.
//!
//! All three accept prices through `usize::MAX`. Disconnection and greater prices
//! give `Ok(None)` for a field query or [`LoadSplitError::NoRepresentableRoute`]
//! for a batch. None accepts a search budget or reports visits.
//!
//! ## Choose a spawn around fixed traffic (`grid`, checkout only)
//!
//! [`DepartureWindows::prepare`] takes a grid, fixed [`MapfAgentPath`] tracks,
//! start, goal and inclusive horizon. The new courier is absent before spawn.
//! Every step or wait costs one tick. All couriers park from first arrival
//! through the horizon. For each [`DepartureRange`] from [`DepartureWindows::ranges`],
//! expand `t` in `first..=last` as `floor.max(t + moves)`. Or call
//! [`DepartureWindows::arrival`] for the earliest absolute tick and
//! [`DepartureWindows::path`] for owned positions from spawn through arrival.
//! A gap gives `Ok(None)`; [`DepartureError`] distinguishes a refusal.
//! Rebuild on edits: even equal arrival times can hide newly illegal paths.
//! See `examples/departure_windows.rs` for a later spawn that arrives sooner.
//!
//! ## Reroute the fewest couriers (`grid`, checkout only)
//!
//! Call [`reroute_after_closure`] with the original [`MapfProblem`], issued
//! [`MapfPlan`], inclusive horizon and one open non-endpoint tile to close.
//! [`Reroute`] keeps every named goal and minimizes the number of IDs whose
//! positions change at any tick. Play all rows in problem order, including
//! goal waits. Closing an unused tile gives an empty `changed_ids` list.
//! Only `Ok(None)` proves impossibility at this deadline. [`RerouteError`]
//! reports invalid input, size or search limits, or allocation failure.
//! See `examples/reroute_after_closure.rs` for one closure that changes three orders.
//!
//! ## Dispatch to interchangeable bays (`grid`, checkout only)
//!
//! Keep named goals with [`MapfStarterPlanner`]. Only if reassignment is allowed:
//!
//! - [`MapfTargetAssignment::assign`] matches starts to distinct goal entries.
//!   [`TargetAssignment`] gives indices and a minimum sum of hops, ignoring
//!   prices and collisions. Plan and validate separately. See [`TargetAssignmentError`]
//!   and `examples/mapf_target_assignment.rs`.
//! - [`BayDelays::prepare`] borrows a grid and equal-length start and bay slices
//!   for a fixed horizon. Retry [`BayDelays::rescue`] with changed inclusive
//!   dates in bay order. [`BayRescue`] gives a full schedule with the fewest
//!   one-tick delays at minimum movement. `Ok(None)` rules out that rescue;
//!   [`BayDelayError`] reports refused requests. See `examples/bay_delays.rs`.
//!
//! ## Skip optional waypoints in order (`grid`, checkout only)
//!
//! [`shortcut_waypoints`] checks the entire original route of [`Point2`] grid
//! vertices, then removes stops without adding bends or changing travel order.
//! [`WaypointShortcut::kept_indices`] identifies each original occurrence in
//! the returned [`AnyAnglePath`](WaypointShortcut::path). The shortest legal
//! subsequence wins, then the fewest legs, then the earliest indices. Rerun
//! after edits. See [`ShortcutError`] for limits and refusals, and
//! `examples/shortcut_waypoints.rs` for a case where the farthest visible
//! stop makes the route longer.
//!
//! ## Online search budgets
//!
//! Cap expansions or wall-clock time on any online search request:
//!
//! ```
//! use condor::{AStar, Grid, Pathfinder, Point, SearchBudget, SearchRequest};
//!
//! let grid = Grid::new(20, 20).expect("grid dimensions are valid");
//! let request = SearchRequest::new(Point::new(0, 0), Point::new(19, 19))
//!     .with_budget(SearchBudget::max_expansions(4));
//! let error = AStar.search(&grid, request).expect_err("budget should stop a long path");
//! assert!(matches!(error, condor::GridSearchError::BudgetExhausted(_)));
//! ```

/// Shared search-budget types used across problem models (owner: core).
pub use condor_core::{BudgetExhausted, BudgetWatch, SearchBudget};

#[cfg(any(feature = "grid", feature = "navmesh"))]
pub mod algorithms;
#[cfg(feature = "grid")]
pub mod any_angle;
/// Continuous free-space geometry substrate and walkability primitives (owner: geometry).
#[cfg(feature = "polygonal")]
pub use condor_geometry::continuous;
/// Artifact and pack-boundary error types owned by the facade.
#[cfg(feature = "polygonal")]
pub mod error;
/// Multi-agent same-goal flow-field amortization (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::flow_field;
/// Discrete grid storage and cell model (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::grid;
/// Hierarchical abstract-grid layers for multi-level search (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::hierarchical;
/// Multi-agent pathfinding starter surface (owner: grid).
#[cfg(feature = "grid")]
pub mod mapf;
/// Navmesh substrate and pathfinder re-exports (owner: navmesh).
#[cfg(feature = "navmesh")]
pub mod navmesh;
/// Grid path reconstruction and cost types (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::path;
/// Integer grid coordinates (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::point;
/// Native Polyanya navmesh pathfinder (owner: navmesh, feature-gated).
#[cfg(feature = "polyanya")]
pub mod polyanya;
/// Continuous polygonal pack adapters and scene pathfinder surface (owner: geometry + facade packs).
#[cfg(feature = "polygonal")]
pub mod polygonal;
/// Prepared any-angle visibility graphs over grids (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::prepared_any_angle;
/// Preprocessed static grid search substrates (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::preprocessed_grid;
/// Incremental and interpolated grid replanning contracts (owner: grid).
#[cfg(feature = "grid")]
pub mod replanning;
/// Continuous shortest-path maps for fixed-source polygonal queries (owner: geometry).
#[cfg(feature = "polygonal")]
pub use condor_geometry::shortest_path_map;
/// Online grid search traits and request/result contracts (owner: grid).
#[cfg(feature = "grid")]
pub use condor_grid::search;
/// Endorsed solver recommendations keyed by problem model / use case.
pub mod solver_portfolio;
/// Topological fracture search for continuous free space (owner: geometry).
#[cfg(feature = "polygonal")]
pub use condor_geometry::topological_fracture_search;
/// Visibility-graph exact polygonal shortest paths (owner: geometry).
#[cfg(feature = "polygonal")]
pub use condor_geometry::visibility_graph;

#[cfg(feature = "grid")]
pub use algorithms::anya::{Anya, AnyaDiagnostics, AnyaInspection};
#[cfg(feature = "grid")]
pub use algorithms::astar::AStar;
#[cfg(feature = "grid")]
pub use algorithms::bfs::Bfs;
#[cfg(feature = "grid")]
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
#[cfg(feature = "navmesh")]
pub use algorithms::channel_search::ChannelSearch;
#[cfg(feature = "grid")]
pub use algorithms::d_star_lite::DStarLite;
#[cfg(feature = "grid")]
pub use algorithms::dijkstra::Dijkstra;
#[cfg(feature = "grid")]
pub use algorithms::field_d_star::FieldDStar;
#[cfg(feature = "grid")]
pub use algorithms::hpastar::{HPAStarBuilder, PreparedHPAStar};
#[cfg(feature = "grid")]
pub use algorithms::jps_plus::{JpsPlusBuilder, PreparedJpsPlus};
#[cfg(feature = "grid")]
pub use algorithms::jump_point_search::JumpPointSearch;
#[cfg(feature = "grid")]
pub use algorithms::lazy_theta_star::LazyThetaStar;
#[cfg(feature = "grid")]
pub use algorithms::lifelong_planning_astar::LifelongPlanningAStar;
#[cfg(feature = "grid")]
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
#[cfg(feature = "grid")]
pub use algorithms::subgoal_graph::{PreparedSubgoalGraph, SubgoalGraphBuilder};
#[cfg(feature = "navmesh")]
pub use algorithms::ta_star::TAStar;
#[cfg(feature = "grid")]
pub use algorithms::theta_star::ThetaStar;
#[cfg(feature = "navmesh")]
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
#[cfg(feature = "grid")]
pub use any_angle::{
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats, ShortcutError,
    WaypointShortcut, shortcut_waypoints,
};
#[cfg(any(feature = "grid", feature = "polygonal"))]
pub use condor_core::Point2;
#[cfg(feature = "grid")]
pub use condor_grid::TerrainSkeleton;
#[cfg(feature = "grid")]
pub use condor_grid::flow_field::{
    FlowDirection, FlowFieldBuildError, FlowFieldBuilder, PreparedFlowField,
};
#[cfg(feature = "grid")]
pub use condor_grid::mapf::*;
#[cfg(feature = "grid")]
pub use condor_grid::replanning::*;
#[cfg(feature = "grid")]
pub use condor_grid::{
    AllOptimalPaths, AllOptimalPathsResult, OptimalPathCount, OptimalPathCountResult,
    ShortestPathCount,
};
#[cfg(feature = "grid")]
pub use condor_grid::{BackupRoutes, BackupRoutesError};
#[cfg(feature = "grid")]
pub use condor_grid::{
    Booking, BookingBlock, Clearance, RouteEdit, RouteEditError, RouteEditLimits,
};
#[cfg(feature = "grid")]
pub use condor_grid::{
    CanonicalAStarField, LoadSplit, LoadSplitError, LoadSplitPlan, RepairableAStarField,
};
#[cfg(feature = "grid")]
pub use condor_grid::{DetourCount, DetourError, DetourRank, TwoStepDetours};
#[cfg(feature = "grid")]
pub use condor_grid::{DoorAtlas, DoorAtlasError, EditBand, EditBandError, EditBandRoute};
#[cfg(feature = "grid")]
pub use condor_grid::{DoorCuts, DoorCutsError, KShortestPathsResult, YenKShortest};
#[cfg(feature = "grid")]
pub use condor_grid::{DoorVisitQuote, DoorVisits, DoorVisitsError};
#[cfg(feature = "grid")]
pub use condor_grid::{FareCount, FareError, FareLimits, FareMenu};
#[cfg(feature = "grid")]
pub use condor_grid::{RouteClassCount, RouteClassError, RouteClasses};
#[cfg(feature = "grid")]
pub use condor_grid::{RoutePin, RoutePinError, RoutePins, RoutePost};
#[cfg(feature = "grid")]
pub use condor_grid::{TollPreview, TollSlider, TollWindows};
#[cfg(feature = "grid")]
pub use condor_grid::{TurnBudget, TurnBudgetError};
#[cfg(feature = "polygonal")]
pub use continuous::{
    PolygonPath, PolygonPathBuildError, PolygonPathfinder, PolygonSearchError, PolygonSearchResult,
    PolygonSearchStats,
};
#[cfg(feature = "polygonal")]
pub use error::{
    ArtifactContractError, ArtifactContractKind, ArtifactContractLocation, ArtifactDataError,
    ArtifactLoadError,
};
#[cfg(feature = "grid")]
pub use grid::{Cell, Grid, GridBuildError, GridBuilder, GridEditError, GridStorage};
#[cfg(feature = "grid")]
pub use hierarchical::{
    HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid,
};
#[cfg(feature = "navmesh")]
pub use navmesh::{
    DynamicNavmeshPortalKey, DynamicNavmeshState, DynamicNavmeshUpdate,
    DynamicPreparedNavmeshQuery, DynamicPreparedNavmeshQueryMetadata,
    DynamicPreparedNavmeshQueryResult, DynamicPreparedNavmeshRebuildStatus, Navmesh, NavmeshCell,
    NavmeshPath, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, NavmeshQueryResult,
    NavmeshSearchError, NavmeshSearchResult, NavmeshSearchStats, PreparedNavmesh,
    PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder,
};
#[cfg(feature = "grid")]
pub use path::{Path, PathBuildError};
#[cfg(feature = "grid")]
pub use point::Point;
#[cfg(feature = "polyanya")]
pub use polyanya::{Polyanya, PolyanyaBuilder, PreparedPolyanya};
#[cfg(feature = "polygonal")]
pub use polygonal::{
    NoPathProof, Polygon, PolygonEndpoint, PolygonScene, PolygonScenePack, PolygonScenePackKind,
    PolygonSearchRequest, PolygonValidationError, SeparationAxis, WorldBounds,
    load_polygon_scene_pack, load_polygon_scene_stress_pack,
};
#[cfg(feature = "grid")]
pub use prepared_any_angle::{
    PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT, PREPARED_ANY_ANGLE_DEFAULT_BENCHMARK_NODE_BUDGET,
    PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET, PREPARED_ANY_ANGLE_NODE_BUDGET,
    PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET, PreparedAnyAngleBenchmarkAdmission,
    PreparedAnyAngleBuildDiagnostics, PreparedAnyAngleGrid, PreparedAnyAngleGridBuildError,
    PreparedAnyAngleGridBuilder, PreparedAnyAngleQueryDiagnostics,
};
#[cfg(feature = "grid")]
pub use preprocessed_grid::{
    PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
    PreprocessedGridMetadata, StaticPreparedGrid, StaticPreparedGridBuilder,
};
#[cfg(feature = "grid")]
pub use search::{
    GridSearchError, Pathfinder, SearchOutcome, SearchPathCost, SearchRequest, SearchResult,
    SearchStats, SearchVisitStats,
};
// SearchBudget / BudgetExhausted / BudgetWatch are re-exported unconditionally above.
#[cfg(feature = "polygonal")]
pub use shortest_path_map::{
    ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuildError,
    PolygonShortestPathMapBuilder, PreparedContinuousShortestPathMap,
};
#[doc(inline)]
pub use solver_portfolio::{
    SolverPortfolio, SolverPortfolioRecommendation, SolverRecommendationStatus, SolverSurface,
    SolverUseCase,
};
#[cfg(feature = "polygonal")]
pub use topological_fracture_search::{TfsDiagnostics, TfsInspection, TopologicalFractureSearch};
#[cfg(feature = "polygonal")]
pub use visibility_graph::VisibilityGraph;
