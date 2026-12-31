//! Branch-and-bound search for a minimum-sum pair under a per-route fare ceiling.
//! At each shared door, at least one route must avoid it. Independent shortest
//! fares under the current bans give a lower bound for both branches.

use super::{BackupRoutes, BackupRoutesError, Price, UNSEEN, Wide, filled};
use crate::{Cell, Grid, Point};
use std::{cmp::Reverse, collections::BinaryHeap, iter};

// Try the Manhattan predecessors in index order: up, horizontal, then down.
fn toward(Point { x, y }: Point, target: Point, allowed: impl Fn(Point) -> bool) -> Option<Point> {
    if y > target.y && allowed(Point::new(x, y - 1)) {
        Some(Point::new(x, y - 1))
    } else if x > target.x && allowed(Point::new(x - 1, y)) {
        Some(Point::new(x - 1, y))
    } else if x < target.x && allowed(Point::new(x + 1, y)) {
        Some(Point::new(x + 1, y))
    } else if y < target.y && allowed(Point::new(x, y + 1)) {
        Some(Point::new(x, y + 1))
    } else {
        None
    }
}

// The lowest-index predecessor rule puts the horizontal leg on the upper
// row. At most one vertical range is nonempty, including for a straight ray.
fn direct_walk(start: Point, goal: Point) -> impl DoubleEndedIterator<Item = Point> + Clone {
    let top = start.y.min(goal.y);
    let across = (0..start.x.abs_diff(goal.x) + 1).map(move |i| {
        let x = if start.x < goal.x {
            start.x + i
        } else {
            start.x - i
        };
        Point::new(x, top)
    });
    (top + 1..start.y + 1)
        .rev()
        .map(move |y| Point::new(start.x, y))
        .chain(across)
        .chain((top + 1..goal.y + 1).map(move |y| Point::new(goal.x, y)))
}

// Follow forced moves only until the first choice. A simple walk cannot
// double back, and the step budget never exceeds the endpoint distance.
fn trapped(grid: &Grid, mut here: Point, steps: usize) -> bool {
    let mut prev = here;
    for _ in 0..steps {
        let mut next = here;
        let mut choices = 0;
        grid.for_each_neighbor4(here, |q, _| {
            if q != prev {
                choices += 1;
                next = q;
            }
        });
        match choices {
            0 => return true,
            1 => (prev, here) = (here, next),
            _ => break,
        }
    }
    false
}

enum Crossing {
    Unconstrained,
    Detour,
    Closed,
}

// Every route crosses each intervening row or column boundary. Leaving
// the endpoint box costs at least two moves per cell of lateral detour.
// An opening is necessary but not sufficient for a route within the ceiling.
fn crossing(grid: &Grid, start: Point, goal: Point, p: Point, excess: u128) -> Crossing {
    let width = grid.width();
    // Step along the boundary and check the adjacent cell across it,
    // immediately to the left or one row above.
    let (a, b, len, base, step, across) = if start.x.min(goal.x) < p.x && p.x < start.x.max(goal.x)
    {
        (start.y, goal.y, grid.height(), p.x, width, 1)
    } else if start.y.min(goal.y) < p.y && p.y < start.y.max(goal.y) {
        (start.x, goal.x, width, p.y * width, 1, width)
    } else {
        return Crossing::Unconstrained;
    };
    let open = |i| {
        let v = base + i * step;
        grid.cells()[v] == Cell::Open && grid.cells()[v - across] == Cell::Open
    };
    let (lo, hi) = (a.min(b), a.max(b) + 1);
    let slack = usize::try_from(excess / 2).unwrap_or(usize::MAX);
    if (lo..hi).any(open) {
        Crossing::Unconstrained
    } else if (lo.saturating_sub(slack)..lo).any(open)
        || (hi..hi.saturating_add(slack).min(len)).any(open)
    {
        Crossing::Detour
    } else {
        Crossing::Closed
    }
}

