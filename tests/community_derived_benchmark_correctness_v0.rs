#[path = "support/mod.rs"]
mod support;

use condor::benchmark_scenario_pack::ScenarioPackKind;
use condor::{
    AStar, Bfs, BidirectionalBfs, JumpPointSearch, Pathfinder, RectangularSymmetryReduction,
};
use support::{assert_exact_path_cost, assert_path_valid, expect_found_path};

fn with_community_derived_pathfinders(mut f: impl FnMut(&str, &dyn Pathfinder)) {
    let bfs = Bfs;
    let astar = AStar;
    let bidirectional_bfs = BidirectionalBfs;
    let jump_point_search = JumpPointSearch;
    let rectangular_symmetry_reduction = RectangularSymmetryReduction;

    for (name, pathfinder) in [
        ("bfs", &bfs as &dyn Pathfinder),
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
        "mai-rts-frontier-96x64" => 142,
        "mai-rts-frontier-120x72" => 170,
        "ih-raster-choke-96x64" => 103,
        "ih-raster-choke-112x72" => 114,
        _ => panic!("unexpected community-derived scenario '{scenario_id}'"),
    }
}

#[test]
fn community_derived_manifest_scenarios_require_exact_cost_and_valid_paths() {
    let pack = ScenarioPackKind::CommunityDerived
        .load()
        .expect("community-derived pack should load");

    for scenario in &pack.scenarios {
        let fixture = scenario.scenario_id.as_str();
        let expected_cost = expected_cost(fixture);

        with_community_derived_pathfinders(|name, pathfinder| {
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
fn community_derived_pack_preserves_expected_search_separation() {
    let pack = ScenarioPackKind::CommunityDerived
        .load()
        .expect("community-derived pack should load");

    for scenario in &pack.scenarios {
        let bfs = Bfs
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        let astar = AStar
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        let jump_point_search = JumpPointSearch
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        let rectangular_symmetry_reduction = RectangularSymmetryReduction
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");

        assert!(
            astar.stats().visited_nodes * 10 < bfs.stats().visited_nodes,
            "astar should materially reduce search effort on '{}'",
            scenario.scenario_id
        );
        assert!(
            jump_point_search.stats().visited_nodes * 10 < bfs.stats().visited_nodes,
            "jump-point-search should materially reduce search effort on '{}'",
            scenario.scenario_id
        );

        if scenario.family == "ih-raster-choke" {
            assert!(
                rectangular_symmetry_reduction.stats().visited_nodes * 2
                    <= astar.stats().visited_nodes,
                "rectangular symmetry reduction should keep a clear choke advantage on '{}'",
                scenario.scenario_id
            );
        }
    }
}
