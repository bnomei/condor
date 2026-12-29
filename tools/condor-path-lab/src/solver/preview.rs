//! One independent editor proposal, never a solver recommendation.

use std::{num::NonZeroUsize, time::Instant};

use condor_grid::{
    DoorAtlas, DoorCuts, DoorCutsError, EditBand, Grid, Path, Point, RoutePin, RoutePins,
    RoutePost, SearchBudget, SearchRequest, TollWindows, YenKShortest,
};
use serde::Serialize;

use super::{
    AgentOutcome, RunReport, SolverId, SolverSession, all_descriptors, batch_from_agents,
    collect_pairs_for_case, compatibility, grid_route_points, project_grid, stamp_report_identity,
};
use crate::{
    document::{ActiveSurface, WorldSession},
    playback::{RoutePoint, RouteQuality},
};

pub const HELP: &str = "Examples on tiny-atlas-1 (grid):
yen 10              Yen · 1–16 loopless paths
cuts 4 1,0 0,1      Door Pairs · cap then x,y
< > ranks/cuts · Space plays Yen on Canvas
doors 1,0=x 0,1=3   Door Atlas · unique gates
band 0,1=x 0,1=3    Edit Band · last wins
pins 1,1=SSSEEE     Route Pins · post=walk
toll 1,0=2          Toll Windows · open cell
One Agent (A or --agent). No custom budgets.
x,y from top left (0,0). x shuts, >0 opens.
Yen/cuts: up to 16,384 grid cells.
Yen: 8,388,608 visits shared. Try fewer paths.
cuts: 0–32 pairs, 1–32 distinct open doors.
Exclude endpoints. X marks cuts. No playback.
Over the pair cap? No partial report.
Each cut raises the price or disconnects.
N/E/S/W to Goal, no repeats. - stays put.
Repeat post=walk to combine picks.
Trials start fresh. Safe tolls can break pins.";

type Write = (Point, Option<NonZeroUsize>);

