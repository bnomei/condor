use condor::{
    Cell, FieldDStar, Grid, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner,
    InterpolatedPath, InterpolatedPathBuildError, InterpolatedPathOutcome,
    InterpolatedPathOutcomeKind, InterpolatedSearchError, InterpolatedSearchOutcome,
    InterpolatedSearchRequest, InterpolatedSearchStats, InterpolatedTraversalCostModel, Point,
    Point2, SearchOutcome, best_partial_interpolated_path, interpolated_path_cost,
};

const EPSILON: f64 = 1e-9;

#[test]
fn on_grid_path_build_reports_precise_validation_variants() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let cost_model = InterpolatedTraversalCostModel::CellLengthWeightedV0;

    assert_eq!(
        InterpolatedPath::from_points_on_grid(&grid, Vec::new(), cost_model),
        Err(InterpolatedPathBuildError::Empty)
    );

    let non_finite = Point2::new(f64::NAN, 0.5);
    assert!(matches!(
        InterpolatedPath::from_points_on_grid(&grid, vec![non_finite], cost_model),
        Err(InterpolatedPathBuildError::NonFinitePoint { index: 0, point })
            if point.x.is_nan() && point.y == 0.5
    ));

    let outside = Point2::new(3.0, 0.5);
    assert_eq!(
        InterpolatedPath::from_points_on_grid(&grid, vec![outside], cost_model),
        Err(InterpolatedPathBuildError::PointOutOfGrid {
            index: 0,
            point: outside,
            width: 3,
            height: 1,
        })
    );

    grid.set_cell(Point::new(1, 0), Cell::Blocked)
        .expect("blocked test cell should be valid");
    let blocked = Point2::new(1.5, 0.5);
    assert_eq!(
        InterpolatedPath::from_points_on_grid(&grid, vec![blocked], cost_model),
        Err(InterpolatedPathBuildError::PointNotWalkable {
            index: 0,
            point: blocked,
            cell: Point::new(1, 0),
        })
    );

    let start = Point2::new(0.5, 0.5);
    let end = Point2::new(2.5, 0.5);
    assert_eq!(
        InterpolatedPath::from_points_on_grid(&grid, vec![start, end], cost_model),
        Err(InterpolatedPathBuildError::SegmentNotWalkable {
            index: 0,
            start,
            end,
        })
    );
}

#[test]
fn partial_path_helper_distinguishes_not_applicable_from_a_path() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
    let cost_model = InterpolatedTraversalCostModel::CellLengthWeightedV0;

    let connected = best_partial_interpolated_path(&grid, request, cost_model)
        .expect("valid partial-path construction");
    assert!(connected.is_none(), "connected requests are not applicable");

    grid.set_cell(Point::new(1, 0), Cell::Blocked)
        .expect("barrier point should be valid");
    let partial = best_partial_interpolated_path(&grid, request, cost_model)
        .expect("valid partial-path construction")
        .expect("disconnected request should produce a partial path");
    assert_eq!(partial.points(), &[request.start]);
}

#[test]
fn shared_result_surface_classifies_all_interpolated_outcomes() {
    let grid = Grid::new(2, 1).expect("grid dimensions are valid");
    let cost_model = InterpolatedTraversalCostModel::CellLengthWeightedV0;
    let path = InterpolatedPath::from_points_on_grid(
        &grid,
        vec![Point2::new(0.5, 0.5), Point2::new(1.5, 0.5)],
        cost_model,
    )
    .expect("test path should build");

    for (result, expected_kind, expected_outcome_kind, expected_visits) in [
        (
            InterpolatedSearchOutcome::found(
                InterpolatedPathOutcome::Found(path.clone()),
                InterpolatedSearchStats { visited_nodes: 3 },
            ),
            condor::InterpolatedExpectedKind::Found,
            Some(InterpolatedPathOutcomeKind::Found),
            3,
        ),
        (
            InterpolatedSearchOutcome::found(
                InterpolatedPathOutcome::PartialPath(path.clone()),
                InterpolatedSearchStats { visited_nodes: 5 },
            ),
            condor::InterpolatedExpectedKind::PartialPath,
            Some(InterpolatedPathOutcomeKind::PartialPath),
            5,
        ),
        (
            InterpolatedSearchOutcome::found(
                InterpolatedPathOutcome::Fallback(path.clone()),
                InterpolatedSearchStats { visited_nodes: 7 },
            ),
            condor::InterpolatedExpectedKind::Fallback,
            Some(InterpolatedPathOutcomeKind::Fallback),
            7,
        ),
        (
            InterpolatedSearchOutcome::no_path(InterpolatedSearchStats { visited_nodes: 11 }),
            condor::InterpolatedExpectedKind::NoPath,
            None,
            11,
        ),
    ] {
        assert_eq!(result.is_found(), expected_outcome_kind.is_some());
        assert_eq!(result.path().is_some(), expected_outcome_kind.is_some());
        assert_eq!(result.stats().visited_nodes, expected_visits);
        assert_eq!(result.expected_kind(), expected_kind);
        assert_eq!(
            result.cost(),
            expected_outcome_kind.map(|_| path.cost()),
            "the wrapper must delegate path cost for every path-bearing quality kind and return None for NoPath",
        );
        let outcome = result.path_outcome();
        assert_eq!(outcome.map(|outcome| outcome.kind()), expected_outcome_kind);

        if let Some(outcome) = outcome {
            assert_eq!(outcome.expected_kind(), expected_kind);
            assert_eq!(outcome.path().points(), path.points());
            assert_eq!(outcome.path().cost(), path.cost());
            assert_eq!(outcome.witness_points(), path.points().len());
            let derived_cost = outcome
                .derived_cost(&grid, cost_model)
                .expect("path-bearing outcome should derive a cost");
            assert!((derived_cost - path.cost()).abs() <= EPSILON);
        }

        let shared: SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats> =
            result.clone().into();
        let wrapped = InterpolatedSearchOutcome::from(shared.clone());
        assert_eq!(wrapped.as_search_outcome(), &shared);
        let round_trip: SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats> =
            wrapped.into();
        assert_eq!(round_trip, shared);
    }

    let invalid_start = InterpolatedSearchError::InvalidStart {
        point: Point2::new(-1.0, 0.5),
    };
    let invalid_goal = InterpolatedSearchError::InvalidGoal {
        point: Point2::new(2.5, 0.5),
    };
    assert!(matches!(
        invalid_start,
        InterpolatedSearchError::InvalidStart { .. }
    ));
    assert!(matches!(
        invalid_goal,
        InterpolatedSearchError::InvalidGoal { .. }
    ));
}

