use condor::{
    Cell, FieldDStar, Grid, InterpolatedExpectedKind, InterpolatedGridReplanner,
    InterpolatedMovingGoalReplanner, InterpolatedPathOutcome, InterpolatedSearchError,
    InterpolatedSearchOutcome, InterpolatedSearchResult, InterpolatedTraversalCostModel, Point,
    Point2, SearchOutcome, interpolated_path_cost,
    replanning::load_interpolated_moving_goal_replan_trace_pack,
};

const EPSILON: f64 = 1e-9;

#[test]
fn field_d_star_reuses_the_landed_moving_goal_trace_pack() {
    let pack = load_interpolated_moving_goal_replan_trace_pack()
        .expect("moving-goal interpolated trace pack should load");

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)
                .expect("blocked fixture point should be valid");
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
                    grid.set_cell(point, cell)
                        .expect("fixture cell update should be valid");
                    replanner.update_cell(point, cell);
                }
                for cost_update in &step.cost_updates {
                    let point = Point::new(cost_update.point[0], cost_update.point[1]);
                    grid.set_traversal_cost(point, cost_update.cost)
                        .expect("fixture cost update should be valid");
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
                request.start,
                step.expected_kind,
                step.expected_cost,
                &step.witness_points(),
                result,
            );
        }
    }
}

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

fn assert_step_result(
    grid: &Grid,
    cost_model: InterpolatedTraversalCostModel,
    request_start: Point2,
    expected_kind: InterpolatedExpectedKind,
    expected_cost: Option<f64>,
    witness_points: &[Point2],
    result: InterpolatedSearchResult,
) {
    let result = result.map(InterpolatedSearchOutcome::into_search_outcome);
    match (expected_kind, result) {
        (
            InterpolatedExpectedKind::Found,
            Ok(SearchOutcome::Found {
                path: InterpolatedPathOutcome::Found(path),
                stats,
            }),
        ) => {
            assert_eq!(path.points().len(), witness_points.len());
            for (actual, expected) in path.points().iter().zip(witness_points.iter()) {
                assert_point_eq(*actual, *expected);
            }

            let expected_cost = expected_cost.expect("found steps must record a cost");
            assert!(
                (path.cost() - expected_cost).abs() <= EPSILON,
                "expected cost {expected_cost}, got {}",
                path.cost()
            );
            let derived_cost = interpolated_path_cost(grid, path.points(), cost_model)
                .expect("witness path should remain valid on the test grid");
            assert!((derived_cost - expected_cost).abs() <= EPSILON);
            let _visited_nodes = stats.visited_nodes;
        }
        (InterpolatedExpectedKind::NoPath, Ok(SearchOutcome::NoPath { stats })) => {
            assert!(expected_cost.is_none());
            let _visited_nodes = stats.visited_nodes;
        }
        (
            InterpolatedExpectedKind::NoPath,
            Ok(SearchOutcome::Found {
                path: InterpolatedPathOutcome::Fallback(path),
                stats,
            }),
        ) => {
            assert!(expected_cost.is_none());
            assert_eq!(path.points().len(), 1);
            assert_point_eq(path.points()[0], request_start);
            assert!((path.cost() - 0.0).abs() <= EPSILON);
            let _visited_nodes = stats.visited_nodes;
        }
        (
            InterpolatedExpectedKind::PartialPath,
            Ok(SearchOutcome::Found {
                path: InterpolatedPathOutcome::PartialPath(_),
                ..
            }),
        ) => {
            panic!("moving-goal FieldDStar pack should not require partial-path semantics yet");
        }
        (
            InterpolatedExpectedKind::Fallback,
            Ok(SearchOutcome::Found {
                path: InterpolatedPathOutcome::Fallback(_),
                ..
            }),
        ) => {
            panic!("moving-goal FieldDStar pack should not require fallback semantics yet");
        }
        (
            InterpolatedExpectedKind::InvalidStart,
            Err(InterpolatedSearchError::InvalidStart { .. }),
        ) => {}
        (
            InterpolatedExpectedKind::InvalidGoal,
            Err(InterpolatedSearchError::InvalidGoal { .. }),
        ) => {}
        (expected, actual) => panic!("expected {expected:?}, got {actual:?}"),
    }
}

fn assert_point_eq(actual: Point2, expected: Point2) {
    assert!((actual.x - expected.x).abs() <= EPSILON);
    assert!((actual.y - expected.y).abs() <= EPSILON);
}
