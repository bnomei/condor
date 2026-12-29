//! Keep player choices at stationary posts among the cheapest four-way routes.

use std::{
    borrow::Cow,
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use crate::{Cell, Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};

/// A blocked cell whose identity the game tracks across edits.
///
/// Keep pins scoped to one map. Change the generation on replacement or
/// motion, even if the post returns before the next query. Never reuse a
/// key and generation for another post.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoutePost {
    /// Unique key within the map.
    pub key: u64,
    /// Game-assigned version of this post.
    pub generation: u64,
    /// Current blocked cell.
    pub cell: Point,
}

/// An owned choice of how to pass a post on one directed trip.
///
/// The choice preserves the net number of eastward minus westward crossings
/// above the post (between its column and the next). It does not fix a
/// waypoint or the rest of the walk. Keep the pin when rebuilding [`RoutePins`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RoutePin {
    post: RoutePost,
    start: Point,
    goal: Point,
    crossing: i64,
}

impl RoutePin {
    /// Pick from a displayed path. Different pins can come from different
    /// walks, even ones that are no longer cheapest.
    ///
    /// Returns `None` unless the post is blocked and the walk visits distinct
    /// open cells in cardinal steps, priced exactly on entry after the start.
    #[must_use]
    pub fn pick(grid: &Grid, post: RoutePost, path: &Path) -> Option<Self> {
        if grid.cell(post.cell) != Some(Cell::Blocked) || !grid.is_walkable(path.start()) {
            return None;
        }
        let mut previous = path.start();
        let mut horizontal = 0;
        let mut price = 0usize;
        let mut crossing = 0;
        for pair in path.steps().windows(2) {
            let (a, b) = (pair[0], pair[1]);
            price = price.checked_add(grid.traversal_cost(b)?)?;
            let dx = a.x.abs_diff(b.x);
            if dx + a.y.abs_diff(b.y) != 1 || b == previous {
                return None;
            }
            horizontal += dx;
            previous = a;
            // East minus west, on the upward ray from the post's NE corner.
            if a.y < post.cell.y {
                crossing += i64::from(b.x > post.cell.x) - i64::from(a.x > post.cell.x);
            }
        }
        if price != path.cost() {
            return None;
        }
        // When either coordinate is monotone, a loop would have to stay
        // on one row or column and immediately retrace a step at its turn.
        let (start, goal) = (path.start(), path.goal());
        if horizontal != start.x.abs_diff(goal.x)
            && path.len() - 1 - horizontal != start.y.abs_diff(goal.y)
        {
            let mut cells: Vec<_> = path
                .steps()
                .iter()
                .map(|p| p.y * grid.width() + p.x)
                .collect();
            cells.sort_unstable();
            if cells.windows(2).any(|pair| pair[0] == pair[1]) {
                return None;
            }
        }
        Some(Self {
            post,
            start,
            goal,
            crossing,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Refusal {
    DifferentTrip(usize),
    Lost(usize),
    NoRoute,
    PriceOverflow,
    NotAtBest {
        price: usize,
        pin: usize,
        min: i64,
        max: i64,
    },
    /// Each pin works alone. Along the corner chain, the sum of local upper
    /// bounds on crossing changes is `limit`, below the requested to - from.
    Conflict {
        price: usize,
        from: usize,
        to: usize,
        limit: i64,
        chain: Vec<Point>,
    },
}

/// Why [`RoutePins::query`] could not honor the choices. Indices are zero-based
/// positions in the supplied slice. `price` is the cheapest unpinned cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RoutePinError {
    /// The pin belongs to another start or goal, including a reversed trip.
    #[error("pin {0} belongs to a different trip")]
    DifferentTrip(usize),
    /// The game could not resolve the exact post, or its cell is no longer blocked.
    #[error("pin {0} lost its post")]
    Lost(usize),
    /// The endpoints are disconnected, even without pins.
    #[error("no route connects the endpoints")]
    NoRoute,
    /// A route exists, but even its minimum price exceeds `usize::MAX`.
    #[error("the cheapest route costs more than usize::MAX")]
    PriceOverflow,
    /// This pin alone rules out every cheapest walk.
    #[error("pin {pin} cannot be kept at price {price}")]
    NotAtBest { price: usize, pin: usize },
    /// Each pin works alone, but the indicated pair cannot coexist at this price.
    #[error("pins {from} and {to} conflict at price {price}")]
    Conflict {
        price: usize,
        from: usize,
        to: usize,
    },
}

/// Reusable choices for one directed four-way trip on a borrowed grid.
///
/// Rebuild and query again after any map edit, even when the edit preserves
/// every [`crate::AStar`] path. Another tied walk may no longer be cheapest.
/// Picks and paths can outlive the grid. No budgets, visit counts or tie order.
pub struct RoutePins<'a> {
    grid: &'a Grid,
    start: Point,
    goal: Point,
    network: Result<Network, Refusal>,
}

impl<'a> RoutePins<'a> {
    /// Prepare one trip. Disconnection and price overflow are query outcomes.
    ///
    /// # Errors
    /// Rejects a blocked or out-of-bounds start, then goal.
    pub fn new(grid: &'a Grid, start: Point, goal: Point) -> Result<Self, GridSearchError> {
        validate_request(grid, SearchRequest::new(start, goal))?;
        Ok(Self {
            grid,
            start,
            goal,
            network: Network::build(grid, start, goal),
        })
    }

    /// Return an owned cheapest path that keeps every pin. The start is free;
    /// no choice can authorize a more expensive detour. Pass `&[]` to retry
    /// without pins. Resolve each key against the same current map, returning
    /// `None` for missing or ambiguous keys.
    ///
    /// # Errors
    /// Checks trip then post for each pin in order, before reporting disconnection
    /// or overflow. The first individually impossible pin precedes any pair conflict.
    pub fn query(
        &self,
        pins: &[RoutePin],
        live: impl Fn(u64) -> Option<RoutePost>,
    ) -> Result<Path, RoutePinError> {
        // Keep the signed bounds and corner proof private to the solver.
        self.route(pins, live).map_err(|reason| match reason {
            Refusal::DifferentTrip(i) => RoutePinError::DifferentTrip(i),
            Refusal::Lost(i) => RoutePinError::Lost(i),
            Refusal::NoRoute => RoutePinError::NoRoute,
            Refusal::PriceOverflow => RoutePinError::PriceOverflow,
            Refusal::NotAtBest { price, pin, .. } => RoutePinError::NotAtBest { price, pin },
            Refusal::Conflict {
                price, from, to, ..
            } => RoutePinError::Conflict { price, from, to },
        })
    }

    fn route(
        &self,
        pins: &[RoutePin],
        live: impl Fn(u64) -> Option<RoutePost>,
    ) -> Result<Path, Refusal> {
        for (i, pin) in pins.iter().enumerate() {
            if (pin.start, pin.goal) != (self.start, self.goal) {
                return Err(Refusal::DifferentTrip(i));
            }
            if live(pin.post.key) != Some(pin.post)
                || self.grid.cell(pin.post.cell) != Some(Cell::Blocked)
            {
                return Err(Refusal::Lost(i));
            }
        }
        let net = self.network.as_ref().map_err(Clone::clone)?;
        let potential = net.solve(pins)?;
        let mut steps = Vec::with_capacity(net.length);
        steps.push(self.start);
        let mut a = self.start;
        let (stride, mut nw) = (net.dual.stride, net.dual.corner(a));
        while a != self.goal {
            // A tight edge is used iff its upper bound is attained.
            let used = |l: usize, dir: usize| {
                let (r, cost) = net.dual.edge(l, dir);
                net.dual.masks[l] & (TIED << dir) != 0 && potential[r] - potential[l] == cost
            };
            if used(nw + 1, 1) {
                a.x += 1;
                nw += 1;
            } else if used(nw + stride + 1, 2) {
                a.y += 1;
                nw += stride;
            } else if used(nw + stride, 3) {
                a.x -= 1;
                nw -= 1;
            } else {
                assert!(used(nw, 0), "unit flow on a DAG has a unique continuation");
                a.y -= 1;
                nw -= stride;
            }
            steps.push(a);
        }
        Ok(Path::from_steps_with_cost(steps, net.price).unwrap())
    }
}

/// Search marks in a window that grows with the search, so a board pays for
/// what the start can reach within the price, not for its padding. A mark is
/// zero until its cell is offered a price. The stage identifies offers from
/// the current settled price. Bits 0 to 3 name the neighbors to the S, W, N
/// and E that tied for the cheapest offer.
struct Window {
    low: Point,
    /// Exclusive.
    high: Point,
    marks: Vec<u32>,
}

/// A cheapest route passes through the cell.
const ON_ROUTE: u32 = 16;
const STAGE: u32 = 32;

impl Window {
    /// Only offers from the same price can tie. Between prices we can retire
    /// all old tags to STAGE (also used by the start) before reusing any tag.
    fn next_stage(&mut self, stage: u32) -> u32 {
        stage.checked_add(STAGE).unwrap_or_else(|| {
            for mark in &mut self.marks {
                if *mark != 0 {
                    *mark = STAGE | (*mark & (STAGE - 1));
                }
            }
            2 * STAGE
        })
    }

    fn width(&self) -> usize {
        self.high.x - self.low.x
    }

    fn slot(&self, p: Point) -> usize {
        (p.y - self.low.y) * self.width() + p.x - self.low.x
    }

    /// Make room for every neighbor of `p`, doubling the sides that lack it.
    fn surround(&mut self, grid: &Grid, p: Point) {
        let (width, height) = (self.width(), self.high.y - self.low.y);
        let (mut low, mut high) = (self.low, self.high);
        if p.x == low.x {
            low.x = low.x.saturating_sub(width);
        }
        if p.y == low.y {
            low.y = low.y.saturating_sub(height);
        }
        if p.x + 1 == high.x {
            high.x = (high.x + width).min(grid.width());
        }
        if p.y + 1 == high.y {
            high.y = (high.y + height).min(grid.height());
        }
        if (low, high) == (self.low, self.high) {
            return;
        }
        let stride = high.x - low.x;
        let mut marks = vec![0; stride * (high.y - low.y)];
        let first = (self.low.y - low.y) * stride + self.low.x - low.x;
        for (old, new) in self
            .marks
            .chunks_exact(width)
            .zip(marks[first..].chunks_mut(stride))
        {
            new[..width].copy_from_slice(old);
        }
        *self = Self { low, high, marks };
    }
}

/// Lattice of grid corners around the cells on cheapest routes. No such route
/// crosses the rim or anything beyond it, so all of that is exterior. No face
/// IDs: crossing any absent edge imposes equality, including across blocked
/// cells. Directions are E, S, W, N. Bit d means cost 1, otherwise 0. Bit d + 4
/// marks a tied step.
struct Dual {
    low: Point,
    stride: usize,
    masks: Vec<u8>,
}

const TIED: u8 = 16;

impl Dual {
    /// The nearest corner of the lattice. All corners past a side share its
    /// potential and, below the last row, its reference crossings.
    fn corner(&self, p: Point) -> usize {
        let last = Point::new(self.stride - 1, self.masks.len() / self.stride - 1);
        p.y.saturating_sub(self.low.y).min(last.y) * self.stride
            + p.x.saturating_sub(self.low.x).min(last.x)
    }

    fn steps(&self) -> [usize; 4] {
        [1, self.stride, usize::MAX, self.stride.wrapping_neg()]
    }

    #[inline]
    fn edge(&self, i: usize, dir: usize) -> (usize, i32) {
        let bit = (self.masks[i] >> dir) & 1;
        (i.wrapping_add(self.steps()[dir]), i32::from(bit))
    }

    // Upper bounds from the exterior; reversing gives negated lower bounds.
    // Every rim corner starts at zero, which no offer improves.
    fn distances(&self, reverse: bool) -> Vec<i32> {
        let (n, stride) = (self.masks.len(), self.stride);
        let mut distances = vec![0; n];
        let mut rim = Vec::from_iter((0..stride).chain(n - stride..n));
        for row in (stride..n - stride).step_by(stride) {
            distances[row + 1..row + stride - 1].fill(i32::MAX);
            rim.extend([row, row + stride - 1]);
        }
        self.spread(&mut distances, 0, rim, vec![], reverse);
        distances
    }

    /// Lower `values` to the least seed plus distance from it. All of `near`
    /// starts at `level`; the other seeds are ordered from last to first.
    fn spread(
        &self,
        values: &mut [i32],
        mut level: i32,
        mut near: Vec<usize>,
        mut seeds: Vec<(i32, usize)>,
        reverse: bool,
    ) {
        let steps = self.steps();
        let mut far = vec![];
        loop {
            while let Some((_, i)) = seeds.pop_if(|seed| seed.0 == level) {
                near.push(i);
            }
            while let Some(i) = near.pop() {
                if values[i] < level {
                    continue;
                }
                for (dir, step) in steps.into_iter().enumerate() {
                    let j = i.wrapping_add(step);
                    let Some(known) = values.get_mut(j) else {
                        continue;
                    };
                    let bits = if reverse {
                        self.masks[j] >> (dir ^ 2)
                    } else {
                        self.masks[i] >> dir
                    };
                    let value = level + i32::from(bits & 1);
                    if value < *known {
                        *known = value;
                        if value == level { &mut near } else { &mut far }.push(j);
                    }
                }
            }
            std::mem::swap(&mut near, &mut far);
            level = if near.is_empty() {
                match seeds.last() {
                    Some(seed) => seed.0,
                    None => break,
                }
            } else {
                level + 1
            };
        }
    }
}

struct Network {
    price: usize,
    /// Cells on the reference path. Other cheapest paths are often as long.
    length: usize,
    dual: Dual,
    // A net crossing of k takes k nested turns around the corner, so more than
    // k * k cells. No board in memory gets near i32::MAX.
    reference: Vec<i32>,
    upper: Vec<i32>,
    to_zero: Vec<i32>,
}

impl Window {
    // Fill the tie and route bits if the price lower bound is tight and
    // every interior offer is accounted for. Otherwise leave marks clear.
    // At Manhattan distance d > 0, entry costs at least d - 1 plus the
    // destination toll. Every tied predecessor at that bound is one step
    // closer and costs exactly d - 1 to reach. STAGE marks these sources.
    fn direct(&mut self, grid: &Grid, start: Point, goal: Point) -> Option<usize> {
        let columns = start.x.abs_diff(goal.x) + 1;
        let rows = start.y.abs_diff(goal.y) + 1;
        let steps = columns + rows - 2;
        let goal_slot = self.slot(goal);
        if steps == 0 {
            self.marks[goal_slot] = ON_ROUTE;
            return Some(0);
        }
        let price = (steps - 1).checked_add(grid.traversal_cost(goal)?)?;
        // Columns and rows count from the start toward the goal. Pair each
        // signed stride with the bit pointing back to its predecessor.
        let (dx, horizontal) = if start.x < goal.x {
            (1, 2)
        } else {
            (usize::MAX, 8)
        };
        let (dy, vertical) = if start.y < goal.y {
            (1, 4)
        } else {
            (usize::MAX, 1)
        };
        let row_step = dy.wrapping_mul(self.width());
        let mut y = start.y;
        let (mut first, mut last) = (0usize, 0);
        let mut farthest = 0;
        'rows: loop {
            // A row can only start under the preceding span. Once past its
            // end, only a horizontal step can continue the row.
            let row = self.slot(Point::new(start.x, y));
            let base = y * grid.width() + start.x;
            let end = last;
            farthest = farthest.max(end);
            let (begin, mut reached, mut across) = if y == start.y {
                // The start is a source regardless of its entry toll.
                self.marks[row] = STAGE;
                (1, 1, horizontal)
            } else {
                (first, 0, 0)
            };
            let mut gap = false;
            for column in begin..columns {
                if column > end && across == 0 {
                    break;
                }
                let offset = column.wrapping_mul(dx);
                let i = row.wrapping_add(offset);
                let mut mark = across;
                across = 0;
                let Some(cost) = grid.traversal_cost_at_index(base.wrapping_add(offset)) else {
                    continue;
                };
                if y != start.y && self.marks[i.wrapping_sub(row_step)] & STAGE != 0 {
                    mark |= vertical;
                }
                if mark == 0 {
                    gap = reached != 0;
                    continue;
                }
                // Missing offers before or after a row's span are exterior:
                // no cheapest route separates those corners from the rim.
                // Don't skip offers inside, even off the goal DAG, since
                // they can change which conflict proof is found first.
                if gap {
                    break 'rows;
                }
                if reached == 0 {
                    first = column;
                }
                last = column;
                reached += 1;
                if cost == 1 {
                    mark |= STAGE;
                    across = horizontal;
                }
                self.marks[i] = mark;
            }
            // A sparse frontier is cheaper to follow by its four neighbors
            // than by inspecting the entire next span.
            if 4 * reached <= last - first || y == goal.y {
                break;
            }
            y = y.wrapping_add(dy);
        }
        if self.marks[goal_slot] == 0 {
            // Clear only the touched box. The far side of a wall may
            // never be visited, even by the general search.
            let span = farthest.max(last);
            let x = if dx == 1 { start.x } else { start.x - span };
            for y in start.y.min(y)..=start.y.max(y) {
                let row = self.slot(Point::new(x, y));
                self.marks[row..=row + span].fill(0);
            }
            return None;
        }
        // All tied routes stay in the endpoints' box. Mark them in
        // reverse row order, without a stack or a second bounds search.
        self.marks[goal_slot] |= ON_ROUTE;
        for row in 0..rows {
            let mut i = goal_slot.wrapping_sub(row.wrapping_mul(row_step));
            for _ in 0..columns {
                let mark = self.marks[i];
                if mark & ON_ROUTE != 0 {
                    if mark & horizontal != 0 {
                        self.marks[i.wrapping_sub(dx)] |= ON_ROUTE;
                    }
                    if mark & vertical != 0 {
                        self.marks[i.wrapping_sub(row_step)] |= ON_ROUTE;
                    }
                }
                i = i.wrapping_sub(dx);
            }
        }
        Some(price)
    }

    fn search(grid: &Grid, start: Point, goal: Point) -> Result<(Self, usize), Refusal> {
        let sealed = |p| {
            let mut isolated = true;
            grid.for_each_neighbor4(p, |_, _| isolated = false);
            isolated
        };
        if start != goal && (!grid.is_reachable(start, goal) || sealed(start) || sealed(goal)) {
            return Err(Refusal::NoRoute);
        }
        let mut window = Window {
            low: Point::new(
                start.x.min(goal.x).saturating_sub(2),
                start.y.min(goal.y).saturating_sub(2),
            ),
            high: Point::new(
                (start.x.max(goal.x) + 3).min(grid.width()),
                (start.y.max(goal.y) + 3).min(grid.height()),
            ),
            marks: vec![],
        };
        window.marks = vec![0; window.width() * (window.high.y - window.low.y)];
        if let Some(price) = window.direct(grid, start, goal) {
            return Ok((window, price));
        }
        let from = window.slot(start);
        window.marks[from] = STAGE;
        let s = grid.index_of(start).unwrap();
        let t = grid.index_of(goal).unwrap();
        // Positive destination tolls: the first settled neighbor gives the
        // final price. Keep *every* tied arc, even if it is off the goal DAG.
        // Offers through toll one arrive in price order and need no heap.
        let mut line = VecDeque::from([(0usize, s)]);
        let mut heap = BinaryHeap::<Reverse<(usize, usize)>>::new();
        // Prices past usize::MAX only tell overflow from disconnection.
        let mut beyond = vec![];
        let mut best = None;
        let (mut stage, mut settled) = (2 * STAGE, 0);
        let price = loop {
            let next = match (line.front(), heap.peek()) {
                (Some(a), Some(Reverse(b))) if a.0 <= b.0 => line.pop_front(),
                (_, Some(_)) => heap.pop().map(|Reverse(b)| b),
                _ => line.pop_front(),
            };
            if let Some(best) = best {
                match next {
                    // Ties with the goal's price settle up to its cell index.
                    Some(next) if next < (best, t) => {}
                    Some((price, _)) if price == best => continue,
                    _ => break best,
                }
            }
            let Some((price, u)) = next.or_else(|| Some((usize::MAX, beyond.pop()?))) else {
                return Err(Refusal::NoRoute);
            };
            if u == t {
                return Err(Refusal::PriceOverflow);
            }
            if price != settled {
                settled = price;
                stage = window.next_stage(stage);
            }
            let a = grid.point_from_index(u);
            window.surround(grid, a);
            let (slot, width) = (window.slot(a), window.width());
            // Inline so each neighbor has a fixed slot offset and tie bit.
            grid.for_each_neighbor4(
                a,
                #[inline(always)]
                |b, v| {
                    // The step arrives from the N, S, W or E of b.
                    let (slot, tie) = if a.y < b.y {
                        (slot + width, 4)
                    } else if a.y > b.y {
                        (slot - width, 1)
                    } else if a.x < b.x {
                        (slot + 1, 2)
                    } else {
                        (slot - 1, 8)
                    };
                    let mark = &mut window.marks[slot];
                    if *mark == 0 {
                        *mark = stage | tie;
                        match price.checked_add(grid.traversal_costs()[v]) {
                            Some(offer) => {
                                if v == t {
                                    best = Some(offer);
                                }
                                if offer - price == 1 {
                                    line.push_back((offer, v));
                                } else {
                                    heap.push(Reverse((offer, v)));
                                }
                            }
                            None => beyond.push(v),
                        }
                    } else if *mark & !(STAGE - 1) == stage {
                        *mark |= tie;
                    }
                },
            );
        };
        Ok((window, price))
    }
}

impl Network {
    fn build(grid: &Grid, start: Point, goal: Point) -> Result<Self, Refusal> {
        let (mut window, price) = Window::search(grid, start, goal)?;
        // The box of cells on some cheapest route.
        let width = window.width();
        let behind = [width, usize::MAX, width.wrapping_neg(), 1];
        let from = window.slot(start);
        let first = window.slot(goal);
        let mut low = Point::new(start.x.min(goal.x), start.y.min(goal.y));
        let mut high = Point::new(start.x.max(goal.x), start.y.max(goal.y));
        let mut todo = vec![];
        if window.marks[first] & ON_ROUTE == 0 {
            window.marks[first] |= ON_ROUTE;
            todo.push(first);
        }
        while let Some(i) = todo.pop() {
            let p = Point::new(window.low.x + i % width, window.low.y + i / width);
            low = Point::new(low.x.min(p.x), low.y.min(p.y));
            high = Point::new(high.x.max(p.x), high.y.max(p.y));
            for (d, step) in behind.into_iter().enumerate() {
                let j = i.wrapping_add(step);
                if window.marks[i] & (1 << d) != 0 && window.marks[j] & ON_ROUTE == 0 {
                    window.marks[j] |= ON_ROUTE;
                    todo.push(j);
                }
            }
        }
        drop(todo);
        // Each tied step crosses from its left corner to its right corner.
        let stride = high.x - low.x + 2;
        let n = stride * (high.y - low.y + 2);
        let mut dual = Dual {
            low,
            stride,
            masks: vec![0; n],
        };
        let lefts = [stride, 0, 1, stride + 1];
        for y in low.y..=high.y {
            let row = window.slot(Point::new(low.x, y));
            let corner = (y - low.y) * stride;
            let (top, bottom) = dual.masks[corner..corner + 2 * stride].split_at_mut(stride);
            let marks = &window.marks[row..row + stride - 1];
            // At each column, the west cell supplies directions 2 and 3,
            // the east cell 0 and 1. Only the top corners have prior bits.
            let mut put = |x: usize, west: u32, east: u32| {
                let bits = ((west & 0b1100) | (east & 0b0011)) as u8;
                top[x] |= (bits & 0b0110) * (TIED | 1);
                bottom[x] = (bits & 0b1001) * (TIED | 1);
            };
            put(0, 0, marks[0]);
            for x in 1..stride - 1 {
                put(x, marks[x - 1], marks[x]);
            }
            put(stride - 1, marks[stride - 2], 0);
        }
        let (mut reference, mut length) = (vec![0; n], 1);
        // Follow one tight path R back. On each forward arc e the selected
        // flow is R(e) + f(right) - f(left). Its upper bound is 1 - R(e),
        // its reverse bound R(e). Both bounds are zero off the support.
        let mut v = first;
        let mut nw = dual.corner(goal);
        while v != from {
            let mark = window.marks[v];
            let d = [0, 2, 3, 1]
                .into_iter()
                .find(|d| mark & (1 << d) != 0)
                .unwrap();
            let l = nw + lefts[d];
            let (r, _) = dual.edge(l, d);
            dual.masks[l] &= !(1 << d);
            dual.masks[r] |= 1 << (d ^ 2);
            if d % 2 == 1 {
                reference[l.max(r)] = if d == 1 { 1 } else { -1 };
            }
            length += 1;
            v = v.wrapping_add(behind[d]);
            nw = nw.wrapping_add([stride, usize::MAX, stride.wrapping_neg(), 1][d]);
        }
        // Integrate a path down each column to translate post crossings.
        let integrate = |crossings: &mut [i32]| {
            for i in stride..n {
                crossings[i] += crossings[i - stride];
            }
        };
        integrate(&mut reference);
        // The heading, E, S, W or N, that enters a cell from the exterior.
        let enter = |p: Point| {
            [p.x == low.x, p.y == low.y, p.x == high.x, p.y == high.y]
                .iter()
                .position(|&rim| rim)
        };
        let (upper, to_zero) = if let (Some(from_rim), Some(_)) = (enter(start), enter(goal)) {
            // Every path then cuts the lattice in two. Another can only leave
            // it to the left and rejoin after raising all corners between, so
            // the path that keeps left has every upper bound at once, and the
            // one that keeps right every lower bound.
            let keep = |turns: [usize; 3]| {
                let mut crossings = vec![0; n];
                let (mut v, mut nw, mut heading) = (from, dual.corner(start), from_rim);
                while v != first {
                    (heading, v) = turns
                        .into_iter()
                        .map(|turn| (heading + turn) % 4)
                        .map(|h| (h, v.wrapping_sub(behind[(h + 1) % 4])))
                        .find(|&(h, next)| {
                            let tie = ON_ROUTE | 1 << ((h + 1) % 4);
                            window.marks.get(next).is_some_and(|m| m & tie == tie)
                        })
                        .unwrap();
                    match heading {
                        0 => crossings[nw + stride + 1] = 1,
                        2 => crossings[nw + stride] = -1,
                        _ => {}
                    }
                    nw = dual.edge(nw, heading).0;
                }
                integrate(&mut crossings);
                crossings
            };
            let (mut upper, mut to_zero) = (keep([3, 0, 1]), keep([1, 0, 3]));
            for (i, r) in reference.iter().enumerate() {
                upper[i] -= r;
                to_zero[i] = r - to_zero[i];
            }
            (upper, to_zero)
        } else {
            (dual.distances(false), dual.distances(true))
        };
        Ok(Self {
            price,
            length,
            upper,
            to_zero,
            reference,
            dual,
        })
    }

