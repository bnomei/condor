//! Cumulative `repair` and `visits` previews on a request-local grid.
//! Round zero records the original answers. Each batch updates the same
//! session; the last round sets the headless outcome. Browsing earlier rounds
//! uses saved answers, not search frames or edits to LDtk.

use condor_grid::{
    AStar, BudgetExhausted, DoorVisits, GridSearchError, Pathfinder, RepairableAStarField,
};

use super::{
    AgentOutcome, Decision, Grid, Path, Point, Preview, RouteQuality, RunReport, SearchBudget,
    SearchRequest, Serialize, SolverId, Write, batch_from_agents, grid_route_points,
    serialize_walk,
};

pub const EDIT_HELP: &str = "repair 47,0=x;47,0=1  · weighted-bands-48
A/a2f6e758 picks two starts. No budget.
One goal, cumulative edits, last write wins.
visits 4 1,0=x 0,1=x;1,0=1 0,1=1
tiny-atlas-1 · rank from 1, then 1–8 gates.
Repeat all gates in order. Skip endpoints.
Quote: V marks the uncapped visit, even
past the cap. No quote: A* without rank.
:set budget 7 or --budget 7 for visits
x closes, positive toll opens. 16 batches.
< > edits (0 original) · Space plays routes
Last batch sets --strict. No LDtk writes.";

/// One batch's edits and resulting Agent answers. Only `visits` also records
/// expansion counts and whether a quote was available.
#[derive(Debug, Clone, Serialize)]
pub struct Round {
    edits: Vec<([usize; 2], Option<String>)>,
    agents: Vec<Answer>,
    #[serde(flatten)]
    evidence: Option<VisitResult>,
}

#[derive(Debug, Clone, Serialize)]
struct VisitResult {
    visits: usize,
    #[serde(flatten)]
    source: Evidence,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "source", rename_all = "snake_case")]
enum Evidence {
    Quote {
        total_visits: usize,
        cell: Option<[usize; 2]>,
        uncapped_price: Option<String>,
    },
    AstarFallback,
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
    Exhausted,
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

impl Dispatch {
    fn from_path(path: Option<Path>) -> Self {
        match path {
            Some(walk) => Self::Found {
                price: walk.cost().to_string(),
                walk,
            },
            None => Self::NoPath,
        }
    }
}

impl Round {
    fn new(edits: &[Write], agents: Vec<Answer>, evidence: Option<VisitResult>) -> Self {
        Self {
            edits: edits
                .iter()
                .map(|&(p, toll)| ([p.x, p.y], toll.map(|v| v.to_string())))
                .collect(),
            agents,
            evidence,
        }
    }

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
        if self.evidence.is_none() {
            return format!("{}/{} routes", self.found(), self.agents.len());
        }
        match &self.agents[0].result {
            Dispatch::Found { price, .. } => format!("price {price}"),
            Dispatch::NoPath => "no path".into(),
            Dispatch::Exhausted => "exhausted".into(),
            Dispatch::Refused { reason } => reason.to_string(),
        }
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

    pub(crate) fn visit_label(&self, rank: usize) -> String {
        match self.evidence.as_ref().map(|result| &result.source) {
            Some(Evidence::Quote {
                total_visits,
                cell,
                uncapped_price,
            }) => {
                let at = cell.map_or_else(|| "outside".into(), |[x, y]| format!("V {x},{y}"));
                let disconnected = if uncapped_price.is_none() {
                    " · disconnected"
                } else {
                    ""
                };
                format!("Uncapped #{rank}/{total_visits} · {at}{disconnected}")
            }
            _ => "No quote · A* fallback · rank unavailable".into(),
        }
    }

    pub(crate) fn visits(&self) -> Option<usize> {
        self.evidence.as_ref().map(|result| result.visits)
    }

    pub(crate) fn marker(&self) -> Option<[usize; 2]> {
        match self.evidence.as_ref().map(|result| &result.source) {
            Some(Evidence::Quote { cell, .. }) => *cell,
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
                    Dispatch::Exhausted => (Decision::Exhausted, vec![]),
                    Dispatch::Refused { reason } => (
                        Decision::Refused {
                            reason: reason.to_string(),
                        },
                        vec![],
                    ),
                };
                let preview = Preview::new(&input, decision);
                (answer.iid.clone(), AgentOutcome::Preview { preview, route })
            })
            .collect();
        batch_from_agents(id, agents, vec![])
    }
}

impl Preview {
    fn rounds(&self) -> &[Round] {
        match &self.decision {
            Decision::Repair { rounds, .. } | Decision::Visits { rounds, .. } => rounds,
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

fn finish(id: SolverId, input: &str, decision: Decision, selected: usize) -> RunReport {
    let mut preview = Preview::new(input, decision);
    preview.selected = selected;
    let mut report = preview.round().expect("final batch").report(id);
    report.shared_preview = Some(preview);
    report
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
                    Ok(walk) => Dispatch::from_path(walk),
                    Err(reason) => Dispatch::Refused { reason },
                },
            })
            .collect();
        rounds.push(Round::new(edits, agents, None));
    }
    Ok(finish(
        id,
        input,
        Decision::Repair {
            goal: [goal.x, goal.y],
            rounds,
        },
        batches.len(),
    ))
}

pub(super) fn visits(
    grid: Grid,
    (iid, pair): super::AgentPair,
    request: &super::Request<'_>,
    budget: Option<usize>,
    input: &str,
) -> Result<RunReport, String> {
    let super::Request::Visits(rank, batches) = request else {
        unreachable!()
    };
    let (start, goal, _) = pair?;
    let doors: Vec<_> = batches[0].iter().map(|w| w.0).collect();
    let mut session = DoorVisits::new(grid, start, goal, &doors).map_err(|e| e.to_string())?;
    let mut trip = SearchRequest::new(start, goal);
    if let Some(limit) = budget {
        trip = trip.with_budget(SearchBudget::max_expansions(limit));
    }
    let mut rounds = Vec::new();
    for edits in std::iter::once(&[][..]).chain(batches.iter().map(Vec::as_slice)) {
        if !edits.is_empty() {
            let states: Vec<_> = edits.iter().map(|w| w.1).collect();
            session.edit(&states).map_err(|e| e.to_string())?;
        }
        // The one-based rank refers to the uncapped quote, even beyond the
        // budget. A* fallback uses the edited grid and budget but gives no rank.
        let (source, result) = match session.quote() {
            Some(q) => (
                Evidence::Quote {
                    total_visits: q.visits(),
                    cell: q.select(*rank).map(|p| [p.x, p.y]),
                    uncapped_price: q.cost().map(|price| price.to_string()),
                },
                q.result(budget),
            ),
            None => (Evidence::AstarFallback, AStar.search(session.grid(), trip)),
        };
        let (visits, result) = match result {
            Ok(outcome) => (
                outcome.visited_nodes(),
                Dispatch::from_path(outcome.path().cloned()),
            ),
            Err(GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                expansions,
                ..
            })) => (expansions, Dispatch::Exhausted),
            Err(error) => return Err(error.to_string()),
        };
        rounds.push(Round::new(
            edits,
            vec![Answer {
                iid: iid.clone(),
                start: [start.x, start.y],
                result,
            }],
            Some(VisitResult { visits, source }),
        ));
    }
    Ok(finish(
        request.id(),
        input,
        Decision::Visits {
            rank: *rank,
            budget,
            rounds,
        },
        batches.len(),
    ))
}
