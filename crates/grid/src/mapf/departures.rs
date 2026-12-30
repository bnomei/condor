//! One fixed trip, all spawn ticks. A route through safe intervals has an
//! arrival function `max(floor, spawn + moves)` on a feasible prefix. Propagate
//! these functions backwards, not one timed search per spawn. No starter ties.

use super::{Grid, MapfAgentPath, MapfStarterPlanner, Point, manhattan_distance};

// Bound the dense board, movement runs and retained suffixes separately. The
// probe limit also covers dominance and extraction on fragmented calendars.
const MAX_RECORDS: usize = 1 << 18;
const MAX_PROBES: usize = 1 << 23;

// Cells, ticks through H, moves and record numbers all fit a u32.
const NONE: u32 = u32::MAX;

/// A refused request, distinct from a proven miss or an empty snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DepartureError {
    /// Unusable endpoints, malformed paths or conflicting fixed traffic.
    #[error("invalid departure endpoints or fixed traffic")]
    Invalid,
    /// The horizon exceeds the ceiling, or a fixed path or query extends past it.
    #[error("departure horizon exceeded")]
    Horizon,
    /// A size or search limit was exceeded. Feasibility is unknown.
    #[error("departure preparation exceeded its work budget")]
    Budget,
    /// Storage for preparation or for the selected path was refused.
    #[error("could not allocate departure storage")]
    Allocation,
}

fn buffer<T>(capacity: usize) -> Result<Vec<T>, DepartureError> {
    let mut v = Vec::new();
    v.try_reserve_exact(capacity)
        .map_err(|_| DepartureError::Allocation)?;
    Ok(v)
}

#[derive(Clone, Copy)]
struct Trip<'a> {
    grid: &'a Grid,
    fixed: &'a [MapfAgentPath],
    start: Point,
    goal: Point,
    horizon: usize,
}

/// One maximal stay of a fixed courier, in path order. It ends when the next
/// one begins, or holds through H when that starts another path at zero.
struct Run {
    cell: u32,
    begin: u32,
}

/// A free window. The calendar first files each cell's busy runs in the same
/// slots, with `incoming` the cell a run came from and `longest` where it goes.
#[derive(Clone, Copy)]
struct Free {
    open: u32,
    end: u32,
    // The fixed courier entering this cell at end+1 came from here.
    incoming: u32,
    // Head of its chain of routes, see `Profile`, and their number.
    longest: u32,
    count: u32,
    // Routes in this and all earlier windows of the cell, see `Row::summed`.
    upto: u32,
}

/// The windows of a cell are free[first..next row's first], in time order. A
/// cell that no courier enters has none stored: it is open for the whole shift.
#[derive(Clone, Copy, Default)]
struct Row {
    first: u32,
    // Leading windows whose `upto` is still current, or `count` of that shift.
    summed: u32,
    // Where the last suffix started, usually close to the next one. For a
    // whole shift instead its `longest`.
    seen: u32,
}

/// Enter `cell` no earlier than `open`, then follow the route `next`. The goal
/// itself is route zero.
#[derive(Clone, Copy)]
struct Route {
    cell: u32,
    open: u32,
    next: u32,
}

/// Search data for the route with the same number. Each window chains its
/// undominated entries from latest expiry down, keeping all entries at start.
#[derive(Clone, Copy)]
struct Profile {
    latest: u32,
    floor: u32,
    // Queued routes store the prior cover here. Only start routes need
    // their distance for extraction; FIFO expansion supplies it then.
    moves: u32,
    then: u32,
}

impl Profile {
    fn arrival(&self, tick: u32) -> u32 {
        self.floor.max(tick + self.moves)
    }
}

/// Appends a route to its window, unless one that expires no sooner already has
/// no higher floor. FIFO by number of moves: every existing route uses at most
/// this many, so that one dominates on the whole prefix and any extension.
#[inline(always)]
fn offer(
    routes: &mut Vec<Route>,
    profiles: &mut Vec<Profile>,
    longest: &mut u32,
    route: Route,
    mut new: Profile,
    start: usize,
) -> Result<bool, DepartureError> {
    let mut above = NONE;
    new.then = *longest;
    while let Some(old) = profiles.get(new.then as usize)
        && old.latest >= new.latest
    {
        if old.floor <= new.floor {
            return Ok(false);
        }
        above = new.then;
        new.then = old.then;
    }
    insert(routes, profiles, longest, route, new, start, above)?;
    Ok(true)
}

