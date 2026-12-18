//! Static-grid [`Pathfinder`]: weighted 4-connected Dijkstra.
//!
//! Each search is independent and returns the standard invalid/found/no-path outcome.
//! Cost sums per-cell [`traversal_cost`](crate::Grid::traversal_cost) with no heuristic,
//! making this the weighted correctness baseline. Prefer [`super::astar::AStar`] for
//! the normal one-shot weighted entrypoint.
//!
//! # Examples
//!
//! ```
//! use condor_grid::{Dijkstra, Grid, Pathfinder, Point, SearchRequest};
//!
//! let grid = Grid::new(5, 1).expect("grid dimensions are valid");
//! let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
//! let result = Dijkstra.search(&grid, request).expect("endpoints are walkable");
//! assert!(result.is_found());
//! assert_eq!(result.cost(), Some(4));
//! ```
use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, VecDeque},
};

use super::{
    bfs::{Parent, append_ancestors, check_first_expansion},
    jps_cardinal::{manhattan_distance, straight_path},
};
use crate::{
    grid::Grid,
    path::Path,
    search::{BudgetWatch, Pathfinder, SearchBudget, SearchRequest, SearchResult},
};

/// Finds the least total entry cost on a four-connected grid without a heuristic.
///
/// The start is free. Equal-cost visits follow row-major order, including ties
/// between unit steps and more expensive steps queued from earlier layers.
/// A total of `usize::MAX` is valid; steps that exceed it are skipped.
#[derive(Debug, Default, Clone, Copy)]
pub struct Dijkstra;

#[derive(Clone, Copy, PartialEq, Eq)]
struct DistanceEntry {
    distance: usize,
    index: usize,
}

impl Ord for DistanceEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare distance then row-major index without narrowing either.
        let rank = |e: &Self| ((e.distance as u128) << usize::BITS) | e.index as u128;
        rank(other).cmp(&rank(self))
    }
}

impl PartialOrd for DistanceEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Weighted visits beyond the current Dijkstra layer. Buckets store short
/// steps relative to the current cost; heaps store larger steps by absolute
/// distance. Unit steps stay in the caller's next layer. Visits at the same
/// distance must merge across all three sources before row-major tie breaking.
struct Deferred {
    // Bucket i and bit i refer to distance cost + i + 1. Grow only for
    // observed small steps; unit-only and large-step searches need no buckets.
    buckets: VecDeque<Vec<usize>>,
    occupied: u64,
    packed: BinaryHeap<Reverse<u64>>,
    full: BinaryHeap<DistanceEntry>,
    packable_grid: bool,
}

impl Deferred {
    fn new(cell_count: usize) -> Self {
        Self {
            buckets: VecDeque::new(),
            occupied: 0,
            packed: BinaryHeap::new(),
            full: BinaryHeap::new(),
            packable_grid: u32::try_from(cell_count).is_ok(),
        }
    }

    fn push(&mut self, entry: DistanceEntry, step: usize) {
        if step <= u64::BITS as usize {
            if step > self.buckets.len() {
                self.buckets.resize_with(step, Vec::new);
            }
            self.buckets[step - 1].push(entry.index);
            self.occupied |= 1 << (step - 1);
            return;
        }

        // Use one index width for the whole grid. When both heaps are in
        // use, every full-width distance exceeds every packed distance.
        if self.packable_grid && u32::try_from(entry.distance).is_ok() {
            self.packed.push(Reverse(
                ((entry.distance as u64) << 32) | entry.index as u64,
            ));
        } else {
            self.full.push(entry);
        }
    }

    fn advance_buckets(&mut self, cost: usize, next: &mut Vec<usize>) -> Option<usize> {
        // Stop at an earlier unit or heap visit, including an unfinished
        // heap-only layer (advance zero). Skip empty distances in one go.
        let nearest = self.occupied.trailing_zeros() as usize + 1;
        let mut advance = if next.is_empty() { nearest } else { 1 };
        if let Some(distance) = self.heap_distance() {
            advance = advance.min(distance - cost);
        }
        self.buckets.rotate_left(advance);
        self.occupied = self.occupied.checked_shr(advance as u32).unwrap_or(0);
        if advance < nearest {
            return None;
        }

        // The last rotated bucket now sits at the back. Its distance was
        // checked when queued, so this sum can reach but never exceed MAX.
        next.append(self.buckets.back_mut().expect("an occupied bucket"));
        Some(cost + advance)
    }

