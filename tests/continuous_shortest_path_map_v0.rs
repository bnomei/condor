#[path = "support/mod.rs"]
mod support;

use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use condor::polygonal::{PolygonSceneOracle, load_polygon_scene_pack};
use condor::{
    ContinuousShortestPathMap, Point2, Polygon, PolygonPathfinder, PolygonScene,
    PolygonSearchRequest, PolygonShortestPathMap, PolygonShortestPathMapBuilder, VisibilityGraph,
    WorldBounds,
};
use serde_json::Value;
use support::{
    assert_polygon_path_valid, assert_polygon_search_exact_cost, assert_polygon_search_no_path,
    expect_found_polygon_path,
};

#[path = "../examples/capture_continuous_shortest_path_map_report.rs"]
#[allow(dead_code)]
mod capture_continuous_shortest_path_map_report;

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
        let result = map.query(goal).expect("test request should be valid");
        let baseline_result = baseline
            .search(&scene, request)
            .expect("test request should be valid");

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

#[test]
fn continuous_shortest_path_map_capture_report_matches_checked_in_artifact_after_normalizing_runtime_fields()
 {
    let output_path = temp_output_path("continuous-shortest-path-map-report");
    capture_continuous_shortest_path_map_report::capture_report(&output_path)
        .expect("continuous shortest-path map report capture should succeed");

    let generated_raw =
        fs::read_to_string(&output_path).expect("generated report should be readable");
    let checked_in_raw = fs::read_to_string(repository_root().join(
        "artifacts/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json",
    ))
    .expect("checked-in continuous shortest-path map report should be readable");

    let mut generated: Value =
        serde_json::from_str(&generated_raw).expect("generated report should parse as JSON");
    let mut checked_in: Value =
        serde_json::from_str(&checked_in_raw).expect("checked-in report should parse as JSON");

    normalize_continuous_shortest_path_map_report(&mut generated);
    normalize_continuous_shortest_path_map_report(&mut checked_in);

    assert_eq!(
        generated, checked_in,
        "capture_continuous_shortest_path_map_report should match the checked-in artifact"
    );

    fs::remove_file(output_path).expect("temporary report should be removable");
}

#[test]
fn continuous_shortest_path_map_stress_repeated_query_capture_has_multi_goal_group() {
    let output_path = temp_output_path("continuous-shortest-path-map-stress");
    capture_continuous_shortest_path_map_report::capture_report_for(
        capture_continuous_shortest_path_map_report::PackSelection::Stress,
        &output_path,
    )
    .expect("stress SPM capture should succeed");

    let raw = fs::read_to_string(&output_path).expect("stress report readable");
    let report: Value = serde_json::from_str(&raw).expect("stress report parses");
    assert_eq!(
        report["pack_id"], "polygon-scene-stress-pack-v0-alpha",
        "stress pack id"
    );
    assert_eq!(
        report["evidence_role"],
        "repeated-fixed-source-stress-capture"
    );
    let scenes = report["scenes"].as_array().expect("scenes array");
    assert_eq!(scenes.len(), 1, "one shared-source multi-goal group");
    let scene = &scenes[0];
    assert_eq!(scene["family"], "repeated-query-static");
    let queries = scene["queries"].as_array().expect("queries");
    assert!(
        queries.len() >= 4,
        "stress group should include ≥4 goals, got {}",
        queries.len()
    );
    assert!(
        queries.iter().all(|q| q["result_found"] == true
            && q["exact_result_found"] == true
            && q["path_cost"] == q["exact_path_cost"]),
        "SPM costs must match VisibilityGraph on all stress goals"
    );

    // Checked-in stress artifact should stay in sync when normalized.
    let checked_in_path = repository_root().join(
        "artifacts/benchmark-reports/continuous-shortest-path-map-polygon-scene-stress-pack-v0-alpha.json",
    );
    if checked_in_path.exists() {
        let mut generated: Value = serde_json::from_str(&raw).expect("gen");
        let mut checked_in: Value =
            serde_json::from_str(&fs::read_to_string(&checked_in_path).expect("checked-in stress"))
                .expect("parse checked-in stress");
        normalize_continuous_shortest_path_map_report(&mut generated);
        normalize_continuous_shortest_path_map_report(&mut checked_in);
        assert_eq!(
            generated, checked_in,
            "stress SPM capture should match checked-in artifact (re-run capture -- stress)"
        );
    }

    fs::remove_file(output_path).expect("temp removable");
}

fn normalize_continuous_shortest_path_map_report(report: &mut Value) {
    report["captured_at_epoch_seconds"] = Value::from(0);

    for scene in report["scenes"]
        .as_array_mut()
        .expect("report scenes should be an array")
    {
        scene["preprocess_timing_ns"] = Value::from(0);

        for query in scene["queries"]
            .as_array_mut()
            .expect("scene queries should be an array")
        {
            query["query_timing_ns"] = Value::from(0);
        }
    }
}

fn temp_output_path(prefix: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!("{prefix}-{unique}.json"))
}

fn repository_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest_dir.join("artifacts").exists() {
        manifest_dir
    } else {
        manifest_dir
            .parent()
            .and_then(std::path::Path::parent)
            .expect("workspace crates should be nested two levels below repository root")
            .to_path_buf()
    }
}
