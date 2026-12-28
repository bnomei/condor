//! Anonymous parking through one packed door. Priorities and inclusive dates
//! belong to physical bays, not couriers. Cardinal hops cost one, waits zero.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;

use crate::{Grid, MapfAgent, MapfAgentPath, MapfObjective, MapfPlan, MapfProblem, Point};

#[derive(Clone, Copy, Debug)]
struct Bay {
    weight: u32,
    due: usize,
}

impl Bay {
    fn price(self, tick: usize) -> Option<u64> {
        (tick <= self.due).then_some(u64::from(self.weight) * tick as u64)
    }
}

struct Room {
    grid: Grid,
    door: usize,
    packed: Vec<bool>,
    bays: Vec<Option<Bay>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Movement {
    Minimum,
    Free,
}

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Invalid,
    Unsupported,
    Limit,
    BadWitness,
}

#[derive(Debug)]
struct Schedule {
    plan: MapfPlan,
    inside: u64,
    outside: u64,
    moves: usize,
}

struct Order {
    price: u64,
    paths: Vec<Vec<u16>>,
}

// The latest slot each packed cell may shift in, then its place in the tree.
#[derive(Clone, Copy, Default)]
struct Shift {
    limit: usize,
    width: usize,
    level: usize,
    parent: usize,
}

const NONE: u16 = u16::MAX;

// Table prices are whole numbers held in floats: minima and sums run several
// at a time on baseline x86, and infinity needs no separate test. Every sum is
// below 2^51 on an accepted board, so f64 is exact. When the weights keep it
// within 2^24, f32 is exact too and halves the table.
trait Price: Copy + PartialOrd + std::ops::Add<Output = Self> {
    const FAR: Self;
    fn new(price: u64) -> Self;
    fn whole(self) -> u64;
}

impl Price for f32 {
    const FAR: Self = f32::INFINITY;
    fn new(price: u64) -> Self {
        price as f32
    }
    fn whole(self) -> u64 {
        self as u64
    }
}

impl Price for f64 {
    const FAR: Self = f64::INFINITY;
    fn new(price: u64) -> Self {
        price as f64
    }
    fn whole(self) -> u64 {
        self as u64
    }
}

const LANES: usize = 8;
// Rounds of settling passes before the rest is settled by price.
const PASSES: usize = 3;

const CHOOSE: [[usize; 8]; 8] = {
    let mut c = [[0; 8]; 8];
    let mut n = 0;
    while n < 8 {
        c[n][0] = 1;
        let mut k = 1;
        while k <= n {
            c[n][k] = c[n - 1][k - 1] + c[n - 1][k];
            k += 1;
        }
        n += 1;
    }
    c
};

#[derive(Clone, Copy)]
struct Tile {
    at: u16,
    // Ascending, so closer neighbors come first and NONE last.
    near: [u16; 4],
}

// Proper nonempty subsets, ascending.
fn subsets(mask: usize) -> impl Iterator<Item = usize> {
    let after = move |a: usize| a.wrapping_sub(mask) & mask;
    std::iter::successors(Some(after(0)), move |a| Some(after(*a))).take_while(move |a| *a != mask)
}

// Members of a set, ascending.
fn bits(mut mask: usize) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let bit = (mask != 0).then(|| mask.trailing_zeros() as usize);
        mask &= mask.wrapping_sub(1);
        bit
    })
}

// Packed cells in breadth-first order from the door. Tile parity alternates,
// so a neighbor is closer to the door exactly when its number is lower.
struct Floor {
    cells: Vec<Tile>,
    id: Vec<u16>,
    // Each pair of neighbors, closer cell first, ordered by the farther one.
    edges: Vec<[u16; 2]>,
}

impl Floor {
    fn new(room: &Room, packed: usize) -> Self {
        let mut cells = Vec::with_capacity(packed);
        let mut id = vec![NONE; room.packed.len()];
        let mut edges = Vec::with_capacity(2 * packed);
        let cell = |v: usize| Tile {
            at: v as u16,
            near: [NONE; 4],
        };
        cells.push(cell(room.door));
        id[room.door] = 0;
        let mut i = 0;
        while i < cells.len() {
            let mut k = 0;
            room.neighbors(cells[i].at.into(), |w| {
                if room.packed[w] {
                    if id[w] == NONE {
                        id[w] = cells.len() as u16;
                        cells.push(cell(w));
                    }
                    cells[i].near[k] = id[w];
                    if usize::from(id[w]) < i {
                        edges.push([id[w], i as u16]);
                    }
                    k += 1;
                }
            });
            cells[i].near.sort_unstable();
            i += 1;
        }
        Floor { cells, id, edges }
    }

    // One unbranched line from the door. Its numbers count the steps.
    fn is_line(&self) -> bool {
        let mut edges = self.edges.iter().enumerate();
        edges.all(|(i, e)| e.map(usize::from) == [i, i + 1])
    }
}

// Retained bays that shift for the same vacancies. A set never crosses
// another, and a set inside another comes first.
struct Post {
    past: usize,
    weight: u64,
    due: usize,
}

impl Post {
    fn price(&self, tick: usize) -> Option<u64> {
        (tick <= self.due).then_some(self.weight * tick as u64)
    }
}

