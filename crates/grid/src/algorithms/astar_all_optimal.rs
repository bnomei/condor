//! Iterative backward traversal of the cheapest walks to a goal.

use super::shortest_path_count::{reserved, settle};
use crate::{
    Grid, GridSearchError, Path, SearchOutcome, SearchRequest, SearchStats,
    search::{BudgetWatch, budget_error, validate_request},
};

/// A nonempty prefix of cheapest walks or `NoPath`, with search statistics.
pub type AllOptimalPathsResult = Result<SearchOutcome<Vec<Path>, SearchStats>, GridSearchError>;

/// Lists distinct cheapest four-way point sequences, including corner swaps.
/// Unlike [`crate::YenKShortest`], never fills spare slots with dearer paths.
#[derive(Debug, Clone, Copy)]
pub struct AllOptimalPaths {
    /// Maximum number of paths to materialize. Defaults to 64. Keep this
    /// small: each path owns every point and ties can grow exponentially.
    pub max_paths: usize,
}

impl Default for AllOptimalPaths {
    fn default() -> Self {
        Self { max_paths: 64 }
    }
}

impl AllOptimalPaths {
    /// Algorithm identifier for logs.
    pub const NAME: &str = "astar-bag";

    /// Lists up to `max_paths` cheapest walks on the current grid. Each
    /// entered cell costs its toll; the start is free. Prices through
    /// `usize::MAX` are valid. No representable walk gives `NoPath`.
    ///
    /// Walk backward depth first from the goal, trying predecessors in
    /// `+y`, `-y`, `+x`, `-x` order. Each returned path runs start to goal.
    /// A short list is complete. At the cap, compare its length with
    /// [`crate::ShortestPathCount::count`] on the same grid and endpoints;
    /// only an equal, unsaturated count certifies completeness.
    ///
    /// After endpoint validation, a zero cap gives `NoPath` with no visits,
    /// even for a stationary trip. Otherwise a stationary trip gives one
    /// path and one visit without checking budgets. Moving trips count
    /// settlements in price then row-major order through the goal inclusive
    /// or frontier exhaustion. A goal at the expansion limit succeeds.
    /// Output adds no visits but still checks the original deadline.
    ///
    /// # Errors
    /// Invalid endpoints, budget exhaustion or failed reservations return
    /// [`GridSearchError`] without partial output. The search budget is
    /// neither a memory limit nor a hard wall-clock guarantee.
    pub fn enumerate(&self, grid: &Grid, request: SearchRequest) -> AllOptimalPathsResult {
        validate_request(grid, request)?;
        if self.max_paths == 0 {
            return Ok(SearchOutcome::no_path(SearchStats { visited_nodes: 0 }));
        }
        if request.start == request.goal {
            let mut steps = reserved(1)?;
            steps.push(request.start);
            let mut paths = reserved(1)?;
            paths.push(Path::from_steps(steps).expect("one point"));
            return Ok(SearchOutcome::found(
                paths,
                SearchStats { visited_nodes: 1 },
            ));
        }

        let watch = BudgetWatch::start(request.budget);
        let (costs, stats) = settle(grid, request, &watch, None)?;
        let goal = grid.index_of(request.goal).expect("validated goal");
        let Some(price) = costs[goal] else {
            return Ok(SearchOutcome::no_path(stats));
        };

        // A moving trip reached the goal, so zero cannot hit the expansion
        // cap. Keep polling the same deadline during traversal and copying.
        let check_time = || watch.check(0).map_err(budget_error);
        let mut paths = Vec::new();
        let mut stack = reserved(1)?;
        stack.push((goal, optimal_predecessors(grid, &costs, goal)));
        while let Some((index, choices)) = stack.last_mut() {
            check_time()?;
            if costs[*index] == Some(0) {
                let mut steps = reserved(stack.len())?;
                for &(cell, _) in stack.iter().rev() {
                    check_time()?;
                    steps.push(grid.point_from_index(cell));
                }
                paths
                    .try_reserve(1)
                    .map_err(|_| GridSearchError::Capacity)?;
                paths.push(Path::from_steps_with_cost(steps, price).expect("nonempty stack"));
                if paths.len() == self.max_paths {
                    break;
                }
                stack.pop();
            } else if let Some(next) = choices.next() {
                stack
                    .try_reserve(1)
                    .map_err(|_| GridSearchError::Capacity)?;
                stack.push((next, optimal_predecessors(grid, &costs, next)));
            } else {
                stack.pop();
            }
        }
        check_time()?;
        Ok(SearchOutcome::found(paths, stats))
    }
}

/// Preserve reverse neighbor order without a heap allocation per depth.
fn optimal_predecessors(
    grid: &Grid,
    costs: &[Option<usize>],
    index: usize,
) -> impl Iterator<Item = usize> {
    let mut choices = [0; 4];
    let mut len = 0;
    let toll = grid.traversal_costs()[index];
    grid.for_each_neighbor4(grid.point_from_index(index), |_, other| {
        if costs[other].and_then(|cost| cost.checked_add(toll)) == costs[index] {
            choices[len] = other;
            len += 1;
        }
    });
    choices.into_iter().take(len).rev()
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::astar_all_optimal::AllOptimalPaths,
        grid::{Cell, Grid},
        point::Point,
        search::SearchRequest,
    };

    #[test]
    fn open_rectangle_yields_all_lattice_optimal_paths() {
        let grid = Grid::new(3, 3).expect("grid dimensions are valid");
        let outcome = AllOptimalPaths::default()
            .enumerate(
                &grid,
                SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
            )
            .expect("endpoints are walkable");

        let paths = outcome.path().expect("open grid has optimal paths");
        // C(4, 2) monotone lattice paths on a 3x3 open grid.
        assert_eq!(paths.len(), 6);
        for path in paths {
            assert_eq!(path.cost(), 4);
            assert_eq!(path.start(), Point::new(0, 0));
            assert_eq!(path.goal(), Point::new(2, 2));
        }
    }

    #[test]
    fn cap_limits_enumeration() {
        let grid = Grid::new(4, 4).expect("grid dimensions are valid");
        let outcome = AllOptimalPaths { max_paths: 3 }
            .enumerate(
                &grid,
                SearchRequest::new(Point::new(0, 0), Point::new(3, 3)),
            )
            .expect("endpoints are walkable");
        assert_eq!(outcome.path().map(Vec::len), Some(3));
    }

    #[test]
    fn corridor_has_exactly_one_optimal_path() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }
        let outcome = AllOptimalPaths::default()
            .enumerate(
                &grid,
                SearchRequest::new(Point::new(0, 2), Point::new(4, 2)),
            )
            .expect("endpoints are walkable");
        assert_eq!(outcome.path().map(Vec::len), Some(1));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }
        let outcome = AllOptimalPaths::default()
            .enumerate(
                &grid,
                SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
            )
            .expect("endpoints are walkable");
        assert!(!outcome.is_found());
    }
}