    fn solve(&self, pins: &[RoutePin]) -> Result<Cow<'_, [i32]>, Refusal> {
        let corner = |p: &RoutePin| {
            let Point { x, y } = p.post.cell;
            self.dual.corner(Point::new(x + 1, y))
        };
        let mut values = Cow::Borrowed(&self.upper[..]);
        let mut seeds = vec![];
        for (pin, p) in pins.iter().enumerate() {
            let i = corner(p);
            let [reference, to_zero, upper] =
                [&self.reference, &self.to_zero, &self.upper].map(|v| i64::from(v[i]));
            let value = p.crossing - reference;
            if value < -to_zero || value > upper {
                return Err(Refusal::NotAtBest {
                    price: self.price,
                    pin,
                    min: reference - to_zero,
                    max: reference + upper,
                });
            }
            let value = value as i32;
            if value < values[i] {
                values.to_mut()[i] = value;
                seeds.push((value, i));
            }
        }
        if seeds.is_empty() {
            return Ok(values);
        }
        // Greatest feasible extension: min over the exterior and each pin
        // of seed + directed distance. The exterior stays at zero, so no offer
        // leaves the lattice.
        seeds.sort_unstable_by(|a, b| b.cmp(a));
        let first = seeds[seeds.len() - 1].0;
        self.dual
            .spread(values.to_mut(), first, vec![], seeds.clone(), false);
        let crossing = |i: usize| i64::from(values[i] + self.reference[i]);
        for (to, p) in pins.iter().enumerate() {
            let actual = crossing(corner(p));
            if actual < p.crossing {
                let chain = self.chain(&values, seeds, corner(p));
                // Singleton checks exclude the exterior as a cause. The
                // source may even be the same corner with a different lock.
                let from = pins
                    .iter()
                    .position(|q| corner(q) == chain[0] && q.crossing == crossing(chain[0]))
                    .unwrap();
                let Dual { low, stride, .. } = self.dual;
                return Err(Refusal::Conflict {
                    price: self.price,
                    from,
                    to,
                    limit: actual - pins[from].crossing,
                    chain: chain
                        .into_iter()
                        .map(|i| Point::new(low.x + i % stride, low.y + i / stride))
                        .collect(),
                });
            }
        }
        Ok(values)
    }

