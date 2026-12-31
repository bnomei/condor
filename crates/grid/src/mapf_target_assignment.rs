//! Assignment and scheduling for interchangeable goals. Rectangular matching
//! minimizes total hop distance. [`BayDelays`] uses that minimum as a movement
//! constraint when scheduling bays with deadlines.

use std::collections::VecDeque;

use crate::{grid::Grid, point::Point};

mod bay_delays;
pub use bay_delays::{BayDelayError, BayDelays, BayRescue};

/// Failure to compute a complete distinct-goal assignment.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TargetAssignmentError {
    /// A start or goal cell is out of bounds or not walkable.
    #[error("invalid endpoint at {point:?}")]
    InvalidEndpoint { point: Point },
    /// Fewer goals than agents: a complete assignment cannot exist.
    #[error("only {goals} goals for {agents} agents")]
    NotEnoughGoals { agents: usize, goals: usize },
    /// Dense storage exceeds the supported size or the result cannot fit in `usize`.
    #[error("assignment exceeds the supported size")]
    Limit,
    /// No complete assignment exists under reachability.
    #[error("no complete matching of reachable goals")]
    Infeasible,
}

/// A minimum-distance pairing of all starts with distinct goal indices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetAssignment {
    /// `goal_of[agent]` is the index into the input goal slice.
    pub goal_of: Vec<usize>,
    /// Sum of the individual shortest hop distances, excluding waits.
    pub total_distance: usize,
}

/// Matches starts to interchangeable goals by total cardinal hops, ignoring terrain costs.
///
/// The minimum is a lower bound on total movement, not a conflict-free plan.
/// The matching does not account for waits, deadlines or makespan. Ties need
/// not preserve the input order or favor a pairing that can be scheduled.
#[derive(Debug, Default, Clone, Copy)]
pub struct MapfTargetAssignment;

impl MapfTargetAssignment {
    /// Stable algorithm identifier for logs.
    pub const NAME: &str = "mapf-kuhn-munkres-assignment";

    /// Maximum entries in either the grid or the dense start × goal matrix.
    pub const MAX_ENTRIES: usize = 1 << 24;

    /// Assigns each start a distinct goal minimizing total hop distance.
    ///
    /// Starts and goals may repeat. Two entries for the same goal cell can
    /// both be assigned, even though two agents cannot hold that cell together.
    /// Surplus goals go unused. No starts gives an empty assignment after
    /// endpoint validation. With `n` starts and `m` goals this runs one BFS
    /// per start and an O(n²m) Hungarian search.
    ///
    /// # Errors
    ///
    /// Returns [`TargetAssignmentError::NotEnoughGoals`] before checking any
    /// endpoint, then [`TargetAssignmentError::InvalidEndpoint`] for the first
    /// unusable start or goal (starts first). For nonempty starts, returns
    /// [`TargetAssignmentError::Limit`] if either the cell count (including
    /// walls) or `n * m` exceeds [`Self::MAX_ENTRIES`]. A missing complete
    /// matching gives [`TargetAssignmentError::Infeasible`]; a minimum total
    /// too large for `usize` gives [`TargetAssignmentError::Limit`].
    pub fn assign(
        &self,
        grid: &Grid,
        starts: &[Point],
        goals: &[Point],
    ) -> Result<TargetAssignment, TargetAssignmentError> {
        self.assign_with_dual(grid, starts, goals)
            .map(|(assignment, _)| assignment)
    }

