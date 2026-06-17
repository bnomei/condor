use condor::{
    Cell, FieldDStar, Grid, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner,
    InterpolatedPath, InterpolatedPathOutcomeKind, InterpolatedSearchRequest,
    InterpolatedSearchResult, InterpolatedTraversalCostModel, Point, Point2,
    interpolated_path_cost,
};

const EPSILON: f64 = 1e-9;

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

    for (result, expected_kind, expected_outcome_kind) in [
        (
            InterpolatedSearchResult::found(path.clone(), 3),
            condor::InterpolatedExpectedKind::Found,
            Some(InterpolatedPathOutcomeKind::Found),
        ),
        (
            InterpolatedSearchResult::partial(path.clone(), 5),
            condor::InterpolatedExpectedKind::PartialPath,
            Some(InterpolatedPathOutcomeKind::PartialPath),
        ),
        (
            InterpolatedSearchResult::fallback(path.clone(), 7),
            condor::InterpolatedExpectedKind::Fallback,
            Some(InterpolatedPathOutcomeKind::Fallback),
        ),
        (
            InterpolatedSearchResult::not_found(11),
            condor::InterpolatedExpectedKind::NoPath,
            None,
        ),
        (
            InterpolatedSearchResult::invalid_start(),
            condor::InterpolatedExpectedKind::InvalidStart,
            None,
        ),
        (
            InterpolatedSearchResult::invalid_goal(),
            condor::InterpolatedExpectedKind::InvalidGoal,
            None,
        ),
    ] {
        assert_eq!(result.expected_kind(), expected_kind);
        let outcome = result.path_outcome();
        assert_eq!(outcome.map(|outcome| outcome.kind()), expected_outcome_kind);

        if let Some(outcome) = outcome {
            assert_eq!(outcome.expected_kind(), expected_kind);
            assert_eq!(outcome.path().points(), path.points());
            assert_eq!(outcome.stats().path_cost, Some(path.cost()));
            assert_eq!(outcome.witness_points(), path.points().len());
            let derived_cost = outcome
                .derived_cost(&grid, cost_model)
                .expect("path-bearing outcome should derive a cost");
            assert!((derived_cost - path.cost()).abs() <= EPSILON);
        }
    }
}

#[test]
fn shared_result_surface_reuses_fixed_and_moving_goal_field_d_star_outputs() {
    let mut partial_grid = Grid::new(4, 1).expect("grid dimensions are valid");
    let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
    let mut replanner = FieldDStar::new();

    let initial = replanner.initialize(&partial_grid, request);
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
        initial_outcome.stats().path_cost
    );

    let partial_barrier = Point::new(2, 0);
    let _ = partial_grid.set_cell(partial_barrier, Cell::Blocked);
    replanner.update_cell(partial_barrier, Cell::Blocked);
    let partial = replanner.replan();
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
    let invalid = replanner.replan();
    assert_eq!(
        invalid.expected_kind(),
        condor::InterpolatedExpectedKind::InvalidGoal
    );
    assert!(invalid.path_outcome().is_none());

    let mut fallback_grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let fallback_request =
        InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
    let _ = replanner.initialize(&fallback_grid, fallback_request);
    let fallback_barrier = Point::new(1, 0);
    let _ = fallback_grid.set_cell(fallback_barrier, Cell::Blocked);
    replanner.update_cell(fallback_barrier, Cell::Blocked);
    let fallback = replanner.replan();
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
