//! Grid story-lab gates (S1 corpus evidence).
//!
//! This retains solver and corpus discrimination checks only. Generated report
//! freshness belongs to the bench capture lane, so this harness target never
//! opens tracked artifact files.

use condor_grid::{AStar, Bfs, Pathfinder, RectangularSymmetryReduction};
use condor_harness::{
    benchmark_scenario_pack::{ScenarioPackKind, load_story_grid_lab_pack},
    story_gate::{
        MIN_FRACTION, MIN_RELATIVE, assert_fraction_gate, count_blocked, median_f64,
        primary_expands_less,
    },
};
use std::collections::BTreeMap;

#[test]
fn story_grid_lab_pack_loads_six_families() {
    let pack = load_story_grid_lab_pack().expect("story lab pack should load");
    assert_eq!(pack.pack_id, "story-grid-lab-pack-v0-alpha");
    assert_eq!(pack.scenarios.len(), 152);

    let mut by_family: BTreeMap<&str, usize> = BTreeMap::new();
    for scenario in &pack.scenarios {
        *by_family.entry(scenario.family.as_str()).or_default() += 1;
        assert!(
            scenario.map_id.is_some(),
            "map_id required on {}",
            scenario.scenario_id
        );
        assert!(
            scenario.difficulty_bucket.is_some(),
            "bucket on {}",
            scenario.scenario_id
        );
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
}

/// Stress-nightly open-field gate. Use `just test-story-stress` explicitly.
#[test]
#[ignore = "set CONDOR_STORY_STRESS=1 for stress-nightly story scenarios"]
fn story_stress_open_field_128_astar_vs_bfs() {
    assert_eq!(
        std::env::var("CONDOR_STORY_STRESS").ok().as_deref(),
        Some("1")
    );
    let pack = load_story_grid_lab_pack().expect("load");
    let stress: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-open-field-stress")
        .collect();
    assert_eq!(stress.len(), 32);
    assert!(
        stress
            .iter()
            .all(|scenario| scenario.width == 128 && scenario.height == 128)
    );
    assert!(
        stress
            .iter()
            .all(|scenario| scenario.map_id.as_deref() == Some("open-field-128"))
    );

    assert_fraction_gate(
        "story-open-field-stress",
        &stress,
        |scenario| {
            let astar = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let bfs = Bfs
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            assert!(
                astar.is_found() && bfs.is_found(),
                "{}",
                scenario.scenario_id
            );
            assert_eq!(
                astar.path().map(|path| path.cost()),
                bfs.path().map(|path| path.cost())
            );
            primary_expands_less(astar.stats().visited_nodes, bfs.stats().visited_nodes)
        },
        "A* expands at least 15% less than BFS on a majority of stress queries",
    );
}

#[test]
fn story_open_field_astar_expands_less_than_bfs() {
    let pack = load_story_grid_lab_pack().expect("load");
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-open-field")
        .collect();
    assert_eq!(open.len(), 24);
    assert_fraction_gate(
        "story-open-field",
        &open,
        |scenario| {
            let astar = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let bfs = Bfs
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            assert!(
                astar.is_found() && bfs.is_found(),
                "{}",
                scenario.scenario_id
            );
            assert_eq!(
                astar.path().map(|path| path.cost()),
                bfs.path().map(|path| path.cost())
            );
            primary_expands_less(astar.stats().visited_nodes, bfs.stats().visited_nodes)
        },
        "A* expands at least 15% less than BFS on a majority of queries",
    );
}

#[test]
fn story_rooms_rsr_cost_and_expansion_vs_astar() {
    let pack = load_story_grid_lab_pack().expect("load");
    let rooms: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-rooms-doors")
        .collect();
    assert_eq!(rooms.len(), 24);
    assert!(count_blocked(&rooms[0].grid, rooms[0].width, rooms[0].height) > 100);

    for scenario in &rooms {
        let astar = AStar
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        let rsr = RectangularSymmetryReduction
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        assert!(
            astar.is_found() && rsr.is_found(),
            "{}",
            scenario.scenario_id
        );
        assert_eq!(
            astar.path().map(|path| path.cost()),
            rsr.path().map(|path| path.cost())
        );
    }
    assert_fraction_gate(
        "story-rooms-doors",
        &rooms,
        |scenario| {
            let astar = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let rsr = RectangularSymmetryReduction
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            primary_expands_less(rsr.stats().visited_nodes, astar.stats().visited_nodes)
        },
        "RSR expands at least 15% less than A* on a majority of room queries",
    );
}

#[test]
fn story_warehouse_structure_and_astar_vs_bfs() {
    let pack = load_story_grid_lab_pack().expect("load");
    let warehouse: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-warehouse")
        .collect();
    assert_eq!(warehouse.len(), 24);
    assert!(count_blocked(&warehouse[0].grid, warehouse[0].width, warehouse[0].height) > 100);
    assert_fraction_gate(
        "story-warehouse",
        &warehouse,
        |scenario| {
            let astar = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let bfs = Bfs
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            assert!(
                astar.is_found() && bfs.is_found(),
                "{}",
                scenario.scenario_id
            );
            assert_eq!(
                astar.path().map(|path| path.cost()),
                bfs.path().map(|path| path.cost())
            );
            primary_expands_less(astar.stats().visited_nodes, bfs.stats().visited_nodes)
        },
        "A* expands at least 15% less than BFS on a majority of warehouse queries",
    );
}

#[test]
fn story_comb_has_teeth_and_higher_expansion_than_open() {
    let pack = load_story_grid_lab_pack().expect("load");
    let comb: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-comb-traps")
        .collect();
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-open-field")
        .collect();
    assert_eq!(comb.len(), 16);
    assert!(count_blocked(&comb[0].grid, comb[0].width, comb[0].height) > 50);

    let comb_visits: Vec<f64> = comb
        .iter()
        .map(|scenario| {
            AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request")
                .stats()
                .visited_nodes as f64
        })
        .collect();
    let open_visits: Vec<f64> = open
        .iter()
        .map(|scenario| {
            AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request")
                .stats()
                .visited_nodes as f64
        })
        .collect();
    assert!(median_f64(&comb_visits) >= median_f64(&open_visits) * (1.0 + MIN_RELATIVE));
    assert_fraction_gate(
        "story-comb-traps",
        &comb,
        |scenario| {
            let astar = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let bfs = Bfs
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            assert!(
                astar.is_found() && bfs.is_found(),
                "{}",
                scenario.scenario_id
            );
            primary_expands_less(astar.stats().visited_nodes, bfs.stats().visited_nodes)
        },
        "A* expands at least 15% less than BFS on a majority of comb queries",
    );
}

#[test]
fn story_choke_majority_cross_gap_and_astar_vs_bfs() {
    let pack = load_story_grid_lab_pack().expect("load");
    let choke: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-choke")
        .collect();
    assert_eq!(choke.len(), 16);
    let cross_queries: Vec<_> = choke
        .iter()
        .copied()
        .filter(|scenario| (scenario.request.start.x < 48) != (scenario.request.goal.x < 48))
        .collect();
    assert!(cross_queries.len() as f64 / choke.len() as f64 >= MIN_FRACTION);
    for scenario in &cross_queries {
        let result = AStar
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        assert!(result.is_found(), "{}", scenario.scenario_id);
        assert!(
            result
                .path()
                .expect("path")
                .steps()
                .iter()
                .any(|point| point.x == 48)
        );
    }
    assert_fraction_gate(
        "story-choke",
        &choke,
        |scenario| {
            let astar = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let bfs = Bfs
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            assert!(
                astar.is_found() && bfs.is_found(),
                "{}",
                scenario.scenario_id
            );
            assert_eq!(
                astar.path().map(|path| path.cost()),
                bfs.path().map(|path| path.cost())
            );
            primary_expands_less(astar.stats().visited_nodes, bfs.stats().visited_nodes)
        },
        "A* expands at least 15% less than BFS on a majority of choke queries",
    );
}

#[test]
fn story_maze_long_paths_and_structure() {
    let pack = load_story_grid_lab_pack().expect("load");
    let maze: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-maze")
        .collect();
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-open-field")
        .collect();
    assert_eq!(maze.len(), 16);
    assert!(count_blocked(&maze[0].grid, maze[0].width, maze[0].height) > 100);
    let maze_costs: Vec<f64> = maze
        .iter()
        .map(|scenario| {
            AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request")
                .path()
                .expect("path")
                .cost() as f64
        })
        .collect();
    let open_costs: Vec<f64> = open
        .iter()
        .map(|scenario| {
            AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request")
                .path()
                .expect("path")
                .cost() as f64
        })
        .collect();
    assert!(median_f64(&maze_costs) >= median_f64(&open_costs) * (1.0 + MIN_RELATIVE));
    assert_fraction_gate(
        "story-maze",
        &maze,
        |scenario| {
            let result = AStar
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let cost = result.path().expect("path").cost();
            let manhattan = scenario.request.start.x.abs_diff(scenario.request.goal.x)
                + scenario.request.start.y.abs_diff(scenario.request.goal.y);
            cost as f64 > manhattan as f64 * (1.0 + MIN_RELATIVE)
        },
        "path cost exceeds Manhattan distance by at least 15% on a majority of maze queries",
    );
}
