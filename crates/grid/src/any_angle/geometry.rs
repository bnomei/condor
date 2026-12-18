//! Grid-vertex legality for any-angle search and visibility graphs.
//!
//! The exact oracle and prepared graph use row crossings and interior lattice
//! vertices to test visibility. [`crate::has_line_of_sight`] and the Theta*
//! solvers use an independent cell-by-cell DDA traversal. Both allow travel
//! along grid lines and reject diagonal pinches inside a segment, not at its ends.

use crate::{
    Grid, Point,
    any_angle::{AnyAnglePath, AnyAnglePathBuildError},
};
use condor_core::Point2;

pub(crate) const RELATIVE_EPSILON: f64 = 1e-12;

/// Scale-aware floating equality for derived geometry values.
#[must_use]
pub fn approximately_equal(a: f64, b: f64) -> bool {
    let scale = 1.0_f64.max(a.abs()).max(b.abs());
    (a - b).abs() <= RELATIVE_EPSILON * scale
}

/// Whether `value` is within `1e-9` of a non-negative integer grid coordinate.
#[must_use]
pub fn is_grid_vertex_coordinate(value: f64) -> bool {
    value.is_finite() && value >= 0.0 && (value - value.round()).abs() <= 1e-9
}

/// Parses a grid vertex from continuous coordinates.
#[must_use]
pub fn parse_grid_vertex(point: Point2) -> Option<(usize, usize)> {
    let canonical = canonicalize_grid_vertex(point)?;
    Some((canonical.x as usize, canonical.y as usize))
}

/// Rounds a near-integer coordinate to its canonical grid vertex.
#[must_use]
pub fn canonicalize_grid_vertex(point: Point2) -> Option<Point2> {
    if !is_grid_vertex_coordinate(point.x) || !is_grid_vertex_coordinate(point.y) {
        return None;
    }
    Some(Point2::new(point.x.round(), point.y.round()))
}

/// Accepts grid vertices in inclusive bounds, regardless of incident cell occupancy.
#[must_use]
pub fn is_endpoint_valid(grid: &Grid, point: Point2) -> bool {
    let Some((x, y)) = parse_grid_vertex(point) else {
        return false;
    };
    x <= grid.width() && y <= grid.height()
}

/// Local `2×2` occupancy around integer vertex `(vx, vy)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuadrantOccupancy {
    pub northwest: bool,
    pub northeast: bool,
    pub southwest: bool,
    pub southeast: bool,
}

impl QuadrantOccupancy {
    /// Number of blocked cells among the four incident quadrants (0..=4).
    #[must_use]
    pub const fn blocked_count(self) -> u8 {
        (self.northwest as u8)
            + (self.northeast as u8)
            + (self.southwest as u8)
            + (self.southeast as u8)
    }

    /// Opposite blocked cells forbid a sloped segment from crossing this vertex.
    #[must_use]
    pub const fn has_forbidden_pinch_mask(self) -> bool {
        (self.northwest && self.southeast) || (self.northeast && self.southwest)
    }
}

/// Classification of a grid vertex from its local `2×2` mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum VertexClass {
    /// No blocked quadrant touches this vertex.
    Open,
    /// All four incident cells are blocked.
    FullyBlocked,
    /// Exactly one blocked quadrant: convex obstacle corner.
    ConvexObstacleCorner,
    /// Two adjacent blocked quadrants: concave obstacle corner.
    ConcaveObstacleCorner,
    /// Two diagonally opposite blocked quadrants.
    ForbiddenPinch,
    /// Three blocked quadrants.
    ConcaveFreeSpace,
    /// Mixed boundary without a retained turning role.
    Boundary,
}

/// One directed obstacle-union boundary segment between grid vertices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundaryEdge {
    pub start: Point2,
    pub end: Point2,
}

/// Whether cell `(cx, cy)` is blocked. Out-of-bounds counts as blocked.
#[must_use]
pub fn cell_is_blocked(grid: &Grid, cx: i32, cy: i32) -> bool {
    if cx < 0 || cy < 0 {
        return true;
    }
    let (cx, cy) = (cx as usize, cy as usize);
    if cx >= grid.width() || cy >= grid.height() {
        return true;
    }
    !grid.is_walkable(Point::new(cx, cy))
}