    // Bay preparation also needs the one-based column potentials. Keep them
    // separate so ordinary assignments retain only their chosen goal indices.
    fn assign_with_dual(
        &self,
        grid: &Grid,
        starts: &[Point],
        goals: &[Point],
    ) -> Result<(TargetAssignment, Vec<i64>), TargetAssignmentError> {
        if starts.len() > goals.len() {
            return Err(TargetAssignmentError::NotEnoughGoals {
                agents: starts.len(),
                goals: goals.len(),
            });
        }
        for &point in starts.iter().chain(goals) {
            if !grid.is_walkable(point) {
                return Err(TargetAssignmentError::InvalidEndpoint { point });
            }
        }
        if starts.is_empty() {
            let assignment = TargetAssignment {
                goal_of: Vec::new(),
                total_distance: 0,
            };
            return Ok((assignment, Vec::new()));
        }

        // Flat cost[agent * goals + goal] in hop distance; unreachable pairs stay FORBIDDEN.
        let rows = starts.len();
        let columns = goals.len();
        let cell_count = grid.cell_count();
        // Cap the u64 matrix at 128 MiB. With rows <= columns this also
        // bounds rows by 4096, so stamps and even the last BFS increment
        // fit u32. All buffers (including the frontier and 1-based columns)
        // fit isize bytes even on 32-bit targets.
        let pairs = rows
            .checked_mul(columns)
            .filter(|&n| n <= Self::MAX_ENTRIES && cell_count <= Self::MAX_ENTRIES)
            .ok_or(TargetAssignmentError::Limit)?;
        let mut goal_indices = Vec::with_capacity(columns);
        let mut is_goal_cell = vec![false; cell_count];
        let mut unique_goals = 0usize;
        for &goal in goals {
            let idx = grid
                .index_of(goal)
                .expect("walkable goals are inside the grid");
            goal_indices.push(idx);
            if !is_goal_cell[idx] {
                is_goal_cell[idx] = true;
                unique_goals += 1;
            }
        }

        // Distances are final when stamped for the current start. A repeated
        // goal occupies several columns but counts once for BFS termination.
        let mut stamp = vec![0u32; cell_count];
        let mut dist = vec![0u32; cell_count];
        let mut frontier: VecDeque<(Point, usize)> = VecDeque::new();
        let mut cost_matrix = vec![FORBIDDEN; pairs];

        for (row, &start) in starts.iter().enumerate() {
            let cur_stamp = (row + 1) as u32;
            let start_index = grid
                .index_of(start)
                .expect("walkable starts are inside the grid");
            stamp[start_index] = cur_stamp;
            dist[start_index] = 0;
            frontier.clear();
            frontier.push_back((start, start_index));
            let mut remaining = unique_goals - usize::from(is_goal_cell[start_index]);

            while remaining > 0 {
                let Some((current, current_index)) = frontier.pop_front() else {
                    break;
                };
                let next_distance = dist[current_index] + 1;
                grid.for_each_neighbor4(current, |neighbor, neighbor_index| {
                    if stamp[neighbor_index] != cur_stamp {
                        stamp[neighbor_index] = cur_stamp;
                        dist[neighbor_index] = next_distance;
                        if is_goal_cell[neighbor_index] {
                            remaining -= 1;
                        }
                        frontier.push_back((neighbor, neighbor_index));
                    }
                });
            }

            let row_slice = &mut cost_matrix[row * columns..(row + 1) * columns];
            for (col, &goal_index) in goal_indices.iter().enumerate() {
                if stamp[goal_index] == cur_stamp {
                    row_slice[col] = u64::from(dist[goal_index]);
                }
            }
        }

        hungarian(&cost_matrix, rows, columns)
    }
}

/// Feasible totals are below 2^12 × 2^24. Even matching every row to a
/// forbidden entry costs at most 2^52, leaving headroom for i64 potentials.
const FORBIDDEN: u64 = 1 << 40;

