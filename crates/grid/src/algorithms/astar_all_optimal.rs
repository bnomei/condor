//! Enumerates cheapest four-way walks by tracing distance labels from the goal.

use super::shortest_path_count::{reserved, settle};
use crate::{
    Grid, GridSearchError, Path, SearchOutcome, SearchRequest, SearchStats,
    search::{BudgetWatch, budget_error, validate_request},
};

/// A nonempty prefix of cheapest walks or `NoPath`, with search statistics.
pub type AllOptimalPathsResult = Result<SearchOutcome<Vec<Path>, SearchStats>, GridSearchError>;

/// Lists distinct four-way walks at the minimum cost, counting corner swaps
/// separately. Unlike [`crate::YenKShortest`], it excludes higher-cost routes.
#[derive(Debug, Clone, Copy)]
pub struct AllOptimalPaths {
    /// Maximum number of paths to materialize (default 64). Each path owns
    /// its points; the number of cheapest walks can grow exponentially.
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
    /// entered cell costs its toll; the start is free. `NoPath` indicates
    /// disconnection, a minimum price above `usize::MAX`, or a zero cap.
    ///
    /// Depth-first traversal from the goal tries predecessors in `+y`, `-y`,
    /// `+x`, `-x` order. Each returned path runs from start to goal. A list
    /// shorter than `max_paths` is complete. At the cap, compare its length
    /// with [`crate::ShortestPathCount::count`] on the same grid and endpoints;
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

        // Reaching the goal rules out a zero expansion cap. Checking with
        // zero visits enforces only the deadline during traversal and copying.
        let timed = request.budget.max_duration.is_some();
        let check_time = || {
            if timed {
                watch.check(0).map_err(budget_error)?;
            }
            Ok(())
        };

        let mut paths = Vec::new();
        // This lower bound on the number of points fits in the grid area.
        let dx = request.start.x.abs_diff(request.goal.x);
        let dy = request.start.y.abs_diff(request.goal.y);
        let mut suffix = reserved(dx + dy + 1)?;
        let mut pending = Vec::new();
        let mut point = request.goal;
        loop {
            check_time()?;
            suffix
                .try_reserve(1)
                .map_err(|_| GridSearchError::Capacity)?;
            suffix.push(point);
            if point == request.start {
                let mut steps = reserved(suffix.len())?;
                if timed {
                    for &cell in suffix.iter().rev() {
                        check_time()?;
                        steps.push(cell);
                    }
                } else {
                    steps.extend(suffix.iter().rev().copied());
                }
                paths
                    .try_reserve(1)
                    .map_err(|_| GridSearchError::Capacity)?;
                paths.push(Path::from_steps_with_cost(steps, price).expect("nonempty suffix"));
                if paths.len() == self.max_paths {
                    break;
                }
                let Some((next, depth)) = pending.pop() else {
                    break;
                };
                // Siblings share the part from the goal down to their fork.
                suffix.truncate(depth);
                point = next;
                continue;
            }

            // Every arrival paid the same toll, including at usize::MAX.
            let index = grid.index_of(point).expect("in-bounds point");
            let before = costs[index].expect("reached point") - grid.traversal_costs()[index];
            // Reverse neighbor order: follow the last match immediately,
            // saving the displaced matches (at most three) for backtracking.
            let mut next = None;
            pending
                .try_reserve(3)
                .map_err(|_| GridSearchError::Capacity)?;
            grid.for_each_neighbor4(point, |prev, other| {
                if costs[other] == Some(before)
                    && let Some(later) = next.replace(prev)
                {
                    pending.push((later, suffix.len()));
                }
            });
            point = next.expect("reachable non-start has a predecessor");
        }
        check_time()?;
        Ok(SearchOutcome::found(paths, stats))
    }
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
    fn four_tied_approaches_alternate_long_and_short_walks_in_order() {
        let grid = Grid::try_from_rows([".....", ".#5#.", ".5...", ".#.#.", "....."]).unwrap();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
        let outcome = AllOptimalPaths::default().enumerate(&grid, trip).unwrap();
        let paths = outcome.path().unwrap();
        // Both short approaches pay a toll of five instead of going around.
        let expected: &[&[usize]] = &[
            &[0, 5, 10, 15, 20, 21, 22, 17, 12],
            &[0, 1, 2, 7, 12],
            &[0, 1, 2, 3, 4, 9, 14, 13, 12],
            &[0, 5, 10, 11, 12],
        ];
        assert_eq!(paths.len(), expected.len());
        for (path, indices) in paths.iter().zip(expected) {
            assert_eq!(path.cost(), 8);
            assert!(
                path.steps()
                    .iter()
                    .copied()
                    .eq(indices.iter().map(|&i| grid.point_from_index(i)))
            );
        }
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