    fn heap_distance(&self) -> Option<usize> {
        self.packed
            .peek()
            .map(|Reverse(rank)| (rank >> 32) as usize)
            .or_else(|| self.full.peek().map(|entry| entry.distance))
    }

    fn pop_heap(&mut self) -> Option<DistanceEntry> {
        self.packed
            .pop()
            .map(|Reverse(rank)| DistanceEntry {
                distance: (rank >> 32) as usize,
                index: rank as u32 as usize,
            })
            .or_else(|| self.full.pop())
    }
}

struct Expansion<'a> {
    grid: &'a Grid,
    parents: &'a mut [Parent],
    next: &'a mut Vec<usize>,
    later: &'a mut Deferred,
    cost: usize,
}

impl Expansion<'_> {
    // Keep the parent check and unit step in the four neighbor probes.
    #[inline(always)]
    fn visit(&mut self, index: usize, backstep: Parent) {
        // All incoming edges charge the same destination cost. The first
        // predecessor popped is the cheapest, so no later one can improve it.
        let Some(parent @ Parent::Unseen) = self.parents.get_mut(index) else {
            return;
        };
        let Some(edge_cost) = self.grid.traversal_cost_at_index(index) else {
            *parent = Parent::Blocked;
            return;
        };
        if edge_cost == 1 {
            self.next.push(index);
        } else if let Some(distance) = self.cost.checked_add(edge_cost) {
            self.later
                .push(DistanceEntry { distance, index }, edge_cost);
        } else {
            return;
        }
        *parent = backstep;
    }
}

impl Pathfinder for Dijkstra {
    fn name(&self) -> &'static str {
        "dijkstra"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        let Some(start_index) = grid.index_of(request.start) else {
            return crate::search::not_found(0);
        };
        let Some(goal_index) = grid.index_of(request.goal) else {
            return crate::search::not_found(0);
        };

        if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
            return crate::search::not_found(0);
        }

        if !grid.is_reachable(request.start, request.goal) {
            return crate::search::not_found(0);
        }

        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        if grid.width() == 1 || grid.height() == 1 {
            return search_line(grid, request, start_index, goal_index);
        }

        check_first_expansion(request.budget)?;
        let check_at = first_budget_check(request.budget);
        let mut cost = 0usize;
        let mut index = start_index;
        let mut current = Vec::new();
        let mut next = Vec::new();
        let mut later = Deferred::new(grid.cell_count());
        let mut parents = vec![Parent::Unseen; grid.cell_count()];
        parents[start_index] = Parent::Root;
        let mut visited_nodes = 0usize;
        let watch = BudgetWatch::start(request.budget);

        loop {
            visited_nodes += 1;
            if index == goal_index {
                let mut steps =
                    Vec::with_capacity(manhattan_distance(request.start, request.goal) + 1);
                steps.push(request.goal);
                append_ancestors(grid.width(), &parents, goal_index, &mut steps);
                steps.reverse();
                return crate::search::found(
                    Path::from_steps_with_cost(steps, cost)
                        .expect("path contains at least one point"),
                    visited_nodes,
                );
            }

            if visited_nodes >= check_at {
                watch
                    .check(visited_nodes)
                    .map_err(crate::search::budget_error)?;
            }

            // Every step from the maximum distance overflows. Otherwise unit
            // steps need just one addition when the whole layer advances.
            if cost < usize::MAX {
                let mut expansion = Expansion {
                    grid,
                    parents: &mut parents,
                    next: &mut next,
                    later: &mut later,
                    cost,
                };
                // Preserve row-major discovery for nearly ordered layers. The
                // parent slice bounds reject vertical steps outside the grid.
                let width = grid.width();
                let x = index % width;
                expansion.visit(index.wrapping_sub(width), Parent::Down);
                if x > 0 {
                    expansion.visit(index - 1, Parent::Right);
                }
                if x + 1 < width {
                    expansion.visit(index + 1, Parent::Left);
                }
                expansion.visit(index + width, Parent::Up);
            }

            if let Some(cell) = current.pop() {
                index = cell;
                continue;
            }

            if later.occupied != 0
                && let Some(distance) = later.advance_buckets(cost, &mut next)
            {
                cost = distance;
            } else if next.is_empty() || later.heap_distance() == Some(cost) {
                // A heap-only layer is already ordered. Drain its remaining
                // ties before advancing to any newly discovered unit steps.
                let Some(entry) = later.pop_heap() else {
                    break;
                };
                cost = entry.distance;
                index = entry.index;
                continue;
            } else {
                cost += 1;
            }

            // Positive costs make the layer complete. Merge all three sources
            // before ordering ties, including large steps from earlier layers.
            while later.heap_distance() == Some(cost) {
                next.push(later.pop_heap().expect("a deferred tie").index);
            }
            order_layer(&mut next);
            std::mem::swap(&mut current, &mut next);
            index = current.pop().expect("at least one unit or bucket step");
        }

        crate::search::not_found(visited_nodes)
    }
}

