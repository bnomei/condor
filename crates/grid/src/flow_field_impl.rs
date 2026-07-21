//! Same-goal flow / integration field foundation for multi-agent amortization.
//!
//! # Boundary
//!
//! This is **not MAPF**. Agents share one goal and sample the prepared field
//! independently; there is no agent–agent collision resolution. For collision-aware
//! multi-agent plans, see [`crate::mapf`].
//!
//! # Lifecycle
//!
//! 1. [`FlowFieldBuilder::preprocess`] builds a reverse-BFS integration field
//!    (uniform cost 1) and a cardinal direction field for one walkable goal.
//! 2. Many agents call [`PreparedFlowField::sample_path`] (or the step-limited
//!    variant) from independent starts.
//!
//! Under the v0 **uniform 4-way unit-cost** model, greedy sample-path length
//! equals distance-to-goal (optimal vs A\*). The product claim is multi-agent
//! **amortization** of one preprocess over N samples, not cooperation.
//!
//! Story-pack evidence loads via [`load_flow_field_story_pack`].

use std::collections::VecDeque;

use serde::Deserialize;

use crate::{
    ArtifactDataError, ArtifactLoadError, Grid, Path, Point,
    search::{GridSearchError, SearchResult},
};

const FLOW_FIELD_PACK: &str = include_str!("../../../fixtures/flow_field_story_pack_v0.toml");

/// Cardinal direction stored in a flow field cell.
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

/// Builds a [`PreparedFlowField`] for one goal on a uniform-cost grid.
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
    /// out of bounds, and [`FlowFieldBuildError::NonUniformCost`] when any
    /// walkable cell has a traversal cost other than `1`.
    pub fn preprocess(
        &self,
        grid: &Grid,
        goal: Point,
    ) -> Result<PreparedFlowField, FlowFieldBuildError> {
        if !grid.contains(goal) || !grid.is_walkable(goal) {
            return Err(FlowFieldBuildError::InvalidGoal { goal });
        }
        ensure_uniform_costs(grid)?;

        let cell_count = grid.cell_count();
        let mut integration = vec![None; cell_count];
        let mut directions = vec![FlowDirection::None; cell_count];
        let goal_index = grid.index_of(goal).expect("goal in bounds");

        let mut queue = VecDeque::from([goal_index]);
        integration[goal_index] = Some(0u32);

        while let Some(index) = queue.pop_front() {
            let cost = integration[index].expect("enqueued cells have integration");
            let point = grid.point_from_index(index);
            for next in grid.neighbors4(point) {
                let Some(next_index) = grid.index_of(next) else {
                    continue;
                };
                if integration[next_index].is_some() {
                    continue;
                }
                integration[next_index] = Some(cost + 1);
                queue.push_back(next_index);
            }
        }

        for index in 0..cell_count {
            let point = grid.point_from_index(index);
            if !grid.is_walkable(point) {
                continue;
            }
            let Some(here) = integration[index] else {
                continue;
            };
            if point == goal {
                directions[index] = FlowDirection::None;
                continue;
            }

            let mut best_dir = FlowDirection::None;
            let mut best_cost = here;
            for neighbor in grid.neighbors4(point) {
                let Some(n_index) = grid.index_of(neighbor) else {
                    continue;
                };
                let Some(n_cost) = integration[n_index] else {
                    continue;
                };
                if n_cost >= best_cost {
                    continue;
                }
                best_cost = n_cost;
                best_dir = if neighbor.x + 1 == point.x {
                    FlowDirection::Left
                } else if neighbor.x == point.x + 1 {
                    FlowDirection::Right
                } else if neighbor.y + 1 == point.y {
                    FlowDirection::Up
                } else {
                    FlowDirection::Down
                };
            }
            directions[index] = best_dir;
        }

        Ok(PreparedFlowField {
            grid: grid.clone(),
            goal,
            integration,
            directions,
        })
    }
}