// The lowest slots that `half` takes in any cheapest order of the whole set,
// or None when every order is late.
fn lowest_slots(posts: &[Post], set: usize, slots: usize, half: usize) -> Option<usize> {
    // The bays whose last vacancy i is, once those in `done` are filled.
    let pay = |done: usize, i: usize, tick: usize| {
        let mut posts = posts.iter().filter(|p| p.past >> i & 1 == 1);
        let closed = posts.by_ref().take_while(|p| p.past & set & !done == 0);
        closed.map(|p| p.price(tick)).sum::<Option<u64>>()
    };
    let mut best = [u64::MAX; 128];
    best[0] = 0;
    let mut done = 0;
    while done != set {
        if best[done] != u64::MAX {
            let slot = bits(slots).nth(done.count_ones() as usize).unwrap();
            for i in bits(set ^ done) {
                let next = done | 1 << i;
                if let Some(price) = pay(next, i, slot + 1) {
                    best[next] = best[next].min(best[done] + price);
                }
            }
        }
        done = (done | !set).wrapping_add(1) & set;
    }
    if best[set] == u64::MAX {
        return None;
    }
    // Walk every cheapest order back at once, latest slot first, and keep only
    // those that leave a slot to the others whenever one does.
    let mut taken = 0;
    let mut front = 1u128 << set;
    for slot in (0..7).rev().filter(|s| slots >> s & 1 == 1) {
        let mut before = [0u128; 2];
        while front != 0 {
            let done = front.trailing_zeros() as usize;
            front &= front - 1;
            for i in bits(done) {
                let prior = done ^ 1 << i;
                let price = pay(done, i, slot + 1).filter(|_| best[prior] != u64::MAX);
                if price.is_some_and(|p| best[prior] + p == best[done]) {
                    before[half >> i & 1] |= 1 << prior;
                }
            }
        }
        front = before[0];
        if front == 0 {
            front = before[1];
            taken |= 1 << slot;
        }
    }
    Some(taken)
}

// The interior recurrence for one movement rule. Rows pair a hole mask with a
// slot mask of the same size. Hole masks ascend, so both halves of every split
// precede the whole. Under one hole mask, each block of cells holds that part
// of every slot mask's row. Blocks past the reachable cells are not stored.
struct Prices<'a, P> {
    floor: &'a Floor,
    mode: Movement,
    m: usize,
    hole: [usize; 7],
    start: [u32; 128],
    rank: [u8; 128],
    // Slot masks of one size split the same way under every hole mask. These
    // are the ranks of both halves, by size of the whole and of the first half.
    parts: Vec<(u8, u8)>,
    first: [[u16; 8]; 8],
    // Price of a later step out of each cell, one block per tick.
    charge: Vec<P>,
    table: Vec<[P; LANES]>,
}

impl<'a, P: Price> Prices<'a, P> {
    fn new(room: &Room, holes: &[usize], mode: Movement, floor: &'a Floor) -> Self {
        let m = holes.len();
        let mut prices = Prices {
            floor,
            mode,
            m,
            hole: [0; 7],
            start: [0; 128],
            rank: [0; 128],
            parts: Vec::new(),
            first: [[0; 8]; 8],
            charge: Vec::with_capacity(m * floor.cells.len()),
            table: Vec::new(),
        };
        prices.hole[..m].copy_from_slice(holes);
        for tick in 1..=m {
            prices.charge.extend(floor.cells.iter().map(|cell| {
                room.bays[usize::from(cell.at)]
                    .map_or(P::new(0), |b| b.price(tick).map_or(P::FAR, P::new))
            }));
        }
        let full = (1usize << m) - 1;
        let mut len = 0;
        let mut seen = [0; 8];
        for mask in 1..=full {
            let k = mask.count_ones() as usize;
            prices.start[mask] = len as u32;
            prices.rank[mask] = seen[k];
            seen[k] += 1;
            len += prices.reach(mask).div_ceil(LANES) * CHOOSE[m][k];
        }
        let mut ways = 0;
        for (k, first) in prices.first.iter_mut().enumerate().take(m + 1).skip(2) {
            for (j, first) in first.iter_mut().enumerate().take(k).skip(1) {
                *first = ways as u16;
                ways += CHOOSE[m][k] * CHOOSE[k][j];
            }
        }
        prices.parts = vec![(0, 0); ways];
        for slots in 1..=full {
            let k = slots.count_ones() as usize;
            let mut at = prices.first[k];
            for b in subsets(slots) {
                let j = b.count_ones() as usize;
                prices.parts[usize::from(at[j]) + usize::from(prices.rank[slots]) * CHOOSE[k][j]] =
                    (prices.rank[b], prices.rank[slots ^ b]);
                at[j] += 1;
            }
        }
        // The trace rebuilds the last row, so its price is never stored.
        prices.table = prices.fill(prices.start[full] as usize);
        prices
    }

    // Cells a row can price. Without detours none lies past the nearest hole.
    fn reach(&self, h: usize) -> usize {
        match self.mode {
            Movement::Minimum => {
                let holes = self.hole.iter().enumerate();
                let ours = holes.filter(|(i, _)| h >> i & 1 == 1).map(|(_, &v)| v);
                ours.min().unwrap() + 1
            }
            Movement::Free => self.floor.cells.len(),
        }
    }

