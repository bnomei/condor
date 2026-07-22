//! Geometry-domain runtime types and algorithms.
//!
//! Polygon-scene substrate lives here; the facade continues to own the
//! transitional fixture-pack adapter while that surface is extracted.

#![forbid(unsafe_code)]

pub mod polygonal;

pub use polygonal::{
    Point2, Polygon, PolygonEndpoint, PolygonScene, PolygonSearchRequest, PolygonValidationError,
    WorldBounds,
};