// Keep the common rejection path inline without duplicating insertion at
// both the whole-shift and timed-window call sites.
#[inline(never)]
fn insert(
    routes: &mut Vec<Route>,
    profiles: &mut Vec<Profile>,
    longest: &mut u32,
    route: Route,
    mut new: Profile,
    start: usize,
    above: u32,
) -> Result<(), DepartureError> {
    // The older route with no higher floor and latest expiry will cover
    // every neighbor window closing before that expiry. Capture it now,
    // before later insertions change this chain. Only start windows need
    // every rival. Elsewhere this offer also subsumes all shorter-lived,
    // higher-floor entries for future comparisons, not for work charges.
    let mut i = new.then;
    while let Some(old) = profiles.get(i as usize) {
        if old.floor <= new.floor {
            new.moves = old.latest;
            if old.floor == new.floor {
                i = old.then;
            }
            break;
        }
        i = old.then;
    }
    if route.cell as usize != start {
        new.then = i;
    }
    if routes.len() == MAX_RECORDS {
        return Err(DepartureError::Budget);
    }
    profiles
        .try_reserve(1)
        .map_err(|_| DepartureError::Allocation)?;
    routes
        .try_reserve(1)
        .map_err(|_| DepartureError::Allocation)?;
    let number = routes.len() as u32;
    match profiles.get_mut(above as usize) {
        Some(old) => old.then = number,
        None => *longest = number,
    }
    profiles.push(new);
    routes.push(route);
    Ok(())
}

struct Band {
    first: u32,
    last: u32,
    floor: u32,
    moves: u32,
    route: u32,
}

enum Playback {
    Walk(Box<[[u32; 2]]>),
    Timed {
        width: std::num::NonZeroUsize,
        routes: Box<[Route]>,
    },
}

impl Playback {
    #[inline(never)]
    fn compact_walk(band: &Band, routes: &[Route], width: u32) -> Result<Self, DepartureError> {
        let mut walk = buffer(band.moves as usize + 1)?;
        let mut next = band.route;
        loop {
            let route = routes[next as usize];
            walk.push([route.cell % width, route.cell / width]);
            if next == 0 {
                return Ok(Self::Walk(walk.into_boxed_slice()));
            }
            next = route.next;
        }
    }
}

/// For each spawn `t` in `first..=last`, earliest arrival is `max(floor, t + moves)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepartureRange {
    /// First feasible spawn in this range, inclusive.
    pub first: usize,
    /// Last feasible spawn in this range, inclusive.
    pub last: usize,
    /// Absolute arrival lower bound imposed by the route's opening times.
    pub floor: usize,
    /// Cardinal steps on the selected route, excluding waits.
    pub moves: usize,
}

/// All feasible spawn times for one trip around fixed traffic.
///
/// The courier is absent until spawn. At first arrival it must park through
/// the inclusive horizon. An earlier spawn can arrive later than a later one.
/// This owned snapshot never tracks edits. Rebuild after changing the grid,
/// traffic, trip or horizon: even unchanged arrivals can hide an illegal path.
pub struct DepartureWindows {
    horizon: u32,
    stride: Option<std::num::NonZeroU32>,
    playback: Playback,
    bands: Vec<Band>,
}

impl std::fmt::Debug for DepartureWindows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DepartureWindows")
            .field("horizon", &self.horizon)
            .field("ranges", &self.bands.len())
            .finish_non_exhaustive()
    }
}

#[inline(always)]
fn stay_end(points: &[Point], begin: usize) -> usize {
    let p = points[begin];
    let mut after = begin + 1;
    while after < points.len() && points[after] == p {
        after += 1;
        if after - begin == 8 {
            // Long holds make a quiet calendar: eight ticks a branch.
            after += 8 * points[after..]
                .as_chunks::<8>()
                .0
                .iter()
                .take_while(|hold| hold.iter().fold(0, |d, q| d | (q.x ^ p.x) | (q.y ^ p.y)) == 0)
                .count();
        }
    }
    after
}

