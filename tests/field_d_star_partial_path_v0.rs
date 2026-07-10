use condor::replanning::load_interpolated_partial_path_replan_trace_pack;
use condor::{
    Cell, FieldDStar, Grid, InterpolatedExpectedKind, InterpolatedGridReplanner,
    InterpolatedMovingGoalReplanner, InterpolatedSearchResult, InterpolatedTraversalCostModel,
    Point, Point2, interpolated_path_cost,
};

const EPSILON: f64 = 1e-9;

#[test]
fn field_d_star_reuses_the_landed_partial_path_trace_pack() {
    let pack = load_interpolated_partial_path_replan_trace_pack()
        .expect("partial-path interpolated trace pack should load");

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            let _ = grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked);
        }

        let mut request = trace.request();
        let mut replanner = FieldDStar::new();

        for (step_index, step) in trace.steps.iter().enumerate() {
            let result = if step_index == 0 {
                replanner.initialize(&grid, request)
            } else {
                for cell_update in &step.cell_updates {
                    let point = Point::new(cell_update.point[0], cell_update.point[1]);
                    let cell: Cell = cell_update.cell.into();
                    let _ = grid.set_cell(point, cell);
                    replanner.update_cell(point, cell);
                }
                for cost_update in &step.cost_updates {
                    let point = Point::new(cost_update.point[0], cost_update.point[1]);
                    let _ = grid.set_traversal_cost(point, cost_update.cost);
                    assert_eq!(replanner.update_cost(point, cost_update.cost), Ok(()));
                }
                if let Some(goal) = step.goal_point() {
                    request.goal = goal;
                    replanner.update_goal(goal);
                }
                replanner.replan()
            };

            assert_step_result(
                &grid,
                pack.cost_model,
                step.expected_kind,
                step.expected_cost,
                &step.witness_points(),
                result,
            );
        }
    }
}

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

fn assert_step_result(
    grid: &Grid,
    cost_model: InterpolatedTraversalCostModel,
    expected_kind: InterpolatedExpectedKind,
    expected_cost: Option<f64>,
    witness_points: &[Point2],
    result: InterpolatedSearchResult,
) {
    if matches!(
        expected_kind,
        InterpolatedExpectedKind::InvalidStart | InterpolatedExpectedKind::InvalidGoal
    ) {
        assert!(matches!(
            (expected_kind, result),
            (
                InterpolatedExpectedKind::InvalidStart,
                Err(condor::InterpolatedSearchError::InvalidStart { .. })
            ) | (
                InterpolatedExpectedKind::InvalidGoal,
                Err(condor::InterpolatedSearchError::InvalidGoal { .. })
            )
        ));
        return;
    }

    let outcome = result.expect("fixture request should be valid");
    assert_eq!(outcome.expected_kind(), expected_kind);
    match expected_kind {
        InterpolatedExpectedKind::Found | InterpolatedExpectedKind::PartialPath => {
            let path = outcome
                .path_outcome()
                .expect("path-bearing outcome should expose a path")
                .path();
            assert_eq!(path.points().len(), witness_points.len());
            for (actual, expected) in path.points().iter().zip(witness_points.iter()) {
                assert_point_eq(*actual, *expected);
            }

            let expected_cost = expected_cost.expect("path-bearing steps must record a cost");
            assert!(
                (path.cost() - expected_cost).abs() <= EPSILON,
                "expected cost {expected_cost}, got {}",
                path.cost()
            );
            let derived_cost = interpolated_path_cost(grid, path.points(), cost_model)
                .expect("witness path should remain valid on the test grid");
            assert!((derived_cost - expected_cost).abs() <= EPSILON);
            assert_eq!(outcome.cost(), Some(path.cost()));
        }
        InterpolatedExpectedKind::NoPath => {
            assert!(expected_cost.is_none());
            assert_eq!(outcome.cost(), None);
        }
        InterpolatedExpectedKind::Fallback => {
            panic!("partial-path FieldDStar pack should not require fallback semantics yet");
        }
        InterpolatedExpectedKind::InvalidStart | InterpolatedExpectedKind::InvalidGoal => {
            unreachable!("invalid requests returned above")
        }
    }
}

fn assert_point_eq(actual: Point2, expected: Point2) {
    assert!((actual.x - expected.x).abs() <= EPSILON);
    assert!((actual.y - expected.y).abs() <= EPSILON);
}
