//! Grid previews for the editor and headless runner, separate from solver selection.
//!
//! Requests use the active level without committing terrain edits or changing
//! Goal links. A preview can run searches, but reports its own decision and
//! any returned walks rather than the selected solver's result.

use std::{collections::BTreeMap, num::NonZeroUsize, time::Instant};

use condor_grid::{
    CanonicalAStarField, DoorAtlas, DoorCuts, DoorCutsError, EditBand, Grid, LoadSplit,
    LoadSplitError, Path, Point, Point2, RoutePin, RoutePins, RoutePost, SearchBudget,
    SearchRequest, TollWindows, YenKShortest,
};
use serde::Serialize;

use super::{
    AgentOutcome, AgentPair, CaseSelection, RunReport, SolverId, SolverSession, all_descriptors,
    batch_from_agents, collect_geometry_pairs_for_case, collect_pairs_for_case, compatibility,
    execution_cases, grid_route_points, project_grid, stamp_report_identity,
};
use crate::{
    document::{ActiveSurface, WorldSession},
    playback::{RoutePoint, RouteQuality},
};

mod bays;
pub use bays::{BAY_HELP, Bay, BayResult};
mod clearance;
pub use clearance::{CLEARANCE_HELP, TicketPlan};
mod departures;
pub use departures::{DEPART_HELP, Departure};
mod menus;
pub use menus::{Cheapest, FARE_HELP, Fare, MENU_HELP, Menu, WALK_HELP};
mod reroute;
pub use reroute::{Closure, REROUTE_HELP};
mod rounds;
pub use rounds::{EDIT_HELP, Round};
mod shortcut;
pub use shortcut::{SHORTCUT_HELP, ShortcutResult};
mod trips;
pub use trips::{BACKUP_HELP, BackupCard, TURN_HELP, Threshold, TurnResult};

pub const HELP: &str = "count / walks 8     classes 0  Route Classes
turns 6  Turn Budget   backups  Backup Routes
fares 0  +0…8    detours 0  Two-Step Detours
yen 10  Yen (1–16)  cuts 4 1,0 0,1  Door Pairs
doors 1,0=x 0,1=3   Door Atlas · unique gates
visits 4 1,0=x      Door Visits · rank, edits
band 0,1=x 0,1=3    Edit Band · last wins
pins 1,1=SSSEEE     Route Pins · post=walk
toll 1,0=2  Toll Windows   clearance OLD NEW
field  A* Field     split 46,0  Load Split
repair 47,0=x;47,0=1  Repair A* Field
One Agent: A or --agent · tiny-atlas-1
Budget: count, walks, visits. < > cycles.
x,y from top left (0,0). x shuts, >0 opens.
Yen/cuts/shared/visits: up to 16,384 cells.
Yen: 8,388,608 visits shared. Try fewer paths.
cuts: 0–32 pairs, 1–32 distinct open doors. No endpoints. X marks cuts.
No cut playback or partial report over cap. Detour or loss.
N/E/S/W to Goal, no repeats. - stays put.
Repeat post=walk. Safe tolls can break pins.
Space plays Yen/field/split. R lists prices.";

pub const SHARED_HELP: &str = "Shared Goal · weighted-bands-48 · A/a2f6e758
A picks all trips to that cell in this case.
Up to 64 Agents, 16,384 cells. No budgets.
field: fresh A* ties and prices per start.
split 46,0 47,1: 1–32 open monitors (x,y).
Starts count. Ignore duplicates and depot.
Minimize peak load among cheapest walks.
< > inspect M monitors and X cut members.
Cut: too many trips must cross for lower peak.
One failed order refuses the entire split.
No collision avoidance. Space plays. R prices.";

type Write = (Point, Option<NonZeroUsize>);

