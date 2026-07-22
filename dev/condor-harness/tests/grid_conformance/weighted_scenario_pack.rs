use condor_grid::{AStar, Dijkstra, Pathfinder, Point, SearchRequest};
use condor_harness::benchmark_scenario_pack;

fn point(x: usize, y: usize) -> Point {
    Point::new(x, y)
}

fn weighted_scenario<'a>(
    pack: &'a benchmark_scenario_pack::BenchmarkScenarioPack,
    scenario_id: &str,
) -> &'a benchmark_scenario_pack::BenchmarkScenario {
    pack.scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == scenario_id)
        .unwrap_or_else(|| panic!("weighted scenario '{scenario_id}' should exist"))
}

#[test]
fn weighted_pack_loads_expected_metadata() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");

    assert_eq!(pack.pack_id, "weighted-benchmark-pack-v0-alpha");
    assert_eq!(pack.format_version, 1);
    assert_eq!(pack.scenarios.len(), 6);
    assert!(
        pack.scenarios
            .iter()
            .all(|scenario| scenario.cost_model == "weighted")
    );
    assert!(
        pack.scenarios
            .iter()
            .all(|scenario| scenario.movement_model == "4-way")
    );

    for scenario in &pack.scenarios {
        let result = Dijkstra
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "weighted scenario '{}' should be reachable under dijkstra",
            scenario.scenario_id
        );
    }
}

#[test]
fn weighted_detour_scenario_applies_expensive_direct_band() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");
    let scenario = weighted_scenario(&pack, "weighted-detour-7x3");

    assert_eq!(scenario.grid.traversal_cost(point(3, 1)), Some(7));
    assert_eq!(scenario.grid.traversal_cost(point(3, 0)), Some(1));
    assert_eq!(scenario.grid.traversal_cost(point(0, 1)), Some(1));

    let result = Dijkstra
        .search(&scenario.grid, SearchRequest::new(point(0, 1), point(6, 1)))
        .expect("test request should be valid");
    assert_eq!(result.path().map(|path| path.cost()), Some(8));
}

#[test]
fn weighted_gap_wall_scenario_keeps_gap_walkable_and_expensive() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");
    let scenario = weighted_scenario(&pack, "weighted-gap-wall-9x9");

    assert_eq!(scenario.grid.traversal_cost(point(4, 4)), Some(9));
    assert!(scenario.grid.traversal_cost(point(4, 3)).is_none());
    assert!(scenario.grid.traversal_cost(point(4, 5)).is_none());

    let result = Dijkstra
        .search(&scenario.grid, SearchRequest::new(point(0, 4), point(8, 4)))
        .expect("test request should be valid");
    assert_eq!(result.path().map(|path| path.cost()), Some(16));
}

#[test]
fn weighted_structured_terrain_scenario_applies_broad_cost_bands() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");
    let scenario = weighted_scenario(&pack, "weighted-terrain-bands-12x12");

    assert_eq!(scenario.grid.traversal_cost(point(2, 6)), Some(4));
    assert_eq!(scenario.grid.traversal_cost(point(7, 6)), Some(6));
    assert_eq!(scenario.grid.traversal_cost(point(10, 6)), Some(1));
}

#[test]
fn weighted_ridge_bands_scenario_applies_partial_height_cost_ridges() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");
    let scenario = weighted_scenario(&pack, "weighted-ridge-bands-24x24");

    assert_eq!(scenario.grid.traversal_cost(point(5, 12)), Some(4));
    assert_eq!(scenario.grid.traversal_cost(point(12, 12)), Some(7));
    assert_eq!(scenario.grid.traversal_cost(point(19, 12)), Some(5));
    assert_eq!(scenario.grid.traversal_cost(point(12, 0)), Some(1));
}

