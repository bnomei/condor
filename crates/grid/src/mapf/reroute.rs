//! Conflict-based search priced by lost issued tracks. Every courier is free
//! to move, but keeps its original track until a constraint rules it out.

use super::{Grid, MapfAgentPath, MapfPlan, MapfProblem, Point, manhattan_distance};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, TryReserveError};

#[cfg(test)]
mod tests;

const MAX_HORIZON: usize = 256;
const MAX_SLOTS: usize = 1 << 20;
const MAX_NODES: usize = 16_384;
const MAX_DEPTH: usize = 64;
const MAX_ROUTE_SLOTS: usize = 1 << 28;

/// A playable replacement with the fewest changed couriers.
#[derive(Debug, PartialEq, Eq)]
pub struct Reroute {
    /// One track per agent in problem order, including every tick from zero
    /// through the deadline. Play `positions[t]` for all agents together.
    pub plan: MapfPlan,
    /// IDs in problem order, once each, even if several positions changed.
    pub changed_ids: Vec<String>,
}

/// A rejected request. Only `Ok(None)` proves there is no replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RerouteError {
    /// Invalid closure, problem or issued tracks, including tracks too long for the deadline.
    #[error("invalid closure or issued schedule")]
    Invalid,
    /// Input size or search work exceeded a limit. Feasibility is unknown.
    #[error("reroute exceeds size or search limits")]
    Limit,
    /// Storage for validation, search or the replacement was refused.
    #[error("could not allocate reroute storage")]
    Allocation,
}

/// Close one open tile for ticks `0..=horizon` and change as few named orders as possible.
///
/// Pass the **original** problem and issued plan on every call. Nothing is
/// mutated. A courier costs one if its position differs at any tick, extending
/// short tracks with goal waits. Ties are unspecified. Terrain costs and the
/// problem's objective do not affect this price. `Ok(Some(..))` includes the
/// unchanged case (empty `changed_ids`); `Ok(None)` proves impossibility only
/// at this deadline.
///
/// # Errors
///
/// Checks size first: at most 64 agents, horizon 256 and 1,048,576 grid cells
/// (walls included) times `horizon + 1`. Even if nobody uses `closed`, it
/// must be walkable and neither a start nor a goal. IDs must be unique with
/// one nonempty track per agent in any order, at most `horizon + 1` positions,
/// from start to goal on open tiles. Each tick permits a cardinal step or wait;
/// agents may follow but never share or swap. First arrival commits the agent
/// to stay, including at tick zero. Violations give [`RerouteError::Invalid`].
///
/// Search can be exponential. Size excess or needing more than 16,384 popped
/// conflict nodes, 64 constraints on a branch or 268,435,456 cumulative
/// cell-time slots across individual route searches gives [`RerouteError::Limit`].
/// These are work bounds, not time guarantees. [`RerouteError::Allocation`]
/// also gives no feasibility answer. No partial plan or search state survives.
pub fn reroute_after_closure(
    problem: &MapfProblem,
    issued: &MapfPlan,
    horizon: usize,
    closed: Point,
) -> Result<Option<Reroute>, RerouteError> {
    use RerouteError::{Invalid, Limit};
    let grid = &problem.grid;
    let agents = &problem.agents;
    if agents.len() > 64 || horizon > MAX_HORIZON || grid.cell_count() > MAX_SLOTS / (horizon + 1) {
        return Err(Limit);
    }
    if !grid.is_walkable(closed) || issued.agent_paths.len() != agents.len() {
        return Err(Invalid);
    }

    // Validate without building a diagnostic report or copying malformed IDs.
    // Equal counts and one match per distinct agent imply a bijection.
    let mut tracks = buffer(agents.len())?;
    let mut paths = buffer(agents.len())?;
    for (i, agent) in agents.iter().enumerate() {
        if closed == agent.start
            || closed == agent.goal
            || agents[..i].iter().any(|a| a.agent_id == agent.agent_id)
        {
            return Err(Invalid);
        }
        let row = &issued
            .agent_paths
            .iter()
            .find(|p| p.agent_id == agent.agent_id)
            .ok_or(Invalid)?
            .positions;
        if row.len() > horizon + 1
            || row.first() != Some(&agent.start)
            || row.last() != Some(&agent.goal)
            || row.iter().any(|&p| !grid.is_walkable(p))
            || row.windows(2).any(|w| {
                w[0] != w[1] && (w[0] == agent.goal || manhattan_distance(w[0], w[1]) != 1)
            })
        {
            return Err(Invalid);
        }
        let mut cells = buffer(horizon + 1)?;
        for &p in row {
            cells.push(grid.index_of(p).ok_or(Invalid)?);
        }
        cells.resize(horizon + 1, grid.index_of(agent.goal).ok_or(Invalid)?);
        tracks.push(cells);
        paths.push(i);
    }
    if conflict(&tracks, &paths, horizon, grid.cell_count()).is_some() {
        return Err(Invalid);
    }
    let closed = grid.index_of(closed).ok_or(Invalid)?;
    if tracks.iter().any(|row| row.contains(&closed)) {
        let Some(solution) = search(grid, horizon, closed, &mut tracks, paths)? else {
            return Ok(None);
        };
        paths = solution;
    }
    let mut output = buffer(paths.len())?;
    let mut changed_ids = Vec::new();
    for (i, index) in paths.into_iter().enumerate() {
        let id = &agents[i].agent_id;
        let row = &tracks[index];
        if *row != tracks[i] {
            changed_ids.try_reserve(1)?;
            changed_ids.push(copy_id(id)?);
        }
        let mut positions = buffer(row.len())?;
        positions.extend(row.iter().map(|&c| grid.point_from_index(c)));
        output.push(MapfAgentPath::new(copy_id(id)?, positions));
    }
    Ok(Some(Reroute {
        plan: MapfPlan::new(output),
        changed_ids,
    }))
}