/// Prepared same-goal flow field (integration + direction per cell).
///
/// Immutable after [`FlowFieldBuilder::preprocess`]. Safe to sample from many
/// independent starts without mutating the field.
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

    /// Greedy walk along the flow field from `start` toward the goal.
    ///
    /// On uniform unit-cost 4-way grids, length matches A\*. Stops on goal,
    /// stuck cell, or `max_steps` (default: width\*height).
    ///
    /// # Errors
    ///
    /// Returns [`GridSearchError::InvalidStart`] when `start` is blocked or
    /// outside the prepared grid.
    pub fn sample_path(&self, start: Point) -> SearchResult {
        self.sample_path_limited(
            start,
            self.grid.width().saturating_mul(self.grid.height()).max(1),
        )
    }

    /// Samples at most `max_steps` flow edges.
    ///
    /// # Errors
    ///
    /// Returns [`GridSearchError::InvalidStart`] when `start` is blocked or
    /// outside the prepared grid. [`GridSearchError::StepLimitReached`] reports
    /// a reachable sample truncated by `max_steps`.
    pub fn sample_path_limited(&self, start: Point, max_steps: usize) -> SearchResult {
        if !self.grid.is_walkable(start) {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        if self.integration_at(start).is_none() {
            return crate::search::not_found(0);
        }
        if start == self.goal {
            return crate::search::found(
                Path::from_steps(vec![start]).expect("flow paths always contain their start"),
                1,
            );
        }

        let mut steps = vec![start];
        let mut current = start;
        let mut visited = 1usize;

        for _ in 0..max_steps {
            let dir = self.direction_at(current);
            let Some((dx, dy)) = dir.delta() else {
                break;
            };
            let nx = current.x as isize + dx;
            let ny = current.y as isize + dy;
            if nx < 0 || ny < 0 {
                break;
            }
            let next = Point::new(nx as usize, ny as usize);
            if !self.grid.contains(next) || !self.grid.is_walkable(next) {
                break;
            }
            // Stop if the field would bounce between two cells.
            if steps.len() >= 2 && steps[steps.len() - 2] == next {
                break;
            }
            steps.push(next);
            visited += 1;
            current = next;
            if current == self.goal {
                return crate::search::found(
                    Path::from_steps(steps).expect("flow paths always contain their start"),
                    visited,
                );
            }
        }

        if current == self.goal {
            crate::search::found(
                Path::from_steps(steps).expect("flow paths always contain their start"),
                visited,
            )
        } else {
            Err(GridSearchError::StepLimitReached {
                max_steps,
                reached: current,
            })
        }
    }
}

/// Error when building a flow field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FlowFieldBuildError {
    /// Goal is blocked or outside the grid.
    #[error("flow field goal {goal:?} must be a walkable in-bounds cell")]
    InvalidGoal { goal: Point },
    /// Grid has a non-unit traversal cost (v0 supports uniform cost only).
    #[error("flow field supports only uniform cost; cell {point:?} has cost {cost}")]
    NonUniformCost { point: Point, cost: usize },
}

fn ensure_uniform_costs(grid: &Grid) -> Result<(), FlowFieldBuildError> {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let p = Point::new(x, y);
            if let Some(cost) = grid.traversal_cost(p)
                && cost != 1
            {
                return Err(FlowFieldBuildError::NonUniformCost { point: p, cost });
            }
        }
    }
    Ok(())
}

/// Loaded flow-field story pack (same-goal multi-agent scenarios).
#[derive(Debug, Clone)]
pub struct FlowFieldStoryPack {
    /// Stable pack identifier.
    pub pack_id: String,
    /// Embedded pack format version (currently `1`).
    pub format_version: u32,
    /// Materialized scenarios in manifest order.
    pub scenarios: Vec<FlowFieldScenario>,
}

