//! Rerouting named MAPF orders around one hypothetical cell closure.
//! Repair requires a complete starter plan on the unedited grid in Agent iid
//! order. Only `Ok(None)` from `reroute_after_closure` rules out repair by the
//! deadline; a starter failure or refusal does not.

use condor_grid::{
    MapfAgent, MapfObjective, MapfPlan, MapfProblem, MapfStarterPlanner,
    MapfStarterPlannerFailure as Failure, MapfStarterPlannerOutcome, RerouteError,
    reroute_after_closure,
};

use super::{
    AgentOutcome, AgentPair, BTreeMap, Decision, Grid, Point, Preview, RouteQuality, RunReport,
    Serialize, SolverId, batch_from_agents, directions, route_points,
};
use crate::document::{AssignmentState, ResolvedGoal};

pub const REROUTE_HELP: &str = "reroute H X,Y · fewest changed orders
starter-vertex-conflict: reroute 4 1,1
× closes at 0 through H. No endpoints.
Starter issues in Agent iid order.
< > courier · issued → repaired · . wait
Space plays repair · Timeline h/l steps
Starter failure or refusal = unknown.
Impossible applies only at this deadline.
One JointMapf case, explicit Goal links.
2–64 Agents, ≤64 Goals, 16384 cells,
H ≤256, ≤1048576 cell-ticks incl. 0.
No budgets. P clear removes the preview.";

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Order {
    pub iid: String,
    goal_iid: String,
    pub start: [usize; 2],
    goal: [usize; 2],
    pub issued: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repaired: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
enum Resolution {
    Repaired {
        changed_ids: Vec<String>,
    },
    Impossible,
    IssueFailed {
        agent_iid: Option<String>,
        reason: &'static str,
    },
    InvalidClosure,
    Refused {
        reason: String,
    },
}

/// Issued orders and the outcome of closing one cell through the horizon.
/// Direct hits identify tracks crossing the cell; the minimum-change repair
/// can also alter other tracks. Only repaired tracks are played.
#[derive(Debug, Clone, Serialize)]
pub struct Closure {
    horizon: usize,
    pub(crate) closed: [usize; 2],
    pub(crate) orders: Vec<Order>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) direct_hits: Option<Vec<String>>,
    #[serde(flatten)]
    result: Resolution,
}

impl Closure {
    pub(super) fn quality(&self) -> RouteQuality {
        match self.result {
            Resolution::Repaired { .. } => RouteQuality::Found,
            Resolution::Impossible => RouteQuality::NoPath,
            _ => RouteQuality::Error,
        }
    }

    pub(super) fn summary(&self) -> String {
        let [x, y] = self.closed;
        let outcome = match &self.result {
            Resolution::Repaired { changed_ids } => format!(
                "{} hit · {}/{} changed",
                self.direct_hits.as_ref().unwrap().len(),
                changed_ids.len(),
                self.orders.len()
            ),
            Resolution::Impossible => "impossible".into(),
            Resolution::IssueFailed { .. } => "starter failed".into(),
            Resolution::InvalidClosure => "invalid closure".into(),
            Resolution::Refused { .. } => "refused".into(),
        };
        format!("{outcome} · H{} ×{x},{y}", self.horizon)
    }

    pub(crate) fn detail(&self) -> String {
        match &self.result {
            Resolution::Repaired { .. } => "< > courier · Space play · R tracks".into(),
            Resolution::Impossible => "No repair by H · < > issued orders".into(),
            Resolution::IssueFailed { agent_iid, reason } => match agent_iid {
                Some(id) => format!("{id:.8}: {reason}"),
                None => (*reason).into(),
            },
            Resolution::Refused { reason } => reason.clone(),
            Resolution::InvalidClosure => "Choose an open non-endpoint tile".into(),
        }
    }
}

fn issue(problem: &MapfProblem, horizon: usize, closed: Point) -> Result<MapfPlan, Resolution> {
    // Apply the repair's cell-time limit before allocating a starter plan.
    if horizon > 256 || problem.grid.cell_count() > 1_048_576 / (horizon + 1) {
        return Err(Resolution::Refused {
            reason: "Limit H 256 and 1048576 cell-ticks".into(),
        });
    }
    if !problem.grid.is_walkable(closed)
        || problem
            .agents
            .iter()
            .any(|a| closed == a.start || closed == a.goal)
    {
        return Err(Resolution::InvalidClosure);
    }
    match MapfStarterPlanner::new(horizon).plan(problem).outcome {
        MapfStarterPlannerOutcome::Failed { reason, .. } => {
            let (agent_iid, reason) = match reason {
                Failure::InvalidStart { agent_id, .. } => (Some(agent_id), "invalid start"),
                Failure::InvalidGoal { agent_id, .. } => (Some(agent_id), "invalid goal"),
                Failure::StartReserved { agent_id, .. } => (Some(agent_id), "start reserved"),
                Failure::NoPathWithinHorizon { agent_id, .. } => {
                    (Some(agent_id), "starter missed deadline")
                }
                Failure::UnvalidatedPlan { .. } => (None, "starter plan failed validation"),
            };
            Err(Resolution::IssueFailed { agent_iid, reason })
        }
        MapfStarterPlannerOutcome::Solved { mut plan, .. } => {
            // MapfPlan permits any storage order. Match the replacement's problem order.
            plan.agent_paths
                .sort_unstable_by(|a, b| a.agent_id.cmp(&b.agent_id));
            Ok(plan)
        }
    }
}

