use condor::benchmark_scenario_pack::ScenarioPackKind;
use condor::{
    AStar, Cell, Grid, Pathfinder, Point, PreparedGridSearch, PreprocessedGridBuilder,
    SearchRequest, SubgoalGraphBuilder,
};

#[test]
fn subgoal_graph_rejects_weighted_grids() {
    let mut grid = Grid::new(4, 3).expect("grid");
    grid.set_traversal_cost(Point::new(1, 1), 3)
        .expect("cost ok");
    let err = SubgoalGraphBuilder
        .preprocess(&grid)
        .expect_err("weighted should fail");
    assert!(err.to_string().contains("uniform"));
}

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

#[test]
fn subgoal_graph_queries_immutable_snapshot() {
    let mut grid = Grid::new(5, 1).expect("grid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
    let prepared = SubgoalGraphBuilder.preprocess(&grid).expect("preprocess");
    grid.set_cell(Point::new(2, 0), Cell::Blocked)
        .expect("cell should be in bounds");
    let prepared_result = prepared
        .search(request)
        .expect("test request should be valid");
    let changed = AStar
        .search(&grid, request)
        .expect("test request should be valid");
    assert!(prepared_result.is_found());
    assert_eq!(prepared_result.path().map(|path| path.cost()), Some(4));
    assert!(!changed.is_found());
}
