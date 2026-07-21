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
    assert!(families.contains("replan-local-onpath") || families.contains("replan-corridor-door"));
    assert!(families.contains("replan-large-rewrite"));
    assert!(families.contains("replan-tiny"));
}

#[test]
fn replan_story_costs_match_and_offpath_local_wins_half() {
    let path = temp("replan-story");
    capture_replan_story_report::capture_report(&path).expect("capture");
    let report: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let traces = report["traces"].as_array().unwrap();

    let mut offpath = 0usize;
    let mut offpath_wins = 0usize;
    for t in traces {
        for step in t["steps"].as_array().unwrap() {
            assert_eq!(
                step["costs_match"], true,
                "{} step {} costs must match restart A*",
                t["trace_id"], step["step_index"]
            );
        }
        if t["family"] != "replan-local-block" {
            continue;
        }
        if t["first_repair_costs_match"].as_bool() != Some(true) {
            continue;
        }
        offpath += 1;
        if t["first_repair_replan_wins"].as_bool() == Some(true) {
            offpath_wins += 1;
        }
    }
    assert!(offpath >= 4, "off-path local-block repairs required");
    let frac = offpath_wins as f64 / offpath as f64;
    assert!(
        frac + f64::EPSILON >= 0.5,
        "off-path local updates should expand ≤50% of restart A* on ≥50% of traces (wins={offpath_wins}/{offpath})"
    );
    fs::remove_file(path).ok();
}

#[test]
fn checked_in_replan_story_artifact_exists() {
    let path = repository_root().join("artifacts/benchmark-reports/replan-story-pack-v0.json");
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
