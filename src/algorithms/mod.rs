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

pub use condor_navmesh::algorithms::channel_search;
pub use condor_navmesh::algorithms::ta_star;
pub use condor_navmesh::algorithms::tra_star;

pub use condor_grid::algorithms::anya;
pub use condor_grid::algorithms::astar;
pub use condor_grid::algorithms::bfs;
pub use condor_grid::algorithms::bidirectional_bfs;
pub use condor_grid::algorithms::d_star_lite;
pub use condor_grid::algorithms::dijkstra;
pub use condor_grid::algorithms::field_d_star;
pub use condor_grid::algorithms::hpa_star as hpastar;
pub use condor_grid::algorithms::jps_cardinal;
pub use condor_grid::algorithms::jps_plus;
pub use condor_grid::algorithms::jump_point_search;
pub use condor_grid::algorithms::lazy_theta_star;
pub use condor_grid::algorithms::lifelong_planning_astar;
pub use condor_grid::algorithms::rectangular_symmetry_reduction;
pub use condor_grid::algorithms::subgoal_graph;
pub use condor_grid::algorithms::theta_star;