/// Reads quadrant occupancy around integer vertex `(vx, vy)`.
#[must_use]
pub fn quadrant_occupancy(grid: &Grid, vx: i32, vy: i32) -> QuadrantOccupancy {
    QuadrantOccupancy {
        northwest: quadrant_cell_is_blocked(grid, vx - 1, vy - 1),
        northeast: quadrant_cell_is_blocked(grid, vx, vy - 1),
        southwest: quadrant_cell_is_blocked(grid, vx - 1, vy),
        southeast: quadrant_cell_is_blocked(grid, vx, vy),
    }
}

/// Quadrant mask for corner retention; out-of-bounds is open exterior, not blocked.
fn quadrant_cell_is_blocked(grid: &Grid, cx: i32, cy: i32) -> bool {
    if cx < 0 || cy < 0 {
        return false;
    }
    let (cx, cy) = (cx as usize, cy as usize);
    if cx >= grid.width() || cy >= grid.height() {
        return false;
    }
    !grid.is_walkable(Point::new(cx, cy))
}

/// Classifies a grid vertex for corner retention and diagnostics.
#[must_use]
#[allow(dead_code)]
pub fn classify_vertex(grid: &Grid, vx: i32, vy: i32) -> VertexClass {
    let mask = quadrant_occupancy(grid, vx, vy);
    match mask.blocked_count() {
        0 => VertexClass::Open,
        4 => VertexClass::FullyBlocked,
        1 => VertexClass::ConvexObstacleCorner,
        2 if mask.has_forbidden_pinch_mask() => VertexClass::ForbiddenPinch,
        2 => VertexClass::ConcaveObstacleCorner,
        3 => VertexClass::ConcaveFreeSpace,
        _ => VertexClass::Boundary,
    }
}

/// Identifies candidate turns for Anya's interval search.
///
/// Mixed masks include pinches: a turn can end one segment and start another
/// there. This filter does not restrict the exact visibility graph's vertex set.
#[must_use]
pub fn retain_as_corner(grid: &Grid, vx: i32, vy: i32) -> bool {
    if vx < 0 || vy < 0 || vx > grid.width() as i32 || vy > grid.height() as i32 {
        return false;
    }
    let blocked = quadrant_occupancy(grid, vx, vy).blocked_count();
    (1..=3).contains(&blocked)
}

/// Grid vertices retained by the corner-visibility oracle.
///
/// Emit all grid vertices in `(x, y)` order, including every turning corner,
/// boundary endpoint and canonical query endpoint. This order breaks ties in
/// the visibility graph, so it deliberately differs from cell storage order.
#[must_use]
pub fn retained_visibility_vertices(grid: &Grid) -> Vec<Point2> {
    let mut vertices = Vec::with_capacity((grid.width() + 1) * (grid.height() + 1));
    for vx in 0..=grid.width() {
        for vy in 0..=grid.height() {
            vertices.push(Point2::new(vx as f64, vy as f64));
        }
    }
    // Only enormous coordinates can merge neighboring integer vertices.
    let extent = grid.width().max(grid.height()) as f64;
    if approximately_equal(extent, extent - 1.0) {
        vertices.dedup_by(|left, right| {
            approximately_equal(left.x, right.x) && approximately_equal(left.y, right.y)
        });
    }
    vertices
}

/// Whether the neighbor across a blocked-cell side is open or outside the grid.
fn neighbor_is_open_or_outside_for_boundary(grid: &Grid, cx: i32, cy: i32) -> bool {
    if cx < 0 || cy < 0 || cx >= grid.width() as i32 || cy >= grid.height() as i32 {
        return true;
    }
    grid.is_walkable(Point::new(cx as usize, cy as usize))
}

