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

/// The arrival function of the route with the same number, only needed while
/// searching. Those of one window are chained from the latest expiry down.
#[derive(Clone, Copy)]
struct Profile {
    latest: u32,
    floor: u32,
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
fn offer(
    routes: &mut Vec<Route>,
    profiles: &mut Vec<Profile>,
    longest: &mut u32,
    route: Route,
    mut new: Profile,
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
    Ok(true)
}

struct Band {
    first: u32,
    last: u32,
    floor: u32,
    moves: u32,
    route: u32,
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
    width: usize,
    horizon: usize,
    routes: Vec<Route>,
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

impl Trip<'_> {
    /// Fixed positions begin at zero, end at their own absorbing destination
    /// by H and implicitly hold it. Identity strings have no physical role.
    fn calendar(self) -> Result<(Vec<Row>, Vec<Free>), DepartureError> {
        let count = self.grid.cell_count();
        if self.horizon > MapfStarterPlanner::MAX_TIMESTEPS {
            return Err(DepartureError::Horizon);
        }
        if count > MAX_RECORDS || self.fixed.len() > MAX_RECORDS {
            return Err(DepartureError::Budget);
        }
        if !self.grid.is_walkable(self.start) || !self.grid.is_walkable(self.goal) {
            return Err(DepartureError::Invalid);
        }
        let mut rows = buffer(count + 1)?;
        rows.resize(count + 1, Row::default());
        let mut runs = Vec::new();
        let mut ticks = 0;
        for path in self.fixed {
            let points = &path.positions;
            let Some(&dest) = points.last() else {
                return Err(DepartureError::Invalid);
            };
            if points.len() > self.horizon + 1 {
                return Err(DepartureError::Horizon);
            }
            ticks += points.len();
            if ticks > MAX_PROBES {
                return Err(DepartureError::Budget);
            }
            if !self.grid.is_walkable(points[0]) {
                return Err(DepartureError::Invalid);
            }
            let mut begin = 0;
            while begin < points.len() {
                let p = points[begin];
                let cell = self.grid.index_of(p).unwrap();
                let mut after = begin + 1;
                while after < points.len() && points[after] == p {
                    after += 1;
                    if after - begin == 8 {
                        // Long holds make a quiet calendar: eight ticks a branch.
                        after += 8 * points[after..]
                            .as_chunks::<8>()
                            .0
                            .iter()
                            .take_while(|hold| {
                                hold.iter().fold(0, |d, q| d | (q.x ^ p.x) | (q.y ^ p.y)) == 0
                            })
                            .count();
                    }
                }
                if let Some(&q) = points.get(after)
                    && (p == dest || !self.grid.is_walkable(q) || manhattan_distance(p, q) != 1)
                {
                    return Err(DepartureError::Invalid);
                }
                if runs.len() == MAX_RECORDS {
                    return Err(DepartureError::Budget);
                }
                runs.try_reserve(1)
                    .map_err(|_| DepartureError::Allocation)?;
                rows[cell].first += 1;
                runs.push(Run {
                    cell: cell as u32,
                    begin: begin as u32,
                });
                begin = after;
            }
        }
        // One slot per run and one for the final free suffix of a used cell.
        let mut total = 0;
        for row in &mut rows {
            let slots = row.first + u32::from(row.first > 0);
            row.first = total;
            row.summed = total;
            total += slots;
        }
        let blank = Free {
            open: 0,
            end: 0,
            incoming: NONE,
            longest: NONE,
            count: 0,
            upto: 0,
        };
        let horizon = self.horizon as u32;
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
        Ok((rows, free))
    }

    fn prepare(self) -> Result<DepartureWindows, DepartureError> {
        let (mut rows, mut free) = self.calendar()?;
        let goal = self.grid.index_of(self.goal).unwrap();
        let start = self.grid.index_of(self.start).unwrap();
        let span =
            |rows: &[Row], cell: usize| rows[cell].first as usize..rows[cell + 1].first as usize;
        let mut result = DepartureWindows {
            width: self.grid.width(),
            horizon: self.horizon,
            routes: Vec::new(),
            bands: Vec::new(),
        };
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
        result.routes = buffer(free.len().max(16))?;
        let routes = &mut result.routes;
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
        while next < routes.len() && start != goal {
            let suffix = routes[next];
            let Profile {
                latest: expiry,
                floor,
                moves,
                then: mut i,
            } = profiles[next];
            let moves = moves + 1;
            let parent = routes[suffix.next as usize];
            // An older route of this window has no more moves and has already
            // been expanded. If its floor is no higher either, it left a
            // dominating route in every window closing before it expires.
            let mut cover = 0;
            while let Some(old) = profiles.get(i as usize) {
                if (i as usize) < next && old.floor <= floor {
                    cover = old.latest;
                    break;
                }
                i = old.then;
            }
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
                            moves,
                            then: NONE,
                        };
                        *summed += u32::from(offer(routes, &mut profiles, seen, route, new)?);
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
                        moves,
                        then: NONE,
                    };
                    if offer(routes, &mut profiles, &mut w.longest, route, new)? {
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
                let route = *rivals
                    .iter()
                    .min_by_key(|&&i| (profiles[i as usize].arrival(last), i))
                    .unwrap();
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
        result.bands.reverse();
        // A fragmented calendar can reserve far more slots than we use.
        // Release scratch before compacting, without an infallible reallocation.
        drop((rows, free, profiles, rivals));
        if routes.capacity() > routes.len() {
            let mut compact = buffer(routes.len())?;
            compact.extend_from_slice(routes);
            *routes = compact;
        }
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
    fn quote(&self, spawn: usize) -> Result<Option<(u32, usize)>, DepartureError> {
        if spawn > self.horizon {
            return Err(DepartureError::Horizon);
        }
        let i = self.bands.partition_point(|b| (b.last as usize) < spawn);
        Ok(self
            .bands
            .get(i)
            .filter(|b| b.first as usize <= spawn)
            .map(|b| (b.route, (spawn + b.moves as usize).max(b.floor as usize))))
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
        let mut p = Point::new(0, 0);
        loop {
            let r = self.routes[next as usize];
            if r.open as usize > spawn + path.len() {
                path.resize(r.open as usize - spawn, p);
            }
            p = Point::new(r.cell as usize % self.width, r.cell as usize / self.width);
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
