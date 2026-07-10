//! Story grid lab pack gates (corpus S1).
//!
//! Discrimination contract: ≥50% of multi-query scenarios show ≥15% relative
//! difference on the primary metric, or the family thesis is structural /
//! cost-correctness only (see `docs/story-family-contract.md`).

mod support;

use condor::benchmark_scenario_pack::{ScenarioPackKind, load_story_grid_lab_pack};
use condor::{AStar, Bfs, Pathfinder, RectangularSymmetryReduction};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use support::story_gate::{
    MIN_FRACTION, MIN_RELATIVE, assert_fraction_gate, count_blocked, median_f64,
    primary_expands_less,
};

#[derive(Debug, Deserialize)]
struct StoryGridReport {
    pack_id: String,
    scenarios: Vec<StoryGridReportScenario>,
}

#[derive(Debug, Deserialize)]
struct StoryGridReportScenario {
    family: String,
}

#[test]
fn story_grid_lab_pack_loads_six_families() {
    let pack = load_story_grid_lab_pack().expect("story lab pack should load");
    assert_eq!(pack.pack_id, "story-grid-lab-pack-v0-alpha");
    // 120 lab + 32 stress-nightly open-field-128
    assert_eq!(pack.scenarios.len(), 152);

    let mut by_family: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &pack.scenarios {
        *by_family.entry(s.family.as_str()).or_default() += 1;
        assert!(s.map_id.is_some(), "map_id required on {}", s.scenario_id);
        assert!(s.difficulty_bucket.is_some(), "bucket on {}", s.scenario_id);
    }
    assert_eq!(by_family.get("story-open-field"), Some(&24));
    assert_eq!(by_family.get("story-rooms-doors"), Some(&24));
    assert_eq!(by_family.get("story-warehouse"), Some(&24));
    assert_eq!(by_family.get("story-comb-traps"), Some(&16));
    assert_eq!(by_family.get("story-choke"), Some(&16));
    assert_eq!(by_family.get("story-maze"), Some(&16));
    assert_eq!(by_family.get("story-open-field-stress"), Some(&32));
    assert_eq!(
        ScenarioPackKind::StoryGridLab
            .load()
            .unwrap()
            .scenarios
            .len(),
        152
    );

    // Public seed report must match fixture length (includes stress-nightly slice).
    let report_path = "artifacts/benchmark-reports/astar-story-grid-lab-pack-v0-alpha.json";
    let raw = fs::read_to_string(report_path).expect("seeded story-grid report present");
    let report: StoryGridReport = serde_json::from_str(&raw).expect("parse story-grid report");
    assert_eq!(report.pack_id, pack.pack_id);
    assert_eq!(
        report.scenarios.len(),
        pack.scenarios.len(),
        "story-grid report scenario count must match fixture (re-run seed_story_lab_reports)"
    );
    assert!(
        report
            .scenarios
            .iter()
            .any(|s| s.family == "story-open-field-stress"),
        "story-grid report must include story-open-field-stress after G4"
    );
}

/// Stress-nightly open-field 128×128 gate.
///
/// Default CI skips this test. Enable with:
/// `CONDOR_STORY_STRESS=1 cargo test --test story_grid_lab_pack_v0 -- --ignored`
#[test]
#[ignore = "set CONDOR_STORY_STRESS=1 for stress-nightly story scenarios"]
fn story_stress_open_field_128_astar_vs_bfs() {
    assert_eq!(
        std::env::var("CONDOR_STORY_STRESS").ok().as_deref(),
        Some("1"),
        "run with CONDOR_STORY_STRESS=1"
    );
    let pack = load_story_grid_lab_pack().expect("load");
    let stress: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-open-field-stress")
        .collect();
    assert_eq!(stress.len(), 32);
    assert!(stress.iter().all(|s| s.width == 128 && s.height == 128));
    assert!(
        stress
            .iter()
            .all(|s| s.map_id.as_deref() == Some("open-field-128"))
    );

    assert_fraction_gate(
        "story-open-field-stress",
        &stress,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let b = Bfs
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert!(a.is_found() && b.is_found(), "{}", s.scenario_id);
            assert_eq!(
                a.path().map(|path| path.cost()),
                b.path().map(|path| path.cost()),
                "{}",
                s.scenario_id
            );
            primary_expands_less(a.stats().visited_nodes, b.stats().visited_nodes)
        },
        "A* expands ≥15% less than BFS on ≥50% of stress open-field queries",
    );
}