/// Emits one unit edge per blocked cell side facing open space or the grid exterior.
#[must_use]
pub fn extract_boundary_edges(grid: &Grid) -> Vec<BoundaryEdge> {
    let mut edges = Vec::new();
    for cy in 0..grid.height() as i32 {
        for cx in 0..grid.width() as i32 {
            if !cell_is_blocked(grid, cx, cy) {
                continue;
            }
            let x0 = cx as f64;
            let y0 = cy as f64;
            let x1 = (cx + 1) as f64;
            let y1 = (cy + 1) as f64;
            if neighbor_is_open_or_outside_for_boundary(grid, cx - 1, cy) {
                edges.push(BoundaryEdge {
                    start: Point2::new(x0, y0),
                    end: Point2::new(x0, y1),
                });
            }
            if neighbor_is_open_or_outside_for_boundary(grid, cx + 1, cy) {
                edges.push(BoundaryEdge {
                    start: Point2::new(x1, y0),
                    end: Point2::new(x1, y1),
                });
            }
            if neighbor_is_open_or_outside_for_boundary(grid, cx, cy - 1) {
                edges.push(BoundaryEdge {
                    start: Point2::new(x0, y0),
                    end: Point2::new(x1, y0),
                });
            }
            if neighbor_is_open_or_outside_for_boundary(grid, cx, cy + 1) {
                edges.push(BoundaryEdge {
                    start: Point2::new(x0, y1),
                    end: Point2::new(x1, y1),
                });
            }
        }
    }
    edges
}

/// Tests line of sight for the exact oracle and prepared graph.
///
/// After snapping both endpoints to in-bounds vertices, a segment may follow
/// cell boundaries but cannot enter a blocked cell's interior or pass through
/// a diagonal pinch on a slope.
#[must_use]
pub fn segment_is_legal(grid: &Grid, start: Point2, end: Point2) -> bool {
    let Some(start) = canonicalize_grid_vertex(start) else {
        return false;
    };
    let Some(end) = canonicalize_grid_vertex(end) else {
        return false;
    };
    if !is_endpoint_valid(grid, start) || !is_endpoint_valid(grid, end) {
        return false;
    }
    vertex_segment_is_legal(grid, start, end)
}

/// Visibility graph nodes are already canonical, in-bounds grid vertices.
pub(crate) fn vertex_segment_is_legal(grid: &Grid, start: Point2, end: Point2) -> bool {
    // Grid lines follow cell boundaries and never cross a diagonal pinch.
    if start.x == end.x || start.y == end.y {
        return true;
    }

    if segment_crosses_blocked_interior(grid, start, end) {
        return false;
    }

    !segment_has_interior_pinch_violation(grid, start, end)
}

/// Independent DDA predicate behind [`crate::has_line_of_sight`] and the sampling oracle.
///
/// Tests crossed cells and pinches in the same traversal on grids with at most
/// `i32::MAX` cells. Larger grids use separate clipping and pinch checks.
#[must_use]
pub fn sampling_segment_is_legal(grid: &Grid, start: Point2, end: Point2) -> bool {
    let Some(start) = canonicalize_grid_vertex(start) else {
        return false;
    };
    let Some(end) = canonicalize_grid_vertex(end) else {
        return false;
    };
    if !is_endpoint_valid(grid, start) || !is_endpoint_valid(grid, end) {
        return false;
    }
    sampling_vertex_segment_is_legal(grid, start, end)
}

