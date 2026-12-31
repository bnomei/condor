//! One-shot grid adapters.
//!
//! Covers A*, BFS, bidirectional BFS, Dijkstra, JPS, RSR, and Terrain Skeleton.
//! Session-cached grids, flow fields, any-angle, MAPF, and replanners live in sibling modules.

use std::collections::BTreeMap;

use condor_grid::{
    AStar, Bfs, BidirectionalBfs, Dijkstra, JumpPointSearch, Pathfinder,
    RectangularSymmetryReduction, SearchRequest, TerrainSkeleton,
};

use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    grid_route_points,
};
use crate::projection::GridProjection;

/// Runs one discrete grid search per Agent→Goal pair.
///
/// Pathfinder requests honor `settings.budget_expansions`. Terrain Skeleton
/// borrows this run's projection across all pairs and has no expansion budget.
pub fn run_grid_one_shot(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
) -> Result<super::RunReport, String> {
    let skeleton =
        (desc.id.0 == "grid-terrain-skeleton").then(|| TerrainSkeleton::new(&projection.grid));
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match (pair, &skeleton) {
            (Err(msg), _) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            (Ok((start, goal, _)), Some(view)) => match view.query(*start, *goal) {
                Ok(path) => grid_outcome(path.as_ref(), None),
                Err(err) => AgentOutcome::Error {
                    stage: "search".into(),
                    message: err.to_string(),
                },
            },
            (Ok((start, goal, _)), None) => {
                search_one(desc.id.0, &projection.grid, *start, *goal, settings)
            }
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(desc.id, agents, vec![]))
}

fn search_one(
    id: &str,
    grid: &condor_grid::Grid,
    start: condor_grid::Point,
    goal: condor_grid::Point,
    settings: &SolverSettings,
) -> AgentOutcome {
    let request = match settings.budget_expansions {
        Some(limit) => SearchRequest::new(start, goal)
            .with_budget(condor_grid::SearchBudget::max_expansions(limit)),
        None => SearchRequest::new(start, goal),
    };
    let result = match id {
        "grid-astar" => AStar.search(grid, request),
        "grid-bfs" => Bfs.search(grid, request),
        "grid-bidirectional-bfs" => BidirectionalBfs.search(grid, request),
        "grid-dijkstra" => Dijkstra.search(grid, request),
        "grid-jump-point-search" => JumpPointSearch.search(grid, request),
        "grid-rectangular-symmetry-reduction" => RectangularSymmetryReduction.search(grid, request),
        other => {
            return AgentOutcome::Error {
                stage: "dispatch".into(),
                message: format!("not a one-shot grid solver: {other}"),
            };
        }
    };
    match result {
        Ok(outcome) => grid_outcome(outcome.path(), Some(outcome.visited_nodes())),
        Err(err) => AgentOutcome::Error {
            stage: "search".into(),
            message: err.to_string(),
        },
    }
}

fn grid_outcome(path: Option<&condor_grid::Path>, visits: Option<usize>) -> AgentOutcome {
    match path {
        Some(path) => AgentOutcome::Found {
            route: grid_route_points(path),
            cost: PathCostValue::Int(path.cost() as u64),
            visits,
        },
        None => AgentOutcome::NoPath { visits },
    }
}
