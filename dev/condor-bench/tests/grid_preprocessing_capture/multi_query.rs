//! Checks the single-query report and per-map cost parity with online A* for
//! static, HPA*, and subgoal graph searches on the lab and stress packs.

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

#[path = "../../examples/capture_preprocessed_grid_multi_query_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_multi_query_report;
#[path = "../../examples/capture_preprocessed_grid_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_report;

use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn single_query_capture_is_self_describing() {
    let output_path = temp_output_path_named("preprocessed-grid-report");
    capture_preprocessed_grid_report::capture_report(&output_path)
        .expect("preprocessed grid report capture should succeed");

    let generated_raw = fs::read_to_string(&output_path).expect("generated report should read");
    let mut generated: Value = serde_json::from_str(&generated_raw).expect("generated JSON");
    normalize_single_query_report(&mut generated);
    assert_eq!(generated["algorithm"], "static-prepared-grid");
    assert!(
        generated["scenarios"]
            .as_array()
            .is_some_and(|scenarios| !scenarios.is_empty())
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
