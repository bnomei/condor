//! Split shared doors between two independently priced routes.

use super::{BackupRoutes, BackupRoutesError, UNSEEN, filled};
use crate::{Grid, Point};
use std::{cmp::Reverse, collections::BinaryHeap, iter};

impl BackupRoutes {
    /// Minimizes the combined fare among pairs where **each** fare is at most
    /// `ceiling`. The trip, door, sharing and tie rules are those of [`Self::find`].
    /// A zero ceiling allows only a stationary trip. Only `Ok(None)` proves
    /// there is no affordable pair.
    ///
    /// `node_limit` counts search nodes, including the root even when staying
    /// put. Each node tries at most two shortest-path searches, one per route
    /// with its current forbidden doors. With `k` doors and `n` cells, the
    /// search can visit up to `2^k` nodes, costing `O(n log n)` time each,
    /// with `O(n)` working space overall. Use [`Self::find`] for uncapped trips.
    ///
    /// # Errors
    /// Input validation and storage errors match [`Self::find`]. After validation,
    /// zero nodes or exhaustion before proof returns [`BackupRoutesError::NodeLimit`],
    /// even if a playable pair was found. Retry from scratch with a larger allowance.
    pub fn find_capped(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
        ceiling: u128,
        node_limit: usize,
    ) -> Result<Option<Self>, BackupRoutesError> {
        let (s, t, marks) = Self::validate(grid, start, goal, doors)?;
        if node_limit == 0 {
            return Err(BackupRoutesError::NodeLimit);
        }
        let n = grid.cell_count();
        let mut banned = filled(n, [false; 2])?;
        let mut on_first = filled(n, false)?;
        let mut parents = [filled(n, UNSEEN)?, filled(n, UNSEEN)?];
        let mut heap = BinaryHeap::new();
        let mut splits = Vec::new();
        let mut best = None;
        let mut upper = u128::MAX;

        for _ in 0..node_limit {
            // Each arrival at v has the same toll, so the first settled neighbor
            // gives v its cheapest parent. Grid already owns n usize tolls:
            // even 2*n*usize::MAX fits u128 on 32/64-bit.
            let mut cheapest =
                |side: usize, limit: u128| -> Result<Option<u128>, BackupRoutesError> {
                    let parent = &mut parents[side];
                    parent.fill(UNSEEN);
                    parent[s] = s;
                    heap.clear();
                    let (mut cost, mut u) = (0, s);
                    while u != t {
                        heap.try_reserve(4)?;
                        grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                            if parent[v] == UNSEEN && !banned[v][side] {
                                let next = cost + grid.traversal_costs()[v] as u128;
                                if next <= limit {
                                    parent[v] = u;
                                    heap.push(Reverse((next, v)));
                                }
                            }
                        });
                        let Some(Reverse(pair)) = heap.pop() else {
                            return Ok(None);
                        };
                        (cost, u) = pair;
                    }
                    Ok(Some(cost))
                };

            // At the root both routes have the same cheapest walk. Below it
            // we need a strictly better sum than the best pair so far.
            let second = usize::from(!splits.is_empty());
            if let Some(a) = cheapest(0, ceiling)?
                && a < upper
                && let Some(b) = if second == 0 {
                    Some(a)
                } else {
                    cheapest(1, ceiling.min(upper - a - 1))?
                }
            {
                let trace = |side: usize| {
                    let parent = &parents[side];
                    iter::successors(Some(t), move |&i| (i != s).then(|| parent[i]))
                };
                on_first.fill(false);
                for i in trace(0) {
                    on_first[i] = marks[i].marked();
                }
                // Any valid pair must avoid this door on at least one route.
                // A split fixes a new door. Banning it cannot reduce either fare.
                if let Some(i) = trace(second).find(|&i| on_first[i]) {
                    splits.try_reserve(1)?;
                    splits.push((i, a + b));
                    banned[i][0] = true;
                    continue;
                }
                let route = |side| -> Result<Vec<Point>, BackupRoutesError> {
                    let mut steps = Vec::new();
                    steps.try_reserve_exact(trace(side).count())?;
                    steps.extend(trace(side).map(|i| grid.point_from_index(i)));
                    steps.reverse();
                    Ok(steps)
                };
                upper = a + b;
                best = Some(Self {
                    routes: [route(0)?, route(second)?],
                    fares: [a, b],
                    total: upper,
                });
            }

            // Only the root's two children are mirror images. A parent's
            // independent sum bounds both children below, even for tied walks.
            loop {
                let Some(&(i, lower)) = splits.last() else {
                    return Ok(best);
                };
                if splits.len() > 1 && banned[i][0] && lower < upper {
                    banned[i] = [false, true];
                    break;
                }
                banned[i] = [false; 2];
                splits.pop();
            }
        }
        Err(BackupRoutesError::NodeLimit)
    }
}