    /// Corners from the pin that caps `to`. Each is reached from the first
    /// corner that attains its value, in order of value and then position.
    /// Corners still at their upper bound owe nothing to a pin.
    fn chain(&self, values: &[i32], mut seeds: Vec<(i32, usize)>, to: usize) -> Vec<usize> {
        let mut parent = vec![UNREACHED; values.len()];
        seeds.retain(|&(value, i)| value == values[i]);
        for &(_, i) in &seeds {
            parent[i] = SEED;
        }
        let (mut near, mut far, mut level) = (BinaryHeap::new(), vec![], 0);
        while parent[to] == UNREACHED {
            let Some(Reverse(i)) = near.pop() else {
                level = if far.is_empty() {
                    seeds[seeds.len() - 1].0
                } else {
                    level + 1
                };
                near = std::mem::take(&mut far).into();
                while let Some((_, i)) = seeds.pop_if(|seed| seed.0 == level) {
                    near.push(Reverse(i));
                }
                continue;
            };
            for dir in 0..4 {
                let (j, cost) = self.dual.edge(i, dir);
                let lowered = values[j] < self.upper[j];
                if lowered && level + cost == values[j] && parent[j] == UNREACHED {
                    parent[j] = dir as u8;
                    if cost == 0 {
                        near.push(Reverse(j));
                    } else {
                        far.push(Reverse(j));
                    }
                }
            }
        }
        let mut chain = vec![to];
        let mut i = to;
        while parent[i] != SEED {
            i = self.dual.edge(i, usize::from(parent[i] ^ 2)).0;
            chain.push(i);
        }
        chain.reverse();
        chain
    }
}

