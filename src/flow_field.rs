//! Same-goal flow / integration field foundation (not MAPF).
//!
//! Build once from a static grid and a goal: reverse BFS integration
//! (uniform cost 1) plus a cardinal direction field. Many agents sample the
//! field independently — no agent–agent collision resolution.
//!
//! Under this v0 **uniform 4-way unit-cost** model, greedy
//! [`PreparedFlowField::sample_path`] length equals distance-to-goal (optimal).
//! The product claim is multi-agent **amortization**, not MAPF cooperation.

use std::{collections::VecDeque, error::Error, fmt};

use serde::Deserialize;

use crate::{Grid, Path, PathBuildError, Point, grid::Cell, search::SearchResult};

const FLOW_FIELD_PACK: &str = include_str!("../fixtures/flow_field_story_pack_v0.toml");

/// Cardinal direction stored in a flow field cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowDirection {
    /// Unreachable or goal cell (no step).
    None,
    Left,
    Right,
    Up,
    Down,
}

impl FlowDirection {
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
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Preprocess a static grid for many agents sharing `goal`.
    pub fn preprocess(
        &self,
        grid: &Grid,
        goal: Point,
    ) -> Result<PreparedFlowField, FlowFieldBuildError> {
        if !grid.contains(goal) || !grid.is_walkable(goal) {
            return Err(FlowFieldBuildError::new(
                "flow field goal must be a walkable in-bounds cell",
            ));
        }
        ensure_uniform_costs(grid)?;

        let cell_count = grid.cell_count();
        let mut integration = vec![None; cell_count];
        let mut directions = vec![FlowDirection::None; cell_count];
        let goal_index = grid.index_of(goal).expect("goal in bounds");

        // Reverse Dijkstra / BFS from goal (uniform cost 1).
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

/// Prepared same-goal flow field.
#[derive(Debug, Clone)]
pub struct PreparedFlowField {
    grid: Grid,
    goal: Point,
    integration: Vec<Option<u32>>,
    directions: Vec<FlowDirection>,
}

impl PreparedFlowField {
    #[must_use]
    pub fn name(&self) -> &'static str {
        "flow-field"
    }

    #[must_use]
    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    #[must_use]
    pub fn goal(&self) -> Point {
        self.goal
    }

    #[must_use]
    pub fn width(&self) -> usize {
        self.grid.width()
    }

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
    pub fn sample_path(&self, start: Point) -> Result<SearchResult, PathBuildError> {
        self.sample_path_limited(
            start,
            self.grid.width().saturating_mul(self.grid.height()).max(1),
        )
    }

    pub fn sample_path_limited(
        &self,
        start: Point,
        max_steps: usize,
    ) -> Result<SearchResult, PathBuildError> {
        if !self.grid.is_walkable(start) {
            return Ok(SearchResult::not_found(0));
        }
        if self.integration_at(start).is_none() {
            return Ok(SearchResult::not_found(0));
        }
        if start == self.goal {
            return Ok(SearchResult::found(Path::from_steps(vec![start])?, 1));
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
            // Prevent trivial cycles.
            if steps.len() >= 2 && steps[steps.len() - 2] == next {
                break;
            }
            steps.push(next);
            visited += 1;
            current = next;
            if current == self.goal {
                return Ok(SearchResult::found(Path::from_steps(steps)?, visited));
            }
        }

        if current == self.goal {
            Ok(SearchResult::found(Path::from_steps(steps)?, visited))
        } else {
            Ok(SearchResult::not_found(visited))
        }
    }
}

/// Error when building a flow field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowFieldBuildError {
    message: String,
}

impl FlowFieldBuildError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for FlowFieldBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for FlowFieldBuildError {}

fn ensure_uniform_costs(grid: &Grid) -> Result<(), FlowFieldBuildError> {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let p = Point::new(x, y);
            if let Some(cost) = grid.traversal_cost(p)
                && cost != 1
            {
                return Err(FlowFieldBuildError::new(format!(
                    "flow field v0 supports only uniform cost; cell ({x},{y}) has cost {cost}"
                )));
            }
        }
    }
    Ok(())
}

// --- Story pack ---

/// Loaded flow-field story pack (same-goal multi-agent scenarios).
#[derive(Debug, Clone)]
pub struct FlowFieldStoryPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<FlowFieldScenario>,
}

