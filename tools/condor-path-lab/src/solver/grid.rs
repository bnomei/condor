//! One-shot grid Pathfinder adapters.
//!
//! Covers A*, BFS, bidirectional BFS, Dijkstra, JPS, and RSR. Prepared grids,
//! flow fields, any-angle, MAPF, and replanners live in sibling modules.

use std::collections::BTreeMap;

use condor_grid::{
    AStar, Bfs, BidirectionalBfs, Dijkstra, JumpPointSearch, Pathfinder,
    RectangularSymmetryReduction, SearchRequest,
};

use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    grid_route_points,
};
use crate::projection::GridProjection;

/// Runs one discrete grid Pathfinder once per Agent→Goal pair.
///
/// Applies `settings.budget_expansions` when set. Returns integer traversal or
/// hop cost depending on the descriptor. Does not touch session caches.
pub fn run_grid_one_shot(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, _)) => {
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
        Ok(outcome) if outcome.is_found() => {
            let path = outcome.path().expect("found path");
            let visits = outcome.visited_nodes();
            AgentOutcome::Found {
                route: grid_route_points(path),
                cost: PathCostValue::Int(path.cost() as u64),
                visits,
            }
        }
        Ok(outcome) => AgentOutcome::NoPath {
            visits: outcome.visited_nodes(),
        },
        Err(err) => AgentOutcome::Error {
            stage: "search".into(),
            message: err.to_string(),
        },
    }
}
