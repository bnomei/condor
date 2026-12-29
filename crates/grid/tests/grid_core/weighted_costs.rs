//! Weighted destination-cell cost contracts for the grid_core smoke target.
//!
//! Pins that A* and Dijkstra prefer lower total traversal cost over fewer hops
//! on small hand-built grids (not harness community packs).

use condor_grid::{AStar, Cell, Dijkstra, Grid, Pathfinder, Point, SearchRequest};

#[path = "support.rs"]
mod support;
use support::{assert_exact_path_cost, assert_no_path, assert_path_valid, expect_found_path};

fn point(x: usize, y: usize) -> Point {
    Point::new(x, y)
}

#[test]
fn ranked_search_validates_before_zero_k_and_counts_before_checking_caps() {
    use condor_grid::{BudgetExhausted, GridSearchError, SearchBudget, YenKShortest};

    let grid = Grid::new(2, 1).unwrap();
    let start = point(0, 0);
    let request =
        |goal| SearchRequest::new(start, goal).with_budget(SearchBudget::max_expansions(0));
    let none = YenKShortest { k: 0 };
    let outside = point(2, 0);
    assert_eq!(
        none.k_shortest(&grid, request(outside)),
        Err(GridSearchError::InvalidGoal { point: outside })
    );
    let empty = none.k_shortest(&grid, request(start)).unwrap();
    assert!(!empty.is_found());
    assert_eq!(empty.visited_nodes(), 0);

    let patrol = YenKShortest::default();
    let stationary = patrol.k_shortest(&grid, request(start)).unwrap();
    assert_eq!(stationary.path().unwrap()[0].steps(), [start]);
    assert_eq!(stationary.visited_nodes(), 1);
    assert_eq!(
        patrol.k_shortest(&grid, request(point(1, 0))),
        Err(GridSearchError::BudgetExhausted(
            BudgetExhausted::Expansions {
                limit: 0,
                expansions: 1
            }
        ))
    );
}

#[test]
fn ranked_ties_keep_dijkstra_steps_and_rerank_after_edits() {
    use condor_grid::{Path, YenKShortest};

    let mut grid = Grid::try_from_rows(["131", "111"]).unwrap();
    let trip = SearchRequest::new(point(0, 0), point(2, 0));
    let patrol = YenKShortest::default();
    let routes = patrol.k_shortest(&grid, trip).unwrap();
    let paths = routes.path().unwrap();
    assert_eq!(paths.first(), Dijkstra.search(&grid, trip).unwrap().path());
    assert_eq!(paths.iter().map(Path::cost).collect::<Vec<_>>(), [4, 4, 6]);
    assert_eq!(patrol.k_shortest(&grid, trip).unwrap().path(), Some(paths));

    grid.set_traversal_cost(point(1, 0), usize::MAX).unwrap();
    let revised = patrol.k_shortest(&grid, trip).unwrap();
    assert_eq!(revised.path().unwrap().len(), 1);
    assert_eq!(revised.path().unwrap()[0].cost(), 4);
    grid.set_cell(point(1, 1), Cell::Blocked).unwrap();
    assert!(!patrol.k_shortest(&grid, trip).unwrap().is_found());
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

#[test]
fn weighted_detour_toy_prefers_lower_total_cost_over_fewer_steps() {
    let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
    assert_eq!(grid.set_traversal_cost(point(1, 1), 5), Ok(()));
    assert_eq!(grid.set_traversal_cost(point(2, 1), 5), Ok(()));
    assert_eq!(grid.set_traversal_cost(point(3, 1), 5), Ok(()));

    let start = point(0, 1);
    let goal = point(4, 1);
    with_weighted_pathfinders(|name, pathfinder| {
        let result = pathfinder
            .search(&grid, SearchRequest::new(start, goal))
            .expect("test request should be valid");

        assert_exact_path_cost(&result, 6, name, "weighted-detour toy");
        let path = expect_found_path(&result, name, "weighted-detour toy");
        assert_eq!(path.cost(), 6);
        assert!(path.steps().contains(&point(0, 0)) || path.steps().contains(&point(0, 2)));
        assert_path_valid(
            &grid,
            path.steps(),
            start,
            goal,
            name,
            "weighted-detour toy",
        );
    });
}

#[test]
fn weighted_chokepoint_toy_uses_expensive_bridge_only_when_required() {
    let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
    for x in 0..5 {
        if x != 2 {
            grid.set_cell(point(x, 1), Cell::Blocked)
                .expect("grid edit should succeed");
        }
    }
    assert_eq!(grid.set_traversal_cost(point(2, 1), 7), Ok(()));

    let start = point(0, 0);
    let goal = point(4, 2);
    with_weighted_pathfinders(|name, pathfinder| {
        let result = pathfinder
            .search(&grid, SearchRequest::new(start, goal))
            .expect("test request should be valid");

        assert_exact_path_cost(&result, 12, name, "weighted-chokepoint toy");
        let path = expect_found_path(&result, name, "weighted-chokepoint toy");
        assert!(path.steps().contains(&point(2, 1)));
        assert_path_valid(
            &grid,
            path.steps(),
            start,
            goal,
            name,
            "weighted-chokepoint toy",
        );
    });
}

#[test]
fn weighted_unreachable_toy_reports_no_path() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    for x in 0..3 {
        grid.set_cell(point(x, 1), Cell::Blocked)
            .expect("grid edit should succeed");
    }
    assert_eq!(grid.set_traversal_cost(point(0, 0), 3), Ok(()));
    assert_eq!(grid.set_traversal_cost(point(2, 2), 4), Ok(()));

    with_weighted_pathfinders(|name, pathfinder| {
        let result = pathfinder
            .search(&grid, SearchRequest::new(point(0, 0), point(2, 2)))
            .expect("test request should be valid");
        assert_no_path(&result, name, "weighted-unreachable toy");
    });
}
