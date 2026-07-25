//! Grid algorithm owner tree: static, prepared, any-angle, and replanning lanes.
//!
//! Public modules implement the contracts selected at the crate root. Private,
//! not-ready candidates stay beside their mature family, are never re-exported, and
//! use that family’s ordinary validation route rather than an experiment feature or
//! harness lane.
//!
//! Family map:
//!
//! - **Online [`crate::Pathfinder`]:** A*, BFS, bidirectional BFS, Dijkstra,
//!   cardinal JPS, RSR
//! - **Prepared / hierarchical:** JPS+, HPA*, subgoal graph
//! - **Any-angle lane:** Theta*, Lazy Theta*, Anya (+ private visibility-graph oracles)
//! - **Replanning:** D* Lite surface, LPA*, Field D* interpolated surface
//!
//! Shared internals (not consumer entrypoints):
//!
//! - [`jps_cardinal`] — 4-connected jump classification and path materialization
//! - [`any_angle_visibility_graph_kernel`] — CSR storage and Euclidean Dijkstra
//! - [`astar_bounded`] / [`dijkstra_index_hotpath`] — crate-private hotpath helpers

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
mod astar_monotone_bucket;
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
mod shortest_path_count;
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

pub(crate) mod any_angle_visibility_graph;
pub(crate) mod any_angle_visibility_graph_kernel;

pub(crate) mod astar_bounded;
pub(crate) mod dijkstra_index_hotpath;
