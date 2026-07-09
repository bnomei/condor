use condor::benchmark_scenario_pack::{ScenarioPackKind, load_story_grid_lab_pack};
use condor::{AStar, Bfs, Pathfinder, RectangularSymmetryReduction};
use std::collections::BTreeMap;

#[test]
fn story_grid_lab_pack_loads_six_families() {
    let pack = load_story_grid_lab_pack().expect("story lab pack should load");
    assert_eq!(pack.pack_id, "story-grid-lab-pack-v0-alpha");
    assert_eq!(pack.scenarios.len(), 120);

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
    assert_eq!(
        ScenarioPackKind::StoryGridLab
            .load()
            .unwrap()
            .scenarios
            .len(),
        120
    );
}

#[test]
fn story_open_field_astar_often_expands_less_than_bfs() {
    // Candid: on Condor's 4-way open-field lab, JPS does not reliably beat A* by
    // ≥15% expansions; A* vs BFS is the informative primary pair for this family.
    let pack = load_story_grid_lab_pack().expect("load");
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-open-field")
        .collect();
    assert_eq!(open.len(), 24);

    let mut wins = 0usize;
    for s in &open {
        let a = AStar.search(&s.grid, s.request);
        let b = Bfs.search(&s.grid, s.request);
        assert!(a.is_found() && b.is_found());
        assert_eq!(a.stats.path_cost, b.stats.path_cost);
        let bv = b.stats.visited_nodes.max(1);
        let av = a.stats.visited_nodes;
        if (bv as f64 - av as f64) / bv as f64 >= 0.15 {
            wins += 1;
        }
    }
    let ratio = wins as f64 / open.len() as f64;
    assert!(
        ratio >= 0.5,
        "open-field discrimination: A* expands ≥15% less than BFS on {wins}/{} scenarios (need ≥50%)",
        open.len()
    );
}

#[test]
fn story_rooms_rsr_or_astar_costs_match() {
    let pack = load_story_grid_lab_pack().expect("load");
    for s in pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-rooms-doors")
    {
        let a = AStar.search(&s.grid, s.request);
        let r = RectangularSymmetryReduction.search(&s.grid, s.request);
        assert!(a.is_found(), "{}", s.scenario_id);
        assert!(r.is_found(), "{}", s.scenario_id);
        assert_eq!(a.stats.path_cost, r.stats.path_cost, "{}", s.scenario_id);
    }
}

#[test]
fn story_comb_choke_maze_have_structure() {
    let pack = load_story_grid_lab_pack().expect("load");
    let comb = pack
        .scenarios
        .iter()
        .find(|s| s.family == "story-comb-traps")
        .expect("comb");
    let comb_blocked = (0..comb.height)
        .flat_map(|y| (0..comb.width).map(move |x| (x, y)))
        .filter(|&(x, y)| !comb.grid.is_walkable(condor::Point::new(x, y)))
        .count();
    assert!(
        comb_blocked > 50,
        "comb teeth should block cells ({comb_blocked})"
    );

    let choke = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-choke")
        .collect::<Vec<_>>();
    let mut cross = 0usize;
    for s in &choke {
        let left = s.request.start.x < 48;
        let goal_left = s.request.goal.x < 48;
        if left != goal_left {
            cross += 1;
        }
    }
    assert!(
        cross * 2 >= choke.len(),
        "majority of choke queries should cross gap (cross={cross}/{})",
        choke.len()
    );

    let maze = pack
        .scenarios
        .iter()
        .find(|s| s.family == "story-maze")
        .expect("maze");
    let maze_blocked = (0..maze.height)
        .flat_map(|y| (0..maze.width).map(move |x| (x, y)))
        .filter(|&(x, y)| !maze.grid.is_walkable(condor::Point::new(x, y)))
        .count();
    assert!(
        maze_blocked > 100,
        "maze layout should be structured ({maze_blocked})"
    );
}

#[test]
fn story_warehouse_has_structure_and_cost_agreement() {
    let pack = load_story_grid_lab_pack().expect("load");
    let warehouse: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-warehouse")
        .collect();
    assert_eq!(warehouse.len(), 24);
    let sample = warehouse[0];
    let blocked = (0..sample.height)
        .flat_map(|y| (0..sample.width).map(move |x| (x, y)))
        .filter(|&(x, y)| !sample.grid.is_walkable(condor::Point::new(x, y)))
        .count();
    assert!(
        blocked > 100,
        "warehouse should not be effectively open (blocked={blocked})"
    );
    for s in warehouse {
        let a = AStar.search(&s.grid, s.request);
        let b = Bfs.search(&s.grid, s.request);
        assert!(a.is_found() && b.is_found(), "{}", s.scenario_id);
        assert_eq!(a.stats.path_cost, b.stats.path_cost, "{}", s.scenario_id);
    }
}