/// One parsed preview operation. Only `count`, `walks`, and `visits` accept
/// the session expansion budget; other requests reject it rather than ignore it.
pub(crate) enum Request<'a> {
    Clearance(clearance::Query<'a>),
    Shortcut(Vec<Point2>),
    Assign,
    Delays(usize, Vec<usize>),
    Depart(usize, usize),
    Reroute(usize, Point),
    Fares(u128),
    Count(Option<usize>),
    Walks(usize, Option<usize>),
    Turns(usize, usize),
    Backups(Vec<Point>, Option<trips::BackupCap>),
    Classes(u64),
    Detours(menus::Target<'a>, Option<u64>),
    Field,
    Repair(Vec<Vec<Write>>),
    Visits(usize, Vec<Vec<Write>>),
    Split(Vec<Point>),
    Yen(usize),
    Cuts(usize, Vec<Point>),
    Doors(Vec<Write>),
    Band(Vec<Write>),
    Pins(Vec<(Point, &'a str)>),
    Toll(Point, NonZeroUsize),
}

impl<'a> Request<'a> {
    pub(crate) fn parse(input: &'a str, budget: Option<usize>) -> Result<Self, String> {
        let mut parts = input.split_whitespace();
        let kind = parts.next().unwrap_or_default();
        if kind == "count" {
            return match parts.next() {
                None => Ok(Self::Count(budget)),
                Some(_) => Err("count takes no arguments; use walks N to play".into()),
            };
        }
        if kind == "walks" {
            return match (parts.next(), parts.next()) {
                (Some(n), None) if n.bytes().all(|b| b.is_ascii_digit()) => n
                    .parse()
                    .ok()
                    .filter(|n| (1..=16).contains(n))
                    .map(|n| Self::Walks(n, budget)),
                _ => None,
            }
            .ok_or_else(|| "walks needs one cap from 1 to 16".into());
        }
        if budget.is_some() && kind != "visits" {
            return Err("only count, walks and visits accept --budget; use :set budget off".into());
        }
        if kind == "clearance" {
            return clearance::parse(input);
        }
        if kind == "fares" {
            return match (parts.next(), parts.next()) {
                (Some(n), None) if n.bytes().all(|b| b.is_ascii_digit()) => {
                    n.parse().ok().map(Self::Fares)
                }
                _ => None,
            }
            .ok_or_else(|| "fares needs one unsigned u128 cap".into());
        }
        if kind == "shortcut" {
            let mut stops = Vec::new();
            let number = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite());
            for word in parts {
                let usage = "shortcut expects finite x,y vertices separated by spaces";
                let (x, y) = word.split_once(',').ok_or(usage)?;
                stops.push(Point2::new(
                    number(x).ok_or(usage)?,
                    number(y).ok_or(usage)?,
                ));
            }
            return Ok(Self::Shortcut(stops));
        }
        if matches!(kind, "assign" | "delays") {
            return bays::parse(kind, parts);
        }
        if kind == "reroute" {
            let usage = "expected reroute H X,Y (unsigned deadline and cell)";
            let number = |s: &str| {
                if !s.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(usage);
                }
                s.parse::<usize>().map_err(|_| usage)
            };
            let horizon = number(parts.next().ok_or(usage)?)?;
            let (x, y) = parts.next().and_then(|s| s.split_once(',')).ok_or(usage)?;
            if parts.next().is_some() {
                return Err(usage.into());
            }
            return Ok(Self::Reroute(horizon, Point::new(number(x)?, number(y)?)));
        }
        if kind == "depart" {
            let usage = "expected depart H T (unsigned horizon and spawn, T ≤ H)";
            let mut tick = || {
                parts
                    .next()
                    .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
                    .and_then(|s| s.parse::<usize>().ok())
                    .ok_or(usage)
            };
            let horizon = tick()?;
            let spawn = tick()?;
            if spawn > horizon || parts.next().is_some() {
                return Err(usage.into());
            }
            return Ok(Self::Depart(horizon, spawn));
        }
        if matches!(kind, "classes" | "detours") {
            return menus::parse(kind, parts);
        }
        if kind == "turns" {
            let amount = |s: &str| {
                if s.bytes().all(|b| b.is_ascii_digit()) {
                    s.parse::<usize>().ok()
                } else {
                    None
                }
            };
            let wallet = parts
                .next()
                .and_then(amount)
                .ok_or("turns needs an unsigned wallet")?;
            let limit = match parts.next() {
                None => trips::MAX_LABELS,
                Some(s) => amount(s)
                    .filter(|&n| n <= trips::MAX_LABELS)
                    .ok_or("turns label limit must be 0–262144")?,
            };
            if parts.next().is_some() {
                return Err("turns takes a wallet and optional label limit".into());
            }
            return Ok(Self::Turns(wallet, limit));
        }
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
        if kind == "field" {
            return if parts.next().is_none() {
                Ok(Self::Field)
            } else {
                Err("field takes no arguments; select Agents with A or --agent".into())
            };
        }
        if kind == "split" {
            let mut watches = Vec::new();
            for word in parts {
                if watches.len() == 32 {
                    return Err("split accepts at most 32 monitors".into());
                }
                watches.push(point(word).ok_or("expected a monitor x,y")?);
            }
            if watches.is_empty() {
                return Err("split needs at least one monitor x,y".into());
            }
            return Ok(Self::Split(watches));
        }
        if matches!(kind, "cuts" | "backups") {
            let cap = if kind == "backups" && parts.clone().next() == Some("cap") {
                parts.next();
                let mut decimal = || {
                    parts
                        .next()
                        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
                };
                let ceiling = decimal()
                    .and_then(|s| s.parse().ok())
                    .ok_or("backups cap needs an unsigned u128 ceiling and node limit")?;
                // The cap counts branch nodes, each with up to two route searches.
                let node_limit = decimal()
                    .and_then(|s| s.parse().ok())
                    .filter(|&n| n <= 256)
                    .ok_or("backups cap needs a node limit from 0 to 256")?;
                Some(trips::BackupCap {
                    ceiling,
                    node_limit,
                })
            } else {
                None
            };
            let limit = if kind == "cuts" {
                Some(
                    parts
                        .next()
                        .and_then(|s| s.parse().ok())
                        .filter(|&n| n <= 32)
                        .ok_or("cuts needs a pair limit from 0 to 32 then x,y")?,
                )
            } else {
                None
            };
            let mut doors = Vec::new();
            for word in parts {
                if doors.len() == 32 {
                    return Err(format!("{kind} accepts at most 32 doors"));
                }
                doors.push(point(word).ok_or("expected an open door x,y")?);
            }
            let Some(limit) = limit else {
                return Ok(Self::Backups(doors, cap));
            };
            if doors.is_empty() {
                return Err("cuts needs at least one door x,y".into());
            }
            return Ok(Self::Cuts(limit, doors));
        }
        let cell_value = |word: &'a str| {
            let invalid = || format!("expected x,y=value, got {word}");
            let (xy, value) = word.split_once('=').ok_or_else(invalid)?;
            Ok((point(xy).ok_or_else(invalid)?, value))
        };
        if kind == "pins" {
            let cells = parts.map(cell_value).collect::<Result<Vec<_>, String>>()?;
            if cells.is_empty()
                || cells.iter().any(|(_, walk)| {
                    *walk != "-"
                        && (walk.is_empty() || !walk.chars().all(|c| "NESWnesw".contains(c)))
                })
            {
                return Err("expected post=walk, e.g. pins 1,1=SSSEEE".into());
            }
            return Ok(Self::Pins(cells));
        }
        let write = |word| {
            let (cell, value) = cell_value(word)?;
            let toll = match value {
                "x" => None,
                _ => Some(
                    value
                        .parse()
                        .map_err(|_| "expected a positive entry price or x")?,
                ),
            };
            Ok((cell, toll))
        };
        if matches!(kind, "repair" | "visits") {
            let mut batches = input.trim().split(';');
            let mut first = batches.next().unwrap().split_whitespace().skip(1);
            let rank = if kind == "visits" {
                Some(
                    first
                        .next()
                        .and_then(|v| v.parse::<NonZeroUsize>().ok())
                        .ok_or("visits needs a one-based expansion rank then x,y=value")?,
                )
            } else {
                None
            };
            let mut edits = vec![first.map(write).collect::<Result<Vec<_>, String>>()?];
            for batch in batches {
                if edits.len() == 16 {
                    return Err("limit 16 edit batches".into());
                }
                edits.push(
                    batch
                        .split_whitespace()
                        .map(write)
                        .collect::<Result<_, String>>()?,
                );
            }
            if edits.iter().any(Vec::is_empty) {
                return Err("each batch needs edits: x,y=value".into());
            }
            if let Some(rank) = rank {
                if edits[0].len() > 8
                    || edits
                        .iter()
                        .skip(1)
                        .any(|batch| batch.iter().map(|w| w.0).ne(edits[0].iter().map(|w| w.0)))
                {
                    return Err("repeat 1–8 gates in the same order in every batch".into());
                }
                return Ok(Self::Visits(rank.get(), edits));
            }
            return Ok(Self::Repair(edits));
        }
        let writes = parts.map(write).collect::<Result<Vec<Write>, String>>()?;
        if writes.is_empty() {
            return Err(
                "use clearance, shortcut, assign, delays, depart, reroute, fares, count, walks, turns, backups, classes, detours, field, repair, split, yen, cuts, doors, visits, band, pins or toll".into(),
            );
        }
        match kind {
            "doors" => Ok(Self::Doors(writes)),
            "band" => Ok(Self::Band(writes)),
            "toll" => match writes.as_slice() {
                &[(cell, Some(price))] => Ok(Self::Toll(cell, price)),
                _ => Err("toll needs one open cell and a positive price".into()),
            },
            _ => Err(
                "expected clearance, shortcut, assign, delays, depart, reroute, fares, count, walks, turns, backups, classes, detours, field, repair, split, yen, cuts, doors, visits, band, pins or toll"
                    .into(),
            ),
        }
    }

    pub(crate) fn id(&self) -> SolverId {
        SolverId(match self {
            Self::Clearance(_) => "route-clearance",
            Self::Shortcut(_) => "shortcut-waypoints",
            Self::Assign => condor_grid::MapfTargetAssignment::NAME,
            Self::Delays(..) => "bay-delays",
            Self::Depart(..) => "departure-windows",
            Self::Reroute(..) => "reroute-after-closure",
            Self::Fares(_) => "fare-menu",
            Self::Count(_) => condor_grid::ShortestPathCount::NAME,
            Self::Walks(..) => condor_grid::AllOptimalPaths::NAME,
            Self::Turns(..) => "turn-budget",
            Self::Backups(..) => "backup-routes",
            Self::Classes(_) => "route-classes",
            Self::Detours(..) => "two-step-detours",
            Self::Field => "canonical-astar-field",
            Self::Repair(_) => "repairable-astar-field",
            Self::Visits(..) => "door-visits",
            Self::Split(_) => "load-split",
            Self::Yen(_) => YenKShortest::NAME,
            Self::Cuts(..) => "door-pairs",
            Self::Doors(_) => "door-atlas",
            Self::Band(_) => "edit-band",
            Self::Pins(_) => "route-pins",
            Self::Toll(..) => "toll-windows",
        })
    }
}