    fn price(&self, h: usize, slots: usize, v: usize) -> P {
        let count = CHOOSE[self.m][h.count_ones() as usize];
        let block = self.start[h] as usize + v / LANES * count + usize::from(self.rank[slots]);
        self.table[block][v % LANES]
    }

    fn charge(&self, slots: usize) -> &[P] {
        let size = self.floor.cells.len();
        &self.charge[slots.ilog2() as usize * size..][..size]
    }

    // Price the given slot ranks under one hole mask before any shared step.
    fn meet(&self, done: &[[P; LANES]], h: usize, ranks: Range<usize>, rows: &mut [[P; LANES]]) {
        let k = h.count_ones() as usize;
        if k == 1 {
            let hole = self.hole[h.trailing_zeros() as usize];
            for block in &mut rows[hole / LANES * ranks.len()..][..ranks.len()] {
                block[hole % LANES] = P::new(0);
            }
        }
        // The other half keeps the highest hole, so each pair comes once.
        for a in subsets(h).take_while(|a| *a <= h / 2) {
            let j = a.count_ones() as usize;
            let part = &self.parts[usize::from(self.first[k][j]) + ranks.start * CHOOSE[k][j]..];
            let (left, right) = (CHOOSE[self.m][j], CHOOSE[self.m][k - j]);
            for (i, rows) in rows.chunks_exact_mut(ranks.len()).enumerate() {
                let left = &done[self.start[a] as usize + i * left..][..left];
                let right = &done[self.start[h ^ a] as usize + i * right..][..right];
                for (cells, part) in rows.iter_mut().zip(part.chunks_exact(CHOOSE[k][j])) {
                    let mut best = *cells;
                    for &(b, c) in part {
                        let l = &left[usize::from(b)];
                        let r = &right[usize::from(c)];
                        best = std::array::from_fn(|j| {
                            let both = l[j] + r[j];
                            if both < best[j] { both } else { best[j] }
                        });
                    }
                    *cells = best;
                }
            }
        }
    }

    fn fill(&self, len: usize) -> Vec<[P; LANES]> {
        let m = self.m;
        if len == 0 {
            return Vec::new();
        }
        let mut table = vec![[P::FAR; LANES]; len];
        let mut wide = Vec::new();
        let mut heap = BinaryHeap::new();
        for h in 1..(1usize << m) - 1 {
            let k = h.count_ones() as usize;
            let count = CHOOSE[m][k];
            let reach = self.reach(h);
            let (done, rest) = table.split_at_mut(self.start[h] as usize);
            let rows = &mut rest[..reach.div_ceil(LANES) * count];
            self.meet(done, h, 0..count, rows);
            // Rows with the same latest slot pay the same charges. Settle up to
            // LANES of them side by side.
            let mut next = 0;
            for (top, lower) in CHOOSE.iter().enumerate().take(m).skip(k - 1) {
                let charge = self.charge(1 << top);
                let end = next + lower[k - 1];
                if reach <= LANES {
                    // One block holds the whole row, so settle it in place.
                    for row in &mut rows[next..end] {
                        let cells = row[..reach].as_chunks_mut::<1>().0;
                        self.settle(cells, 1, charge, &mut heap);
                    }
                    next = end;
                    continue;
                }
                if wide.is_empty() {
                    wide = vec![[P::FAR; LANES]; self.floor.cells.len()];
                }
                while next < end {
                    let group = next..end.min(next + LANES);
                    next = group.end;
                    let wide = &mut wide[..reach];
                    for (cells, rows) in wide.chunks_mut(LANES).zip(rows.chunks_exact(count)) {
                        for (lane, row) in rows[group.clone()].iter().enumerate() {
                            for (cell, price) in cells.iter_mut().zip(row) {
                                cell[lane] = *price;
                            }
                        }
                    }
                    self.settle(wide, group.len(), charge, &mut heap);
                    for (cells, rows) in wide.chunks_mut(LANES).zip(rows.chunks_exact_mut(count)) {
                        for (lane, row) in rows[group.clone()].iter_mut().enumerate() {
                            for (cell, price) in cells.iter_mut().zip(row) {
                                *price = std::mem::replace(&mut cell[lane], P::FAR);
                            }
                        }
                    }
                }
            }
        }
        table
    }

    // Every path alternates runs toward and away from the door. One pass
    // settles a whole run, and most rows need only a few. Minimum only ever
    // moves toward the door.
    fn settle<const L: usize>(
        &self,
        cells: &mut [[P; L]],
        lanes: usize,
        charge: &[P],
        heap: &mut BinaryHeap<Reverse<(u64, usize)>>,
    ) {
        let edges = &self.floor.edges;
        let edges = &edges[..edges.partition_point(|e| usize::from(e[1]) < cells.len())];
        let down = || edges.iter().rev().map(|&[lo, hi]| [hi, lo]);
        pass(cells, charge, down());
        if self.mode == Movement::Minimum {
            return;
        }
        for _ in 0..PASSES {
            if !pass(cells, charge, edges.iter().copied()) || !pass(cells, charge, down()) {
                return;
            }
        }
        for lane in 0..lanes {
            self.finish(cells, lane, charge, heap);
        }
    }

