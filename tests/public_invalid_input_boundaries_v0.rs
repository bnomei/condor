use std::panic::{AssertUnwindSafe, catch_unwind};

use condor::{
    AStar, AnyAnglePath, Bfs, Cell, DStarLite, Dijkstra, FieldDStar, Grid, GridReplanner,
    HPAStarBuilder, HierarchicalGridBuilder, InterpolatedGridReplanner, InterpolatedPath,
    InterpolatedSearchRequest, JumpPointSearch, Path, Pathfinder, Point, Point2, PolygonPath,
    PreparedHierarchicalGrid, RectangularSymmetryReduction, SearchRequest,
};

#[test]
fn grid_new_reports_invalid_dimensions_without_panicking() {
    for (width, height, expected_message) in [
        (0, 1, "grid width must be greater than zero"),
        (1, 0, "grid height must be greater than zero"),
        (0, 0, "grid width must be greater than zero"),
    ] {
        let error = does_not_panic(|| Grid::new(width, height))
            .expect_err("invalid dimensions should return an error");
        assert_eq!(error.message(), expected_message);
        assert_eq!(error.to_string(), expected_message);

        let result = does_not_panic(|| Grid::try_new(width, height));
        let error = result.expect_err("invalid dimensions should return an error");
        assert_eq!(error.message(), expected_message);
        assert_eq!(error.to_string(), expected_message);
    }
}

#[test]
fn grid_new_reports_oversized_dimensions_without_panicking() {
    let error = does_not_panic(|| Grid::new(usize::MAX, 2))
        .expect_err("overflowing dimensions should return an error");
    assert_eq!(error.message(), "grid cell count overflows usize");
    assert_eq!(error.to_string(), "grid cell count overflows usize");
}

#[test]
fn grid_set_traversal_cost_reports_invalid_user_updates_without_panicking() {
    let result = does_not_panic(|| {
        let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
        grid.set_traversal_cost(Point::new(0, 0), 0)
    });
    let error = result.expect_err("zero cost should return an error");
    assert_eq!(error.message(), "traversal cost must be greater than zero");

    let result = does_not_panic(|| {
        let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
        grid.try_set_traversal_cost(Point::new(0, 0), 0)
    });
    let error = result.expect_err("zero cost should return an error");
    assert_eq!(error.message(), "traversal cost must be greater than zero");

    let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
    assert_eq!(grid.set_traversal_cost(Point::new(9, 9), 4), Ok(false));
    assert_eq!(grid.try_set_traversal_cost(Point::new(9, 9), 4), Ok(false));
    assert!(grid.set_cell(Point::new(1, 1), Cell::Blocked));
    assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 4), Ok(false));
    assert_eq!(grid.try_set_traversal_cost(Point::new(1, 1), 4), Ok(false));
}

#[test]
fn public_grid_pathfinders_return_not_found_for_invalid_requests_without_panicking() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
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
fn public_hierarchical_grid_rejects_invalid_input_without_panicking() {
    let error = does_not_panic(|| HPAStarBuilder::new(0))
        .expect_err("zero cluster size should return an error");
    assert_eq!(
        error.message(),
        "HPA* cluster size must be greater than zero"
    );

    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    assert!(grid.set_cell(Point::new(1, 1), Cell::Blocked));
    let hpa = HPAStarBuilder::new(2)
        .expect("cluster size is positive")
        .preprocess(&grid)
        .expect("valid grid should preprocess");

    for request in [
        SearchRequest::new(Point::new(9, 9), Point::new(9, 9)),
        SearchRequest::new(Point::new(1, 1), Point::new(1, 1)),
        SearchRequest::new(Point::new(9, 0), Point::new(2, 2)),
        SearchRequest::new(Point::new(0, 0), Point::new(9, 2)),
    ] {
        let result = does_not_panic(|| hpa.search(request));
        assert!(!result.is_found());
        assert_eq!(result.stats.path_cost, None);
    }
}

