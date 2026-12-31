//! Departure windows for one courier against fixed, explicitly assigned traffic.
//! A miss rules out only the queried spawn for this traffic and horizon.
//! Starter failure or a refused query leaves feasibility unknown.

use std::sync::Arc;

use condor_grid::{
    DepartureWindows, MapfAgent, MapfObjective, MapfProblem, MapfStarterPlanner,
    MapfStarterPlannerFailure as Failure, MapfStarterPlannerOutcome,
};

use super::{
    AgentOutcome, AgentPair, BTreeMap, Decision, Grid, Point, Preview, RoutePoint, RouteQuality,
    RunReport, Serialize, SolverId, batch_from_agents, serialize_steps,
};
use crate::document::{AssignmentState, ResolvedGoal};

pub const DEPART_HELP: &str = "Departure Windows · depart H T
A or --agent picks one named courier @.
starter-wait-required: f62044a8, depart 4 0
● Starter fixes all others in level order.
< > spawn 0…H · Space plays through H
Absent before T. Hold after arrival.
Earliest arrival for this traffic only.
Miss = no route at T. Failed starter or
refusal = unknown. NESW moves, . waits.
One JointMapf case, explicit Goal links.
2–64 Agents, ≤64 Goals, 16384 cells,
131072 cell-ticks incl. 0. No budgets.";

#[derive(Debug, Clone, Serialize)]
struct Order {
    iid: String,
    goal_iid: String,
    start: [usize; 2],
    goal: [usize; 2],
}

#[derive(Debug, Clone, Serialize)]
struct Track {
    #[serde(flatten)]
    order: Order,
    arrival: usize,
    #[serde(serialize_with = "serialize_steps")]
    walk: Vec<Point>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
enum Choice {
    Arrived {
        arrival: usize,
        #[serde(serialize_with = "serialize_steps")]
        walk: Vec<Point>,
    },
    Miss,
    FixedFailed {
        agent_iid: Option<String>,
        reason: String,
    },
    Refused {
        reason: String,
    },
}

/// Fixed tracks and the selected spawn's result. Browsing reuses the prepared
/// windows for this grid, traffic, trip, and horizon. Profiles include the
/// feasible spawn ranges rather than the prepared search data.
#[derive(Debug, Clone, Serialize)]
pub struct Departure {
    courier: Order,
    pub(crate) horizon: usize,
    pub(crate) spawn: usize,
    fixed: Vec<Track>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_bands"
    )]
    bands: Option<Arc<DepartureWindows>>,
    #[serde(flatten)]
    choice: Choice,
}

fn serialize_bands<S: serde::Serializer>(
    bands: &Option<Arc<DepartureWindows>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Band {
        first: usize,
        last: usize,
        floor: usize,
        moves: usize,
    }
    serializer.collect_seq(
        bands
            .as_ref()
            .expect("present bands")
            .ranges()
            .map(|r| Band {
                first: r.first,
                last: r.last,
                floor: r.floor,
                moves: r.moves,
            }),
    )
}

impl Departure {
    pub(crate) fn iid(&self) -> &str {
        &self.courier.iid
    }

    pub(super) fn quality(&self) -> RouteQuality {
        match self.choice {
            Choice::Arrived { .. } => RouteQuality::Found,
            Choice::Miss => RouteQuality::NoPath,
            _ => RouteQuality::Error,
        }
    }

    pub(crate) fn summary(&self) -> String {
        match &self.choice {
            Choice::Arrived { arrival, .. } => format!("arrive {arrival}"),
            Choice::Miss => "miss".into(),
            Choice::FixedFailed { .. } => "starter failed".into(),
            Choice::Refused { .. } => "refused".into(),
        }
    }

    pub(crate) fn detail(&self) -> String {
        match &self.choice {
            Choice::FixedFailed {
                agent_iid: Some(id),
                reason,
            } => format!("{id:.8}: {reason}"),
            Choice::FixedFailed { reason, .. } | Choice::Refused { reason } => reason.clone(),
            _ => {
                let bands = self.bands.as_ref().expect("prepared calendar");
                let band = bands.ranges().find(|b| b.last >= self.spawn);
                match band {
                    Some(b) if b.first <= self.spawn => format!("window {}…{}", b.first, b.last),
                    Some(b) => format!("next spawn {}", b.first),
                    None if bands.ranges().len() == 0 => "no feasible spawns".into(),
                    None => "no later spawn".into(),
                }
            }
        }
    }

    pub(crate) fn traffic(&self) -> String {
        if self.fixed.is_empty() {
            return "No fixed plan · spawn untested".into();
        }
        let mut label = format!("● Starter: {} fixed", self.fixed.len());
        if let [track] = self.fixed.as_slice() {
            label.push_str(&format!(" {:.8} → t{}", track.order.iid, track.arrival));
            if track.walk.len() <= 10 {
                label.push_str(&format!(" {}", super::directions(&track.walk)));
            }
        }
        label
    }

    pub(crate) fn can_browse(&self) -> bool {
        self.bands.is_some() && self.horizon > 0
    }

    pub(crate) fn cycle(&mut self, forward: bool) {
        let offset = if forward { 1 } else { self.horizon };
        self.spawn = (self.spawn + offset) % (self.horizon + 1);
        self.choice = query(self.bands.as_ref().expect("prepared calendar"), self.spawn);
    }

