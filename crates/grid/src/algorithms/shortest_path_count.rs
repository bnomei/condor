//! Counts and distance labels for cheapest and near-cheapest four-way walks.

use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{
    grid::Grid,
    search::{BudgetWatch, GridSearchError, SearchOutcome, SearchRequest, SearchStats},
};

pub(crate) mod classes;
pub(crate) mod detours;
pub(crate) mod price_menu;

/// Minimum cost and saturating count of distinct walks at that cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptimalPathCount {
    /// Exact optimal path cost between the requested endpoints.
    pub cost: usize,
    /// Exact below `u64::MAX`. At the maximum, saturating addition makes
    /// an exact maximum indistinguishable from any larger count.
    pub paths: u64,
}

/// Cheapest-walk count or `NoPath`, with search statistics.
pub type OptimalPathCountResult =
    Result<SearchOutcome<OptimalPathCount, SearchStats>, GridSearchError>;

/// Counts cheapest point sequences without constructing paths.
///
/// Equal-price corner swaps count separately. Use [`crate::RouteClasses`]
/// to group them or [`crate::AllOptimalPaths`] to enumerate a bounded prefix.
#[derive(Debug, Default, Clone, Copy)]
pub struct ShortestPathCount;

impl ShortestPathCount {
    /// Algorithm identifier for logs.
    pub const NAME: &str = "count-optimal-paths";

    /// Counts cheapest four-way walks on the current grid. Entered cells
    /// cost their traversal toll; the start is free. `usize::MAX` is a valid
    /// price. Disconnection and overflow-only trips return `NoPath`.
    ///
    /// Visits count cells settled by increasing price, then row-major index,
    /// through the goal inclusive or until the frontier empties. Settling
    /// the goal at the expansion limit succeeds. A valid stationary trip
    /// gives one zero-cost walk and one visit without checking the budget.
    ///
    /// # Errors
    /// Invalid endpoints, budget exhaustion and failed storage reservations
    /// return [`GridSearchError`]. A moving trip charges the first visit
    /// even at a zero expansion limit. Budgets do not bound memory or latency.
    pub fn count(&self, grid: &Grid, request: SearchRequest) -> OptimalPathCountResult {
        crate::search::validate_request(grid, request)?;
        if request.start == request.goal {
            return Ok(SearchOutcome::found(
                OptimalPathCount { cost: 0, paths: 1 },
                SearchStats { visited_nodes: 1 },
            ));
        }

        let watch = BudgetWatch::start(request.budget);
        let mut counts = Vec::new();
        let (costs, stats) = settle(grid, request, &watch, Some(&mut counts))?;
        let goal = grid.index_of(request.goal).expect("validated goal");
        let Some(cost) = costs[goal] else {
            return Ok(SearchOutcome::no_path(stats));
        };
        Ok(SearchOutcome::found(
            OptimalPathCount {
                cost,
                paths: counts[goal],
            },
            stats,
        ))
    }
}

pub(super) fn reserved<T>(len: usize) -> Result<Vec<T>, GridSearchError> {
    let mut out = Vec::new();
    out.try_reserve_exact(len)
        .map_err(|_| GridSearchError::Capacity)?;
    Ok(out)
}

// Incoming edges share a toll. Only the first offer queues the cell;
// equal offers contribute additional walks before it settles.
#[inline(always)]
fn discover(
    costs: &mut [Option<usize>],
    counts: Option<&mut [u64]>,
    index: usize,
    next: usize,
    price: usize,
) -> bool {
    if let Some(best) = costs[next] {
        if best == price
            && let Some(paths) = counts
        {
            paths[next] = paths[next].saturating_add(paths[index]);
        }
        false
    } else {
        costs[next] = Some(price);
        if let Some(paths) = counts {
            paths[next] = paths[index];
        }
        true
    }
}

