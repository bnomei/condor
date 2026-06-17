use condor::replanning::load_interpolated_fallback_replan_trace_pack;
use condor::{
    Cell, Grid, GridTraversalCostError, InterpolatedExpectedKind, InterpolatedGridReplanner,
    InterpolatedMovingGoalReplanner, InterpolatedPath, InterpolatedSearchRequest,
    InterpolatedSearchResult, InterpolatedTraversalCostModel, Point, Point2,
    best_fallback_interpolated_path, best_partial_interpolated_path, interpolated_path_cost,
    query_interpolated_grid,
};

const EPSILON: f64 = 1e-9;

struct FoundationFallbackReplanner {
    grid: Option<Grid>,
    request: Option<InterpolatedSearchRequest>,
    cost_model: InterpolatedTraversalCostModel,
}

impl FoundationFallbackReplanner {
    fn new(cost_model: InterpolatedTraversalCostModel) -> Self {
        Self {
            grid: None,
            request: None,
            cost_model,
        }
    }

    fn solve(&self, grid: &Grid, request: InterpolatedSearchRequest) -> InterpolatedSearchResult {
        match query_interpolated_grid(grid, request) {
            condor::InterpolatedQueryResult::InvalidStart => {
                InterpolatedSearchResult::invalid_start()
            }
            condor::InterpolatedQueryResult::InvalidGoal => {
                InterpolatedSearchResult::invalid_goal()
            }
            condor::InterpolatedQueryResult::Connected { .. } => {
                let path = InterpolatedPath::from_points_on_grid(
                    grid,
                    vec![request.start, request.goal],
                    self.cost_model,
                )
                .expect("connected fallback foundation steps should build a direct path");
                InterpolatedSearchResult::found(path, 0)
            }
            condor::InterpolatedQueryResult::NoPath { .. } => {
                if let Some(path) = best_fallback_interpolated_path(grid, request, self.cost_model)
                {
                    return InterpolatedSearchResult::fallback(path, 0);
                }

                match best_partial_interpolated_path(grid, request, self.cost_model) {
                    Some(path) => InterpolatedSearchResult::partial(path, 0),
                    None => InterpolatedSearchResult::not_found(0),
                }
            }
        }
    }
}

impl InterpolatedGridReplanner for FoundationFallbackReplanner {
    fn name(&self) -> &'static str {
        "fallback-foundation-test"
    }

    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult {
        self.grid = Some(grid.clone());
        self.request = Some(request);
        self.solve(grid, request)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if let Some(grid) = &mut self.grid {
            let _ = grid.set_cell(point, cell);
        }
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<bool, GridTraversalCostError> {
        if let Some(grid) = &mut self.grid {
            return grid.set_traversal_cost(point, cost);
        }
        Ok(false)
    }

    fn replan(&mut self) -> InterpolatedSearchResult {
        match (&self.grid, self.request) {
            (Some(grid), Some(request)) => self.solve(grid, request),
            _ => InterpolatedSearchResult::invalid_start(),
        }
    }
}

impl InterpolatedMovingGoalReplanner for FoundationFallbackReplanner {
    fn update_goal(&mut self, goal: Point2) {
        if let Some(request) = &mut self.request {
            request.goal = goal;
        }
    }
}

#[test]
fn fallback_foundation_reuses_one_surface_for_fixed_and_moving_goal_traces() {
    let pack = load_interpolated_fallback_replan_trace_pack()
        .expect("fallback interpolated trace pack should load");
    assert!(
        pack.traces
            .iter()
            .flat_map(|trace| trace.steps.iter())
            .any(|step| step.expected_kind == InterpolatedExpectedKind::Fallback)
    );

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            let _ = grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked);
        }

        let mut request = trace.request();
        let mut replanner = FoundationFallbackReplanner::new(pack.cost_model);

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
                    assert_eq!(replanner.update_cost(point, cost_update.cost), Ok(true));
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
fn fallback_foundation_keeps_partial_path_and_invalid_goal_distinct() {
    let mut grid = Grid::new(4, 1).expect("grid dimensions are valid");
    let request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
    let mut replanner =
        FoundationFallbackReplanner::new(InterpolatedTraversalCostModel::CellLengthWeightedV0);

    let initial = replanner.initialize(&grid, request);
    assert!(matches!(initial, InterpolatedSearchResult::Found { .. }));

    let barrier = Point::new(2, 0);
    let _ = grid.set_cell(barrier, Cell::Blocked);
    replanner.update_cell(barrier, Cell::Blocked);

    let partial = replanner.replan();
    assert!(matches!(
        partial,
        InterpolatedSearchResult::PartialPath { .. }
    ));

    replanner.update_goal(Point2::new(4.5, 0.5));
    let invalid = replanner.replan();
    assert!(matches!(invalid, InterpolatedSearchResult::InvalidGoal));
}

fn assert_step_result(
    grid: &Grid,
    cost_model: InterpolatedTraversalCostModel,
    expected_kind: InterpolatedExpectedKind,
    expected_cost: Option<f64>,
    witness_points: &[Point2],
    result: InterpolatedSearchResult,
) {
    match (expected_kind, result) {
        (InterpolatedExpectedKind::Found, InterpolatedSearchResult::Found { path, stats })
        | (
            InterpolatedExpectedKind::PartialPath,
            InterpolatedSearchResult::PartialPath { path, stats },
        )
        | (
            InterpolatedExpectedKind::Fallback,
            InterpolatedSearchResult::Fallback { path, stats },
        ) => {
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
            assert_eq!(stats.path_cost, Some(path.cost()));
        }
        (InterpolatedExpectedKind::NoPath, InterpolatedSearchResult::NoPath { stats }) => {
            assert!(expected_cost.is_none());
            assert_eq!(stats.path_cost, None);
        }
        (InterpolatedExpectedKind::InvalidStart, InterpolatedSearchResult::InvalidStart) => {}
        (InterpolatedExpectedKind::InvalidGoal, InterpolatedSearchResult::InvalidGoal) => {}
        (expected, actual) => panic!("expected {expected:?}, got {actual:?}"),
    }
}

fn assert_point_eq(actual: Point2, expected: Point2) {
    assert!((actual.x - expected.x).abs() <= EPSILON);
    assert!((actual.y - expected.y).abs() <= EPSILON);
}
