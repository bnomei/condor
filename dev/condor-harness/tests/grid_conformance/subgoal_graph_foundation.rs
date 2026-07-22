use condor_grid::{
    AStar, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder, SubgoalGraphBuilder,
};
use condor_harness::benchmark_scenario_pack::ScenarioPackKind;

#[test]
fn subgoal_graph_matches_astar_on_uniform_starter_scenarios() {
    let pack = ScenarioPackKind::Uniform
        .load()
        .expect("uniform pack should load");
    let scenarios = pack.scenarios.iter().take(4).collect::<Vec<_>>();
    assert!(!scenarios.is_empty());

    for scenario in scenarios {
        let prepared = SubgoalGraphBuilder
            .preprocess(&scenario.grid)
            .expect("subgoal preprocess");
        let prepared_result = prepared
            .search(scenario.request)
            .expect("test request should be valid");
        let exact = AStar
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        assert_eq!(
            prepared_result.path().map(|path| path.cost()),
            exact.path().map(|path| path.cost()),
            "cost mismatch on {}",
            scenario.scenario_id
        );
        assert_eq!(
            prepared_result.is_found(),
            exact.is_found(),
            "found mismatch on {}",
            scenario.scenario_id
        );
        if let Some(path) = prepared_result.path() {
            assert!(prepared.grid().path_is_walkable(path.steps()));
        }
    }
}
