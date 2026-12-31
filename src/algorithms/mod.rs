//! Browse grid and navmesh algorithms by how you call them.
//!
//! Import solvers and traits from the crate root, for example
//! `use condor::{AStar, Grid, Pathfinder};`. For a starting choice by
//! problem, see [`crate::SolverPortfolio`].
//!
//! # Grid search
//!
//! - [`crate::Pathfinder`]: [`astar`] and [`dijkstra`] minimize tile entry
//!   costs. [`bfs`] and [`bidirectional_bfs`] count hops regardless of cost.
//!   [`jump_point_search`] sums costs along cardinal jumps. Across rooms,
//!   [`rectangular_symmetry_reduction`] selects a route by hops before
//!   pricing it, so it can miss a cheaper weighted route.
//! - [`crate::PreprocessedGridBuilder`]: [`hpastar`], [`subgoal_graph`] and
//!   [`jps_plus`] prepare a static grid. HPA* requires unit entry costs.
//! - [`crate::AnyAnglePathfinder`]: [`anya`], [`theta_star`] and
//!   [`lazy_theta_star`] measure Euclidean length between visible vertices.
//! - [`crate::GridReplanner`]: [`lifelong_planning_astar`] and [`d_star_lite`]
//!   update a fixed trip after tile edits. For fractional endpoints, use
//!   [`field_d_star`] with [`crate::InterpolatedGridReplanner`].
//!
//! # Navmesh search
//!
//! [`channel_search`] and [`ta_star`] implement [`crate::NavmeshPathfinder`].
//! The [`tra_star`] builders prepare the mesh for repeated corridor queries.
//! For a shortest path across corridors, enable `polyanya` and use `Polyanya`.

#[cfg(feature = "navmesh")]
pub use condor_navmesh::algorithms::channel_search;
#[cfg(feature = "navmesh")]
pub use condor_navmesh::algorithms::ta_star;
#[cfg(feature = "navmesh")]
pub use condor_navmesh::algorithms::tra_star;

#[cfg(feature = "grid")]
pub use condor_grid::algorithms::anya;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::astar;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::bfs;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::bidirectional_bfs;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::d_star_lite;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::dijkstra;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::field_d_star;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::hpa_star as hpastar;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::jps_cardinal;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::jps_plus;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::jump_point_search;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::lazy_theta_star;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::lifelong_planning_astar;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::rectangular_symmetry_reduction;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::subgoal_graph;
#[cfg(feature = "grid")]
pub use condor_grid::algorithms::theta_star;
