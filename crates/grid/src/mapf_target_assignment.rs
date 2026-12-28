//! Private candidate contract: Kuhn-Munkres target assignment for the MAPF family.
//!
//! **Hypothesis:** optimal agent→goal assignment (the Hungarian algorithm over
//! a BFS hop-distance matrix) before per-agent planning reduces total plan
//! cost versus the starter planner's fixed agent order, without touching the
//! collision model.
//!
//! **Non-negotiable behavior:** the assignment minimizes the sum of start→goal
//! shortest hop distances; every agent receives exactly one distinct goal entry;
//! infeasible instances (fewer goals than agents, or no complete assignment of
//! reachable goals) report an explicit error instead of a partial assignment.
//!
//! **Evidence and promotion:** ordinary `mapf` route (`just test-fast mapf`,
//! `just clippy-target mapf`); promotion requires sum-of-costs evidence against
//! [`crate::mapf::MapfStarterPlanner`] fixed-order plans. This remains private:
//! no feature, fixture, target, or separate harness route.

use std::collections::VecDeque;

use crate::{grid::Grid, point::Point};

mod bay_delays;

/// Failure to compute a complete distinct-goal assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetAssignmentError {
    /// A start or goal cell is out of bounds or not walkable.
    InvalidEndpoint { point: Point },
    /// Fewer goals than agents: a complete assignment cannot exist.
    NotEnoughGoals { agents: usize, goals: usize },
    /// No complete assignment exists under reachability.
    Infeasible,
}

/// Complete minimum-total-distance agent→goal assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetAssignment {
    /// `goal_of[agent]` is the index into the input goal slice.
    pub goal_of: Vec<usize>,
    /// Sum of assigned start→goal shortest hop distances.
    pub total_distance: usize,
}

/// Candidate optimal target assigner over BFS hop distances.
#[derive(Debug, Default, Clone, Copy)]
pub struct MapfTargetAssignment;

impl MapfTargetAssignment {
    /// Stable algorithm identifier for logs and future portfolio wiring.
    pub const NAME: &str = "mapf-kuhn-munkres-assignment";

    /// Assigns each start a distinct goal minimizing total hop distance.
    ///
    /// Goals are distinct by index: a cell listed twice can serve two agents.
    ///
    /// # Errors
    ///
    /// Returns [`TargetAssignmentError::NotEnoughGoals`] before checking any
    /// endpoint, [`TargetAssignmentError::InvalidEndpoint`] for an unusable
    /// start or goal, and [`TargetAssignmentError::Infeasible`] if some agent
    /// must take an unreachable goal.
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

        // `dist` is valid only where `stamp` holds the current agent's number, so
        // neither buffer is cleared between agents. A breadth-first distance is
        // final once stamped, so each search stops at the last goal cell.
        let mut stamp = vec![0u32; cell_count];
        let mut dist = vec![0u32; cell_count];
        let mut frontier: VecDeque<(Point, usize)> = VecDeque::new();
        let mut cost_matrix = vec![FORBIDDEN; rows * columns];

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

        hungarian(&cost_matrix, rows, columns).ok_or(TargetAssignmentError::Infeasible)
    }
}

/// Cost of an unreachable pair. It exceeds every feasible total while agents
/// times cells stay below 2^40, so a minimum assignment uses it only when no
/// complete assignment exists.
const FORBIDDEN: u64 = 1 << 40;

/// Rectangular Kuhn-Munkres over forbidden-aware costs (rows <= columns).
///
/// Classic potential formulation in O(rows^2 * columns); unreachable entries use
/// `FORBIDDEN` and are rejected if any row must use one.
fn hungarian(
    cost_matrix: &[u64],
    rows: usize,
    columns: usize,
) -> Option<(TargetAssignment, Vec<i64>)> {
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
            return None;
        }
        goal_of[row - 1] = column - 1;
        total += pair_cost;
    }

    if goal_of.contains(&usize::MAX) {
        return None;
    }

    let assignment = TargetAssignment {
        goal_of,
        total_distance: usize::try_from(total).expect("hop totals fit in usize"),
    };
    Some((assignment, column_potential))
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

        // Swapped assignment (1 + 1) beats the naive order (8 + 8).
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
