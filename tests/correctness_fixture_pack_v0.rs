#[path = "support/mod.rs"]
mod support;

use condor::{
    AStar, Bfs, BidirectionalBfs, Cell, Dijkstra, Grid, JumpPointSearch, Pathfinder, Point,
    RectangularSymmetryReduction, SearchRequest,
};
use support::{assert_exact_path_cost, assert_no_path, assert_path_valid, expect_found_path};

fn point(x: usize, y: usize) -> Point {
    Point::new(x, y)
}

fn block_cells(grid: &mut Grid, blocked: &[(usize, usize)]) {
    for &(x, y) in blocked {
        grid.set_cell(point(x, y), Cell::Blocked)
            .expect("fixture point is in bounds");
    }
}

fn with_pathfinders(mut f: impl FnMut(&str, &dyn Pathfinder)) {
    let bfs = Bfs;
    let astar = AStar;
    let bidirectional_bfs = BidirectionalBfs;
    let dijkstra = Dijkstra;
    let jump_point_search = JumpPointSearch;
    let rectangular_symmetry_reduction = RectangularSymmetryReduction;

    for (name, pathfinder) in [
        ("bfs", &bfs as &dyn Pathfinder),
        ("astar", &astar as &dyn Pathfinder),
        ("bidirectional-bfs", &bidirectional_bfs as &dyn Pathfinder),
        ("dijkstra", &dijkstra as &dyn Pathfinder),
        ("jump-point-search", &jump_point_search as &dyn Pathfinder),
        (
            "rectangular-symmetry-reduction",
            &rectangular_symmetry_reduction as &dyn Pathfinder,
        ),
    ] {
        f(name, pathfinder);
    }
}

fn run_pathfinder(
    pathfinder: &dyn Pathfinder,
    grid: &Grid,
    start: Point,
    goal: Point,
) -> condor::SearchOutcome<condor::Path, condor::SearchStats> {
    pathfinder
        .search(grid, SearchRequest::new(start, goal))
        .expect("fixture request should be valid")
}

#[test]
fn unique_path_toy_requires_exact_shape_and_cost() {
    let mut grid = Grid::new(4, 2).expect("grid dimensions are valid");
    block_cells(&mut grid, &[(1, 0), (2, 0)]);

    let start = point(0, 0);
    let goal = point(3, 0);
    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, start, goal);
        assert_exact_path_cost(&result, 5, name, "unique-path toy");
        let path = expect_found_path(&result, name, "unique-path toy");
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
        assert_path_valid(&grid, path.steps(), start, goal, name, "unique-path toy");
    });
}

#[test]
fn unreachable_toy_requires_explicit_no_path() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    block_cells(&mut grid, &[(0, 1), (1, 1), (2, 1)]);

    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, point(0, 0), point(2, 2));
        assert_no_path(&result, name, "unreachable toy");
        assert!(
            result.visited_nodes() > 0,
            "{name} should still report search work"
        );
    });
}

#[test]
fn multi_shortest_path_toy_checks_cost_without_forcing_shape() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    block_cells(&mut grid, &[(1, 1)]);

    let start = point(0, 0);
    let goal = point(2, 2);
    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, start, goal);
        assert_exact_path_cost(&result, 4, name, "multi-shortest-path toy");
        let path = expect_found_path(&result, name, "multi-shortest-path toy");
        assert_eq!(
            path.len(),
            5,
            "{name} should preserve the expected path length"
        );
        assert_path_valid(
            &grid,
            path.steps(),
            start,
            goal,
            name,
            "multi-shortest-path toy",
        );
    });
}

#[test]
fn chokepoint_toy_requires_correct_path_through_bridge() {
    let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
    block_cells(&mut grid, &[(0, 1), (1, 1), (3, 1), (4, 1)]);

    let start = point(0, 0);
    let goal = point(4, 2);
    with_pathfinders(|name, pathfinder| {
        let result = run_pathfinder(pathfinder, &grid, start, goal);
        assert_exact_path_cost(&result, 6, name, "chokepoint toy");
        let path = expect_found_path(&result, name, "chokepoint toy");
        assert!(
            path.steps().contains(&point(2, 1)),
            "{name} should route through the bridge"
        );
        assert_path_valid(&grid, path.steps(), start, goal, name, "chokepoint toy");
    });
}