pub(crate) enum Request<'a> {
    Yen(usize),
    Cuts(usize, Vec<Point>),
    Doors(Vec<Write>),
    Band(Vec<Write>),
    Pins(Vec<(Point, &'a str)>),
    Toll(Point, NonZeroUsize),
}

impl<'a> Request<'a> {
    pub(crate) fn parse(input: &'a str) -> Result<Self, String> {
        let mut parts = input.split_whitespace();
        let kind = parts.next().unwrap_or_default();
        if kind == "yen" {
            return match (parts.next().and_then(|s| s.parse().ok()), parts.next()) {
                (Some(k @ 1..=16), None) => Ok(Self::Yen(k)),
                _ => Err("yen needs one count from 1 to 16".into()),
            };
        }
        let point = |xy: &str| {
            let (x, y) = xy.split_once(',')?;
            Some(Point::new(x.parse().ok()?, y.parse().ok()?))
        };
        if kind == "cuts" {
            let limit = parts
                .next()
                .and_then(|s| s.parse().ok())
                .filter(|&n| n <= 32)
                .ok_or("cuts needs a pair limit from 0 to 32 then x,y")?;
            let mut doors = Vec::new();
            for word in parts {
                if doors.len() == 32 {
                    return Err("cuts accepts at most 32 doors".into());
                }
                doors.push(point(word).ok_or("expected an open door x,y")?);
            }
            if doors.is_empty() {
                return Err("cuts needs at least one door x,y".into());
            }
            return Ok(Self::Cuts(limit, doors));
        }
        let cells = parts
            .map(|word| {
                let invalid = || format!("expected x,y=value, got {word}");
                let (xy, value) = word.split_once('=').ok_or_else(invalid)?;
                let cell = point(xy).ok_or_else(invalid)?;
                Ok((cell, value))
            })
            .collect::<Result<Vec<_>, String>>()?;
        if cells.is_empty() {
            return Err("use yen, cuts, doors, band, pins or toll".into());
        }
        if kind == "pins" {
            if cells.iter().any(|(_, walk)| {
                *walk != "-" && (walk.is_empty() || !walk.chars().all(|c| "NESWnesw".contains(c)))
            }) {
                return Err("expected post=walk, e.g. pins 1,1=SSSEEE".into());
            }
            return Ok(Self::Pins(cells));
        }
        let writes = cells
            .into_iter()
            .map(|(cell, value)| {
                let toll = match value {
                    "x" => None,
                    _ => Some(
                        value
                            .parse()
                            .map_err(|_| "expected a positive entry price or x")?,
                    ),
                };
                Ok((cell, toll))
            })
            .collect::<Result<Vec<Write>, String>>()?;
        match kind {
            "doors" => Ok(Self::Doors(writes)),
            "band" => Ok(Self::Band(writes)),
            "toll" => match writes.as_slice() {
                &[(cell, Some(price))] => Ok(Self::Toll(cell, price)),
                _ => Err("toll needs one open cell and a positive price".into()),
            },
            _ => Err("expected yen, cuts, doors, band, pins or toll".into()),
        }
    }

    pub(crate) fn id(&self) -> SolverId {
        SolverId(match self {
            Self::Yen(_) => YenKShortest::NAME,
            Self::Cuts(..) => "door-pairs",
            Self::Doors(_) => "door-atlas",
            Self::Band(_) => "edit-band",
            Self::Pins(_) => "route-pins",
            Self::Toll(..) => "toll-windows",
        })
    }
}

/// Compact proposal metadata. Decimal text preserves even prices wider than u64.
#[derive(Debug, Clone, Serialize)]
pub struct Preview {
    pub input: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusive_window: Option<[usize; 2]>,
    #[serde(flatten)]
    pub decision: Decision,
    #[serde(skip)]
    selected: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Alternative {
    rank: usize,
    price: String,
    #[serde(serialize_with = "serialize_walk")]
    walk: Path,
}

// Compact, replayable directions distinguish equal-cost routes without polylines.
fn serialize_walk<S: serde::Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    let mut walk = String::with_capacity(path.steps().len());
    for pair in path.steps().windows(2) {
        let (a, b) = (pair[0], pair[1]);
        walk.push(if b.x > a.x {
            'E'
        } else if b.x < a.x {
            'W'
        } else if b.y > a.y {
            'S'
        } else {
            'N'
        });
    }
    serializer.serialize_str(if walk.is_empty() { "-" } else { &walk })
}

#[derive(Debug, Clone, Serialize)]
pub struct Cut {
    pub cells: Vec<[usize; 2]>,
    #[serde(flatten)]
    pub effect: Effect,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "effect", rename_all = "snake_case")]
pub enum Effect {
    Increased { price: String },
    Disconnected,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum Decision {
    Ranked {
        requested: usize,
        alternatives: Vec<Alternative>,
    },
    DoorPairs {
        price: String,
        singles: Vec<Cut>,
        pairs: Vec<Cut>,
    },
    Route {
        price: String,
    },
    NoPath,
    Replan {
        start: [usize; 2],
    },
    Refused {
        reason: String,
    },
}

impl Preview {
    pub fn quality(&self) -> RouteQuality {
        match self.decision {
            Decision::Route { .. } | Decision::Ranked { .. } | Decision::DoorPairs { .. } => {
                RouteQuality::Found
            }
            Decision::NoPath => RouteQuality::NoPath,
            _ => RouteQuality::Error,
        }
    }

    pub fn summary(&self) -> String {
        let result = match &self.decision {
            Decision::Ranked {
                requested,
                alternatives,
            } => {
                let choice = &alternatives[self.selected];
                let mut text = format!(
                    "Yen · rank {}/{} · cost {}",
                    choice.rank,
                    alternatives.len(),
                    choice.price
                );
                if alternatives.len() < *requested {
                    text.push_str(&format!(" · asked {requested}"));
                }
                text
            }
            Decision::DoorPairs {
                price,
                singles,
                pairs,
            } => {
                format!(
                    "base {price} · singles {} · pairs {}",
                    singles.len(),
                    pairs.len()
                )
            }
            Decision::Route { price } => format!("price {price}"),
            Decision::NoPath if self.input.starts_with("cuts") => {
                "original trip disconnected".into()
            }
            Decision::NoPath if self.input.starts_with("yen") => "no representable path".into(),
            Decision::NoPath => "no path".into(),
            Decision::Replan { start: [x, y] } => format!("replan ({x},{y})"),
            Decision::Refused { reason } => reason.clone(),
        };
        match self.inclusive_window {
            Some([low, high]) => format!("{result} · A* {low}..={high}"),
            None => result,
        }
    }

