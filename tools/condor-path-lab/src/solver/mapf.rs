//! MAPF starter planner adapter.
//!
//! Joint multi-Agent batch on the projected occupancy grid. Partial plans keep
//! first-arrival routes; unplanned Agents expose their authored start only at
//! turn zero without inventing a route or goal hold.

use std::collections::BTreeMap;

use condor_grid::{MapfAgent, MapfProblem, MapfStarterPlanner, MapfStarterPlannerOutcome};

use super::{AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings};
use crate::playback::RoutePoint;
use crate::projection::GridProjection;

/// Plans all valid Agent→Goal pairs together via [`MapfStarterPlanner`].
///
/// Uses `settings.mapf_objective` and `mapf_max_timesteps`. On failure, agents
/// present in a partial plan become [`AgentOutcome::Partial`]; agents absent
/// from the plan become Error with a [`super::RunReport::stationary_starts`] entry.
/// Expansion budget is not applied (public MAPF API has no budget slot).
pub fn run_mapf(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
) -> Result<super::RunReport, String> {
    let mut agents_in = Vec::new();
    let mut order = Vec::new();
    let mut errors = BTreeMap::new();

    for (agent_iid, pair) in pairs {
        match pair {
            Err(msg) => {
                errors.insert(
                    agent_iid.clone(),
                    AgentOutcome::Error {
                        stage: "assignment".into(),
                        message: msg.clone(),
                    },
                );
            }
            Ok((start, goal, _)) => {
                agents_in.push(MapfAgent::new(agent_iid.clone(), *start, *goal));
                order.push(agent_iid.clone());
            }
        }
    }

    if agents_in.is_empty() {
        return Ok(super::RunReport {
            solver: desc.id,
            shared_preview: None,
            outcome: super::BatchRunOutcome::AllFailed,
            agents: errors,
            solve_ms: 0.0,
            native_notes: vec!["no valid MAPF agents".into()],
            budget_disclosure: None,
            mapf_makespan: None,
            mapf_sum_of_costs: None,
            mapf_failed: true,
            mapf_failure_reason: Some("no valid agents".into()),
            stationary_starts: BTreeMap::new(),
            preparation_ms: None,
            replanning_ms: None,
            input_revision: 0,
            assignment_revision: 0,
            surface_key: None,
            case_selection: super::CaseSelection::default(),
            pack_id: None,
            harness_kind: None,
            level_identifier: None,
        });
    }

    let problem = MapfProblem {
        problem_id: "path-lab".into(),
        grid: projection.grid.clone(),
        agents: agents_in,
        objective: settings.mapf_objective,
    };
    let planner = MapfStarterPlanner::new(settings.mapf_max_timesteps);
    let result = planner.plan(&problem);

    let mut agents = errors;
    let (failed, reason, plan, metrics) = match &result.outcome {
        MapfStarterPlannerOutcome::Solved { plan, validation } => {
            (false, None, plan, validation.metrics)
        }
        MapfStarterPlannerOutcome::Failed {
            reason,
            partial_plan,
        } => (
            true,
            Some(format!("{reason:?}")),
            partial_plan,
            // The public validator deliberately reports metrics for the
            // returned planned subset, even when other agents are missing.
            problem.validate_plan(partial_plan).metrics,
        ),
    };

    let mut stationary_starts = BTreeMap::new();
    let planned: BTreeMap<&str, _> = plan
        .agent_paths
        .iter()
        .map(|p| (p.agent_id.as_str(), p))
        .collect();

    for agent_id in &order {
        if let Some(path) = planned.get(agent_id.as_str()) {
            let goal = problem
                .agents
                .iter()
                .find(|agent| agent.agent_id == *agent_id)
                .expect("MAPF plan references a problem agent")
                .goal;
            // Starter plans are padded to the configured horizon. Playback and
            // user-facing metrics are first-arrival based, so do not turn that
            // implementation detail into hundreds of fake route turns.
            let end = path
                .positions
                .iter()
                .position(|point| *point == goal)
                .map(|index| index + 1)
                .unwrap_or(path.positions.len());
            let route: Vec<RoutePoint> = path.positions[..end]
                .iter()
                .enumerate()
                .map(|(turn, p)| RoutePoint::grid(turn, p.x, p.y))
                .collect();
            let moves = route.len().saturating_sub(1) as u64;
            if failed {
                agents.insert(
                    agent_id.clone(),
                    AgentOutcome::Partial {
                        route,
                        cost: PathCostValue::Int(moves),
                        visits: 0,
                        reason: reason.clone().unwrap_or_else(|| "partial-plan".into()),
                    },
                );
            } else {
                agents.insert(
                    agent_id.clone(),
                    AgentOutcome::Found {
                        route,
                        cost: PathCostValue::Int(moves),
                        visits: Some(0),
                    },
                );
            }
        } else {
            // The returned partial plan contains no route for this Agent. Keep
            // its authored start as the turn-zero error sample only.
            let start = problem
                .agents
                .iter()
                .find(|agent| agent.agent_id == *agent_id)
                .expect("MAPF order comes from problem agents")
                .start;
            stationary_starts.insert(agent_id.clone(), RoutePoint::grid(0, start.x, start.y));
            agents.insert(
                agent_id.clone(),
                AgentOutcome::Error {
                    stage: "mapf".into(),
                    message: reason.clone().unwrap_or_else(|| "agent not in plan".into()),
                },
            );
        }
    }

    let found = agents
        .values()
        .filter(|o| matches!(o, AgentOutcome::Found { .. }))
        .count();
    let total = agents.len();
    let outcome = if failed && !agents.values().any(|outcome| outcome.route().is_some()) {
        super::BatchRunOutcome::AllFailed
    } else if failed {
        super::BatchRunOutcome::Mixed
    } else if found == total {
        super::BatchRunOutcome::AllFound
    } else {
        super::BatchRunOutcome::Mixed
    };

    Ok(super::RunReport {
        solver: desc.id,
        shared_preview: None,
        outcome,
        agents,
        solve_ms: 0.0,
        native_notes: vec![format!("objective={}", settings.mapf_objective.slug())],
        budget_disclosure: None,
        mapf_makespan: Some(metrics.makespan),
        mapf_sum_of_costs: Some(metrics.sum_of_costs as u64),
        mapf_failed: failed,
        mapf_failure_reason: reason,
        stationary_starts,
        preparation_ms: None,
        replanning_ms: None,
        input_revision: 0,
        assignment_revision: 0,
        surface_key: None,
        case_selection: super::CaseSelection::default(),
        pack_id: None,
        harness_kind: None,
        level_identifier: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::all_descriptors;
    use condor_grid::{GridBuilder, Point};

    #[test]
    fn partial_plan_uses_first_arrival_metrics_without_inventing_a_hold() {
        let projection = GridProjection {
            grid: GridBuilder::new(3, 1).build().expect("grid"),
            width: 3,
            height: 1,
            unit_cost_only: true,
        };
        let pairs = vec![
            (
                "agent-a".to_string(),
                Ok((Point::new(0, 0), Point::new(1, 0), "goal-a".to_string())),
            ),
            (
                "agent-b".to_string(),
                Ok((Point::new(2, 0), Point::new(1, 0), "goal-b".to_string())),
            ),
        ];
        let desc = all_descriptors()
            .iter()
            .find(|desc| desc.id.0 == "grid-mapf-starter")
            .expect("MAPF descriptor");
        let report = run_mapf(
            desc,
            &projection,
            &pairs,
            &SolverSettings {
                mapf_max_timesteps: 8,
                ..SolverSettings::default()
            },
        )
        .expect("planner result");

        assert!(report.mapf_failed);
        assert_eq!(report.mapf_makespan, Some(1));
        assert_eq!(report.mapf_sum_of_costs, Some(1));
        assert_eq!(
            report
                .agents
                .get("agent-a")
                .and_then(AgentOutcome::route)
                .map(|route| route.len()),
            Some(2)
        );
        let timeline = report.to_timeline();
        assert_eq!(timeline.final_turn, 1);
        assert_eq!(timeline.position_at("agent-b", 1), None);
    }
}