    // A cheap way out that keeps turning would cost a pass per turn. Settle
    // what is left by price instead, starting from cells that still help.
    fn finish<const L: usize>(
        &self,
        cells: &mut [[P; L]],
        lane: usize,
        charge: &[P],
        heap: &mut BinaryHeap<Reverse<(u64, usize)>>,
    ) {
        let mut offer = |y: usize, heap: &mut BinaryHeap<_>| {
            let cost = cells[y][lane] + charge[y];
            for x in self.next(y) {
                if cost < cells[x][lane] {
                    cells[x][lane] = cost;
                    heap.push(Reverse((cost.whole(), x)));
                }
            }
        };
        for y in 0..self.floor.cells.len() {
            offer(y, heap);
        }
        while let Some(Reverse((_, y))) = heap.pop() {
            offer(y, heap);
        }
    }

    // Neighbors that one more shift along y may serve.
    fn next(&self, y: usize) -> impl Iterator<Item = usize> + use<P> {
        let bound = match self.mode {
            Movement::Minimum => y,
            Movement::Free => self.floor.cells.len(),
        };
        let near = self.floor.cells[y].near;
        near.into_iter()
            .map(usize::from)
            .take_while(move |x| *x < bound)
    }

    // Follow the cheapest plan and raise each cell to its latest slot. The
    // trace certifies dates, not a safe execution order. Its paths may
    // disagree about predecessors or use a hole as a transit vertex.
    fn limits(&self, tree: &mut [Shift]) -> Option<u64> {
        let full = (1 << self.m) - 1;
        let mut price = None;
        let mut row = Vec::new();
        let mut from = Vec::new();
        let mut stack = Vec::with_capacity(self.m);
        stack.push((full, full, 0));
        while let Some((h, slots, mut v)) = stack.pop() {
            row.clear();
            row.resize(self.reach(h).div_ceil(LANES), [P::FAR; LANES]);
            let rank = usize::from(self.rank[slots]);
            self.meet(&self.table, h, rank..rank + 1, &mut row);
            let row = row.as_flattened_mut();
            self.trace(slots, v, row, &mut from);
            if *price.get_or_insert(row[0]) == P::FAR {
                return None;
            }
            let mut mark = |v: usize| tree[v].limit = tree[v].limit.max(slots.ilog2() as usize + 1);
            mark(v);
            while from[v] != NONE {
                v = from[v].into();
                mark(v);
            }
            if !h.is_power_of_two() {
                // Ties go to the lowest halves.
                let halves = subsets(h).flat_map(|a| subsets(slots).map(move |b| (a, b)));
                let mut halves = halves.filter(|(a, b)| a.count_ones() == b.count_ones());
                let (a, b) = halves
                    .find(|&(a, b)| self.price(a, b, v) + self.price(h ^ a, slots ^ b, v) == row[v])
                    .unwrap();
                stack.extend([(a, b, v), (h ^ a, slots ^ b, v)]);
            }
        }
        price.map(P::whole)
    }

    // Settle one row as far as the given cell, recording the order that decides
    // between equal prices. Ties go to the lower cell on the board, not to our
    // own numbering.
    fn trace(&self, slots: usize, to: usize, row: &mut [P], from: &mut Vec<u16>) {
        from.clear();
        from.resize(self.floor.cells.len(), NONE);
        let charge = self.charge(slots);
        let ticket = |cost: P, v: usize| Reverse((cost.whole(), self.floor.cells[v].at, v));
        let finite = row.iter().enumerate().filter(|(_, cost)| **cost != P::FAR);
        let mut heap: BinaryHeap<_> = finite.map(|(v, cost)| ticket(*cost, v)).collect();
        while let Some(Reverse((cost, _, y))) = heap.pop() {
            if row[y].whole() != cost {
                continue;
            }
            // Every choice on the way to a settled cell is settled too.
            if y == to {
                break;
            }
            let cost = row[y] + charge[y];
            for x in self.next(y) {
                // Strict improvement keeps zero-cost pointers acyclic.
                if cost < row[x] {
                    row[x] = cost;
                    from[x] = y as u16;
                    heap.push(ticket(cost, x));
                }
            }
        }
    }
}

// The route to one platform while the `closed` platforms are walls. Its cells
// include the platforms in `through`; `depth` is NONE when there is no route.
#[derive(Clone, Copy)]
struct Launch {
    depth: u16,
    through: u8,
    closed: u8,
}

impl Default for Launch {
    fn default() -> Self {
        Launch {
            depth: NONE,
            through: 0,
            closed: 0,
        }
    }
}

// The cheapest order that fills one set of platforms, then where its routes
// to the remaining ones are kept. A set that no order can complete has no
// price, and `last` names an open platform that it already lost.
#[derive(Clone, Copy)]
struct Plan {
    price: u64,
    last: u8,
    routes: u8,
}

const OPEN: u8 = u8::MAX;
const LOST: u8 = u8::MAX - 1;

// Breadth-first search outside the door. It resets only the cells it reached
// and stops at the last wanted platform.
struct Flood {
    cells: Vec<Spot>,
    queue: Vec<u16>,
    closed: u8,
}

#[derive(Clone, Copy)]
struct Spot {
    // One bit for a platform, or PACKED.
    mark: u8,
    through: u8,
    parent: u16,
}

const PACKED: u8 = 1 << 7;