// Rectangular Kuhn-Munkres with rows <= columns. A FORBIDDEN entry in the
// minimum matching means no complete matching uses only reachable pairs.
fn hungarian(
    cost_matrix: &[u64],
    rows: usize,
    columns: usize,
) -> Result<(TargetAssignment, Vec<i64>), TargetAssignmentError> {
    // 1-based potentials over rows and columns; way[j] backtracks the
    // augmenting alternating chain of column j.
    let mut row_potential = vec![0i64; rows + 1];
    let mut column_potential = vec![0i64; columns + 1];
    let mut assigned_row = vec![0usize; columns + 1];
    let mut way = vec![0usize; columns + 1];
    let mut min_values = vec![i64::MAX; columns + 1];
    let mut used = vec![false; columns + 1];

    for row in 1..=rows {
        assigned_row[0] = row;
        let mut current_column = 0usize;
        min_values.fill(i64::MAX);
        used.fill(false);

        loop {
            used[current_column] = true;
            let active_row = assigned_row[current_column];
            let active_row_costs = &cost_matrix[(active_row - 1) * columns..active_row * columns];
            let active_potential = row_potential[active_row];
            let mut delta = i64::MAX;
            let mut next_column = 0usize;

            for column in 1..=columns {
                if used[column] {
                    continue;
                }
                let reduced = active_row_costs[column - 1] as i64
                    - active_potential
                    - column_potential[column];
                if reduced < min_values[column] {
                    min_values[column] = reduced;
                    way[column] = current_column;
                }
                if min_values[column] < delta {
                    delta = min_values[column];
                    next_column = column;
                }
            }

            for column in 0..=columns {
                if used[column] {
                    row_potential[assigned_row[column]] += delta;
                    column_potential[column] -= delta;
                } else {
                    min_values[column] -= delta;
                }
            }

            current_column = next_column;
            if assigned_row[current_column] == 0 {
                break;
            }
        }

        loop {
            let previous_column = way[current_column];
            assigned_row[current_column] = assigned_row[previous_column];
            current_column = previous_column;
            if current_column == 0 {
                break;
            }
        }
    }

    let mut goal_of = vec![usize::MAX; rows];
    let mut total: u64 = 0;
    for (column, &row) in assigned_row.iter().enumerate().skip(1) {
        if row == 0 {
            continue;
        }
        let pair_cost = cost_matrix[(row - 1) * columns + (column - 1)];
        if pair_cost >= FORBIDDEN {
            return Err(TargetAssignmentError::Infeasible);
        }
        goal_of[row - 1] = column - 1;
        total += pair_cost;
    }

    if goal_of.contains(&usize::MAX) {
        return Err(TargetAssignmentError::Infeasible);
    }

    let assignment = TargetAssignment {
        goal_of,
        total_distance: usize::try_from(total).map_err(|_| TargetAssignmentError::Limit)?,
    };
    Ok((assignment, column_potential))
}

#[cfg(test)]
mod tests {
    use crate::{
        grid::{Cell, Grid},
        mapf_target_assignment::{MapfTargetAssignment, TargetAssignmentError},
        point::Point,
    };

    #[test]
    fn crossing_agents_get_the_nearer_goals() {
        let grid = Grid::new(10, 1).expect("grid dimensions are valid");
        let starts = [Point::new(0, 0), Point::new(9, 0)];
        let goals = [Point::new(8, 0), Point::new(1, 0)];

        let assignment = MapfTargetAssignment
            .assign(&grid, &starts, &goals)
            .expect("assignment is feasible");

        // Pairing by input order would cost 8 + 8 hops.
        assert_eq!(assignment.goal_of, vec![1, 0]);
        assert_eq!(assignment.total_distance, 2);
    }

    #[test]
    fn extra_goals_are_left_unassigned() {
        let grid = Grid::new(5, 5).expect("grid dimensions are valid");
        let starts = [Point::new(0, 0)];
        let goals = [Point::new(4, 4), Point::new(0, 1)];

        let assignment = MapfTargetAssignment
            .assign(&grid, &starts, &goals)
            .expect("assignment is feasible");
        assert_eq!(assignment.goal_of, vec![1]);
        assert_eq!(assignment.total_distance, 1);
    }

    #[test]
    fn unreachable_goal_is_avoided() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        for y in 0..3 {
            grid.set_cell(Point::new(2, y), Cell::Blocked)
                .expect("valid grid edit");
        }
        let starts = [Point::new(0, 0)];
        let goals = [Point::new(4, 0), Point::new(1, 0)];

        let assignment = MapfTargetAssignment
            .assign(&grid, &starts, &goals)
            .expect("assignment is feasible");
        assert_eq!(assignment.goal_of, vec![1]);
    }

    #[test]
    fn infeasible_when_all_goals_are_walled_off() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        for y in 0..3 {
            grid.set_cell(Point::new(2, y), Cell::Blocked)
                .expect("valid grid edit");
        }
        let starts = [Point::new(0, 0)];
        let goals = [Point::new(4, 0)];

        assert_eq!(
            MapfTargetAssignment.assign(&grid, &starts, &goals),
            Err(TargetAssignmentError::Infeasible)
        );
    }

    #[test]
    fn too_few_goals_is_an_explicit_error() {
        let grid = Grid::new(3, 3).expect("grid dimensions are valid");
        let starts = [Point::new(0, 0), Point::new(2, 2)];
        let goals = [Point::new(1, 1)];

        assert_eq!(
            MapfTargetAssignment.assign(&grid, &starts, &goals),
            Err(TargetAssignmentError::NotEnoughGoals {
                agents: 2,
                goals: 1
            })
        );
    }
}
