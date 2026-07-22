//! Story-lab multi-query prepared-grid amortization capture.

use condor_grid::{
    Grid, Point, PreparedGridSearch, PreprocessedGridBuilder, SearchRequest,
    StaticPreparedGridBuilder,
};

#[test]
fn prepared_grid_answers_a_direct_query() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let prepared = StaticPreparedGridBuilder::new()
        .preprocess(&grid)
        .expect("static preparation cannot fail for an open grid");
    let result = prepared
        .search(SearchRequest::new(Point::new(0, 0), Point::new(2, 2)))
        .expect("open endpoints are valid");

    assert!(result.is_found());
    assert_eq!(result.path().map(|path| path.cost()), Some(4));
}

#[path = "../examples/capture_preprocessed_grid_multi_query_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_multi_query_report;
#[path = "../examples/capture_preprocessed_grid_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_report;

use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn single_query_capture_matches_checked_in_report_after_normalizing_runtime_fields() {
    let output_path = temp_output_path_named("preprocessed-grid-report");
    capture_preprocessed_grid_report::capture_report(&output_path)
        .expect("preprocessed grid report capture should succeed");

    let generated_raw = fs::read_to_string(&output_path).expect("generated report should read");
    let checked_in_raw = fs::read_to_string(
        repository_root()
            .join("artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json"),
    )
    .expect("checked-in prepared-grid report should read");

    let mut generated: Value = serde_json::from_str(&generated_raw).expect("generated JSON");
    let mut checked_in: Value = serde_json::from_str(&checked_in_raw).expect("checked-in JSON");
    normalize_single_query_report(&mut generated);
    normalize_single_query_report(&mut checked_in);
    assert_eq!(
        generated, checked_in,
        "single-query capture must match its artifact"
    );

    fs::remove_file(output_path).expect("temporary report should be removable");
}

fn normalize_single_query_report(report: &mut Value) {
    report["captured_at_epoch_seconds"] = Value::from(0);
    for scenario in report["scenarios"]
        .as_array_mut()
        .expect("report scenarios should be an array")
    {
        scenario["build_timing_ns"] = Value::from(0);
        scenario["query_timing_ns"] = Value::from(0);
    }
}

#[test]
fn story_prep_multi_query_capture_covers_six_maps_and_pass_through_costs() {
    let output_path = temp_output_path();
    capture_preprocessed_grid_multi_query_report::capture_report(&output_path)
        .expect("multi-query prep capture should succeed");

    let raw = fs::read_to_string(&output_path).expect("report readable");
    let report: Value = serde_json::from_str(&raw).expect("parse report");
    assert_eq!(report["pack_id"], "story-grid-lab-pack-v0-alpha");
    assert_eq!(
        report["evidence_role"],
        "story-lab-multi-query-amortization"
    );

    let maps = report["maps"].as_array().expect("maps");
    assert_eq!(maps.len(), 6, "six multi-query lab map_ids");
    for map in maps {
        assert!(
            map["query_count"].as_u64().unwrap() >= 2,
            "map {} should be multi-query",
            map["map_id"]
        );
        let lanes = map["lanes"].as_array().expect("lanes");
        assert_eq!(lanes.len(), 3, "static + hpa + subgoal");
        let pass = lanes
            .iter()
            .find(|lane| lane["evidence_lane"] == "pass-through-static-baseline")
            .expect("pass-through lane");
        assert_eq!(
            pass["cost_matches_online_astar"], true,
            "static prepared baseline must match A* costs on {}",
            map["map_id"]
        );
        let subgoal = lanes
            .iter()
            .find(|lane| lane["evidence_lane"] == "subgoal-graph-foundation")
            .expect("subgoal lane");
        assert_eq!(
            subgoal["cost_matches_online_astar"], true,
            "subgoal foundation must match A* costs on {}",
            map["map_id"]
        );
        let hpa = lanes
            .iter()
            .find(|lane| lane["evidence_lane"] == "hpa-star-consumer")
            .expect("hpa lane");
        assert_eq!(
            hpa["cost_matches_online_astar"], true,
            "HPA* must match A* costs on {} after entrance densification",
            map["map_id"]
        );
    }

    fs::remove_file(output_path).expect("temp removable");
}