/// DDA visibility for canonical, in-bounds grid vertices.
pub(crate) fn sampling_vertex_segment_is_legal(grid: &Grid, start: Point2, end: Point2) -> bool {
    if start.x == end.x || start.y == end.y {
        return true;
    }

    // Integer endpoints separate distinct crossing times by at least
    // 1 / (|dx| * |dy|) >= 1 / cell_count. Keep clipping for grids where
    // i32 coordinates could saturate or a crossing could approach 1e-12.
    if grid.cell_count() > i32::MAX as usize {
        return !reference_segment_crosses_blocked_interior(grid, start, end)
            && !reference_segment_has_interior_pinch_violation(grid, start, end);
    }

    let dx = end.x as i32 - start.x as i32;
    let dy = end.y as i32 - start.y as i32;
    let (sx, sy) = (dx.signum(), dy.signum());
    // Begin inside the first crossed cell, skipping any time-zero step.
    let mut x = start.x as i32 - i32::from(dx < 0);
    let mut y = start.y as i32 - i32::from(dy < 0);
    let last_x = end.x as i32 - i32::from(dx > 0);
    let (dx, dy) = (dx.abs(), dy.abs());
    // Compare boundary times scaled by dx * dy. A tie is a vertex,
    // and the only tie in the last column is the endpoint itself.
    let mut error = dy - dx;
    while grid.is_walkable(Point::new(x as usize, y as usize)) {
        match error.cmp(&0) {
            std::cmp::Ordering::Less => {
                x += sx;
                error += dy;
            }
            std::cmp::Ordering::Greater => {
                y += sy;
                error -= dx;
            }
            std::cmp::Ordering::Equal => {
                if x == last_x {
                    return true;
                }
                // Only the two side cells can pinch an otherwise open ray.
                if !grid.is_walkable(Point::new((x + sx) as usize, y as usize))
                    && !grid.is_walkable(Point::new(x as usize, (y + sy) as usize))
                {
                    return false;
                }
                x += sx;
                y += sy;
                error = dy - dx;
            }
        }
    }
    false
}

/// Validates a polyline with the sampling reference predicate.
#[must_use]
pub fn validate_sampling_path(grid: &Grid, points: &[Point2]) -> bool {
    if points.is_empty() {
        return false;
    }
    if !is_endpoint_valid(grid, points[0]) || !is_endpoint_valid(grid, *points.last().unwrap()) {
        return false;
    }
    points
        .windows(2)
        .all(|pair| sampling_segment_is_legal(grid, pair[0], pair[1]))
}

/// Checks a nonempty polyline for legal vertices and segments, not for a match
/// with the requested start and goal.
#[must_use]
pub fn validate_path(grid: &Grid, points: &[Point2]) -> bool {
    if points.is_empty() {
        return false;
    }
    if !is_endpoint_valid(grid, points[0]) || !is_endpoint_valid(grid, *points.last().unwrap()) {
        return false;
    }
    points
        .windows(2)
        .all(|pair| segment_is_legal(grid, pair[0], pair[1]))
}

/// Recomputes Euclidean polyline length.
#[must_use]
pub fn recompute_path_cost(points: &[Point2]) -> f64 {
    points
        .windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}

/// Builds an [`AnyAnglePath`] from the supplied points after checking visibility.
///
/// # Errors
///
/// Returns [`AnyAnglePathBuildError::Empty`] for both empty and illegal paths.
pub fn validated_any_angle_path(
    grid: &Grid,
    points: Vec<Point2>,
) -> Result<AnyAnglePath, AnyAnglePathBuildError> {
    if points.is_empty() {
        return Err(AnyAnglePathBuildError::Empty);
    }
    if !validate_path(grid, &points) {
        return Err(AnyAnglePathBuildError::Empty);
    }
    AnyAnglePath::from_points(points)
}

const CLIP_EPS: f64 = 1e-12;

/// Row, crossed cell columns and any interior lattice vertex at row entry.
/// Both endpoints are canonical, with `top.y < bottom.y` and distinct x.
fn crossed_rows(
    top: Point2,
    bottom: Point2,
) -> impl Iterator<Item = (i32, std::ops::Range<i32>, Option<i32>)> {
    // A row exits where the next enters. Keep the floor and ceiling of
    // that crossing together, so corner hits stay exact with one division.
    let dy = bottom.y as i64 - top.y as i64;
    let dx = bottom.x as i64 - top.x as i64;
    let mut x = top.x as i64 * dy;
    let mut floor = top.x as i32;
    let mut ceil = floor;
    (top.y as i32..bottom.y as i32).map(move |cy| {
        let vertex = (cy != top.y as i32 && floor == ceil).then_some(floor);
        x += dx;
        let next_floor = (x / dy).min(i32::MAX as i64) as i32;
        let next_ceil = next_floor.saturating_add(i32::from(x % dy != 0));
        let (min_cx, max_cx) = if dx > 0 {
            (floor, next_ceil)
        } else {
            (next_floor, ceil)
        };
        floor = next_floor;
        ceil = next_ceil;
        (cy, min_cx..max_cx, vertex)
    })
}

