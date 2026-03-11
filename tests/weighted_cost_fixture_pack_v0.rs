use condor::{Cell, Dijkstra, Grid, Pathfinder, Point, SearchRequest};

mod support;
use support::{assert_exact_path_cost, assert_no_path, assert_path_valid, expect_found_path};

fn point(x: usize, y: usize) -> Point {
    Point::new(x, y)
}

#[test]
fn weighted_detour_toy_prefers_lower_total_cost_over_fewer_steps() {
    let mut grid = Grid::new(5, 3);
    assert!(grid.set_traversal_cost(point(1, 1), 5));
    assert!(grid.set_traversal_cost(point(2, 1), 5));
    assert!(grid.set_traversal_cost(point(3, 1), 5));

    let dijkstra = Dijkstra;
    let start = point(0, 1);
    let goal = point(4, 1);
    let result = dijkstra.search(&grid, SearchRequest::new(start, goal));

    assert_exact_path_cost(&result, 6, "dijkstra", "weighted-detour toy");
    let path = expect_found_path(&result, "dijkstra", "weighted-detour toy");
    assert_eq!(path.cost(), 6);
    assert!(path.steps().contains(&point(0, 0)) || path.steps().contains(&point(0, 2)));
    assert_path_valid(
        &grid,
        path.steps(),
        start,
        goal,
        "dijkstra",
        "weighted-detour toy",
    );
}

#[test]
fn weighted_chokepoint_toy_uses_expensive_bridge_only_when_required() {
    let mut grid = Grid::new(5, 3);
    for x in 0..5 {
        if x != 2 {
            assert!(grid.set_cell(point(x, 1), Cell::Blocked));
        }
    }
    assert!(grid.set_traversal_cost(point(2, 1), 7));

    let dijkstra = Dijkstra;
    let start = point(0, 0);
    let goal = point(4, 2);
    let result = dijkstra.search(&grid, SearchRequest::new(start, goal));

    assert_exact_path_cost(&result, 12, "dijkstra", "weighted-chokepoint toy");
    let path = expect_found_path(&result, "dijkstra", "weighted-chokepoint toy");
    assert!(path.steps().contains(&point(2, 1)));
    assert_path_valid(
        &grid,
        path.steps(),
        start,
        goal,
        "dijkstra",
        "weighted-chokepoint toy",
    );
}

#[test]
fn weighted_unreachable_toy_reports_no_path() {
    let mut grid = Grid::new(3, 3);
    for x in 0..3 {
        assert!(grid.set_cell(point(x, 1), Cell::Blocked));
    }
    assert!(grid.set_traversal_cost(point(0, 0), 3));
    assert!(grid.set_traversal_cost(point(2, 2), 4));

    let dijkstra = Dijkstra;
    let result = dijkstra.search(&grid, SearchRequest::new(point(0, 0), point(2, 2)));

    assert_no_path(&result, "dijkstra", "weighted-unreachable toy");
}