#[test]
fn weighted_warehouse_lanes_scenario_marks_primary_cross_aisle_as_expensive() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");
    let scenario = weighted_scenario(&pack, "weighted-warehouse-lanes-24x18");

    assert_eq!(scenario.grid.traversal_cost(point(10, 6)), Some(9));
    assert_eq!(scenario.grid.traversal_cost(point(10, 12)), Some(1));
    assert!(scenario.grid.traversal_cost(point(4, 5)).is_none());
}

#[test]
fn weighted_comb_trap_scenario_keeps_expensive_spine_and_open_detour() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");
    let scenario = weighted_scenario(&pack, "weighted-comb-trap-20x10");

    assert_eq!(scenario.grid.traversal_cost(point(5, 0)), Some(8));
    assert_eq!(scenario.grid.traversal_cost(point(5, 9)), Some(1));
    assert!(scenario.grid.traversal_cost(point(2, 1)).is_none());
}

#[test]
fn weighted_pack_astar_and_dijkstra_match_path_costs() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");

    for scenario in &pack.scenarios {
        let astar = AStar
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        let dijkstra = Dijkstra
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");

        assert_eq!(
            astar.is_found(),
            dijkstra.is_found(),
            "path result mismatch for weighted scenario '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            astar.path().map(|path| path.cost()),
            dijkstra.path().map(|path| path.cost()),
            "path cost mismatch for weighted scenario '{}'",
            scenario.scenario_id
        );
    }
}

