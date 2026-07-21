//! Any-angle story lab gates (corpus S2).

#[path = "support/mod.rs"]
mod support;

use condor::any_angle::load_any_angle_benchmark_pack;
use condor::{AStar, AnyAnglePathfinder, Anya, Pathfinder, Point, SearchRequest, ThetaStar};
use serde::Deserialize;
use std::{fs, path::PathBuf};
use support::story_gate::{MIN_RELATIVE, assert_fraction_gate};

#[derive(Debug, Deserialize)]
struct AnyAngleReport {
    pack_id: String,
    scenarios: Vec<serde_json::Value>,
}

fn assert_report_matches_fixture(
    report_path: &std::path::Path,
    pack_id: &str,
    scenario_count: usize,
) {
    let raw = fs::read_to_string(report_path).unwrap_or_else(|e| {
        panic!(
            "seeded any-angle report missing at {}: {e}",
            report_path.display()
        )
    });
    let report: AnyAngleReport = serde_json::from_str(&raw)
        .unwrap_or_else(|e| panic!("parse any-angle report {}: {e}", report_path.display()));
    assert_eq!(
        report.pack_id,
        pack_id,
        "pack_id mismatch in {}",
        report_path.display()
    );
    assert_eq!(
        report.scenarios.len(),
        scenario_count,
        "{} scenario count must match fixture (re-run seed_any_angle_lab_reports)",
        report_path.display()
    );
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

    // Public timing artifacts must cover the full fixture (not a lagging toy slice).
    assert_report_matches_fixture(
        &repository_root()
            .join("artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json"),
        &pack.pack_id,
        pack.scenarios.len(),
    );
    assert_report_matches_fixture(
        &repository_root()
            .join("artifacts/benchmark-reports/theta-star-any-angle-benchmark-pack-v0-alpha.json"),
        &pack.pack_id,
        pack.scenarios.len(),
    );
}

#[test]
fn any_angle_open_relative_shorter_than_four_way_astar() {
    let pack = load_any_angle_benchmark_pack().expect("load");
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-open")
        .collect();
    assert_eq!(open.len(), 16);

    for s in &open {
        let anya = Anya
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        let theta = ThetaStar
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        assert!(anya.is_found() && theta.is_found(), "{}", s.scenario_id);
        let anya_cost = anya.path().map(|path| path.cost()).expect("anya cost");
        let theta_cost = theta.path().map(|path| path.cost()).expect("theta cost");
        let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
        let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
        let grid_result = AStar
            .search(&s.grid, SearchRequest::new(start, goal))
            .expect("test request should be valid");
        assert!(grid_result.is_found(), "{}", s.scenario_id);
        let hops = grid_result.path().map(|path| path.cost()).expect("hops") as f64;
        assert!(
            anya_cost <= hops + 1e-6,
            "Anya cost {anya_cost} > hops {hops} on {}",
            s.scenario_id
        );
        assert!(
            (anya_cost - theta_cost).abs() <= 1e-3,
            "Anya vs Theta* cost mismatch on {}: {anya_cost} vs {theta_cost}",
            s.scenario_id
        );
    }

    assert_fraction_gate(
        "story-any-angle-open",
        &open,
        |s| {
            let anya = Anya
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let anya_cost = anya.path().map(|path| path.cost()).expect("anya");
            let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
            let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
            let hops = AStar
                .search(&s.grid, SearchRequest::new(start, goal))
                .expect("test request should be valid")
                .path()
                .map(|path| path.cost())
                .expect("hops") as f64;
            hops > 0.0 && (hops - anya_cost) / hops >= MIN_RELATIVE
        },
        "Anya path cost ≤ hops and ≥15% shorter than hop-count on ≥50% of open queries",
    );
}

#[test]
fn any_angle_walls_structure_and_relative_shorter_than_hops() {
    let pack = load_any_angle_benchmark_pack().expect("load");
    let walls: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-walls")
        .collect();
    assert_eq!(walls.len(), 8);
    assert!(walls.iter().any(|s| {
        (0..s.height)
            .flat_map(|y| (0..s.width).map(move |x| (x, y)))
            .any(|(x, y)| !s.grid.is_walkable(Point::new(x, y)))
    }));

    for s in &walls {
        let anya = Anya
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        let theta = ThetaStar
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        assert!(anya.is_found() && theta.is_found(), "{}", s.scenario_id);
        let anya_cost = anya.path().map(|path| path.cost()).expect("anya");
        let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
        let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
        let grid_result = AStar
            .search(&s.grid, SearchRequest::new(start, goal))
            .expect("test request should be valid");
        assert!(grid_result.is_found(), "{}", s.scenario_id);
        let hops = grid_result.path().map(|path| path.cost()).expect("hops") as f64;
        assert!(
            anya_cost <= hops + 1e-6,
            "Anya cost {anya_cost} > hops {hops} on wall scenario {}",
            s.scenario_id
        );
    }

    assert_fraction_gate(
        "story-any-angle-walls",
        &walls,
        |s| {
            let anya = Anya
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let anya_cost = anya.path().map(|path| path.cost()).expect("anya");
            let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
            let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
            let hops = AStar
                .search(&s.grid, SearchRequest::new(start, goal))
                .expect("test request should be valid")
                .path()
                .map(|path| path.cost())
                .expect("hops") as f64;
            hops > 0.0 && (hops - anya_cost) / hops >= MIN_RELATIVE
        },
        "Anya path cost ≥15% shorter than hop-count on ≥50% of wall queries",
    );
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