    pub(crate) fn selected_cut(&self) -> Option<(usize, &Cut)> {
        let Decision::DoorPairs { singles, pairs, .. } = &self.decision else {
            return None;
        };
        if self.selected < singles.len() {
            Some((self.selected + 1, &singles[self.selected]))
        } else {
            let i = self.selected - singles.len();
            Some((i + 1, pairs.get(i)?))
        }
    }

    pub(crate) fn cycle(&mut self, forward: bool, route: &mut Vec<RoutePoint>) -> bool {
        let count = match &self.decision {
            Decision::Ranked { alternatives, .. } => alternatives.len(),
            Decision::DoorPairs { singles, pairs, .. } => singles.len() + pairs.len(),
            _ => return false,
        };
        if count < 2 {
            return false;
        }
        self.selected = (self.selected + if forward { 1 } else { count - 1 }) % count;
        if let Decision::Ranked { alternatives, .. } = &self.decision {
            *route = grid_route_points(&alternatives[self.selected].walk);
        }
        true
    }
}

/// The walk is evidence at pick time only. Never replay it to recreate a lost pin.
pub(crate) struct SavedPins {
    trip: Trip,
    input: String,
    pins: Vec<RoutePin>,
    posts: Vec<(RoutePost, i32)>,
    revision: u64,
}

impl std::fmt::Debug for SavedPins {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedPins")
            .field("input", &self.input)
            .field("posts", &self.posts)
            .finish_non_exhaustive()
    }
}

#[derive(PartialEq, Eq)]
struct Trip {
    epoch: u64,
    level: String,
    layer: String,
    agent: String,
    goal_iid: String,
    start: Point,
    goal: Point,
}

impl SavedPins {
    // Observe every edit, including undo and redo between queries. An IntGrid
    // cell has no entity iid: once removed, its old post cannot come back.
    pub(crate) fn observe(&mut self, world: &WorldSession) {
        if self.revision == world.document_revision {
            return;
        }
        let surface = world.active_surface().ok();
        self.posts.retain(|(post, value)| {
            self.revision.checked_add(1) == Some(world.document_revision)
                && surface.as_ref().is_some_and(|s| {
                    s.level_iid == self.trip.level
                        && s.int_grid_layer_iid == self.trip.layer
                        && s.int_grid_csv.get(post.key as usize) == Some(value)
                        && matches!(
                            s.terrain(*value),
                            Some(crate::document::TerrainKind::Blocked)
                        )
                })
        });
        self.revision = world.document_revision;
    }
}

fn pick(grid: &Grid, trip: &Trip, post: RoutePost, walk: &str) -> Result<RoutePin, String> {
    let mut cell = trip.start;
    let mut steps = vec![cell];
    let mut price = 0usize;
    if walk != "-" {
        for step in walk.bytes() {
            let (dx, dy) = match step.to_ascii_uppercase() {
                b'N' => (0, -1),
                b'E' => (1, 0),
                b'S' => (0, 1),
                b'W' => (-1, 0),
                _ => return Err("use N/E/S/W steps".into()),
            };
            cell = Point::new(
                cell.x.wrapping_add_signed(dx),
                cell.y.wrapping_add_signed(dy),
            );
            let toll = grid
                .traversal_cost(cell)
                .ok_or("walk leaves the grid or hits a wall")?;
            price = price.checked_add(toll).ok_or("walk price overflow")?;
            steps.push(cell);
        }
    }
    if cell != trip.goal {
        return Err("walk must end at the assigned Goal".into());
    }
    let path = Path::from_steps_with_cost(steps, price).map_err(|e| e.to_string())?;
    RoutePin::pick(grid, post, &path)
        .ok_or_else(|| "pick a blocked post and a walk without repeats".into())
}

fn route(price: u128, cells: &[Point]) -> (Decision, Vec<RoutePoint>) {
    (
        Decision::Route {
            price: price.to_string(),
        },
        cells
            .iter()
            .enumerate()
            .map(|(turn, p)| RoutePoint::grid(turn, p.x, p.y))
            .collect(),
    )
}