// Only deadlines can expire before the expansion limit. Keep checking them
// after every non-goal visit, including when both limits are set.
pub(super) fn first_budget_check(budget: SearchBudget) -> usize {
    if budget.max_duration.is_some() {
        1
    } else {
        budget.max_expansions.unwrap_or(usize::MAX)
    }
}

// Each side of the start is a single path with strictly increasing costs.
// Merge the two scans, breaking ties toward the lower index as in the heap.
fn search_line(grid: &Grid, request: SearchRequest, start: usize, goal: usize) -> SearchResult {
    let check_at = first_budget_check(request.budget);
    let watch = BudgetWatch::start(request.budget);
    let step = |cost: &mut usize, index| {
        *cost = cost.checked_add(grid.traversal_cost_at_index(index)?)?;
        Some((*cost, index))
    };
    let mut lower = (0..start).rev().scan(0, step).peekable();
    let mut upper = (start + 1..grid.cell_count()).scan(0, step).peekable();
    let mut visited = 1;
    loop {
        if visited >= check_at {
            watch.check(visited).map_err(crate::search::budget_error)?;
        }
        let next = match (lower.peek(), upper.peek()) {
            (Some(a), Some(b)) if a.0 <= b.0 => lower.next(),
            (_, None) => lower.next(),
            _ => upper.next(),
        };
        let Some((cost, index)) = next else {
            return crate::search::not_found(visited);
        };
        visited += 1;
        if index == goal {
            return crate::search::found(straight_path(request.start, request.goal, cost), visited);
        }
    }
}

