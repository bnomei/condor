use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

#[path = "../../../../examples/capture_continuous_shortest_path_map_report.rs"]
#[allow(dead_code)]
mod capture_continuous_shortest_path_map_report;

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
    assert_eq!(generated, checked_in);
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
    assert_eq!(report["pack_id"], "polygon-scene-stress-pack-v0-alpha");
    assert_eq!(
        report["evidence_role"],
        "repeated-fixed-source-stress-capture"
    );
    let scenes = report["scenes"].as_array().expect("scenes array");
    assert_eq!(scenes.len(), 1, "one shared-source multi-goal group");
    let scene = &scenes[0];
    assert_eq!(scene["family"], "repeated-query-static");
    let queries = scene["queries"].as_array().expect("queries");
    assert!(queries.len() >= 4);
    assert!(queries.iter().all(|q| q["result_found"] == true
        && q["exact_result_found"] == true
        && q["path_cost"] == q["exact_path_cost"]));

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
        assert_eq!(generated, checked_in);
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
    manifest_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("workspace crates should be nested two levels below repository root")
        .to_path_buf()
}
