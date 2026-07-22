use std::collections::BTreeSet;

use condor::{
    PolygonPathfinder, TopologicalFractureSearch, VisibilityGraph,
    polygonal::{PolygonSceneOracle, PolygonScenePackKind, load_polygon_scene_stress_pack},
};

use super::support::{assert_polygon_exact_path_cost, assert_polygon_no_path_proof};

const COST_EPS: f64 = 1e-9;

#[test]
fn polygon_scene_stress_pack_loads_expected_families() {
    let pack = load_polygon_scene_stress_pack().expect("stress pack should load");
    assert_eq!(pack.pack_id, PolygonScenePackKind::Stress.pack_id());
    assert_eq!(pack.format_version, 1);
    assert_eq!(pack.scenes.len(), 17);

    let families = pack
        .scenes
        .iter()
        .map(|fixture| fixture.family.as_str())
        .collect::<BTreeSet<_>>();
    let expected_families = [
        "macro-boulder-open",
        "u-trap-arena",
        "pillar-forest",
        "poly-slalom",
        "repeated-query-static",
        "stress-no-path",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    assert_eq!(families, expected_families);

    for fixture in &pack.scenes {
        match &fixture.oracle {
            PolygonSceneOracle::ExactPathCost {
                expected_cost,
                witness_path,
            } => assert_polygon_exact_path_cost(
                &fixture.scene,
                fixture.request,
                *expected_cost,
                witness_path,
                fixture.scene_id.as_str(),
            ),
            PolygonSceneOracle::NoPath { proof } => assert_polygon_no_path_proof(
                &fixture.scene,
                fixture.request,
                *proof,
                fixture.scene_id.as_str(),
            ),
        }
    }
}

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
                assert!((vg_cost - *expected_cost).abs() <= COST_EPS);
                assert!((tfs_cost - *expected_cost).abs() <= COST_EPS);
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
