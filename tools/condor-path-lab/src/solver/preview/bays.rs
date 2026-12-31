//! Interchangeable Goal previews for one complete `JointMapf` case.
//! The bay pool comes from all Goal entities, independent of named links or
//! seeded assignments. Dates and delayed indices follow ascending Goal iid.

use condor_grid::{BayDelayError, BayDelays, MapfTargetAssignment};

use super::{
    ActiveSurface, AgentOutcome, BTreeMap, CaseSelection, Decision, Grid, Point, Preview, Request,
    RoutePoint, RunReport, Serialize, batch_from_agents, execution_cases,
};
use crate::{
    corpus::{EndpointSpace, ExecutionMode},
    document::{AssignmentState, EntityView},
    projection::grid_point_from_entity,
    solver::{effective_endpoint_space, effective_execution_mode},
};

pub const BAY_HELP: &str = "any = interchangeable, not named orders
assign any   Hop bound only. No walks.
delays any 3 1,1   Horizon then dates
B0,B1,… by Goal iid, inclusive from 0.
starter-wait-required: center,east
1,1 delays east; 1,0 fails; 1,2 no fee.
Final occupant only. +1 tick per delay.
Fewest delays at minimum hops, any tie.
< > bays · Space plays · . waits in JSON
One JointMapf case. All Agents and Goals.
No prices or budgets. Up to 64 per role,
16384 cells, 131072 cell-ticks incl. 0.";

const LIMIT: usize = 64;

pub(super) fn parse<'a>(
    kind: &str,
    mut parts: std::str::SplitWhitespace<'a>,
) -> Result<Request<'a>, String> {
    if parts.next() != Some("any") {
        return Err("use 'any' only for interchangeable Goals".into());
    }
    if kind == "assign" {
        return parts
            .next()
            .is_none()
            .then_some(Request::Assign)
            .ok_or_else(|| "expected assign any".into());
    }
    let usage = "expected delays any H D0,D1,… (unsigned ticks)";
    let tick = |s: &str| {
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(usage);
        }
        s.parse::<usize>().map_err(|_| usage)
    };
    let horizon = tick(parts.next().ok_or(usage)?)?;
    let mut dates = Vec::new();
    for date in parts.next().ok_or(usage)?.split(',') {
        if dates.len() == LIMIT {
            return Err("limit 64 bay dates".into());
        }
        dates.push(tick(date)?);
    }
    if parts.next().is_some() {
        return Err(usage.into());
    }
    Ok(Request::Delays(horizon, dates))
}

pub(super) fn check_level(
    surface: &ActiveSurface,
    state: &AssignmentState,
    selection: &CaseSelection,
) -> Result<(), String> {
    if effective_execution_mode(surface) != ExecutionMode::JointMapf
        || effective_endpoint_space(surface) != EndpointSpace::Cell
    {
        return Err("requires JointMapf with Cell endpoints".into());
    }
    let agents = surface.agents(&state.config);
    let goals = surface.goals(&state.config);
    if surface.int_grid_csv.len() > 16_384 || agents.len() > LIMIT || goals.len() > LIMIT {
        return Err("limit 64 Agents, 64 Goals and 16384 cells".into());
    }
    // Goals are not partitioned by Agent CaseId. Filtering couriers could
    // leave another case's bays available to the selected Agents.
    let cases = execution_cases(surface, &state.config.agent_identifier);
    if !matches!(cases.as_slice(), [case] if case.agent_iids.len() == agents.len()
        && matches!(selection, CaseSelection::One(id) if id == &case.case_id))
        || agents.len() < 2
        || state.config.agent_identifier == state.config.goal_identifier
    {
        return Err("need one JointMapf case with 2+ Agents and separate Goals".into());
    }
    if agents.iter().any(|a| !state.participates(&a.iid)) {
        return Err("include all Agents or omit --agent".into());
    }
    Ok(())
}

/// An assignment bound or the outcome of scheduling at that minimum hop count.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum BayResult {
    /// Minimum total hop distance and matching only, without a traffic plan.
    BoundOnly,
    /// A schedule with the fewest one-tick delays, indexed by bay from zero.
    Scheduled { horizon: usize, delayed: Vec<usize> },
    /// No minimum-hop schedule fits the horizon even if each bay may be one tick late.
    NoRescue { horizon: usize },
}

