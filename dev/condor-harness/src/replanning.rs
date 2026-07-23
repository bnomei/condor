//! Replanning corpus adapters: discrete traces, story packs, and interpolated families.
//!
//! Embedded TOML under `fixtures/grid/replanning/` materializes into step-ordered update
//! traces for discrete and interpolated replanners. Story packs add thesis/anti-thesis
//! families; interpolated packs share structure across fixed-goal, moving-goal, partial-path,
//! and fallback variants (type aliases pin the shared shapes).
//!
//! # Artifact contract
//!
//! All packs require `format_version == 1`. Story pack enforces a minimum trace count.
//! Loaders return [`crate::CorpusError`]; they do not execute replanners or write capture
//! reports. Capture surface catalogization lives in `condor_bench::replanning_capture_catalog`.

pub use condor_grid::replanning::*;

use serde::Deserialize;

use crate::{CorpusError as ArtifactDataError, CorpusError as ArtifactLoadError};
use condor_core::Point2;
use condor_grid::{Cell, Grid, Point, SearchRequest};

/// Loads the discrete replan smoke pack (`discrete-traces.toml`).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format version is unsupported.
pub fn load_replan_trace_pack() -> Result<UpdateTrace, ArtifactLoadError> {
    const ARTIFACT: &str = "replan trace pack";
    let manifest = include_str!("../fixtures/grid/replanning/discrete-traces.toml");
    let pack: UpdateTrace =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Story-scale replan pack with thesis and anti-thesis families.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed, its version is
/// unsupported, or the story corpus is incomplete.
pub fn load_replan_story_pack() -> Result<StoryReplanPack, ArtifactLoadError> {
    const ARTIFACT: &str = "replan story pack";
    let manifest = include_str!("../fixtures/grid/replanning/story-corpus.toml");
    let pack: StoryReplanPack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    if pack.traces.len() < 12 {
        return Err(ArtifactLoadError::invalid_replanning(
            ARTIFACT,
            "traces",
            pack.traces.len(),
        ));
    }
    Ok(pack)
}

/// Embedded discrete replan pack: shared dimensions and ordered update steps.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTrace {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<ReplanTrace>,
}

/// One discrete replan scenario: initial map, start/goal, and stepped deltas.
#[derive(Debug, Clone, Deserialize)]
pub struct ReplanTrace {
    pub trace_id: String,
    pub width: usize,
    pub height: usize,
    pub initial_start: [usize; 2],
    pub initial_goal: [usize; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<TraceStep>,
}

/// Discriminating replan story corpus (local-block vs rewrite / tiny).
#[derive(Debug, Clone, Deserialize)]
pub struct StoryReplanPack {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<StoryReplanTrace>,
}

/// Story-tagged replan trace with family, role, and generator metadata.
#[derive(Debug, Clone, Deserialize)]
pub struct StoryReplanTrace {
    pub trace_id: String,
    pub family: String,
    pub role: String,
    #[serde(default = "default_true")]
    pub thesis: bool,
    #[serde(default = "default_open_field")]
    pub generator: String,
    pub width: usize,
    pub height: usize,
    pub start: [usize; 2],
    pub goal: [usize; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<TraceStep>,
}

fn default_true() -> bool {
    true
}

fn default_open_field() -> String {
    "open-field".to_string()
}

impl StoryReplanTrace {
    /// Materialize the initial grid for this story trace.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactLoadError`] when dimensions or an initially blocked
    /// point violate the grid contract.
    pub fn initial_grid(&self) -> Result<Grid, ArtifactLoadError> {
        let mut grid = Grid::new(self.width, self.height)
            .map_err(|error| ArtifactLoadError::replanning(error.into()))?;
        for point in &self.initial_blocked {
            let p = Point::new(point[0], point[1]);
            grid.set_cell(p, Cell::Blocked)
                .map_err(|error| ArtifactLoadError::replanning(error.into()))?;
        }
        Ok(grid)
    }

    /// Builds the initial integer start/goal request for this story trace.
    #[must_use]
    pub fn request(&self) -> SearchRequest {
        SearchRequest::new(
            Point::new(self.start[0], self.start[1]),
            Point::new(self.goal[0], self.goal[1]),
        )
    }
}

/// One replan step: optional cell/cost deltas and an optional expected path cost.
#[derive(Debug, Clone, Deserialize)]
pub struct TraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    pub expected_cost: Option<usize>,
}

/// Walkability change applied between replan steps.
#[derive(Debug, Clone, Deserialize)]
pub struct CellUpdate {
    pub point: [usize; 2],
    pub cell: ReplanCellKind,
}

/// Per-cell traversal cost change applied between replan steps.
#[derive(Debug, Clone, Deserialize)]
pub struct CostUpdate {
    pub point: [usize; 2],
    pub cost: usize,
}

/// TOML/JSON encoding of open vs blocked cells in replan fixtures.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReplanCellKind {
    /// Walkable cell.
    Open,
    /// Non-walkable cell.
    Blocked,
}

impl From<ReplanCellKind> for Cell {
    fn from(kind: ReplanCellKind) -> Self {
        match kind {
            ReplanCellKind::Open => Cell::Open,
            ReplanCellKind::Blocked => Cell::Blocked,
        }
    }
}

