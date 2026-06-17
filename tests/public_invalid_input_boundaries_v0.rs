use std::panic::{AssertUnwindSafe, catch_unwind};

use condor::{
    AStar, Bfs, Cell, Dijkstra, Grid, JumpPointSearch, Pathfinder, Point,
    RectangularSymmetryReduction, SearchRequest,
};

#[test]
fn grid_try_new_reports_invalid_dimensions_without_panicking() {
    for (width, height, expected_message) in [
        (0, 1, "grid width must be greater than zero"),
        (1, 0, "grid height must be greater than zero"),
        (0, 0, "grid width must be greater than zero"),
    ] {
        let result = does_not_panic(|| Grid::try_new(width, height));
        let error = result.expect_err("invalid dimensions should return an error");
        assert_eq!(error.message(), expected_message);
        assert_eq!(error.to_string(), expected_message);
    }
}

#[test]
fn grid_try_set_traversal_cost_reports_invalid_user_updates_without_panicking() {
    let result = does_not_panic(|| {
        let mut grid = Grid::new(2, 2);
        grid.try_set_traversal_cost(Point::new(0, 0), 0)
    });
    let error = result.expect_err("zero cost should return an error");
    assert_eq!(error.message(), "traversal cost must be greater than zero");

    let mut grid = Grid::new(2, 2);
    assert_eq!(grid.try_set_traversal_cost(Point::new(9, 9), 4), Ok(false));
    assert!(grid.set_cell(Point::new(1, 1), Cell::Blocked));
    assert_eq!(grid.try_set_traversal_cost(Point::new(1, 1), 4), Ok(false));
}

#[test]
fn public_grid_pathfinders_return_not_found_for_invalid_requests_without_panicking() {
    let mut grid = Grid::new(3, 3);
    assert!(grid.set_cell(Point::new(1, 1), Cell::Blocked));

    let cases = [
        (
            "start outside",
            SearchRequest::new(Point::new(9, 0), Point::new(2, 2)),
        ),
        (
            "goal outside",
            SearchRequest::new(Point::new(0, 0), Point::new(9, 2)),
        ),
        (
            "blocked start",
            SearchRequest::new(Point::new(1, 1), Point::new(2, 2)),
        ),
        (
            "blocked goal",
            SearchRequest::new(Point::new(0, 0), Point::new(1, 1)),
        ),
    ];

    let pathfinders: &[&dyn Pathfinder] = &[
        &AStar,
        &Bfs,
        &Dijkstra,
        &JumpPointSearch,
        &RectangularSymmetryReduction,
    ];

    for pathfinder in pathfinders {
        for (label, request) in cases {
            let result = does_not_panic(|| pathfinder.search(&grid, request));
            assert!(
                !result.is_found(),
                "{} should return not-found for {label}",
                pathfinder.name()
            );
            assert_eq!(result.stats.path_cost, None);
        }
    }
}

#[test]
fn legacy_panic_boundaries_are_limited_to_internal_invariants() {
    // Grid::new and Grid::set_traversal_cost remain convenience APIs for
    // repository-owned fixture construction and internal invariant violations.
    // User-triggerable input should go through Grid::try_new and
    // Grid::try_set_traversal_cost, which are covered above as non-panicking.
    assert!(catch_unwind(|| Grid::new(0, 1)).is_err());
    assert!(catch_unwind(|| Grid::new(1, 0)).is_err());

    let mut grid = Grid::new(1, 1);
    assert!(catch_unwind(move || grid.set_traversal_cost(Point::new(0, 0), 0)).is_err());
}

fn does_not_panic<T>(operation: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(operation))
        .expect("public invalid-input boundary should not panic")
}
