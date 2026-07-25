//! Flow-field **capture**: foundation builder smoke and story-pack amortization.
//!
//! Exercises multi-agent same-goal flow-field thesis/anti-thesis packs and the
//! capture-report example path. Scorecard coverage rows cite this lane; harness
//! owns the embedded story TOML.

#[path = "../examples/capture_flow_field_report.rs"]
#[allow(dead_code)]
mod capture_flow_field_report;

use condor_grid::{FlowDirection, FlowFieldBuilder, Grid, Point};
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
fn prepared_flow_field_answers_a_direct_query() {
    let grid = Grid::new(3, 1).expect("small grid is valid");
    let field = FlowFieldBuilder::new()
        .preprocess(&grid, Point::new(2, 0))
        .expect("open goal is valid");

    assert_eq!(field.integration_at(Point::new(0, 0)), Some(2));
    assert_eq!(field.direction_at(Point::new(0, 0)), FlowDirection::Right);
}

fn temp_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("condor-{label}-{nanos}.json"))
}
