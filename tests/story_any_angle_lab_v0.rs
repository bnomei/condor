use condor::any_angle::load_any_angle_benchmark_pack;
use condor::{AStar, AnyAnglePathfinder, Anya, Pathfinder, Point, SearchRequest, ThetaStar};
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct AnyAngleReport {
    pack_id: String,
    scenarios: Vec<serde_json::Value>,
}

#[test]
fn any_angle_pack_includes_story_lab_families() {
    let pack = load_any_angle_benchmark_pack().expect("any-angle pack loads");
    assert!(pack.scenarios.len() >= 26);
    let open = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-open")
        .count();
    let walls = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-walls")
        .count();
    assert_eq!(open, 16);
    assert_eq!(walls, 8);
    assert!(pack.scenarios.iter().any(|s| s.width >= 64));

    // Public timing artifact must cover the full fixture (not a lagging toy slice).
    let report_path = "artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json";
    let raw = fs::read_to_string(report_path).expect("seeded any-angle report present");
    let report: AnyAngleReport = serde_json::from_str(&raw).expect("parse any-angle report");
    assert_eq!(report.pack_id, pack.pack_id);
    assert_eq!(
        report.scenarios.len(),
        pack.scenarios.len(),
        "anya report scenario count must match fixture (re-run seed_any_angle_lab_reports)"
    );
}

#[test]
fn any_angle_open_often_shorter_than_four_way_astar_hops() {
    let pack = load_any_angle_benchmark_pack().expect("load");
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-open")
        .collect();
    assert_eq!(open.len(), 16);

    let mut shorter = 0usize;
    for s in &open {
        let anya = Anya.search(&s.grid, s.request);
        let theta = ThetaStar.search(&s.grid, s.request);
        assert!(anya.is_found() && theta.is_found(), "{}", s.scenario_id);
        let anya_cost = anya.stats.path_cost.expect("anya cost");
        let theta_cost = theta.stats.path_cost.expect("theta cost");
        // Convert continuous endpoints to integer grid cells for 4-way A*.
        let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
        let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
        let grid_result = AStar.search(&s.grid, SearchRequest::new(start, goal));
        assert!(grid_result.is_found(), "{}", s.scenario_id);
        let hops = grid_result.stats.path_cost.expect("hops") as f64;
        // Euclidean any-angle should not exceed hop-count path length on unit grid.
        assert!(
            anya_cost <= hops + 1e-6,
            "Anya cost {anya_cost} > hops {hops} on {}",
            s.scenario_id
        );
        assert!((anya_cost - theta_cost).abs() <= 1e-3 || anya_cost <= hops);
        if anya_cost + 1e-6 < hops {
            shorter += 1;
        }
    }
    assert!(
        shorter >= open.len() / 2,
        "any-angle should beat hop-count on diagonal-heavy opens ({shorter}/{})",
        open.len()
    );
}