/// Preview input and decision for a single Agent or a whole batch. Profiles
/// preserve integer prices as decimal text and omit the editor's selection index.
#[derive(Debug, Clone, Serialize)]
pub struct Preview {
    pub input: String,
    /// Inclusive tolls preserving A* steps or absence for every start to this
    /// Goal. A saved alternative can lose a tie even within this window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusive_window: Option<[usize; 2]>,
    #[serde(flatten)]
    pub(crate) backup_cap: Option<trips::BackupCap>,
    #[serde(flatten)]
    pub decision: Decision,
    #[serde(skip)]
    pub(crate) selected: usize,
}

/// A Yen or cheapest-walk result, ranked from one in the returned list.
#[derive(Debug, Clone, Serialize)]
pub struct Alternative {
    rank: usize,
    price: String,
    #[serde(serialize_with = "serialize_walk")]
    walk: Path,
}

fn alternatives(paths: Vec<Path>) -> Vec<Alternative> {
    paths
        .into_iter()
        .enumerate()
        .map(|(i, walk)| Alternative {
            rank: i + 1,
            price: walk.cost().to_string(),
            walk,
        })
        .collect()
}

/// One successful trip to a shared Goal cell, identified by Agent iid.
#[derive(Debug, Clone, Serialize)]
pub struct SharedRoute {
    iid: String,
    start: [usize; 2],
    price: String,
    #[serde(serialize_with = "serialize_walk")]
    walk: Path,
}

/// Load at a distinct monitored cell in a split. Starts count; the Goal does not.
#[derive(Debug, Clone, Serialize)]
pub struct Monitor {
    pub cell: [usize; 2],
    pub load: usize,
}

// Compact, replayable directions distinguish equal-cost routes without polylines.
fn serialize_walk<S: serde::Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    serialize_steps(path.steps(), serializer)
}