impl Trip<'_> {
    fn destination(self, points: &[Point], ticks: &mut usize) -> Result<Point, DepartureError> {
        let Some(&dest) = points.last() else {
            return Err(DepartureError::Invalid);
        };
        if points.len() > self.horizon + 1 {
            return Err(DepartureError::Horizon);
        }
        *ticks += points.len();
        if *ticks > MAX_PROBES {
            return Err(DepartureError::Budget);
        }
        if !self.grid.is_walkable(points[0]) {
            return Err(DepartureError::Invalid);
        }
        Ok(dest)
    }

    /// Fixed positions begin at zero, end at their own absorbing destination
    /// by H and implicitly hold it. Identity strings have no physical role.
    /// `None` is a validated fleet with no free goal suffix.
    fn calendar(
        self,
        rows: &mut [Row],
        single: Option<&[Point]>,
    ) -> Result<Option<Vec<Free>>, DepartureError> {
        let count = self.grid.cell_count();
        let mut runs = Vec::new();
        let mut holds = Vec::new();
        let mut stays = 0;
        let mut ticks = 0;
        for path in self.fixed {
            let points = &path.positions;
            let dest = self.destination(points, &mut ticks)?;
            let mut begin = 0;
            while begin < points.len() {
                let p = points[begin];
                let cell = self.grid.index_of(p).unwrap();
                let after = stay_end(points, begin);
                if let Some(&q) = points.get(after)
                    && (p == dest || !self.grid.is_walkable(q) || manhattan_distance(p, q) != 1)
                {
                    return Err(DepartureError::Invalid);
                }
                if stays == MAX_RECORDS {
                    return Err(DepartureError::Budget);
                }
                stays += 1;
                rows[cell].first += 1;
                if single.is_none() {
                    runs.try_reserve(1)
                        .map_err(|_| DepartureError::Allocation)?;
                    runs.push(Run {
                        cell: cell as u32,
                        begin: begin as u32,
                    });
                } else if after - begin >= 8 && (begin != 0 || after != points.len()) {
                    // Skip the vector-scanned holds on the return pass. At
                    // most one pair per stay, in place of the usual Run.
                    holds
                        .try_reserve(1)
                        .map_err(|_| DepartureError::Allocation)?;
                    holds.push((begin as u32, after as u32));
                }
                begin = after;
            }
        }
        let horizon = self.horizon as u32;
        let blank = Free {
            open: 0,
            end: horizon,
            incoming: NONE,
            longest: NONE,
            count: 0,
            upto: 0,
        };
        if let Some(points) = single {
            // A parked cell must have just one visit. No swap is possible.
            // Each move closes a free interval at its destination and opens
            // one at the source. Only the moving van's initial and final cells
            // lack a leading or trailing interval respectively.
            let initial = self.grid.index_of(points[0]).unwrap();
            let parked = self.grid.index_of(*points.last().unwrap()).unwrap();
            let goal = self.grid.index_of(self.goal).unwrap();
            let blocked = self
                .fixed
                .iter()
                .map(|path| &path.positions)
                .filter(|p| p.first() == p.last())
                .map(|p| self.grid.index_of(p[0]).unwrap());
            for cell in blocked.clone() {
                if rows[cell].first != 1 {
                    return Err(DepartureError::Invalid);
                }
                rows[cell].summed = 1;
            }
            if parked == goal || rows[goal].summed != 0 {
                return Ok(None);
            }
            let mut total = 0;
            for (cell, row) in rows.iter_mut().enumerate() {
                let visits = row.first;
                row.first = total;
                row.seen = if visits == 0 {
                    NONE
                } else {
                    let arrivals = visits - u32::from(cell == initial) - row.summed;
                    row.summed = 0;
                    total += arrivals + u32::from(cell != parked);
                    arrivals
                };
            }
            let mut free = buffer(total as usize)?;
            free.resize(total as usize, blank);
            for cell in blocked {
                let w = &mut free[rows[cell].first as usize];
                w.open = NONE;
                w.end = NONE - 1;
            }
            let mut to = parked;
            let mut i = points.len();
            let mut skip = holds.pop().unwrap_or_default();
            loop {
                if i == skip.1 as usize {
                    i = skip.0 as usize;
                    skip = holds.pop().unwrap_or_default();
                } else {
                    i -= 1;
                }
                if i == 0 {
                    break;
                }
                let from = self.grid.index_of(points[i - 1]).unwrap();
                if from == to {
                    continue;
                }
                let source = rows[from];
                free[(source.first + source.seen) as usize].open = i as u32;
                let dest = &mut rows[to];
                dest.seen -= 1;
                let gap = &mut free[(dest.first + dest.seen) as usize];
                gap.end = i as u32 - 1;
                gap.incoming = from as u32;
                to = from;
            }
            return Ok(Some(free));
        }
        // One slot per run and one for the final free suffix of a used cell.
        let mut total = 0;
        for row in rows.iter_mut() {
            let slots = row.first + u32::from(row.first > 0);
            row.first = total;
            row.summed = total;
            total += slots;
        }
        let mut free = buffer(total as usize)?;
        free.resize(total as usize, blank);
        let mut from = NONE;
        for (i, run) in runs.iter().enumerate() {
            let (end, to) = match runs.get(i + 1) {
                Some(next) if next.begin > 0 => (next.begin - 1, next.cell),
                _ => (horizon, NONE),
            };
            let slot = &mut rows[run.cell as usize].summed;
            free[*slot as usize] = Free {
                open: run.begin,
                end,
                incoming: from,
                longest: to,
                ..blank
            };
            *slot += 1;
            from = if to == NONE { NONE } else { run.cell };
        }
        drop(runs);
        // Turn runs into the windows between them. A cell never has more
        // windows than slots, so writing cannot overtake reading.
        let mut read = 0;
        let mut write = 0;
        for cell in 0..count {
            let next = rows[cell + 1].first as usize;
            rows[cell] = Row {
                first: write as u32,
                summed: 0,
                seen: if read == next { NONE } else { 0 },
            };
            if read == next {
                continue;
            }
            let tail = next - 1;
            let busy = &mut free[read..tail];
            if !busy.is_sorted_by_key(|r| r.open) {
                busy.sort_unstable_by_key(|r| r.open);
            }
            let mut open = 0;
            let mut to = cell as u32; // no run comes from its own cell
            for i in read..tail {
                let run = free[i];
                // Overlapping fixed paths, or two that swap: one leaves for
                // the cell from which the other arrives on the same tick.
                if run.open < open || (run.open == open && run.incoming == to) {
                    return Err(DepartureError::Invalid);
                }
                if open < run.open {
                    free[write] = Free {
                        open,
                        end: run.open - 1,
                        incoming: run.incoming,
                        ..blank
                    };
                    write += 1;
                }
                open = run.end + 1;
                to = run.longest;
            }
            if open <= horizon {
                free[write] = Free {
                    open,
                    end: horizon,
                    ..blank
                };
                write += 1;
            } else if rows[cell].first as usize == write {
                // Never free, and no suffix opens this late.
                free[write] = Free {
                    open: NONE,
                    end: NONE - 1,
                    ..blank
                };
                write += 1;
            }
            read = next;
        }
        rows[count].first = write as u32;
        free.truncate(write);
        Ok(Some(free))
    }

    // With no changes of occupancy, the first reverse FIFO visit at distance d
    // has floor d and expiry H-d. It dominates every later offer, ties included.
    fn stationary(
        self,
        start: usize,
        goal: usize,
        book: &mut DepartureWindows,
    ) -> Result<(), DepartureError> {
        // One route per cell, at most four neighbors charged twice, one band.
        const { assert!(8 * MAX_RECORDS + 2 <= MAX_PROBES) };
        let (a, b) = (self.start, self.goal);
        let mut moves = manhattan_distance(a, b);
        let count = self.grid.cell_count();
        let mut parent = Vec::new();
        if !self.fixed.is_empty() {
            parent = buffer(count)?;
            parent.resize(count, NONE);
        }
        let mut ticks = 0;
        let mut conflict = false;
        for path in self.fixed {
            let point = self.destination(&path.positions, &mut ticks)?;
            if stay_end(&path.positions, 0) != path.positions.len() {
                return Err(DepartureError::Invalid);
            }
            let cell = self.grid.index_of(point).unwrap();
            conflict |= parent[cell] != NONE;
            parent[cell] = cell as u32;
        }
        // As in the calendar, a later path error precedes a fleet conflict.
        if conflict {
            return Err(DepartureError::Invalid);
        }
        if moves > self.horizon
            || (!parent.is_empty() && (parent[start] != NONE || parent[goal] != NONE))
        {
            return Ok(());
        }
        // Reverse FIFO prefers horizontal steps. Removing cells off its first
        // shortest walk cannot introduce an earlier winner.
        let clear = |p| {
            self.grid.is_walkable(p)
                && (parent.is_empty() || parent[self.grid.index_of(p).unwrap()] == NONE)
        };
        let mut walk;
        if (parent.is_empty() && self.grid.is_all_open())
            || ((a.y.min(b.y)..=a.y.max(b.y)).all(|y| clear(Point::new(a.x, y)))
                && (a.x.min(b.x)..=a.x.max(b.x)).all(|x| clear(Point::new(x, b.y))))
        {
            walk = buffer(moves + 1)?;
            walk.extend((0..a.y.abs_diff(b.y)).map(|i| {
                let y = if a.y < b.y { a.y + i } else { a.y - i };
                [a.x as u32, y as u32]
            }));
            walk.extend((0..=a.x.abs_diff(b.x)).map(|i| {
                let x = if a.x < b.x { a.x + i } else { a.x - i };
                [x as u32, b.y as u32]
            }));
        } else {
            if parent.is_empty() {
                parent = buffer(count)?;
                parent.resize(count, NONE);
            }
            let mut queue = buffer(count)?;
            queue.push(goal as u32);
            parent[goal] = goal as u32;
            let mut first = 0;
            moves = 0;
            while parent[start] == NONE {
                let end = queue.len();
                if first == end || moves == self.horizon {
                    return Ok(());
                }
                moves += 1;
                for i in first..end {
                    let cell = queue[i];
                    let point = self.grid.point_from_index(cell as usize);
                    self.grid.for_each_neighbor4(point, |_, neighbor| {
                        if parent[neighbor] == NONE {
                            parent[neighbor] = cell;
                            queue.push(neighbor as u32);
                        }
                    });
                    if parent[start] != NONE {
                        break;
                    }
                }
                first = end;
            }
            drop(queue);
            walk = buffer(moves + 1)?;
            let mut cell = start;
            loop {
                let p = self.grid.point_from_index(cell);
                walk.push([p.x as u32, p.y as u32]);
                if cell == goal {
                    break;
                }
                cell = parent[cell] as usize;
            }
        }
        drop(parent);
        book.playback = Playback::Walk(walk.into_boxed_slice());
        book.bands = buffer(1)?;
        book.bands.push(Band {
            first: 0,
            last: (self.horizon - moves) as u32,
            floor: moves as u32,
            moves: moves as u32,
            route: 0,
        });
        Ok(())
    }

    fn prepare(self) -> Result<DepartureWindows, DepartureError> {
        if self.horizon > MapfStarterPlanner::MAX_TIMESTEPS {
            return Err(DepartureError::Horizon);
        }
        if self.grid.cell_count() > MAX_RECORDS || self.fixed.len() > MAX_RECORDS {
            return Err(DepartureError::Budget);
        }
        if !self.grid.is_walkable(self.start) || !self.grid.is_walkable(self.goal) {
            return Err(DepartureError::Invalid);
        }
        let goal = self.grid.index_of(self.goal).unwrap();
        let start = self.grid.index_of(self.start).unwrap();
        let mut result = DepartureWindows {
            horizon: self.horizon as u32,
            stride: None,
            playback: Playback::Walk(Box::default()),
            bands: Vec::new(),
        };
        // In a valid absorbing track, equal endpoints imply no movement.
        // Both paths below still check every position in input order.
        let mut moving = self
            .fixed
            .iter()
            .map(|path| path.positions.as_slice())
            .filter(|p| p.len() > 1 && p.first() != p.last());
        let Some(first) = moving.next() else {
            self.stationary(start, goal, &mut result)?;
            return Ok(result);
        };
        let single = moving.next().is_none().then_some(first);
        let mut rows = buffer(self.grid.cell_count() + 1)?;
        rows.resize(self.grid.cell_count() + 1, Row::default());
        let Some(mut free) = self.calendar(&mut rows, single)? else {
            return Ok(result);
        };
        let span =
            |rows: &[Row], cell: usize| rows[cell].first as usize..rows[cell + 1].first as usize;
        let horizon = self.horizon as u32;
        // The only legal first visit to the goal is in its final free suffix.
        let open = match free[span(&rows, goal)].last_mut() {
            Some(tail) if tail.end == horizon => {
                (tail.longest, tail.count) = (0, 1);
                tail.open
            }
            Some(_) => return Ok(result),
            None => {
                (rows[goal].seen, rows[goal].summed) = (0, 1);
                0
            }
        };
        let mut routes = buffer(free.len().max(16))?;
        routes.push(Route {
            cell: goal as u32,
            open,
            next: 0,
        });
        let mut profiles = buffer(routes.capacity())?;
        profiles.push(Profile {
            latest: horizon,
            floor: open,
            moves: 0,
            then: NONE,
        });
        // Charged as if every visited window compared all of its routes.
        let mut probes = 0;
        let (mut at, mut near, mut degree) = (NONE, [0; 4], 0);
        let mut next = 0;
        let (mut layer_end, mut moves) = (1, 1);
        while next < routes.len() && start != goal {
            if next == layer_end {
                layer_end = routes.len();
                moves += 1;
            }
            let suffix = routes[next];
            let Profile {
                latest: expiry,
                floor,
                moves: cover,
                ..
            } = profiles[next];
            if suffix.cell as usize == start {
                profiles[next].moves = moves - 1;
            }
            let parent = routes[suffix.next as usize];
            // Routes of one cell often follow each other.
            if suffix.cell != at {
                at = suffix.cell;
                degree = 0;
                let point = self.grid.point_from_index(at as usize);
                self.grid.for_each_neighbor4(point, |_, cell| {
                    if cell != goal {
                        near[degree] = cell;
                        degree += 1;
                    }
                });
            }
            for &cell in &near[..degree] {
                let row = &mut free[span(&rows, cell)];
                let Row { summed, seen, .. } = &mut rows[cell];
                if row.is_empty() {
                    if expiry == 0 {
                        continue;
                    }
                    probes += 1 + *summed as usize;
                    if probes > MAX_PROBES {
                        return Err(DepartureError::Budget);
                    }
                    // Stepping back into the window just left cannot help.
                    if cell as u32 != parent.cell {
                        let route = Route {
                            cell: cell as u32,
                            open: 0,
                            next: next as u32,
                        };
                        let new = Profile {
                            latest: expiry - 1,
                            floor: floor.max(moves),
                            moves: 0,
                            then: NONE,
                        };
                        *summed +=
                            u32::from(offer(&mut routes, &mut profiles, seen, route, new, start)?);
                    }
                    continue;
                }
                let early = |w: &Free| w.end + 1 < suffix.open;
                let mut first = 0;
                if row.first().is_some_and(early) {
                    first = *seen as usize;
                    if first > 0 && !early(&row[first - 1]) {
                        first = row[..first - 1].partition_point(early);
                    } else if row.get(first).is_some_and(early) {
                        first += 1;
                        if row.get(first).is_some_and(early) {
                            first += row[first..].partition_point(early);
                        }
                    }
                    *seen = first as u32;
                }
                if row.get(first).is_some_and(|w| w.end < cover) {
                    let mut skip = *summed as usize;
                    let mut sum = if skip == 0 { 0 } else { row[skip - 1].upto };
                    if skip > 0 && row[skip - 1].end >= cover {
                        skip = row[..skip].partition_point(|w| w.end < cover);
                    }
                    while let Some(w) = row.get_mut(skip)
                        && w.end < cover
                    {
                        sum += w.count;
                        w.upto = sum;
                        skip += 1;
                        *summed = skip as u32;
                    }
                    let before = if first == 0 { 0 } else { row[first - 1].upto };
                    probes += skip - first + (row[skip - 1].upto - before) as usize;
                    if probes > MAX_PROBES {
                        return Err(DepartureError::Budget);
                    }
                    first = skip;
                }
                while let Some(w) = row.get_mut(first)
                    && w.open < expiry
                {
                    first += 1;
                    probes += 1 + w.count as usize;
                    if probes > MAX_PROBES {
                        return Err(DepartureError::Budget);
                    }
                    // A reverse move occupies the destination at departure
                    // and the source at arrival. Thus it can only straddle
                    // abutting windows, on their sole connecting transition.
                    if w.end + 1 == suffix.open && w.incoming == suffix.cell {
                        continue;
                    }
                    // Stepping back into the window just left cannot help.
                    if w.open == parent.open && cell as u32 == parent.cell {
                        continue;
                    }
                    let route = Route {
                        cell: cell as u32,
                        open: w.open,
                        next: next as u32,
                    };
                    let new = Profile {
                        latest: w.end.min(expiry - 1),
                        floor: floor.max(w.open + moves),
                        moves: 0,
                        then: NONE,
                    };
                    if offer(
                        &mut routes,
                        &mut profiles,
                        &mut w.longest,
                        route,
                        new,
                        start,
                    )? {
                        w.count += 1;
                        *summed = (*summed).min(first as u32 - 1);
                    }
                }
            }
            next += 1;
        }
        // Work backwards through each feasible prefix. At `last` pick one
        // winner, then find the latest earlier tick where any rival beats it.
        // No enumeration of ticks, even when every spawn arrives differently.
        let mut rivals = Vec::<u32>::new();
        let shift = [Free {
            open: 0,
            end: horizon,
            incoming: NONE,
            longest: rows[start].seen,
            count: rows[start].summed,
            upto: 0,
        }];
        let windows = match &free[span(&rows, start)] {
            [] => &shift,
            row => row,
        };
        for w in windows.iter().rev() {
            let mut later = w.longest;
            let Some(&Profile {
                latest: mut last, ..
            }) = profiles.get(later as usize)
            else {
                continue;
            };
            rivals.clear();
            loop {
                probes += 2 * w.count as usize;
                if probes > MAX_PROBES {
                    return Err(DepartureError::Budget);
                }
                let route = if w.count == 1 {
                    // The sole route wins the entire feasible prefix.
                    later = NONE;
                    w.longest
                } else {
                    // Routes feasible at `last`. An older one never has more
                    // moves and wins ties, so with no higher floor it always
                    // replaces a newer one, both as winner and as rival.
                    while let Some(&Profile {
                        latest,
                        floor,
                        then,
                        ..
                    }) = profiles.get(later as usize)
                        && latest >= last
                    {
                        let i = later;
                        later = then;
                        if rivals
                            .iter()
                            .any(|&j| j < i && profiles[j as usize].floor <= floor)
                        {
                            continue;
                        }
                        rivals.retain(|&j| j < i || profiles[j as usize].floor < floor);
                        rivals
                            .try_reserve(1)
                            .map_err(|_| DepartureError::Allocation)?;
                        rivals.push(i);
                    }
                    *rivals
                        .iter()
                        .min_by_key(|&&i| (profiles[i as usize].arrival(last), i))
                        .unwrap()
                };
                let best = profiles[route as usize];
                let mut first = w.open;
                // To beat max(f,t+d), beat f OR beat t+d. The latter can only
                // be true at an earlier tick if true at the last shared one.
                for &i in &rivals {
                    let rival = profiles[i as usize];
                    if rival.floor < best.floor {
                        first = first.max(best.floor.saturating_sub(rival.moves));
                    }
                }
                let mut i = later;
                while let Some(rival) = profiles.get(i as usize)
                    && rival.latest >= first
                {
                    let x = rival.latest;
                    i = rival.then;
                    if rival.arrival(x) < best.arrival(x) {
                        first = x + 1;
                    } else if rival.floor < best.floor {
                        first = first.max(best.floor.saturating_sub(rival.moves));
                    }
                }
                result
                    .bands
                    .try_reserve(1)
                    .map_err(|_| DepartureError::Allocation)?;
                result.bands.push(Band {
                    first,
                    last,
                    floor: best.floor,
                    moves: best.moves,
                    route,
                });
                if first == w.open {
                    break;
                }
                last = first - 1;
            }
        }
        if result.bands.is_empty() {
            return Ok(result);
        }
        result.bands.reverse();
        if let [a, b, _, ..] = result.bands.as_slice() {
            let step = b.first - a.first;
            if result
                .bands
                .windows(2)
                .all(|w| w[1].first - w[0].first == step)
            {
                result.stride = std::num::NonZeroU32::new(step);
            }
        }
        // A fragmented calendar can reserve far more slots than we use.
        // Release scratch before compacting, without an infallible reallocation.
        drop((rows, free, profiles, rivals));
        if routes.capacity() > routes.len() {
            // If the first spawn never waits, neither can a later one on
            // this route. Cache just its walk in place of the compact copy.
            if let [band] = result.bands.as_slice()
                && band.floor <= band.first + band.moves
            {
                result.playback = Playback::compact_walk(band, &routes, self.grid.width() as u32)?;
                return Ok(result);
            }
            let mut compact = buffer(routes.len())?;
            compact.extend_from_slice(&routes);
            routes = compact;
        }
        result.playback = Playback::Timed {
            width: std::num::NonZeroUsize::new(self.grid.width()).unwrap(),
            routes: routes.into_boxed_slice(),
        };
        Ok(result)
    }
}

