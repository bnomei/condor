//! Replan story pack discrimination gates.

#[path = "../examples/capture_replan_story_report.rs"]
#[allow(dead_code)]
mod capture_replan_story_report;

use condor::replanning::load_replan_story_pack;
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn replan_story_pack_has_thesis_and_antithesis_families() {
    let pack = load_replan_story_pack().expect("load");
    assert_eq!(pack.pack_id, "replan-story-pack-v0-alpha");
    assert!(pack.traces.len() >= 12);

    let families: std::collections::BTreeSet<_> =
        pack.traces.iter().map(|t| t.family.as_str()).collect();
    assert!(families.contains("replan-local-block"));
    assert!(families.contains("replan-large-rewrite") || families.contains("replan-tiny"));

    let thesis = pack.traces.iter().filter(|t| t.thesis).count();
    let anti = pack.traces.iter().filter(|t| !t.thesis).count();
    assert!(thesis >= 6, "enough thesis traces");
    assert!(anti >= 2, "anti-thesis traces required");
}

#[test]
fn replan_story_capture_records_restart_baseline_and_families() {
    let path = temp("replan-story");
    capture_replan_story_report::capture_report(&path).expect("capture");
    let report: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let traces = report["traces"].as_array().unwrap();
    assert!(traces.len() >= 12);
    assert!(traces.iter().any(|t| t["thesis"] == true));
    assert!(traces.iter().any(|t| t["thesis"] == false));
    for t in traces {
        assert!(
            t["first_repair_restart_astar_visited"].as_u64().is_some(),
            "repair step restart A* visited required on {}",
            t["trace_id"]
        );
    }
    fs::remove_file(path).ok();
}

#[test]
fn checked_in_replan_story_artifact_exists() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("artifacts/benchmark-reports/replan-story-pack-v0.json");
    assert!(
        path.exists(),
        "run: cargo run --example capture_replan_story_report"
    );
}

fn temp(label: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("condor-{label}-{n}.json"))
}
