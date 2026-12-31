//! Turn-budget and backup-route previews for a single Agent. The former
//! minimizes bends within a fare limit, then price. The latter minimizes
//! combined fare for two walks that share no listed door.

use condor_grid::{BackupRoutes, BackupRoutesError, TurnBudget, TurnBudgetError};

use super::{
    Decision, Grid, Path, Point, RoutePoint, Serialize, grid_route_points, route_points,
    serialize_steps, serialize_walk,
};

pub(super) const MAX_LABELS: usize = 262_144;

pub const TURN_HELP: &str = "turns 6   Wallet 6, start free
Fewest bends, then cheapest fare.
turns 6 1000   Optional label limit
0–262144 (default max), seed and goals
count. Refusal gives no partial menu.
< > inspect thresholds, wallet stays.
Space plays. P turns N to change wallet.
One Agent: A or --agent · tiny-atlas-1
16,384 cells. No expansion budget.";

pub const BACKUP_HELP: &str = "backups 1,0 0,1   One door can close
backups cap 6 8 1,0 0,1   tiny-atlas-1
Each fare ≤ 6, at most 8 nodes (0–256)
Up to two searches per node.
Min total. Other cells may overlap.
0–32 distinct open x,y. No endpoints.
Door marks: 1 or 2 uses it, – neither.
< > switch and rewind · Space play
One Agent: A or --agent · 16,384 cells
Node limit? Retry with more nodes.";

/// Fare at which a bend count becomes affordable. Browsing thresholds does
/// not replace the walk selected by the requested wallet.
#[derive(Debug, Clone, Serialize)]
pub struct Threshold {
    pub(crate) fare: String,
    pub(crate) bends: usize,
}

/// Wallet choice. `Unaffordable` means all menu prices exceed the wallet;
/// `NoPath` means it has no representable route at any price.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum TurnResult {
    Selected {
        fare: String,
        bends: usize,
        #[serde(serialize_with = "serialize_walk")]
        walk: Path,
    },
    Unaffordable,
    NoPath,
}

impl TurnResult {
    pub(crate) fn summary(&self) -> String {
        match self {
            Self::Selected { fare, bends, .. } => format!("fare {fare} · bends {bends}"),
            Self::Unaffordable => "below minimum fare".into(),
            Self::NoPath => "no representable path".into(),
        }
    }
}

pub(super) fn turns(
    grid: &Grid,
    start: Point,
    goal: Point,
    wallet: usize,
    label_limit: usize,
) -> (Decision, Vec<RoutePoint>) {
    let refused = |error| {
        let reason = match error {
            TurnBudgetError::LabelLimit => format!("turn label limit {label_limit} exceeded"),
            _ => error.to_string(),
        };
        (Decision::Refused { reason }, vec![])
    };
    let menu = match TurnBudget::build(grid, start, goal, label_limit) {
        Ok(menu) => menu,
        Err(error) => return refused(error),
    };
    let (result, route) = match menu.route(wallet) {
        Ok(Some(walk)) => {
            let fare = walk.cost();
            let (_, bends) = menu
                .breakpoints()
                .find(|&(price, _)| price == fare)
                .expect("selected threshold");
            let route = grid_route_points(&walk);
            (
                TurnResult::Selected {
                    fare: fare.to_string(),
                    bends,
                    walk,
                },
                route,
            )
        }
        Ok(None) if menu.breakpoints().next().is_none() => (TurnResult::NoPath, vec![]),
        Ok(None) => (TurnResult::Unaffordable, vec![]),
        Err(error) => return refused(error),
    };
    let thresholds = menu
        .breakpoints()
        .map(|(fare, bends)| Threshold {
            fare: fare.to_string(),
            bends,
        })
        .collect();
    (
        Decision::Turns {
            wallet: wallet.to_string(),
            label_limit,
            thresholds,
            result,
        },
        route,
    )
}

#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct BackupCap {
    #[serde(serialize_with = "decimal")]
    pub ceiling: u128,
    pub node_limit: usize,
}

fn decimal<S: serde::Serializer>(value: &u128, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}

/// One backup walk's exact fare and the listed doors it uses, in input order.
/// Both walks may share cells outside that list.
#[derive(Debug, Clone, Serialize)]
pub struct BackupCard {
    pub fare: String,
    pub uses: Vec<[usize; 2]>,
    #[serde(serialize_with = "serialize_steps")]
    pub(super) walk: Vec<Point>,
}

pub(super) fn backups(
    grid: &Grid,
    start: Point,
    goal: Point,
    doors: &[Point],
    cap: Option<BackupCap>,
) -> (Decision, Vec<RoutePoint>) {
    let result = match cap {
        Some(cap) => {
            BackupRoutes::find_capped(grid, start, goal, doors, cap.ceiling, cap.node_limit)
        }
        None => BackupRoutes::find(grid, start, goal, doors),
    };
    let pair = match result {
        Ok(Some(pair)) => pair,
        Ok(None) => return (Decision::NoPair, vec![]),
        Err(error) => {
            // Reaching the node limit certifies neither a minimum pair nor its absence.
            let decision = match error {
                BackupRoutesError::NodeLimit => Decision::Refused {
                    reason: "node limit reached; no proof".into(),
                },
                BackupRoutesError::Endpoint(_)
                | BackupRoutesError::InvalidDoor(_)
                | BackupRoutesError::EndpointDoor(_)
                | BackupRoutesError::UnavailableDoor(_)
                | BackupRoutesError::DuplicateDoor(_)
                    if cap.is_some() =>
                {
                    Decision::Invalid {
                        reason: error.to_string(),
                    }
                }
                _ => Decision::Refused {
                    reason: error.to_string(),
                },
            };
            return (decision, vec![]);
        }
    };
    let route = route_points(&pair.routes[0]);
    let card = |walk: Vec<Point>, fare: u128| BackupCard {
        fare: fare.to_string(),
        uses: doors
            .iter()
            .filter(|p| walk.contains(p))
            .map(|p| [p.x, p.y])
            .collect(),
        walk,
    };
    let [a, b] = pair.routes;
    (
        Decision::Backups {
            start: [start.x, start.y],
            goal: [goal.x, goal.y],
            doors: doors.iter().map(|p| [p.x, p.y]).collect(),
            total: pair.total.to_string(),
            routes: Box::new([card(a, pair.fares[0]), card(b, pair.fares[1])]),
        },
        route,
    )
}