/// Loads the fixed-goal interpolated replan baseline pack (`baseline-traces.toml`).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_replan_trace_pack()
-> Result<InterpolatedUpdateTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated replan trace pack";
    let manifest = include_str!("../fixtures/grid/replanning/baseline-traces.toml");
    let pack: InterpolatedUpdateTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Loads the embedded moving-goal interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_moving_goal_replan_trace_pack()
-> Result<InterpolatedMovingGoalTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated moving-goal replan trace pack";
    let manifest = include_str!("../fixtures/grid/replanning/moving-goal-traces.toml");
    let pack: InterpolatedMovingGoalTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Loads the embedded partial-path interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_partial_path_replan_trace_pack()
-> Result<InterpolatedPartialPathTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated partial-path replan trace pack";
    let manifest = include_str!("../fixtures/grid/replanning/partial-path-traces.toml");
    let pack: InterpolatedPartialPathTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Loads the embedded fallback interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_fallback_replan_trace_pack()
-> Result<InterpolatedFallbackTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated fallback replan trace pack";
    let manifest = include_str!("../fixtures/grid/replanning/fallback-traces.toml");
    let pack: InterpolatedFallbackTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Fixed-goal interpolated replan pack with a shared cost model and traces.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedUpdateTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub cost_model: InterpolatedTraversalCostModel,
    pub traces: Vec<InterpolatedReplanTrace>,
}

/// One fixed-goal interpolated replan scenario with fractional endpoints.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedReplanTrace {
    pub trace_id: String,
    pub width: usize,
    pub height: usize,
    pub initial_start: [f64; 2],
    pub initial_goal: [f64; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<InterpolatedTraceStep>,
}

impl InterpolatedReplanTrace {
    /// Builds the initial fractional start/goal request for this fixed-goal trace.
    #[must_use]
    pub fn request(&self) -> InterpolatedSearchRequest {
        InterpolatedSearchRequest::new(
            Point2::new(self.initial_start[0], self.initial_start[1]),
            Point2::new(self.initial_goal[0], self.initial_goal[1]),
        )
    }
}

/// One fixed-goal interpolated step with expected kind, cost, and witness path.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedTraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    pub expected_kind: InterpolatedExpectedKind,
    pub expected_cost: Option<f64>,
    #[serde(default)]
    pub witness_path: Vec<[f64; 2]>,
}

impl InterpolatedTraceStep {
    /// Materializes the fixture witness polyline as continuous points.
    #[must_use]
    pub fn witness_points(&self) -> Vec<Point2> {
        self.witness_path
            .iter()
            .map(|point| Point2::new(point[0], point[1]))
            .collect()
    }
}

/// Moving-goal interpolated replan pack (shared layout with partial/fallback packs).
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub cost_model: InterpolatedTraversalCostModel,
    pub traces: Vec<InterpolatedMovingGoalTrace>,
}

/// Partial-path pack reuses the moving-goal fixture shape with different expectations.
pub type InterpolatedPartialPathTracePack = InterpolatedMovingGoalTracePack;
/// Alias for a partial-path scenario row.
pub type InterpolatedPartialPathTrace = InterpolatedMovingGoalTrace;
/// Alias for a partial-path step row.
pub type InterpolatedPartialPathTraceStep = InterpolatedMovingGoalTraceStep;
/// Fallback pack reuses the moving-goal fixture shape with different expectations.
pub type InterpolatedFallbackTracePack = InterpolatedMovingGoalTracePack;
/// Alias for a fallback scenario row.
pub type InterpolatedFallbackTrace = InterpolatedMovingGoalTrace;
/// Alias for a fallback step row.
pub type InterpolatedFallbackTraceStep = InterpolatedMovingGoalTraceStep;

/// One moving-goal (or shared-shape) interpolated replan scenario.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTrace {
    pub trace_id: String,
    pub width: usize,
    pub height: usize,
    pub initial_start: [f64; 2],
    pub initial_goal: [f64; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<InterpolatedMovingGoalTraceStep>,
}

impl InterpolatedMovingGoalTrace {
    /// Builds the initial fractional start/goal request before any step goal moves.
    #[must_use]
    pub fn request(&self) -> InterpolatedSearchRequest {
        InterpolatedSearchRequest::new(
            Point2::new(self.initial_start[0], self.initial_start[1]),
            Point2::new(self.initial_goal[0], self.initial_goal[1]),
        )
    }
}

/// Moving-goal step: optional goal move, map deltas, expected kind, and witness.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    #[serde(default)]
    pub goal_update: Option<[f64; 2]>,
    pub expected_kind: InterpolatedExpectedKind,
    pub expected_cost: Option<f64>,
    #[serde(default)]
    pub witness_path: Vec<[f64; 2]>,
}

impl InterpolatedMovingGoalTraceStep {
    /// Returns the optional goal move for this step as a continuous point.
    #[must_use]
    pub fn goal_point(&self) -> Option<Point2> {
        self.goal_update
            .map(|point| Point2::new(point[0], point[1]))
    }

    /// Materializes the fixture witness polyline as continuous points.
    #[must_use]
    pub fn witness_points(&self) -> Vec<Point2> {
        self.witness_path
            .iter()
            .map(|point| Point2::new(point[0], point[1]))
            .collect()
    }
}
