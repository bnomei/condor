//! Continuous pathfinding among polygonal obstacles in a bounded world.
//!
//! [`PolygonScene`] defines point and segment traversability. Solvers measure
//! Euclidean polyline length in scene coordinates and return a
//! [`condor_core::SearchOutcome`] with solver-specific visit counts.
//!
//! For independent start–goal pairs, [`visibility_graph::VisibilityGraph`] and
//! [`topological_fracture_search::TopologicalFractureSearch`] implement
//! [`continuous::PolygonPathfinder`]. For many goals from one source,
//! [`shortest_path_map`] reuses distances computed on a scene snapshot.
//!
//! # Example
//!
//! ```
//! use condor_geometry::{
//!     continuous::PolygonPathfinder,
//!     polygonal::{Point2, PolygonScene, PolygonSearchRequest, WorldBounds},
//!     visibility_graph::VisibilityGraph,
//! };
//!
//! let scene = PolygonScene {
//!     world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
//!     obstacles: Vec::new(),
//! };
//! let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));
//! let result = VisibilityGraph.search(&scene, request).expect("request is valid");
//! assert!(result.is_found());
//! ```

#![forbid(unsafe_code)]

pub mod continuous;
pub mod polygonal;
pub mod shortest_path_map;
#[doc(hidden)]
pub mod spatial;
pub mod topological_fracture_search;
pub mod visibility_graph;

// Private candidates are exercised by their module tests, not the public solvers.
#[allow(dead_code)]
mod continuous_map_prepared_geometry_kernel;
#[allow(dead_code)]
mod continuous_map_terminal_lower_bound_hierarchy;
#[allow(dead_code)]
mod reversing_gates;
#[allow(dead_code)]
mod topological_fracture_search_incumbent_exact_proof;
#[allow(dead_code)]
mod visibility_graph_lazy_indexed;
#[allow(dead_code)]
mod visibility_graph_prepared_tangent_overlay;
#[allow(dead_code)]
mod visibility_graph_taut_reflex_streaming;

pub use polygonal::{
    Point2, Polygon, PolygonEndpoint, PolygonScene, PolygonSearchRequest, PolygonValidationError,
    WorldBounds,
};
