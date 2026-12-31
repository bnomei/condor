//! One-shot Theta*, Lazy Theta*, and Anya queries in continuous grid coordinates.
//! Registry dispatch checks the snapped cells for walkability before this adapter
//! reads each endpoint's `PlanarX` and `PlanarY` or falls back to its cell center.

use std::collections::BTreeMap;

use condor_grid::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, LazyThetaStar, Point2, ThetaStar,
};

use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    planar_endpoint, planar_route_points,
};
use crate::document::ActiveSurface;
use crate::projection::GridProjection;

/// Searches each valid pair with its own expansion budget and reports Euclidean
/// length in grid units. Assignment and search errors stay with the Agent;
/// dispatching an unsupported descriptor aborts the batch.
pub fn run_any_angle(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    surface: &ActiveSurface,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, goal_iid)) => {
                let start_pt = entity_planar_or_center(surface, agent_iid, *start);
                let goal_pt = entity_planar_or_center(surface, goal_iid, *goal);
                let request = AnyAngleSearchRequest::new(start_pt, goal_pt).with_budget(
                    settings.budget_expansions.map_or(
                        condor_grid::SearchBudget::UNLIMITED,
                        condor_grid::SearchBudget::max_expansions,
                    ),
                );
                let result = match desc.id.0 {
                    "any-angle-theta-star" => ThetaStar.search(&projection.grid, request),
                    "any-angle-lazy-theta-star" => LazyThetaStar.search(&projection.grid, request),
                    "any-angle-anya" => Anya.search(&projection.grid, request),
                    other => {
                        return Err(format!("not an any-angle one-shot solver: {other}"));
                    }
                };
                match result {
                    Ok(outcome) if outcome.is_found() => {
                        let path = outcome.path().expect("found");
                        AgentOutcome::Found {
                            route: planar_route_points(path.points()),
                            cost: PathCostValue::Float(path.cost()),
                            visits: Some(outcome.visited_nodes()),
                        }
                    }
                    Ok(outcome) => AgentOutcome::NoPath {
                        visits: Some(outcome.visited_nodes()),
                    },
                    Err(err) => AgentOutcome::Error {
                        stage: "search".into(),
                        message: err.to_string(),
                    },
                }
            }
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(desc.id, agents, vec![]))
}

fn entity_planar_or_center(
    surface: &ActiveSurface,
    entity_iid: &str,
    cell: condor_grid::Point,
) -> Point2 {
    if let Some(entity) = surface.entities.iter().find(|e| e.iid == entity_iid)
        && let Some((x, y)) = planar_endpoint(entity)
    {
        return Point2::new(x, y);
    }
    Point2::new(cell.x as f64 + 0.5, cell.y as f64 + 0.5)
}