/// One map + goal + agent start list for flow amortization evidence.
#[derive(Debug, Clone)]
pub struct FlowFieldScenario {
    /// Stable scenario identifier.
    pub scenario_id: String,
    /// Story family label (open / warehouse / rooms, etc.).
    pub family: String,
    /// Shared layout identity when multiple scenarios reuse a map.
    pub map_id: String,
    /// Grid width.
    pub width: usize,
    /// Grid height.
    pub height: usize,
    /// Shared goal used to build the flow field.
    pub goal: Point,
    /// Independent agent start cells (all must reach `goal`).
    pub agent_starts: Vec<Point>,
    /// Materialized grid after applying the scenario generator.
    pub grid: Grid,
    /// Whether this scenario is a thesis (expect amortization win) row.
    pub thesis: bool,
}

#[derive(Debug, Deserialize)]
struct FlowPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<FlowScenarioSpec>,
}

#[derive(Debug, Deserialize)]
struct FlowScenarioSpec {
    scenario_id: String,
    family: String,
    map_id: String,
    generator: String,
    width: usize,
    height: usize,
    goal: [usize; 2],
    agent_starts: Vec<[usize; 2]>,
    #[serde(default = "default_thesis_true")]
    thesis: bool,
    #[serde(default)]
    aisle_spacing: Option<usize>,
    #[serde(default)]
    cross_aisle_spacing: Option<usize>,
    #[serde(default)]
    partition_spacing: Option<usize>,
    #[serde(default)]
    gap_width: Option<usize>,
}

fn default_thesis_true() -> bool {
    true
}

/// Loads `fixtures/flow_field_story_pack_v0.toml`.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded story manifest is malformed
/// or one of its scenarios is invalid.
pub fn load_flow_field_story_pack() -> Result<FlowFieldStoryPack, ArtifactLoadError> {
    load_flow_field_story_pack_inner().map_err(ArtifactLoadError::flow_field)
}

fn load_flow_field_story_pack_inner() -> Result<FlowFieldStoryPack, ArtifactDataError> {
    let manifest: FlowPackManifest = toml::from_str(FLOW_FIELD_PACK)?;
    if manifest.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "flow-field pack",
            manifest.format_version,
        ));
    }
    let scenarios = manifest
        .scenarios
        .into_iter()
        .map(materialize_flow_scenario)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(FlowFieldStoryPack {
        pack_id: manifest.pack_id,
        format_version: manifest.format_version,
        scenarios,
    })
}

