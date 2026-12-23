//! Grid-vertex legality for any-angle search and visibility graphs.
//!
//! `segment_is_legal` defines visibility for the exact oracle and prepared
//! graph. `ShadowcastGrid` computes the same relation for whole vertex columns.
//! [`crate::has_line_of_sight`] and the Theta* solvers use an independent
//! cell-by-cell DDA traversal. All of them allow travel along grid lines and
//! reject diagonal pinches inside a segment, not at its ends.

use crate::{
    Grid, Point,
    any_angle::{AnyAnglePath, AnyAnglePathBuildError},
    grid::Cell,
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
    /// Two adjacent blocked quadrants: a flat wall runs through the vertex.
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

/// Length of [`extract_boundary_edges`] without building the list. Zero means
/// that no cell is blocked, so callers may treat every vertex pair as visible.
#[must_use]
pub(crate) fn count_boundary_edges(grid: &Grid) -> usize {
    let width = grid.width();
    let height = grid.height();
    let cells = grid.cells();
    let mut count = 0usize;
    for cy in 0..height {
        let row = cy * width;
        for cx in 0..width {
            if cells[row + cx] != Cell::Blocked {
                continue;
            }
            if cx == 0 || cells[row + cx - 1] == Cell::Open {
                count += 1;
            }
            if cx + 1 == width || cells[row + cx + 1] == Cell::Open {
                count += 1;
            }
            if cy == 0 || cells[row - width + cx] == Cell::Open {
                count += 1;
            }
            if cy + 1 == height || cells[row + width + cx] == Cell::Open {
                count += 1;
            }
        }
    }
    count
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

/// [`segment_is_legal`] for endpoints that are already canonical, in-bounds
/// vertices. Shadowcasting must agree with this predicate on every pair.
pub(crate) fn vertex_segment_is_legal(grid: &Grid, start: Point2, end: Point2) -> bool {
    // Grid lines follow cell boundaries and never cross a diagonal pinch.
    if start.x == end.x || start.y == end.y {
        return true;
    }

    let (top, bottom) = if start.y < end.y {
        (start, end)
    } else {
        (end, start)
    };
    let width = grid.width();
    let cells = grid.cells();
    // No `i32` coordinate can saturate here, so cells are indexed directly.
    if grid.cell_count() <= i32::MAX as usize {
        for (cy, columns, vertex) in crossed_rows(top, bottom) {
            if let Some(vx) = vertex {
                let row_above = (cy as usize - 1) * width;
                let row_below = cy as usize * width;
                let vx_u = vx as usize;
                let nw = cells[row_above + vx_u - 1] == Cell::Blocked;
                let ne = cells[row_above + vx_u] == Cell::Blocked;
                let sw = cells[row_below + vx_u - 1] == Cell::Blocked;
                let se = cells[row_below + vx_u] == Cell::Blocked;
                if (nw && se) || (ne && sw) {
                    return false;
                }
            }
            let row_base = cy as usize * width;
            for cx in columns {
                if cells[row_base + cx as usize] == Cell::Blocked {
                    return false;
                }
            }
        }
        return true;
    }

    // Every enumerated cell has a positive crossing. Integer endpoints put its
    // duration at least 1 / |dx * dy| >= 1 / cell_count. Clipping trims EPS at
    // both ends, requires another EPS inside, and needs margin for rounding.
    // Only grids too large for that margin need the clipping test.
    let skip_clip = grid.cell_count() as u64 <= (0.25 / CLIP_EPS) as u64;
    for (cy, columns, vertex) in crossed_rows(top, bottom) {
        if let Some(vx) = vertex
            && quadrant_occupancy(grid, vx, cy).has_forbidden_pinch_mask()
        {
            return false;
        }
        for cx in columns {
            if cell_is_blocked(grid, cx, cy)
                && (skip_clip || segment_intersects_open_cell_interior(start, end, cx, cy))
            {
                return false;
            }
        }
    }
    true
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
    let sx = if dx > 0 { 1i32 } else { -1i32 };
    let width = grid.width();
    let step_x = if dx > 0 { 1usize } else { usize::MAX };
    let step_y = if dy > 0 { width } else { width.wrapping_neg() };
    // Begin inside the first crossed cell, skipping any time-zero step.
    let mut x = start.x as i32 - i32::from(dx < 0);
    let y = start.y as i32 - i32::from(dy < 0);
    let last_x = end.x as i32 - i32::from(dx > 0);
    let (dx, dy) = (dx.abs(), dy.abs());
    let cells = grid.cells();
    let mut idx = (y as usize) * width + (x as usize);
    // Compare boundary times scaled by dx * dy. A tie is a vertex,
    // and the only tie in the last column is the endpoint itself.
    let mut error = dy - dx;
    while cells[idx] == Cell::Open {
        if error < 0 {
            x += sx;
            idx = idx.wrapping_add(step_x);
            error += dy;
        } else if error > 0 {
            idx = idx.wrapping_add(step_y);
            error -= dx;
        } else {
            if x == last_x {
                return true;
            }
            // Only the two side cells can pinch an otherwise open ray.
            if cells[idx.wrapping_add(step_x)] == Cell::Blocked
                && cells[idx.wrapping_add(step_y)] == Cell::Blocked
            {
                return false;
            }
            x += sx;
            idx = idx.wrapping_add(step_x).wrapping_add(step_y);
            error = dy - dx;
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
    // A row exits where the next enters. Advance quotient and remainder directly
    // so each row step avoids integer division while matching exact floor/ceil.
    let dy = bottom.y as i64 - top.y as i64;
    let dx = bottom.x as i64 - top.x as i64;
    let step_q = dx.div_euclid(dy);
    let step_r = dx.rem_euclid(dy);
    let mut quot = top.x as i64;
    let mut rem = 0i64;
    let mut floor = top.x as i32;
    let mut ceil = floor;
    (top.y as i32..bottom.y as i32).map(move |cy| {
        let vertex = (cy != top.y as i32 && floor == ceil).then_some(floor);
        quot += step_q;
        rem += step_r;
        if rem >= dy {
            quot += 1;
            rem -= dy;
        }
        let next_floor = quot.min(i32::MAX as i64) as i32;
        let next_ceil = next_floor.saturating_add(i32::from(rem != 0));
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

/// One grid column packed into a `u64` or `u128`. Bit `y` stands for the cell
/// or vertex in row `y`.
pub(crate) trait BitWord:
    Copy
    + Eq
    + std::ops::BitAnd<Output = Self>
    + std::ops::BitOr<Output = Self>
    + std::ops::BitOrAssign
    + std::ops::BitAndAssign
    + std::ops::BitXor<Output = Self>
    + std::ops::Not<Output = Self>
    + std::ops::Shl<usize, Output = Self>
    + std::ops::Shr<usize, Output = Self>
{
    const BITS: usize;
    const ZERO: Self;
    const ONE: Self;

    fn trailing_zeros(self) -> usize;
    fn trailing_ones(self) -> usize;
    fn count_ones(self) -> usize;
    fn clear_lowest_bit(self) -> Self;
    fn reverse_bits(self) -> Self;
    fn low_mask(count: usize) -> Self;
    fn for_each_bit(self, f: impl FnMut(usize));

    /// Bits `lo..=hi`. Requires `lo <= hi < BITS`.
    #[inline(always)]
    fn range_mask(lo: usize, hi: usize) -> Self {
        Self::low_mask(hi - lo + 1) << lo
    }
}

impl BitWord for u64 {
    const BITS: usize = 64;
    const ZERO: Self = 0;
    const ONE: Self = 1;

    #[inline(always)]
    fn trailing_zeros(self) -> usize {
        u64::trailing_zeros(self) as usize
    }

    #[inline(always)]
    fn trailing_ones(self) -> usize {
        u64::trailing_ones(self) as usize
    }

    #[inline(always)]
    fn count_ones(self) -> usize {
        u64::count_ones(self) as usize
    }

    #[inline(always)]
    fn clear_lowest_bit(self) -> Self {
        self & (self - 1)
    }

    #[inline(always)]
    fn reverse_bits(self) -> Self {
        u64::reverse_bits(self)
    }

    #[inline(always)]
    fn low_mask(count: usize) -> Self {
        if count >= 64 {
            u64::MAX
        } else {
            (1u64 << count) - 1
        }
    }

    #[inline(always)]
    fn for_each_bit(mut self, mut f: impl FnMut(usize)) {
        while self != 0 {
            let bit = u64::trailing_zeros(self) as usize;
            self &= self - 1;
            f(bit);
        }
    }
}

impl BitWord for u128 {
    const BITS: usize = 128;
    const ZERO: Self = 0;
    const ONE: Self = 1;

    #[inline(always)]
    fn trailing_zeros(self) -> usize {
        u128::trailing_zeros(self) as usize
    }

    #[inline(always)]
    fn trailing_ones(self) -> usize {
        u128::trailing_ones(self) as usize
    }

    #[inline(always)]
    fn count_ones(self) -> usize {
        u128::count_ones(self) as usize
    }

    #[inline(always)]
    fn clear_lowest_bit(self) -> Self {
        self & (self - 1)
    }

    #[inline(always)]
    fn reverse_bits(self) -> Self {
        u128::reverse_bits(self)
    }

    #[inline(always)]
    fn low_mask(count: usize) -> Self {
        if count >= 128 {
            u128::MAX
        } else {
            (1u128 << count) - 1
        }
    }

    #[inline(always)]
    fn for_each_bit(self, mut f: impl FnMut(usize)) {
        let mut lo = self as u64;
        while lo != 0 {
            let bit = lo.trailing_zeros() as usize;
            lo &= lo - 1;
            f(bit);
        }
        let mut hi = (self >> 64) as u64;
        while hi != 0 {
            let bit = 64 + hi.trailing_zeros() as usize;
            hi &= hi - 1;
            f(bit);
        }
    }
}

/// Slopes `dy / dx` still visible from the origin vertex, as exact fractions.
///
/// `dx` is the next vertex column to scan. `lo_incl` and `hi_incl` tell whether
/// the ray exactly on that bound is visible: it may graze an obstacle corner
/// but not pass a diagonal pinch.
#[derive(Clone, Copy)]
pub(crate) struct ShadowCone {
    dx: u32,
    lo_n: u32,
    lo_d: u32,
    hi_n: u32,
    hi_d: u32, // 0 represents +infinity
    lo_incl: bool,
    hi_incl: bool,
}

/// A zero denominator is +infinity. [`ShadowcastGrid::new`] limits the grid so
/// that these products and those in the scan fit in `u32`.
#[inline(always)]
fn cmp_frac(an: u32, ad: u32, bn: u32, bd: u32) -> std::cmp::Ordering {
    if ad == 0 {
        if bd == 0 {
            std::cmp::Ordering::Equal
        } else {
            std::cmp::Ordering::Greater
        }
    } else if bd == 0 {
        std::cmp::Ordering::Less
    } else {
        (an * bd).cmp(&(bn * ad))
    }
}

/// First vertex row inside the lower bound. Row 0 is the grid line through the
/// origin, which [`ShadowcastColumns::fill_visibility_row`] marks itself.
#[inline(always)]
fn compute_dy_min(lo_n: u32, lo_d: u32, lo_incl: bool, dx_u: u32) -> usize {
    if lo_n == 0 {
        return 1;
    }
    let prod = lo_n * dx_u;
    let q = (prod / lo_d) as usize;
    let rem = prod % lo_d;
    let v = if lo_incl {
        if rem == 0 { q } else { q + 1 }
    } else {
        q + 1
    };
    v.max(1)
}

/// Exact integer-slope shadowcast for one strict quadrant (`dx >= 1, dy >= 1`).
///
/// `blocked_cols[cx]` shifted right by `y_shift` has bit `r` (`0 <= r < max_dy`)
/// set iff the cell at local coordinates `(cx, r)` is blocked. Calls
/// `emit(dx, dy_lo, dy_hi)` for inclusive ranges of visible vertices. Columns
/// arrive out of order and a column can have several ranges. The result matches
/// [`vertex_segment_is_legal`], including diagonal pinches.
#[inline]
fn shadowcast_quadrant<W: BitWord>(
    blocked_cols: &[W],
    y_shift: usize,
    max_dx: usize,
    max_dy: usize,
    stack: &mut Vec<ShadowCone>,
    mut emit: impl FnMut(usize, usize, usize),
) {
    if max_dx == 0 || max_dy == 0 {
        return;
    }
    if ((blocked_cols[0] >> y_shift) & W::ONE) != W::ZERO {
        return;
    }
    stack.clear();
    stack.push(ShadowCone {
        dx: 1,
        lo_n: 0,
        lo_d: 1,
        hi_n: 1,
        hi_d: 0,
        lo_incl: false,
        hi_incl: false,
    });

    let max_dx_u = max_dx as u32;
    while let Some(mut cone) = stack.pop() {
        while cone.dx <= max_dx_u {
            let dx_u = cone.dx;
            let dx = dx_u as usize;
            let cx_u = dx_u - 1;
            let cx = cx_u as usize;

            let r_min = if cx_u == 0 || cone.lo_n == 0 {
                0usize
            } else {
                let prod = cone.lo_n * cx_u;
                let q = (prod / cone.lo_d) as usize;
                // The bounding ray passes through vertex `(cx, q)`. It misses
                // cell `q - 1`, but that cell can pinch it at the vertex.
                if cone.lo_incl && prod % cone.lo_d == 0 && q > 0 {
                    q - 1
                } else {
                    q
                }
            };
            if r_min >= max_dy {
                break;
            }
            // Last cell row the cone enters and last vertex row it reaches.
            let (r_max, hi_dy_max) = if let Some(q_u32) = (cone.hi_n * dx_u).checked_div(cone.hi_d)
            {
                let q = q_u32 as usize;
                let rem = (cone.hi_n * dx_u) % cone.hi_d;
                let ceil_m1 = if rem == 0 {
                    if q == 0 {
                        break;
                    }
                    q - 1
                } else {
                    q
                };
                let dy_max = if cone.hi_incl {
                    q
                } else if rem == 0 {
                    q.saturating_sub(1)
                } else {
                    q
                };
                (ceil_m1.min(max_dy - 1), dy_max.min(max_dy))
            } else {
                (max_dy - 1, max_dy)
            };
            if r_min > r_max {
                break;
            }

            let col_mask = blocked_cols[cx] >> y_shift;
            let hits = col_mask & W::range_mask(r_min, r_max);

            if hits == W::ZERO {
                let dy_min = compute_dy_min(cone.lo_n, cone.lo_d, cone.lo_incl, dx_u);
                if dy_min <= hi_dy_max {
                    emit(dx, dy_min, hi_dy_max);
                }
                cone.dx = dx_u + 1;
                continue;
            }

            let prev_col = if cx > 0 {
                blocked_cols[cx - 1] >> y_shift
            } else {
                W::ZERO
            };
            let mut rem_hits = hits;
            let mut cur_lo_n = cone.lo_n;
            let mut cur_lo_d = cone.lo_d;
            let mut cur_lo_incl = cone.lo_incl;
            let mut cur_alive = true;

            // Each blocked run `r0..=r1` splits the cone. Slopes up to corner
            // `(dx, r0)` become a new cone, whose next column checks that corner
            // for a pinch. The scan keeps the slopes from corner `(cx, r1 + 1)` on.
            while rem_hits != W::ZERO && cur_alive {
                let r0 = rem_hits.trailing_zeros();
                let run_len = (col_mask >> r0).trailing_ones();
                let r1 = (r0 + run_len - 1).min(max_dy - 1);
                if r1 + 1 >= W::BITS {
                    rem_hits = W::ZERO;
                } else {
                    rem_hits &= !W::low_mask(r1 + 1);
                }

                let b_lo_n = r0 as u32;
                let b_lo_d = dx_u;
                let cmp_lo = cmp_frac(cur_lo_n, cur_lo_d, b_lo_n, b_lo_d);
                if cmp_lo == std::cmp::Ordering::Less
                    || (cmp_lo == std::cmp::Ordering::Equal && cur_lo_incl)
                {
                    let (sub_hi_n, sub_hi_d, sub_hi_incl, dy_max) =
                        match cmp_frac(b_lo_n, b_lo_d, cone.hi_n, cone.hi_d) {
                            std::cmp::Ordering::Less => (b_lo_n, b_lo_d, true, r0.min(max_dy)),
                            std::cmp::Ordering::Equal => (b_lo_n, b_lo_d, cone.hi_incl, hi_dy_max),
                            std::cmp::Ordering::Greater => {
                                (cone.hi_n, cone.hi_d, cone.hi_incl, hi_dy_max)
                            }
                        };
                    let dy_min = compute_dy_min(cur_lo_n, cur_lo_d, cur_lo_incl, dx_u);
                    if dy_min <= dy_max {
                        emit(dx, dy_min, dy_max);
                    }
                    if dx_u < max_dx_u {
                        stack.push(ShadowCone {
                            dx: dx_u + 1,
                            lo_n: cur_lo_n,
                            lo_d: cur_lo_d,
                            hi_n: sub_hi_n,
                            hi_d: sub_hi_d,
                            lo_incl: cur_lo_incl,
                            hi_incl: sub_hi_incl,
                        });
                    }
                }

                if cx_u == 0 {
                    // The run touches the vertical axis, so no steeper ray passes.
                    cur_alive = false;
                } else {
                    let b_hi_n = (r1 + 1) as u32;
                    let b_hi_d = cx_u;
                    // A ray may graze this corner unless the cell diagonally
                    // opposite is blocked too.
                    let pinched_top =
                        (r1 + 1) < max_dy && ((prev_col >> (r1 + 1)) & W::ONE) != W::ZERO;
                    let new_incl = !pinched_top;
                    match cmp_frac(b_hi_n, b_hi_d, cur_lo_n, cur_lo_d) {
                        std::cmp::Ordering::Greater => {
                            cur_lo_n = b_hi_n;
                            cur_lo_d = b_hi_d;
                            cur_lo_incl = new_incl;
                        }
                        std::cmp::Ordering::Equal => {
                            cur_lo_incl = cur_lo_incl && new_incl;
                        }
                        std::cmp::Ordering::Less => {}
                    }
                    match cmp_frac(cur_lo_n, cur_lo_d, cone.hi_n, cone.hi_d) {
                        std::cmp::Ordering::Greater => cur_alive = false,
                        std::cmp::Ordering::Equal if !(cur_lo_incl && cone.hi_incl) => {
                            cur_alive = false;
                        }
                        _ => {}
                    }
                }
            }

            if cur_alive {
                let dy_min = compute_dy_min(cur_lo_n, cur_lo_d, cur_lo_incl, dx_u);
                if dy_min <= hi_dy_max {
                    emit(dx, dy_min, hi_dy_max);
                }
                cone.lo_n = cur_lo_n;
                cone.lo_d = cur_lo_d;
                cone.lo_incl = cur_lo_incl;
                cone.dx = dx_u + 1;
            } else {
                break;
            }
        }
    }
}

/// Returns a 4-bit occupancy mask `(nw | (ne << 1) | (sw << 2) | (se << 3))`
/// for grid vertex `(x, y)` from column-packed `blocked_fwd` using
/// out-of-bounds-as-open semantics.
#[inline(always)]
pub(crate) fn quadrant_mask_from_cols<W: BitWord>(
    blocked_fwd: &[W],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> u8 {
    let mut m = 0u8;
    if x > 0 {
        let left = blocked_fwd[x - 1];
        if y > 0 && ((left >> (y - 1)) & W::ONE) != W::ZERO {
            m |= 1; // NW
        }
        if y < height && ((left >> y) & W::ONE) != W::ZERO {
            m |= 4; // SW
        }
    }
    if x < width {
        let right = blocked_fwd[x];
        if y > 0 && ((right >> (y - 1)) & W::ONE) != W::ZERO {
            m |= 2; // NE
        }
        if y < height && ((right >> y) & W::ONE) != W::ZERO {
            m |= 8; // SE
        }
    }
    m
}

/// Blocked cells packed by column, with mirrored copies so that one quadrant
/// scan serves all four directions.
///
/// The `yrev` copies map cell row `y` to `height - 1 - y`. A vertex lies on a
/// row boundary and maps to `height - y`. The `xrev` copies mirror columns the
/// same way.
pub(crate) struct ShadowcastColumns<W: BitWord> {
    width: usize,
    height: usize,
    all_y_mask: W,
    blocked_fwd: Vec<W>,
    blocked_yrev: Vec<W>,
    blocked_xrev: Vec<W>,
    blocked_xyrev: Vec<W>,
}

impl<W: BitWord> ShadowcastColumns<W> {
    fn from_grid(grid: &Grid) -> Self {
        let width = grid.width();
        let height = grid.height();
        let cells = grid.cells();
        let mut blocked_fwd = vec![W::ZERO; width];
        for (y, row) in cells.chunks_exact(width).enumerate() {
            let bit = W::ONE << y;
            for (x, &cell) in row.iter().enumerate() {
                if cell == Cell::Blocked {
                    blocked_fwd[x] |= bit;
                }
            }
        }
        let rev_shift = W::BITS - height;
        let blocked_yrev: Vec<W> = blocked_fwd
            .iter()
            .map(|&col| col.reverse_bits() >> rev_shift)
            .collect();
        let mut blocked_xrev = blocked_fwd.clone();
        blocked_xrev.reverse();
        let mut blocked_xyrev = blocked_yrev.clone();
        blocked_xyrev.reverse();
        Self {
            width,
            height,
            all_y_mask: W::low_mask(height + 1),
            blocked_fwd,
            blocked_yrev,
            blocked_xrev,
            blocked_xyrev,
        }
    }

    #[inline(always)]
    pub(crate) fn all_y_mask(&self) -> W {
        self.all_y_mask
    }

    #[inline]
    pub(crate) fn blocked_fwd(&self) -> &[W] {
        &self.blocked_fwd
    }

    /// Vertices that touch a blocked cell, one mask per vertex column. The grid
    /// exterior does not count as blocked. A shortest path never needs to turn
    /// at any other vertex.
    pub(crate) fn non_open_cols(&self) -> Vec<W> {
        let mut out = vec![W::ZERO; self.width + 1];
        for (x, slot) in out.iter_mut().enumerate() {
            let left = if x > 0 {
                self.blocked_fwd[x - 1]
            } else {
                W::ZERO
            };
            let right = if x < self.width {
                self.blocked_fwd[x]
            } else {
                W::ZERO
            };
            let adj = left | right;
            *slot = (adj | (adj << 1)) & self.all_y_mask;
        }
        out
    }

    /// Overwrites `row[bx_lo..=bx_hi]` with the vertices visible from `(ux, uy)`,
    /// excluding itself.
    ///
    /// A clear bit more than `max_dy_reach` rows away can mean "not tested"
    /// instead of "hidden". Columns outside the range keep whatever an earlier
    /// call wrote, so callers must not read them.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub(crate) fn fill_visibility_row(
        &self,
        ux: usize,
        uy: usize,
        bx_lo: usize,
        bx_hi: usize,
        max_dy_reach: usize,
        stack: &mut Vec<ShadowCone>,
        row: &mut [W],
    ) {
        // Segments along the vertex's own row and column are always legal.
        let y_bit = W::ONE << uy;
        for slot in &mut row[bx_lo..=bx_hi] {
            *slot = y_bit;
        }
        if bx_lo <= ux && ux <= bx_hi {
            row[ux] = self.all_y_mask ^ y_bit;
        }

        let max_dx_right = bx_hi.saturating_sub(ux);
        let max_dx_left = ux.saturating_sub(bx_lo);
        let max_dy_down = (self.height - uy).min(max_dy_reach);
        let max_dy_up = uy.min(max_dy_reach);

        if max_dx_right > 0 {
            if max_dy_down > 0 {
                shadowcast_quadrant(
                    &self.blocked_fwd[ux..],
                    uy,
                    max_dx_right,
                    max_dy_down,
                    stack,
                    |dx, dy0, dy1| {
                        let bx = ux + dx;
                        if bx >= bx_lo {
                            row[bx] |= W::range_mask(uy + dy0, uy + dy1);
                        }
                    },
                );
            }
            if max_dy_up > 0 {
                shadowcast_quadrant(
                    &self.blocked_yrev[ux..],
                    self.height - uy,
                    max_dx_right,
                    max_dy_up,
                    stack,
                    |dx, dy0, dy1| {
                        let bx = ux + dx;
                        if bx >= bx_lo {
                            row[bx] |= W::range_mask(uy - dy1, uy - dy0);
                        }
                    },
                );
            }
        }

        if max_dx_left > 0 {
            let xrev_start = self.width - ux;
            if max_dy_down > 0 {
                shadowcast_quadrant(
                    &self.blocked_xrev[xrev_start..],
                    uy,
                    max_dx_left,
                    max_dy_down,
                    stack,
                    |dx, dy0, dy1| {
                        let bx = ux - dx;
                        if bx <= bx_hi {
                            row[bx] |= W::range_mask(uy + dy0, uy + dy1);
                        }
                    },
                );
            }
            if max_dy_up > 0 {
                shadowcast_quadrant(
                    &self.blocked_xyrev[xrev_start..],
                    self.height - uy,
                    max_dx_left,
                    max_dy_up,
                    stack,
                    |dx, dy0, dy1| {
                        let bx = ux - dx;
                        if bx <= bx_hi {
                            row[bx] |= W::range_mask(uy - dy1, uy - dy0);
                        }
                    },
                );
            }
        }
    }
}

/// Exact visibility from any vertex of a grid whose vertex columns fit in one
/// word. A column has `height + 1` vertices, so `u64` serves `height < 64` and
/// `u128` serves `height < 128`.
pub(crate) enum ShadowcastGrid {
    U64(ShadowcastColumns<u64>),
    U128(ShadowcastColumns<u128>),
}

impl ShadowcastGrid {
    /// Returns `None` for grids that are too tall or too wide. Callers then test
    /// single segments with [`vertex_segment_is_legal`].
    pub(crate) fn new(grid: &Grid) -> Option<Self> {
        let width = grid.width();
        let height = grid.height();
        // Slope products multiply a row (at most 127) by a column. This cap
        // keeps them inside `u32`.
        if width > 1_000_000 {
            return None;
        }
        if height < u64::BITS as usize {
            Some(Self::U64(ShadowcastColumns::from_grid(grid)))
        } else if height < u128::BITS as usize {
            Some(Self::U128(ShadowcastColumns::from_grid(grid)))
        } else {
            None
        }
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
