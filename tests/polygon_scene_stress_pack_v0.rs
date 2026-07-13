#[path = "support/mod.rs"]
mod support;

use condor::{
    PolygonPathfinder, TopologicalFractureSearch, VisibilityGraph,
    polygonal::{PolygonSceneOracle, load_polygon_scene_stress_pack},
};
use support::{assert_polygon_exact_path_cost, assert_polygon_no_path_proof};

const COST_EPS: f64 = 1e-9;

#[test]
fn stress_pack_vg_and_tfs_match_oracles() {
    let pack = load_polygon_scene_stress_pack().expect("stress pack loads");
    for fixture in &pack.scenes {
        match &fixture.oracle {
            PolygonSceneOracle::ExactPathCost {
                expected_cost,
                witness_path,
            } => {
                assert_polygon_exact_path_cost(
                    &fixture.scene,
                    fixture.request,
                    *expected_cost,
                    witness_path,
                    &fixture.scene_id,
                );
                let vg = VisibilityGraph
                    .search(&fixture.scene, fixture.request)
                    .expect("test request should be valid");
                let tfs = TopologicalFractureSearch
                    .search(&fixture.scene, fixture.request)
                    .expect("test request should be valid");
                assert!(vg.is_found(), "vg missing {}", fixture.scene_id);
                assert!(tfs.is_found(), "tfs missing {}", fixture.scene_id);
                let vg_cost = vg.path().map(|path| path.cost()).expect("vg cost");
                let tfs_cost = tfs.path().map(|path| path.cost()).expect("tfs cost");
                assert!(
                    (vg_cost - *expected_cost).abs() <= COST_EPS,
                    "vg cost {} vs oracle {} on {}",
                    vg_cost,
                    expected_cost,
                    fixture.scene_id
                );
                assert!(
                    (tfs_cost - *expected_cost).abs() <= COST_EPS,
                    "tfs cost {} vs oracle {} on {}",
                    tfs_cost,
                    expected_cost,
                    fixture.scene_id
                );
            }
            PolygonSceneOracle::NoPath { proof } => {
                assert_polygon_no_path_proof(
                    &fixture.scene,
                    fixture.request,
                    *proof,
                    &fixture.scene_id,
                );
                assert!(
                    !VisibilityGraph
                        .search(&fixture.scene, fixture.request)
                        .expect("fixture request should be valid")
                        .is_found()
                );
                assert!(
                    !TopologicalFractureSearch
                        .search(&fixture.scene, fixture.request)
                        .expect("fixture request should be valid")
                        .is_found()
                );
            }
        }
    }
}
