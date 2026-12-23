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
//! The route joins the same pair of endpoint cells as [`Navmesh::query`]. BFS
//! finds a corridor with the fewest portal hops between them, not necessarily the
//! shortest geometric path. The [funnel](crate::navmesh::funnel) shortens the
//! portal-midpoint seed and rejects an unwalkable result.
//!
//! Path cost is Euclidean length. The search budget applies to corridor BFS,
//! not connectivity or funneling. `visited_nodes` counts dequeued cells,
//! including the goal; a same-cell route counts as one visit.
//!
//! Larger meshes get a portal index that lives for one search.

use std::collections::VecDeque;

use crate::navmesh::{OneShotWalkIndex, points_equal};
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
        let index = OneShotWalkIndex::maybe_new(navmesh);
        let (start_cell, goal_cell, precomputed_corridor) = if let Some(ref idx) = index {
            let starts = idx.locate_endpoint_cells(navmesh, query.start);
            if starts.as_slice().is_empty() {
                return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
            }
            let goals = idx.locate_endpoint_cells(navmesh, query.goal);
            if goals.as_slice().is_empty() {
                return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
            }
            if points_equal(query.start, query.goal) {
                let connected = matches!(
                    navmesh.query_cells(
                        starts.as_slice().iter().copied(),
                        goals.as_slice().iter().copied(),
                        |cell| idx.neighbors(cell),
                    ),
                    NavmeshQueryResult::Connected { .. }
                );
                if !connected {
                    return crate::navmesh::search_not_found(0);
                }
                return crate::navmesh::search_found(
                    PolygonPath::from_points(vec![query.start])
                        .expect("polygon path contains at least one point"),
                    1,
                );
            }
            // One BFS can settle connectivity and find the corridor. A time budget
            // must not include the connectivity check, so it keeps both steps.
            if let (&[s], &[g]) = (starts.as_slice(), goals.as_slice())
                && query.budget.max_duration.is_none()
            {
                let Some((cells, visited)) =
                    corridor_bfs_connected(navmesh.cells().len(), s, g, query.budget, |cell| {
                        idx.neighbors(cell)
                    })?
                else {
                    return crate::navmesh::search_not_found(0);
                };
                (s, g, Some((cells, visited)))
            } else {
                match navmesh.query_cells(
                    starts.as_slice().iter().copied(),
                    goals.as_slice().iter().copied(),
                    |cell| idx.neighbors(cell),
                ) {
                    NavmeshQueryResult::Connected {
                        start_cell,
                        goal_cell,
                    } => (start_cell, goal_cell, None),
                    NavmeshQueryResult::InvalidStart => {
                        return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
                    }
                    NavmeshQueryResult::InvalidGoal => {
                        return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
                    }
                    NavmeshQueryResult::NoPath { .. } => {
                        return crate::navmesh::search_not_found(0);
                    }
                }
            }
        } else {
            match navmesh.query(query) {
                NavmeshQueryResult::Connected {
                    start_cell,
                    goal_cell,
                } => (start_cell, goal_cell, None),
                NavmeshQueryResult::InvalidStart => {
                    return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
                }
                NavmeshQueryResult::InvalidGoal => {
                    return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
                }
                NavmeshQueryResult::NoPath { .. } => return crate::navmesh::search_not_found(0),
            }
        };

        if points_equal(query.start, query.goal) {
            return crate::navmesh::search_found(
                PolygonPath::from_points(vec![query.start])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        let (cells, visited_nodes) = if let Some(pair) = precomputed_corridor {
            pair
        } else {
            let (Some(cells), visited_nodes) = (if let Some(ref idx) = index {
                corridor_bfs(
                    navmesh.cells().len(),
                    start_cell,
                    goal_cell,
                    query.budget,
                    |cell| idx.neighbors(cell),
                )?
            } else {
                search_cell_corridor(navmesh, start_cell, goal_cell, query.budget)?
            }) else {
                return crate::navmesh::search_not_found(0);
            };
            (cells, visited_nodes)
        };

        let corridor = if let Some(ref idx) = index {
            crate::navmesh::corridor::NavmeshCorridor::from_owned_cells_with(
                query.start,
                query.goal,
                cells,
                |left, right| idx.portal_between(navmesh, left, right),
            )
        } else {
            crate::navmesh::corridor::NavmeshCorridor::from_cells(
                navmesh,
                query.start,
                query.goal,
                &cells,
            )
        };
        let Some(corridor) = corridor else {
            return crate::navmesh::search_not_found(visited_nodes);
        };

        let accel = index.as_ref().map(|idx| idx.accel(navmesh));
        let mut parameters = Vec::new();
        let initial_points = corridor.portals.iter().map(portal_midpoint);
        let Some(adapted_points) = crate::navmesh::funnel::pull_walkable_seed_with(
            navmesh,
            &corridor,
            initial_points,
            true,
            accel.as_ref(),
            &mut parameters,
        ) else {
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

/// Connectivity check and [`corridor_bfs`] in one pass, for one start and one
/// goal cell.
///
/// Running out of expansions does not stop the BFS. Unconnected cells return
/// `Ok(None)` even then, and only a reached goal reports the budget error.
/// `budget` must not set a time limit, which would include the connectivity check.
pub(super) fn corridor_bfs_connected<I: Iterator<Item = usize>>(
    cell_count: usize,
    start_cell: usize,
    goal_cell: usize,
    budget: condor_core::SearchBudget,
    neighbors: impl Fn(usize) -> I,
) -> Result<Option<(Vec<usize>, usize)>, crate::NavmeshSearchError> {
    if start_cell == goal_cell {
        return Ok(Some((vec![start_cell], 1)));
    }

    const UNSEEN: usize = usize::MAX;
    let mut parents = vec![UNSEEN; cell_count];
    parents[start_cell] = start_cell;
    let mut frontier = VecDeque::from([start_cell]);
    let mut adjacent = Vec::new();
    let mut visited_nodes = 0usize;
    let watch = condor_core::BudgetWatch::start(budget);
    let mut budget_error: Option<crate::NavmeshSearchError> = None;

    while let Some(cell_index) = frontier.pop_front() {
        visited_nodes += 1;
        if cell_index == goal_cell {
            if let Some(err) = budget_error {
                return Err(err);
            }
            let mut cells = vec![goal_cell];
            let mut current = goal_cell;
            while current != start_cell {
                current = parents[current];
                cells.push(current);
            }
            cells.reverse();
            return Ok(Some((cells, visited_nodes)));
        }

        if budget_error.is_none()
            && let Err(err) = watch.check(visited_nodes)
        {
            budget_error = Some(err.into());
        }

        adjacent.clear();
        adjacent.extend(neighbors(cell_index));
        if budget_error.is_none() && adjacent.len() > 1 {
            adjacent.sort_unstable();
        }
        for &neighbor in &adjacent {
            if neighbor >= cell_count || parents[neighbor] != UNSEEN {
                continue;
            }
            parents[neighbor] = cell_index;
            frontier.push_back(neighbor);
        }
    }

    Ok(None)
}

/// [`corridor_bfs`] for rows already sorted by cell index. Returns the same
/// corridor and visit count.
pub(super) fn corridor_bfs_sorted<'a>(
    cell_count: usize,
    start_cell: usize,
    goal_cell: usize,
    budget: condor_core::SearchBudget,
    neighbors: impl Fn(usize) -> &'a [usize],
) -> Result<(Option<Vec<usize>>, usize), crate::NavmeshSearchError> {
    if start_cell == goal_cell {
        return Ok((Some(vec![start_cell]), 1));
    }

    const UNSEEN: usize = usize::MAX;
    let mut parents = vec![UNSEEN; cell_count];
    parents[start_cell] = start_cell;
    let mut frontier = VecDeque::from([start_cell]);
    let mut visited_nodes = 0usize;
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

        for &neighbor in neighbors(cell_index) {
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
