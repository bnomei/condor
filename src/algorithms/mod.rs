//! Pathfinding algorithm implementations, grouped by search contract.
//!
//! # Lanes
//!
//! - **Static grid** ([`Pathfinder`](crate::Pathfinder)): [`astar`],
//!   [`dijkstra`], [`bfs`],
//!   [`bidirectional_bfs`],
//!   [`jump_point_search`],
//!   [`rectangular_symmetry_reduction`]
//! - **Any-angle** ([`AnyAnglePathfinder`](crate::AnyAnglePathfinder)):
//!   [`theta_star`], [`lazy_theta_star`],
//!   [`anya`]
//! - **Navmesh** ([`NavmeshPathfinder`](crate::NavmeshPathfinder)): [`channel_search`],
//!   [`ta_star`]; prepared [`tra_star`] builders
//! - **Preprocessed grid**: [`hpastar`], [`subgoal_graph`], [`jps_plus`]
//! - **Dynamic replanning** ([`GridReplanner`](crate::GridReplanner)):
//!   [`lifelong_planning_astar`],
//!   [`d_star_lite`]
//! - **Interpolated replanning** ([`InterpolatedGridReplanner`](crate::InterpolatedGridReplanner)):
//!   [`field_d_star`]
//!
//! # Cost-model split
//!
//! Per-cell `traversal_cost` applies to grid [`Pathfinder`](crate::Pathfinder) solvers except
//! [`bfs`] and [`bidirectional_bfs`], which count
//! unit hops. [`hpastar`] rejects non-uniform weights at preprocess.
//! JPS and RSR sum `traversal_cost` along cardinal segments but prune with Manhattan geometry.
//! Any-angle and navmesh lanes use Euclidean segment length.

pub(crate) mod any_angle_visibility_graph;
pub(crate) mod any_angle_visibility_graph_kernel;
pub mod anya;
pub mod astar;
pub mod bfs;
pub mod bidirectional_bfs;
pub mod channel_search;
pub mod d_star_lite;
pub mod dijkstra;
pub mod field_d_star;
pub mod hpastar;
pub mod jps_cardinal;
pub mod jps_plus;
pub mod jump_point_search;
pub mod lazy_theta_star;
pub mod lifelong_planning_astar;
pub mod rectangular_symmetry_reduction;
pub mod subgoal_graph;
pub mod ta_star;
pub mod theta_star;
pub mod tra_star;

// Lane implementation stubs are co-located with production algorithms and kept
// off by default behind a single compile-time toggle.
#[cfg(feature = "experimental-lane-stubs")]
pub mod anya_row_interval_v2;
#[cfg(feature = "experimental-lane-stubs")]
pub mod astar_bounded;
#[cfg(feature = "experimental-lane-stubs")]
pub mod continuous_map_prepared_geometry_kernel;
#[cfg(feature = "experimental-lane-stubs")]
pub mod dijkstra_index_hotpath;
#[cfg(feature = "experimental-lane-stubs")]
pub mod dstar_lite_exact_integer_core;
#[cfg(feature = "experimental-lane-stubs")]
pub mod field_d_star_incremental_stencil;
#[cfg(feature = "experimental-lane-stubs")]
pub mod tra_star_portal_corner_graph;
#[cfg(feature = "experimental-lane-stubs")]
pub mod visibility_graph_lazy_indexed;