impl From<TryReserveError> for RerouteError {
    fn from(_: TryReserveError) -> Self {
        Self::Allocation
    }
}

fn buffer<T>(capacity: usize) -> Result<Vec<T>, RerouteError> {
    let mut v = Vec::new();
    v.try_reserve_exact(capacity)?;
    Ok(v)
}

fn copy_id(id: &str) -> Result<String, RerouteError> {
    let mut copy = String::new();
    copy.try_reserve_exact(id.len())?;
    copy.push_str(id);
    Ok(copy)
}

// Store the sorted bans as words so the set can hash the entire slice at once.
// The high half orders by courier then time-cell (64 × 2^20 slots). The low
// half is zero for a vertex ban, or the origin plus one for a directed swap.
fn ban(who: usize, slot: usize, from: Option<usize>) -> u64 {
    ((who * MAX_SLOTS + slot) as u64) << 32 | from.map_or(0, |c| c + 1) as u64
}

fn conflict(
    tracks: &[Vec<usize>],
    paths: &[usize],
    horizon: usize,
    cells: usize,
) -> Option<[(usize, u64); 2]> {
    for t in 0..=horizon {
        for (a, &i) in paths.iter().enumerate() {
            let x = &tracks[i];
            for (b, &j) in paths.iter().enumerate().skip(a + 1) {
                let y = &tracks[j];
                let vertex = x[t] == y[t];
                if vertex || (t > 0 && x[t - 1] == y[t] && y[t - 1] == x[t]) {
                    return Some([a, b].map(|who| {
                        let row = &tracks[paths[who]];
                        (
                            who,
                            ban(who, t * cells + row[t], (!vertex).then(|| row[t - 1])),
                        )
                    }));
                }
            }
        }
    }
    None
}

// BinaryHeap pops the fewest changed names first, preferring deeper nodes
// on a tie. The serial breaks ties before comparing any vectors.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Node {
    price: Reverse<usize>,
    depth: usize,
    serial: Reverse<usize>,
    bans: Vec<u64>,
    // Indices share immutable tracks across branches without allocating Rc.
    // The first N entries of the arena are always the original orders.
    paths: Vec<usize>,
}

