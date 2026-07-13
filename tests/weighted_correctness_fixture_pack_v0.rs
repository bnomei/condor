#[path = "support/mod.rs"]
mod support;

use condor::{
    AStar, Cell, Dijkstra, Grid, Pathfinder, Point, SearchRequest, benchmark_scenario_pack,
};
use support::{assert_exact_path_cost, assert_no_path, assert_path_valid, expect_found_path};

fn point(x: usize, y: usize) -> Point {
    Point::new(x, y)
}

fn with_weighted_pathfinders(mut f: impl FnMut(&str, &dyn Pathfinder)) {
    let astar = AStar;
    let dijkstra = Dijkstra;

    for (name, pathfinder) in [
        ("astar", &astar as &dyn Pathfinder),
        ("dijkstra", &dijkstra as &dyn Pathfinder),
    ] {
        f(name, pathfinder);
    }
}

fn expected_cost(scenario_id: &str) -> usize {
    match scenario_id {
        "weighted-detour-7x3" => 8,
        "weighted-gap-wall-9x9" => 16,
        "weighted-terrain-bands-12x12" => 41,
        "weighted-ridge-bands-24x24" => 39,
        "weighted-warehouse-lanes-24x18" => 43,
        "weighted-comb-trap-20x10" => 37,
        _ => panic!("unexpected weighted scenario '{scenario_id}'"),
    }
}

#[test]
fn weighted_manifest_scenarios_require_exact_cost_and_valid_paths() {
    let pack =
        benchmark_scenario_pack::load_weighted_scenario_pack().expect("weighted pack should load");

    for scenario in &pack.scenarios {
        let fixture = scenario.scenario_id.as_str();
        let expected_cost = expected_cost(fixture);

        with_weighted_pathfinders(|name, pathfinder| {
            let result = pathfinder
                .search(&scenario.grid, scenario.request)
                .expect("test request should be valid");

            assert_exact_path_cost(&result, expected_cost, name, fixture);
            let path = expect_found_path(&result, name, fixture);
            assert_path_valid(
                &scenario.grid,
                path.steps(),
                scenario.request.start,
                scenario.request.goal,
                name,
                fixture,
            );
        });
    }
}

#[test]
fn weighted_toy_unreachable_case_requires_explicit_no_path() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    for x in 0..3 {
        grid.set_cell(point(x, 1), Cell::Blocked)
            .expect("fixture point is in bounds");
    }

    with_weighted_pathfinders(|name, pathfinder| {
        let result = pathfinder
            .search(&grid, SearchRequest::new(point(0, 0), point(2, 2)))
            .expect("test request should be valid");
        assert_no_path(&result, name, "weighted-unreachable toy");
    });
}
