mod support;

use condor::polygonal::{PolygonSceneOracle, load_polygon_scene_pack};
use condor::{
    ContinuousShortestPathMap, Point2, Polygon, PolygonPathfinder, PolygonScene,
    PolygonSearchRequest, PolygonShortestPathMap, PolygonShortestPathMapBuilder, VisibilityGraph,
    WorldBounds,
};
use support::{
    assert_polygon_path_valid, assert_polygon_search_exact_cost, assert_polygon_search_no_path,
    expect_found_polygon_path,
};

#[test]
fn continuous_shortest_path_map_matches_polygon_scene_pack_oracles() {
    let pack = load_polygon_scene_pack().expect("polygon scene pack should load");
    let builder = ContinuousShortestPathMap;

    for fixture in &pack.scenes {
        let map = builder
            .preprocess(&fixture.scene, fixture.request.start)
            .unwrap_or_else(|error| {
                panic!(
                    "{} should preprocess the {} fixture: {error}",
                    builder.name(),
                    fixture.scene_id
                )
            });
        let result = map.query(fixture.request.goal);

        match &fixture.oracle {
            PolygonSceneOracle::ExactPathCost { expected_cost, .. } => {
                let path =
                    expect_found_polygon_path(&result, map.name(), fixture.scene_id.as_str());
                assert_polygon_path_valid(
                    &fixture.scene,
                    fixture.request,
                    path.points(),
                    map.name(),
                    fixture.scene_id.as_str(),
                );
                assert_polygon_search_exact_cost(
                    &result,
                    *expected_cost,
                    map.name(),
                    fixture.scene_id.as_str(),
                );
            }
            PolygonSceneOracle::NoPath { .. } => {
                assert_polygon_search_no_path(&result, map.name(), fixture.scene_id.as_str());
            }
        }
    }
}

#[test]
fn continuous_shortest_path_map_reuses_preprocessed_source_for_multiple_goals() {
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(12.0, 12.0)),
        obstacles: vec![Polygon::new(vec![
            Point2::new(4.0, 4.0),
            Point2::new(6.0, 4.0),
            Point2::new(6.0, 8.0),
            Point2::new(4.0, 8.0),
        ])],
    };
    let source = Point2::new(1.0, 1.0);
    let map = ContinuousShortestPathMap
        .preprocess(&scene, source)
        .expect("reusable shortest-path map should preprocess");
    let baseline = VisibilityGraph;

    for (goal, fixture_name) in [
        (Point2::new(10.0, 5.0), "multi-goal-bottom-detour"),
        (Point2::new(10.0, 10.0), "multi-goal-top-detour"),
    ] {
        let request = PolygonSearchRequest::new(source, goal);
        let result = map.query(goal);
        let baseline_result = baseline.search(&scene, request);

        let path = expect_found_polygon_path(&result, map.name(), fixture_name);
        let baseline_path =
            expect_found_polygon_path(&baseline_result, baseline.name(), fixture_name);

        assert_polygon_path_valid(&scene, request, path.points(), map.name(), fixture_name);
        assert!(
            (path.cost() - baseline_path.cost()).abs() <= 1e-9,
            "{} should match {} cost for the {} fixture",
            map.name(),
            baseline.name(),
            fixture_name
        );
    }
}