impl Flood {
    fn new(room: &Room, goals: &[usize]) -> Self {
        let spot = |&packed: &bool| Spot {
            mark: u8::from(packed) * PACKED,
            through: 0,
            parent: NONE,
        };
        let mut cells: Vec<_> = room.packed.iter().map(spot).collect();
        for (j, &g) in goals.iter().enumerate() {
            cells[g].mark = 1 << j;
        }
        Flood {
            cells,
            queue: Vec::new(),
            closed: 0,
        }
    }

    // No route enters a platform whose neighbors are all walls.
    fn sealed(&self, room: &Room, goal: usize, closed: usize) -> bool {
        let walls = PACKED | closed as u8;
        let mut sealed = true;
        room.neighbors(goal, |w| {
            sealed &= w != room.door && self.cells[w].mark & walls != 0;
        });
        sealed
    }

    fn run(
        &mut self,
        room: &Room,
        closed: usize,
        mut wanted: usize,
        mut found: impl FnMut(usize, Launch),
    ) {
        for v in self.queue.drain(..) {
            self.cells[usize::from(v)].parent = NONE;
        }
        self.closed = closed as u8;
        self.queue.push(room.door as u16);
        self.cells[room.door].parent = room.door as u16;
        let walls = PACKED | self.closed;
        let mut next = 0;
        let mut depth = 0;
        while next < self.queue.len() {
            depth += 1;
            let level = self.queue.len();
            while next < level {
                let v = self.queue[next];
                next += 1;
                let through = self.cells[usize::from(v)].through;
                room.neighbors(v.into(), |w| {
                    let spot = &mut self.cells[w];
                    let mark = spot.mark;
                    if spot.parent != NONE || mark & walls != 0 {
                        return;
                    }
                    spot.parent = v;
                    spot.through = through | mark;
                    self.queue.push(w as u16);
                    if mark != 0 {
                        let j = mark.trailing_zeros() as usize;
                        wanted &= !(1 << j);
                        found(
                            j,
                            Launch {
                                depth,
                                through: through | mark,
                                closed: self.closed,
                            },
                        );
                    }
                });
                if wanted == 0 {
                    return;
                }
            }
        }
    }

    fn path(&self, goal: usize, depth: u16) -> Vec<u16> {
        let mut route = vec![goal as u16; usize::from(depth) + 1];
        let mut v = goal;
        for cell in route.iter_mut().rev().skip(1) {
            *cell = self.cells[v].parent;
            v = usize::from(*cell);
        }
        route
    }
}

fn leave(cell: &mut u16) -> Result<u16, Failure> {
    match std::mem::replace(cell, NONE) {
        NONE => Err(Failure::BadWitness),
        token => Ok(token),
    }
}

// Offer each step's price in order and report whether any helped.
fn pass<P: Price, const L: usize>(
    cells: &mut [[P; L]],
    charge: &[P],
    steps: impl Iterator<Item = [u16; 2]>,
) -> bool {
    let mut any = [0u32; L];
    for [from, to] in steps {
        let charge = charge[usize::from(from)];
        let from = cells[usize::from(from)];
        let to = &mut cells[usize::from(to)];
        for j in 0..L {
            let cost = from[j] + charge;
            any[j] |= u32::from(cost < to[j]);
            to[j] = if cost < to[j] { cost } else { to[j] };
        }
    }
    any != [0; L]
}

impl Room {
    /// Minimize weighted first parking times. Minimum fixes the undated
    /// movement minimum; Free imposes no movement cap or secondary objective.
    /// Only Ok(None) proves a miss at the requested dates and movement rule.
    fn solve(&self, mode: Movement) -> Result<Option<Schedule>, Failure> {
        let n = self.grid.cell_count();
        if self.packed.len() != n
            || self.bays.len() != n
            || self.packed.get(self.door) != Some(&true)
        {
            return Err(Failure::Invalid);
        }
        // Even n bays at u32::MAX, each arriving by n + 7, fit in u64.
        if n > 1 << 14 {
            return Err(Failure::Limit);
        }
        let mut holes = Vec::with_capacity(8);
        let mut goals = Vec::with_capacity(8);
        for v in 0..n {
            if (self.packed[v] || self.bays[v].is_some())
                && !self.grid.is_walkable(self.grid.point_from_index(v))
            {
                return Err(Failure::Invalid);
            }
            if self.packed[v] {
                if v != self.door {
                    let mut leak = false;
                    self.neighbors(v, |w| leak |= !self.packed[w]);
                    if leak {
                        return Err(Failure::Unsupported);
                    }
                }
                if self.bays[v].is_none() {
                    holes.push(v);
                }
            } else if self.bays[v].is_some() {
                goals.push(v);
            }
        }
        if holes.len() != goals.len() {
            return Err(Failure::Invalid);
        }
        if holes.len() > 7 {
            return Err(Failure::Limit);
        }
        let packed = self.packed.iter().filter(|p| **p).count();
        let floor = Floor::new(self, packed);
        if floor.cells.len() != packed {
            return Err(Failure::Unsupported);
        }
        // The accepted size is a contract. It counts every cell, not storage.
        let m = holes.len();
        let rows: usize = CHOOSE[m][1..].iter().map(|c| c * c).sum();
        let fits = rows <= (1 << 20) / n;
        // The door shifts in every slot, so its date needs no search. A miss
        // outside still comes before the size limit.
        let root = self.bays[self.door].map_or(Some(0), |b| b.price(m));
        if fits && root.is_none() {
            return Ok(None);
        }
        let Some(launches) = self.exterior(&goals, mode) else {
            return Ok(None);
        };
        let Some(root) = root.filter(|_| fits) else {
            return Err(Failure::Limit);
        };
        let Some(shifts) = self.interior(root, &holes, mode, &floor)? else {
            return Ok(None);
        };
        drop((floor, holes, goals));
        self.execute(shifts, launches).map(Some)
    }