/// One map + goal + agent start list for flow amortization evidence.
#[derive(Debug, Clone)]
pub struct FlowFieldScenario {
    pub scenario_id: String,
    pub family: String,
    pub map_id: String,
    pub width: usize,
    pub height: usize,
    pub goal: Point,
    pub agent_starts: Vec<Point>,
    pub grid: Grid,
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
pub fn load_flow_field_story_pack() -> Result<FlowFieldStoryPack, Box<dyn Error>> {
    let manifest: FlowPackManifest = toml::from_str(FLOW_FIELD_PACK)?;
    if manifest.format_version != 1 {
        return Err(format!(
            "unexpected flow field pack format version: {}",
            manifest.format_version
        )
        .into());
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

fn materialize_flow_scenario(spec: FlowScenarioSpec) -> Result<FlowFieldScenario, Box<dyn Error>> {
    if spec.agent_starts.is_empty() {
        return Err(format!(
            "flow scenario '{}' needs at least one agent start",
            spec.scenario_id
        )
        .into());
    }
    let mut grid = Grid::new(spec.width, spec.height)?;
    match spec.generator.as_str() {
        "open-field" => {}
        "warehouse-aisles" => {
            let aisle = spec.aisle_spacing.ok_or("aisle_spacing required")?;
            let cross = spec
                .cross_aisle_spacing
                .ok_or("cross_aisle_spacing required")?;
            for shelf_x in (aisle..spec.width.saturating_sub(1)).step_by(aisle) {
                for y in 0..spec.height {
                    if y % cross == 0 || y + 1 == spec.height {
                        continue;
                    }
                    let _ = grid.set_cell(Point::new(shelf_x, y), Cell::Blocked);
                }
            }
        }
        "rooms-and-corridors" => {
            let spacing = spec.partition_spacing.ok_or("partition_spacing required")?;
            let gap = spec.gap_width.unwrap_or(1);
            // Vertical partitions with a gap.
            for wall_x in (spacing..spec.width).step_by(spacing) {
                let gap_start = spec.height / 2;
                for y in 0..spec.height {
                    if (gap_start..gap_start + gap).contains(&y) {
                        continue;
                    }
                    let _ = grid.set_cell(Point::new(wall_x, y), Cell::Blocked);
                }
            }
            // Horizontal partitions with a gap.
            for wall_y in (spacing..spec.height).step_by(spacing) {
                let gap_start = spec.width / 2;
                for x in 0..spec.width {
                    if (gap_start..gap_start + gap).contains(&x) {
                        continue;
                    }
                    let _ = grid.set_cell(Point::new(x, wall_y), Cell::Blocked);
                }
            }
        }
        other => {
            return Err(format!(
                "unsupported flow generator '{other}' on {}",
                spec.scenario_id
            )
            .into());
        }
    }

    let goal = Point::new(spec.goal[0], spec.goal[1]);
    if !grid.is_walkable(goal) {
        return Err(format!("goal not walkable on {}", spec.scenario_id).into());
    }
    let agent_starts: Vec<Point> = spec
        .agent_starts
        .iter()
        .map(|p| Point::new(p[0], p[1]))
        .collect();
    for (i, start) in agent_starts.iter().enumerate() {
        if !grid.is_walkable(*start) {
            return Err(format!("agent_starts[{i}] not walkable on {}", spec.scenario_id).into());
        }
    }

    // Reachability: every agent must reach goal via BFS existence (build will mark).
    let field = FlowFieldBuilder::new().preprocess(&grid, goal)?;
    for start in &agent_starts {
        if field.integration_at(*start).is_none() {
            return Err(format!(
                "agent at {:?} cannot reach goal on {}",
                start, spec.scenario_id
            )
            .into());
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
        assert_eq!(path.stats.path_cost, Some(8));
    }

    #[test]
    fn sample_path_reaches_goal_like_astar_on_open_field() {
        let grid = Grid::new(8, 8).unwrap();
        let goal = Point::new(7, 0);
        let start = Point::new(0, 7);
        let field = FlowFieldBuilder::new().preprocess(&grid, goal).unwrap();
        let flow = field.sample_path(start).unwrap();
        let astar = AStar.search(&grid, SearchRequest::new(start, goal));
        assert!(flow.is_found() && astar.is_found());
        assert_eq!(flow.stats.path_cost, astar.stats.path_cost);
    }

    #[test]
    fn rejects_non_uniform_traversal_costs() {
        let mut grid = Grid::new(4, 4).unwrap();
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 2), Ok(true));
        let err = FlowFieldBuilder::new()
            .preprocess(&grid, Point::new(0, 0))
            .unwrap_err();
        assert!(err.message().contains("uniform"));
    }
}