fn path_result(path: Option<Path>) -> (Decision, Vec<RoutePoint>) {
    match path {
        Some(path) => route(path.cost() as u128, path.steps()),
        None => (Decision::NoPath, vec![]),
    }
}

fn door_pairs(grid: &Grid, trip: &Trip, limit: usize, doors: &[Point]) -> Result<Decision, String> {
    let cuts = match DoorCuts::find(grid, trip.start, trip.goal, doors, limit) {
        Ok(Some(cuts)) => cuts,
        Ok(None) => return Ok(Decision::NoPath),
        Err(DoorCutsError::PairLimit) => {
            return Ok(Decision::Refused {
                reason: format!("pair limit {limit} exceeded; no partial results"),
            });
        }
        Err(e) => {
            return Ok(Decision::Refused {
                reason: e.to_string(),
            });
        }
    };
    // A cut removes every cheapest route, not necessarily every route. Price
    // each closure independently and discard the replacement walk.
    let mut band = EditBand::new(grid, trip.start, trip.goal).map_err(|e| e.to_string())?;
    let mut classify = |indices: &[usize]| -> Result<Cut, String> {
        let writes: Vec<_> = indices.iter().map(|&i| (doors[i], None)).collect();
        let effect = match band.preview(&writes).map_err(|e| e.to_string())? {
            Some((price, _)) => Effect::Increased {
                price: price.to_string(),
            },
            None => Effect::Disconnected,
        };
        Ok(Cut {
            cells: writes.iter().map(|(p, _)| [p.x, p.y]).collect(),
            effect,
        })
    };
    Ok(Decision::DoorPairs {
        price: cuts.price.to_string(),
        singles: cuts
            .singles
            .into_iter()
            .map(|i| classify(&[i]))
            .collect::<Result<_, _>>()?,
        pairs: cuts
            .pairs
            .iter()
            .map(|pair| classify(pair))
            .collect::<Result<_, _>>()?,
    })
}

