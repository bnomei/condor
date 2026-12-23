//! Private candidate contract: max-flow feasibility bound for the MAPF family.
//!
//! **Hypothesis:** the unit-capacity max-flow from agents to reachable goals
//! shows cheaply how many agents can receive distinct goals at the same time,
//! before any per-agent planning or assignment runs. The value comes from
//! counting starts and goals per connected component; no flow network is built.
//!
//! **Non-negotiable behavior:** the bound equals the maximum bipartite
//! matching size under 4-connected reachability; it is an upper bound on
//! solvable agent count, never a plan; endpoint validation matches the family
//! (walkable starts and goals required).
//!
//! **Evidence and promotion:** ordinary `mapf` route (`just test-fast mapf`,
//! `just clippy-target mapf`); promotion requires evidence that the bound
//! prunes real infeasible instances ahead of
//! [`crate::mapf::MapfStarterPlanner`]. This remains private: no feature,
//! fixture, target, or separate harness route.

use std::collections::VecDeque;

use crate::{grid::Grid, point::Point};

/// Failure to evaluate the flow bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowBoundError {
    /// A start or goal cell is out of bounds or not walkable.
    InvalidEndpoint { point: Point },
}

/// Candidate max-flow feasibility bound for distinct-goal MAPF instances.
#[derive(Debug, Default, Clone, Copy)]
pub struct MapfFlowBounds;

impl MapfFlowBounds {
    /// Stable algorithm identifier for logs and future portfolio wiring.
    pub const NAME: &str = "mapf-edmonds-karp-bound";

    /// Maximum number of agents that can receive distinct reachable goals.
    ///
    /// Repeated points count once per entry, so a goal listed twice can serve
    /// two agents. Collisions and horizons are ignored: a full count does not
    /// prove that a plan exists. Time and memory are linear in the grid cells
    /// plus the endpoints.
    ///
    /// # Errors
    ///
    /// Returns [`FlowBoundError::InvalidEndpoint`] for the first unusable start,
    /// or the first unusable goal if every start is walkable.
    pub fn max_assignable(
        &self,
        grid: &Grid,
        starts: &[Point],
        goals: &[Point],
    ) -> Result<usize, FlowBoundError> {
        for &point in starts.iter().chain(goals) {
            if !grid.is_walkable(point) {
                return Err(FlowBoundError::InvalidEndpoint { point });
            }
        }

        if starts.is_empty() || goals.is_empty() {
            return Ok(0);
        }

        // Within a 4-connected component every agent reaches every goal; across
        // components none does. The maximum matching is therefore the sum of
        // min(agents, goals) per component. Only components with a start get a
        // label, so a goal on label zero is unreachable and does not count.
        let mut comp = vec![0u32; grid.cell_count()];
        let mut start_counts: Vec<usize> = Vec::new();
        let mut queue: VecDeque<(Point, usize)> = VecDeque::new();

        for &start in starts {
            let start_index = grid
                .index_of(start)
                .expect("walkable starts are inside the grid");
            let cid = comp[start_index];
            if cid != 0 {
                start_counts[(cid - 1) as usize] += 1;
                continue;
            }
            let new_id = (start_counts.len() + 1) as u32;
            start_counts.push(1);
            comp[start_index] = new_id;
            queue.push_back((start, start_index));
            while let Some((current, _)) = queue.pop_front() {
                grid.for_each_neighbor4(current, |neighbor, neighbor_index| {
                    if comp[neighbor_index] == 0 {
                        comp[neighbor_index] = new_id;
                        queue.push_back((neighbor, neighbor_index));
                    }
                });
            }
        }

        let mut goal_counts = vec![0usize; start_counts.len()];
        for &goal in goals {
            let goal_index = grid
                .index_of(goal)
                .expect("walkable goals are inside the grid");
            let cid = comp[goal_index];
            if cid != 0 {
                goal_counts[(cid - 1) as usize] += 1;
            }
        }

        Ok(start_counts
            .iter()
            .zip(&goal_counts)
            .map(|(&a, &g)| a.min(g))
            .sum())
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        grid::{Cell, Grid},
        mapf_flow_bounds::{FlowBoundError, MapfFlowBounds},
        point::Point,
    };

    #[test]
    fn open_grid_assigns_every_agent() {
        let grid = Grid::new(5, 5).expect("grid dimensions are valid");
        let starts = [Point::new(0, 0), Point::new(4, 4)];
        let goals = [Point::new(4, 0), Point::new(0, 4)];

        let bound = MapfFlowBounds
            .max_assignable(&grid, &starts, &goals)
            .expect("endpoints are walkable");
        assert_eq!(bound, 2);
    }

    #[test]
    fn wall_limits_the_bound_to_reachable_pairs() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        for y in 0..3 {
            grid.set_cell(Point::new(2, y), Cell::Blocked)
                .expect("valid grid edit");
        }
        // Both agents on the left, both goals on the right: nothing is assignable.
        let starts = [Point::new(0, 0), Point::new(0, 2)];
        let goals = [Point::new(4, 0), Point::new(4, 2)];

        let bound = MapfFlowBounds
            .max_assignable(&grid, &starts, &goals)
            .expect("endpoints are walkable");
        assert_eq!(bound, 0);
    }

    #[test]
    fn shared_single_goal_caps_the_bound_at_one() {
        let grid = Grid::new(4, 4).expect("grid dimensions are valid");
        let starts = [Point::new(0, 0), Point::new(3, 3)];
        let goals = [Point::new(1, 1)];

        let bound = MapfFlowBounds
            .max_assignable(&grid, &starts, &goals)
            .expect("endpoints are walkable");
        assert_eq!(bound, 1);
    }

    #[test]
    fn blocked_endpoint_is_an_explicit_error() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        grid.set_cell(Point::new(1, 1), Cell::Blocked)
            .expect("valid grid edit");

        assert_eq!(
            MapfFlowBounds.max_assignable(&grid, &[Point::new(1, 1)], &[Point::new(0, 0)]),
            Err(FlowBoundError::InvalidEndpoint {
                point: Point::new(1, 1)
            })
        );
    }
}