/// One Goal's inclusive due tick, assigned Agent, and scheduled walk when
/// available. Scheduled walks include every wait through the horizon.
#[derive(Debug, Clone, Serialize)]
pub struct Bay {
    pub goal_iid: String,
    pub cell: [usize; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_iid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<[usize; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    walk: Option<String>,
}

impl Preview {
    pub(crate) fn selected_bay(&self) -> Option<(usize, &Bay, bool)> {
        let Decision::Interchangeable { bays, result, .. } = &self.decision else {
            return None;
        };
        let charged = matches!(result, BayResult::Scheduled { delayed, .. } if delayed.contains(&self.selected));
        Some((self.selected, &bays[self.selected], charged))
    }
}

fn endpoints(
    surface: &ActiveSurface,
    mut entities: Vec<&EntityView>,
) -> Result<(Vec<String>, Vec<Point>), String> {
    entities.sort_unstable_by_key(|e| &e.iid);
    if entities.windows(2).any(|p| p[0].iid == p[1].iid) {
        return Err("duplicate entity iid".into());
    }
    entities
        .into_iter()
        .map(|e| {
            let point = grid_point_from_entity(e, surface)
                .map_err(|error| format!("{}: {error}", e.iid))?;
            Ok((e.iid.clone(), point))
        })
        .collect()
}

pub(super) fn run(
    grid: &Grid,
    surface: &ActiveSurface,
    state: &AssignmentState,
    input: &str,
    request: &Request<'_>,
) -> Result<RunReport, String> {
    let (ids, starts) = endpoints(surface, surface.agents(&state.config))?;
    let (goals, cells) = endpoints(surface, surface.goals(&state.config))?;
    let mut bays: Vec<_> = goals
        .into_iter()
        .zip(&cells)
        .map(|(goal_iid, p)| Bay {
            goal_iid,
            cell: [p.x, p.y],
            due: None,
            agent_iid: None,
            start: None,
            walk: None,
        })
        .collect();
    let preview = |decision| Preview::new(input, decision);
    let mut agents = BTreeMap::new();
    let mut record = |row: usize, index: usize, bay: &mut Bay, points: &[Point]| {
        let iid = &ids[row];
        let start = starts[row];
        bay.agent_iid = Some(iid.clone());
        bay.start = Some([start.x, start.y]);
        bay.walk = (!points.is_empty()).then(|| super::directions(points));
        agents.insert(
            iid.clone(),
            AgentOutcome::Preview {
                preview: preview(Decision::Bay {
                    index,
                    goal_iid: bay.goal_iid.clone(),
                    scheduled: !points.is_empty(),
                }),
                route: points
                    .iter()
                    .enumerate()
                    .map(|(t, p)| RoutePoint::grid(t, p.x, p.y))
                    .collect(),
            },
        );
    };
    let (hop_bound, result) = match *request {
        Request::Assign => {
            let assignment = MapfTargetAssignment
                .assign(grid, &starts, &cells)
                .map_err(|e| e.to_string())?;
            for (row, index) in assignment.goal_of.into_iter().enumerate() {
                record(row, index, &mut bays[index], &[]);
            }
            (assignment.total_distance, BayResult::BoundOnly)
        }
        Request::Delays(horizon, ref dates) => {
            if dates.len() != bays.len() {
                return Err(format!("need {} dates in Goal iid order", bays.len()));
            }
            for (bay, date) in bays.iter_mut().zip(dates) {
                bay.due = Some(date.to_string());
            }
            let shift =
                BayDelays::prepare(grid, &starts, &cells, horizon).map_err(|e| match e {
                    BayDelayError::Limit => "limit 131072 cells × (horizon + 1)".into(),
                    _ => e.to_string(),
                })?;
            let result = match shift.rescue(dates).map_err(|e| e.to_string())? {
                Some(rescue) => {
                    // Rows are in start order. A tied schedule can change the matching;
                    // use its final positions, never the first visitor or a second solve.
                    for (row, path) in rescue.plan.agent_paths.iter().enumerate() {
                        let destination = path.positions.last().expect("includes tick zero");
                        let index = cells
                            .iter()
                            .position(|p| p == destination)
                            .expect("final bay");
                        record(row, index, &mut bays[index], &path.positions);
                    }
                    BayResult::Scheduled {
                        horizon,
                        delayed: rescue.delayed,
                    }
                }
                None => {
                    for iid in ids {
                        agents.insert(
                            iid,
                            AgentOutcome::Preview {
                                preview: preview(Decision::NoRescue),
                                route: vec![],
                            },
                        );
                    }
                    BayResult::NoRescue { horizon }
                }
            };
            (shift.minimum_moves(), result)
        }
        _ => unreachable!("joint preview"),
    };
    let mut report = batch_from_agents(request.id(), agents, vec![]);
    let selected = match &result {
        BayResult::Scheduled { delayed, .. } => delayed.first().copied().unwrap_or(0),
        _ => 0,
    };
    let mut shared = preview(Decision::Interchangeable {
        hop_bound,
        bays,
        result,
    });
    shared.selected = selected;
    report.shared_preview = Some(shared);
    Ok(report)
}