// Otherwise the direction of the step from the parent.
const SEED: u8 = 4;
const UNREACHED: u8 = 5;

#[cfg(test)]
mod tests {
    use super::*;

    fn display(start: Point, moves: &str, price: usize) -> Path {
        let mut p = start;
        let mut steps = vec![p];
        for step in moves.bytes() {
            match step {
                b'R' => p.x += 1,
                b'L' => p.x -= 1,
                b'D' => p.y += 1,
                b'U' => p.y -= 1,
                _ => unreachable!(),
            }
            steps.push(p);
        }
        Path::from_steps_with_cost(steps, price).unwrap()
    }

    #[test]
    fn signed_pins_can_conflict_only_at_the_new_best_price() {
        let mut grid = Grid::try_from_rows(["...3.", ".#.#.", ".3..."]).unwrap();
        let s = Point::new(4, 1);
        let t = Point::new(0, 1);
        let posts = [1, 3].map(|x| RoutePost {
            key: x as u64,
            generation: 8,
            cell: Point::new(x, 1),
        });
        let live = |k| posts.iter().copied().find(|p| p.key == k);
        let picked = display(s, "DLLUULLD", 8);
        let locks = posts.map(|p| RoutePin::pick(&grid, p, &picked).unwrap());
        assert_eq!(locks.map(|p| p.crossing), [-1, 0]);
        assert_eq!(
            RoutePins::new(&grid, s, t).unwrap().route(&locks, live),
            Ok(picked)
        );

        // The mixed walk now costs 9. Both straight alternatives still cost 8.
        grid.set_traversal_cost(Point::new(2, 1), 2).unwrap();
        let preview = RoutePins::new(&grid, s, t).unwrap();
        for (pin, moves) in locks.into_iter().zip(["ULLLLD", "DLLLLU"]) {
            assert_eq!(preview.route(&[pin], live), Ok(display(s, moves, 8)));
        }
        assert!(matches!(
            preview.route(&locks, live),
            Err(Refusal::Conflict {
                price: 8,
                from: 0,
                to: 1,
                limit: 0,
                chain,
            }) if chain.first() == Some(&Point::new(2, 1)) && chain.last() == Some(&Point::new(4, 1))
        ));

        grid.set_traversal_cost(Point::new(3, 0), 1).unwrap();
        assert_eq!(
            RoutePins::new(&grid, s, t).unwrap().route(&locks, live),
            Err(Refusal::NotAtBest {
                price: 6,
                pin: 1,
                min: -1,
                max: -1,
            })
        );
    }