    pub(crate) fn report(&self, solver: SolverId) -> RunReport {
        let mut agents = BTreeMap::new();
        let mut record = |iid: &str, spawn, decision, points: &[Point]| {
            agents.insert(
                iid.to_owned(),
                AgentOutcome::Preview {
                    preview: Preview::new(
                        format!("depart {} {}", self.horizon, self.spawn),
                        decision,
                    ),
                    route: (spawn..)
                        .zip(points)
                        .map(|(t, p)| RoutePoint::grid(t, p.x, p.y))
                        .collect(),
                },
            );
        };
        for track in &self.fixed {
            record(
                &track.order.iid,
                0,
                Decision::Timed {
                    fixed: true,
                    spawn: 0,
                    arrival: track.arrival,
                },
                &track.walk,
            );
        }
        let (decision, points): (_, &[Point]) = match &self.choice {
            Choice::Arrived { arrival, walk } => (
                Decision::Timed {
                    fixed: false,
                    spawn: self.spawn,
                    arrival: *arrival,
                },
                walk,
            ),
            Choice::Miss => (Decision::NoPath, &[]),
            Choice::FixedFailed { .. } | Choice::Refused { .. } => (
                Decision::Refused {
                    reason: self.detail(),
                },
                &[],
            ),
        };
        record(self.iid(), self.spawn, decision, points);
        batch_from_agents(solver, agents, vec![])
    }
}

fn query(windows: &DepartureWindows, spawn: usize) -> Choice {
    match windows.path(spawn) {
        Ok(Some(walk)) => Choice::Arrived {
            arrival: spawn + walk.len() - 1,
            walk,
        },
        Ok(None) => Choice::Miss,
        Err(e) => Choice::Refused {
            reason: e.to_string(),
        },
    }
}

pub(super) fn run(
    grid: Grid,
    pairs: Vec<AgentPair>,
    state: &AssignmentState,
    selected: &str,
    horizon: usize,
    spawn: usize,
    solver: SolverId,
) -> Result<RunReport, String> {
    let mut orders = BTreeMap::new();
    let mut agents = Vec::new();
    for (iid, pair) in pairs {
        let (start, goal, goal_iid) = pair.map_err(|e| format!("Agent {iid}: {e}"))?;
        if !matches!(state.resolved.get(&iid), Some(ResolvedGoal::Explicit(_))) {
            return Err(format!("need an explicit Goal link for Agent {iid}"));
        }
        let order = Order {
            iid: iid.clone(),
            goal_iid,
            start: [start.x, start.y],
            goal: [goal.x, goal.y],
        };
        if orders.insert(iid.clone(), order).is_some() {
            return Err("duplicate Agent iid".into());
        }
        if iid != selected {
            agents.push(MapfAgent::new(iid, start, goal));
        }
    }
    let courier = orders
        .remove(selected)
        .ok_or("select one courier with A or --agent")?;
    let mut fixed = Vec::new();
    let mut bands = None;
    let choice = if horizon >= 131_072 / grid.cell_count() {
        Choice::Refused {
            reason: "limit 131072 cells × (horizon + 1)".into(),
        }
    } else {
        let problem = MapfProblem {
            problem_id: "path-lab".into(),
            grid,
            agents,
            objective: MapfObjective::SumOfCosts,
        };
        match MapfStarterPlanner::new(horizon).plan(&problem).outcome {
            MapfStarterPlannerOutcome::Failed { reason, .. } => {
                let (agent_iid, reason) = match reason {
                    Failure::InvalidStart { agent_id, .. } => {
                        (Some(agent_id), "invalid fixed start")
                    }
                    Failure::InvalidGoal { agent_id, .. } => (Some(agent_id), "invalid fixed goal"),
                    Failure::StartReserved { agent_id, .. } => {
                        (Some(agent_id), "fixed start reserved")
                    }
                    Failure::NoPathWithinHorizon { agent_id, .. } => {
                        (Some(agent_id), "no fixed path by horizon")
                    }
                    Failure::UnvalidatedPlan { .. } => (None, "fixed plan failed validation"),
                };
                Choice::FixedFailed {
                    agent_iid,
                    reason: reason.into(),
                }
            }
            MapfStarterPlannerOutcome::Solved { mut plan, .. } => {
                // Trim only trailing waits so validation still sees any earlier
                // visit to the Goal followed by a departure.
                for path in &mut plan.agent_paths {
                    let end = *path.positions.last().expect("validated path");
                    let arrival = path
                        .positions
                        .iter()
                        .rposition(|p| *p != end)
                        .map_or(0, |t| t + 1);
                    path.positions.truncate(arrival + 1);
                }
                let [x, y] = courier.start;
                let [gx, gy] = courier.goal;
                let prepared = DepartureWindows::prepare(
                    &problem.grid,
                    &plan.agent_paths,
                    Point::new(x, y),
                    Point::new(gx, gy),
                    horizon,
                );
                match prepared {
                    Ok(windows) => {
                        for path in plan.agent_paths {
                            fixed.push(Track {
                                order: orders
                                    .remove(&path.agent_id)
                                    .expect("validated named order"),
                                arrival: path.positions.len() - 1,
                                walk: path.positions,
                            });
                        }
                        let choice = query(&windows, spawn);
                        bands = Some(Arc::new(windows));
                        choice
                    }
                    Err(e) => Choice::Refused {
                        reason: e.to_string(),
                    },
                }
            }
        }
    };
    let departure = Departure {
        courier,
        horizon,
        spawn,
        fixed,
        bands,
        choice,
    };
    let mut report = departure.report(solver);
    report.shared_preview = Some(Preview::new(
        format!("depart {horizon} {spawn}"),
        Decision::Departures(Box::new(departure)),
    ));
    Ok(report)
}