fn segment_crosses_blocked_interior(grid: &Grid, start: Point2, end: Point2) -> bool {
    let (top, bottom) = if start.y < end.y {
        (start, end)
    } else {
        (end, start)
    };
    for (cy, columns, _) in crossed_rows(top, bottom) {
        for cx in columns {
            if !cell_is_blocked(grid, cx, cy) {
                continue;
            }
            // Every enumerated cell has a positive crossing. Integer endpoints
            // put its duration at least 1 / |dx * dy| >= 1 / cell_count.
            // Clipping trims EPS at both ends, requires another EPS inside,
            // and needs margin for rounding. Only huge grids need that check.
            if grid.cell_count() as u64 <= (0.25 / CLIP_EPS) as u64
                || segment_intersects_open_cell_interior(start, end, cx, cy)
            {
                return true;
            }
        }
    }
    false
}

/// Blocked-cell and pinch masks for testing vertically translated rays together.
/// Each column fits in one word on grids up to 64 × 64 cells.
pub(crate) struct VisibilityColumns {
    blocked: Vec<u64>,
    pinched: Vec<u64>,
}

impl VisibilityColumns {
    pub(crate) fn new(grid: &Grid) -> Option<Self> {
        if grid.width().max(grid.height()) > u64::BITS as usize {
            return None;
        }
        let mut blocked = vec![0; grid.width()];
        let mut pinched = vec![0; grid.width()];
        for x in 0..grid.width() {
            for y in 0..grid.height() {
                if cell_is_blocked(grid, x as i32, y as i32) {
                    blocked[x] |= 1 << y;
                }
                if quadrant_occupancy(grid, x as i32, y as i32).has_forbidden_pinch_mask() {
                    pinched[x] |= 1 << y;
                }
            }
        }
        Some(Self { blocked, pinched })
    }

    /// Filters candidate upper endpoint rows for both slopes (`left < right`, `dy > 0`).
    /// Bit `y` starts at `(left, y)` in the first result and `(right, y)` in the second.
    pub(crate) fn visible_starts(
        &self,
        left: usize,
        right: usize,
        dy: usize,
        starts: u64,
    ) -> (u64, u64) {
        let top = Point2::new(left as f64, 0.0);
        let bottom = Point2::new(right as f64, dy as f64);
        let (mut down, mut up) = (starts, starts);
        for (row, columns, vertex) in crossed_rows(top, bottom) {
            let y = row as usize;
            for x in columns {
                let cells = self.blocked[x as usize];
                // Reflection maps cell row y to dy - 1 - y, but a vertex
                // lies on a row boundary and reflects to dy - y.
                down &= !(cells >> y);
                up &= !(cells >> (dy - 1 - y));
            }
            if let Some(x) = vertex {
                let pinches = self.pinched[x as usize];
                down &= !(pinches >> y);
                up &= !(pinches >> (dy - y));
            }
            if down | up == 0 {
                break;
            }
        }
        (down, up)
    }
}

fn segment_intersects_open_cell_interior(start: Point2, end: Point2, cx: i32, cy: i32) -> bool {
    let min_x = cx as f64;
    let min_y = cy as f64;
    let max_x = min_x + 1.0;
    let max_y = min_y + 1.0;
    segment_intersects_open_rectangle(start, end, min_x, min_y, max_x, max_y)
}

fn segment_intersects_open_rectangle(
    start: Point2,
    end: Point2,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
) -> bool {
    if point_in_open_rectangle(start, min_x, min_y, max_x, max_y)
        || point_in_open_rectangle(end, min_x, min_y, max_x, max_y)
    {
        return true;
    }
    clip_segment_to_open_rectangle(start, end, min_x, min_y, max_x, max_y).is_some()
}

