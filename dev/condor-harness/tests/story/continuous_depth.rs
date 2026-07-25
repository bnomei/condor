//! Continuous story-depth gates on the polygonal stress pack (VG vs TFS costs).

use condor_geometry::{
    continuous::PolygonPathfinder, topological_fracture_search::TopologicalFractureSearch,
    visibility_graph::VisibilityGraph,
};
use condor_harness::polygonal::{PolygonSceneOracle, load_polygon_scene_stress_pack};

#[test]
fn continuous_stress_depth_vg_and_tfs_cost_match() {
    let pack = load_polygon_scene_stress_pack().expect("stress pack");
    assert!(pack.scenes.len() >= 17);
    for fixture in &pack.scenes {
        if matches!(fixture.oracle, PolygonSceneOracle::NoPath { .. }) {
            continue;
        }
        let vg = VisibilityGraph
            .search(&fixture.scene, fixture.request)
            .expect("test request should be valid");
        let tfs = TopologicalFractureSearch
            .search(&fixture.scene, fixture.request)
            .expect("test request should be valid");
        assert!(vg.is_found() && tfs.is_found(), "{}", fixture.scene_id);
        let vc = vg.path().map(|path| path.cost()).expect("vg");
        let tc = tfs.path().map(|path| path.cost()).expect("tfs");
        assert!(
            (vc - tc).abs() <= 1e-9,
            "cost mismatch on {} vg={vc} tfs={tc}",
            fixture.scene_id
        );
    }
}

#[test]
fn continuous_pillar_forest_is_anti_thesis_family() {
    let pack = load_polygon_scene_stress_pack().expect("stress pack");
    let pillars: Vec<_> = pack
        .scenes
        .iter()
        .filter(|s| s.family == "pillar-forest")
        .collect();
    assert!(
        pillars.len() >= 4,
        "S3 expects denser pillar-forest coverage, got {}",
        pillars.len()
    );
    // On denser forests VG graph nodes grow; TFS fracture visits stay low on these maps.
    // Candid: anti-thesis is about vertex density / construction cost story, not always
    // higher TFS visited_nodes (inspect may still be small).
    let dense = pillars
        .iter()
        .find(|s| s.scene_id.contains("dense-v3"))
        .expect("dense-v3 scene");
    assert!(dense.scene.obstacles.len() >= 10);
}

#[test]
fn continuous_macro_and_slalom_families_present() {
    let pack = load_polygon_scene_stress_pack().expect("stress pack");
    assert!(
        pack.scenes
            .iter()
            .any(|s| s.scene_id == "macro-boulder-triple")
    );
    assert!(pack.scenes.iter().any(|s| s.family == "poly-slalom"));
    assert!(
        pack.scenes
            .iter()
            .filter(|s| s.family == "repeated-query-static")
            .count()
            >= 4
    );
}
