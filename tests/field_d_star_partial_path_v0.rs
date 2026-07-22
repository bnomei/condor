use condor::{
    Cell, FieldDStar, Grid, InterpolatedExpectedKind, InterpolatedGridReplanner,
    InterpolatedMovingGoalReplanner, Point, Point2,
};

#[test]
fn field_d_star_keeps_partial_path_and_invalid_goal_distinct() {
    let mut grid = Grid::new(4, 1).expect("grid dimensions are valid");
    let request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
    let mut replanner = FieldDStar::new();

    let initial = replanner
        .initialize(&grid, request)
        .expect("test request should be valid");
    assert_eq!(initial.expected_kind(), InterpolatedExpectedKind::Found);

    let barrier = Point::new(2, 0);
    let _ = grid.set_cell(barrier, Cell::Blocked);
    replanner.update_cell(barrier, Cell::Blocked);

    let partial = replanner.replan().expect("test request should be valid");
    assert_eq!(
        partial.expected_kind(),
        InterpolatedExpectedKind::PartialPath
    );

    replanner.update_goal(Point2::new(4.5, 0.5));
    let invalid = replanner.replan();
    assert!(matches!(
        invalid,
        Err(condor::InterpolatedSearchError::InvalidGoal { .. })
    ));
}
