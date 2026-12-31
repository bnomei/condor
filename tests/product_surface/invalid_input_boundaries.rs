//! Distinguish invalid inputs and budget errors from valid searches with no route.

use std::panic::{AssertUnwindSafe, catch_unwind};

use condor::{
    AStar, AnyAnglePath, AnyAnglePathBuildError, Bfs, BudgetExhausted, Cell, DStarLite, Dijkstra,
    FieldDStar, Grid, GridBuildError, GridEditError, GridReplanner, GridSearchError,
    HPAStarBuilder, HierarchicalGridBuilder, InterpolatedGridReplanner, InterpolatedPath,
    InterpolatedPathBuildError, InterpolatedSearchRequest, JumpPointSearch, Path, PathBuildError,
    Pathfinder, Point, Point2, PolygonPath, PolygonPathBuildError, PreparedHierarchicalGrid,
    RectangularSymmetryReduction, SearchBudget, SearchRequest,
};

#[test]
fn fixed_trip_previews_reject_invalid_input_without_committing_edits() {
    use condor::{DoorAtlas, DoorAtlasError, EditBand, EditBandError};

    let grid = condor::grid![".#."].unwrap();
    let [start, door, goal, outside] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    let invalid = GridSearchError::InvalidStart { point: door };
    assert_eq!(
        DoorAtlas::new(&grid, door, goal, &[outside]).err(),
        Some(DoorAtlasError::Endpoint(invalid))
    );
    assert_eq!(EditBand::new(&grid, door, goal).err(), Some(invalid));
    for bad in [start, goal, door, outside] {
        assert_eq!(
            DoorAtlas::new(&grid, start, goal, &[door, bad]).err(),
            Some(DoorAtlasError::InvalidDoor(bad))
        );
    }
    let atlas = DoorAtlas::new(&grid, start, goal, &[door]).unwrap();
    let count: condor_grid::DoorAtlasError = DoorAtlasError::WrongDoorCount;
    assert_eq!(atlas.query(&[]), Err(count));
    assert_eq!(
        atlas.query(&[None, None]),
        Err(DoorAtlasError::WrongDoorCount)
    );
    let open = std::num::NonZeroUsize::new(1);
    assert_eq!(atlas.query(&[open]).unwrap().unwrap().cost(), 2);

    let mut band = EditBand::new(&grid, start, goal).unwrap();
    let bounds: condor_grid::EditBandError = EditBandError::Edit(GridEditError::OutOfBounds {
        point: outside,
        width: 3,
        height: 1,
    });
    assert_eq!(
        band.preview(&[(door, open), (start, None), (outside, None)]),
        Err(bounds)
    );
    assert_eq!(
        band.preview(&[(goal, None), (start, None)]),
        Err(EditBandError::Endpoint(GridSearchError::InvalidStart {
            point: start
        }))
    );
    assert_eq!(
        band.preview(&[(goal, None), (start, None), (start, open)]),
        Err(EditBandError::Endpoint(GridSearchError::InvalidGoal {
            point: goal
        }))
    );
    assert_eq!(band.preview(&[]), Ok(None));
    assert_eq!(
        band.preview(&[(door, open)]),
        Ok(Some((2, vec![start, door, goal])))
    );
}

#[test]
fn pinned_trips_distinguish_invalid_endpoints_overflow_and_disconnection() {
    use condor::{RoutePinError, RoutePins};

    let mut grid = condor::grid!["...#"].unwrap();
    let [a, b, c, wall] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    assert_eq!(
        RoutePins::new(&grid, wall, wall).err(),
        Some(GridSearchError::InvalidStart { point: wall })
    );
    grid.set_traversal_cost(b, usize::MAX).unwrap();
    let trip = |goal| RoutePins::new(&grid, a, goal).unwrap().query(&[], |_| None);
    assert_eq!(trip(b).unwrap().cost(), usize::MAX);
    assert_eq!(trip(c), Err(RoutePinError::PriceOverflow));
    grid.set_cell(b, Cell::Blocked).unwrap();
    assert_eq!(
        RoutePins::new(&grid, a, c).unwrap().query(&[], |_| None),
        Err(RoutePinError::NoRoute)
    );
}

