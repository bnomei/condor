use condor::{
    Cell, Grid, GridEditError, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner,
    InterpolatedPath, InterpolatedPathOutcome, InterpolatedSearchError, InterpolatedSearchOutcome,
    InterpolatedSearchRequest, InterpolatedSearchResult, InterpolatedSearchStats,
    InterpolatedTraversalCostModel, Point, Point2, SearchOutcome, best_fallback_interpolated_path,
    best_partial_interpolated_path, query_interpolated_grid,
};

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
                Err(InterpolatedSearchError::InvalidStart {
                    point: request.start,
                })
            }
            condor::InterpolatedQueryResult::InvalidGoal => {
                Err(InterpolatedSearchError::InvalidGoal {
                    point: request.goal,
                })
            }
            condor::InterpolatedQueryResult::Connected { .. } => {
                let path = InterpolatedPath::from_points_on_grid(
                    grid,
                    vec![request.start, request.goal],
                    self.cost_model,
                )
                .expect("connected fallback foundation steps should build a direct path");
                Ok(InterpolatedSearchOutcome::found(
                    InterpolatedPathOutcome::Found(path),
                    InterpolatedSearchStats { visited_nodes: 0 },
                ))
            }
            condor::InterpolatedQueryResult::NoPath { .. } => {
                if let Some(path) = best_fallback_interpolated_path(grid, request, self.cost_model)?
                {
                    return Ok(InterpolatedSearchOutcome::found(
                        InterpolatedPathOutcome::Fallback(path),
                        InterpolatedSearchStats { visited_nodes: 0 },
                    ));
                }

                match best_partial_interpolated_path(grid, request, self.cost_model)? {
                    Some(path) => Ok(InterpolatedSearchOutcome::found(
                        InterpolatedPathOutcome::PartialPath(path),
                        InterpolatedSearchStats { visited_nodes: 0 },
                    )),
                    None => Ok(InterpolatedSearchOutcome::no_path(
                        InterpolatedSearchStats { visited_nodes: 0 },
                    )),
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

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        if let Some(grid) = &mut self.grid {
            return grid.set_traversal_cost(point, cost);
        }
        Ok(())
    }

    fn replan(&mut self) -> InterpolatedSearchResult {
        match (&self.grid, self.request) {
            (Some(grid), Some(request)) => self.solve(grid, request),
            _ => Err(InterpolatedSearchError::NotInitialized),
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
fn fallback_foundation_keeps_partial_path_and_invalid_goal_distinct() {
    let mut grid = Grid::new(4, 1).expect("grid dimensions are valid");
    let request =
        condor::InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
    let mut replanner =
        FoundationFallbackReplanner::new(InterpolatedTraversalCostModel::CellLengthWeightedV0);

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

    let barrier = Point::new(2, 0);
    let _ = grid.set_cell(barrier, Cell::Blocked);
    replanner.update_cell(barrier, Cell::Blocked);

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