pub(super) fn run(
    grid: Grid,
    mut pairs: Vec<AgentPair>,
    state: &AssignmentState,
    horizon: usize,
    closed: Point,
    solver: SolverId,
) -> Result<RunReport, String> {
    pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    if pairs.windows(2).any(|p| p[0].0 == p[1].0) {
        return Err("duplicate Agent iid".into());
    }
    let mut agents = Vec::new();
    for (iid, pair) in pairs {
        let (start, goal, _) = pair.map_err(|e| format!("Agent {iid}: {e}"))?;
        if !matches!(state.resolved.get(&iid), Some(ResolvedGoal::Explicit(_))) {
            return Err(format!("need an explicit Goal link for Agent {iid}"));
        }
        agents.push(MapfAgent::new(iid, start, goal));
    }
    let problem = MapfProblem {
        problem_id: "path-lab".into(),
        grid,
        agents,
        objective: MapfObjective::SumOfCosts,
    };
    let input = format!("reroute {horizon} {},{}", closed.x, closed.y);
    let preview = |decision| Preview::new(&input, decision);
    let mut outcomes = BTreeMap::new();
    let mut orders = Vec::new();
    let mut direct_hits = None;
    let mut selected = 0;
    let result = match issue(&problem, horizon, closed) {
        Err(failure) => failure,
        Ok(plan) => {
            let mut hits = Vec::new();
            for path in &plan.agent_paths {
                let iid = &path.agent_id;
                let start = path.positions[0];
                let goal = path.positions.last().unwrap();
                if path.positions.contains(&closed) {
                    if hits.is_empty() {
                        selected = orders.len();
                    }
                    hits.push(iid.clone());
                }
                orders.push(Order {
                    iid: iid.clone(),
                    goal_iid: state.resolved[iid].goal_iid().unwrap().into(),
                    start: [start.x, start.y],
                    goal: [goal.x, goal.y],
                    issued: directions(&path.positions),
                    repaired: None,
                });
            }
            let result = match reroute_after_closure(&problem, &plan, horizon, closed) {
                Ok(Some(repair)) => {
                    for (order, path) in orders.iter_mut().zip(repair.plan.agent_paths) {
                        let iid = path.agent_id;
                        debug_assert_eq!(order.iid, iid);
                        order.repaired = Some(directions(&path.positions));
                        let decision = Decision::Order {
                            direct_hit: hits.contains(&iid),
                            changed: repair.changed_ids.contains(&iid),
                        };
                        outcomes.insert(
                            iid,
                            AgentOutcome::Preview {
                                preview: preview(decision),
                                route: route_points(&path.positions),
                            },
                        );
                    }
                    Resolution::Repaired {
                        changed_ids: repair.changed_ids,
                    }
                }
                Ok(None) => Resolution::Impossible,
                Err(RerouteError::Invalid) => {
                    // The closure was already checked. Do not present a rejected
                    // baseline as a valid issue or as an impossibility proof.
                    orders.clear();
                    selected = 0;
                    Resolution::IssueFailed {
                        agent_iid: None,
                        reason: "invalid starter schedule",
                    }
                }
                Err(error) => Resolution::Refused {
                    reason: error.to_string(),
                },
            };
            direct_hits = (!orders.is_empty()).then_some(hits);
            result
        }
    };
    let closure = Closure {
        horizon,
        closed: [closed.x, closed.y],
        orders,
        direct_hits,
        result,
    };
    if outcomes.is_empty() {
        for agent in problem.agents {
            let outcome = match &closure.result {
                Resolution::Impossible => AgentOutcome::Preview {
                    preview: preview(Decision::NoPath),
                    route: vec![],
                },
                Resolution::Refused { reason } => AgentOutcome::Preview {
                    preview: preview(Decision::Refused {
                        reason: reason.clone(),
                    }),
                    route: vec![],
                },
                _ => AgentOutcome::Error {
                    stage: closure.summary(),
                    message: closure.detail(),
                },
            };
            outcomes.insert(agent.agent_id, outcome);
        }
    }
    let mut report = batch_from_agents(solver, outcomes, vec![]);
    let mut shared = preview(Decision::Reroute(Box::new(closure)));
    shared.selected = selected;
    report.shared_preview = Some(shared);
    Ok(report)
}