impl DepartureWindows {
    /// Prepare one `start` to `goal` trip without rerouting any fixed agent.
    /// Each nonempty fixed track begins at tick zero and holds its final cell
    /// from first arrival through `horizon`. Only positions matter, not IDs.
    /// A cardinal move or wait costs one tick regardless of toll. Sharing a
    /// cell or swapping across an edge is forbidden; following is legal.
    ///
    /// # Errors
    ///
    /// Checks the inclusive horizon against [`MapfStarterPlanner::MAX_TIMESTEPS`]
    /// (no clamping), then grid and fleet sizes, then walkable endpoints.
    /// Checks each track in order for emptiness, length (at most `horizon + 1`),
    /// total position budget and legal movement before checking conflicts.
    /// See [`DepartureError`] for refusals. Limits are 262,144 each for cells
    /// including walls, tracks, maximal fixed stays and retained route records,
    /// and 8,388,608 each for explicit positions and search work units.
    /// A refusal returns no partial results. An impossible trip succeeds with
    /// empty [`Self::ranges`].
    pub fn prepare(
        grid: &Grid,
        fixed: &[MapfAgentPath],
        start: Point,
        goal: Point,
        horizon: usize,
    ) -> Result<Self, DepartureError> {
        Trip {
            grid,
            fixed,
            start,
            goal,
            horizon,
        }
        .prepare()
    }