    fn neighbors(&self, v: usize, mut visit: impl FnMut(usize)) {
        self.grid
            .for_each_neighbor4(self.grid.point_from_index(v), |_, w| visit(w));
    }

    // Earlier destinations are walls for all later launches, even if the
    // earlier token is still in transit. Shortest prefixes in these shrinking
    // graphs reach shared vertices in strict launch order.
    fn exterior(&self, goals: &[usize], mode: Movement) -> Option<Order> {
        let m = goals.len();
        if m == 0 {
            return Some(Order {
                price: 0,
                paths: Vec::new(),
            });
        }
        let full = (1usize << m) - 1;
        let unfilled = Plan {
            price: u64::MAX,
            last: 0,
            routes: OPEN,
        };
        let mut plans = vec![unfilled; full + 1];
        let mut routes: Vec<[Launch; 7]> = Vec::with_capacity(m);
        let mut flood = Flood::new(self, goals);
        plans[0].price = 0;
        for mask in 0..full {
            let paid = plans[mask].price;
            if paid == u64::MAX {
                continue;
            }
            // Closing a cell cannot shorten a route, and breadth-first search
            // keeps the first shortest route in neighbor order. A route that
            // avoids the newest wall is therefore still the one it would find.
            let mut launches = [Launch::default(); 7];
            let mut lost = full ^ mask;
            let mut hopeless = None;
            for i in bits(mask) {
                let earlier = plans[mask ^ (1 << i)];
                if earlier.routes == LOST && usize::from(earlier.last) != i {
                    hopeless = Some(earlier.last.into());
                    break;
                }
                let Some(earlier) = routes.get(usize::from(earlier.routes)) else {
                    continue;
                };
                for j in bits(lost) {
                    if earlier[j].through & (1 << i) == 0 {
                        launches[j] = earlier[j];
                        lost ^= 1 << j;
                    }
                }
                if lost == 0 {
                    break;
                }
            }
            // A platform that is cut off, late or a detour away only gets
            // worse as others fill, so no order completes this set or any
            // later one that still leaves it open.
            let sealed = |j: &usize| flood.sealed(self, goals[*j], mask);
            hopeless = hopeless.or_else(|| bits(lost).find(sealed));
            let mut offers = [0; 7];
            if hopeless.is_none() {
                if lost != 0 {
                    flood.run(self, mask, lost, |j, launch| launches[j] = launch);
                }
                hopeless = bits(full ^ mask).find(|&j| {
                    let depth = launches[j].depth;
                    let detour = routes.first().is_some_and(|r| r[j].depth != depth);
                    if depth == NONE || (detour && mode == Movement::Minimum) {
                        return true;
                    }
                    let tick = mask.count_ones() as usize + usize::from(depth);
                    let price = self.bays[goals[j]].and_then(|b| b.price(tick));
                    offers[j] = price.unwrap_or(0);
                    price.is_none()
                });
            }
            if let Some(j) = hopeless {
                plans[mask] = Plan {
                    price: u64::MAX,
                    last: j as u8,
                    routes: LOST,
                };
                continue;
            }
            plans[mask].routes = routes.len() as u8;
            routes.push(launches);
            for j in bits(full ^ mask) {
                let price = paid + offers[j];
                let next = &mut plans[mask | (1 << j)];
                if price < next.price {
                    next.price = price;
                    next.last = j as u8;
                }
            }
        }
        let price = plans[full].price;
        if price == u64::MAX {
            return None;
        }
        // Collect the launches last first. The latest search may still hold
        // the last ones, and one repeat serves all that share its walls.
        let mut steps = Vec::with_capacity(m);
        let mut mask = full;
        while mask != 0 {
            let j = usize::from(plans[mask].last);
            mask ^= 1 << j;
            steps.push((j, routes[usize::from(plans[mask].routes)][j]));
        }
        drop((plans, routes));
        let mut paths = vec![Vec::new(); m];
        for i in 0..m {
            let closed = steps[i].1.closed;
            if !paths[m - 1 - i].is_empty() {
                continue;
            }
            let shared = steps.iter().filter(|(_, launch)| launch.closed == closed);
            if flood.closed != closed {
                let wanted = shared.fold(0, |all, (j, _)| all | 1 << j);
                flood.run(self, closed.into(), wanted, |_, _| ());
            }
            for (path, (j, launch)) in paths.iter_mut().rev().zip(&steps) {
                if launch.closed == closed {
                    *path = flood.path(goals[*j], launch.depth);
                }
            }
        }
        Some(Order { price, paths })
    }

