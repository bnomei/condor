//! Fixture-free capture-owner smoke test.

use condor_core::SearchPathCost;
use condor_geometry::{
    Point2, PolygonScene, PolygonSearchRequest, WorldBounds, continuous::PolygonPathfinder,
    visibility_graph::VisibilityGraph,
};

#[test]
fn continuous_capture_smoke_uses_the_direct_geometry_result_contract() {
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(8.0, 8.0)),
        obstacles: Vec::new(),
    };
    let request = PolygonSearchRequest::new(Point2::new(1.0, 1.0), Point2::new(4.0, 5.0));

    let outcome = VisibilityGraph
        .search(&scene, request)
        .expect("fixture-free capture request is valid");
    let path = outcome
        .path()
        .expect("fixture-free scene has a direct path");

    assert_eq!(path.points(), &[request.start, request.goal]);
    assert!((path.path_cost() - 5.0).abs() <= 1e-9);
}
