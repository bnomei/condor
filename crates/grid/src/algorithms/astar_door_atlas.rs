//! Private candidate: one fixed four-way trip with independently priced doors.
//!
//! Rebuild after changing the endpoints, any other cell or the door list. Each
//! preview supplies all door tolls in list order. It returns unlimited Manhattan
//! A*'s owned path and price or absence, never search statistics or a budget
//! decision. Before promotion require continued `just test-grid-lib astar_door_atlas`
//! parity and setup-inclusive gains over memoization and repair on real editor
//! traces, including cold frames and peak memory. Family: grid_preprocessing.

use std::{cmp::Reverse, collections::BinaryHeap, num::NonZeroUsize, ops::Range};

use super::{UNSEEN, jps_cardinal::manhattan_distance};
use crate::{Cell, Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};

// Manhattan distance to the trip goal, then physical row-major index.
type Site = (usize, usize);

pub(super) struct DoorAtlas {
    start: Point,
    origin: Site,
    goal_toll: usize,
    // Terminal zero is the free start. The last terminal is the fixed goal.
    incoming: Vec<Tree>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum AtlasError {
    Endpoint(GridSearchError),
    InvalidDoor(Point),
    WrongDoorCount,
}

#[derive(Default)]
struct Tree {
    // Entry at the root costs one in preparation. Zero means no such leg.
    nominal: Vec<usize>,
    arcs: Vec<Arc>,
    steps: Vec<Point>,
}

// One chain from a terminal leaf or a merge to the next merge or the root.
// Arcs run in topological order. The slot after the last arc is the root.
struct Arc {
    source: usize,
    next: usize,
    last_reset: Option<Site>,
    predecessor: Site,
    end: Site,
    carries: bool,
    steps: Range<usize>,
}

#[derive(Clone, Copy)]
struct Arrival {
    seed: Site,
    source: usize,
    leaf: usize,
}

impl DoorAtlas {
    pub const CANDIDATE_ID: &str = "static-weighted-grid/astar-door-atlas";