fn unit(
    grid: &Grid,
    (s, t): (usize, usize),
    limit: u128,
    parent: &mut [usize],
    mut probe: bool,
) -> Option<u128> {
    let start = grid.point_from_index(s);
    let goal = grid.point_from_index(t);
    let minimum = goal.x.abs_diff(start.x) + goal.y.abs_diff(start.y);
    // A shortest unit walk never costs more than the number of cells.
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    if minimum > limit {
        return None;
    }
    // Keep a linked list per distance layer in the parent array. A banned
    // door has value n, so terminate each list with n + 1 instead.
    let n = parent.len();
    let end = n + 1;
    let mut front = s;
    parent[s] = end;
    let mut depth = 0;
    let mut expanded = 0;
    let (mut u, mut child, fare) = loop {
        let mut next = end;
        while front != end {
            expanded += 1;
            let p = grid.point_from_index(front);
            front = std::mem::replace(&mut parent[front], depth);
            let remaining = p.x.abs_diff(goal.x) + p.y.abs_diff(goal.y);
            if depth + remaining <= limit {
                grid.for_each_neighbor4(p, |_, v| {
                    if parent[v] == UNSEEN {
                        parent[v] = next;
                        next = v;
                    }
                });
            }
        }
        if next == end {
            return None;
        }
        front = next;
        depth += 1;
        if parent[t] != UNSEEN {
            break (t, UNSEEN, depth);
        }
        // The single reverse probe takes at most four steps per forward
        // expansion. Its links lie beyond the current depth, so rolling
        // back a failed probe preserves the BFS frontier.
        if probe && expanded >= minimum.div_ceil(4) {
            probe = false;
            // A turn can hide a cut from the direct walk. Bound the scan
            // along the longer axis by the current BFS depth.
            let q = grid.point_from_index(front);
            let aim = if q.x.abs_diff(goal.x) >= q.y.abs_diff(goal.y) {
                Point::new(goal.x, q.y)
            } else {
                Point::new(q.x, goal.y)
            };
            if let Some(p) = direct_walk(q, aim)
                .take(depth + 1)
                .find(|p| grid.cells()[p.y * grid.width() + p.x] != Cell::Open)
            {
                match crossing(grid, start, goal, p, (limit - minimum) as u128) {
                    Crossing::Closed => return None,
                    Crossing::Detour => continue,
                    Crossing::Unconstrained => (),
                }
            }
            let (mut u, mut child, mut p) = (t, UNSEEN, goal);
            for _ in depth..minimum {
                let Some(q) = toward(p, start, |q| {
                    let v = q.y * grid.width() + q.x;
                    parent[v] != n && grid.cells()[v] == Cell::Open
                }) else {
                    break;
                };
                child = u;
                u = q.y * grid.width() + q.x;
                parent[child] = u;
                p = q;
            }
            // Only the last step can meet the frontier. Such a join proves
            // a Manhattan walk with the lowest available predecessors.
            if parent[u] != UNSEEN {
                break (u, child, minimum);
            }
            let mut i = t;
            while i != u {
                i = std::mem::replace(&mut parent[i], UNSEEN);
            }
        }
    };
    // Finalize the last layer too: a pending link might look like a distance.
    while front != end {
        front = std::mem::replace(&mut parent[front], depth);
    }
    // Replace distances along the walk with the lowest-index predecessor,
    // exactly the heap's tie break. Only the immediate successor can be an
    // already rewritten neighbor of a cell on a shortest walk.
    let width = grid.width();
    for left in (0..depth).rev() {
        let fits = |v: usize| v != child && parent[v] == left;
        let x = u % width;
        let prev = if u >= width && fits(u - width) {
            u - width
        } else if x > 0 && fits(u - 1) {
            u - 1
        } else if x + 1 < width && fits(u + 1) {
            u + 1
        } else {
            debug_assert!(fits(u + width));
            u + width
        };
        parent[u] = prev;
        child = u;
        u = prev;
    }
    Some(fare as u128)
}

// Each arrival at v has the same toll, so the first settled neighbor
// gives v its cheapest parent. Heap keys break ties by cell index. As soon
// as the goal has a parent its fare is final, even at a high goal toll.
#[inline(never)]
fn weighted<C: Price + TryFrom<u128>>(
    grid: &Grid,
    (s, t): (usize, usize),
    limit: u128,
    parent: &mut [usize],
    heap: &mut BinaryHeap<Reverse<C::Key>>,
) -> Result<Option<u128>, BackupRoutesError> {
    let limit = C::try_from(limit).unwrap_or(C::UNSEEN);
    parent[s] = s;
    heap.clear();
    let (mut cost, mut u) = (C::new(0), s);
    loop {
        heap.try_reserve(4)?;
        grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
            if parent[v] == UNSEEN {
                let next = cost + C::new(grid.traversal_costs()[v]);
                if next <= limit {
                    parent[v] = u;
                    heap.push(Reverse(next.key(v)));
                }
            }
        });
        if parent[t] != UNSEEN {
            return Ok(Some(cost.into() + grid.traversal_costs()[t] as u128));
        }
        let Some(Reverse(key)) = heap.pop() else {
            return Ok(None);
        };
        (cost, u) = C::read(key);
    }
}

