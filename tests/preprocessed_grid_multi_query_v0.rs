//! Story-lab multi-query prepared-grid amortization capture.

#[path = "../examples/capture_preprocessed_grid_multi_query_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_multi_query_report;

use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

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
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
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

fn temp_output_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("prep-multi-query-{unique}.json"))
}