fn materialize_flow_scenario(
    spec: FlowScenarioSpec,
) -> Result<FlowFieldScenario, ArtifactDataError> {
    if spec.agent_starts.is_empty() {
        return Err(ArtifactDataError::empty_collection(
            spec.scenario_id.clone(),
            "agent_starts",
        ));
    }
    let mut grid = Grid::new(spec.width, spec.height)?;
    match spec.generator.as_str() {
        "open-field" => {}
        "warehouse-aisles" => {
            let aisle = spec.aisle_spacing.ok_or_else(|| {
                ArtifactDataError::missing_required_field(spec.scenario_id.clone(), "aisle_spacing")
            })?;
            let cross = spec.cross_aisle_spacing.ok_or_else(|| {
                ArtifactDataError::missing_required_field(
                    spec.scenario_id.clone(),
                    "cross_aisle_spacing",
                )
            })?;
            crate::grid_generators::apply_warehouse_aisles(&mut grid, aisle, cross)?;
        }
        "rooms-and-corridors" => {
            let spacing = spec.partition_spacing.ok_or_else(|| {
                ArtifactDataError::missing_required_field(
                    spec.scenario_id.clone(),
                    "partition_spacing",
                )
            })?;
            let gap = spec.gap_width.unwrap_or(1);
            crate::grid_generators::apply_rooms_and_corridors(&mut grid, spacing, gap)?;
        }
        other => {
            return Err(ArtifactDataError::invalid_value(
                spec.scenario_id.clone(),
                "generator",
                crate::ArtifactContractLocation::NONE,
                other,
            ));
        }
    }

    let goal = Point::new(spec.goal[0], spec.goal[1]);
    if !grid.is_walkable(goal) {
        return Err(ArtifactDataError::out_of_bounds(
            spec.scenario_id.clone(),
            "goal",
            crate::ArtifactContractLocation::row_column(goal.y, goal.x),
            format!("{},{}", goal.x, goal.y),
        ));
    }
    let agent_starts: Vec<Point> = spec
        .agent_starts
        .iter()
        .map(|p| Point::new(p[0], p[1]))
        .collect();
    for (i, start) in agent_starts.iter().enumerate() {
        if !grid.is_walkable(*start) {
            return Err(ArtifactDataError::out_of_bounds(
                spec.scenario_id.clone(),
                "agent_starts",
                crate::ArtifactContractLocation {
                    index: Some(i),
                    row: Some(start.y),
                    column: Some(start.x),
                },
                format!("{},{}", start.x, start.y),
            ));
        }
    }

    let field = FlowFieldBuilder::new().preprocess(&grid, goal)?;
    for start in &agent_starts {
        if field.integration_at(*start).is_none() {
            return Err(ArtifactDataError::inconsistent_data(
                spec.scenario_id.clone(),
                "agent_starts/goal",
                crate::ArtifactContractLocation::row_column(start.y, start.x),
                "unreachable",
            ));
        }
    }

    Ok(FlowFieldScenario {
        scenario_id: spec.scenario_id,
        family: spec.family,
        map_id: spec.map_id,
        width: spec.width,
        height: spec.height,
        goal,
        agent_starts,
        grid,
        thesis: spec.thesis,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, Pathfinder, SearchRequest};

    #[test]
    fn open_field_integration_is_manhattan() {
        let grid = Grid::new(5, 5).unwrap();
        let goal = Point::new(4, 4);
        let field = FlowFieldBuilder::new().preprocess(&grid, goal).unwrap();
        assert_eq!(field.integration_at(Point::new(0, 0)), Some(8));
        assert_eq!(field.integration_at(goal), Some(0));
        let path = field.sample_path(Point::new(0, 0)).unwrap();
        assert!(path.is_found());
        assert_eq!(path.cost(), Some(8));
    }

    #[test]
    fn sample_path_reaches_goal_like_astar_on_open_field() {
        let grid = Grid::new(8, 8).unwrap();
        let goal = Point::new(7, 0);
        let start = Point::new(0, 7);
        let field = FlowFieldBuilder::new().preprocess(&grid, goal).unwrap();
        let flow = field.sample_path(start).unwrap();
        let astar = AStar.search(&grid, SearchRequest::new(start, goal));
        assert!(flow.is_found() && astar.as_ref().expect("valid search request").is_found());
        assert_eq!(
            flow.cost(),
            astar.as_ref().expect("valid search request").cost()
        );
    }

    #[test]
    fn sample_path_rejects_invalid_start() {
        let grid = Grid::new(2, 2).unwrap();
        let field = FlowFieldBuilder::new()
            .preprocess(&grid, Point::new(1, 1))
            .unwrap();

        assert_eq!(
            field.sample_path(Point::new(3, 0)),
            Err(GridSearchError::InvalidStart {
                point: Point::new(3, 0),
            })
        );
    }

    #[test]
    fn limited_sample_reports_truncation_instead_of_no_path() {
        let grid = Grid::new(4, 1).unwrap();
        let field = FlowFieldBuilder::new()
            .preprocess(&grid, Point::new(3, 0))
            .unwrap();

        assert_eq!(
            field.sample_path_limited(Point::new(0, 0), 0),
            Err(GridSearchError::StepLimitReached {
                max_steps: 0,
                reached: Point::new(0, 0),
            })
        );
        assert_eq!(
            field.sample_path_limited(Point::new(0, 0), 2),
            Err(GridSearchError::StepLimitReached {
                max_steps: 2,
                reached: Point::new(2, 0),
            })
        );
    }

    #[test]
    fn rejects_non_uniform_traversal_costs() {
        let mut grid = Grid::new(4, 4).unwrap();
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 2), Ok(()));
        let err = FlowFieldBuilder::new()
            .preprocess(&grid, Point::new(0, 0))
            .unwrap_err();
        assert!(err.to_string().contains("uniform"));
    }
}
