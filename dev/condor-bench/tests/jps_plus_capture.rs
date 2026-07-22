//! JPS+ prepared jumps + discriminating story groups.

#[path = "../examples/capture_jps_plus_report.rs"]
#[allow(dead_code)]
mod capture_jps_plus_report;

use condor_grid::{
    AStar, JpsPlusBuilder, JumpPointSearch, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder,
};
use condor_harness::benchmark_scenario_pack::load_story_grid_lab_pack;
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn jps_plus_costs_match_on_story_open_and_maze() {
    let pack = load_story_grid_lab_pack().unwrap();
    let builder = JpsPlusBuilder::new();
    for map_id in ["open-field-96", "maze-rooms-96x64-p8", "warehouse-96x64-a6"] {
        let scenarios: Vec<_> = pack
            .scenarios
            .iter()
            .filter(|s| s.map_id.as_deref() == Some(map_id))
            .take(8)
            .collect();
        assert!(scenarios.len() >= 8, "{map_id}");
        let prepared = builder.preprocess(&scenarios[0].grid).unwrap();
        for s in scenarios {
            let plus = prepared
                .search(s.request)
                .expect("test request should be valid");
            let jps = JumpPointSearch
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let astar = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert_eq!(
                plus.path().map(|path| path.cost()),
                astar.path().map(|path| path.cost()),
                "{}",
                s.scenario_id
            );
            assert_eq!(
                plus.path().map(|path| path.cost()),
                jps.path().map(|path| path.cost()),
                "{}",
                s.scenario_id
            );
        }
    }
}

#[test]
fn jps_plus_capture_report_costs_match() {
    let path = temp("jps-plus");
    capture_jps_plus_report::capture_report(&path).expect("capture");
    let report: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(report["pack_id"], "jps-plus-story-pack-v0-alpha");
    let maps = report["maps"].as_array().unwrap();
    assert_eq!(maps.len(), 4);
    for m in maps {
        assert_eq!(m["cost_matches_astar"], true, "{}", m["map_id"]);
        assert_eq!(m["cost_matches_online_jps"], true, "{}", m["map_id"]);
    }
    let roles: Vec<_> = maps.iter().map(|m| m["role"].as_str().unwrap()).collect();
    assert!(roles.contains(&"anti-thesis"));
    assert!(roles.iter().any(|r| *r == "cost-match" || *r == "thesis"));
    fs::remove_file(path).ok();
}

#[test]
fn checked_in_jps_plus_artifact_exists() {
    let path = repository_root().join("artifacts/benchmark-reports/jps-plus-story-v0.json");
    assert!(path.exists(), "run capture_jps_plus_report");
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