    #[test]
    fn padding_only_shifts_answers() {
        let small = Grid::try_from_rows(["...3.", ".#.#.", ".3..."]).unwrap();
        let shift = |p: Point| Point::new(p.x + 7, p.y + 6);
        let mut big = Grid::builder(19, 15)
            .blocked((0..19 * 15).map(|i| (i % 19, i / 19)))
            .build()
            .unwrap();
        for p in (0..15).map(|i| Point::new(i % 5, i / 5)) {
            if let Some(toll) = small.traversal_cost(p) {
                big.set_cell(shift(p), Cell::Open).unwrap();
                big.set_traversal_cost(shift(p), toll).unwrap();
            }
        }
        let s = shift(Point::new(4, 1));
        let t = shift(Point::new(0, 1));
        let picked = display(s, "DLLUULLD", 8);
        // Two real choices, then posts below, above and past either side.
        let cells = [(8, 7), (10, 7), (9, 13), (9, 1), (2, 7), (16, 7), (6, 14)];
        let posts = cells.map(|(x, y)| RoutePost {
            key: x as u64 * 100 + y as u64,
            generation: 1,
            cell: Point::new(x, y),
        });
        let live = |k| posts.iter().copied().find(|p| p.key == k);
        let locks = posts.map(|p| RoutePin::pick(&big, p, &picked).unwrap());
        assert_eq!(locks.map(|p| p.crossing), [-1, 0, -1, 0, 0, 0, 0]);
        let routes = RoutePins::new(&big, s, t).unwrap();
        assert_eq!(routes.route(&locks, live), Ok(picked));
        for (pin, lock) in locks.iter().enumerate().skip(2) {
            let mut turned = locks;
            turned[pin].crossing += 1;
            assert_eq!(
                routes.route(&turned, live),
                Err(Refusal::NotAtBest {
                    price: 8,
                    pin,
                    min: lock.crossing,
                    max: lock.crossing,
                })
            );
        }
        big.set_traversal_cost(shift(Point::new(2, 1)), 2).unwrap();
        let chain = [(2, 1), (3, 1), (4, 1)].map(|(x, y)| shift(Point::new(x, y)));
        assert_eq!(
            RoutePins::new(&big, s, t).unwrap().route(&locks, live),
            Err(Refusal::Conflict {
                price: 8,
                from: 0,
                to: 1,
                limit: 0,
                chain: chain.to_vec(),
            })
        );
    }

