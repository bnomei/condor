#[path = "support/mod.rs"]
mod support;

use condor::polygonal::{PolygonSceneOracle, load_polygon_scene_pack};
use condor::{PolygonPathfinder, TopologicalFractureSearch, VisibilityGraph};
use support::{
    assert_polygon_path_valid, assert_polygon_search_exact_cost, assert_polygon_search_no_path,
    expect_found_polygon_path,
};

#[test]
fn topological_fracture_search_matches_polygon_scene_pack_oracles() {
    let pack = load_polygon_scene_pack().expect("polygon scene pack should load");
    let algorithm = TopologicalFractureSearch;
    let baseline = VisibilityGraph;

    for fixture in &pack.scenes {
        let result = algorithm
            .search(&fixture.scene, fixture.request)
            .expect("test request should be valid");
        let baseline_result = baseline
            .search(&fixture.scene, fixture.request)
            .expect("test request should be valid");
        match &fixture.oracle {
            PolygonSceneOracle::ExactPathCost { expected_cost, .. } => {
                let path =
                    expect_found_polygon_path(&result, algorithm.name(), fixture.scene_id.as_str());
                let baseline_path = expect_found_polygon_path(
                    &baseline_result,
                    baseline.name(),
                    fixture.scene_id.as_str(),
                );
                assert_polygon_path_valid(
                    &fixture.scene,
                    fixture.request,
                    path.points(),
                    algorithm.name(),
                    fixture.scene_id.as_str(),
                );
                assert_polygon_search_exact_cost(
                    &result,
                    *expected_cost,
                    algorithm.name(),
                    fixture.scene_id.as_str(),
                );
                assert!(
                    (path.cost() - baseline_path.cost()).abs() <= 1e-9,
                    "{} should match {} cost for the {} fixture",
                    algorithm.name(),
                    baseline.name(),
                    fixture.scene_id
                );
            }
            PolygonSceneOracle::NoPath { .. } => {
                assert_polygon_search_no_path(&result, algorithm.name(), fixture.scene_id.as_str());
                assert_polygon_search_no_path(
                    &baseline_result,
                    baseline.name(),
                    fixture.scene_id.as_str(),
                );
            }
        }
    }
}