fn serialize_steps<S: serde::Serializer>(
    steps: &[Point],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let walk = directions(steps);
    serializer.serialize_str(if walk.is_empty() { "-" } else { &walk })
}

fn directions(points: &[Point]) -> String {
    let mut walk = String::with_capacity(points.len());
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        walk.push(if a == b {
            '.'
        } else if b.x > a.x {
            'E'
        } else if b.x < a.x {
            'W'
        } else if b.y > a.y {
            'S'
        } else {
            'N'
        });
    }
    walk
}

/// A minimal set of one or two listed doors that blocks every cheapest walk.
#[derive(Debug, Clone, Serialize)]
pub struct Cut {
    pub cells: Vec<[usize; 2]>,
    #[serde(flatten)]
    pub effect: Effect,
}

/// Trip cost or loss of connectivity with just this cut closed.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "effect", rename_all = "snake_case")]
pub enum Effect {
    Increased { price: String },
    Disconnected,
}

/// Tagged preview evidence for profiles and playback. Joint and shared-goal
/// requests keep batch evidence in [`RunReport::shared_preview`] and separate
/// decisions for each Agent. A refusal does not establish that no path exists.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum Decision {
    Clearance(Box<TicketPlan>),
    Impossible,
    Invalid {
        reason: String,
    },
    Shortcut {
        original: Vec<[f64; 2]>,
        #[serde(flatten)]
        result: ShortcutResult,
    },
    Departures(Box<Departure>),
    Reroute(Box<Closure>),
    Order {
        direct_hit: bool,
        changed: bool,
    },
    Timed {
        fixed: bool,
        spawn: usize,
        arrival: usize,
    },
    Interchangeable {
        hop_bound: usize,
        bays: Vec<Bay>,
        #[serde(flatten)]
        result: BayResult,
    },
    Bay {
        index: usize,
        goal_iid: String,
        scheduled: bool,
    },
    NoRescue,
    Turns {
        wallet: String,
        label_limit: usize,
        thresholds: Vec<Threshold>,
        #[serde(flatten)]
        result: TurnResult,
    },
    Backups {
        start: [usize; 2],
        goal: [usize; 2],
        doors: Vec<[usize; 2]>,
        total: String,
        routes: Box<[BackupCard; 2]>,
    },
    NoPair,
    Fares {
        cap: String,
        fares: Box<[Fare; 9]>,
    },
    Cheapest {
        budget: Option<usize>,
        visits: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        cap: Option<usize>,
        #[serde(flatten)]
        result: Cheapest,
    },
    Classes {
        price: String,
        #[serde(flatten)]
        menu: Menu,
    },
    Detours {
        optimum: usize,
        cap: Option<String>,
        #[serde(flatten)]
        menu: Menu,
    },
    Repair {
        goal: [usize; 2],
        rounds: Vec<Round>,
    },
    Visits {
        rank: usize,
        budget: Option<usize>,
        rounds: Vec<Round>,
    },
    Exhausted,
    Field {
        goal: [usize; 2],
        requested: usize,
        routes: Vec<SharedRoute>,
    },
    Split {
        goal: [usize; 2],
        routes: Vec<SharedRoute>,
        monitors: Vec<Monitor>,
        peak: usize,
        cut: Vec<[usize; 2]>,
    },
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
    /// A toll change affects A* steps or availability at this witness start.
    /// The preview does not search for a replacement path.
    Replan {
        start: [usize; 2],
    },
    Refused {
        reason: String,
    },
}

impl Preview {
    fn new(input: impl Into<String>, decision: Decision) -> Self {
        Self {
            input: input.into(),
            inclusive_window: None,
            backup_cap: None,
            decision,
            selected: 0,
        }
    }

    /// Classifies the decision or selected round. `Found` includes reports
    /// without a walk, such as counts, door cuts, and assignment bounds.
    pub fn quality(&self) -> RouteQuality {
        match &self.decision {
            Decision::Clearance(_) => RouteQuality::Found,
            Decision::Impossible => RouteQuality::NoPath,
            Decision::Shortcut {
                result: ShortcutResult::Found { .. },
                ..
            } => RouteQuality::Found,
            Decision::Departures(d) => d.quality(),
            Decision::Reroute(c) => c.quality(),
            Decision::Order { .. } | Decision::Timed { .. } => RouteQuality::Found,
            Decision::Interchangeable {
                result: BayResult::NoRescue { .. },
                ..
            }
            | Decision::NoRescue => RouteQuality::NoPath,
            Decision::Interchangeable { .. } | Decision::Bay { .. } => RouteQuality::Found,
            Decision::Turns {
                result: TurnResult::Selected { .. },
                ..
            }
            | Decision::Backups { .. } => RouteQuality::Found,
            Decision::Turns { .. } | Decision::NoPair => RouteQuality::NoPath,
            Decision::Fares { .. } => RouteQuality::Found,
            Decision::Cheapest { result, .. } => match result {
                Cheapest::Count { .. } | Cheapest::Walks { .. } => RouteQuality::Found,
                Cheapest::NoPath => RouteQuality::NoPath,
                Cheapest::Exhausted => RouteQuality::Error,
            },
            Decision::Classes { menu, .. } | Decision::Detours { menu, .. } => menu.quality(),
            Decision::Repair { rounds, .. } | Decision::Visits { rounds, .. } => {
                rounds[self.selected].quality()
            }
            Decision::Field { routes, .. } if routes.is_empty() => RouteQuality::NoPath,
            Decision::Field {
                routes, requested, ..
            } if routes.len() < *requested => RouteQuality::Partial,
            Decision::Field { .. }
            | Decision::Split { .. }
            | Decision::Route { .. }
            | Decision::Ranked { .. }
            | Decision::DoorPairs { .. } => RouteQuality::Found,
            Decision::NoPath => RouteQuality::NoPath,
            _ => RouteQuality::Error,
        }
    }