    #[test]
    fn a_start_among_its_routes_keeps_both_ways_round() {
        let grid = Grid::try_from_rows([".....", ".#.#.", ".###.", "....."]).unwrap();
        let s = Point::new(2, 1);
        let t = Point::new(2, 3);
        let posts = [(1, 1), (2, 2)].map(|(x, y)| RoutePost {
            key: x as u64,
            generation: 0,
            cell: Point::new(x, y),
        });
        let live = |k| posts.iter().copied().find(|p| p.key == k);
        let routes = RoutePins::new(&grid, s, t).unwrap();
        let ways = ["ULLDDDRR", "URRDDDLL"].map(|moves| display(s, moves, 8));
        let [left, right] = ways.map(|way| {
            let locks = posts.map(|p| RoutePin::pick(&grid, p, &way).unwrap());
            assert_eq!(routes.route(&locks, live), Ok(way));
            locks
        });
        assert!(matches!(
            routes.route(&[left[0], right[1]], live),
            Err(Refusal::Conflict {
                price: 8,
                from: 0,
                to: 1,
                limit: 1,
                ..
            })
        ));
    }

    #[test]
    fn a_conflict_names_the_same_chain_among_equals() {
        let grid = Grid::try_from_rows([".....#", ".#.#..", ".#....", "..#...", "......"]).unwrap();
        let s = Point::new(0, 1);
        let t = Point::new(4, 3);
        let posts = [(3, 1), (2, 3)].map(|(x, y)| RoutePost {
            key: x as u64,
            generation: 0,
            cell: Point::new(x, y),
        });
        let live = |k| posts.iter().copied().find(|p| p.key == k);
        let above = RoutePin::pick(&grid, posts[0], &display(s, "URRRRDDD", 8)).unwrap();
        let below = RoutePin::pick(&grid, posts[1], &display(s, "DDDRRRRU", 8)).unwrap();
        // Going west around (2, 2) and (2, 1) is as tight but was never named.
        let chain = [(3, 3), (3, 2), (3, 1), (4, 1)].map(|(x, y)| Point::new(x, y));
        assert_eq!(
            RoutePins::new(&grid, s, t)
                .unwrap()
                .route(&[above, below], live),
            Err(Refusal::Conflict {
                price: 8,
                from: 1,
                to: 0,
                limit: 0,
                chain: chain.to_vec(),
            })
        );
    }

