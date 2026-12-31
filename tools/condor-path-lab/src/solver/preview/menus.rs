//! Counts, bounded walk lists, and ranked route choices for one trip.
//! Cheapest-walk counts distinguish point sequences; route classes group
//! equal-toll corner swaps. Only requests that select walks supply playback.

use condor_grid::{
    AllOptimalPaths, BudgetExhausted, DetourRank, FareCount, FareError, FareLimits, FareMenu,
    GridSearchError, RouteClasses, SearchBudget, SearchOutcome, SearchRequest, SearchStats,
    ShortestPathCount, TwoStepDetours,
};

use super::{
    Alternative, Decision, Grid, Path, Point, Request, RoutePoint, RouteQuality, Serialize,
    alternatives, grid_route_points, serialize_walk, step_from,
};

pub const FARE_HELP: &str = "fares CAP   Cheapest through +8
One Agent · four ways · no repeats
Start free. Pay each tile entered.
>CAP means more. Only 0 rules it out.
Unsigned u128. fares 0: availability.
< > fare · P clear · no playback
16,384 cells · 4 MiB counter scratch
4,194,304 queue pops + local prefixes
No --budget. Refused? Try a small map.";

pub const WALK_HELP: &str = "count     Cheapest walks, no playback
walks 8   Play up to 1–16 cheapest walks
Corner swaps count separately. Start free.
≥ means at least that many (u64 limit).
Full list? Run count on the same trip.
No dearer walks. Backtrack S N E W.
< > cycle · Space play · P clear resets
One Agent: A or --agent · tiny-atlas-1
:set budget 15 or --budget 15 limits visits.
Goal counts. Limit 16,384 grid cells.";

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

/// Whether a reported count is exact, a saturated lower bound (`AtLeast`),
/// or a limit known to have been exceeded (`MoreThan`).
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    Exact,
    AtLeast,
    MoreThan,
}

impl Bound {
    fn for_count(count: u64) -> Self {
        if count == u64::MAX {
            Self::AtLeast
        } else {
            Self::Exact
        }
    }

    fn label(self, count: impl std::fmt::Display) -> String {
        let prefix = match self {
            Self::Exact => "",
            Self::AtLeast => "≥",
            Self::MoreThan => ">",
        };
        format!("{prefix}{count}")
    }
}

/// Count of simple walks at one exact price, from the minimum through minimum + 8.
#[derive(Debug, Clone, Serialize)]
pub struct Fare {
    pub price: String,
    count: String,
    bound: Bound,
}

impl Fare {
    pub(crate) fn count_label(&self) -> String {
        self.bound.label(&self.count)
    }
}

pub(super) fn fares(grid: &Grid, start: Point, goal: Point, cap: u128) -> Result<Decision, String> {
    let limits = FareLimits {
        scratch_bytes: 4 << 20,
        work: 4_194_304,
    };
    match FareMenu::count(grid, start, goal, cap, limits) {
        Ok(Some(menu)) => Ok(Decision::Fares {
            cap: cap.to_string(),
            fares: Box::new(std::array::from_fn(|i| {
                let (count, bound) = match menu.routes[i] {
                    FareCount::Exact(n) => (n, Bound::Exact),
                    FareCount::AboveCap => (cap, Bound::MoreThan),
                };
                Fare {
                    price: (menu.cheapest + i as u128).to_string(),
                    count: count.to_string(),
                    bound,
                }
            })),
        }),
        Ok(None) => Ok(Decision::NoPath),
        Err(FareError::Endpoint(error)) => Err(error.to_string()),
        Err(error) => Ok(Decision::Refused {
            reason: match error {
                FareError::Work => "Refused: fare work limit reached".into(),
                FareError::Storage => "Refused: insufficient fare scratch".into(),
                _ => error.to_string(),
            },
        }),
    }
}

/// Result of counting or enumerating cheapest walks. A full prefix sets
/// `maybe_more` even if it happens to contain every tie. Exhausting the visit
/// budget is distinct from finding no representable path.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Cheapest {
    Count {
        #[serde(serialize_with = "decimal")]
        count: u64,
        bound: Bound,
        price: String,
    },
    Walks {
        maybe_more: bool,
        alternatives: Vec<Alternative>,
    },
    NoPath,
    Exhausted,
}

impl Cheapest {
    pub(super) fn summary(&self, selected: usize) -> String {
        match self {
            Self::Count { count, bound, .. } => format!("Cheapest walks · {}", bound.label(*count)),
            Self::Walks {
                alternatives,
                maybe_more,
            } => {
                let completeness = if *maybe_more {
                    "possibly more"
                } else {
                    "complete"
                };
                format!(
                    "Cheapest walk {}/{} · {completeness}",
                    selected + 1,
                    alternatives.len()
                )
            }
            Self::NoPath => "no representable path".into(),
            Self::Exhausted => "budget exhausted".into(),
        }
    }

    pub(crate) fn price(&self) -> Option<&str> {
        match self {
            Self::Count { price, .. } => Some(price),
            Self::Walks { alternatives, .. } => Some(&alternatives[0].price),
            _ => None,
        }
    }
}

pub(super) fn cheapest(
    grid: &Grid,
    start: Point,
    goal: Point,
    cap: Option<usize>,
    budget: Option<usize>,
) -> Result<(Decision, Vec<RoutePoint>), String> {
    fn finish<T>(
        outcome: Result<SearchOutcome<T, SearchStats>, GridSearchError>,
        found: impl FnOnce(T) -> Cheapest,
    ) -> Result<(usize, Cheapest), String> {
        match outcome {
            Ok(SearchOutcome::Found { path, stats }) => Ok((stats.visited_nodes, found(path))),
            Ok(other) => Ok((other.visited_nodes(), Cheapest::NoPath)),
            Err(GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                expansions,
                ..
            })) => Ok((expansions, Cheapest::Exhausted)),
            Err(error) => Err(error.to_string()),
        }
    }
    let request = SearchRequest::new(start, goal)
        .with_budget(budget.map_or(SearchBudget::UNLIMITED, SearchBudget::max_expansions));
    let (visits, result) = if let Some(max_paths) = cap {
        finish(
            AllOptimalPaths { max_paths }.enumerate(grid, request),
            |paths| Cheapest::Walks {
                maybe_more: paths.len() == max_paths,
                alternatives: alternatives(paths),
            },
        )?
    } else {
        finish(ShortestPathCount.count(grid, request), |total| {
            Cheapest::Count {
                count: total.paths,
                bound: Bound::for_count(total.paths),
                price: total.cost.to_string(),
            }
        })?
    };
    let route = match &result {
        Cheapest::Walks { alternatives, .. } => grid_route_points(&alternatives[0].walk),
        _ => vec![],
    };
    Ok((
        Decision::Cheapest {
            budget,
            visits,
            cap,
            result,
        },
        route,
    ))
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

/// Count and one zero-based choice from a route-class or two-step detour index.
/// Ranks refer to the current grid and trip; cycling issues another request.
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
        self.bound.label(self.count)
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
        bound: Bound::for_count(total.classes),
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