    pub(super) fn new(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<Self, AtlasError> {
        validate_request(grid, SearchRequest::new(start, goal)).map_err(AtlasError::Endpoint)?;
        let s = grid.index_of(start).unwrap();
        let t = grid.index_of(goal).unwrap();
        let mut terminals = vec![s];
        let mut slot = vec![UNSEEN; grid.cell_count()];
        slot[s] = 0;
        for &door in doors {
            let Some(v) = grid.index_of(door).filter(|&v| v != t && slot[v] == UNSEEN) else {
                return Err(AtlasError::InvalidDoor(door));
            };
            slot[v] = terminals.len();
            terminals.push(v);
        }
        let mut incoming = vec![Tree::default()];
        if s != t {
            slot[t] = terminals.len();
            let mut open = grid.clone();
            for &door in doors {
                open.set_cell(door, Cell::Open).unwrap();
            }
            for &root in terminals[1..].iter().chain([&t]) {
                incoming.push(Tree::build(&open, goal, &slot, &terminals, root));
            }
        } else {
            incoming.resize_with(doors.len() + 2, Tree::default);
        }
        Ok(Self {
            start,
            origin: (manhattan_distance(start, goal), s),
            goal_toll: grid.traversal_cost(goal).unwrap(),
            incoming,
        })
    }

    /// None closes a door, including a previously open one. No edit history.
    pub(super) fn query(&self, doors: &[Option<NonZeroUsize>]) -> Result<Option<Path>, AtlasError> {
        let n = self.incoming.len();
        if doors.len() != n - 2 {
            return Err(AtlasError::WrongDoorCount);
        }
        if self.origin.0 == 0 {
            return Ok(Some(Path::from_steps(vec![self.start]).unwrap()));
        }
        let goal = n - 1;
        let toll = |b: usize| {
            if b == goal {
                Some(self.goal_toll)
            } else {
                doors[b - 1].map(NonZeroUsize::get)
            }
        };
        let mut costs = vec![None; n];
        costs[0] = Some(0usize);
        let mut settled = vec![None::<Arrival>; n];
        let mut winners = Vec::new();
        loop {
            let Some((price, b)) = (0..n)
                .filter(|&u| settled[u].is_none())
                .filter_map(|u| Some((costs[u]?, u)))
                .min()
            else {
                return Ok(None);
            };
            let tree = &self.incoming[b];
            let arrival = if b == 0 {
                Arrival {
                    seed: self.origin,
                    source: 0,
                    leaf: 0,
                }
            } else {
                let charge = toll(b).unwrap();
                winners.clear();
                winners.resize(tree.arcs.len() + 1, None);
                for (i, arc) in tree.arcs.iter().enumerate() {
                    let a = arc.source;
                    let mut offer = if a == UNSEEN {
                        let Some((_, prior)) = winners[i] else {
                            continue;
                        };
                        prior
                    } else {
                        // Tight sources cost strictly less and are already settled.
                        let Some(previous) = settled[a] else { continue };
                        if costs[a] != (price - charge).checked_sub(tree.nominal[a] - 1) {
                            continue;
                        }
                        Arrival {
                            seed: previous.seed,
                            source: a,
                            leaf: i,
                        }
                    };
                    // Prices at the two physical predecessors are equal. On
                    // equal h, A* exhausts earlier constant-f runs first. From
                    // a common seed, monotone branches at equal depth cannot
                    // reverse index order without meeting again.
                    let seed = arc.last_reset.unwrap_or(offer.seed);
                    let (h, cell) = arc.predecessor;
                    let key = (h, seed, cell);
                    let best = &mut winners[arc.next];
                    if best.is_none_or(|(old, _)| key < old) {
                        // Even a costly merge must pick its parent BEFORE reset.
                        offer.seed = if arc.carries && (arc.next < tree.arcs.len() || charge == 1) {
                            seed
                        } else {
                            arc.end
                        };
                        *best = Some((key, offer));
                    }
                }
                winners[tree.arcs.len()]
                    .expect("reachable root has a tight leg")
                    .1
            };
            settled[b] = Some(arrival);
            if b == goal {
                break;
            }
            for c in 1..n {
                if settled[c].is_none()
                    && let Some(w) = toll(c)
                    && let Some(interior) = self.incoming[c].nominal[b].checked_sub(1)
                    && let Some(cost) = price.checked_add(interior).and_then(|p| p.checked_add(w))
                    && costs[c].is_none_or(|old| cost < old)
                {
                    costs[c] = Some(cost);
                }
            }
        }

        // The quadratic decision above never reads the physical step archive.
        let mut legs = Vec::new();
        let mut b = goal;
        while b != 0 {
            let winner = settled[b].unwrap();
            legs.push((b, winner.leaf));
            b = winner.source;
        }
        let mut steps = Vec::with_capacity(self.origin.0 + 1);
        steps.push(self.start);
        for (b, mut i) in legs.into_iter().rev() {
            let tree = &self.incoming[b];
            while let Some(arc) = tree.arcs.get(i) {
                steps.extend_from_slice(&tree.steps[arc.steps.clone()]);
                i = arc.next;
            }
        }
        Ok(Some(
            Path::from_steps_with_cost(steps, costs[goal].unwrap()).unwrap(),
        ))
    }
}

impl Tree {
    fn build(grid: &Grid, goal: Point, slot: &[usize], sources: &[usize], root: usize) -> Self {
        let n = grid.cell_count();
        let site = |v| (manhattan_distance(grid.point_from_index(v), goal), v);
        // Queue the price INCLUDING the cell about to offer it. Thus every
        // neighbor's first offer is cheapest. Other terminals are leaves only.
        let mut cost = vec![0usize; n];
        let mut pending = BinaryHeap::from([Reverse((1usize, root))]);
        while let Some(Reverse((price, v))) = pending.pop() {
            grid.for_each_neighbor4(grid.point_from_index(v), |_, u| {
                if u != root && cost[u] == 0 {
                    cost[u] = price;
                    if slot[u] == UNSEEN
                        && let Some(total) = price.checked_add(grid.traversal_costs()[u])
                    {
                        pending.push(Reverse((total, u)));
                    }
                }
            });
        }
        // On tight paths g+h equals a common offset plus h-cost. Flood
        // backwards by that priority, claiming each cell on first discovery.
        // Between common endpoints this avoids the worst differing interior
        // vertex in either direction. h always aims at the real trip goal.
        let mut next = vec![UNSEEN; n];
        next[root] = root;
        let mut queue = BinaryHeap::from([Reverse((0i128, 0, root))]);
        while let Some(Reverse((_, _, v))) = queue.pop() {
            let toll = if v == root {
                1
            } else {
                grid.traversal_costs()[v]
            };
            let Some(price) = cost[v].checked_add(toll) else {
                continue;
            };
            grid.for_each_neighbor4(grid.point_from_index(v), |_, u| {
                if next[u] == UNSEEN && cost[u] == price {
                    next[u] = v;
                    if slot[u] == UNSEEN {
                        let (h, _) = site(u);
                        queue.push(Reverse((h as i128 - cost[u] as i128, h, u)));
                    }
                }
            });
        }

        // Each leaf marks only its new prefix. Retain every confluence once.
        let mut fan = vec![0u8; n];
        let mut nodes = Vec::new();
        for &a in sources {
            if cost[a] == 0 {
                continue;
            }
            nodes.push(a);
            let mut v = next[a];
            while v != root {
                fan[v] += 1;
                if fan[v] == 2 {
                    nodes.push(v);
                }
                if fan[v] > 1 {
                    break;
                }
                v = next[v];
            }
        }
        nodes.sort_unstable_by_key(|&v| Reverse(cost[v]));
        let mut id = vec![UNSEEN; n];
        id[root] = nodes.len();
        for (i, &v) in nodes.iter().enumerate() {
            id[v] = i;
        }
        let mut steps = Vec::new();
        let mut arcs = Vec::with_capacity(nodes.len());
        for a in nodes {
            let start = steps.len();
            let mut last_reset = None;
            let mut v = a;
            loop {
                let u = next[v];
                steps.push(grid.point_from_index(u));
                let predecessor = site(v);
                let end = site(u);
                let carries =
                    predecessor.0 > end.0 && (u == root || grid.traversal_costs()[u] == 1);
                if id[u] != UNSEEN {
                    arcs.push(Arc {
                        source: slot[a],
                        next: id[u],
                        last_reset,
                        predecessor,
                        end,
                        carries,
                        steps: start..steps.len(),
                    });
                    break;
                }
                if !carries {
                    last_reset = Some(end);
                }
                v = u;
            }
        }
        Self {
            nominal: sources.iter().map(|&a| cost[a]).collect(),
            arcs,
            steps,
        }
    }
}

#[cfg(test)]
mod tests;