    /// Formats the currently inspected choice, which may differ from the
    /// route in playback when browsing thresholds or other evidence.
    pub fn summary(&self) -> String {
        let result = match &self.decision {
            Decision::Clearance(plan) => format!(
                "Edit {}/{} · pause {}",
                self.selected,
                plan.edits,
                plan.required.len()
            ),
            Decision::Impossible => "impossible: no corner edit sequence".into(),
            Decision::Invalid { reason } => format!("invalid: {reason}"),
            Decision::Shortcut { original, result } => match result {
                ShortcutResult::Found {
                    kept_indices,
                    length,
                } => {
                    format!(
                        "Length {length:.6} · skipped {} of {}",
                        original.len() - kept_indices.len(),
                        original.len()
                    )
                }
                ShortcutResult::Refused { reason } => reason.clone(),
            },
            Decision::Departures(d) => d.summary(),
            Decision::Reroute(c) => c.summary(),
            Decision::Order {
                direct_hit,
                changed,
            } => if *direct_hit {
                "direct hit · changed"
            } else if *changed {
                "changed"
            } else {
                "kept"
            }
            .into(),
            Decision::Timed {
                fixed,
                spawn,
                arrival,
            } => {
                let role = if *fixed { "● fixed" } else { "@ courier" };
                format!("{role} · spawn {spawn} → arrive {arrival}")
            }
            Decision::Interchangeable {
                hop_bound, result, ..
            } => match result {
                BayResult::BoundOnly => {
                    format!("Interchangeable · {hop_bound} hop bound · no plan")
                }
                BayResult::Scheduled { delayed, .. } => format!(
                    "Interchangeable · {hop_bound} moves · {} delayed",
                    delayed.len()
                ),
                BayResult::NoRescue { horizon } => {
                    format!("No rescue · {hop_bound} hop bound · horizon {horizon}")
                }
            },
            Decision::Bay {
                index,
                goal_iid,
                scheduled,
            } => {
                let kind = if *scheduled { "park" } else { "bound only" };
                format!("B{index} Goal {goal_iid} · {kind}")
            }
            Decision::NoRescue => "no rescue at minimum moves within horizon and dates +1".into(),
            Decision::Turns { wallet, result, .. } => {
                format!("Wallet {wallet} · {}", result.summary())
            }
            Decision::Backups { total, routes, .. } => format!(
                "Backup {}/2 · fare {} · total {total}",
                self.selected + 1,
                routes[self.selected].fare
            ),
            Decision::NoPair if self.backup_cap.is_some() => "no affordable pair".into(),
            Decision::NoPair => "no backup pair".into(),
            Decision::Fares { fares, .. } => {
                let fare = &fares[self.selected];
                format!("Fare {} · routes {}", fare.price, fare.count_label())
            }
            Decision::Cheapest { result, .. } => result.summary(self.selected),
            Decision::Classes { menu, .. } | Decision::Detours { menu, .. } => menu.summary(),
            Decision::Repair {
                rounds,
                goal: [x, y],
            } => {
                let round = &rounds[self.selected];
                format!(
                    "Repair {}/{} · {} → {x},{y}",
                    self.selected,
                    rounds.len() - 1,
                    round.summary()
                )
            }
            Decision::Visits { rounds, .. } => {
                format!(
                    "Visits {}/{} · {}",
                    self.selected,
                    rounds.len() - 1,
                    rounds[self.selected].summary()
                )
            }
            Decision::Exhausted => "budget exhausted".into(),
            Decision::Field {
                goal: [x, y],
                requested,
                routes,
            } => {
                format!("A* Field · {}/{requested} routes → {x},{y}", routes.len())
            }
            Decision::Split {
                goal: [x, y],
                routes,
                peak,
                cut,
                ..
            } => {
                format!(
                    "Load Split · peak {peak} · cut {} · {} routes → {x},{y}",
                    cut.len(),
                    routes.len()
                )
            }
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
            Decision::NoPath
                if self.input.starts_with("yen")
                    || self.input.starts_with("classes")
                    || self.input == "field" =>
            {
                "no representable path".into()
            }
            Decision::NoPath => "no path".into(),
            Decision::Replan { start: [x, y] } => format!("replan ({x},{y})"),
            Decision::Refused { reason } => reason.clone(),
        };
        match self.inclusive_window {
            Some([low, high]) => format!("{result} · A* {low}..={high}"),
            None => result,
        }
    }

