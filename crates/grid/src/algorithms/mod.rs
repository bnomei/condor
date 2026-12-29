//! Static, prepared, any-angle and incremental grid searches.
//!
//! - [`crate::Pathfinder`] searches a grid as it stands for each call.
//! - [`crate::PreprocessedGridBuilder`] trades setup and storage for repeated queries.
//! - [`crate::AnyAnglePathfinder`] connects grid vertices with visible segments.
//! - [`crate::GridReplanner`] and [`crate::InterpolatedGridReplanner`] accept
//!   edits between queries on their own grid snapshots.

// No backing vector can have this cell index. Costs, in contrast, can reach usize::MAX.
const UNSEEN: usize = usize::MAX;

pub mod anya;
pub mod astar;
pub mod bfs;
pub mod bidirectional_bfs;
pub mod d_star_lite;
pub mod dijkstra;
pub mod field_d_star;
pub mod hpa_star;
pub mod jps_cardinal;
pub mod jps_plus;
pub mod jump_point_search;
pub mod lazy_theta_star;
pub mod lifelong_planning_astar;
pub mod rectangular_symmetry_reduction;
pub mod subgoal_graph;
pub mod theta_star;

// Specialized queries expose only their caller types at the crate root.
pub(crate) use astar_arrows::toll_windows;
pub(crate) mod astar_door_atlas;
pub(crate) mod edit_band;
pub(crate) use fixed_goal_reverse_distance_field::door_pairs;
pub(crate) mod route_pins;

// Private, not-ready candidates. They intentionally compile through the
// ordinary owning family rather than a parallel experiment harness. Their
// inline `#[cfg(test)]` tests run through `just test-grid-lib <filter>`;
// `just test-fast <target>` runs only the integration aggregators.
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod astar_all_optimal;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod astar_arrow_repair;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod astar_arrows;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod astar_memory;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod astar_monotone_bucket;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod astar_visit_streams;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod bidirectional_bit_parallel_wavefront;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod dfs;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod dstar_lite_damage_adaptive_portfolio;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod dstar_lite_exact_integer_core;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod field_d_star_certified_adaptive_intervals;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod field_d_star_exact_incremental_center_graph;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod field_d_star_incremental_stencil;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod fixed_goal_reverse_distance_field;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod floor_landmark;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod fringe_search;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod iterative_deepening_astar;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod iterative_deepening_dfs;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod prepared_separator_portal_hierarchy;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod run_visits;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod shortest_path_count;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod terrain_skeleton;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod weighted_bidirectional_radix_dijkstra;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod yen_k_shortest;

/// Crate-private any-angle visibility-graph oracle used by family tests.
pub(crate) mod any_angle_visibility_graph;
/// Visibility storage and Euclidean Dijkstra kernel for any-angle visibility graphs.
pub(crate) mod any_angle_visibility_graph_kernel;

/// Bounded A* candidate with an exact fallback.
pub(crate) mod astar_bounded;
/// Index-based Dijkstra candidate with reusable search storage.
pub(crate) mod dijkstra_index_hotpath;
