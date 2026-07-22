use condor::polygonal::{PolygonSceneOracle, load_polygon_scene_pack};
use condor::{ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder};

use super::support::{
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
                    "{} should preprocess {}: {error}",
                    builder.name(),
                    fixture.scene_id
                )
            });
        let result = map
            .query(fixture.request.goal)
            .expect("fixture request should be valid");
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
                assert_polygon_search_no_path(&result, map.name(), fixture.scene_id.as_str())
            }
        }
    }
}
