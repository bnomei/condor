//! Online Lazy Theta* defers line-of-sight checks until a vertex leaves the frontier.
//!
//! The vertex neighborhood and Euclidean costs match [`crate::ThetaStar`].
//! Only the current query's closed vertices can supply replacement parents;
//! their own paths have already passed the visibility check.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::theta_star::{
    BlockedPrefixSum, FastDiv, UNSEEN_VERTEX, Vertex, clear_region, fill_neighbors_with_cost,
    is_vertex_valid, vertex_index,
};
use crate::{
    Grid,
    any_angle::geometry::{canonicalize_grid_vertex, sampling_vertex_segment_is_legal},
    any_angle::{AnyAnglePath, AnyAnglePathfinder, AnyAngleSearchRequest, AnyAngleSearchResult},
};

const EPSILON: f64 = 1e-9;

/// Per-query state of one vertex. The parent segment of an open vertex may be
/// blocked; `closed` means that it is legal and that the cost is final.
#[derive(Clone, Copy)]
struct LazyVertexState {
    g: f64,
    parent: u32,
    closed: bool,
}

impl LazyVertexState {
    const UNREACHED: Self = Self {
        g: f64::INFINITY,
        parent: UNSEEN_VERTEX,
        closed: false,
    };
}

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
        let div_width = FastDiv::new(width);
        let mut states = vec![LazyVertexState::UNREACHED; width * height];
        let mut visited_nodes = 0;
        let watch = crate::search::BudgetWatch::start(request.budget);
        let clear = clear_region(grid, start_v, goal_v, request.budget);
        // The prefix sum scans the whole grid without a deadline check, so it is
        // built only without a deadline and on the first vertex that needs it.
        let allow_prefix =
            request.budget.max_duration.is_none() && grid.cell_count() <= i32::MAX as usize;
        let mut prefix: Option<BlockedPrefixSum> = None;

        let start_idx = vertex_index(start_v, width);
        let goal_idx = vertex_index(goal_v, width);

        states[start_idx] = LazyVertexState {
            g: 0.0,
            parent: start_idx as u32,
            closed: false,
        };

        let mut frontier = BinaryHeap::new();
        frontier.push(FrontierEntry {
            vertex: start_v,
            g_cost: 0.0,
            f_cost: start.distance_to(goal),
        });

        let mut neighbor_buf = [(Vertex { x: 0, y: 0 }, 0usize, 0.0f64); 8];

        while let Some(current_entry) = frontier.pop() {
            let current_v = current_entry.vertex;
            let current_idx = vertex_index(current_v, width);
            let current_state = states[current_idx];

            if current_state.closed {
                continue;
            }

            // Discarding a blocked parent can raise the stored cost above that of
            // an entry still in the queue. Such an entry is not stale: it visits
            // the vertex with the stored cost.
            let best_g = current_state.g;
            if current_entry.g_cost > best_g
                && (current_entry.g_cost > best_g + 1e-7
                    || current_entry.f_cost
                        > best_g + current_v.to_point2().distance_to(goal) + EPSILON)
            {
                continue;
            }

            // Set when the repair has already filled `neighbor_buf` for this vertex.
            let mut neighbor_len_cached: Option<usize> = None;
            set_vertex(
                grid,
                current_v,
                current_idx,
                width,
                div_width,
                &clear,
                allow_prefix,
                &mut prefix,
                &mut states,
                &mut neighbor_buf,
                &mut neighbor_len_cached,
            );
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

            states[current_idx].closed = true;
            let current_g = states[current_idx].g;
            let current_idx_u32 = current_idx as u32;
            let current_parent_idx_u32 = states[current_idx].parent;
            let current_parent_idx = current_parent_idx_u32 as usize;
            let current_parent_g = states[current_parent_idx].g;
            let current_parent_pt = div_width.vertex_from_index(current_parent_idx).to_point2();
            let neighbor_len = neighbor_len_cached.unwrap_or_else(|| {
                fill_neighbors_with_cost(grid, current_v, current_idx, width, &mut neighbor_buf)
            });
            for &(neighbor_v, neighbor_idx, step_cost) in &neighbor_buf[..neighbor_len] {
                let neighbor_state = states[neighbor_idx];
                if neighbor_state.closed {
                    continue;
                }

                let neighbor_pt = neighbor_v.to_point2();
                let shortcut_g = current_parent_g + current_parent_pt.distance_to(neighbor_pt);
                let edge_g = current_g + step_cost;

                let (candidate_g, candidate_parent_idx) = if shortcut_g < edge_g {
                    (shortcut_g, current_parent_idx_u32)
                } else {
                    (edge_g, current_idx_u32)
                };

                if candidate_g + EPSILON < neighbor_state.g {
                    states[neighbor_idx].g = candidate_g;
                    states[neighbor_idx].parent = candidate_parent_idx;
                    frontier.push(FrontierEntry {
                        vertex: neighbor_v,
                        g_cost: candidate_g,
                        f_cost: candidate_g + neighbor_pt.distance_to(goal),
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
            let next_idx = states[current_idx].parent as usize;
            if next_idx == current_idx {
                break;
            }
            let point = div_width.vertex_from_index(next_idx).to_point2();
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

/// Checks the popped vertex's parent segment and replaces a blocked parent with
/// the closed neighbor that gives the lowest cost. An infinite cost afterwards
/// means that the vertex has no legal parent yet.
#[allow(clippy::too_many_arguments)]
fn set_vertex(
    grid: &Grid,
    current_v: Vertex,
    current_idx: usize,
    width: usize,
    div_width: FastDiv,
    clear: &impl Fn(Vertex) -> bool,
    allow_prefix: bool,
    prefix: &mut Option<BlockedPrefixSum>,
    states: &mut [LazyVertexState],
    neighbor_buf: &mut [(Vertex, usize, f64); 8],
    neighbor_len_cached: &mut Option<usize>,
) {
    let parent_idx_u32 = states[current_idx].parent;
    if parent_idx_u32 == UNSEEN_VERTEX || parent_idx_u32 as usize == current_idx {
        return;
    }

    let parent_v = div_width.vertex_from_index(parent_idx_u32 as usize);
    if parent_v.x == current_v.x
        || parent_v.y == current_v.y
        || (clear(parent_v) && clear(current_v))
    {
        return;
    }
    if allow_prefix {
        let ps = prefix.get_or_insert_with(|| BlockedPrefixSum::new(grid));
        if ps.segment_bbox_is_clear(parent_v, current_v) {
            return;
        }
    }
    if sampling_vertex_segment_is_legal(grid, parent_v.to_point2(), current_v.to_point2()) {
        return;
    }

    // A local edge to a closed neighbor needs no further ray test. Without
    // one, discard the tentative cost but leave the vertex open for rediscovery.
    let len = fill_neighbors_with_cost(grid, current_v, current_idx, width, neighbor_buf);
    *neighbor_len_cached = Some(len);
    let mut best = LazyVertexState::UNREACHED;
    for &(_neighbor_v, neighbor_idx, step_cost) in &neighbor_buf[..len] {
        let neighbor_state = states[neighbor_idx];
        if !neighbor_state.closed {
            continue;
        }

        let candidate_g = neighbor_state.g + step_cost;
        if candidate_g < best.g {
            best = LazyVertexState {
                g: candidate_g,
                parent: neighbor_idx as u32,
                closed: false,
            };
        }
    }

    states[current_idx] = best;
}

#[derive(Debug, PartialEq)]
struct FrontierEntry {
    vertex: Vertex,
    g_cost: f64,
    f_cost: f64,
}

impl Eq for FrontierEntry {}

impl Ord for FrontierEntry {
    // The bits of non-negative costs sort like the costs. Equal costs compare as
    // equal, so their pop order depends on the order of the pushes.
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_cost.to_bits().cmp(&self.f_cost.to_bits())
    }
}

impl PartialOrd for FrontierEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
