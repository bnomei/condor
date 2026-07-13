#[path = "support/mod.rs"]
mod support;

use condor::{
    AStar, Bfs, BidirectionalBfs, Dijkstra, JumpPointSearch, Pathfinder,
    RectangularSymmetryReduction, benchmark_scenario_pack,
};
use support::{assert_exact_path_cost, assert_path_valid, expect_found_path};

fn with_uniform_pathfinders(mut f: impl FnMut(&str, &dyn Pathfinder)) {
    let bfs = Bfs;
    let dijkstra = Dijkstra;
    let astar = AStar;
    let bidirectional_bfs = BidirectionalBfs;
    let jump_point_search = JumpPointSearch;
    let rectangular_symmetry_reduction = RectangularSymmetryReduction;

    for (name, pathfinder) in [
        ("bfs", &bfs as &dyn Pathfinder),
        ("dijkstra", &dijkstra as &dyn Pathfinder),
        ("astar", &astar as &dyn Pathfinder),
        ("bidirectional-bfs", &bidirectional_bfs as &dyn Pathfinder),
        ("jump-point-search", &jump_point_search as &dyn Pathfinder),
        (
            "rectangular-symmetry-reduction",
            &rectangular_symmetry_reduction as &dyn Pathfinder,
        ),
    ] {
        f(name, pathfinder);
    }
}

fn expected_cost(scenario_id: &str) -> usize {
    match scenario_id {
        "corpus-density-96" => 190,
        "corpus-rooms-84x60" => 400,
        "corpus-warehouse-96x64" => 158,
        "corpus-gap-wall-128" => 254,
        "stress-comb-80x48" => 79,
        _ => panic!("unexpected uniform scenario '{scenario_id}'"),
    }
}

#[test]
fn uniform_manifest_scenarios_require_exact_cost_and_valid_paths() {
    let pack = benchmark_scenario_pack::load_scenario_pack().expect("uniform pack should load");

    for scenario in &pack.scenarios {
        let fixture = scenario.scenario_id.as_str();
        let expected_cost = expected_cost(fixture);

        with_uniform_pathfinders(|name, pathfinder| {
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