#[test]
fn weighted_pack_astar_phase_diagnostics_match_current_failure_shapes() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");

    let warehouse = weighted_scenario(&pack, "weighted-warehouse-lanes-24x18");
    let warehouse_inspection = AStar.inspect(&warehouse.grid, warehouse.request);
    let warehouse_result = warehouse_inspection
        .result
        .expect("warehouse request should be valid");
    let warehouse_stats = warehouse_result.stats();
    let warehouse_diagnostics = warehouse_inspection.diagnostics;
    assert_eq!(warehouse_result.cost(), Some(43));
    assert_eq!(
        warehouse_diagnostics.goal_first_discovery_path_cost,
        Some(43)
    );
    assert!(
        warehouse_diagnostics
            .goal_first_discovery_visited_nodes
            .is_some()
    );
    assert!(
        warehouse_diagnostics
            .goal_first_discovery_frontier_len
            .is_some()
    );
    assert!(
        warehouse_diagnostics.visited_nodes_before_goal_discovery
            + warehouse_diagnostics.visited_nodes_after_goal_discovery
            == warehouse_stats.visited_nodes
    );
    assert_eq!(warehouse_diagnostics.stale_pops_before_goal_discovery, 0);
    assert_eq!(
        warehouse_diagnostics.stale_pops_after_goal_discovery,
        warehouse_diagnostics.stale_pops_skipped
    );
    assert!(warehouse_diagnostics.stale_pops_after_goal_discovery > 0);
    assert!(
        warehouse_diagnostics.visited_nodes_after_goal_discovery
            > warehouse_diagnostics.visited_nodes_before_goal_discovery
    );
    assert!(warehouse_diagnostics.heuristic_slack_sum_after_goal_discovery > 0);
    assert_eq!(
        warehouse_diagnostics
            .goal_first_discovery_frontier_below_goal_cost
            .zip(warehouse_diagnostics.goal_first_discovery_frontier_at_goal_cost)
            .zip(warehouse_diagnostics.goal_first_discovery_frontier_above_goal_cost)
            .map(|((below, at), above)| below + at + above),
        warehouse_diagnostics.goal_first_discovery_frontier_len
    );
    assert_eq!(
        warehouse_diagnostics.visited_nodes_after_goal_discovery_below_goal_cost
            + warehouse_diagnostics.visited_nodes_after_goal_discovery_at_goal_cost
            + warehouse_diagnostics.visited_nodes_after_goal_discovery_above_goal_cost,
        warehouse_diagnostics.visited_nodes_after_goal_discovery
    );
    assert_eq!(
        warehouse_diagnostics.stale_pops_after_goal_discovery_below_goal_cost
            + warehouse_diagnostics.stale_pops_after_goal_discovery_at_goal_cost
            + warehouse_diagnostics.stale_pops_after_goal_discovery_above_goal_cost,
        warehouse_diagnostics.stale_pops_after_goal_discovery
    );
    assert!(warehouse_diagnostics.visited_nodes_after_goal_discovery_at_goal_cost > 0);
    assert!(
        warehouse_diagnostics.relaxation_attempts_after_goal_discovery
            >= warehouse_diagnostics.relaxations_accepted_after_goal_discovery
    );
    assert!(warehouse_diagnostics.relaxations_accepted_after_goal_discovery > 0);
    assert!(
        warehouse_diagnostics.relaxation_attempts_after_goal_discovery
            > warehouse_diagnostics
                .goal_first_discovery_frontier_len
                .expect("warehouse should capture frontier width at discovery")
    );
    assert!(
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery
            > warehouse_diagnostics
                .goal_first_discovery_frontier_len
                .expect("warehouse should capture frontier width at discovery")
    );
    assert_eq!(
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery_first_touch
            + warehouse_diagnostics.relaxations_accepted_after_goal_discovery_improved,
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery
    );
    assert!(
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery_first_touch
            > warehouse_diagnostics.relaxations_accepted_after_goal_discovery_improved
    );
    assert!(warehouse_diagnostics.relaxations_accepted_after_goal_discovery_improved > 0);
    assert_eq!(
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_zero
            + warehouse_diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4
            + warehouse_diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16
            + warehouse_diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery_first_touch
    );
    assert!(
        warehouse_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_sum > 0
    );

    let comb = weighted_scenario(&pack, "weighted-comb-trap-20x10");
    let comb_inspection = AStar.inspect(&comb.grid, comb.request);
    let comb_result = comb_inspection
        .result
        .expect("comb request should be valid");
    let comb_stats = comb_result.stats();
    let comb_diagnostics = comb_inspection.diagnostics;
    assert_eq!(comb_result.cost(), Some(37));
    assert_eq!(comb_diagnostics.goal_first_discovery_path_cost, Some(37));
    assert!(comb_diagnostics.goal_first_discovery_frontier_len.is_some());
    assert_eq!(comb_diagnostics.stale_pops_skipped, 0);
    assert_eq!(comb_diagnostics.stale_pops_before_goal_discovery, 0);
    assert_eq!(comb_diagnostics.stale_pops_after_goal_discovery, 0);
    assert_eq!(comb_diagnostics.visited_nodes_after_goal_discovery, 1);
    assert_eq!(comb_diagnostics.heuristic_slack_sum_after_goal_discovery, 0);
    assert!(comb_diagnostics.visited_nodes_before_goal_discovery + 1 == comb_stats.visited_nodes);
    assert_eq!(
        comb_diagnostics
            .goal_first_discovery_frontier_below_goal_cost
            .zip(comb_diagnostics.goal_first_discovery_frontier_at_goal_cost)
            .zip(comb_diagnostics.goal_first_discovery_frontier_above_goal_cost)
            .map(|((below, at), above)| below + at + above),
        comb_diagnostics.goal_first_discovery_frontier_len
    );
    assert_eq!(
        comb_diagnostics.visited_nodes_after_goal_discovery_below_goal_cost,
        0
    );
    assert_eq!(
        comb_diagnostics.visited_nodes_after_goal_discovery_at_goal_cost,
        1
    );
    assert_eq!(
        comb_diagnostics.visited_nodes_after_goal_discovery_above_goal_cost,
        0
    );
    assert_eq!(
        comb_diagnostics.stale_pops_after_goal_discovery_below_goal_cost,
        0
    );
    assert_eq!(
        comb_diagnostics.stale_pops_after_goal_discovery_at_goal_cost,
        0
    );
    assert_eq!(
        comb_diagnostics.stale_pops_after_goal_discovery_above_goal_cost,
        0
    );
    assert!(comb_diagnostics.relaxation_attempts_after_goal_discovery <= 4);
    assert_eq!(
        comb_diagnostics.relaxations_accepted_after_goal_discovery,
        0
    );
    assert_eq!(
        comb_diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
        0
    );
    assert_eq!(
        comb_diagnostics.relaxations_accepted_after_goal_discovery_improved,
        0
    );
    assert_eq!(
        comb_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_zero
            + comb_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4
            + comb_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16
            + comb_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
        0
    );

    let ridge = weighted_scenario(&pack, "weighted-ridge-bands-24x24");
    let ridge_inspection = AStar.inspect(&ridge.grid, ridge.request);
    let ridge_result = ridge_inspection
        .result
        .expect("ridge request should be valid");
    let ridge_stats = ridge_result.stats();
    let ridge_diagnostics = ridge_inspection.diagnostics;
    assert_eq!(ridge_result.cost(), Some(39));
    assert_eq!(ridge_diagnostics.goal_first_discovery_path_cost, Some(39));
    assert!(
        ridge_diagnostics
            .goal_first_discovery_frontier_len
            .is_some()
    );
    assert_eq!(ridge_diagnostics.stale_pops_skipped, 0);
    assert_eq!(ridge_diagnostics.stale_pops_before_goal_discovery, 0);
    assert_eq!(ridge_diagnostics.stale_pops_after_goal_discovery, 0);
    assert_eq!(ridge_diagnostics.visited_nodes_after_goal_discovery, 1);
    assert_eq!(
        ridge_diagnostics.heuristic_slack_sum_after_goal_discovery,
        0
    );
    assert!(ridge_diagnostics.visited_nodes_before_goal_discovery + 1 == ridge_stats.visited_nodes);
    assert_eq!(
        ridge_diagnostics
            .goal_first_discovery_frontier_below_goal_cost
            .zip(ridge_diagnostics.goal_first_discovery_frontier_at_goal_cost)
            .zip(ridge_diagnostics.goal_first_discovery_frontier_above_goal_cost)
            .map(|((below, at), above)| below + at + above),
        ridge_diagnostics.goal_first_discovery_frontier_len
    );
    assert_eq!(
        ridge_diagnostics.visited_nodes_after_goal_discovery_below_goal_cost,
        0
    );
    assert_eq!(
        ridge_diagnostics.visited_nodes_after_goal_discovery_at_goal_cost,
        1
    );
    assert_eq!(
        ridge_diagnostics.visited_nodes_after_goal_discovery_above_goal_cost,
        0
    );
    assert_eq!(
        ridge_diagnostics.stale_pops_after_goal_discovery_below_goal_cost,
        0
    );
    assert_eq!(
        ridge_diagnostics.stale_pops_after_goal_discovery_at_goal_cost,
        0
    );
    assert_eq!(
        ridge_diagnostics.stale_pops_after_goal_discovery_above_goal_cost,
        0
    );
    assert!(ridge_diagnostics.relaxation_attempts_after_goal_discovery <= 4);
    assert!(ridge_diagnostics.relaxations_accepted_after_goal_discovery <= 1);
    assert_eq!(
        ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch
            + ridge_diagnostics.relaxations_accepted_after_goal_discovery_improved,
        ridge_diagnostics.relaxations_accepted_after_goal_discovery
    );
    assert_eq!(
        ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
        ridge_diagnostics.relaxations_accepted_after_goal_discovery
    );
    assert_eq!(
        ridge_diagnostics.relaxations_accepted_after_goal_discovery_improved,
        0
    );
    assert_eq!(
        ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_zero
            + ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4
            + ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16
            + ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
        ridge_diagnostics.relaxations_accepted_after_goal_discovery_first_touch
    );
}