    #[test]
    fn an_interior_gap_preserves_which_pin_causes_the_conflict() {
        let grid =
            Grid::try_from_rows([".......", ".#..#..", ".#.#...", ".#.2.#.", "......."]).unwrap();
        let s = Point::new(6, 4);
        let top = display(s, "UUUULLLLLL", 10);
        let bottom = display(s, "LLLLLLUUUU", 10);
        let posts = [(1, 2), (1, 1), (4, 1)].map(|(x, y)| RoutePost {
            key: x as u64 * 10 + y as u64,
            generation: 1,
            cell: Point::new(x, y),
        });
        let pins = [(0, &top), (1, &bottom), (2, &top)]
            .map(|(i, path)| RoutePin::pick(&grid, posts[i], path).unwrap());
        let live = |k| posts.iter().copied().find(|p| p.key == k);
        // Pins 0 and 2 both rule out pin 1. The first tight chain starts at 0.
        assert_eq!(
            RoutePins::new(&grid, s, top.goal())
                .unwrap()
                .query(&pins, live),
            Err(RoutePinError::Conflict {
                price: 10,
                from: 0,
                to: 1,
            })
        );
    }

    #[test]
    fn no_silent_rebinding_or_bad_picks() {
        let mut grid = Grid::try_from_rows(["...", ".#.", "..."]).unwrap();
        let s = Point::new(0, 1);
        let t = Point::new(2, 1);
        let post = RoutePost {
            key: 2,
            generation: 4,
            cell: Point::new(1, 1),
        };
        let pin = RoutePin::pick(&grid, post, &display(s, "URRD", 4)).unwrap();
        for path in [
            display(s, "URRD", 5),
            display(s, "UDDRRU", 6),
            display(s, "URRDDLLU", 8),
            display(s, "RR", 2),
            Path::from_steps(vec![s, s, t]).unwrap(),
        ] {
            assert!(RoutePin::pick(&grid, post, &path).is_none());
        }
        let routes = RoutePins::new(&grid, s, t).unwrap();
        for absent in [
            None,
            Some(RoutePost {
                cell: Point::new(1, 0),
                ..post
            }),
            Some(RoutePost { key: 3, ..post }),
        ] {
            assert_eq!(routes.route(&[pin], |_| absent), Err(Refusal::Lost(0)));
        }
        assert_eq!(
            RoutePins::new(&grid, t, s)
                .unwrap()
                .route(&[pin], |_| Some(post)),
            Err(Refusal::DifferentTrip(0))
        );
        assert!(matches!(
            RoutePins::new(&grid, post.cell, post.cell),
            Err(GridSearchError::InvalidStart { .. })
        ));
        assert!(matches!(
            RoutePins::new(&grid, s, post.cell),
            Err(GridSearchError::InvalidGoal { .. })
        ));
        for y in [0, 2] {
            grid.set_cell(Point::new(1, y), Cell::Blocked).unwrap();
        }
        let cut = RoutePins::new(&grid, s, t).unwrap();
        assert_eq!(cut.route(&[pin], |_| Some(post)), Err(Refusal::NoRoute));
        let replacement = RoutePost {
            generation: 5,
            ..post
        };
        assert_eq!(
            cut.route(&[pin], |_| Some(replacement)),
            Err(Refusal::Lost(0))
        );
        grid.set_cell(post.cell, Cell::Open).unwrap();
        assert_eq!(
            RoutePins::new(&grid, s, t)
                .unwrap()
                .route(&[pin], |_| Some(post)),
            Err(Refusal::Lost(0))
        );
    }

