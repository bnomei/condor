//! Online Theta* and the grid-vertex neighborhood shared with [`crate::LazyThetaStar`].
//!
//! Local moves require an open incident cell. This is stricter than the
//! [`crate::has_line_of_sight`] rule for parent shortcuts, which allows a
//! segment to follow a grid line even between two blocked cells.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::UNSEEN;
use crate::{
    Grid, Point,
    any_angle::geometry::{canonicalize_grid_vertex, sampling_vertex_segment_is_legal},
    any_angle::{AnyAnglePath, AnyAnglePathfinder, AnyAngleSearchRequest, AnyAngleSearchResult},
};
use condor_core::Point2;

/// Theta* checks parent shortcuts before assigning them to neighboring vertices.
///
/// For distinct endpoints, `visited_nodes` counts non-stale frontier pops,
/// including the goal. An improved cost can reopen a vertex. Path cost is
/// Euclidean length, not a sum of cell costs. Use [`crate::Anya`] or
/// [`crate::PreparedAnyAngleGrid`] when a shortest any-angle path is required.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThetaStar;

impl AnyAnglePathfinder for ThetaStar {
    fn name(&self) -> &'static str {
        "theta-star"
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
        let mut visited_nodes = 0;
        let watch = crate::search::BudgetWatch::start(request.budget);
        let clear = clear_region(grid, start_v, goal_v, request.budget);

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

            if current_entry.f_cost
                > states[current_idx].g + current_v.to_point2().distance_to(goal) + 1e-9
            {
                continue;
            }

            visited_nodes += 1;

            if current_v == goal_v {
                break;
            }

            if let Err(reason) = watch.check(visited_nodes) {
                return Err(crate::any_angle::budget_error(reason));
            }

            let parent_idx = states[current_idx].parent;
            let parent_v = vertex_from_index(parent_idx, width);
            let parent_clear = clear(parent_v);
            let parent = parent_v.to_point2();
            for neighbor_v in neighbors(grid, current_v) {
                let neighbor_idx = vertex_index(neighbor_v, width);
                // The start's cost never changes, so the same visible
                // shortcut would reproduce the neighbor's exact score.
                if parent_idx == start_idx && states[neighbor_idx].parent == start_idx {
                    continue;
                }
                let neighbor = neighbor_v.to_point2();
                let best = states[neighbor_idx].g;
                let shortcut_g = states[parent_idx].g + parent.distance_to(neighbor);
                let edge_g = states[current_idx].g + current_v.to_point2().distance_to(neighbor);
                // Test both rounded costs before tracing a ray, even on collinear moves.
                if shortcut_g >= best && edge_g >= best {
                    continue;
                }

                let (new_g, predecessor) = if (parent_clear && clear(neighbor_v))
                    || sampling_vertex_segment_is_legal(grid, parent, neighbor)
                {
                    (shortcut_g, parent_idx)
                } else {
                    (edge_g, current_idx)
                };
                if new_g < best {
                    states[neighbor_idx] = VertexState {
                        g: new_g,
                        parent: predecessor,
                    };
                    frontier.push(FrontierEntry {
                        vertex: neighbor_v,
                        f_cost: new_g + neighbor.distance_to(goal),
                    });
                }
            }
        }

        if states[goal_idx].g == f64::INFINITY {
            return crate::any_angle::not_found(visited_nodes);
        }

        let mut points = vec![goal];
        let mut curr_idx = goal_idx;
        while curr_idx != start_idx {
            let next_idx = states[curr_idx].parent;
            if next_idx == curr_idx {
                break;
            }
            let p = vertex_from_index(next_idx, width).to_point2();
            if points
                .last()
                .is_some_and(|last| p.distance_to(*last) > 1e-9)
            {
                points.push(p);
            }
            curr_idx = next_idx;
        }
        if points
            .last()
            .is_some_and(|last| start.distance_to(*last) > 1e-9)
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

/// Shared by both Theta* variants. A finite cost has a parent in the vertex
/// array (stride `grid.width() + 1`); the start is its own parent.
#[derive(Clone, Copy)]
pub(super) struct VertexState {
    pub(super) g: f64,
    pub(super) parent: usize,
}

