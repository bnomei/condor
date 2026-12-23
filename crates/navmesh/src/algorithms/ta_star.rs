//! Static [`NavmeshPathfinder`]: TA* with local portal refinement.
//!
//! # Surface
//!
//! One-shot over a validated static [`Navmesh`], same
//! lifecycle as [`ChannelSearch`](super::channel_search::ChannelSearch)—no preprocess
//! and no dynamic overlay. Prepared multi-query routing is TRA*, not TA*.
//!
//! # Cost and behavior
//!
//! TA* starts with the walkable midpoint route from channel search. Local
//! refinement moves a seed point to a portal endpoint only when both legs
//! stay walkable and their combined Euclidean length drops by more than epsilon.
//!
//! Only a changed seed goes through the funnel again. The original route wins
//! unless the new polyline is walkable and shorter by more than epsilon.

use crate::navmesh::{OneShotWalkIndex, WalkAccel, points_equal};
use crate::{
    Navmesh, NavmeshPathfinder, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2,
    PolygonPath,
};

use super::channel_search::{
    corridor_bfs, corridor_bfs_connected, portal_midpoint, search_cell_corridor,
};

const EPSILON: f64 = 1e-9;

/// Stateless pathfinder: corridor BFS, funnel, then optional local portal-endpoint refinement.
///
/// Refinement uses the portals chosen by BFS without searching for a different
/// corridor. Shortcut checks use the whole mesh, not just the corridor cells.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TAStar;

impl NavmeshPathfinder for TAStar {
    fn name(&self) -> &'static str {
        "ta-star"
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
        let midpoint_seed = corridor
            .portals
            .iter()
            .map(portal_midpoint)
            .collect::<Vec<_>>();
        search_refined_corridor(
            navmesh,
            &corridor,
            midpoint_seed,
            visited_nodes,
            accel.as_ref(),
        )
    }
}

/// Shared TA* and TRA* refinement. The seed must have one point per portal,
/// in corridor order, even when the baseline funnel removes some of them.
pub(super) fn search_refined_corridor(
    navmesh: &Navmesh,
    corridor: &crate::navmesh::corridor::NavmeshCorridor,
    mut seed: Vec<Point2>,
    visited_nodes: usize,
    accel: Option<&WalkAccel<'_>>,
) -> NavmeshSearchResult {
    let mut parameters = Vec::new();
    let Some(mut points) = crate::navmesh::funnel::pull_walkable_seed_with(
        navmesh,
        corridor,
        seed.iter().copied(),
        true,
        accel,
        &mut parameters,
    ) else {
        return crate::navmesh::search_not_found(visited_nodes);
    };

    // A direct `[start, goal]` segment already attains the Euclidean lower bound,
    // so local refinement can never produce a strictly shorter polyline.
    if points.len() > 2
        && refine_query_locally(navmesh, corridor, &mut seed, accel, &mut parameters)
    {
        let (refined_points, direct_checked) = crate::navmesh::funnel::pull_seed_with_status(
            navmesh,
            corridor,
            seed.into_iter(),
            true,
            accel,
            &mut parameters,
        );
        if refined_points.len() >= 2
            && path_cost(&refined_points) + EPSILON < path_cost(&points)
            && (direct_checked
                || navmesh.path_is_walkable_with(&refined_points, accel, &mut parameters))
        {
            points = refined_points;
        }
    }

    crate::navmesh::search_found(
        PolygonPath::from_points(points).expect("polygon path contains at least one point"),
        visited_nodes,
    )
}

/// Sweeps the seed, moving each point to a portal endpoint that shortens its two
/// legs. Returns whether any point moved.
///
/// Stops after a sweep without a move, or after one sweep per portal. A point is
/// checked again only when a neighbor has moved since its last check.
fn refine_query_locally(
    navmesh: &Navmesh,
    corridor: &crate::navmesh::corridor::NavmeshCorridor,
    refined: &mut [Point2],
    accel: Option<&WalkAccel<'_>>,
    parameters: &mut Vec<f64>,
) -> bool {
    let portal_count = corridor.portals.len();
    if portal_count == 0 {
        return false;
    }
    // One word holds the pending checks for up to 64 portals.
    let mut dirty_bits = if portal_count < 64 {
        (1u64 << portal_count) - 1
    } else {
        u64::MAX
    };
    let mut heap_dirty = if portal_count > 64 {
        vec![true; portal_count]
    } else {
        Vec::new()
    };
    let mut changed = false;
    for _ in 0..portal_count {
        let mut improved = false;

        for index in 0..portal_count {
            if portal_count <= 64 {
                let bit = 1u64 << index;
                if dirty_bits & bit == 0 {
                    continue;
                }
                dirty_bits &= !bit;
            } else {
                if !heap_dirty[index] {
                    continue;
                }
                heap_dirty[index] = false;
            }

            let portal = corridor.portals[index];
            let prev = if index == 0 {
                corridor.start
            } else {
                refined[index - 1]
            };
            let next = if index + 1 == refined.len() {
                corridor.goal
            } else {
                refined[index + 1]
            };

            let current = refined[index];
            let current_cost = local_turn_cost(prev, current, next);

            let left_cell = &navmesh.cells()[corridor.cells[index]];
            let right_cell = &navmesh.cells()[corridor.cells[index + 1]];
            // Both endpoints in one convex cell prove the leg without a walk.
            let mut prev_in_left: Option<bool> = None;
            let mut next_in_right: Option<bool> = None;
            let mut best_point = current;
            let mut best_cost = current_cost;
            for candidate in [portal.start, portal.end] {
                let candidate_cost = local_turn_cost(prev, candidate, next);
                if candidate_cost + EPSILON < best_cost {
                    let in_left = *prev_in_left.get_or_insert_with(|| {
                        left_cell.contains_point_inclusive(prev) && left_cell.crossings_are_exact()
                    });
                    let leg1_ok = (in_left && left_cell.contains_point_inclusive(candidate))
                        || navmesh.segment_is_walkable_with(prev, candidate, accel, parameters);
                    if leg1_ok {
                        let in_right = *next_in_right.get_or_insert_with(|| {
                            right_cell.contains_point_inclusive(next)
                                && right_cell.crossings_are_exact()
                        });
                        if (in_right && right_cell.contains_point_inclusive(candidate))
                            || navmesh.segment_is_walkable_with(candidate, next, accel, parameters)
                        {
                            best_point = candidate;
                            best_cost = candidate_cost;
                        }
                    }
                }
            }

            if !points_equal(best_point, current) {
                refined[index] = best_point;
                improved = true;
                if portal_count <= 64 {
                    if index > 0 {
                        dirty_bits |= 1u64 << (index - 1);
                    }
                    if index + 1 < portal_count {
                        dirty_bits |= 1u64 << (index + 1);
                    }
                } else {
                    if index > 0 {
                        heap_dirty[index - 1] = true;
                    }
                    if index + 1 < portal_count {
                        heap_dirty[index + 1] = true;
                    }
                }
            }
        }

        if !improved {
            break;
        }
        changed = true;
    }

    changed
}

fn local_turn_cost(prev: Point2, current: Point2, next: Point2) -> f64 {
    segment_cost(prev, current) + segment_cost(current, next)
}

fn path_cost(points: &[Point2]) -> f64 {
    points
        .windows(2)
        .map(|segment| segment_cost(segment[0], segment[1]))
        .sum()
}

fn segment_cost(a: Point2, b: Point2) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
