use condor::{AStar, Bfs, BidirectionalBfs, Dijkstra, Grid, Pathfinder, Point, SearchRequest};

#[test]
fn pathfinders_short_circuit_on_disconnected_islands() {
    let mut grid = Grid::new(10, 10).expect("grid dimensions are valid");
    // Create a wall that splits the grid
    for y in 0..10 {
        grid.set_cell(Point::new(5, y), condor::Cell::Blocked);
    }

    // Explicitly index reachability
    grid.index_reachability();

    let request = SearchRequest::new(Point::new(0, 0), Point::new(9, 9));

    let algorithms: Vec<Box<dyn Pathfinder>> = vec![
        Box::new(Bfs),
        Box::new(AStar),
        Box::new(BidirectionalBfs),
        Box::new(Dijkstra),
        Box::new(condor::JumpPointSearch),
        Box::new(condor::RectangularSymmetryReduction),
    ];

    for algo in algorithms {
        let result = algo.search(&grid, request);
        assert!(
            !result.is_found(),
            "Algorithm {} should not find a path",
            algo.name()
        );
        // Short-circuiting should mean visited_nodes is 0
        assert_eq!(
            result.stats.visited_nodes,
            0,
            "Algorithm {} should have 0 visited nodes due to short-circuit",
            algo.name()
        );
    }
}

#[test]
fn pathfinders_work_normally_when_no_index_present() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    for x in 0..3 {
        grid.set_cell(Point::new(x, 1), condor::Cell::Blocked);
    }

    // No index_reachability call here

    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
    let result = AStar.search(&grid, request);

    assert!(!result.is_found());
    // Without index, it should explore the component
    assert!(result.stats.visited_nodes > 0);
}
