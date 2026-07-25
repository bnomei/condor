//! Continuous **governance** smoke without the published facade dependency path.
//!
//! Lightweight owner-crate probe that continuous solvers report visit stats and
//! found outcomes. Distinct from corpus conformance (`geometry_conformance`) and
//! full capture report writers (`continuous_capture`).

#[test]
fn continuous_governance_smoke_tracks_direct_solver_work_without_the_facade() {
    use condor_core::SearchVisitStats;
    use condor_geometry::{
        Point2, PolygonScene, PolygonSearchRequest, WorldBounds, continuous::PolygonPathfinder,
        topological_fracture_search::TopologicalFractureSearch,
    };

    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
        obstacles: Vec::new(),
    };
    let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));
    let outcome = TopologicalFractureSearch
        .search(&scene, request)
        .expect("fixture-free governance request is valid");

    assert!(outcome.is_found());
    assert!(outcome.stats().visited_nodes() > 0);
}