fn clip_segment_to_open_rectangle(
    start: Point2,
    end: Point2,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
) -> Option<(f64, f64)> {
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    let dx = end.x - start.x;
    let dy = end.y - start.y;

    for (p, dp, min, max) in [(start.x, dx, min_x, max_x), (start.y, dy, min_y, max_y)] {
        if dp.abs() <= 1e-15 {
            if !(p > min + CLIP_EPS && p < max - CLIP_EPS) {
                return None;
            }
        } else if dp > 0.0 {
            t0 = t0.max((min - p) / dp + CLIP_EPS);
            t1 = t1.min((max - p) / dp - CLIP_EPS);
        } else {
            t0 = t0.max((max - p) / dp + CLIP_EPS);
            t1 = t1.min((min - p) / dp - CLIP_EPS);
        }
        if t0 > t1 {
            return None;
        }
    }

    if t1 - t0 <= CLIP_EPS {
        return None;
    }
    Some((t0.max(0.0), t1.min(1.0)))
}

fn point_in_open_rectangle(point: Point2, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> bool {
    point.x > min_x && point.x < max_x && point.y > min_y && point.y < max_y
}

fn segment_has_interior_pinch_violation(grid: &Grid, start: Point2, end: Point2) -> bool {
    let (x, y) = (start.x as i32, start.y as i32);
    let dx = end.x as i32 - x;
    let dy = end.y as i32 - y;
    let gcd = gcd_i32(dx.abs(), dy.abs());
    if gcd <= 1 || dx == 0 || dy == 0 {
        return false;
    }
    let (sx, sy) = (dx / gcd, dy / gcd);
    (1..gcd).any(|i| quadrant_occupancy(grid, x + i * sx, y + i * sy).has_forbidden_pinch_mask())
}

fn reference_quadrant_cell_is_blocked(grid: &Grid, cx: i32, cy: i32) -> bool {
    if cx < 0 || cy < 0 {
        return false;
    }
    let (cx, cy) = (cx as usize, cy as usize);
    if cx >= grid.width() || cy >= grid.height() {
        return false;
    }
    !grid.is_walkable(Point::new(cx, cy))
}

fn reference_quadrant_occupancy(grid: &Grid, vx: i32, vy: i32) -> QuadrantOccupancy {
    QuadrantOccupancy {
        northwest: reference_quadrant_cell_is_blocked(grid, vx - 1, vy - 1),
        northeast: reference_quadrant_cell_is_blocked(grid, vx, vy - 1),
        southwest: reference_quadrant_cell_is_blocked(grid, vx - 1, vy),
        southeast: reference_quadrant_cell_is_blocked(grid, vx, vy),
    }
}

fn reference_segment_has_interior_pinch_violation(grid: &Grid, start: Point2, end: Point2) -> bool {
    let (mut vx, mut vy) = (start.x as i32, start.y as i32);
    let dx = end.x as i32 - vx;
    let dy = end.y as i32 - vy;

    let gcd = gcd_i32(dx.abs(), dy.abs());
    if gcd <= 1 || dx == 0 || dy == 0 {
        return false;
    }
    let step_x = dx / gcd;
    let step_y = dy / gcd;

    for _ in 1..gcd {
        vx += step_x;
        vy += step_y;
        if reference_quadrant_occupancy(grid, vx, vy).has_forbidden_pinch_mask() {
            return true;
        }
    }
    false
}

fn reference_segment_crosses_blocked_interior(grid: &Grid, start: Point2, end: Point2) -> bool {
    for (cx, cy) in dda_traverse_cells(start, end) {
        if !cell_is_blocked(grid, cx, cy) {
            continue;
        }
        if reference_segment_hits_cell_open_interior(start, end, cx, cy) {
            return true;
        }
    }
    false
}

fn reference_segment_hits_cell_open_interior(start: Point2, end: Point2, cx: i32, cy: i32) -> bool {
    let min_x = cx as f64;
    let min_y = cy as f64;
    let max_x = min_x + 1.0;
    let max_y = min_y + 1.0;
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let mut t_enter = 0.0_f64;
    let mut t_exit = 1.0_f64;

    for (p, dp, min, max) in [(start.x, dx, min_x, max_x), (start.y, dy, min_y, max_y)] {
        if dp.abs() <= 1e-15 {
            if !(p > min && p < max) {
                return false;
            }
        } else {
            let mut enter = (min - p) / dp;
            let mut exit = (max - p) / dp;
            if enter > exit {
                std::mem::swap(&mut enter, &mut exit);
            }
            t_enter = t_enter.max(enter);
            t_exit = t_exit.min(exit);
            if t_enter > t_exit {
                return false;
            }
        }
    }

    const EPS: f64 = 1e-12;
    if t_exit - t_enter <= EPS {
        return false;
    }

    let open_enter = t_enter.max(0.0) + EPS;
    let open_exit = t_exit.min(1.0) - EPS;
    if open_exit <= open_enter {
        return false;
    }

    let mid = (open_enter + open_exit) * 0.5;
    let x = start.x + mid * dx;
    let y = start.y + mid * dy;
    x > min_x && x < max_x && y > min_y && y < max_y
}

/// Stream candidate cells so a blocked interior can stop the ray immediately.
fn dda_traverse_cells(start: Point2, end: Point2) -> impl Iterator<Item = (i32, i32)> {
    let (cx, cy) = (start.x as i32, start.y as i32);
    let (end_cx, end_cy) = (end.x as i32, end.y as i32);
    let step_x = (end_cx - cx).signum();
    let step_y = (end_cy - cy).signum();
    let dx = i64::from(cx.abs_diff(end_cx));
    let dy = i64::from(cy.abs_diff(end_cy));

    // Compare the next crossing times scaled by dx * dy. From an integer
    // vertex a negative step crosses its first boundary at time zero.
    let mut error = i64::from(step_x > 0) * dy - i64::from(step_y > 0) * dx;

    std::iter::successors(Some((cx, cy)), move |&(mut cx, mut cy)| {
        if cx == end_cx && cy == end_cy {
            return None;
        }

        let advance_x = cx != end_cx && error <= 0;
        let advance_y = cy != end_cy && error >= 0;
        if advance_x {
            cx += step_x;
            error += dy;
        }
        if advance_y {
            cy += step_y;
            error -= dx;
        }
        Some((cx, cy))
    })
}

fn gcd_i32(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a.abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Cell;

    fn block(grid: &mut Grid, cells: &[(usize, usize)]) {
        for &(x, y) in cells {
            grid.set_cell(Point::new(x, y), Cell::Blocked)
                .expect("cell in bounds");
        }
    }

    #[test]
    fn open_diagonal_is_legal() {
        let grid = Grid::new(5, 5).expect("grid");
        assert!(segment_is_legal(
            &grid,
            Point2::new(0.0, 0.0),
            Point2::new(4.0, 4.0)
        ));
    }

    #[test]
    fn blocked_interior_is_illegal() {
        let mut grid = Grid::new(5, 5).expect("grid");
        block(&mut grid, &[(2, 2)]);
        assert!(!segment_is_legal(
            &grid,
            Point2::new(0.0, 0.0),
            Point2::new(4.0, 4.0)
        ));
    }

    #[test]
    fn sloped_segment_checks_both_partial_cells_in_a_row() {
        let a = Point2::new(7.0, 0.0);
        let b = Point2::new(0.0, 3.0);
        // The middle row runs from x = 14/3 to x = 7/3.
        for (x, visible) in [(1, true), (2, false), (4, false), (5, true)] {
            let mut grid = Grid::new(7, 3).unwrap();
            block(&mut grid, &[(x, 1)]);
            assert_eq!(segment_is_legal(&grid, a, b), visible);
            assert_eq!(segment_is_legal(&grid, b, a), visible);
            assert_eq!(sampling_segment_is_legal(&grid, a, b), visible);
            assert_eq!(sampling_segment_is_legal(&grid, b, a), visible);
        }
    }

    #[test]
    fn opposite_blocked_pinch_is_illegal() {
        let mut grid = Grid::new(4, 4).expect("grid");
        block(&mut grid, &[(1, 1), (2, 2)]);
        assert!(!segment_is_legal(
            &grid,
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 3.0)
        ));
    }

    #[test]
    fn sampling_rejects_a_sloped_pinch_only_inside_the_ray() {
        let mut grid = Grid::new(6, 4).unwrap();
        block(&mut grid, &[(2, 1), (3, 2)]);
        let pinch = Point2::new(3.0, 2.0);
        let a = Point2::new(0.0, 4.0);
        let b = Point2::new(6.0, 0.0);
        for (start, end) in [(a, b), (b, a)] {
            assert!(sampling_segment_is_legal(&grid, start, pinch));
            assert!(sampling_segment_is_legal(&grid, pinch, end));
            assert!(!sampling_segment_is_legal(&grid, start, end));
        }
    }

    #[test]
    fn boundary_edge_touch_is_legal() {
        let mut grid = Grid::new(5, 5).expect("grid");
        block(&mut grid, &[(2, 2)]);
        assert!(segment_is_legal(
            &grid,
            Point2::new(0.0, 2.0),
            Point2::new(4.0, 2.0)
        ));
    }

    #[test]
    fn kernel_and_sampling_reject_blocked_interior() {
        let mut grid = Grid::new(5, 5).expect("grid");
        block(&mut grid, &[(2, 2)]);
        let start = Point2::new(0.0, 0.0);
        let end = Point2::new(4.0, 4.0);
        assert!(!segment_is_legal(&grid, start, end));
        assert!(!sampling_segment_is_legal(&grid, start, end));
    }

    #[test]
    fn pinch_checks_skip_segment_endpoints() {
        let mut grid = Grid::new(3, 3).expect("grid");
        block(&mut grid, &[(0, 0), (1, 0)]);
        assert!(segment_is_legal(
            &grid,
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0)
        ));
    }

    #[test]
    fn boundary_following_is_independent_of_waypoint_insertion() {
        let mut grid = Grid::new(7, 5).expect("grid");
        block(&mut grid, &[(3, 1), (3, 2), (3, 3), (4, 2), (5, 2)]);
        let start = Point2::new(0.0, 2.0);
        let goal = Point2::new(6.0, 2.0);
        assert!(segment_is_legal(&grid, start, goal));
        assert!(segment_is_legal(&grid, start, Point2::new(4.0, 2.0)));
        assert!(segment_is_legal(
            &grid,
            Point2::new(4.0, 2.0),
            Point2::new(5.0, 2.0)
        ));
        assert!(segment_is_legal(&grid, Point2::new(5.0, 2.0), goal));
    }

    #[test]
    fn dda_traversal_terminates_on_all_vertex_pairs() {
        for height in 2usize..=3 {
            for width in 2usize..=3 {
                for sy in 0..=height {
                    for sx in 0..=width {
                        for gy in 0..=height {
                            for gx in 0..=width {
                                let start = Point2::new(sx as f64, sy as f64);
                                let end = Point2::new(gx as f64, gy as f64);
                                let mut cells = dda_traverse_cells(start, end);
                                let bound = sx.abs_diff(gx) + sy.abs_diff(gy) + 1;
                                assert_eq!(
                                    cells.by_ref().take(bound).last(),
                                    Some((gx as i32, gy as i32)),
                                    "DDA missed terminal cell for ({sx},{sy})->({gx},{gy})"
                                );
                                assert_eq!(cells.next(), None);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dda_reference_detects_early_blocked_crossing() {
        let mut grid = Grid::new(130, 1).expect("grid");
        block(&mut grid, &[(1, 0)]);
        let start = Point2::new(0.0, 0.0);
        let end = Point2::new(130.0, 1.0);
        assert!(!sampling_segment_is_legal(&grid, start, end));
        assert!(!segment_is_legal(&grid, start, end));
    }

    #[test]
    fn near_integer_endpoints_canonicalize_for_search() {
        let grid = Grid::new(4, 4).expect("grid");
        let start = canonicalize_grid_vertex(Point2::new(2.0000000001, 2.0)).expect("start");
        let goal = canonicalize_grid_vertex(Point2::new(3.0, 3.9999999999)).expect("goal");
        assert!(segment_is_legal(&grid, start, goal));
    }
}
#[cfg(test)]
mod approx_tests {
    use super::*;
    use condor_core::Point2;

    #[test]
    fn eight_and_nine_are_distinct() {
        assert!(!approximately_equal(8.0, 9.0));
        assert!(!approximately_equal(
            Point2::new(0.0, 8.0).y,
            Point2::new(0.0, 9.0).y
        ));
    }
}
