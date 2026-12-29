//! Keep each round's answers from one repairable field per proposal.

use condor_grid::{GridSearchError, RepairableAStarField};

use super::{
    AgentOutcome, Decision, Grid, Path, Point, Preview, RouteQuality, RunReport, Serialize,
    SolverId, Write, batch_from_agents, grid_route_points, serialize_walk,
};

pub const EDIT_HELP: &str = "repair 47,0=x;47,0=1  · weighted-bands-48
A/a2f6e758 picks two starts. No budget.
One goal, cumulative edits, last write wins.
x closes, positive toll opens. 16 batches.
< > edits (0 original) · Space plays routes
Last batch sets --strict. No LDtk writes.";

#[derive(Debug, Clone, Serialize)]
pub struct Round {
    edits: Vec<([usize; 2], Option<String>)>,
    agents: Vec<Answer>,
}

#[derive(Debug, Clone, Serialize)]
struct Answer {
    iid: String,
    start: [usize; 2],
    #[serde(flatten)]
    result: Dispatch,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Dispatch {
    Found {
        price: String,
        #[serde(serialize_with = "serialize_walk")]
        walk: Path,
    },
    NoPath,
    Refused {
        #[serde(serialize_with = "serialize_reason")]
        reason: GridSearchError,
    },
}

fn serialize_reason<S: serde::Serializer>(
    reason: &GridSearchError,
    s: S,
) -> Result<S::Ok, S::Error> {
    s.collect_str(reason)
}

impl Round {
    pub(super) fn quality(&self) -> RouteQuality {
        match self.found() {
            n if n == self.agents.len() => RouteQuality::Found,
            0 => RouteQuality::Error,
            _ => RouteQuality::Partial,
        }
    }

    fn found(&self) -> usize {
        self.agents
            .iter()
            .filter(|a| matches!(a.result, Dispatch::Found { .. }))
            .count()
    }

    pub(super) fn summary(&self) -> String {
        format!("{}/{} routes", self.found(), self.agents.len())
    }

    pub(crate) fn endpoint_label(&self, iid: &str) -> Option<String> {
        let answer = self.agents.iter().find(|a| a.iid == iid)?;
        let Dispatch::Refused { reason } = answer.result else {
            return None;
        };
        match reason {
            GridSearchError::InvalidStart { point } => {
                Some(format!("invalid start {},{}", point.x, point.y))
            }
            GridSearchError::InvalidGoal { point } => {
                Some(format!("invalid goal {},{}", point.x, point.y))
            }
            _ => None,
        }
    }

    pub(crate) fn label(&self) -> String {
        if self.edits.is_empty() {
            return "original".into();
        }
        self.edits
            .iter()
            .map(|([x, y], toll)| format!("{x},{y}={}", toll.as_deref().unwrap_or("x")))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub(crate) fn report(&self, id: SolverId) -> RunReport {
        let input = self.label();
        let agents = self
            .agents
            .iter()
            .map(|answer| {
                let (decision, route) = match &answer.result {
                    Dispatch::Found { price, walk } => (
                        Decision::Route {
                            price: price.clone(),
                        },
                        grid_route_points(walk),
                    ),
                    Dispatch::NoPath => (Decision::NoPath, vec![]),
                    Dispatch::Refused { reason } => (
                        Decision::Refused {
                            reason: reason.to_string(),
                        },
                        vec![],
                    ),
                };
                let preview = Preview {
                    input: input.clone(),
                    decision,
                    inclusive_window: None,
                    selected: 0,
                };
                (answer.iid.clone(), AgentOutcome::Preview { preview, route })
            })
            .collect();
        batch_from_agents(id, agents, vec![])
    }
}

impl Preview {
    fn rounds(&self) -> &[Round] {
        match &self.decision {
            Decision::Repair { rounds, .. } => rounds,
            _ => &[],
        }
    }

    pub(crate) fn round(&self) -> Option<&Round> {
        self.rounds().get(self.selected)
    }

    pub(crate) fn edited_cells(&self) -> impl Iterator<Item = ([usize; 2], bool)> + '_ {
        self.rounds()
            .iter()
            .take(self.selected + 1)
            .flat_map(|r| r.edits.iter().map(|(p, toll)| (*p, toll.is_some())))
    }
}

pub(super) fn repair(
    grid: &Grid,
    goal: Point,
    starts: &[(String, Point)],
    batches: &[Vec<Write>],
    input: &str,
    id: SolverId,
) -> Result<RunReport, String> {
    let mut field = RepairableAStarField::new(grid, goal).map_err(|e| e.to_string())?;
    let mut rounds = Vec::new();
    for edits in std::iter::once(&[][..]).chain(batches.iter().map(Vec::as_slice)) {
        if !edits.is_empty() {
            field.apply(edits).map_err(|e| e.to_string())?;
        }
        let agents = starts
            .iter()
            .map(|(iid, start)| Answer {
                iid: iid.clone(),
                start: [start.x, start.y],
                result: match field.query(*start) {
                    Ok(Some(walk)) => Dispatch::Found {
                        price: walk.cost().to_string(),
                        walk,
                    },
                    Ok(None) => Dispatch::NoPath,
                    Err(reason) => Dispatch::Refused { reason },
                },
            })
            .collect();
        rounds.push(Round {
            edits: edits
                .iter()
                .map(|&(p, toll)| ([p.x, p.y], toll.map(|v| v.to_string())))
                .collect(),
            agents,
        });
    }
    let mut report = rounds[batches.len()].report(id);
    report.shared_preview = Some(Preview {
        input: input.into(),
        inclusive_window: None,
        decision: Decision::Repair {
            goal: [goal.x, goal.y],
            rounds,
        },
        selected: batches.len(),
    });
    Ok(report)
}
