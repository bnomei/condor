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
fn replan_story_pack_has_thesis_and_both_antithesis_families() {
    let pack = load_replan_story_pack().expect("load");
    assert_eq!(pack.pack_id, "replan-story-pack-v0-alpha");
    assert!(pack.traces.len() >= 12);

    let families: std::collections::BTreeSet<_> =
        pack.traces.iter().map(|t| t.family.as_str()).collect();
    assert!(families.contains("replan-local-block"));
    assert!(families.contains("replan-corridor-door"));
    assert!(families.contains("replan-large-rewrite"));
    assert!(families.contains("replan-tiny"));
}

#[test]
fn replan_story_costs_match_and_local_repairs_record_visited() {
    let path = temp("replan-story");
    capture_replan_story_report::capture_report(&path).expect("capture");
    let report: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let traces = report["traces"].as_array().unwrap();

    let mut local_repairs = 0usize;
    for t in traces {
        for step in t["steps"].as_array().unwrap() {
            assert_eq!(
                step["costs_match"], true,
                "{} step {} costs must match restart A*",
                t["trace_id"], step["step_index"]
            );
        }
        if t["family"] == "replan-local-block"
            && t["first_repair_costs_match"].as_bool() == Some(true)
        {
            local_repairs += 1;
            assert!(t["first_repair_replan_visited"].as_u64().is_some());
            assert!(t["first_repair_restart_astar_visited"].as_u64().is_some());
        }
    }
    assert!(local_repairs >= 4, "local-block repairs with cost match");
    // Expansion wins are recorded but not required: LPA*-backed D* Lite is
    // cost-correct after thrash fix, yet may expand more than cold A* on open local blocks.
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