    pub(crate) fn status(&self) -> String {
        if self.backup_cap.is_none() {
            return format!("{} · {}", self.summary(), self.input);
        }
        let Decision::Backups { routes, .. } = &self.decision else {
            return self.summary();
        };
        let card = self.selected + 1;
        let doors = &routes[self.selected].uses;
        if doors.is_empty() {
            return format!("Card {card} uses no listed doors");
        }
        let mut status = format!("Card {card} uses");
        for [x, y] in doors {
            status.push_str(&format!(" {x},{y}"));
        }
        status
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

    pub(crate) fn selected_monitor(&self) -> Option<(usize, &Monitor)> {
        let Decision::Split { monitors, .. } = &self.decision else {
            return None;
        };
        Some((self.selected + 1, monitors.get(self.selected)?))
    }

    pub(crate) fn cycle(&mut self, forward: bool, route: Option<&mut Vec<RoutePoint>>) -> bool {
        if let Decision::Clearance(plan) = &self.decision {
            return route.is_some_and(|route| plan.step(&mut self.selected, forward, route));
        }
        if let Decision::Departures(d) = &mut self.decision {
            if !d.can_browse() {
                return false;
            }
            d.cycle(forward);
            self.input = format!("depart {} {}", d.horizon, d.spawn);
            return true;
        }
        let mut walks = None;
        let count = match &self.decision {
            Decision::Shortcut { original, .. } => original.len(),
            Decision::Interchangeable { bays, .. } => bays.len(),
            Decision::Reroute(c) => c.orders.len(),
            Decision::Turns { thresholds, .. } => thresholds.len(),
            Decision::Backups { routes, .. } => routes.len(),
            Decision::Fares { fares, .. } => fares.len(),
            Decision::Repair { rounds, .. } | Decision::Visits { rounds, .. } => rounds.len(),
            Decision::Ranked { alternatives, .. }
            | Decision::Cheapest {
                result: Cheapest::Walks { alternatives, .. },
                ..
            } => {
                walks = Some(alternatives);
                alternatives.len()
            }
            Decision::DoorPairs { singles, pairs, .. } => singles.len() + pairs.len(),
            Decision::Split { monitors, .. } => monitors.len(),
            _ => return false,
        };
        if count < 2 {
            return false;
        }
        self.selected = (self.selected + if forward { 1 } else { count - 1 }) % count;
        if let Some(route) = route {
            if let Some(alternatives) = walks {
                *route = grid_route_points(&alternatives[self.selected].walk);
            } else if let Decision::Backups { routes, .. } = &self.decision {
                *route = route_points(&routes[self.selected].walk);
            }
        }
        true
    }
}

/// Session pins for one trip. Each supplied walk sets a signed crossing count
/// above its post. Rechecks use the pins rather than replaying the walks.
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
    // A post survives only consecutive revisions with the same blocked value.
    // A gap could hide removal and undo, since IntGrid cells have no entity iid.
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

fn step_from(cell: Point, step: u8) -> Result<Point, String> {
    let (dx, dy) = match step.to_ascii_uppercase() {
        b'N' => (0, -1),
        b'E' => (1, 0),
        b'S' => (0, 1),
        b'W' => (-1, 0),
        _ => return Err("use N/E/S/W steps".into()),
    };
    Ok(Point::new(
        cell.x.wrapping_add_signed(dx),
        cell.y.wrapping_add_signed(dy),
    ))
}

fn pick(grid: &Grid, trip: &Trip, post: RoutePost, walk: &str) -> Result<RoutePin, String> {
    let mut cell = trip.start;
    let mut steps = vec![cell];
    let mut price = 0usize;
    if walk != "-" {
        for step in walk.bytes() {
            cell = step_from(cell, step)?;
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
        route_points(cells),
    )
}

fn route_points(cells: &[Point]) -> Vec<RoutePoint> {
    cells
        .iter()
        .enumerate()
        .map(|(turn, p)| RoutePoint::grid(turn, p.x, p.y))
        .collect()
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

/// Evaluates one preview without mutating the document or solver session.
/// The editor can retain pins across requests; the runner starts without pins.
/// Only `assign any` and `delays any` substitute interchangeable Goals for
/// named assignments.
pub(crate) fn run_preview(
    world: &WorldSession,
    surface: &ActiveSurface,
    session: &SolverSession,
    selected: Option<&str>,
    input: &str,
    saved: &mut Option<SavedPins>,
) -> Result<RunReport, String> {
    let started = Instant::now();
    let input = input.trim();
    let budget = session.settings.budget_expansions;
    let request = if input == "pins" && budget.is_none() {
        Request::Pins(vec![])
    } else {
        Request::parse(input, budget)?
    };
    let joint = matches!(request, Request::Assign | Request::Delays(..));
    if joint || matches!(request, Request::Reroute(..)) {
        bays::check_level(surface, &world.assignment, &session.case_selection)?;
    }
    // An explicit preview selection can identify a different case without
    // changing which case the next solver run will use.
    let mut selection = session.case_selection.clone();
    let menu = matches!(
        request,
        Request::Classes(_)
            | Request::Clearance(_)
            | Request::Detours(..)
            | Request::Fares(_)
            | Request::Count(_)
            | Request::Walks(..)
            | Request::Turns(..)
            | Request::Backups(..)
    );
    // Unlike a grid baseline, fares and clearance cannot substitute a snapped
    // trip for continuous endpoints or a single Agent for a joint plan.
    if matches!(request, Request::Fares(_) | Request::Clearance(_))
        && (super::effective_endpoint_space(surface) != crate::corpus::EndpointSpace::Cell
            || super::effective_execution_mode(surface) == crate::corpus::ExecutionMode::JointMapf)
    {
        let kind = input.split_whitespace().next().unwrap();
        return Err(format!("{kind}: one cell trip, no joint plans"));
    }
    let shortcut = matches!(request, Request::Shortcut(_));
    if shortcut
        && surface.contract.as_ref().is_some_and(|contract| {
            contract.endpoint_space != crate::corpus::EndpointSpace::GridContinuous
                || contract.execution_mode != crate::corpus::ExecutionMode::IndependentQueries
        })
    {
        return Err("shortcut needs an independent any-angle trip (GridContinuous)".into());
    }
    let picked = selected.filter(|_| menu || shortcut);
    let filter = world.assignment.participant_filter.as_ref().filter(|_| {
        menu || shortcut
            || matches!(
                request,
                Request::Field | Request::Split(_) | Request::Repair(_) | Request::Visits(..)
            )
    });
    if matches!(selection, CaseSelection::One(_)) && (picked.is_some() || filter.is_some()) {
        let case = execution_cases(surface, &world.assignment.config.agent_identifier)
            .into_iter()
            .find(|case| {
                picked.is_none_or(|id| case.agent_iids.iter().any(|iid| iid == id))
                    && filter.is_none_or(|ids| ids.iter().all(|iid| case.agent_iids.contains(iid)))
            })
            .ok_or("select Agents from one case with --agent")?;
        selection = CaseSelection::One(case.case_id);
    }
    // These descriptors supply compatibility rules, not the search to run.
    // Shortcuts require unit-cost grids; A* also accepts weighted grids.
    let model = if shortcut {
        "any-angle-anya"
    } else {
        "grid-astar"
    };
    let grid_desc = all_descriptors()
        .iter()
        .find(|d| d.id.0 == model)
        .expect("registered grid model");
    compatibility(
        grid_desc,
        surface,
        &world.assignment,
        &session.projection_ids,
        &selection,
        !joint, // A named pair is not a prerequisite for interchangeable bays.
    )
    .map_err(|e| e.to_string())?;
    if surface.int_grid_csv.len() > 16_384 {
        match request {
            _ if menu => {
                return Err("route menus: limit 16384 grid cells".into());
            }
            Request::Yen(_) => return Err("Yen: limit 16384 grid cells".into()),
            Request::Cuts(..) => return Err("Door Pairs: limit 16384 grid cells".into()),
            Request::Visits(..) => return Err("Door Visits: limit 16384 grid cells".into()),
            Request::Field | Request::Split(_) | Request::Repair(_) => {
                return Err("shared goal: limit 16384 grid cells".into());
            }
            _ => {}
        }
    }
    let grid = project_grid(surface).map_err(|e| e.to_string())?.grid;
    let mut report = match &request {
        Request::Reroute(horizon, closed) => {
            let pairs = collect_pairs_for_case(surface, &world.assignment, &selection);
            reroute::run(
                grid,
                pairs,
                &world.assignment,
                *horizon,
                *closed,
                request.id(),
            )?
        }
        Request::Depart(horizon, spawn) => {
            // The filter selects the courier, not the fixed traffic around it.
            let mut all = world.assignment.clone();
            let filter = all.participant_filter.take();
            bays::check_level(surface, &all, &selection)?;
            let courier = match (selected, &filter) {
                (Some(iid), None) => iid,
                (None, Some(ids)) if ids.len() == 1 => ids.first().unwrap(),
                _ => return Err("select one courier with A or --agent".into()),
            };
            let pairs = collect_pairs_for_case(surface, &all, &selection);
            departures::run(grid, pairs, &all, courier, *horizon, *spawn, request.id())?
        }
        Request::Assign | Request::Delays(..) => {
            bays::run(&grid, surface, &world.assignment, input, &request)?
        }
        Request::Field | Request::Split(_) | Request::Repair(_) => {
            let pairs = collect_pairs_for_case(surface, &world.assignment, &selection);
            if let Some(filter) = &world.assignment.participant_filter
                && filter.len() != pairs.len()
            {
                return Err("some selected Agents are outside the active cases".into());
            }
            shared_preview(&grid, pairs, selected, input, &request)?
        }
        _ => {
            // An outer vertex can be legal even when its pixel pivot is not in a cell.
            let collect = if shortcut {
                collect_geometry_pairs_for_case
            } else {
                collect_pairs_for_case
            };
            let mut pairs = collect(surface, &world.assignment, &selection);
            if let Some(iid) = selected {
                pairs.retain(|(agent, _)| agent == iid);
            }
            if pairs.len() != 1 {
                return Err("select one Agent with A or --agent".into());
            }
            let pair = pairs.pop().unwrap();
            let id = request.id();
            if let Request::Shortcut(stops) = request {
                shortcut::run(&grid, surface, pair, stops, input, id)?
            } else if matches!(request, Request::Visits(..)) {
                rounds::visits(grid, pair, &request, budget, input)?
            } else {
                single_preview(world, surface, &grid, pair, input, request, saved)?
            }
        }
    };
    report.case_selection = selection;
    report.input_revision = world.document_revision;
    report.assignment_revision = world.case_revision();
    stamp_report_identity(&mut report, surface, Some(world.surface_key()));
    report.solve_ms = started.elapsed().as_secs_f64() * 1000.0;
    Ok(report)
}

// Field, repair, and split group by destination cell, even across Goal iids.
// An editor pick anchors a group; an unanchored batch must already agree.
fn shared_preview(
    grid: &Grid,
    pairs: Vec<AgentPair>,
    selected: Option<&str>,
    input: &str,
    request: &Request<'_>,
) -> Result<RunReport, String> {
    let anchor = match selected {
        Some(id) => pairs.iter().find(|(iid, _)| iid == id),
        None => pairs.first(),
    }
    .ok_or("select an Agent in this case with A or --agent")?;
    let goal = anchor.1.as_ref().map_err(String::clone)?.1;
    let mut starts = Vec::new();
    for (iid, pair) in pairs {
        let (start, destination, _) = pair.map_err(|e| format!("Agent {iid}: {e}"))?;
        if destination == goal {
            starts.push((iid, start));
        } else if selected.is_none() {
            return Err("different Goal cells; pick a group with A or filter --agent IDs".into());
        }
    }
    if starts.len() > 64 {
        return Err("shared goal: limit 64 Agents; narrow the case or --agent list".into());
    }
    // Load Split's dense order ids follow full Agent iid order, not cell order.
    starts.sort_unstable();
    if let Request::Repair(batches) = request {
        return rounds::repair(grid, goal, &starts, batches, input, request.id());
    }
    let mut agents = BTreeMap::new();
    let mut routes = Vec::new();
    let preview = |decision| Preview::new(input, decision);
    let mut record = |index: usize, result: Result<Option<Path>, String>| {
        let (iid, start) = &starts[index];
        let (decision, route) = match result {
            Ok(Some(walk)) => {
                let price = walk.cost().to_string();
                let route = grid_route_points(&walk);
                routes.push(SharedRoute {
                    iid: iid.clone(),
                    start: [start.x, start.y],
                    price: price.clone(),
                    walk,
                });
                (Decision::Route { price }, route)
            }
            Ok(None) => (Decision::NoPath, vec![]),
            Err(reason) => (Decision::Refused { reason }, vec![]),
        };
        agents.insert(
            iid.clone(),
            AgentOutcome::Preview {
                preview: preview(decision),
                route,
            },
        );
    };
    let cell = [goal.x, goal.y];
    // Split needs one complete dispatch to report peak load and its cut.
    // Independent field queries can still return routes for a subset of starts.
    let decision = if let Request::Split(watches) = request {
        let orders = starts
            .iter()
            .enumerate()
            .map(|(i, &(_, p))| (i as u64, p))
            .collect();
        match LoadSplit::new(grid, goal, watches).and_then(|planner| planner.dispatch(&orders)) {
            Ok(plan) => {
                let mut loads: BTreeMap<_, usize> = watches
                    .iter()
                    .filter(|&&p| p != goal)
                    .map(|&p| (p, 0))
                    .collect();
                for (id, path) in plan.routes {
                    for p in path.steps() {
                        if let Some(load) = loads.get_mut(p) {
                            *load += 1;
                        }
                    }
                    record(id as usize, Ok(Some(path)));
                }
                Decision::Split {
                    goal: cell,
                    routes,
                    peak: plan.peak,
                    cut: plan.cut.iter().map(|p| [p.x, p.y]).collect(),
                    monitors: loads
                        .into_iter()
                        .map(|(p, load)| Monitor {
                            cell: [p.x, p.y],
                            load,
                        })
                        .collect(),
                }
            }
            Err(error) => {
                let reason = match error {
                    LoadSplitError::InvalidMonitor(p) => {
                        format!("invalid monitor: {},{} must be open", p.x, p.y)
                    }
                    LoadSplitError::InvalidStart(id) => {
                        format!("invalid start: {}", starts[id as usize].0)
                    }
                    LoadSplitError::NoRepresentableRoute(id) => {
                        format!("no representable route: {}", starts[id as usize].0)
                    }
                    _ => error.to_string(),
                };
                for i in 0..starts.len() {
                    record(i, Err(reason.clone()));
                }
                Decision::Refused { reason }
            }
        }
    } else {
        let field = CanonicalAStarField::new(grid, goal).map_err(|e| e.to_string())?;
        for (i, &(_, start)) in starts.iter().enumerate() {
            record(i, field.query(start).map_err(|e| e.to_string()));
        }
        Decision::Field {
            goal: cell,
            requested: starts.len(),
            routes,
        }
    };
    let mut report = batch_from_agents(request.id(), agents, vec![]);
    report.shared_preview = Some(preview(decision));
    Ok(report)
}

fn single_preview(
    world: &WorldSession,
    surface: &ActiveSurface,
    grid: &Grid,
    (agent, pair): AgentPair,
    input: &str,
    request: Request<'_>,
    saved: &mut Option<SavedPins>,
) -> Result<RunReport, String> {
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
    let recheck = input == "pins";
    if !grid.is_walkable(start) || !grid.is_walkable(goal) {
        return Err("Agent and Goal must be open".into());
    }
    let id = request.id();
    let mut input = input.to_owned();
    let mut inclusive_window = None;
    let mut backup_cap = None;
    let (decision, route) = match request {
        Request::Shortcut(_)
        | Request::Assign
        | Request::Delays(..)
        | Request::Depart(..)
        | Request::Reroute(..)
        | Request::Field
        | Request::Split(_)
        | Request::Repair(_)
        | Request::Visits(..) => {
            unreachable!("batch preview")
        }
        Request::Clearance(query) => query.run(grid, start, goal),
        Request::Classes(rank) => menus::classes(grid, start, goal, rank)?,
        Request::Detours(target, cap) => menus::detours(grid, start, goal, target, cap)?,
        Request::Fares(cap) => (menus::fares(grid, start, goal, cap)?, vec![]),
        Request::Count(budget) => menus::cheapest(grid, start, goal, None, budget)?,
        Request::Walks(cap, budget) => menus::cheapest(grid, start, goal, Some(cap), budget)?,
        Request::Turns(wallet, limit) => trips::turns(grid, start, goal, wallet, limit),
        Request::Backups(doors, cap) => {
            backup_cap = cap;
            trips::backups(grid, start, goal, &doors, cap)
        }
        Request::Yen(k) => {
            let request = SearchRequest::new(start, goal)
                .with_budget(SearchBudget::max_expansions(8_388_608));
            match (YenKShortest { k }).k_shortest(grid, request) {
                Ok(condor_grid::SearchOutcome::Found { path, .. }) => {
                    let route = grid_route_points(&path[0]);
                    (
                        Decision::Ranked {
                            requested: k,
                            alternatives: alternatives(path),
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
    let selected = match &decision {
        Decision::Turns {
            thresholds,
            result: TurnResult::Selected { fare, .. },
            ..
        } => thresholds
            .iter()
            .position(|t| t.fare == *fare)
            .expect("selected threshold"),
        _ => 0,
    };
    let preview = Preview {
        input,
        inclusive_window,
        backup_cap,
        decision,
        selected,
    };
    let outcome = AgentOutcome::Preview { preview, route };
    Ok(batch_from_agents(id, [(agent, outcome)].into(), vec![]))
}