fn search(
    grid: &Grid,
    horizon: usize,
    closed: usize,
    tracks: &mut Vec<Vec<usize>>,
    mut paths: Vec<usize>,
) -> Result<Option<Vec<usize>>, RerouteError> {
    let slots = grid.cell_count() * (horizon + 1);
    let mut router = Router {
        grid,
        closed,
        horizon,
        remaining: MAX_ROUTE_SLOTS,
        parent: buffer(slots)?,
        queue: buffer(slots)?,
    };
    router.parent.resize(slots, 0);
    let mut hits = 0;
    for (i, index) in paths.iter_mut().enumerate() {
        if tracks[i].contains(&closed) {
            let Some(row) = router.route(i, &tracks[i], &[])? else {
                return Ok(None);
            };
            hits += 1;
            *index = tracks.len();
            tracks.try_reserve(1)?;
            tracks.push(row);
        }
    }
    let mut open = BinaryHeap::new();
    open.try_reserve(1)?;
    open.push(Node {
        price: Reverse(hits),
        depth: 0,
        serial: Reverse(0),
        bans: Vec::new(),
        paths,
    });
    let mut seen = HashSet::new();
    let mut remaining = MAX_NODES;
    while let Some(node) = open.pop() {
        remaining = remaining.checked_sub(1).ok_or(RerouteError::Limit)?;
        let Some(split) = conflict(tracks, &node.paths, horizon, grid.cell_count()) else {
            return Ok(Some(node.paths));
        };
        if node.depth == MAX_DEPTH {
            return Err(RerouteError::Limit);
        }
        // Every legal joint schedule avoids at least one side. The same set
        // of bans defines the same subproblem regardless of insertion order.
        for (who, ban) in split {
            let mut bans = buffer(node.depth + 1)?;
            bans.extend_from_slice(&node.bans);
            bans.insert(bans.partition_point(|b| *b < ban), ban);
            if seen.contains(&bans) {
                continue;
            }
            let mut key = buffer(bans.len())?;
            key.extend_from_slice(&bans);
            seen.try_reserve(1)?;
            seen.insert(key);
            let Some(row) = router.route(who, &tracks[who], &bans)? else {
                continue;
            };
            // A first ban on an untouched courier eliminates its only free
            // track forever. Thus the price is a lower bound, attained at
            // every conflict-free node, even if the new route differs often.
            let mut paths = buffer(node.paths.len())?;
            paths.extend_from_slice(&node.paths);
            let price = node.price.0 + usize::from(paths[who] == who);
            paths[who] = tracks.len();
            tracks.try_reserve(1)?;
            tracks.push(row);
            open.try_reserve(1)?;
            open.push(Node {
                price: Reverse(price),
                depth: bans.len(),
                serial: Reverse(seen.len()),
                bans,
                paths,
            });
        }
    }
    Ok(None)
}

struct Router<'a> {
    grid: &'a Grid,
    closed: usize,
    horizon: usize,
    remaining: usize,
    parent: Vec<u32>,
    queue: Vec<u32>,
}

impl Router<'_> {
    // Each time-cell enters the queue at most once. A non-goal state cannot
    // have visited the goal earlier, so no extra history is needed.
    fn route(
        &mut self,
        who: usize,
        old: &[usize],
        bans: &[u64],
    ) -> Result<Option<Vec<usize>>, RerouteError> {
        // Give each search its own range of parent values instead of clearing
        // every slot. Zero and older parents are below base; base + any cell
        // fits in the 2^28 slots charged across all routes, even on 32-bit.
        let base = (MAX_ROUTE_SLOTS - self.remaining + 1) as u32;
        self.remaining = self
            .remaining
            .checked_sub(self.parent.len())
            .ok_or(RerouteError::Limit)?;
        let n = self.grid.cell_count();
        let goal = old[self.horizon];
        let destination = self.grid.point_from_index(goal);
        self.queue.clear();
        self.queue.push(old[0] as u32);
        let mut head = 0;
        // Walk the sorted constraints alongside the FIFO layers. Each step
        // needs only this courier's bans on the arriving tick.
        let mut pending = &bans[bans.partition_point(|&b| b < ban(who, 0, None))..];
        for tick in 1..=self.horizon {
            let end = self.queue.len();
            let until = ban(who, (tick + 1) * n, None);
            let count = pending.iter().take_while(|&&b| b < until).count();
            let (active, rest) = pending.split_at(count);
            pending = rest;
            for i in head..end {
                let from = self.queue[i] as usize;
                let mut step = |p, to| {
                    let next = tick * n + to;
                    if to == self.closed
                        || self.parent[next] >= base
                        || manhattan_distance(p, destination) > self.horizon - tick
                        || active
                            .iter()
                            .any(|&b| b == ban(who, next, None) || b == ban(who, next, Some(from)))
                    {
                        return;
                    }
                    self.parent[next] = base + from as u32;
                    self.queue.push(to as u32);
                };
                let p = self.grid.point_from_index(from);
                if from != goal {
                    self.grid.for_each_neighbor4(p, &mut step);
                }
                // First arrival commits even at tick zero. Later bans can still rule out a hold.
                step(p, from);
            }
            head = end;
            if head == self.queue.len() {
                return Ok(None);
            }
        }
        // The distance check admits only the goal at the deadline.
        let mut row = buffer(self.horizon + 1)?;
        let mut at = goal;
        for tick in (1..=self.horizon).rev() {
            row.push(at);
            at = (self.parent[tick * n + at] - base) as usize;
        }
        row.push(at);
        row.reverse();
        Ok(Some(row))
    }
}
