//! A minimum-sum pair of posted routes surviving any one designated door outage.
//! Only doors have unit capacity. A second unit of flow may cancel parts of the
//! first, so neither posted path has to be an individually cheapest route.

use super::UNSEEN;
use crate::{Grid, GridSearchError, Point, SearchRequest, search::validate_request};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, TryReserveError},
};

/// Two owned alternatives with minimum combined fare for one possible door closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupRoutes {
    /// Four-way walks including both endpoints. Neither route has priority.
    pub routes: [Vec<Point>; 2],
    /// Entry cost of each corresponding walk, even above `usize::MAX`.
    pub fares: [u128; 2],
    /// Sum of the two fares, counting shared arrivals on both routes.
    pub total: u128,
}

/// Why [`BackupRoutes::find`] could not answer. Door offsets are zero-based.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BackupRoutesError {
    /// The start or goal is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// This door lies outside the grid.
    #[error("door outside the grid at offset {0}")]
    InvalidDoor(usize),
    /// This door is the start or goal.
    #[error("door on trip endpoint at offset {0}")]
    EndpointDoor(usize),
    /// This door is already blocked.
    #[error("blocked door at offset {0}")]
    UnavailableDoor(usize),
    /// This door already appeared earlier in the list.
    #[error("duplicate door at offset {0}")]
    DuplicateDoor(usize),
    /// Working or output storage could not be reserved.
    #[error("could not reserve space for backup routes")]
    Capacity,
}

impl From<TryReserveError> for BackupRoutesError {
    fn from(_: TryReserveError) -> Self {
        Self::Capacity
    }
}

fn filled<T: Copy>(len: usize, value: T) -> Result<Vec<T>, BackupRoutesError> {
    let mut buf = Vec::new();
    buf.try_reserve_exact(len)?;
    buf.resize(len, value);
    Ok(buf)
}

impl BackupRoutes {
    /// Plans both routes before any one listed door fails. Pick a surviving
    /// route after the failure. Only listed doors are exclusive: ordinary
    /// cells and even an entire door-free route can be shared. Each walk pays
    /// for every entered cell except its start. Staying put costs zero twice.
    ///
    /// `Ok(None)` proves no pair exists, including when there is no walk.
    /// Ties and route order are unspecified. There is no per-route ceiling,
    /// simultaneous traffic guarantee or protection against two failures.
    /// Rerun after editing the map, endpoints or list.
    ///
    /// # Errors
    /// Checks start then goal, then each door in order, even on disconnected
    /// or stationary trips. Doors must be distinct, open, in bounds and off
    /// both endpoints. An empty list is valid. Invalid input or a failed
    /// reservation returns a [`BackupRoutesError`] without partial results.
    pub fn find(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<Option<Self>, BackupRoutesError> {
        validate_request(grid, SearchRequest::new(start, goal))
            .map_err(BackupRoutesError::Endpoint)?;
        let n = grid.cell_count();
        let s = grid.index_of(start).expect("validated start");
        let t = grid.index_of(goal).expect("validated goal");
        let mut marked = filled(n, false)?;
        for (i, &door) in doors.iter().enumerate() {
            let cell = grid
                .index_of(door)
                .ok_or(BackupRoutesError::InvalidDoor(i))?;
            if cell == s || cell == t {
                return Err(BackupRoutesError::EndpointDoor(i));
            }
            if !grid.is_walkable(door) {
                return Err(BackupRoutesError::UnavailableDoor(i));
            }
            if marked[cell] {
                return Err(BackupRoutesError::DuplicateDoor(i));
            }
            marked[cell] = true;
        }
        let toll = |i: usize| grid.traversal_costs()[i] as u128;

        // First offer suffices: every predecessor pays the same entry toll.
        // Grid already owns n usize tolls, so even (2n+2)*usize::MAX fits u128
        // on 32/64-bit. Never encode an unreached price as usize::MAX.
        let mut price = filled(n, u128::MAX)?;
        let mut parent = filled(n, UNSEEN)?;
        let mut heap = BinaryHeap::new();
        price[s] = 0;
        let mut u = s;
        while u != t {
            heap.try_reserve(4)?;
            grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                if price[v] == u128::MAX {
                    parent[v] = u;
                    price[v] = price[u] + toll(v);
                    heap.push(Reverse((price[v], v)));
                }
            });
            let Some(Reverse((_, next))) = heap.pop() else {
                return Ok(None);
            };
            u = next;
        }

        let mut out = filled(n, [UNSEEN; 2])?;
        let mut constrained = false;
        while u != s {
            constrained |= marked[u];
            out[parent[u]][0] = u;
            u = parent[u];
        }
        let mut total = 2 * price[t];
        if constrained {
            // Subtract the first walk from any feasible pair. The difference
            // is a residual s-to-t walk plus cycles. Nonnegative reduced costs
            // let us discard those cycles, so a cheapest augmentation is optimal.
            // Stop-at-goal potentials min(distance, distance[t]) keep all forward
            // costs nonnegative. Used edges are tight; their reversals cost zero.
            let limit = price[t];
            for d in &mut price {
                *d = (*d).min(limit);
            }
            heap.clear();
            let mut extra = filled(n, u128::MAX)?;
            let mut back = filled(n, (UNSEEN, UNSEEN))?;
            extra[s] = 0;
            while u != t {
                heap.try_reserve(5)?;
                let paid = extra[u];
                let mut offer = |next: usize, entered: usize, cost: u128| {
                    if cost < extra[next] {
                        extra[next] = cost;
                        back[next] = (u, entered);
                        heap.push(Reverse((cost, next)));
                    }
                };
                if u != s && out[u][0] != UNSEEN {
                    offer(parent[u], UNSEEN, paid);
                }
                grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                    // At a saturated split door v, the in-side has exactly one
                    // exit: undo its previous arrival. Fold that zero-reduced-cost
                    // step into this offer, but remember the actual cell entered.
                    let next = if marked[v] && out[v][0] != UNSEEN {
                        parent[v]
                    } else {
                        v
                    };
                    offer(next, v, paid + price[u] + toll(v) - price[v]);
                });
                loop {
                    let Some(Reverse((cost, next))) = heap.pop() else {
                        return Ok(None);
                    };
                    if cost == extra[next] {
                        u = next;
                        break;
                    }
                }
            }
            total += extra[t];
            while u != s {
                let (prev, entered) = back[u];
                if entered != u {
                    out[u][0] = UNSEEN;
                }
                out[prev][1] = entered;
                u = prev;
            }
        }

        // Positive tolls exclude cycles in optimal flow. Pair the two outgoing
        // arrows in either order at shared floor. With no used door, just post
        // the same optimal route twice (also handles coincidence).
        let mut routes = [Vec::new(), Vec::new()];
        let mut fares = [0; 2];
        for (route, fare) in routes.iter_mut().zip(&mut fares) {
            let mut at = s;
            loop {
                route.try_reserve(1)?;
                route.push(grid.point_from_index(at));
                if at == t {
                    break;
                }
                let next = out[at][0];
                if !constrained {
                    at = next;
                } else if next != UNSEEN {
                    out[at][0] = UNSEEN;
                    at = next;
                } else {
                    at = out[at][1];
                }
                *fare += toll(at);
            }
        }
        debug_assert_eq!(fares[0] + fares[1], total);
        Ok(Some(Self {
            routes,
            fares,
            total,
        }))
    }
}

#[cfg(test)]
mod tests;