#[test]
fn shared_result_surface_reuses_fixed_and_moving_goal_field_d_star_outputs() {
    let mut partial_grid = Grid::new(4, 1).expect("grid dimensions are valid");
    let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
    let mut replanner = FieldDStar::new();

    let initial = replanner
        .initialize(&partial_grid, request)
        .expect("test request should be valid");
    let initial_outcome = initial
        .path_outcome()
        .expect("initial moving-goal result should expose a path outcome");
    assert_eq!(
        initial.expected_kind(),
        condor::InterpolatedExpectedKind::Found
    );
    assert_eq!(initial_outcome.kind(), InterpolatedPathOutcomeKind::Found);
    assert_eq!(
        initial_outcome.derived_cost(
            &partial_grid,
            InterpolatedTraversalCostModel::CellLengthWeightedV0
        ),
        Some(initial_outcome.path().cost())
    );

    let partial_barrier = Point::new(2, 0);
    let _ = partial_grid.set_cell(partial_barrier, Cell::Blocked);
    replanner.update_cell(partial_barrier, Cell::Blocked);
    let partial = replanner.replan().expect("test request should be valid");
    let partial_outcome = partial
        .path_outcome()
        .expect("partial-path result should expose a path outcome");
    assert_eq!(
        partial.expected_kind(),
        condor::InterpolatedExpectedKind::PartialPath
    );
    assert_eq!(
        partial_outcome.kind(),
        InterpolatedPathOutcomeKind::PartialPath
    );
    let derived_partial_cost = partial_outcome
        .derived_cost(
            &partial_grid,
            InterpolatedTraversalCostModel::CellLengthWeightedV0,
        )
        .expect("partial-path result should derive a cost");
    let explicit_partial_cost = interpolated_path_cost(
        &partial_grid,
        partial_outcome.path().points(),
        InterpolatedTraversalCostModel::CellLengthWeightedV0,
    )
    .expect("partial-path result should stay valid on the grid");
    assert!((derived_partial_cost - explicit_partial_cost).abs() <= EPSILON);

    replanner.update_goal(Point2::new(4.5, 0.5));
    assert_eq!(
        replanner.replan(),
        Err(InterpolatedSearchError::InvalidGoal {
            point: Point2::new(4.5, 0.5),
        })
    );

    let mut fallback_grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let fallback_request =
        InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
    let _ = replanner
        .initialize(&fallback_grid, fallback_request)
        .expect("test request should be valid");
    let fallback_barrier = Point::new(1, 0);
    let _ = fallback_grid.set_cell(fallback_barrier, Cell::Blocked);
    replanner.update_cell(fallback_barrier, Cell::Blocked);
    let fallback = replanner.replan().expect("test request should be valid");
    let fallback_outcome = fallback
        .path_outcome()
        .expect("fallback result should expose a path outcome");
    assert_eq!(
        fallback.expected_kind(),
        condor::InterpolatedExpectedKind::Fallback
    );
    assert_eq!(
        fallback_outcome.kind(),
        InterpolatedPathOutcomeKind::Fallback
    );
    assert_eq!(fallback_outcome.witness_points(), 1);
}
