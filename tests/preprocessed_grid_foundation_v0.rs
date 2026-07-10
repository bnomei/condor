use condor::benchmark_scenario_pack::ScenarioPackKind;
use condor::{
    AStar, Cell, Grid, Pathfinder, Point, PreparedGridSearch, PreprocessedGridBuilder,
    SearchRequest, StaticPreparedGrid,
};

#[test]
fn static_prepared_grid_records_build_metadata_separately_from_query_stats() {
    let mut grid = Grid::new(4, 3).expect("grid dimensions are valid");
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("fixture point is in bounds");
    grid.set_traversal_cost(Point::new(2, 0), 3)
        .expect("traversal cost is positive");

    let prepared = StaticPreparedGrid::builder()
        .preprocess(&grid)
        .expect("static grid should preprocess");
    let metadata = *prepared.metadata();

    assert_eq!(metadata.builder_name, "static-prepared-grid");
    assert_eq!(metadata.query_algorithm, "astar");
    assert_eq!(metadata.width, 4);
    assert_eq!(metadata.height, 3);
    assert_eq!(metadata.cell_count, 12);
    assert_eq!(metadata.walkable_cell_count, 11);
    assert_eq!(metadata.blocked_cell_count, 1);
    assert_eq!(metadata.movement_model, "4-way");
    assert_eq!(metadata.cost_model, "weighted");

    let result = prepared
        .search(SearchRequest::new(Point::new(0, 0), Point::new(3, 2)))
        .expect("request is valid");
    assert!(result.is_found());
    assert_eq!(*prepared.metadata(), metadata);
    assert!(result.visited_nodes() > 0);
    assert!(result.cost().is_some());
}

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

#[test]
fn static_prepared_grid_queries_the_immutable_snapshot() {
    let mut grid = Grid::new(5, 1).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
    let prepared = StaticPreparedGrid::builder()
        .preprocess(&grid)
        .expect("static grid should preprocess");

    grid.set_cell(Point::new(2, 0), Cell::Blocked)
        .expect("fixture point is in bounds");

    let prepared_result = prepared.search(request).expect("request is valid");
    let changed_online_result = AStar.search(&grid, request).expect("request is valid");

    assert!(prepared_result.is_found());
    assert_eq!(prepared_result.cost(), Some(4));
    assert!(!changed_online_result.is_found());
}
