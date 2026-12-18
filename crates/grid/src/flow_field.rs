//! Same-goal flow field for amortizing many independent 4-connected paths.
//!
//! [`FlowFieldBuilder::preprocess`] computes shortest-hop distances and directions
//! once per goal. [`PreparedFlowField::sample_path`] follows those directions
//! without running another search. Use [`crate::mapf`] when agents must reserve
//! cells in time and avoid one another.

use crate::{
    Grid, Path, Point,
    search::{GridSearchError, SearchResult},
};

/// Cardinal step stored in a prepared flow field cell.
///
/// [`Self::None`] marks the goal, blocked/out-of-bounds probes, or unreachable cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowDirection {
    /// Unreachable or goal cell (no step).
    None,
    /// Step toward decreasing x.
    Left,
    /// Step toward increasing x.
    Right,
    /// Step toward decreasing y.
    Up,
    /// Step toward increasing y.
    Down,
}

impl FlowDirection {
    /// Returns the `(dx, dy)` step for this direction, or `None` for [`Self::None`].
    #[must_use]
    pub const fn delta(self) -> Option<(isize, isize)> {
        match self {
            Self::None => None,
            Self::Left => Some((-1, 0)),
            Self::Right => Some((1, 0)),
            Self::Up => Some((0, -1)),
            Self::Down => Some((0, 1)),
        }
    }
}

/// Builds a [`PreparedFlowField`] for one goal on a unit-cost 4-connected grid.
///
/// Manhattan distances on open grids and reverse BFS around obstacles use the
/// same tie rule: choose the first descending neighbor in left, right, up,
/// down order from the sampled cell.
#[derive(Debug, Clone, Copy, Default)]
pub struct FlowFieldBuilder;

impl FlowFieldBuilder {
    /// Creates a default builder (stateless).
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Preprocess a static grid for many agents sharing `goal`.
    ///
    /// # Errors
    ///
    /// Returns [`FlowFieldBuildError::InvalidGoal`] when `goal` is blocked or
    /// out of bounds. Otherwise [`FlowFieldBuildError::NonUniformCost`] reports
    /// the first walkable cell in row-major order with a cost other than `1`.
    pub fn preprocess(
        &self,
        grid: &Grid,
        goal: Point,
    ) -> Result<PreparedFlowField, FlowFieldBuildError> {
        if !grid.is_walkable(goal) {
            return Err(FlowFieldBuildError::InvalidGoal { goal });
        }
        let open = grid
            .check_unit_costs_and_open()
            .map_err(|(point, cost)| FlowFieldBuildError::NonUniformCost { point, cost })?;

        let cell_count = grid.cell_count();
        let mut integration = vec![None; cell_count];
        let mut directions = vec![FlowDirection::None; cell_count];
        if open && u32::try_from(cell_count).is_ok() {
            // Horizontal steps win every Manhattan tie in the neighbor order.
            let rows = integration.chunks_exact_mut(grid.width());
            for (y, (costs, dirs)) in rows
                .zip(directions.chunks_exact_mut(grid.width()))
                .enumerate()
            {
                let dy = y.abs_diff(goal.y);
                for (x, cost) in costs.iter_mut().enumerate() {
                    *cost = Some((x.abs_diff(goal.x) + dy) as u32);
                }
                dirs[..goal.x].fill(FlowDirection::Right);
                dirs[goal.x + 1..].fill(FlowDirection::Left);
                dirs[goal.x] = match y.cmp(&goal.y) {
                    std::cmp::Ordering::Less => FlowDirection::Down,
                    std::cmp::Ordering::Greater => FlowDirection::Up,
                    std::cmp::Ordering::Equal => FlowDirection::None,
                };
            }
        } else {
            let goal_index = grid.index_of(goal).expect("goal in bounds");
            let mut frontier = vec![goal];
            let mut next_layer = Vec::new();
            let mut cost = 0u32;
            integration[goal_index] = Some(cost);

            while !frontier.is_empty() {
                next_layer.clear();
                for &point in &frontier {
                    // Choose the first descending neighbor in this cell's axis
                    // order, which can differ from the reverse BFS parent.
                    let mut best_dir = FlowDirection::None;
                    let mut best_cost = cost;
                    grid.for_each_neighbor4(point, |next, next_index| {
                        let other = *integration[next_index].get_or_insert_with(|| {
                            next_layer.push(next);
                            cost + 1
                        });
                        if other < best_cost {
                            best_cost = other;
                            best_dir = if next.x < point.x {
                                FlowDirection::Left
                            } else if next.x > point.x {
                                FlowDirection::Right
                            } else if next.y < point.y {
                                FlowDirection::Up
                            } else {
                                FlowDirection::Down
                            };
                        }
                    });
                    directions[point.y * grid.width() + point.x] = best_dir;
                }
                std::mem::swap(&mut frontier, &mut next_layer);
                cost = cost.wrapping_add(1);
            }
        }

        Ok(PreparedFlowField {
            grid: grid.clone(),
            goal,
            integration,
            directions,
        })
    }
}