#[test]
fn story_open_field_astar_expands_less_than_bfs() {
    // Candid: on Condor's 4-way open-field lab, JPS does not reliably beat A* by
    // ≥15% expansions; A* vs BFS is the informative primary pair.
    let pack = load_story_grid_lab_pack().expect("load");
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-open-field")
        .collect();
    assert_eq!(open.len(), 24);

    assert_fraction_gate(
        "story-open-field",
        &open,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let b = Bfs
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert!(a.is_found() && b.is_found(), "{}", s.scenario_id);
            assert_eq!(
                a.path().map(|path| path.cost()),
                b.path().map(|path| path.cost()),
                "{}",
                s.scenario_id
            );
            primary_expands_less(a.stats().visited_nodes, b.stats().visited_nodes)
        },
        "A* expands ≥15% less than BFS on ≥50% of queries",
    );
}

#[test]
fn story_rooms_rsr_cost_and_expansion_vs_astar() {
    let pack = load_story_grid_lab_pack().expect("load");
    let rooms: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-rooms-doors")
        .collect();
    assert_eq!(rooms.len(), 24);

    let sample = rooms[0];
    let blocked = count_blocked(&sample.grid, sample.width, sample.height);
    assert!(
        blocked > 100,
        "rooms-doors should have real walls (blocked={blocked})"
    );

    for s in &rooms {
        let a = AStar
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        let r = RectangularSymmetryReduction
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        assert!(a.is_found() && r.is_found(), "{}", s.scenario_id);
        assert_eq!(
            a.path().map(|path| path.cost()),
            r.path().map(|path| path.cost()),
            "RSR cost must match A* on {}",
            s.scenario_id
        );
    }

    // On this lab pack RSR also expands less than A* on most room queries.
    assert_fraction_gate(
        "story-rooms-doors",
        &rooms,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let r = RectangularSymmetryReduction
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            primary_expands_less(r.stats().visited_nodes, a.stats().visited_nodes)
        },
        "RSR expands ≥15% less than A* on ≥50% of room queries",
    );
}

#[test]
fn story_warehouse_structure_and_astar_vs_bfs() {
    let pack = load_story_grid_lab_pack().expect("load");
    let warehouse: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-warehouse")
        .collect();
    assert_eq!(warehouse.len(), 24);

    let sample = warehouse[0];
    let blocked = count_blocked(&sample.grid, sample.width, sample.height);
    assert!(
        blocked > 100,
        "warehouse should not be effectively open (blocked={blocked})"
    );

    assert_fraction_gate(
        "story-warehouse",
        &warehouse,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let b = Bfs
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert!(a.is_found() && b.is_found(), "{}", s.scenario_id);
            assert_eq!(
                a.path().map(|path| path.cost()),
                b.path().map(|path| path.cost()),
                "{}",
                s.scenario_id
            );
            primary_expands_less(a.stats().visited_nodes, b.stats().visited_nodes)
        },
        "A* expands ≥15% less than BFS on ≥50% of warehouse queries",
    );
}

#[test]
fn story_comb_has_teeth_and_higher_expansion_than_open() {
    let pack = load_story_grid_lab_pack().expect("load");
    let comb: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-comb-traps")
        .collect();
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-open-field")
        .collect();
    assert_eq!(comb.len(), 16);

    let sample = comb[0];
    let blocked = count_blocked(&sample.grid, sample.width, sample.height);
    assert!(
        blocked > 50,
        "comb teeth should block cells (blocked={blocked})"
    );

    // Dead-end pressure: A* median expansions on comb should exceed open-field.
    let comb_visits: Vec<f64> = comb
        .iter()
        .map(|s| {
            AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid")
                .stats()
                .visited_nodes as f64
        })
        .collect();
    let open_visits: Vec<f64> = open
        .iter()
        .map(|s| {
            AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid")
                .stats()
                .visited_nodes as f64
        })
        .collect();
    let comb_med = median_f64(&comb_visits);
    let open_med = median_f64(&open_visits);
    assert!(
        comb_med >= open_med * (1.0 + MIN_RELATIVE),
        "comb median A* visits {comb_med} should exceed open-field median {open_med} by ≥15%"
    );

    // Primary pair still discriminates A* vs BFS on comb layouts.
    assert_fraction_gate(
        "story-comb-traps",
        &comb,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let b = Bfs
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert!(a.is_found() && b.is_found(), "{}", s.scenario_id);
            primary_expands_less(a.stats().visited_nodes, b.stats().visited_nodes)
        },
        "A* expands ≥15% less than BFS on ≥50% of comb queries",
    );
}