#[test]
fn toll_previews_distinguish_invalid_cells_and_absent_routes() {
    use condor::{TollPreview, TollSlider, TollWindows};

    let grid = condor::grid!["..#."].unwrap();
    let [a, goal, wall, island] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    assert_eq!(
        TollWindows::new(&grid, wall).err(),
        Some(GridSearchError::InvalidGoal { point: wall })
    );
    let windows = TollWindows::new(&grid, goal).unwrap();
    assert!(windows.slider(wall).is_none());
    let slider: TollSlider<'_> = windows.slider(goal).unwrap();
    let view: TollPreview<'_> = slider.preview(std::num::NonZeroUsize::MAX).unwrap();
    assert_eq!(view.price(a), Ok(Some(usize::MAX)));
    assert_eq!(
        view.query(wall),
        Err(GridSearchError::InvalidStart { point: wall })
    );
    assert_eq!(view.query(island), Ok(None));
}

#[test]
fn grid_new_reports_invalid_dimensions_without_panicking() {
    for (width, height, expected) in [
        (0, 1, GridBuildError::ZeroWidth),
        (1, 0, GridBuildError::ZeroHeight),
        (0, 0, GridBuildError::ZeroWidth),
    ] {
        let error = does_not_panic(|| Grid::new(width, height))
            .expect_err("invalid dimensions should return an error");
        assert_eq!(error, expected);
    }
}

#[test]
fn grid_new_reports_oversized_dimensions_without_panicking() {
    let error = does_not_panic(|| Grid::new(usize::MAX, 2))
        .expect_err("overflowing dimensions should return an error");
    assert_eq!(
        error,
        GridBuildError::CellCountOverflow {
            width: usize::MAX,
            height: 2,
        }
    );
}

#[test]
fn grid_set_traversal_cost_reports_invalid_user_updates_without_panicking() {
    let result = does_not_panic(|| {
        let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
        grid.set_traversal_cost(Point::new(0, 0), 0)
    });
    let error = result.expect_err("zero cost should return an error");
    assert_eq!(
        error,
        GridEditError::ZeroTraversalCost {
            point: Point::new(0, 0),
        }
    );

    let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
    assert_eq!(
        grid.set_traversal_cost(Point::new(9, 9), 4),
        Err(GridEditError::OutOfBounds {
            point: Point::new(9, 9),
            width: 2,
            height: 2,
        })
    );
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("point is in bounds");
    assert_eq!(
        grid.set_traversal_cost(Point::new(1, 1), 4),
        Err(GridEditError::BlockedCell {
            point: Point::new(1, 1),
        })
    );
}

#[test]
fn public_grid_pathfinders_honor_expansion_budget() {
    let grid = Grid::new(8, 1).expect("grid dimensions are valid");
    // The goal is reachable. Exhausting the budget must not look like a missing path.
    let request = SearchRequest::new(Point::new(0, 0), Point::new(7, 0))
        .with_budget(SearchBudget::max_expansions(1));
    let pathfinders: &[&dyn Pathfinder] = &[&AStar, &Bfs, &Dijkstra, &JumpPointSearch];
    for pathfinder in pathfinders {
        match does_not_panic(|| pathfinder.search(&grid, request)) {
            Err(error) => assert!(
                matches!(
                    error,
                    GridSearchError::BudgetExhausted(BudgetExhausted::Expansions { limit: 1, .. })
                ),
                "{} should surface BudgetExhausted, got {error:?}",
                pathfinder.name()
            ),
            Ok(outcome) => panic!(
                "{} should exhaust budget, got Ok({outcome:?})",
                pathfinder.name()
            ),
        }
    }
}

#[test]
fn public_grid_pathfinders_return_errors_for_invalid_requests_without_panicking() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("point is in bounds");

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
                result.is_err(),
                "{} should reject {label}",
                pathfinder.name()
            );
        }
    }
}