    // A row connects a set of holes to an equally large set of launch slots.
    // Its price at x excludes x. Split there, or share another edge: the next
    // cell is charged once at the latest slot, not once per vacancy.
    //
    // Only packed cells can carry a price, so a row spans just those, and the
    // table keeps prices alone. The few rows on the optimal trace are rebuilt
    // with their choices afterwards.
    fn interior(
        &self,
        root: u64,
        holes: &[usize],
        mode: Movement,
        floor: &Floor,
    ) -> Result<Option<Order>, Failure> {
        let m = holes.len();
        if m == 0 {
            return Ok(Some(Order {
                price: 0,
                paths: Vec::new(),
            }));
        }
        // No table entry, sum of halves or further step exceeds this.
        let bays = floor
            .cells
            .iter()
            .filter_map(|c| self.bays[usize::from(c.at)]);
        let weight: u64 = bays.map(|b| u64::from(b.weight)).sum();
        let most = (m * m + m) as u64 * weight;
        if floor.is_line() {
            return Ok(self.queue(root, m, floor));
        }
        if floor.edges.len() < floor.cells.len() {
            return Ok(self.branches(root, holes, floor));
        }
        let mut tree = vec![Shift::default(); floor.cells.len()];
        let mut order = [0; 7];
        let order = &mut order[..m];
        for (hole, &v) in order.iter_mut().zip(holes) {
            *hole = floor.id[v].into();
            tree[*hole].limit = m;
        }
        let price = if most <= 1 << 24 {
            Prices::<f32>::new(self, order, mode, floor).limits(&mut tree)
        } else {
            Prices::<f64>::new(self, order, mode, floor).limits(&mut tree)
        };
        let Some(price) = price.map(|p| p + root) else {
            return Ok(None);
        };

        // One widest-path tree orients every shift consistently toward the
        // door. Serving descendants first on ties keeps old holes off the path.
        tree[0].width = m;
        let mut heap = BinaryHeap::from([(m, floor.cells[0].at, 0)]);
        while let Some((cap, _, v)) = heap.pop() {
            if tree[v].width != cap {
                continue;
            }
            for w in floor.cells[v].near.into_iter().map(usize::from) {
                if w >= tree.len() || (mode == Movement::Minimum && w < v) {
                    continue;
                }
                let offer = cap.min(tree[w].limit);
                if offer > tree[w].width {
                    tree[w].width = offer;
                    tree[w].parent = v;
                    tree[w].level = tree[v].level + 1;
                    heap.push((offer, floor.cells[w].at, w));
                }
            }
        }
        order.sort_by_key(|&h| (tree[h].width, Reverse(tree[h].level)));
        if order.iter().enumerate().any(|(i, &h)| tree[h].width <= i) {
            return Err(Failure::BadWitness);
        }
        let paths = order
            .iter()
            .map(|&h| {
                let mut route = vec![0; tree[h].level + 1];
                let mut v = h;
                for cell in route.iter_mut().rev() {
                    *cell = floor.cells[v].at;
                    v = tree[v].parent;
                }
                route
            })
            .collect();
        Ok(Some(Order { price, paths }))
    }

    // Every vacancy on a line shares the only way out. Whatever the slots, a
    // cell shifts at least once for each vacancy past it, so filling the
    // farthest first is cheapest and earliest at every cell together. Shifts
    // never widen away from the door either, so the table's tree serves the
    // same order, whichever equal price its trace followed.
    fn queue(&self, mut price: u64, m: usize, floor: &Floor) -> Option<Order> {
        let mut paths = Vec::with_capacity(m);
        for (depth, cell) in floor.cells.iter().enumerate().rev() {
            match self.bays[usize::from(cell.at)] {
                None => paths.push(floor.cells[..=depth].iter().map(|c| c.at).collect()),
                // The door is in the opening price.
                Some(bay) if depth > 0 && !paths.is_empty() => price += bay.price(paths.len())?,
                Some(_) => (),
            }
        }
        Some(Order { price, paths })
    }

