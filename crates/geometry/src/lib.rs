//! Geometry-domain crate extracted from the monolithic runtime crate.
//!
//! This crate starts as a boundary scaffold before moving polygonal and
//! visibility/continuous implementations.

#![forbid(unsafe_code)]

pub use condor::{
    ContinuousShortestPathMap, NoPathProof, Point2, Polygon, PolygonEndpoint, PolygonPath,
    PolygonPathBuildError, PolygonPathfinder, PolygonScene, PolygonScenePack, PolygonScenePackKind,
    PolygonSearchError, PolygonSearchRequest, PolygonSearchResult, PolygonSearchStats,
    PolygonShortestPathMap, PolygonShortestPathMapBuildError, PolygonShortestPathMapBuilder,
    PolygonValidationError, PreparedContinuousShortestPathMap, SeparationAxis, TfsDiagnostics,
    TfsInspection, TopologicalFractureSearch, VisibilityGraph, WorldBounds,
    load_polygon_scene_pack, load_polygon_scene_stress_pack,
};