impl BackupRoutes {
    /// Minimizes the combined fare among pairs where **each** fare is at most
    /// `ceiling`. The trip, door, sharing and tie rules are those of [`Self::find`].
    /// A zero ceiling allows only a stationary trip. Only `Ok(None)` proves
    /// there is no affordable pair.
    ///
    /// `node_limit` counts door-assignment nodes, not grid cells. The root
    /// counts even for a stationary trip. Each node runs at most one shortest-path
    /// search per route under its current bans. With `k` doors and `n` cells, the
    /// search can visit up to `2^k` nodes, costing `O(n log n)` time each,
    /// with `O(n)` working space overall. Use [`Self::find`] for uncapped trips.
    ///
    /// # Errors
    /// Input validation and storage errors match [`Self::find`]. After validation,
    /// a zero limit or exhaustion before the result is proven returns
    /// [`BackupRoutesError::NodeLimit`], even if a feasible pair was found.
    /// Retrying with a larger allowance starts a new search.
    pub fn find_capped(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
        ceiling: u128,
        node_limit: usize,
    ) -> Result<Option<Self>, BackupRoutesError> {
        let (s, t, mut marks) = Self::validate(grid, start, goal, doors)?;
        if node_limit == 0 {
            return Err(BackupRoutesError::NodeLimit);
        }
        if s == t {
            return Self::duplicate(filled(1, start)?, 0).map(Some);
        }
        // The last move pays the goal toll. All earlier moves cost at least one.
        let distance = start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y);
        let mut floor = (distance - 1) as u128 + grid.traversal_costs()[t] as u128;
        if floor > ceiling {
            return Ok(None);
        }
        let direct = direct_walk(start, goal);
        let index = |p: Point| p.y * grid.width() + p.x;
        let line = grid.width() == 1 || grid.height() == 1;
        let mut probe = start.x != goal.x && start.y != goal.y;
        let implicit = if grid.is_unit_cost() && grid.is_all_open() {
            true
        } else if line {
            // Each interior cell is mandatory, including any expensive ones.
            for step in 1..=distance / 2 {
                let lo = s.min(t) + step;
                let hi = s.max(t) - step;
                let (Some(a), Some(b)) = (
                    grid.traversal_cost_at_index(lo),
                    grid.traversal_cost_at_index(hi),
                ) else {
                    return Ok(None);
                };
                floor += (a - 1) as u128;
                if lo != hi {
                    floor += (b - 1) as u128;
                }
                if floor > ceiling {
                    return Ok(None);
                }
            }
            true
        } else {
            // Approach from both ends so a short prefix or suffix stops the probe.
            let obstruction = direct
                .clone()
                .zip(direct.clone().rev())
                .skip(1)
                .take(distance / 2)
                .find_map(|(front, back)| {
                    if grid.traversal_cost_at_index(index(front)) != Some(1) {
                        Some(front)
                    } else {
                        (grid.traversal_cost_at_index(index(back)) != Some(1)).then_some(back)
                    }
                });
            if let Some(p) = obstruction
                && !grid.is_all_open()
            {
                // Check both endpoints before scanning a long boundary. Allow one
                // more step per affordable lateral offset, capped by the short axis.
                let span = distance.min(grid.width()).min(grid.height());
                let steps = ((ceiling - floor) / 2 + 1).min(span as u128) as usize;
                if trapped(grid, start, steps) || trapped(grid, goal, steps) {
                    return Ok(None);
                }
                // If a detour is mandatory, no child can use a Manhattan suffix.
                match crossing(grid, start, goal, p, ceiling - floor) {
                    Crossing::Closed => return Ok(None),
                    Crossing::Detour => probe = false,
                    Crossing::Unconstrained => (),
                }
            }
            obstruction.is_none()
        };
        let n = grid.cell_count();
        let mut parents = [Vec::new(), Vec::new()];
        // A simple walk pays at most n tolls. Grid already owns n usize
        // tolls, so even twice this bound fits u128 on 32/64-bit.
        let compact = n as u128 * grid.max_assigned_cost() as u128 <= u32::MAX as u128;
        let mut heap = BinaryHeap::new();
        let mut wide = BinaryHeap::new();
        let mut splits = Vec::new();
        let mut best = None;
        let mut upper = u128::MAX;
        let mut second_fare = None;

