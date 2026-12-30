//! Minimum-cost routing over a caller's immutable road network.
//!
//! A search state is an arrival lane, not a road: different lanes can permit
//! different turns. [`RoadGraph`] supplies the legal moves and their costs.
//! [`RoadDijkstra`] returns the exact connector IDs chosen, so a caller never
//! has to infer which of several parallel turns to take.

#![forbid(unsafe_code)]

use std::{cmp::Reverse, collections::BinaryHeap, error::Error, fmt};

use condor_core::{
    BudgetExhausted, BudgetWatch, SearchBudget, SearchOutcome, SearchPathCost, SearchVisitStats,
};

/// A snapshot of legal movements between arrival lanes.
///
/// Lane indices, connector IDs, turn order and costs must stay fixed during a
/// query. A lane alone must determine the available moves and their prices;
/// these cannot depend on the route taken or the time of arrival.
pub trait RoadGraph {
    /// Dense bound for lane indices: every lane is in `0..lane_count()`.
    fn lane_count(&self) -> usize;

    /// Yields only legal moves from `arrival`, in deterministic order.
    /// Among equally priced parallel turns, the first one wins.
    fn turns_from(&self, arrival: usize) -> impl Iterator<Item = RoadTurn>;
}

/// One legal movement, including any shift needed to reach the connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadTurn {
    /// Opaque graph-owned ID, not an index into the set of lanes.
    pub connector: usize,
    /// Receiving lane after crossing the connector.
    pub arrival: usize,
    /// Full incremental cost (shift, connector and receiving lane), in the
    /// same units as the initial costs in [`RoadRequest::starts`].
    pub cost: u64,
}

/// Borrowed endpoints and limits for one road search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadRequest<'a> {
    /// Eligible `(lane, initial cost)` pairs, including any origin traversal.
    /// Duplicate lanes keep the lowest initial cost.
    pub starts: &'a [(usize, u64)],
    /// Acceptable final arrival lanes. Order and duplicates have no effect.
    pub goals: &'a [usize],
    /// Expansion and wall-clock limits, checked before each lane settles.
    pub budget: SearchBudget,
}

/// A minimum-cost route expressed in the queried graph's IDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadPath {
    /// The charged starting lane, which can differ from the first exit lane.
    pub start: usize,
    /// Connector IDs in travel order. Empty if the chosen start is the goal.
    pub connectors: Vec<usize>,
    /// The accepted final arrival lane.
    pub end: usize,
    /// Initial cost plus all turn costs. `u64::MAX` is a valid total.
    pub cost: u64,
}

impl SearchPathCost for RoadPath {
    type Cost = u64;

    fn path_cost(&self) -> Self::Cost {
        self.cost
    }
}

/// Work performed by a completed road search, with or without a route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadStats {
    /// Number of distinct lanes settled, including the goal if found.
    pub settled: usize,
}

impl SearchVisitStats for RoadStats {
    fn visited_nodes(&self) -> usize {
        self.settled
    }
}

/// An invalid or interrupted query, distinct from [`SearchOutcome::NoPath`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoadError {
    /// No eligible starting lane was supplied.
    EmptyStarts,
    /// No acceptable final lane was supplied.
    EmptyGoals,
    /// A start, goal or examined turn refers to a lane outside the graph.
    InvalidLane(usize),
    /// Adding an examined turn's cost to a settled cost exceeded `u64::MAX`.
    CostOverflow,
    /// The next lane could not be settled within the request's limits.
    BudgetExhausted(BudgetExhausted),
}

impl fmt::Display for RoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyStarts => f.write_str("No eligible starting lanes"),
            Self::EmptyGoals => f.write_str("No eligible destination lanes"),
            Self::InvalidLane(lane) => write!(f, "Unknown lane {lane}"),
            Self::CostOverflow => f.write_str("Road cost exceeds u64"),
            Self::BudgetExhausted(reason) => reason.fmt(f),
        }
    }
}

impl Error for RoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::BudgetExhausted(reason) => Some(reason),
            _ => None,
        }
    }
}

#[derive(Clone, Default)]
struct Lane {
    is_goal: bool,
    cost: Option<u64>,
    predecessor: Option<(usize, usize)>,
}

impl Lane {
    fn improve(&mut self, cost: u64, predecessor: Option<(usize, usize)>) -> bool {
        // Strict improvement preserves the first witness even on zero-cost cycles.
        if self.cost.is_some_and(|best| best <= cost) {
            return false;
        }
        self.cost = Some(cost);
        self.predecessor = predecessor;
        true
    }
}

/// Multi-source Dijkstra search over a borrowed [`RoadGraph`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RoadDijkstra;

impl RoadDijkstra {
    /// Finds a cheapest route from any eligible start to any acceptable goal.
    ///
    /// The frontier settles the lowest cost first, breaking ties by lower lane
    /// index. An equal cost never replaces a previous choice. Each settlement
    /// counts once against the budget, including the goal; stale queue entries
    /// do not count. Only an exhausted frontier yields [`SearchOutcome::NoPath`].
    ///
    /// # Errors
    ///
    /// Returns [`RoadError`] for empty endpoint sets, invalid lane indices,
    /// cost overflow or an exhausted budget. All endpoints are checked before
    /// search. Turns are checked only as they are examined, even if the turn
    /// would not improve the receiving lane's cost.
    pub fn search(
        &self,
        graph: &impl RoadGraph,
        query: RoadRequest<'_>,
    ) -> Result<SearchOutcome<RoadPath, RoadStats>, RoadError> {
        let watch = BudgetWatch::start(query.budget);
        if query.starts.is_empty() {
            return Err(RoadError::EmptyStarts);
        }
        if query.goals.is_empty() {
            return Err(RoadError::EmptyGoals);
        }

        let mut lanes = vec![Lane::default(); graph.lane_count()];
        for &goal in query.goals {
            lanes
                .get_mut(goal)
                .ok_or(RoadError::InvalidLane(goal))?
                .is_goal = true;
        }
        let mut frontier = BinaryHeap::new();
        for &(start, cost) in query.starts {
            let state = lanes.get_mut(start).ok_or(RoadError::InvalidLane(start))?;
            if state.improve(cost, None) {
                frontier.push(Reverse((cost, start)));
            }
        }

        let mut stats = RoadStats { settled: 0 };
        while let Some(Reverse((cost, lane))) = frontier.pop() {
            if lanes[lane].cost != Some(cost) {
                continue;
            }
            watch
                .check(stats.settled)
                .map_err(RoadError::BudgetExhausted)?;
            stats.settled += 1;
            if lanes[lane].is_goal {
                let mut connectors = Vec::new();
                let mut start = lane;
                while let Some((parent, connector)) = lanes[start].predecessor {
                    connectors.push(connector);
                    start = parent;
                }
                connectors.reverse();
                let path = RoadPath {
                    start,
                    connectors,
                    end: lane,
                    cost,
                };
                return Ok(SearchOutcome::found(path, stats));
            }

            for turn in graph.turns_from(lane) {
                let next = turn.arrival;
                let state = lanes.get_mut(next).ok_or(RoadError::InvalidLane(next))?;
                let total = cost.checked_add(turn.cost).ok_or(RoadError::CostOverflow)?;
                if state.improve(total, Some((lane, turn.connector))) {
                    frontier.push(Reverse((total, next)));
                }
            }
        }
        Ok(SearchOutcome::no_path(stats))
    }
}

#[cfg(test)]
mod tests;
