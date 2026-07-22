//! Flow-field foundation + story pack gates.

#[path = "../examples/capture_flow_field_report.rs"]
#[allow(dead_code)]
mod capture_flow_field_report;

use condor_harness::flow_field::load_flow_field_story_pack;
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn flow_field_story_pack_loads_with_thesis_and_antithesis() {
    let pack = load_flow_field_story_pack().expect("flow pack loads");
    assert_eq!(pack.pack_id, "flow-field-story-pack-v0-alpha");
    assert!(pack.scenarios.len() >= 12);

    let families: std::collections::BTreeSet<_> =
        pack.scenarios.iter().map(|s| s.family.as_str()).collect();
    assert!(families.contains("flow-open"));
    assert!(families.contains("flow-warehouse"));
    assert!(families.contains("flow-rooms"));

    assert!(
        pack.scenarios
            .iter()
            .any(|s| !s.thesis && s.agent_starts.len() == 1),
        "N=1 anti-thesis rows required"
    );
    assert!(
        pack.scenarios
            .iter()
            .any(|s| s.thesis && s.agent_starts.len() >= 10),
        "thesis multi-agent rows required"
    );
}

#[test]
fn flow_field_capture_writes_amortization_rows() {
    let path = temp_path("flow-capture");
    capture_flow_field_report::capture_report(&path).expect("capture");
    let report: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(report["algorithm"], "flow-field");
    let scenarios = report["scenarios"].as_array().unwrap();
    assert_eq!(
        scenarios.len(),
        load_flow_field_story_pack().unwrap().scenarios.len()
    );
    for s in scenarios {
        assert!(s["all_flow_paths_found"].as_bool().unwrap());
        assert!(s["all_astar_paths_found"].as_bool().unwrap());
        assert!(
            s["all_path_costs_match"].as_bool().unwrap(),
            "uniform flow path costs must match A* on {}",
            s["scenario_id"]
        );
        assert!(s["agent_count"].as_u64().unwrap() >= 1);
    }
    fs::remove_file(path).ok();
}

#[test]
fn checked_in_flow_field_artifact_exists() {
    let path = repository_root().join("artifacts/benchmark-reports/flow-field-story-v0.json");
    assert!(
        path.exists(),
        "run: cargo run --example capture_flow_field_report"
    );
}

fn temp_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("condor-{label}-{nanos}.json"))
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
