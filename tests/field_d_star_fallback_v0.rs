use condor::{
    Cell, FieldDStar, Grid, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner,
    InterpolatedPathOutcome, InterpolatedSearchError, Point, Point2, SearchOutcome,
};
#[test]
fn field_d_star_keeps_fallback_partial_path_and_invalid_goal_distinct() {
    let mut replanner = FieldDStar::new();

    let mut fallback_grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let fallback_request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
    let initial = replanner
        .initialize(&fallback_grid, fallback_request)
        .expect("test request should be valid");
    assert!(matches!(
        initial.as_search_outcome(),
        SearchOutcome::Found {
            path: InterpolatedPathOutcome::Found(_),
            ..
        }
    ));

    let barrier = Point::new(1, 0);
    fallback_grid
        .set_cell(barrier, Cell::Blocked)
        .expect("barrier point should be valid");
    replanner.update_cell(barrier, Cell::Blocked);
    let fallback = replanner.replan().expect("test request should be valid");
    assert!(matches!(
        fallback.as_search_outcome(),
        SearchOutcome::Found {
            path: InterpolatedPathOutcome::Fallback(_),
            ..
        }
    ));

    let mut partial_grid = Grid::new(4, 1).expect("grid dimensions are valid");
    let partial_request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
    let _ = replanner
        .initialize(&partial_grid, partial_request)
        .expect("test request should be valid");
    let partial_barrier = Point::new(2, 0);
    partial_grid
        .set_cell(partial_barrier, Cell::Blocked)
        .expect("partial barrier point should be valid");
    replanner.update_cell(partial_barrier, Cell::Blocked);
    let partial = replanner.replan().expect("test request should be valid");
    assert!(matches!(
        partial.as_search_outcome(),
        SearchOutcome::Found {
            path: InterpolatedPathOutcome::PartialPath(_),
            ..
        }
    ));

    replanner.update_goal(Point2::new(4.5, 0.5));
    let invalid = replanner.replan();
    assert!(matches!(
        invalid,
        Err(InterpolatedSearchError::InvalidGoal { .. })
    ));
}

#[test]
fn field_d_star_finds_path_for_off_center_endpoints_around_blocked_center() {
    let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("blocked center should be valid");

    let request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.2, 0.2), Point2::new(2.8, 2.8));
    let mut replanner = FieldDStar::new();
    let result = replanner
        .initialize(&grid, request)
        .expect("test request should be valid");

    assert!(
        matches!(
            result.as_search_outcome(),
            SearchOutcome::Found {
                path: InterpolatedPathOutcome::Found(_),
                ..
            }
        ),
        "expected Found via detour around blocked center, got {result:?}"
    );
}
