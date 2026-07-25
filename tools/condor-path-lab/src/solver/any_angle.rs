//! Any-angle one-shot adapters (Theta*, Lazy Theta*, Anya).
//!
//! Starts and goals are cell centers in grid coordinates. Prepared any-angle
//! lives under the prepared adapter (`any-angle-prepared`).

use std::collections::BTreeMap;

use condor_grid::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, LazyThetaStar, Point2, ThetaStar,
};

use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    planar_route_points,
};
use crate::projection::GridProjection;

/// Runs a one-shot any-angle Pathfinder for each Agent→Goal on the projected grid.
///
/// Dispatches by descriptor id to Theta*, Lazy Theta*, or Anya. Costs are
/// Euclidean floats; routes use planar (grid-coordinate) points. Honors
/// expansion budget when configured.
pub fn run_any_angle(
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
                let request = AnyAngleSearchRequest::new(
                    Point2::new(start.x as f64 + 0.5, start.y as f64 + 0.5),
                    Point2::new(goal.x as f64 + 0.5, goal.y as f64 + 0.5),
                )
                .with_budget(settings.budget_expansions.map_or(
                    condor_grid::SearchBudget::UNLIMITED,
                    condor_grid::SearchBudget::max_expansions,
                ));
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
                            visits: outcome.visited_nodes(),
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
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(desc.id, agents, vec![]))
}