    #[test]
    fn stage_reuse_preserves_ties_without_reopening_old_offers() {
        let last = u32::MAX & !(STAGE - 1);
        let mut window = Window {
            low: Point::new(0, 0),
            high: Point::new(4, 1),
            marks: vec![STAGE, (2 * STAGE) | 5, last | 10, 0],
        };
        assert_eq!(window.next_stage(last - STAGE), last);
        assert_eq!(window.next_stage(last), 2 * STAGE);
        assert_eq!(window.marks, [STAGE, STAGE | 5, STAGE | 10, 0]);
    }

    #[test]
    fn price_boundary_is_not_disconnection() {
        let s = Point::new(0, 0);
        let m = Point::new(1, 0);
        let t = Point::new(2, 0);
        let mut grid = Grid::builder(3, 1)
            .costs([(s, usize::MAX), (m, usize::MAX)])
            .build()
            .unwrap();
        let query = |g: &Grid, goal| RoutePins::new(g, s, goal).unwrap().route(&[], |_| None);
        assert_eq!(query(&grid, s), Ok(display(s, "", 0)));
        assert_eq!(query(&grid, m), Ok(display(s, "R", usize::MAX)));
        assert_eq!(query(&grid, t), Err(Refusal::PriceOverflow));
        grid.set_cell(m, Cell::Blocked).unwrap();
        assert_eq!(query(&grid, t), Err(Refusal::NoRoute));
    }
}