impl VertexState {
    pub(super) const UNREACHED: Self = Self {
        g: f64::INFINITY,
        parent: UNSEEN,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Vertex {
    x: usize,
    y: usize,
}

impl Vertex {
    pub(super) fn from_point2(p: Point2) -> Option<Self> {
        if p.x < 0.0
            || p.y < 0.0
            || !is_grid_vertex_coordinate(p.x)
            || !is_grid_vertex_coordinate(p.y)
        {
            return None;
        }

        Some(Self {
            x: p.x.round() as usize,
            y: p.y.round() as usize,
        })
    }

    pub(super) fn to_point2(self) -> Point2 {
        Point2::new(self.x as f64, self.y as f64)
    }
}

fn is_grid_vertex_coordinate(value: f64) -> bool {
    (value - value.round()).abs() <= 1e-9
}

pub(super) fn vertex_index(v: Vertex, width: usize) -> usize {
    v.y * width + v.x
}

pub(super) fn vertex_from_index(idx: usize, width: usize) -> Vertex {
    Vertex {
        x: idx % width,
        y: idx / width,
    }
}

pub(super) fn is_vertex_valid(grid: &Grid, v: Vertex) -> bool {
    v.x <= grid.width() && v.y <= grid.height()
}

/// Finds an open rectangle around the start, bounded by the query span.
/// Membership of both endpoints proves visibility; a miss still needs a ray
/// test. The rectangle never restricts which vertices the search may expand.
fn clear_region(
    grid: &Grid,
    start: Vertex,
    goal: Vertex,
    budget: crate::SearchBudget,
) -> impl Fn(Vertex) -> bool {
    // Avoid a scan before the first deadline check. Leave oversized grids
    // to the sampling predicate's clipped-coordinate path.
    let radius = if budget.max_duration.is_some() || grid.cell_count() > i32::MAX as usize {
        0
    } else {
        start
            .x
            .abs_diff(goal.x)
            .max(start.y.abs_diff(goal.y))
            .min(budget.max_expansions.unwrap_or(usize::MAX))
    };
    let row = start.y.min(grid.height() - 1);
    let xs = open_span(start.x, grid.width(), radius, |x| {
        grid.is_walkable(Point::new(x, row))
    });
    let ys = open_span(start.y, grid.height(), radius, |y| {
        !xs.is_empty() && xs.clone().all(|x| grid.is_walkable(Point::new(x, y)))
    });
    // The upper cell bounds are inclusive for vertices.
    move |v| (xs.start..=xs.end).contains(&v.x) && (ys.start..=ys.end).contains(&v.y)
}

fn open_span(
    center: usize,
    limit: usize,
    radius: usize,
    open: impl Fn(usize) -> bool,
) -> std::ops::Range<usize> {
    let mut span = center..center;
    while span.start > center.saturating_sub(radius) && open(span.start - 1) {
        span.start -= 1;
    }
    while span.end < limit.min(center + radius) && open(span.end) {
        span.end += 1;
    }
    span
}

/// A diagonal crosses one incident cell; a cardinal edge needs either side open.
/// Preserve x-major order for frontier ties and Lazy Theta* parent repairs.
pub(super) fn neighbors(grid: &Grid, Vertex { x, y }: Vertex) -> impl Iterator<Item = Vertex> {
    // Wrapped coordinates are out of bounds, so is_walkable rejects the exterior.
    let west = x.wrapping_sub(1);
    let north = y.wrapping_sub(1);
    let nw = grid.is_walkable(Point::new(west, north));
    let sw = grid.is_walkable(Point::new(west, y));
    let ne = grid.is_walkable(Point::new(x, north));
    let se = grid.is_walkable(Point::new(x, y));

    [
        (nw, west, north),
        (nw || sw, west, y),
        (sw, west, y + 1),
        (nw || ne, x, north),
        (sw || se, x, y + 1),
        (ne, x + 1, north),
        (ne || se, x + 1, y),
        (se, x + 1, y + 1),
    ]
    .into_iter()
    .filter_map(|(open, x, y)| open.then_some(Vertex { x, y }))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Cell;

    #[test]
    fn theta_star_finds_direct_path_in_open_field() {
        let grid = Grid::new(10, 10).expect("grid dimensions are valid");
        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(9.0, 9.0));
        let result = ThetaStar.search(&grid, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .unwrap();
        assert_eq!(path.points().len(), 2);
        assert!((path.cost() - (9.0 * 2.0f64.sqrt())).abs() <= 1e-9);
    }

    #[test]
    fn theta_star_detours_around_wall() {
        let mut grid = Grid::new(10, 10).expect("grid dimensions are valid");
        for x in 0..8 {
            grid.set_cell(Point::new(x, 5), Cell::Blocked)
                .expect("valid grid edit");
        }

        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(0.0, 9.0));
        let result = ThetaStar.search(&grid, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .unwrap();
        assert!(path.points().len() >= 3);
        assert!(path.cost() > 9.0);
    }

    #[test]
    fn theta_star_rejects_non_grid_aligned_inputs() {
        let grid = Grid::new(10, 10).expect("grid dimensions are valid");
        let request = AnyAngleSearchRequest::new(Point2::new(0.25, 0.0), Point2::new(9.0, 9.0));
        let result = ThetaStar.search(&grid, request);

        assert_eq!(
            result,
            Err(crate::AnyAngleSearchError::InvalidStart {
                point: Point2::new(0.25, 0.0),
            })
        );
    }
}