/// Immutable grid snapshot with a distance and direction field for one goal.
///
/// Every stored step reduces the distance by one. Edits to the original grid
/// do not affect samples; preprocess again to use a changed grid or goal.
#[derive(Debug, Clone)]
pub struct PreparedFlowField {
    grid: Grid,
    goal: Point,
    integration: Vec<Option<u32>>,
    directions: Vec<FlowDirection>,
}

impl PreparedFlowField {
    /// Stable algorithm label for capture reports.
    #[must_use]
    pub fn name(&self) -> &'static str {
        "flow-field"
    }

    /// Grid snapshot used during preprocess.
    #[must_use]
    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    /// Shared goal the field was built for.
    #[must_use]
    pub fn goal(&self) -> Point {
        self.goal
    }

    /// Grid width in cells.
    #[must_use]
    pub fn width(&self) -> usize {
        self.grid.width()
    }

    /// Grid height in cells.
    #[must_use]
    pub fn height(&self) -> usize {
        self.grid.height()
    }

    /// Distance-to-goal in grid steps, if the cell can reach the goal.
    #[must_use]
    pub fn integration_at(&self, point: Point) -> Option<u32> {
        let index = self.grid.index_of(point)?;
        self.integration[index]
    }

    /// Greedy cardinal step stored for `point`, or [`FlowDirection::None`] when
    /// out of bounds, blocked, goal, or unreachable.
    #[must_use]
    pub fn direction_at(&self, point: Point) -> FlowDirection {
        self.grid
            .index_of(point)
            .map(|index| self.directions[index])
            .unwrap_or(FlowDirection::None)
    }

    /// Returns a shortest-hop path from `start` or `NoPath` if disconnected.
    ///
    /// Cost counts edges. `visited_nodes` counts path cells including both
    /// endpoints, or zero for `NoPath`; it excludes preprocessing work.
    ///
    /// # Errors
    ///
    /// Returns [`GridSearchError::InvalidStart`] when `start` is blocked or
    /// outside the prepared grid.
    pub fn sample_path(&self, start: Point) -> SearchResult {
        self.sample_path_limited(start, self.grid.cell_count())
    }

    /// Like [`Self::sample_path`], with an inclusive budget of `max_steps` edges.
    /// Starting at the goal succeeds even with a zero budget.
    ///
    /// # Errors
    ///
    /// Returns [`GridSearchError::InvalidStart`] when `start` is blocked or
    /// outside the prepared grid. If the goal is reachable but beyond the
    /// budget, [`GridSearchError::StepLimitReached`] reports the cell reached
    /// after `max_steps` edges rather than returning a partial path.
    pub fn sample_path_limited(&self, start: Point, max_steps: usize) -> SearchResult {
        if start == self.goal {
            return crate::search::found(
                Path::from_steps(vec![start]).expect("flow paths always contain their start"),
                1,
            );
        }
        if !self.grid.is_walkable(start) {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        let Some(distance) = self.integration_at(start) else {
            return crate::search::not_found(0);
        };

        // Every stored edge descends one layer in this immutable field. A
        // truncated walk only needs the reached cell, not the path prefix.
        let distance = distance as usize;
        let walk = self.walk_from(start);
        if distance > max_steps {
            return Err(GridSearchError::StepLimitReached {
                max_steps,
                reached: walk.take(max_steps).last().unwrap_or(start),
            });
        }
        let mut steps = Vec::with_capacity(distance + 1);
        steps.push(start);
        steps.extend(walk.take(distance));
        let reached = *steps.last().expect("flow paths always contain their start");
        if reached != self.goal {
            return Err(GridSearchError::StepLimitReached { max_steps, reached });
        }
        crate::search::found(
            Path::from_steps(steps).expect("flow paths always contain their start"),
            distance + 1,
        )
    }

    fn walk_from(&self, start: Point) -> impl Iterator<Item = Point> {
        let width = self.grid.width();
        let mut index = start.y * width + start.x;
        let mut current = start;
        std::iter::from_fn(move || {
            match self.directions[index] {
                FlowDirection::Left => {
                    current.x -= 1;
                    index -= 1;
                }
                FlowDirection::Right => {
                    current.x += 1;
                    index += 1;
                }
                FlowDirection::Up => {
                    current.y -= 1;
                    index -= width;
                }
                FlowDirection::Down => {
                    current.y += 1;
                    index += width;
                }
                FlowDirection::None => return None,
            }
            Some(current)
        })
    }
}

/// Error when building a flow field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FlowFieldBuildError {
    /// Goal is blocked or outside the grid.
    #[error("flow field goal {goal:?} must be a walkable in-bounds cell")]
    InvalidGoal { goal: Point },
    /// A walkable cell has a non-unit traversal cost.
    #[error("flow field supports only uniform cost; cell {point:?} has cost {cost}")]
    NonUniformCost { point: Point, cost: usize },
}
