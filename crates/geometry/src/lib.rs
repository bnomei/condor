//! Geometry-domain runtime types and algorithms.
//!
//! Polygon-scene substrate lives here; the facade continues to own the
//! transitional fixture-pack adapter while that surface is extracted.

#![forbid(unsafe_code)]

pub mod continuous;
pub mod polygonal;
pub mod shortest_path_map;
pub mod topological_fracture_search;
pub mod visibility_graph;

// Private retained candidates are deliberately not constructed or re-exported
// until a promotion decision; keep their identity/next-step metadata local.
#[allow(dead_code)]
mod continuous_map_prepared_geometry_kernel;
#[allow(dead_code)]
mod visibility_graph_lazy_indexed;

pub use polygonal::{
    Point2, Polygon, PolygonEndpoint, PolygonScene, PolygonSearchRequest, PolygonValidationError,
    WorldBounds,
};