#[test]
fn checked_in_story_prep_multi_query_artifact_exists_and_lists_warehouse() {
    let path = repository_root()
        .join("artifacts/benchmark-reports/static-prepared-grid-story-multi-query-v0.json");
    let raw = fs::read_to_string(&path).expect("checked-in multi-query prep report");
    let report: Value = serde_json::from_str(&raw).expect("parse");
    let maps = report["maps"].as_array().expect("maps");
    assert!(
        maps.iter()
            .any(|map| map["family"] == "story-warehouse" && map["query_count"] == 24),
        "warehouse multi-query map should be present"
    );
}

#[test]
fn story_prep_multi_query_stress_open_field_and_warehouse_scale_capture() {
    let output_path = temp_output_path();
    capture_preprocessed_grid_multi_query_report::capture_report_with_options(true, &output_path)
        .expect("stress multi-query prep capture should succeed");

    let raw = fs::read_to_string(&output_path).expect("readable");
    let report: Value = serde_json::from_str(&raw).expect("parse");
    assert_eq!(
        report["evidence_role"],
        "story-stress-multi-query-amortization"
    );
    let maps = report["maps"].as_array().expect("maps");
    assert_eq!(maps.len(), 2, "open-field-128 stress + warehouse-128 scale");

    let open = maps
        .iter()
        .find(|m| m["map_id"] == "open-field-128")
        .expect("open-field-128");
    assert_eq!(open["family"], "story-open-field-stress");
    assert!(
        open["query_count"].as_u64().unwrap() >= 32,
        "stress open-field-128 should have ≥32 multi-query samples"
    );

    let warehouse = maps
        .iter()
        .find(|m| m["map_id"] == "warehouse-128x96-a8")
        .expect("warehouse scale map");
    assert_eq!(warehouse["family"], "story-warehouse-stress");
    assert!(
        warehouse["query_count"].as_u64().unwrap() >= 64,
        "warehouse prep-scale should have ≥64 multi-query samples"
    );

    for map in maps {
        for lane in map["lanes"].as_array().expect("lanes") {
            assert_eq!(
                lane["cost_matches_online_astar"], true,
                "{} on {} costs must match A*",
                lane["evidence_lane"], map["map_id"]
            );
        }
    }

    let checked = repository_root()
        .join("artifacts/benchmark-reports/static-prepared-grid-story-multi-query-stress-v0.json");
    assert!(
        checked.exists(),
        "checked-in stress multi-query prep artifact missing (re-run capture -- stress)"
    );
    let checked_raw = fs::read_to_string(&checked).expect("checked-in stress report");
    let checked_report: Value = serde_json::from_str(&checked_raw).expect("parse checked-in");
    let checked_maps = checked_report["maps"].as_array().expect("maps");
    assert!(
        checked_maps
            .iter()
            .any(|m| m["map_id"] == "warehouse-128x96-a8" && m["query_count"] == 64),
        "checked-in stress multi-query artifact must include warehouse-128×96 × 64"
    );

    fs::remove_file(output_path).expect("temp removable");
}

#[test]
fn prep_grid_scale_pack_loads_warehouse_64_queries() {
    let pack = condor_bench::grid_preprocessing_pack::load_prep_grid_scale_pack()
        .expect("prep grid scale pack should load");
    assert_eq!(pack.pack_id, "prep-grid-scale-pack-v0-alpha");
    assert_eq!(pack.scenarios.len(), 64);
    assert!(
        pack.scenarios
            .iter()
            .all(|s| s.family == "story-warehouse-stress"
                && s.map_id.as_deref() == Some("warehouse-128x96-a8")
                && s.width == 128
                && s.height == 96)
    );
}

fn temp_output_path() -> PathBuf {
    temp_output_path_named("prep-multi-query")
}

fn temp_output_path_named(prefix: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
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