#[test]
fn public_replanner_cost_updates_return_typed_errors_without_panicking() {
    let grid = Grid::new(3, 3).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));

    let mut d_star = DStarLite::new();
    d_star.initialize(&grid, request);
    let error = does_not_panic(|| d_star.update_cost(Point::new(0, 0), 0))
        .expect_err("zero grid replanner cost should return an error");
    assert_eq!(error.message(), "traversal cost must be greater than zero");
    assert_eq!(
        does_not_panic(|| d_star.update_cost(Point::new(9, 9), 4)),
        Ok(false)
    );

    let mut field_d_star = FieldDStar::new();
    field_d_star.initialize(
        &grid,
        InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5)),
    );
    let error = does_not_panic(|| field_d_star.update_cost(Point::new(0, 0), 0))
        .expect_err("zero interpolated replanner cost should return an error");
    assert_eq!(error.message(), "traversal cost must be greater than zero");
    assert_eq!(
        does_not_panic(|| field_d_star.update_cost(Point::new(9, 9), 4)),
        Ok(false)
    );
}

#[test]
fn public_replanner_cell_updates_ignore_invalid_points_without_panicking() {
    let grid = Grid::new(3, 3).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));

    let mut d_star = DStarLite::new();
    let initial = d_star.initialize(&grid, request);
    assert!(initial.is_found());

    does_not_panic(|| d_star.update_cell(Point::new(9, 9), Cell::Blocked));
    let repaired = does_not_panic(|| d_star.replan());

    assert!(repaired.is_found());
    assert_eq!(repaired.stats.path_cost, initial.stats.path_cost);
}

#[test]
fn empty_public_path_builders_return_typed_errors_without_panicking() {
    let error = does_not_panic(|| Path::from_steps(Vec::new()))
        .expect_err("empty grid paths should return an error");
    assert_eq!(error.message(), "paths must contain at least one point");
    assert_eq!(error.to_string(), "paths must contain at least one point");

    let error = does_not_panic(|| Path::from_steps_with_cost(Vec::new(), 0))
        .expect_err("empty weighted grid paths should return an error");
    assert_eq!(error.message(), "paths must contain at least one point");

    let error = does_not_panic(|| PolygonPath::from_points(Vec::<Point2>::new()))
        .expect_err("empty polygon paths should return an error");
    assert_eq!(
        error.message(),
        "polygon paths must contain at least one point"
    );
    assert_eq!(
        error.to_string(),
        "polygon paths must contain at least one point"
    );

    let error = does_not_panic(|| PolygonPath::from_points_with_cost(Vec::<Point2>::new(), 0.0))
        .expect_err("empty weighted polygon paths should return an error");
    assert_eq!(
        error.message(),
        "polygon paths must contain at least one point"
    );

    let error = does_not_panic(|| AnyAnglePath::from_points(Vec::<Point2>::new()))
        .expect_err("empty any-angle paths should return an error");
    assert_eq!(
        error.message(),
        "any-angle paths must contain at least one point"
    );
    assert_eq!(
        error.to_string(),
        "any-angle paths must contain at least one point"
    );

    let error = does_not_panic(|| AnyAnglePath::from_points_with_cost(Vec::<Point2>::new(), 0.0))
        .expect_err("empty weighted any-angle paths should return an error");
    assert_eq!(
        error.message(),
        "any-angle paths must contain at least one point"
    );

    let error = does_not_panic(|| InterpolatedPath::from_points(Vec::<Point2>::new(), 0.0))
        .expect_err("empty interpolated paths should return an error");
    assert_eq!(
        error.message(),
        "interpolated paths must contain at least one point"
    );
    assert_eq!(
        error.to_string(),
        "interpolated paths must contain at least one point"
    );
}

fn does_not_panic<T>(operation: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(operation))
        .expect("public invalid-input boundary should not panic")
}
