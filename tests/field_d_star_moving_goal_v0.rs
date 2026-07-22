use condor::{
    Cell, FieldDStar, Grid, InterpolatedGridReplanner, InterpolatedPathOutcome, Point, Point2,
    SearchOutcome,
};

const EPSILON: f64 = 1e-9;

#[test]
fn field_d_star_fixed_goal_lane_uses_start_only_fallback() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
    let mut replanner = FieldDStar::new();

    let initial = replanner
        .initialize(&grid, request)
        .expect("test request should be valid");
    assert!(matches!(
        initial.as_search_outcome(),
        SearchOutcome::Found {
            path: InterpolatedPathOutcome::Found(_),
            ..
        }
    ));

    let barrier = Point::new(1, 0);
    grid.set_cell(barrier, Cell::Blocked)
        .expect("barrier point should be valid");
    replanner.update_cell(barrier, Cell::Blocked);

    let repaired = replanner
        .replan()
        .expect("test request should be valid")
        .into_search_outcome();
    let SearchOutcome::Found {
        path: InterpolatedPathOutcome::Fallback(path),
        stats,
    } = repaired
    else {
        panic!("expected start-only fallback, got {repaired:?}");
    };
    assert_eq!(path.points().len(), 1);
    assert_point_eq(path.points()[0], request.start);
    assert!((path.cost() - 0.0).abs() <= EPSILON);
    let _visited_nodes = stats.visited_nodes;
}

fn assert_point_eq(actual: Point2, expected: Point2) {
    assert!((actual.x - expected.x).abs() <= EPSILON);
    assert!((actual.y - expected.y).abs() <= EPSILON);
}