// Row-major discovery usually leaves only a few local inversions. Cap the
// repair work at one swap per entry before falling back to a full sort.
fn order_layer(layer: &mut [usize]) {
    let mut remaining = layer.len();
    for i in 1..layer.len() {
        let mut j = i;
        while j > 0 && layer[j] < layer[j - 1] {
            if remaining == 0 {
                layer.sort_unstable_by(|a, b| b.cmp(a));
                return;
            }
            layer.swap(j, j - 1);
            remaining -= 1;
            j -= 1;
        }
    }
    layer.reverse();
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::dijkstra::Dijkstra,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn finds_a_shortest_path_through_the_only_gap() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let dijkstra = Dijkstra;
        let result = dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(8)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert!(path.steps().contains(&Point::new(2, 2)));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let dijkstra = Dijkstra;
        let result = dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        );

        assert!(!result.as_ref().expect("valid search request").is_found());
        assert_eq!(result.as_ref().expect("valid search request").cost(), None);
        assert!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
                > 0
        );
    }

    #[test]
    fn prefers_a_cheaper_weighted_detour() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(2, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(3, 1), 5), Ok(()));

        let dijkstra = Dijkstra;
        let result = dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 1), Point::new(4, 1)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(6)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert!(
            path.steps().contains(&Point::new(0, 0)) || path.steps().contains(&Point::new(0, 2))
        );
        assert_eq!(path.cost(), 6);
    }

    #[test]
    fn breaks_ties_by_cell_index_across_different_step_costs() {
        let grid = Grid::try_from_rows([".3.", "..."]).expect("valid grid");
        let start = Point::new(0, 0);
        let goal = Point::new(2, 0);
        let result = Dijkstra
            .search(&grid, SearchRequest::new(start, goal))
            .expect("valid request");

        // Both neighbors of the goal cost three to reach. The top one wins
        // even though the last move into the bottom one costs only one.
        let path = result.path().expect("reachable goal");
        assert_eq!(path.steps(), &[start, Point::new(1, 0), goal]);
        assert_eq!(path.cost(), 4);
        assert_eq!(result.stats().visited_nodes, 6);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn merges_unit_steps_with_ties_above_the_packed_distance_limit() {
        let mut grid = Grid::new(2, 2).unwrap();
        let start = Point::new(0, 0);
        let below = Point::new(0, 1);
        let goal = Point::new(1, 1);
        let limit = u32::MAX as usize;
        grid.set_traversal_cost(below, limit).unwrap();
        grid.set_traversal_cost(Point::new(1, 0), limit + 1)
            .unwrap();

        // The right neighbor ties the goal but precedes it in row-major order.
        let result = Dijkstra
            .search(&grid, SearchRequest::new(start, goal))
            .unwrap();
        assert_eq!(result.cost(), Some(limit + 1));
        assert_eq!(result.path().unwrap().steps(), &[start, below, goal]);
        assert_eq!(result.stats().visited_nodes, 4);
    }

    #[test]
    fn merges_bucket_heap_and_unit_ties_at_the_maximum_distance() {
        let mut grid = Grid::new(3, 2).unwrap();
        let start = Point::new(1, 1);
        let goal = Point::new(1, 0);
        grid.set_traversal_cost(goal, usize::MAX).unwrap();
        grid.set_traversal_cost(Point::new(0, 1), usize::MAX - 64)
            .unwrap();
        grid.set_traversal_cost(Point::new(0, 0), 64).unwrap();
        grid.set_traversal_cost(Point::new(2, 1), usize::MAX - 1)
            .unwrap();

        // All three top cells tie: the bucket on the left precedes the
        // heap goal, and the unit step on the right must come after it.
        let result = Dijkstra
            .search(&grid, SearchRequest::new(start, goal))
            .unwrap();
        assert_eq!(result.cost(), Some(usize::MAX));
        assert_eq!(result.path().unwrap().steps(), &[start, goal]);
        assert_eq!(result.stats().visited_nodes, 5);
    }

    #[test]
    fn unit_steps_can_reach_but_not_exceed_the_maximum_distance() {
        let mut grid = Grid::new(2, 2).unwrap();
        let start = Point::new(0, 0);
        let below = Point::new(0, 1);
        let goal = Point::new(1, 1);
        let request = SearchRequest::new(start, goal);
        grid.set_traversal_cost(Point::new(1, 0), usize::MAX)
            .unwrap();
        grid.set_traversal_cost(below, usize::MAX - 1).unwrap();

        let exact = Dijkstra.search(&grid, request).unwrap();
        assert_eq!(exact.cost(), Some(usize::MAX));
        assert_eq!(exact.path().unwrap().steps(), &[start, below, goal]);
        assert_eq!(exact.stats().visited_nodes, 4);

        grid.set_traversal_cost(below, usize::MAX).unwrap();
        let overflow = Dijkstra.search(&grid, request).unwrap();
        assert!(!overflow.is_found());
        assert_eq!(overflow.stats().visited_nodes, 3);
    }

    #[test]
    fn checks_deadlines_before_later_caps_but_after_a_binding_cap() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};
        use std::time::Duration;

        let request = SearchRequest::new(Point::new(0, 0), Point::new(1, 0));
        let expired = SearchBudget::max_duration(Duration::ZERO);
        for height in [1, 2] {
            let grid = Grid::new(2, height).unwrap();
            let search = |limit| {
                Dijkstra.search(
                    &grid,
                    request.with_budget(expired.with_max_expansions(limit)),
                )
            };
            assert_eq!(
                search(1).unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                    limit: 1,
                    expansions: 1,
                })
            );
            assert_eq!(
                search(2).unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Duration {
                    limit: Duration::ZERO
                })
            );
        }
    }

    #[test]
    fn visits_the_lower_index_first_on_a_weighted_line_tie() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows([".3..2"]).unwrap();
        let start = Point::new(2, 0);
        let goal = Point::new(4, 0);
        let request = SearchRequest::new(start, goal);

        // The single step left ties the two steps right at cost three.
        let limited = request.with_budget(SearchBudget::max_expansions(3));
        assert_eq!(
            Dijkstra.search(&grid, limited).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 3,
                expansions: 3,
            })
        );
        let result = Dijkstra.search(&grid, request).unwrap();
        assert_eq!(result.stats().visited_nodes, 4);
        assert_eq!(result.cost(), Some(3));
        assert_eq!(
            result.path().unwrap().steps(),
            &[start, Point::new(3, 0), goal]
        );
    }

    #[test]
    fn supports_maximum_single_edge_cost() {
        let mut grid = Grid::new(2, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(())
        );

        let result = Dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(1, 0)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(usize::MAX)
        );
        assert_eq!(
            result
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .cost(),
            usize::MAX
        );
    }
}
