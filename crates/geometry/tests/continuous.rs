//! Fixture-free direct geometry contract smoke test.

use condor_core::SearchOutcome;
use condor_geometry::{
    Point2, Polygon, PolygonScene, PolygonSearchRequest, WorldBounds,
    continuous::PolygonPathfinder,
    shortest_path_map::{
        ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    },
    visibility_graph::VisibilityGraph,
};

#[test]
fn indexed_visibility_keeps_free_edges_and_blocks_sealed_contacts() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(0., 0.), p(16., 6.)),
        obstacles: [11., 1., 9., 5., 14., 3., 7.]
            .map(|x| Polygon::new(vec![p(x, 0.), p(x + 1., 0.), p(x + 1., 2.), p(x, 2.)]))
            .to_vec(),
    };
    for y in [0., 2.] {
        let request = PolygonSearchRequest::new(p(0., y), p(16., y));
        let map = ContinuousShortestPathMap
            .preprocess(&scene, request.start)
            .unwrap();
        let online = VisibilityGraph.search(&scene, request).unwrap();
        let prepared = map.query(request.goal).unwrap();
        let expected = 14.0 + 2.0 * (2.0_f64 - y).hypot(1.0);
        for result in [online, prepared] {
            let path = result.path().unwrap();
            assert!((path.cost() - expected).abs() < 1e-9);
            assert!(
                path.points()
                    .windows(2)
                    .all(|pair| scene.segment_is_walkable(pair[0], pair[1]))
            );
        }
    }
}

#[test]
fn a_ray_grazing_a_tiny_obstacle_needs_no_extra_corner() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(0., 0.), p(4., 4.)),
        obstacles: vec![Polygon::new(vec![
            p(1., 1.),
            p(1.01, 1.),
            p(1.01, 1.01),
            p(1., 1.01),
        ])],
    };
    // The ray enters the obstacle by less than the contact tolerance.
    let request = PolygonSearchRequest::new(p(1., 1.), p(2.01, 1.000005));
    assert!(scene.segment_is_walkable(request.start, request.goal));

    let map = ContinuousShortestPathMap
        .preprocess(&scene, request.start)
        .unwrap();
    let online = VisibilityGraph.search(&scene, request).unwrap();
    let prepared = map.query(request.goal).unwrap();
    for result in [online, prepared] {
        assert_eq!(
            result.path().unwrap().points(),
            [request.start, request.goal]
        );
    }
}

#[test]
fn visibility_graph_exposes_the_shared_found_outcome_without_the_facade() {
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
        obstacles: Vec::new(),
    };
    let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));

    let outcome = VisibilityGraph
        .search(&scene, request)
        .expect("direct geometry request is valid");

    assert!(matches!(outcome, SearchOutcome::Found { .. }));
    assert_eq!(
        outcome.path().expect("fixture-free path").start(),
        request.start
    );
    assert_eq!(
        outcome.path().expect("fixture-free path").goal(),
        request.goal
    );
}
