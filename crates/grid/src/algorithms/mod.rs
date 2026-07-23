//! Static, preprocessed, any-angle, and replanning grid algorithm implementations.
//!
//! Ordinary owner tree for mature solvers and private not-ready candidates.
//! Candidates stay unreexported until a separate promotion decision; they use the
//! same library and integration validation routes as their mature family peers
//! (no experiment crate, feature, or harness route).
//!
//! Family map:
//!
//! - **Online [`Pathfinder`](crate::Pathfinder):** A*, BFS, bidirectional BFS, Dijkstra,
//!   cardinal JPS, RSR
//! - **Prepared / hierarchical:** JPS+, HPA*, subgoal graph
//! - **Any-angle lane:** Theta*, Lazy Theta*, Anya (+ private visibility-graph oracles)
//! - **Replanning:** D* Lite surface, LPA*, Field D* interpolated surface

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
// ordinary replanning family rather than a parallel experiment harness.
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod dstar_lite_exact_integer_core;
#[allow(
    dead_code,
    reason = "private candidate retained for normal-family evaluation"
)]
mod field_d_star_incremental_stencil;

pub(crate) mod any_angle_visibility_graph;
pub(crate) mod any_angle_visibility_graph_kernel;

pub(crate) mod astar_bounded;
pub(crate) mod dijkstra_index_hotpath;