/// Dijkstra for validated moving trips. Positive tolls put every optimal
/// predecessor strictly before its successor, so both queries can stop at goal.
pub(super) fn settle(
    grid: &Grid,
    request: SearchRequest,
    watch: &BudgetWatch,
    mut counts: Option<&mut Vec<u64>>,
) -> Result<(Vec<Option<usize>>, SearchStats), GridSearchError> {
    watch.check(1).map_err(crate::search::budget_error)?;
    let start = grid.index_of(request.start).expect("validated start");
    let goal = grid.index_of(request.goal).expect("validated goal");
    let mut costs = reserved(grid.cell_count())?;
    costs.resize(grid.cell_count(), None);
    costs[start] = Some(0usize);
    if let Some(paths) = &mut counts {
        **paths = reserved(grid.cell_count())?;
        paths.resize(grid.cell_count(), 0);
        paths[start] = 1;
    }

    let mut counts = counts.map(Vec::as_mut_slice);
    let limited = watch.has_limits();
    let mut visited_nodes = 0;
    let mut reached_goal = |index| -> Result<bool, GridSearchError> {
        visited_nodes += 1;
        if index == goal {
            return Ok(true);
        }
        if limited {
            watch
                .check(visited_nodes)
                .map_err(crate::search::budget_error)?;
        }
        Ok(false)
    };

    if grid.is_unit_cost() {
        // Every new label belongs to the next price. Sort that layer once
        // to settle ties in the same row-major order as the heap.
        let capacity = grid.width().min(grid.height()).clamp(4, 64);
        let mut layer = reserved(capacity)?;
        layer.push(start);
        let mut following = reserved(capacity)?;
        let mut price = 0;
        while !layer.is_empty() {
            // Each layer settles a distinct cell, so even the final
            // proposed unit price is at most the grid's cell count.
            price += 1;
            for &index in &layer {
                if reached_goal(index)? {
                    return Ok((costs, SearchStats { visited_nodes }));
                }
                following
                    .try_reserve(4)
                    .map_err(|_| GridSearchError::Capacity)?;
                grid.for_each_neighbor4(
                    grid.point_from_index(index),
                    #[inline(always)]
                    |_, next| {
                        if discover(&mut costs, counts.as_deref_mut(), index, next, price) {
                            following.push(next);
                        }
                    },
                );
            }
            layer.clear();
            following.sort_unstable();
            std::mem::swap(&mut layer, &mut following);
        }
        return Ok((costs, SearchStats { visited_nodes }));
    }

    let mut frontier = BinaryHeap::new();
    frontier
        .try_reserve(1)
        .map_err(|_| GridSearchError::Capacity)?;
    frontier.push(Reverse((0usize, start)));
    while let Some(Reverse((cost, index))) = frontier.pop() {
        if reached_goal(index)? {
            break;
        }
        frontier
            .try_reserve(4)
            .map_err(|_| GridSearchError::Capacity)?;
        grid.for_each_neighbor4(
            grid.point_from_index(index),
            #[inline(always)]
            |_, next| {
                let Some(price) = cost.checked_add(grid.traversal_costs()[next]) else {
                    return;
                };
                if discover(&mut costs, counts.as_deref_mut(), index, next, price) {
                    frontier.push(Reverse((price, next)));
                }
            },
        );
    }
    Ok((costs, SearchStats { visited_nodes }))
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::shortest_path_count::{OptimalPathCount, ShortestPathCount},
        grid::{Cell, Grid},
        point::Point,
        search::SearchRequest,
    };

    #[test]
    fn open_rectangle_counts_lattice_paths() {
        let grid = Grid::new(3, 3).expect("grid dimensions are valid");
        let outcome = ShortestPathCount
            .count(
                &grid,
                SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
            )
            .expect("endpoints are walkable");
        assert_eq!(
            outcome.path().copied(),
            Some(OptimalPathCount { cost: 4, paths: 6 })
        );
    }

    #[test]
    fn corridor_counts_one_path() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }
        let outcome = ShortestPathCount
            .count(
                &grid,
                SearchRequest::new(Point::new(0, 2), Point::new(4, 2)),
            )
            .expect("endpoints are walkable");
        assert_eq!(outcome.path().map(|count| count.paths), Some(1));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }
        let outcome = ShortestPathCount
            .count(
                &grid,
                SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
            )
            .expect("endpoints are walkable");
        assert!(!outcome.is_found());
    }
}
