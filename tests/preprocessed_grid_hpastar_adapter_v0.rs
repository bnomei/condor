use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use condor::benchmark_scenario_pack::load_story_grid_lab_pack;
use condor::{AStar, HPAStarBuilder, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder};
use serde_json::Value;

#[path = "../examples/capture_preprocessed_grid_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_report;

#[test]
fn hpa_star_matches_astar_path_costs_on_story_grid_lab_maps() {
    // Regression: sparse long-opening entrances produced multi-hop suboptimality
    // on warehouse/rooms. Cluster size 8 matches the multi-query capture default.
    let pack = load_story_grid_lab_pack().expect("story grid lab pack loads");
    let builder = HPAStarBuilder::new(8).expect("cluster size is positive");

    let families = [
        "story-open-field",
        "story-rooms-doors",
        "story-warehouse",
        "story-comb-traps",
        "story-choke",
        "story-maze",
    ];
    for family in families {
        let scenarios: Vec<_> = pack
            .scenarios
            .iter()
            .filter(|s| s.family == family)
            .collect();
        assert!(
            !scenarios.is_empty(),
            "expected scenarios for family {family}"
        );
        let prepared =
            <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &scenarios[0].grid)
                .expect("hpa preprocess");
        for scenario in scenarios {
            let online = AStar
                .search(&scenario.grid, scenario.request)
                .expect("test request should be valid");
            let hpa = PreparedGridSearch::search(&prepared, scenario.request)
                .expect("fixture request should be valid");
            assert!(
                online.is_found() && hpa.is_found(),
                "{} should be found by both solvers",
                scenario.scenario_id
            );
            assert_eq!(
                online.path().map(|path| path.cost()),
                hpa.path().map(|path| path.cost()),
                "HPA* path cost must match A* on {} (cluster_size=8)",
                scenario.scenario_id
            );
        }
    }
}

#[test]
fn preprocessed_grid_capture_report_matches_checked_in_artifact_after_normalizing_runtime_fields() {
    let output_path = temp_output_path("preprocessed-grid-report");
    capture_preprocessed_grid_report::capture_report(&output_path)
        .expect("preprocessed grid report capture should succeed");

    let generated_raw =
        fs::read_to_string(&output_path).expect("generated report should be readable");
    let checked_in_raw = fs::read_to_string(
        repository_root()
            .join("artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json"),
    )
    .expect("checked-in prepared-grid report should be readable");

    let mut generated: Value =
        serde_json::from_str(&generated_raw).expect("generated report should parse as JSON");
    let mut checked_in: Value =
        serde_json::from_str(&checked_in_raw).expect("checked-in report should parse as JSON");

    normalize_preprocessed_grid_report(&mut generated);
    normalize_preprocessed_grid_report(&mut checked_in);

    assert_eq!(
        generated, checked_in,
        "capture_preprocessed_grid_report should match the checked-in artifact"
    );

    fs::remove_file(output_path).expect("temporary report should be removable");
}

fn normalize_preprocessed_grid_report(report: &mut Value) {
    report["captured_at_epoch_seconds"] = Value::from(0);

    for scenario in report["scenarios"]
        .as_array_mut()
        .expect("report scenarios should be an array")
    {
        scenario["build_timing_ns"] = Value::from(0);
        scenario["query_timing_ns"] = Value::from(0);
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
