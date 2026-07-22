use condor_grid::{
    AStar, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder, StaticPreparedGrid,
};
use condor_harness::benchmark_scenario_pack::ScenarioPackKind;

#[test]
fn static_prepared_grid_matches_astar_on_uniform_starter_scenarios() {
    let pack = ScenarioPackKind::Uniform
        .load()
        .expect("uniform pack should load");
    let scenarios = pack.scenarios.iter().take(4).collect::<Vec<_>>();
    assert!(!scenarios.is_empty());

    for scenario in scenarios {
        let prepared = StaticPreparedGrid::builder()
            .preprocess(&scenario.grid)
            .expect("static grid should preprocess");
        let prepared_result = prepared
            .search(scenario.request)
            .expect("test request should be valid");
        let astar_result = AStar
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");

        assert_eq!(prepared_result, astar_result, "{}", scenario.scenario_id);
        if let Some(path) = prepared_result.path() {
            assert!(prepared.grid().path_is_walkable(path.steps()));
        }
    }
}
