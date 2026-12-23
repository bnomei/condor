//! Online Theta* and the grid-vertex neighborhood shared with [`crate::LazyThetaStar`].
//!
//! Local moves require an open incident cell. This is stricter than the
//! [`crate::has_line_of_sight`] rule for parent shortcuts, which allows a
//! segment to follow a grid line even between two blocked cells.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::f64::consts::SQRT_2;

use crate::{
    Grid,
    any_angle::geometry::{canonicalize_grid_vertex, sampling_vertex_segment_is_legal},
    any_angle::{AnyAnglePath, AnyAnglePathfinder, AnyAngleSearchRequest, AnyAngleSearchResult},
    grid::Cell,
};
use condor_core::Point2;

pub(super) const UNSEEN_VERTEX: u32 = u32::MAX;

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
        let div_width = FastDiv::new(width);
        let mut states = vec![VertexState::UNREACHED; width * height];
        let mut visited_nodes = 0;
        let watch = crate::search::BudgetWatch::start(request.budget);
        let clear = clear_region(grid, start_v, goal_v, request.budget);
        // The prefix sum scans the whole grid without a deadline check, so it is
        // built only without a deadline and after enough ray tests to justify it.
        let allow_prefix =
            request.budget.max_duration.is_none() && grid.cell_count() <= i32::MAX as usize;
        let mut prefix: Option<BlockedPrefixSum> = None;
        let mut los_misses = 0usize;

        let start_idx = vertex_index(start_v, width);
        let goal_idx = vertex_index(goal_v, width);
        let start_idx_u32 = start_idx as u32;

        states[start_idx] = VertexState {
            g: 0.0,
            parent: start_idx_u32,
            blocked_parent: UNSEEN_VERTEX,
        };

        let mut frontier = BinaryHeap::new();
        frontier.push(FrontierEntry {
            vertex: start_v,
            g_cost: 0.0,
            f_cost: start.distance_to(goal),
        });

        let grid_w = grid.width() as u32;
        let grid_h = grid.height() as u32;
        let mut neighbor_buf = [(Vertex { x: 0, y: 0 }, 0usize, 0.0f64); 8];

        while let Some(current_entry) = frontier.pop() {
            let current_v = current_entry.vertex;
            let current_idx = vertex_index(current_v, width);
            let current_state = states[current_idx];

            // A pop is stale if its f cost exceeds the current one by more than
            // 1e-9. Superseded entries within that margin still count as visits.
            // The first two tests only avoid the square root in clear cases.
            if current_entry.g_cost > current_state.g
                && (current_entry.g_cost > current_state.g + 1e-7
                    || current_entry.f_cost
                        > current_state.g + current_v.to_point2().distance_to(goal) + 1e-9)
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

            let current_idx_u32 = current_idx as u32;
            let current_g = current_state.g;
            let parent_idx_u32 = current_state.parent;
            let parent_idx = parent_idx_u32 as usize;
            let parent_g = states[parent_idx].g;
            let parent_v = div_width.vertex_from_index(parent_idx);
            let parent_clear = clear(parent_v);
            // One open rectangle around the parent and all neighbors proves every
            // shortcut from this vertex.
            let all_neighbors_clear = if let Some(ref ps) = prefix {
                let x0 = parent_v.x.min(current_v.x.saturating_sub(1)) as usize;
                let x1 = parent_v.x.max((current_v.x + 1).min(grid_w)) as usize;
                let y0 = parent_v.y.min(current_v.y.saturating_sub(1)) as usize;
                let y1 = parent_v.y.max((current_v.y + 1).min(grid_h)) as usize;
                ps.rect_is_clear(x0, y0, x1, y1)
            } else {
                false
            };
            let parent = parent_v.to_point2();
            let neighbor_len =
                fill_neighbors_with_cost(grid, current_v, current_idx, width, &mut neighbor_buf);
            for &(neighbor_v, neighbor_idx, step_cost) in &neighbor_buf[..neighbor_len] {
                let neighbor_state = states[neighbor_idx];
                // The start's cost never changes, so the same visible
                // shortcut would reproduce the neighbor's exact score.
                if parent_idx_u32 == start_idx_u32 && neighbor_state.parent == start_idx_u32 {
                    continue;
                }
                let neighbor = neighbor_v.to_point2();
                let best = neighbor_state.g;
                let shortcut_g = parent_g + parent.distance_to(neighbor);
                let edge_g = current_g + step_cost;
                // Test both rounded costs before tracing a ray, even on collinear moves.
                if shortcut_g >= best && edge_g >= best {
                    continue;
                }

                // A stored parent is already proven visible: it passed this test
                // or is a local neighbor. Grid lines are always legal.
                let los = if all_neighbors_clear
                    || neighbor_state.parent == parent_idx_u32
                    || (parent_clear && clear(neighbor_v))
                    || parent_v.x == neighbor_v.x
                    || parent_v.y == neighbor_v.y
                {
                    true
                } else if neighbor_state.blocked_parent == parent_idx_u32 {
                    false
                } else {
                    let rect_clear = if let Some(ref ps) = prefix {
                        ps.segment_bbox_is_clear(parent_v, neighbor_v)
                    } else if allow_prefix && los_misses >= 256 {
                        let ps = prefix.insert(BlockedPrefixSum::new(grid));
                        ps.segment_bbox_is_clear(parent_v, neighbor_v)
                    } else {
                        los_misses += 1;
                        false
                    };
                    if rect_clear {
                        true
                    } else {
                        let visible = sampling_vertex_segment_is_legal(grid, parent, neighbor);
                        if !visible {
                            states[neighbor_idx].blocked_parent = parent_idx_u32;
                        }
                        visible
                    }
                };
                let (new_g, predecessor) = if los {
                    (shortcut_g, parent_idx_u32)
                } else {
                    (edge_g, current_idx_u32)
                };
                if new_g < best {
                    states[neighbor_idx].g = new_g;
                    states[neighbor_idx].parent = predecessor;
                    frontier.push(FrontierEntry {
                        vertex: neighbor_v,
                        g_cost: new_g,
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
            let next_idx = states[curr_idx].parent as usize;
            if next_idx == curr_idx {
                break;
            }
            let p = div_width.vertex_from_index(next_idx).to_point2();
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

/// Per-query state of one vertex. A finite cost has a parent in the vertex
/// array (stride `grid.width() + 1`); the start is its own parent.
#[derive(Clone, Copy)]
pub(super) struct VertexState {
    pub(super) g: f64,
    pub(super) parent: u32,
    /// Last parent whose ray to this vertex was blocked, or [`UNSEEN_VERTEX`].
    /// Visibility depends only on the two vertices, so the entry stays valid for
    /// the whole query even when costs change.
    pub(super) blocked_parent: u32,
}

impl VertexState {
    pub(super) const UNREACHED: Self = Self {
        g: f64::INFINITY,
        parent: UNSEEN_VERTEX,
        blocked_parent: UNSEEN_VERTEX,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Vertex {
    pub(super) x: u32,
    pub(super) y: u32,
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
            x: p.x.round() as u32,
            y: p.y.round() as u32,
        })
    }

    #[inline(always)]
    pub(super) fn to_point2(self) -> Point2 {
        Point2::new(f64::from(self.x), f64::from(self.y))
    }
}

fn is_grid_vertex_coordinate(value: f64) -> bool {
    (value - value.round()).abs() <= 1e-9
}

#[inline(always)]
pub(super) fn vertex_index(v: Vertex, width: usize) -> usize {
    v.y as usize * width + v.x as usize
}

/// Splits a vertex index into row and column by multiplying with
/// `ceil(2^64 / width)`. The quotient is exact for every `u32` index; larger
/// indices use ordinary division.
#[derive(Clone, Copy)]
pub(super) struct FastDiv {
    width: usize,
    recip: u64,
}

impl FastDiv {
    pub(super) fn new(width: usize) -> Self {
        let recip = if width >= 2 && width <= u32::MAX as usize {
            (1u128 << 64).div_ceil(width as u128) as u64
        } else {
            0
        };
        Self { width, recip }
    }

    #[inline(always)]
    pub(super) fn div_rem(self, idx: usize) -> (usize, usize) {
        if self.recip != 0 && idx <= u32::MAX as usize {
            let y = ((u128::from(idx as u32) * u128::from(self.recip)) >> 64) as usize;
            (y, idx - y * self.width)
        } else {
            (idx / self.width, idx % self.width)
        }
    }

    #[inline(always)]
    pub(super) fn vertex_from_index(self, idx: usize) -> Vertex {
        let (y, x) = self.div_rem(idx);
        Vertex {
            x: x as u32,
            y: y as u32,
        }
    }
}

/// Entry `y * stride + x` counts the blocked cells in columns `0..x`, rows `0..y`.
///
/// An open rectangle proves that its vertices see each other. A blocked cell in
/// it proves nothing, so the caller must still trace the ray. Callers limit grids
/// to `i32::MAX` cells, so adding two entries cannot overflow `u32`.
pub(super) enum BlockedPrefixSum {
    U16 { stride: usize, sum: Vec<u16> },
    U32 { stride: usize, sum: Vec<u32> },
}

impl BlockedPrefixSum {
    pub(super) fn new(grid: &Grid) -> Self {
        let w = grid.width();
        let h = grid.height();
        let stride = w + 1;
        let cells = grid.cells();
        if grid.cell_count() <= u16::MAX as usize {
            let mut sum = vec![0u16; stride * (h + 1)];
            for y in 0..h {
                let cell_row = &cells[y * w..(y + 1) * w];
                let prev_base = y * stride;
                let cur_base = (y + 1) * stride;
                let mut row_acc = 0u16;
                for x in 0..w {
                    row_acc += u16::from(cell_row[x] == Cell::Blocked);
                    sum[cur_base + x + 1] = sum[prev_base + x + 1] + row_acc;
                }
            }
            Self::U16 { stride, sum }
        } else {
            let mut sum = vec![0u32; stride * (h + 1)];
            for y in 0..h {
                let cell_row = &cells[y * w..(y + 1) * w];
                let prev_base = y * stride;
                let cur_base = (y + 1) * stride;
                let mut row_acc = 0u32;
                for x in 0..w {
                    row_acc += u32::from(cell_row[x] == Cell::Blocked);
                    sum[cur_base + x + 1] = sum[prev_base + x + 1] + row_acc;
                }
            }
            Self::U32 { stride, sum }
        }
    }

    #[inline(always)]
    pub(super) fn rect_is_clear(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> bool {
        match self {
            Self::U16 { stride, sum } => {
                let r0 = y0 * *stride;
                let r1 = y1 * *stride;
                u32::from(sum[r1 + x1]) + u32::from(sum[r0 + x0])
                    == u32::from(sum[r1 + x0]) + u32::from(sum[r0 + x1])
            }
            Self::U32 { stride, sum } => {
                let r0 = y0 * *stride;
                let r1 = y1 * *stride;
                sum[r1 + x1] + sum[r0 + x0] == sum[r1 + x0] + sum[r0 + x1]
            }
        }
    }

    #[inline(always)]
    pub(super) fn segment_bbox_is_clear(&self, a: Vertex, b: Vertex) -> bool {
        let (x0, x1) = if a.x < b.x { (a.x, b.x) } else { (b.x, a.x) };
        let (y0, y1) = if a.y < b.y { (a.y, b.y) } else { (b.y, a.y) };
        self.rect_is_clear(x0 as usize, y0 as usize, x1 as usize, y1 as usize)
    }
}

pub(super) fn is_vertex_valid(grid: &Grid, v: Vertex) -> bool {
    v.x as usize <= grid.width() && v.y as usize <= grid.height()
}

/// Finds an open rectangle around the start, bounded by the query span.
/// Membership of both endpoints proves visibility; a miss still needs a ray
/// test. The rectangle never restricts which vertices the search may expand.
pub(super) fn clear_region(
    grid: &Grid,
    start: Vertex,
    goal: Vertex,
    budget: crate::SearchBudget,
) -> impl Fn(Vertex) -> bool {
    // Avoid a scan before the first deadline check. Leave oversized grids
    // to the sampling predicate's clipped-coordinate path.
    let start_x = start.x as usize;
    let start_y = start.y as usize;
    let radius = if budget.max_duration.is_some() || grid.cell_count() > i32::MAX as usize {
        0
    } else {
        start_x
            .abs_diff(goal.x as usize)
            .max(start_y.abs_diff(goal.y as usize))
            .min(budget.max_expansions.unwrap_or(usize::MAX))
    };
    let grid_w = grid.width();
    let grid_h = grid.height();
    let cells = grid.cells();
    let row = start_y.min(grid_h - 1);
    let row_slice = &cells[row * grid_w..(row + 1) * grid_w];
    let xs = open_span(start_x, grid_w, radius, |x| row_slice[x] == Cell::Open);
    let ys = if xs.is_empty() {
        start_y..start_y
    } else {
        let x0 = xs.start;
        let x1 = xs.end;
        open_span(start_y, grid_h, radius, |y| {
            cells[y * grid_w + x0..y * grid_w + x1]
                .iter()
                .all(|&c| c == Cell::Open)
        })
    };
    let (x0, x1) = (xs.start as u32, xs.end as u32);
    let (y0, y1) = (ys.start as u32, ys.end as u32);
    // The upper cell bounds are inclusive for vertices.
    move |v| v.x >= x0 && v.x <= x1 && v.y >= y0 && v.y <= y1
}

fn open_span(
    center: usize,
    limit: usize,
    radius: usize,
    open: impl Fn(usize) -> bool,
) -> std::ops::Range<usize> {
    let mut span = center..center;
    let min_lo = center.saturating_sub(radius);
    let max_hi = limit.min(center + radius);
    while span.start > min_lo && open(span.start - 1) {
        span.start -= 1;
    }
    while span.end < max_hi && open(span.end) {
        span.end += 1;
    }
    span
}

/// Writes each neighbor with its vertex index and step cost to the front of
/// `out` and returns their number.
///
/// A diagonal crosses one incident cell; a cardinal edge needs either side open.
/// Preserve x-major order for frontier ties and Lazy Theta* parent repairs.
#[inline(always)]
pub(super) fn fill_neighbors_with_cost(
    grid: &Grid,
    Vertex { x, y }: Vertex,
    current_idx: usize,
    vertex_width: usize,
    out: &mut [(Vertex, usize, f64); 8],
) -> usize {
    let xu = x as usize;
    let yu = y as usize;
    let grid_w = grid.width();
    let grid_h = grid.height();
    let cells = grid.cells();
    let has_w = xu > 0;
    let has_e = xu < grid_w;
    let has_n = yu > 0;
    let has_s = yu < grid_h;
    let row_n = yu.wrapping_sub(1).wrapping_mul(grid_w);
    let row_s = yu * grid_w;
    let nw = has_w && has_n && cells[row_n + xu - 1] == Cell::Open;
    let sw = has_w && has_s && cells[row_s + xu - 1] == Cell::Open;
    let ne = has_e && has_n && cells[row_n + xu] == Cell::Open;
    let se = has_e && has_s && cells[row_s + xu] == Cell::Open;

    let west = x.wrapping_sub(1);
    let north = y.wrapping_sub(1);
    let east = x + 1;
    let south = y + 1;
    let idx_n = current_idx.wrapping_sub(vertex_width);
    let idx_s = current_idx + vertex_width;

    let mut len = 0usize;
    if nw {
        out[len] = (Vertex { x: west, y: north }, idx_n.wrapping_sub(1), SQRT_2);
        len += 1;
    }
    if nw || sw {
        out[len] = (Vertex { x: west, y }, current_idx.wrapping_sub(1), 1.0);
        len += 1;
    }
    if sw {
        out[len] = (Vertex { x: west, y: south }, idx_s.wrapping_sub(1), SQRT_2);
        len += 1;
    }
    if nw || ne {
        out[len] = (Vertex { x, y: north }, idx_n, 1.0);
        len += 1;
    }
    if sw || se {
        out[len] = (Vertex { x, y: south }, idx_s, 1.0);
        len += 1;
    }
    if ne {
        out[len] = (Vertex { x: east, y: north }, idx_n.wrapping_add(1), SQRT_2);
        len += 1;
    }
    if ne || se {
        out[len] = (Vertex { x: east, y }, current_idx + 1, 1.0);
        len += 1;
    }
    if se {
        out[len] = (Vertex { x: east, y: south }, idx_s + 1, SQRT_2);
        len += 1;
    }
    len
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Point;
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
