//! Shared 4-way Jump Point Search primitives for online JPS and JPS+.
//!
//! Not a public solver entrypoint. Classifies free cells (corridor / branch / elbow /
//! dead-end), steps along cardinal rays, and expands jump parents into cell paths for
//! [`super::jump_point_search`] and [`super::jps_plus`].
//!
//! A cell's neighbors determine its role independently of traversal costs. Online
//! JPS prices each ray during search, JPS+ during preprocessing. Reconstruction
//! expands the winning rays into cardinal steps without replacing their settled
//! cost with hop count.

use crate::{Grid, Path, Point};

/// Cardinal scan axis for 4-connected jump rays. The discriminant is the
/// direction's slot in a JPS+ jump table row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    /// All four scan axes in fixed Left/Right/Up/Down order.
    pub(crate) const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];
}

/// Free-space role of a walkable cell from its 4-connected neighbor mask.
///
/// Every kind except a straight corridor is a jump stop. Ray scans and the JPS+
/// builder test this inline. The enum labels stops for inspection and tells JPS+
/// whether a goal can lie between two stops. Geometry-only: ignores `traversal_cost`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointKind {
    /// Exactly two opposite open neighbors (horizontal or vertical corridor).
    StraightCorridor,
    /// Three or four open neighbors (true branching junction).
    Branch,
    /// Exactly two adjacent open neighbors (forced turn).
    ElbowTurn,
    /// Zero or one open neighbor (cul-de-sac or isolated cell).
    DeadEnd,
}

/// Next point and its entry cost, or `None` at a wall or boundary.
pub(crate) fn step(grid: &Grid, point: Point, direction: Direction) -> Option<(Point, usize)> {
    // A step past zero wraps out of bounds, which traversal_cost rejects.
    let next = match direction {
        Direction::Left => Point::new(point.x.wrapping_sub(1), point.y),
        Direction::Right => Point::new(point.x + 1, point.y),
        Direction::Up => Point::new(point.x, point.y.wrapping_sub(1)),
        Direction::Down => Point::new(point.x, point.y + 1),
    };
    Some((next, grid.traversal_cost(next)?))
}

/// Classifies a free cell as corridor, branch, elbow, or dead-end from its neighbor mask.
pub(crate) fn classify_point_kind(grid: &Grid, point: Point) -> PointKind {
    let neighbors = walkable_neighbor_mask(grid, point);
    let degree = neighbors.iter().filter(|walkable| **walkable).count();

    if degree != 2 {
        return if degree <= 1 {
            PointKind::DeadEnd
        } else {
            PointKind::Branch
        };
    }

    if neighbors[0] && neighbors[1] || neighbors[2] && neighbors[3] {
        PointKind::StraightCorridor
    } else {
        PointKind::ElbowTurn
    }
}

/// Walkability of the four cardinal neighbors as `[Left, Right, Up, Down]`.
pub(crate) fn walkable_neighbor_mask(grid: &Grid, point: Point) -> [bool; 4] {
    [
        point.x > 0 && grid.is_walkable(Point::new(point.x - 1, point.y)),
        point.x + 1 < grid.width() && grid.is_walkable(Point::new(point.x + 1, point.y)),
        point.y > 0 && grid.is_walkable(Point::new(point.x, point.y - 1)),
        point.y + 1 < grid.height() && grid.is_walkable(Point::new(point.x, point.y + 1)),
    ]
}

/// Manhattan hop distance on the integer cell lattice (heuristic / segment length).
pub(crate) fn manhattan_distance(from: Point, to: Point) -> usize {
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

/// Writes an axis-aligned path in order, using the settled cost rather than the hop count.
pub(super) fn straight_path(start: Point, goal: Point, cost: usize) -> Path {
    let row = |x| Point::new(x, start.y);
    let column = |y| Point::new(start.x, y);
    let steps = if start.x < goal.x {
        (start.x..goal.x + 1).map(row).collect()
    } else if start.x > goal.x {
        (goal.x..start.x + 1).rev().map(row).collect()
    } else if start.y < goal.y {
        (start.y..goal.y + 1).map(column).collect()
    } else {
        (goal.y..start.y + 1).rev().map(column).collect()
    };
    Path::from_steps_with_cost(steps, cost).expect("path contains at least one point")
}

/// Expands jump-parent indices into a dense cell path with the settled `goal_cost`.
pub(crate) fn reconstruct_jump_path(
    grid: &Grid,
    parents: &[usize],
    start_index: usize,
    goal_index: usize,
    goal_cost: usize,
) -> Path {
    reconstruct_jump_path_by(
        grid,
        |index| parents[index],
        start_index,
        goal_index,
        goal_cost,
    )
}

/// Like `reconstruct_jump_path`, for packed state tables with no separate parent slice.
pub(crate) fn reconstruct_jump_path_by(
    grid: &Grid,
    mut parent_of: impl FnMut(usize) -> usize,
    start_index: usize,
    goal_index: usize,
    goal_cost: usize,
) -> Path {
    let start = grid.point_from_index(start_index);
    let mut current = grid.point_from_index(goal_index);
    if parent_of(goal_index) == start_index {
        return straight_path(start, current, goal_cost);
    }
    let mut steps = Vec::with_capacity(manhattan_distance(start, current) + 1);
    steps.push(current);
    let mut current_index = goal_index;

    while current_index != start_index {
        let parent_index = parent_of(current_index);
        let parent = grid.point_from_index(parent_index);
        // Expand each ray in reverse, excluding the stop already in the path.
        let row = |x| Point::new(x, current.y);
        let column = |y| Point::new(current.x, y);
        if current.x < parent.x {
            steps.extend((current.x + 1..parent.x + 1).map(row));
        } else if current.x > parent.x {
            steps.extend((parent.x..current.x).rev().map(row));
        } else if current.y < parent.y {
            steps.extend((current.y + 1..parent.y + 1).map(column));
        } else {
            steps.extend((parent.y..current.y).rev().map(column));
        }
        current_index = parent_index;
        current = parent;
    }

    steps.reverse();
    Path::from_steps_with_cost(steps, goal_cost).expect("path contains at least one point")
}
