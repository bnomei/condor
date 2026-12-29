//! Borrow the current grid for one choice. Only that walk survives the request.

use condor_grid::{DetourRank, RouteClasses, TwoStepDetours};

use super::{
    Decision, Grid, Path, Point, Request, RoutePoint, RouteQuality, Serialize, grid_route_points,
    serialize_walk, step_from,
};

pub const MENU_HELP: &str = "One Agent · tiny-atlas-1 · ranks start at 0
classes 0   Cheapest, equal-toll corner swaps
One per class in point order (W N S E).
≥ means count may saturate at u64::MAX.
detours 0   Simple, shortest + 2, unit only
detours EEESWSES   Identify a NESW walk
Move order W E N S (left right up down).
detours 1 3   Optional cap: first 3 ranks
> means more exist. Cap 0 selects none.
< > cycle · Space play · P clear resets
Rebuild after edits. Ranks may change.
No budgets. Limit 16,384 grid cells.";

pub(crate) enum Target<'a> {
    Rank(u64),
    Walk(&'a str),
}

pub(super) fn parse<'a>(
    kind: &str,
    mut parts: impl Iterator<Item = &'a str>,
) -> Result<Request<'a>, String> {
    let arg = parts.next().unwrap_or_default();
    if kind == "classes" {
        return match (arg.parse(), parts.next()) {
            (Ok(rank), None) => Ok(Request::Classes(rank)),
            _ => Err("classes needs one zero-based rank".into()),
        };
    }
    let target = if let Ok(rank) = arg.parse() {
        Target::Rank(rank)
    } else if !arg.is_empty() && arg.bytes().all(|c| b"NESWnesw".contains(&c)) {
        Target::Walk(arg)
    } else {
        return Err("detours needs a zero-based rank or NESW walk".into());
    };
    let cap = parts
        .next()
        .map(str::parse)
        .transpose()
        .map_err(|_| "expected an unsigned detour cap")?;
    if parts.next().is_some() {
        return Err("detours takes a rank or walk, then an optional cap".into());
    }
    Ok(Request::Detours(target, cap))
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Bound {
    Exact,
    AtLeast,
    MoreThan,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
enum Choice {
    Selected {
        #[serde(serialize_with = "decimal")]
        rank: u64,
        #[serde(serialize_with = "serialize_walk")]
        walk: Path,
    },
    WrongRank,
    NoDetour,
    OutsideCap,
    InvalidWalk,
}

fn decimal<S: serde::Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}

#[derive(Debug, Clone, Serialize)]
pub struct Menu {
    #[serde(serialize_with = "decimal")]
    count: u64,
    bound: Bound,
    #[serde(flatten)]
    choice: Choice,
}

impl Menu {
    pub(crate) fn quality(&self) -> RouteQuality {
        match self.choice {
            Choice::Selected { .. } => RouteQuality::Found,
            Choice::NoDetour => RouteQuality::NoPath,
            _ => RouteQuality::Error,
        }
    }

    pub(crate) fn summary(&self) -> String {
        match self.choice {
            Choice::Selected { rank, .. } => format!("rank {rank}"),
            Choice::WrongRank => "rank unavailable".into(),
            Choice::NoDetour => "connected · no detour".into(),
            Choice::OutsideCap => "valid walk outside cap".into(),
            Choice::InvalidWalk => "invalid detour walk".into(),
        }
    }

    pub(crate) fn can_cycle(&self) -> bool {
        self.count > 1 && matches!(self.choice, Choice::Selected { .. })
    }

    pub(crate) fn count_label(&self) -> String {
        let prefix = match self.bound {
            Bound::Exact => "",
            Bound::AtLeast => "≥",
            Bound::MoreThan => ">",
        };
        format!("{prefix}{}", self.count)
    }

    fn route(&self) -> Vec<RoutePoint> {
        match &self.choice {
            Choice::Selected { walk, .. } => grid_route_points(walk),
            _ => vec![],
        }
    }
}

impl Decision {
    pub(crate) fn next_menu_input(&self, forward: bool) -> Option<String> {
        let (menu, cap) = match self {
            Self::Classes { menu, .. } => (menu, None),
            Self::Detours { menu, cap, .. } => (menu, cap.as_deref()),
            _ => return None,
        };
        let Choice::Selected { rank, .. } = menu.choice else {
            return None;
        };
        // Only an uncapped, strictly overflowing detour menu admits rank MAX.
        let last = if cap.is_none() && matches!(menu.bound, Bound::MoreThan) {
            u64::MAX
        } else {
            menu.count - 1
        };
        if last == 0 {
            return None;
        }
        let next = match (forward, rank) {
            (true, r) if r == last => 0,
            (true, r) => r + 1,
            (false, 0) => last,
            (false, r) => r - 1,
        };
        Some(match self {
            Self::Classes { .. } => format!("classes {next}"),
            _ => match cap {
                Some(cap) => format!("detours {next} {cap}"),
                None => format!("detours {next}"),
            },
        })
    }
}

pub(super) fn classes(
    grid: &Grid,
    start: Point,
    goal: Point,
    rank: u64,
) -> Result<(Decision, Vec<RoutePoint>), String> {
    let index = RouteClasses::build(grid, goal).map_err(|e| e.to_string())?;
    let Some(total) = index.count(start).map_err(|e| e.to_string())? else {
        return Ok((Decision::NoPath, vec![]));
    };
    let menu = Menu {
        count: total.classes,
        bound: if total.classes == u64::MAX {
            Bound::AtLeast
        } else {
            Bound::Exact
        },
        choice: match index.select(start, rank).map_err(|e| e.to_string())? {
            Some(walk) => Choice::Selected { rank, walk },
            None => Choice::WrongRank,
        },
    };
    let route = menu.route();
    Ok((
        Decision::Classes {
            price: total.cost.to_string(),
            menu,
        },
        route,
    ))
}

pub(super) fn detours(
    grid: &Grid,
    start: Point,
    goal: Point,
    target: Target<'_>,
    cap: Option<u64>,
) -> Result<(Decision, Vec<RoutePoint>), String> {
    let Some(index) = TwoStepDetours::build(grid, start, goal, cap).map_err(|e| e.to_string())?
    else {
        return Ok((Decision::NoPath, vec![]));
    };
    let total = index.count();
    let result = match target {
        Target::Rank(rank) => DetourRank::At(rank),
        Target::Walk(moves) if moves.len() != index.optimum() + 2 => DetourRank::Invalid,
        Target::Walk(moves) => {
            let mut points = Vec::with_capacity(moves.len() + 1);
            let mut p = start;
            points.push(p);
            for step in moves.bytes() {
                p = step_from(p, step)?;
                points.push(p);
            }
            index.rank(&points)
        }
    };
    let choice = match result {
        DetourRank::Invalid => Choice::InvalidWalk,
        DetourRank::OutsideCap => Choice::OutsideCap,
        DetourRank::At(rank) => match index
            .select(rank)
            .map_err(|_| "cannot allocate detour walk; retry this rank")?
        {
            Some(walk) => Choice::Selected { rank, walk },
            None if total.value == 0 && !total.clipped => Choice::NoDetour,
            None => Choice::WrongRank,
        },
    };
    let menu = Menu {
        count: total.value,
        bound: if total.clipped {
            Bound::MoreThan
        } else {
            Bound::Exact
        },
        choice,
    };
    let route = menu.route();
    Ok((
        Decision::Detours {
            optimum: index.optimum(),
            cap: cap.map(|n| n.to_string()),
            menu,
        },
        route,
    ))
}