#[test]
fn public_hierarchical_grid_rejects_invalid_input_without_panicking() {
    let error = does_not_panic(|| HPAStarBuilder::new(0))
        .expect_err("zero cluster size should return an error");
    assert!(matches!(
        error,
        condor::HierarchicalGridBuildError::InvalidClusterSize
    ));

    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("point is in bounds");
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
        assert!(result.is_err());
    }
}

#[test]
fn public_replanner_cost_updates_return_typed_errors_without_panicking() {
    let grid = Grid::new(3, 3).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));

    let mut d_star = DStarLite::new();
    d_star.initialize(&grid, request).expect("request is valid");
    let error = does_not_panic(|| d_star.update_cost(Point::new(0, 0), 0))
        .expect_err("zero grid replanner cost should return an error");
    assert!(matches!(error, GridEditError::ZeroTraversalCost { .. }));
    assert!(matches!(
        does_not_panic(|| d_star.update_cost(Point::new(9, 9), 4)),
        Err(GridEditError::OutOfBounds { .. })
    ));

    let mut field_d_star = FieldDStar::new();
    field_d_star
        .initialize(
            &grid,
            InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5)),
        )
        .expect("request is valid");
    let error = does_not_panic(|| field_d_star.update_cost(Point::new(0, 0), 0))
        .expect_err("zero interpolated replanner cost should return an error");
    assert!(matches!(error, GridEditError::ZeroTraversalCost { .. }));
    assert!(matches!(
        does_not_panic(|| field_d_star.update_cost(Point::new(9, 9), 4)),
        Err(GridEditError::OutOfBounds { .. })
    ));
}

#[test]
fn public_replanner_cell_updates_ignore_invalid_points_without_panicking() {
    let grid = Grid::new(3, 3).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));

    let mut d_star = DStarLite::new();
    let initial = d_star.initialize(&grid, request).expect("request is valid");
    assert!(initial.is_found());

    does_not_panic(|| d_star.update_cell(Point::new(9, 9), Cell::Blocked));
    let repaired = does_not_panic(|| d_star.replan()).expect("request remains valid");

    assert!(repaired.is_found());
    assert_eq!(repaired.cost(), initial.cost());
}

#[test]
fn empty_public_path_builders_return_typed_errors_without_panicking() {
    let error = does_not_panic(|| Path::from_steps(Vec::new()))
        .expect_err("empty grid paths should return an error");
    assert_eq!(error, PathBuildError::Empty);
    assert_eq!(error.to_string(), "paths must contain at least one point");

    let error = does_not_panic(|| Path::from_steps_with_cost(Vec::new(), 0))
        .expect_err("empty weighted grid paths should return an error");
    assert_eq!(error, PathBuildError::Empty);

    let error = does_not_panic(|| PolygonPath::from_points(Vec::<Point2>::new()))
        .expect_err("empty polygon paths should return an error");
    assert_eq!(error, PolygonPathBuildError::Empty);
    assert_eq!(
        error.to_string(),
        "polygon paths must contain at least one point"
    );

    let error = does_not_panic(|| PolygonPath::from_points_with_cost(Vec::<Point2>::new(), 0.0))
        .expect_err("empty weighted polygon paths should return an error");
    assert_eq!(error, PolygonPathBuildError::Empty);

    let error = does_not_panic(|| AnyAnglePath::from_points(Vec::<Point2>::new()))
        .expect_err("empty any-angle paths should return an error");
    assert_eq!(error, AnyAnglePathBuildError::Empty);
    assert_eq!(
        error.to_string(),
        "any-angle paths must contain at least one point"
    );

    let error = does_not_panic(|| AnyAnglePath::from_points_with_cost(Vec::<Point2>::new(), 0.0))
        .expect_err("empty weighted any-angle paths should return an error");
    assert_eq!(error, AnyAnglePathBuildError::Empty);

    let error = does_not_panic(|| InterpolatedPath::from_points(Vec::<Point2>::new(), 0.0))
        .expect_err("empty interpolated paths should return an error");
    assert_eq!(error, InterpolatedPathBuildError::Empty);
    assert_eq!(
        error.to_string(),
        "interpolated paths must contain at least one point"
    );
}

fn does_not_panic<T>(operation: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(operation))
        .expect("public invalid-input boundary should not panic")
}
