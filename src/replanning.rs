use crate::{
    grid::{Cell, Grid},
    point::Point,
    search::{SearchRequest, SearchResult},
};
use serde::Deserialize;

pub trait GridReplanner {
    fn name(&self) -> &'static str;

    /// Initialize the replanner with an initial grid and request.
    /// This is typically a cold start search.
    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult;

    /// Inform the replanner that a cell's walkability has changed.
    fn update_cell(&mut self, point: Point, cell: Cell);

    /// Inform the replanner that a cell's traversal cost has changed.
    fn update_cost(&mut self, point: Point, cost: usize);

    /// Re-calculate the shortest path based on the updated grid.
    /// This should reuse prior search state to be more efficient than a full re-search.
    fn replan(&mut self) -> SearchResult;
}

pub fn load_replan_trace_pack() -> Result<UpdateTrace, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/replan_trace_pack_v0.toml");
    let pack: UpdateTrace = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected replan trace-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    Ok(pack)
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTrace {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<ReplanTrace>,
}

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

#[derive(Debug, Clone, Deserialize)]
pub struct TraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    pub expected_cost: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CellUpdate {
    pub point: [usize; 2],
    pub cell: ReplanCellKind,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CostUpdate {
    pub point: [usize; 2],
    pub cost: usize,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReplanCellKind {
    Open,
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