    /// Sorted disjoint inclusive spawn ranges. Gaps within the horizon are
    /// proven misses. Adjacent ranges may use different routes. No allocation.
    pub fn ranges(&self) -> impl ExactSizeIterator<Item = DepartureRange> + '_ {
        self.bands.iter().map(|b| DepartureRange {
            first: b.first as usize,
            last: b.last as usize,
            floor: b.floor as usize,
            moves: b.moves as usize,
        })
    }

    /// The route to take at this spawn and when it arrives.
    #[inline(always)]
    fn quote(&self, spawn: usize) -> Result<Option<(u32, usize)>, DepartureError> {
        if spawn > self.horizon as usize {
            return Err(DepartureError::Horizon);
        }
        let b = match self.bands.as_slice() {
            [] => return Ok(None),
            [a] => a,
            [a, b] => {
                if spawn <= a.last as usize {
                    a
                } else {
                    b
                }
            }
            [a, ..] => match self.stride {
                Some(step) => {
                    // The last band can extend past a full period.
                    let offset = (spawn as u32).saturating_sub(a.first);
                    &self.bands[((offset / step) as usize).min(self.bands.len() - 1)]
                }
                None => {
                    let i = self.bands.partition_point(|b| (b.last as usize) < spawn);
                    let Some(b) = self.bands.get(i) else {
                        return Ok(None);
                    };
                    b
                }
            },
        };
        Ok((b.first as usize <= spawn && spawn <= b.last as usize)
            .then_some((b.route, (spawn + b.moves as usize).max(b.floor as usize))))
    }

    /// Earliest absolute arrival tick or `Ok(None)` if this spawn is impossible.
    /// No allocation. Returns [`DepartureError::Horizon`] beyond the horizon.
    pub fn arrival(&self, spawn: usize) -> Result<Option<usize>, DepartureError> {
        Ok(self.quote(spawn)?.map(|(_, arrival)| arrival))
    }

    /// One earliest path, with no tie guarantee. Positions start at spawn,
    /// include waits through first arrival and hold the last point implicitly
    /// through the horizon. A miss returns `Ok(None)` without allocating.
    /// Returns [`DepartureError::Horizon`] beyond the horizon or
    /// [`DepartureError::Allocation`] if output storage is refused. Retry on
    /// the same snapshot after freeing memory.
    pub fn path(&self, spawn: usize) -> Result<Option<Vec<Point>>, DepartureError> {
        let Some((mut next, arrival)) = self.quote(spawn)? else {
            return Ok(None);
        };
        let mut path = buffer(arrival - spawn + 1)?;
        let (width, routes) = match &self.playback {
            Playback::Walk(steps) => {
                path.extend(
                    steps
                        .iter()
                        .map(|&[x, y]| Point::new(x as usize, y as usize)),
                );
                return Ok(Some(path));
            }
            Playback::Timed { width, routes } => (width.get(), routes),
        };
        let mut p = Point::new(0, 0);
        loop {
            let r = routes[next as usize];
            if r.open as usize > spawn + path.len() {
                path.resize(r.open as usize - spawn, p);
            }
            p = Point::new(r.cell as usize % width, r.cell as usize / width);
            path.push(p);
            if next == 0 {
                return Ok(Some(path));
            }
            next = r.next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(book: &DepartureWindows) -> Vec<(usize, usize, usize, usize)> {
        book.ranges()
            .map(|r| (r.first, r.last, r.floor, r.moves))
            .collect()
    }

    #[test]
    fn stationary_ties_follow_reverse_neighbor_order() {
        let grid = Grid::new(4, 3).unwrap();
        let p = |i| grid.point_from_index(i);
        let route = |fixed: &[MapfAgentPath]| {
            let book = DepartureWindows::prepare(&grid, fixed, p(11), p(0), 5).unwrap();
            assert_eq!(book.path(1), Ok(None));
            book.path(0).unwrap().unwrap()
        };
        assert_eq!(route(&[]), [11, 7, 3, 2, 1, 0].map(p));
        let parked = MapfAgentPath::new("parked", vec![p(2); 4]);
        assert_eq!(route(&[parked]), [11, 7, 6, 5, 1, 0].map(p));
    }

    #[test]
    fn a_long_hold_can_precede_a_return_and_a_conflict() {
        let grid = Grid::new(5, 1).unwrap();
        let p = |x| Point::new(x, 0);
        let mut visits = vec![p(2)];
        visits.extend([p(1); 8]);
        visits.extend([p(2), p(1), p(2), p(3)]);
        let mut fixed = [
            MapfAgentPath::new("van", visits),
            MapfAgentPath::new("parked", vec![p(4)]),
        ];
        let book = DepartureWindows::prepare(&grid, &fixed, p(0), p(1), 16).unwrap();
        assert_eq!(ranges(&book), [(0, 15, 11, 1)]);
        assert_eq!(book.path(8), Ok(Some(vec![p(0), p(0), p(0), p(1)])));

        // The van parks on our goal, but its earlier collision still matters.
        fixed[1].positions[0] = p(1);
        assert_eq!(
            DepartureWindows::prepare(&grid, &fixed, p(0), p(3), 16).unwrap_err(),
            DepartureError::Invalid
        );
    }

    #[test]
    fn dispatch_around_the_loading_bay() {
        let grid = Grid::try_from_rows(["...", ".#.", "..."]).unwrap();
        let goal = Point::new(0, 0);
        let start = Point::new(1, 0);
        let fixed = [MapfAgentPath::new(
            "van",
            vec![goal, start, Point::new(2, 0)],
        )];
        let book = DepartureWindows::prepare(&grid, &fixed, start, goal, 8).unwrap();
        assert_eq!(ranges(&book), [(0, 0, 7, 7), (2, 7, 3, 1)]);
        for (spawn, expected) in [
            (0, Some(7)),
            (1, None),
            (2, Some(3)),
            (7, Some(8)),
            (8, None),
        ] {
            assert_eq!(book.arrival(spawn), Ok(expected));
            let path = book.path(spawn).unwrap().map(|points| {
                points
                    .into_iter()
                    .map(|p| grid.index_of(p).unwrap())
                    .collect::<Vec<_>>()
            });
            assert_eq!(path.as_ref().map(|p| spawn + p.len() - 1), expected);
            if spawn == 0 {
                assert_eq!(path.unwrap(), [1, 2, 5, 8, 7, 6, 3, 0]);
            }
        }
        assert_eq!(book.arrival(9), Err(DepartureError::Horizon));
    }

    #[test]
    fn only_the_final_free_goal_suffix_allows_entry() {
        let grid = Grid::new(4, 1).unwrap();
        let p = |x| Point::new(x, 0);
        let fixed = [MapfAgentPath::new(
            "van",
            vec![p(2), p(2), p(1), p(2), p(3)],
        )];
        let book = DepartureWindows::prepare(&grid, &fixed, p(0), p(1), 5).unwrap();
        assert_eq!(book.path(0), Ok(Some(vec![p(0), p(0), p(0), p(1)])));
        assert_eq!(ranges(&book), [(0, 4, 3, 1)]);
        let parked = DepartureWindows::prepare(&grid, &fixed, p(1), p(1), 5).unwrap();
        assert_eq!(ranges(&parked), [(3, 5, 3, 0)]);
        assert_eq!(parked.path(1), Ok(None));
        assert_eq!(parked.path(5), Ok(Some(vec![p(1)])));
    }

    #[test]
    fn alternating_gate_meets_the_same_budget() {
        // A courier blocks the middle on every other tick. All work is charged
        // even where it is skipped, so the last affordable shift is fixed.
        let grid = Grid::try_from_rows(["...", "#.#", "#.#"]).unwrap();
        let bands = |horizon: usize| {
            let mut gate: Vec<_> = (0..=horizon - 2)
                .map(|t| Point::new(1, 1 - t % 2))
                .collect();
            gate.push(Point::new(1, 2));
            DepartureWindows::prepare(
                &grid,
                &[MapfAgentPath::new("gate", gate)],
                Point::new(0, 0),
                Point::new(2, 0),
                horizon,
            )
            .map(|book| book.ranges().len())
        };
        assert_eq!(bands(512), Ok(255));
        assert_eq!(bands(3096), Ok(1547));
        assert_eq!(bands(3098), Err(DepartureError::Budget));
    }
}