#[test]
fn story_choke_majority_cross_gap_and_astar_vs_bfs() {
    let pack = load_story_grid_lab_pack().expect("load");
    let choke: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-choke")
        .collect();
    assert_eq!(choke.len(), 16);

    // Gap wall is mid-map (~x=48 on 96-wide); majority of queries must cross.
    let mut cross = 0usize;
    for s in &choke {
        let start_left = s.request.start.x < 48;
        let goal_left = s.request.goal.x < 48;
        if start_left != goal_left {
            cross += 1;
        }
    }
    assert!(
        cross as f64 / choke.len() as f64 >= MIN_FRACTION,
        "majority of choke queries should cross gap (cross={cross}/{})",
        choke.len()
    );

    // Cross-gap paths must pass through the gap column (x == 48 on this map).
    let cross_queries: Vec<_> = choke
        .iter()
        .filter(|s| {
            let start_left = s.request.start.x < 48;
            let goal_left = s.request.goal.x < 48;
            start_left != goal_left
        })
        .copied()
        .collect();
    for s in &cross_queries {
        let a = AStar
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        assert!(a.is_found(), "{}", s.scenario_id);
        let path = a.path().expect("path");
        assert!(
            path.steps().iter().any(|p| p.x == 48),
            "cross-gap path on {} should pass through gap column x=48",
            s.scenario_id
        );
    }

    assert_fraction_gate(
        "story-choke",
        &choke,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let b = Bfs
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert!(a.is_found() && b.is_found(), "{}", s.scenario_id);
            assert_eq!(
                a.path().map(|path| path.cost()),
                b.path().map(|path| path.cost()),
                "{}",
                s.scenario_id
            );
            primary_expands_less(a.stats().visited_nodes, b.stats().visited_nodes)
        },
        "A* expands ≥15% less than BFS on ≥50% of choke queries",
    );
}

#[test]
fn story_maze_long_paths_and_structure() {
    let pack = load_story_grid_lab_pack().expect("load");
    let maze: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-maze")
        .collect();
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-open-field")
        .collect();
    assert_eq!(maze.len(), 16);

    let sample = maze[0];
    let blocked = count_blocked(&sample.grid, sample.width, sample.height);
    assert!(
        blocked > 100,
        "maze layout should be structured (blocked={blocked})"
    );

    let maze_costs: Vec<f64> = maze
        .iter()
        .map(|s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            assert!(a.is_found(), "{}", s.scenario_id);
            a.path().map(|path| path.cost()).expect("cost") as f64
        })
        .collect();
    let open_costs: Vec<f64> = open
        .iter()
        .map(|s| {
            AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid")
                .path()
                .map(|path| path.cost())
                .expect("c") as f64
        })
        .collect();
    let maze_med = median_f64(&maze_costs);
    let open_med = median_f64(&open_costs);
    assert!(
        maze_med >= open_med * (1.0 + MIN_RELATIVE),
        "maze median path cost {maze_med} should exceed open-field median {open_med} by ≥15%"
    );

    // Forced corridors: path cost often exceeds pure manhattan hop distance.
    assert_fraction_gate(
        "story-maze",
        &maze,
        |s| {
            let a = AStar
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let cost = a.path().map(|path| path.cost()).expect("cost");
            let man = s.request.start.x.abs_diff(s.request.goal.x)
                + s.request.start.y.abs_diff(s.request.goal.y);
            cost as f64 > man as f64 * (1.0 + MIN_RELATIVE)
        },
        "path cost > manhattan×1.15 on ≥50% of maze queries",
    );
}
