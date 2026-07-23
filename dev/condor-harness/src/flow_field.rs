//! Flow-field story corpus adapters for multi-agent same-goal amortization evidence.
//!
//! Loads `fixtures/grid/flow-field-story.toml`, materializes deterministic grids via
//! [`crate::grid::generators`], and re-exports the public flow-field runtime surface from
//! `condor_grid`. Thesis rows encode expected amortization wins; anti-thesis rows guard
//! against false positives.
//!
//! Do not place Criterion capture or scorecard rows here — story execution lives in tests /
//! story gates; bench catalogs only cite coverage.

pub use condor_grid::flow_field::*;

use serde::Deserialize;

use crate::{CorpusError as ArtifactDataError, CorpusError as ArtifactLoadError};
use condor_grid::{Grid, Point};

const FLOW_FIELD_PACK: &str = include_str!("../fixtures/grid/flow-field-story.toml");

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

/// Loads `fixtures/grid/flow-field-story.toml`.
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
            crate::grid::generators::apply_warehouse_aisles(&mut grid, aisle, cross)?;
        }
        "rooms-and-corridors" => {
            let spacing = spec.partition_spacing.ok_or_else(|| {
                ArtifactDataError::missing_required_field(
                    spec.scenario_id.clone(),
                    "partition_spacing",
                )
            })?;
            let gap = spec.gap_width.unwrap_or(1);
            crate::grid::generators::apply_rooms_and_corridors(&mut grid, spacing, gap)?;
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
    for start in &agent_starts {
        if !grid.is_walkable(*start) {
            return Err(ArtifactDataError::out_of_bounds(
                spec.scenario_id.clone(),
                "agent_starts",
                crate::ArtifactContractLocation::row_column(start.y, start.x),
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
    use condor_grid::{AStar, GridSearchError, Pathfinder, SearchRequest};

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