    // Without a cycle every way out is fixed, so only the filling order is
    // open. A bay shifts for the last time with the last vacancy past it.
    //
    // Among equal prices, the table's trace splits off the lowest set of
    // vacancies it can, then gives it the lowest slots. Sets that shift one
    // charging bay cannot split above it, which leaves the lowest of those
    // sets and the slots it takes in some cheapest order.
    fn branches(&self, root: u64, holes: &[usize], floor: &Floor) -> Option<Order> {
        let m = holes.len();
        let up = |v: usize| usize::from(floor.cells[v].near[0]);
        let mut past = vec![0u8; floor.cells.len()];
        for (i, &v) in holes.iter().enumerate() {
            past[usize::from(floor.id[v])] = 1 << i;
        }
        let mut posts: Vec<Post> = Vec::with_capacity(2 * m);
        for v in (1..past.len()).rev() {
            past[up(v)] |= past[v];
            let past = usize::from(past[v]);
            let bay = self.bays[usize::from(floor.cells[v].at)];
            if let Some(bay) = bay.filter(|_| past != 0) {
                let weight = u64::from(bay.weight);
                match posts.iter_mut().find(|p| p.past == past) {
                    Some(post) => {
                        post.weight += weight;
                        post.due = post.due.min(bay.due);
                    }
                    None => posts.push(Post {
                        past,
                        weight,
                        due: bay.due,
                    }),
                }
            }
        }
        let mut slot = [0; 7];
        let full = (1usize << m) - 1;
        let mut stack = vec![(full, full, &posts[..])];
        while let Some((set, slots, mut posts)) = stack.pop() {
            if set.is_power_of_two() {
                slot[set.trailing_zeros() as usize] = slots.trailing_zeros() as usize;
                continue;
            }
            let ties = |p: &Post| p.weight != 0 && set & !p.past == 0;
            while let Some(i) = posts.iter().rposition(ties) {
                posts = &posts[..i];
            }
            let share = |i: usize| {
                let post = posts
                    .iter()
                    .rfind(|p| p.weight != 0 && p.past >> i & 1 == 1);
                post.map_or(1 << i, |p| p.past & set)
            };
            let half = bits(set).map(share).min().unwrap();
            let taken = lowest_slots(posts, set, slots, half)?;
            stack.extend([(half, taken, posts), (set ^ half, slots ^ taken, posts)]);
        }
        let last = |past: usize| bits(past).map(|i| slot[i] + 1).max().unwrap();
        let mut price = root;
        for post in &posts {
            price += post.price(last(post.past))?;
        }
        let mut order: Vec<_> = (0..m)
            .map(|i| {
                let post = posts.iter().find(|p| p.past >> i & 1 == 1);
                let mut route = Vec::new();
                let mut v = usize::from(floor.id[holes[i]]);
                while v != 0 {
                    route.push(floor.cells[v].at);
                    v = up(v);
                }
                route.push(floor.cells[0].at);
                route.reverse();
                (post.map_or(m, |p| last(p.past)), route)
            })
            .collect();
        order.sort_by_key(|(width, route)| (*width, Reverse(route.len())));
        let paths = order.into_iter().map(|(_, route)| route).collect();
        Some(Order { price, paths })
    }

    // At slot i the current door occupant starts its outside path. Shift the
    // packed chain by one, allowing each next token to follow the previous one.
    fn execute(&self, shifts: Order, launches: Order) -> Result<Schedule, Failure> {
        let end = launches.paths.iter().enumerate();
        let end = end.map(|(i, p)| i + p.len() - 1).max().unwrap_or(0);
        let packed = self.packed.iter().filter(|p| **p).count();
        if packed > (1 << 20) / (end + 1) {
            return Err(Failure::Limit);
        }
        let point = |v: u16| self.grid.point_from_index(v.into());
        let mut at = vec![NONE; self.packed.len()];
        let mut rows = Vec::with_capacity(packed);
        for (v, _) in self.packed.iter().enumerate().filter(|(_, p)| **p) {
            at[v] = rows.len() as u16;
            let mut row = Vec::with_capacity(end + 1);
            row.push(self.grid.point_from_index(v));
            rows.push(row);
        }
        for (i, (shift, launch)) in shifts.paths.iter().zip(&launches.paths).enumerate() {
            let out = leave(&mut at[self.door])?;
            rows[usize::from(out)].extend(launch[1..].iter().map(|&v| point(v)));
            for edge in shift.windows(2) {
                let token = leave(&mut at[usize::from(edge[1])])?;
                rows[usize::from(token)].push(point(edge[0]));
                at[usize::from(edge[0])] = token;
            }
            for row in &mut rows {
                if row.len() == i + 1 {
                    row.push(*row.last().unwrap());
                }
            }
        }
        for row in &mut rows {
            row.resize(end + 1, *row.last().unwrap());
        }
        let quoted = (shifts.price, launches.price);
        drop((at, shifts, launches));
        let result = self.certify(rows)?;
        if (result.inside, result.outside) != quoted {
            return Err(Failure::BadWitness);
        }
        Ok(result)
    }

    // Bind identities only after the full schedule exists. Reprice first visits
    // and require the named-goal validator to certify every padded row.
    fn certify(&self, rows: Vec<Vec<Point>>) -> Result<Schedule, Failure> {
        let mut agents = Vec::with_capacity(rows.len());
        let mut paths = Vec::with_capacity(rows.len());
        let (mut inside, mut outside, mut moves) = (0, 0, 0);
        let mut taken = vec![false; self.bays.len()];
        let index = |p: Point| p.y * self.grid.width() + p.x;
        for row in rows {
            let goal = *row.last().ok_or(Failure::BadWitness)?;
            let tick = row.iter().position(|&p| p == goal).unwrap();
            let g = index(goal);
            let price = self.bays[g]
                .filter(|_| !std::mem::replace(&mut taken[g], true))
                .and_then(|bay| bay.price(tick))
                .ok_or(Failure::BadWitness)?;
            if self.packed[g] {
                inside += price
            } else {
                outside += price
            }
            moves += row.windows(2).filter(|w| w[0] != w[1]).count();
            let id = index(row[0]).to_string();
            agents.push(MapfAgent::new(id.clone(), row[0], goal));
            paths.push(MapfAgentPath::new(id, row));
        }
        let plan = MapfPlan::new(paths);
        let problem = MapfProblem {
            problem_id: String::new(),
            grid: self.grid.clone(),
            agents,
            objective: MapfObjective::SumOfCosts,
        };
        let missed = self.bays.iter().zip(&taken).any(|(b, t)| b.is_some() != *t);
        if missed || !problem.validate_plan(&plan).valid {
            return Err(Failure::BadWitness);
        }
        Ok(Schedule {
            plan,
            inside,
            outside,
            moves,
        })
    }
}

#[cfg(test)]
mod example;