/// The same single-trip gate, grid adapters and report for the TUI and --run.
pub(crate) fn run_preview(
    world: &WorldSession,
    surface: &ActiveSurface,
    session: &SolverSession,
    selected: Option<&str>,
    input: &str,
    saved: &mut Option<SavedPins>,
) -> Result<RunReport, String> {
    let started = Instant::now();
    if session.settings.budget_expansions.is_some() {
        return Err("no preview budgets; use :set budget off or omit --budget".into());
    }
    let grid_desc = all_descriptors()
        .iter()
        .find(|d| d.id.0 == "grid-astar")
        .expect("grid A* registered");
    compatibility(
        grid_desc,
        surface,
        &world.assignment,
        &session.projection_ids,
        &session.case_selection,
        true,
    )
    .map_err(|e| e.to_string())?;
    let mut pairs = collect_pairs_for_case(surface, &world.assignment, &session.case_selection);
    if let Some(iid) = selected {
        pairs.retain(|(agent, _)| agent == iid);
    }
    if pairs.len() != 1 {
        return Err("select one Agent with A or --agent".into());
    }
    let (agent, pair) = pairs.pop().unwrap();
    let (start, goal, goal_iid) = pair?;
    let trip = Trip {
        epoch: world.project_epoch,
        level: surface.level_iid.clone(),
        layer: surface.int_grid_layer_iid.clone(),
        agent: agent.clone(),
        goal_iid,
        start,
        goal,
    };
    let input = input.trim();
    let recheck = input == "pins";
    let request = if recheck {
        Request::Pins(vec![])
    } else {
        Request::parse(input)?
    };
    if surface.int_grid_csv.len() > 16_384 {
        match request {
            Request::Yen(_) => return Err("Yen: limit 16384 grid cells".into()),
            Request::Cuts(..) => return Err("Door Pairs: limit 16384 grid cells".into()),
            _ => {}
        }
    }
    let grid = &project_grid(surface).map_err(|e| e.to_string())?.grid;
    if !grid.is_walkable(start) || !grid.is_walkable(goal) {
        return Err("Agent and Goal must be open".into());
    }
    let id = request.id();
    let mut input = input.to_owned();
    let mut inclusive_window = None;
    let (decision, route) = match request {
        Request::Yen(k) => {
            let request = SearchRequest::new(start, goal)
                .with_budget(SearchBudget::max_expansions(8_388_608));
            match (YenKShortest { k }).k_shortest(grid, request) {
                Ok(condor_grid::SearchOutcome::Found { path, .. }) => {
                    let route = grid_route_points(&path[0]);
                    let alternatives = path
                        .into_iter()
                        .enumerate()
                        .map(|(i, walk)| Alternative {
                            rank: i + 1,
                            price: walk.cost().to_string(),
                            walk,
                        })
                        .collect();
                    (
                        Decision::Ranked {
                            requested: k,
                            alternatives,
                        },
                        route,
                    )
                }
                Ok(_) => (Decision::NoPath, vec![]),
                Err(e) => (
                    Decision::Refused {
                        reason: match e {
                            condor_grid::GridSearchError::BudgetExhausted(_) => {
                                "Yen: 8388608 visit limit; try fewer paths".into()
                            }
                            _ => e.to_string(),
                        },
                    },
                    vec![],
                ),
            }
        }
        Request::Cuts(limit, doors) => (door_pairs(grid, &trip, limit, &doors)?, vec![]),
        Request::Doors(writes) => {
            let (cells, tolls): (Vec<_>, Vec<_>) = writes.into_iter().unzip();
            let atlas = DoorAtlas::new(grid, start, goal, &cells).map_err(|e| e.to_string())?;
            path_result(atlas.query(&tolls).map_err(|e| e.to_string())?)
        }
        Request::Band(writes) => {
            let mut band = EditBand::new(grid, start, goal).map_err(|e| e.to_string())?;
            match band.preview(&writes).map_err(|e| e.to_string())? {
                Some((price, cells)) => route(price, &cells),
                None => (Decision::NoPath, vec![]),
            }
        }
        Request::Toll(cell, price) => {
            let windows = TollWindows::new(grid, goal).map_err(|e| e.to_string())?;
            let slider = windows.slider(cell).ok_or("toll needs an open cell")?;
            let range = slider.prices();
            inclusive_window = Some([*range.start(), *range.end()]);
            match slider.preview(price) {
                Ok(preview) => path_result(preview.query(start).map_err(|e| e.to_string())?),
                Err(p) => (Decision::Replan { start: [p.x, p.y] }, vec![]),
            }
        }
        Request::Pins(picks) => {
            if recheck {
                let choices = saved.as_mut().ok_or("no saved pins; use pins x,y=walk")?;
                if choices.trip != trip {
                    return Err("pins belong to another trip; pick again".into());
                }
                choices.observe(world);
                input.clone_from(&choices.input);
            } else {
                let mut pins = vec![];
                let mut posts = vec![];
                for (cell, walk) in picks {
                    let index = grid.index_of(cell).ok_or("post outside grid")?;
                    let post = RoutePost {
                        key: index as u64,
                        generation: world.document_revision,
                        cell,
                    };
                    pins.push(pick(grid, &trip, post, walk)?);
                    posts.push((post, surface.int_grid_csv[index]));
                }
                *saved = Some(SavedPins {
                    trip,
                    input: input.clone(),
                    pins,
                    posts,
                    revision: world.document_revision,
                });
            }
            let choices = saved.as_ref().expect("validated or just picked");
            let query = RoutePins::new(grid, start, goal).map_err(|e| e.to_string())?;
            match query.query(&choices.pins, |key| {
                choices
                    .posts
                    .iter()
                    .find(|(p, _)| p.key == key)
                    .map(|(p, _)| *p)
            }) {
                Ok(path) => path_result(Some(path)),
                Err(error) => (
                    Decision::Refused {
                        reason: error.to_string(),
                    },
                    vec![],
                ),
            }
        }
    };
    let preview = Preview {
        input,
        inclusive_window,
        decision,
        selected: 0,
    };
    let outcome = AgentOutcome::Preview { preview, route };
    let mut report = batch_from_agents(id, [(agent, outcome)].into(), vec![]);
    report.case_selection = session.case_selection.clone();
    report.input_revision = world.document_revision;
    report.assignment_revision = world.case_revision();
    stamp_report_identity(&mut report, surface, Some(world.surface_key()));
    report.solve_ms = started.elapsed().as_secs_f64() * 1000.0;
    Ok(report)
}
