//! Online Lazy Theta* defers line-of-sight checks until a vertex leaves the frontier.
//!
//! The vertex neighborhood and Euclidean costs match [`crate::ThetaStar`].
//! Only the current query's closed vertices can supply replacement parents;
//! their own paths have already passed the visibility check.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::UNSEEN;
use super::theta_star::{
    Vertex, VertexState, is_vertex_valid, neighbors, vertex_from_index, vertex_index,
};
use crate::{
    Grid,
    any_angle::geometry::{canonicalize_grid_vertex, sampling_vertex_segment_is_legal},
    any_angle::{AnyAnglePath, AnyAnglePathfinder, AnyAngleSearchRequest, AnyAngleSearchResult},
};

const EPSILON: f64 = 1e-9;

/// Searches with tentative parent shortcuts rather than tracing every candidate ray.
///
/// A popped vertex, even the goal, counts toward `visited_nodes` only after
/// its parent passes the visibility check or is repaired. Closed vertices are
/// not reopened. The polyline need not be shortest; use
/// [`crate::PreparedAnyAngleGrid`] for repeated exact queries on a static grid.
#[derive(Debug, Clone, Copy, Default)]
pub struct LazyThetaStar;

impl AnyAnglePathfinder for LazyThetaStar {
    fn name(&self) -> &'static str {
        "lazy-theta-star"
    }

    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        let Some(start) = canonicalize_grid_vertex(request.start) else {
            return Err(crate::AnyAngleSearchError::InvalidStart {
                point: request.start,
            });
        };
        let Some(goal) = canonicalize_grid_vertex(request.goal) else {
            return Err(crate::AnyAngleSearchError::InvalidGoal {
                point: request.goal,
            });
        };
        let Some(start_v) = Vertex::from_point2(start) else {
            return Err(crate::AnyAngleSearchError::InvalidStart { point: start });
        };
        let Some(goal_v) = Vertex::from_point2(goal) else {
            return Err(crate::AnyAngleSearchError::InvalidGoal { point: goal });
        };

        if !is_vertex_valid(grid, start_v) {
            return Err(crate::AnyAngleSearchError::InvalidStart { point: start });
        }
        if !is_vertex_valid(grid, goal_v) {
            return Err(crate::AnyAngleSearchError::InvalidGoal { point: goal });
        }

        if start_v == goal_v {
            return crate::any_angle::found(
                AnyAnglePath::from_points(vec![start, goal])
                    .expect("any-angle path contains at least one point"),
                1,
            );
        }

        let width = grid.width() + 1;
        let height = grid.height() + 1;
        let mut states = vec![VertexState::UNREACHED; width * height];
        let mut closed = vec![false; width * height];
        let mut visited_nodes = 0;
        let watch = crate::search::BudgetWatch::start(request.budget);

        let start_idx = vertex_index(start_v, width);
        let goal_idx = vertex_index(goal_v, width);

        states[start_idx] = VertexState {
            g: 0.0,
            parent: start_idx,
        };

        let mut frontier = BinaryHeap::new();
        frontier.push(FrontierEntry {
            vertex: start_v,
            f_cost: start.distance_to(goal),
        });

        while let Some(current_entry) = frontier.pop() {
            let current_v = current_entry.vertex;
            let current_idx = vertex_index(current_v, width);

            if closed[current_idx] {
                continue;
            }

            if current_entry.f_cost
                > states[current_idx].g + current_v.to_point2().distance_to(goal) + EPSILON
            {
                continue;
            }

            set_vertex(grid, current_v, current_idx, width, &mut states, &closed);
            if states[current_idx].g.is_infinite() {
                continue;
            }

            visited_nodes += 1;

            if current_v == goal_v {
                break;
            }

            if let Err(reason) = watch.check(visited_nodes) {
                return Err(crate::any_angle::budget_error(reason));
            }

            closed[current_idx] = true;
            let current_parent_idx = states[current_idx].parent;
            let current_parent_v = vertex_from_index(current_parent_idx, width);
            for neighbor_v in neighbors(grid, current_v) {
                let neighbor_idx = vertex_index(neighbor_v, width);
                if closed[neighbor_idx] {
                    continue;
                }

                let shortcut_g = states[current_parent_idx].g
                    + current_parent_v
                        .to_point2()
                        .distance_to(neighbor_v.to_point2());
                let edge_g = states[current_idx].g
                    + current_v.to_point2().distance_to(neighbor_v.to_point2());

                let (candidate_g, candidate_parent_idx) = if shortcut_g < edge_g {
                    (shortcut_g, current_parent_idx)
                } else {
                    (edge_g, current_idx)
                };

                if candidate_g + EPSILON < states[neighbor_idx].g {
                    states[neighbor_idx] = VertexState {
                        g: candidate_g,
                        parent: candidate_parent_idx,
                    };
                    frontier.push(FrontierEntry {
                        vertex: neighbor_v,
                        f_cost: candidate_g + neighbor_v.to_point2().distance_to(goal),
                    });
                }
            }
        }

        if states[goal_idx].g == f64::INFINITY {
            return crate::any_angle::not_found(visited_nodes);
        }

        let mut points = vec![goal];
        let mut current_idx = goal_idx;
        while current_idx != start_idx {
            let next_idx = states[current_idx].parent;
            if next_idx == current_idx {
                break;
            }
            let point = vertex_from_index(next_idx, width).to_point2();
            if points
                .last()
                .is_some_and(|last| point.distance_to(*last) > EPSILON)
            {
                points.push(point);
            }
            current_idx = next_idx;
        }
        if points
            .last()
            .is_some_and(|last| start.distance_to(*last) > EPSILON)
        {
            points.push(start);
        }
        points.reverse();

        crate::any_angle::found(
            AnyAnglePath::from_points(points).expect("any-angle path contains at least one point"),
            visited_nodes,
        )
    }
}

fn set_vertex(
    grid: &Grid,
    current_v: Vertex,
    current_idx: usize,
    width: usize,
    states: &mut [VertexState],
    closed: &[bool],
) {
    let parent_idx = states[current_idx].parent;
    if parent_idx == UNSEEN || parent_idx == current_idx {
        return;
    }

    let parent_v = vertex_from_index(parent_idx, width);
    if sampling_vertex_segment_is_legal(grid, parent_v.to_point2(), current_v.to_point2()) {
        return;
    }

    // A local edge to a closed neighbor needs no further ray test. Without
    // one, discard the tentative cost but leave the vertex open for rediscovery.
    let mut best = VertexState::UNREACHED;
    for neighbor_v in neighbors(grid, current_v) {
        let neighbor_idx = vertex_index(neighbor_v, width);
        if !closed[neighbor_idx] {
            continue;
        }

        let candidate_g =
            states[neighbor_idx].g + neighbor_v.to_point2().distance_to(current_v.to_point2());
        if candidate_g < best.g {
            best = VertexState {
                g: candidate_g,
                parent: neighbor_idx,
            };
        }
    }

    states[current_idx] = best;
}

#[derive(Debug, PartialEq)]
struct FrontierEntry {
    vertex: Vertex,
    f_cost: f64,
}

impl Eq for FrontierEntry {}

impl Ord for FrontierEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost
            .partial_cmp(&self.f_cost)
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for FrontierEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
