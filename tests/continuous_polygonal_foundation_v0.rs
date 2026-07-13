#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use condor::polygonal::{PolygonSceneOracle, load_polygon_scene_pack};
use support::{assert_polygon_exact_path_cost, assert_polygon_no_path_proof};

#[test]
fn polygon_scene_pack_loads_expected_starter_foundation() {
    let pack = load_polygon_scene_pack().expect("polygon scene pack should load");

    assert_eq!(pack.pack_id, "polygon-scene-pack-v0-alpha");
    assert_eq!(pack.format_version, 1);
    assert_eq!(pack.scenes.len(), 6);

    let scene_ids = pack
        .scenes
        .iter()
        .map(|fixture| fixture.scene_id.as_str())
        .collect::<BTreeSet<_>>();
    let expected_ids = [
        "starter-straight-line",
        "starter-rectangle-detour",
        "starter-double-rectangle-slalom",
        "starter-top-cap-detour",
        "starter-vertical-separator",
        "starter-horizontal-separator",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    assert_eq!(scene_ids, expected_ids);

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
fn polygon_scene_stress_pack_loads_expected_families() {
    use condor::polygonal::{PolygonScenePackKind, load_polygon_scene_stress_pack};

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
