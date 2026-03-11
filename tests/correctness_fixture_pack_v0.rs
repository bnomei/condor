use condor::{AStar, Bfs, Cell, Grid, Pathfinder, Point, SearchRequest};

// Weighted executable fixtures stay deferred until weighted semantics land.

fn point(x: usize, y: usize) -> Point {
    Point::new(x, y)
}

fn block_cells(grid: &mut Grid, blocked: &[(usize, usize)]) {
    for &(x, y) in blocked {
        assert!(grid.set_cell(point(x, y), Cell::Blocked));
    }
}

fn with_pathfinders(mut f: impl FnMut(&str, &dyn Pathfinder)) {
    let bfs = Bfs;
    let astar = AStar;

    for (name, pathfinder) in [
        ("bfs", &bfs as &dyn Pathfinder),
        ("astar", &astar as &dyn Pathfinder),
    ] {
        f(name, pathfinder);
    }
}

fn run_pathfinder(
    pathfinder: &dyn Pathfinder,
    grid: &Grid,
    start: Point,
    goal: Point,
) -> condor::SearchResult {
    pathfinder.search(grid, SearchRequest::new(start, goal))
}

fn assert_path_valid(grid: &Grid, path: &[Point], start: Point, goal: Point, algorithm: &str) {
    assert_eq!(path.first(), Some(&start));
    assert_eq!(path.last(), Some(&goal));

    for step in path {
        assert!(
            grid.contains(*step),
            "{algorithm} returned an out-of-bounds step"
        );
        assert!(
            grid.is_walkable(*step),
            "{algorithm} returned a blocked step"
        );
    }

    for pair in path.windows(2) {
        let dx = pair[0].x.abs_diff(pair[1].x);
        let dy = pair[0].y.abs_diff(pair[1].y);
        assert_eq!(
            dx + dy,
            1,
            "{algorithm} path steps must move one cardinal cell"
        );
    }
}

#[test]
fn unique_path_toy_requires_exact_shape_and_cost() {
    let mut grid = Grid::new(4, 2);
    block_cells(&mut grid, &[(1, 0), (2, 0)]);

    let start = point(0, 0);
    let goal = point(3, 0);
    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, start, goal);

        assert!(result.is_found(), "{name} should find the unique-path toy");
        assert_eq!(
            result.stats.path_cost,
            Some(5),
            "{name} should preserve exact cost"
        );

        let path = result.path.expect("path should exist");
        let expected = vec![
            point(0, 0),
            point(0, 1),
            point(1, 1),
            point(2, 1),
            point(3, 1),
            point(3, 0),
        ];
        assert_eq!(
            path.steps(),
            expected.as_slice(),
            "{name} should preserve exact path shape"
        );
        assert_path_valid(&grid, path.steps(), start, goal, name);
    });
}

#[test]
fn unreachable_toy_requires_explicit_no_path() {
    let mut grid = Grid::new(3, 3);
    block_cells(&mut grid, &[(0, 1), (1, 1), (2, 1)]);

    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, point(0, 0), point(2, 2));

        assert!(!result.is_found(), "{name} should report no path");
        assert!(
            result.path.is_none(),
            "{name} should not return a bogus path"
        );
        assert_eq!(
            result.stats.path_cost, None,
            "{name} should report no path cost"
        );
        assert!(
            result.stats.visited_nodes > 0,
            "{name} should still report search work"
        );
    });
}

#[test]
fn multi_shortest_path_toy_checks_cost_without_forcing_shape() {
    let mut grid = Grid::new(3, 3);
    block_cells(&mut grid, &[(1, 1)]);

    let start = point(0, 0);
    let goal = point(2, 2);
    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, start, goal);

        assert!(result.is_found(), "{name} should find the multi-path toy");
        assert_eq!(
            result.stats.path_cost,
            Some(4),
            "{name} should preserve optimal cost"
        );

        let path = result.path.expect("path should exist");
        assert_eq!(
            path.len(),
            5,
            "{name} should preserve the expected path length"
        );
        assert_path_valid(&grid, path.steps(), start, goal, name);
    });
}

#[test]
fn chokepoint_toy_requires_correct_path_through_bridge() {
    let mut grid = Grid::new(5, 3);
    block_cells(&mut grid, &[(0, 1), (1, 1), (3, 1), (4, 1)]);

    let start = point(0, 0);
    let goal = point(4, 2);
    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, start, goal);

        assert!(result.is_found(), "{name} should find the chokepoint toy");
        assert_eq!(
            result.stats.path_cost,
            Some(6),
            "{name} should preserve exact cost"
        );

        let path = result.path.expect("path should exist");
        assert!(
            path.steps().contains(&point(2, 1)),
            "{name} should route through the bridge"
        );
        assert_path_valid(&grid, path.steps(), start, goal, name);
    });
}
