//! Interval-only geometry for row-interval Anya.

use std::cmp::Ordering;

use crate::{
    Grid,
    any_angle_geometry::{
        approximately_equal, canonicalize_grid_vertex, is_endpoint_valid, quadrant_occupancy,
        retain_as_corner, sampling_segment_is_legal, validate_sampling_path,
    },
    polygonal::Point2,
};

/// Whether an interval state projects a flat span or a root cone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntervalKind {
    Flat,
    Cone,
}

impl PartialOrd for IntervalKind {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for IntervalKind {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Flat, Self::Flat) | (Self::Cone, Self::Cone) => Ordering::Equal,
            (Self::Flat, Self::Cone) => Ordering::Less,
            (Self::Cone, Self::Flat) => Ordering::Greater,
        }
    }
}

/// Total order for `f64` keys; non-finite values sort after all finite keys.
#[must_use]
pub fn compare_f64_total(left: f64, right: f64) -> Ordering {
    match (left.is_finite(), right.is_finite()) {
        (false, false) => Ordering::Equal,
        (false, true) => Ordering::Greater,
        (true, false) => Ordering::Less,
        (true, true) => {
            if left < right {
                Ordering::Less
            } else if left > right {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }
    }
}

/// Admissible lower bound for an interval state.
#[must_use]
pub fn interval_state_key(
    root: Point2,
    root_g: f64,
    row: f64,
    left: f64,
    right: f64,
    goal: Point2,
) -> f64 {
    if !root_g.is_finite() {
        return f64::INFINITY;
    }
    let best_p = minimizing_point_on_interval(root, row, left, right, goal);
    root_g + root.distance_to(best_p) + best_p.distance_to(goal)
}

/// Best point on `[left,right]` at `row` for a final leg to `goal` after reaching `root`.
#[must_use]
pub fn best_interval_goal_candidate(
    root: Point2,
    root_g: f64,
    row: f64,
    left: f64,
    right: f64,
    goal: Point2,
) -> (Point2, f64) {
    let best_p = minimizing_point_on_interval(root, row, left, right, goal);
    let cost = root_g + root.distance_to(best_p) + best_p.distance_to(goal);
    (best_p, cost)
}

fn minimizing_point_on_interval(
    root: Point2,
    row: f64,
    left: f64,
    right: f64,
    goal: Point2,
) -> Point2 {
    let mut best = Point2::new(left, row);
    let mut best_cost = point_goal_cost(root, best, goal);

    let right_point = Point2::new(right, row);
    let right_cost = point_goal_cost(root, right_point, goal);
    if right_cost < best_cost {
        best = right_point;
        best_cost = right_cost;
    }

    if !approximately_equal(root.y, goal.y) {
        let t = (row - root.y) / (goal.y - root.y);
        if t.is_finite() && (0.0..=1.0).contains(&t) {
            let x = root.x + t * (goal.x - root.x);
            if x >= left - 1e-12 && x <= right + 1e-12 {
                let candidate = Point2::new(x.clamp(left, right), row);
                let cost = point_goal_cost(root, candidate, goal);
                if cost < best_cost {
                    best = candidate;
                }
            }
        }
    }

    best
}

fn point_goal_cost(root: Point2, point: Point2, goal: Point2) -> f64 {
    root.distance_to(point) + point.distance_to(goal)
}

/// Projects the visibility cone from `root` through `[left,right]` on `row` onto `target_row`.
///
/// When `root` lies on `row`, interval endpoint rays can be horizontal (degenerate for
/// vertical projection). Unconstrained sides use infinities and are clipped later against
/// open runs.
#[must_use]
pub fn project_cone_to_row(
    root: Point2,
    row: f64,
    left: f64,
    right: f64,
    target_row: f64,
) -> Option<(f64, f64)> {
    if approximately_equal(row, target_row) {
        return Some((left, right));
    }

    let x0 = cone_bound_at_row(root, row, left, target_row);
    let x1 = cone_bound_at_row(root, row, right, target_row);
    let lo = x0.min(x1);
    let hi = x0.max(x1);
    if hi + 1e-12 >= lo {
        Some((lo, hi))
    } else {
        None
    }
}

fn cone_bound_at_row(root: Point2, interval_row: f64, endpoint_x: f64, target_row: f64) -> f64 {
    if approximately_equal(interval_row, root.y) && approximately_equal(endpoint_x, root.x) {
        return root.x;
    }

    let endpoint = Point2::new(endpoint_x, interval_row);
    if let Some(x) = ray_intersect_row(root, endpoint, target_row) {
        return x;
    }

    // Endpoint shares the root row but differs in x: horizontal ray does not bound vertical reach.
    if approximately_equal(interval_row, root.y) {
        if target_row > root.y {
            if endpoint_x + 1e-12 < root.x {
                return f64::NEG_INFINITY;
            }
            if endpoint_x > root.x + 1e-12 {
                return f64::INFINITY;
            }
        } else if target_row < root.y {
            if endpoint_x + 1e-12 < root.x {
                return f64::INFINITY;
            }
            if endpoint_x > root.x + 1e-12 {
                return f64::NEG_INFINITY;
            }
        }
    }

    root.x
}

fn ray_intersect_row(origin: Point2, through: Point2, row_y: f64) -> Option<f64> {
    let dy = through.y - origin.y;
    if dy.abs() <= 1e-15 {
        return None;
    }
    let t = (row_y - origin.y) / dy;
    if t < -1e-12 {
        return None;
    }
    Some(origin.x + t * (through.x - origin.x))
}

#[must_use]
pub fn segment_legal(grid: &Grid, start: Point2, end: Point2) -> bool {
    sampling_segment_is_legal(grid, start, end)
}

#[must_use]
pub fn validate_path(grid: &Grid, points: &[Point2]) -> bool {
    validate_sampling_path(grid, points)
}

/// Whether pinch classification differs across integer vertices in `[left,right]` on `row`.
pub fn split_points_for_pinch_change(grid: &Grid, row: i32, left: i32, right: i32) -> Vec<i32> {
    let mut splits = Vec::new();
    if left >= right {
        return splits;
    }
    let mut prev = quadrant_occupancy(grid, left, row);
    for x in (left + 1)..=right {
        let next = quadrant_occupancy(grid, x, row);
        if next.has_forbidden_pinch_mask() != prev.has_forbidden_pinch_mask()
            || next.blocked_count() != prev.blocked_count()
        {
            splits.push(x);
        }
        prev = next;
    }
    splits
}

/// Canonicalize and validate request endpoints.
pub fn parse_request(
    grid: &Grid,
    start: Point2,
    goal: Point2,
) -> Result<(Point2, Point2), crate::AnyAngleSearchError> {
    let Some(start) = canonicalize_grid_vertex(start) else {
        return Err(crate::AnyAngleSearchError::InvalidStart { point: start });
    };
    let Some(goal) = canonicalize_grid_vertex(goal) else {
        return Err(crate::AnyAngleSearchError::InvalidGoal { point: goal });
    };
    if !is_endpoint_valid(grid, start) {
        return Err(crate::AnyAngleSearchError::InvalidStart { point: start });
    }
    if !is_endpoint_valid(grid, goal) {
        return Err(crate::AnyAngleSearchError::InvalidGoal { point: goal });
    }
    Ok((start, goal))
}

/// Whether a grid vertex can anchor a turning successor.
///
/// Retains every mixed-mask vertex (including pinch-adjacent corners). Legality
/// is enforced separately via segment checks.
#[must_use]
pub fn is_turn_candidate(grid: &Grid, vx: i32, vy: i32) -> bool {
    retain_as_corner(grid, vx, vy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polygonal::Point2;

    #[test]
    fn project_cone_from_root_on_row_reaches_adjacent_rows() {
        let root = Point2::new(0.0, 0.0);
        let projected = project_cone_to_row(root, 0.0, 0.0, 63.0, 1.0).expect("projection");
        assert!(projected.0 <= 0.0 + 1e-9);
        assert!(projected.1 >= 63.0 - 1e-9);
    }
}
