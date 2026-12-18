//! Static [`NavmeshPathfinder`]: cell-corridor BFS + funnel string-pull.
//!
//! # Surface
//!
//! One-shot over a validated static [`Navmesh`]. No
//! preprocess, no cross-query cache. For multi-query prepared routing use TRA*
//! builders in [`super::tra_star`]. For availability overlays, materialize a
//! static snapshot first—this solver never reads [`DynamicNavmeshState`](crate::DynamicNavmeshState).
//!
//! # Cost and behavior
//!
//! [`Navmesh::query`] selects a connected pair of endpoint cells. BFS finds a
//! corridor with the fewest portal hops between them, not necessarily the
//! shortest geometric path. The [funnel](crate::navmesh::funnel) shortens the
//! portal-midpoint seed and rejects an unwalkable result.
//!
//! Path cost is Euclidean length. The search budget applies to corridor BFS,
//! not connectivity or funneling. `visited_nodes` counts dequeued cells,
//! including the goal; a same-cell route counts as one visit.

use std::collections::VecDeque;

use crate::navmesh::points_equal;
use crate::{
    Navmesh, NavmeshPathfinder, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2,
    PolygonPath,
};

/// Stateless corridor-BFS pathfinder with portal-midpoint funnel seeding.
///
/// Prefer when each query is independent and preprocess cost is not amortized.
/// Invalid endpoints map to [`NavmeshSearchError`](crate::NavmeshSearchError);
/// disconnected cell graphs yield no-path with zero expansions when the
/// connectivity precheck fails.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChannelSearch;

impl NavmeshPathfinder for ChannelSearch {
    fn name(&self) -> &'static str {
        "channel-search"
    }

    fn search(&self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshSearchResult {
        let (start_cell, goal_cell) = match navmesh.query(query) {
            NavmeshQueryResult::Connected {
                start_cell,
                goal_cell,
            } => (start_cell, goal_cell),
            NavmeshQueryResult::InvalidStart => {
                return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
            }
            NavmeshQueryResult::InvalidGoal => {
                return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
            }
            NavmeshQueryResult::NoPath { .. } => return crate::navmesh::search_not_found(0),
        };

        if points_equal(query.start, query.goal) {
            return crate::navmesh::search_found(
                PolygonPath::from_points(vec![query.start])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        let (Some(cells), visited_nodes) =
            search_cell_corridor(navmesh, start_cell, goal_cell, query.budget)?
        else {
            return crate::navmesh::search_not_found(0);
        };

        let Some(corridor) = crate::navmesh::corridor::NavmeshCorridor::from_cells(
            navmesh,
            query.start,
            query.goal,
            &cells,
        ) else {
            return crate::navmesh::search_not_found(visited_nodes);
        };

        let initial_points = corridor.portals.iter().map(portal_midpoint);
        let Some(adapted_points) =
            crate::navmesh::funnel::pull_walkable_seed(navmesh, &corridor, initial_points)
        else {
            return crate::navmesh::search_not_found(visited_nodes);
        };

        crate::navmesh::search_found(
            PolygonPath::from_points(adapted_points)
                .expect("polygon path contains at least one point"),
            visited_nodes,
        )
    }
}

/// Budgeted BFS over cell adjacency; returns a cell sequence or no corridor.
pub(crate) fn search_cell_corridor(
    navmesh: &Navmesh,
    start_cell: usize,
    goal_cell: usize,
    budget: condor_core::SearchBudget,
) -> Result<(Option<Vec<usize>>, usize), crate::NavmeshSearchError> {
    corridor_bfs(
        navmesh.cells().len(),
        start_cell,
        goal_cell,
        budget,
        |cell| navmesh.neighbor_indices(cell),
    )
}

/// Finds a minimum-hop corridor for the in-range cells selected by the precheck.
/// Sorting neighbors by cell index makes tie-breaking and visit counts agree
/// whether the caller scans raw portals or reads prepared adjacency.
pub(super) fn corridor_bfs<I: Iterator<Item = usize>>(
    cell_count: usize,
    start_cell: usize,
    goal_cell: usize,
    budget: condor_core::SearchBudget,
    neighbors: impl Fn(usize) -> I,
) -> Result<(Option<Vec<usize>>, usize), crate::NavmeshSearchError> {
    if start_cell == goal_cell {
        return Ok((Some(vec![start_cell]), 1));
    }

    // Assign parents on enqueue so each cell enters the queue at most once.
    // The self-parent keeps a back edge from rediscovering the start.
    const UNSEEN: usize = usize::MAX;
    let mut parents = vec![UNSEEN; cell_count];
    parents[start_cell] = start_cell;
    let mut frontier = VecDeque::from([start_cell]);
    let mut adjacent = Vec::new();
    let mut visited_nodes = 0;
    let watch = condor_core::BudgetWatch::start(budget);

    while let Some(cell_index) = frontier.pop_front() {
        visited_nodes += 1;
        if cell_index == goal_cell {
            let mut cells = vec![goal_cell];
            let mut current = goal_cell;
            while current != start_cell {
                current = parents[current];
                cells.push(current);
            }
            cells.reverse();
            return Ok((Some(cells), visited_nodes));
        }

        watch.check(visited_nodes)?;

        adjacent.clear();
        adjacent.extend(neighbors(cell_index));
        adjacent.sort_unstable();
        for &neighbor in &adjacent {
            if neighbor >= cell_count || parents[neighbor] != UNSEEN {
                continue;
            }

            parents[neighbor] = cell_index;
            frontier.push_back(neighbor);
        }
    }

    Ok((None, visited_nodes))
}

/// Midpoint of a portal segment used as the default funnel seed.
pub(crate) fn portal_midpoint(portal: &crate::NavmeshPortal) -> Point2 {
    Point2::new(
        (portal.start.x + portal.end.x) / 2.0,
        (portal.start.y + portal.end.y) / 2.0,
    )
}
