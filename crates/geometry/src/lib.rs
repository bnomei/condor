//! Owner crate for the continuous polygonal free-space lane.
//!
//! Runtime substrate ([`polygonal`]), the online [`continuous::PolygonPathfinder`]
//! trait and path types, exact solvers ([`visibility_graph`], [`topological_fracture_search`]),
//! and source-rooted prepared maps ([`shortest_path_map`]) live here. Free space
//! uses Euclidean polyline cost and the shared [`condor_core::SearchOutcome`]
//! found/no-path shape. The facade re-exports these modules under the `polygonal`
//! feature and still owns fixture packs / pack adapters; do not depend on this
//! crate for grid, any-angle, or navmesh surfaces.
//!
//! This owner crate depends on neutral core contracts, never on the public
//! facade. Corpus conformance belongs to the private harness package and
//! benchmark/capture evidence to the private bench package.
//!
//! Private not-ready candidates remain module-private and unreexported until
//! implemented and promoted through the ordinary geometry-family validation route.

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