        for _ in 0..node_limit {
            let mut cheapest =
                |side: usize, limit: u128| -> Result<Option<u128>, BackupRoutesError> {
                    if splits.is_empty() && implicit {
                        return Ok(Some(floor));
                    }
                    // A shared door on a line has no bypass. The child that
                    // excludes it still counts against the node limit.
                    if line {
                        return Ok(None);
                    }
                    let parent = &mut parents[side];
                    parent.clear();
                    parent.try_reserve_exact(n)?;
                    parent.resize(n, UNSEEN);
                    // A banned door is already visited, but n is neither a
                    // predecessor index nor a possible unit distance.
                    for &(door, forbidden, _) in &splits {
                        if side == forbidden {
                            parent[door] = n;
                        }
                    }
                    if grid.is_unit_cost() {
                        Ok(unit(grid, (s, t), limit, parent, probe))
                    } else if compact {
                        weighted::<u32>(grid, (s, t), limit, parent, &mut heap)
                    } else {
                        weighted::<Wide>(grid, (s, t), limit, parent, &mut wide)
                    }
                };

            // Keep the shared root walk on side 1. Descending a split bans a
            // door only on side 0, so side 1's parents and fare still apply.
            let first = usize::from(splits.is_empty());
            if let Some(a) = cheapest(first, ceiling)?
                && a < upper
                && let Some(b) = if first == 1 {
                    Some(a)
                } else if let Some(b) = second_fare {
                    (b < upper - a).then_some(b)
                } else {
                    cheapest(1, ceiling.min(upper - a - 1))?
                }
            {
                let trace = |side: usize| {
                    let parent = &parents[side];
                    iter::successors(Some(t), move |&i| (i != s).then(|| parent[i]))
                };
                let shared = if doors.is_empty() {
                    None
                } else {
                    if first == 0 {
                        for i in trace(0) {
                            marks[i].set_first(1);
                        }
                    }
                    let conflict =
                        |&i: &usize| marks[i].marked() && (first == 1 || marks[i].first() != 0);
                    let shared = if parents[1].is_empty() {
                        direct.clone().rev().map(index).find(conflict)
                    } else {
                        trace(1).find(conflict)
                    };
                    if first == 0 {
                        for i in trace(0) {
                            marks[i].set_first(0);
                        }
                    }
                    shared
                };
                // Any valid pair must avoid this door on at least one route.
                // A split fixes a new door. Banning it cannot reduce either fare.
                if let Some(i) = shared {
                    splits.try_reserve(1)?;
                    splits.push((i, 0usize, a + b));
                    second_fare = Some(b);
                    continue;
                }
                let route = |side: usize, fare: u128| -> Result<Vec<Point>, BackupRoutesError> {
                    let mut steps = Vec::new();
                    if parents[side].is_empty() {
                        steps.try_reserve_exact(distance + 1)?;
                        steps.extend(direct.clone());
                        return Ok(steps);
                    }
                    let len = if grid.is_unit_cost() {
                        fare as usize + 1
                    } else {
                        trace(side).count()
                    };
                    steps.try_reserve_exact(len)?;
                    steps.extend(trace(side).map(|i| grid.point_from_index(i)));
                    steps.reverse();
                    Ok(steps)
                };
                if first == 1 {
                    return Self::duplicate(route(1, a)?, a).map(Some);
                }
                upper = a + b;
                best = Some(Self {
                    routes: [route(0, a)?, route(1, b)?],
                    fares: [a, b],
                    total: upper,
                });
            }

            // Only the root's two children are mirror images. A parent's
            // independent sum bounds both children below, even for tied walks.
            loop {
                let depth = splits.len();
                let Some((_, forbidden, lower)) = splits.last_mut() else {
                    return Ok(best);
                };
                if depth > 1 && *forbidden == 0 && *lower < upper {
                    *forbidden = 1;
                    second_fare = None;
                    break;
                }
                splits.pop();
            }
        }
        Err(BackupRoutesError::NodeLimit)
    }
}
