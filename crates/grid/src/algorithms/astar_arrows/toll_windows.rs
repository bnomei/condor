//! Single-cell toll changes that preserve the canonical A* routes to one goal.

use std::{hint::select_unpredictable, num::NonZeroUsize, ops::RangeInclusive};

use super::{ARROW, Arrows, BLOCKED, CanonicalAStarField, DOWN, LEFT, RIGHT, UNSEEN, UP, Word};
use crate::{Cell, Grid, GridSearchError, Path, Point};

/// Finds the entry tolls that preserve every open start's uncapped four-way
/// [`crate::AStar`] steps or absence of a route. Costs may change. A different
/// walk tied with A* before the edit may no longer be cheapest afterward.
///
/// Each preview changes one positive toll relative to the borrowed grid.
/// Previews do not compose. Rebuild after an edit, undo or goal change.
/// The windows do not account for search budgets or visit counts.
pub struct TollWindows<'g> {
    routes: Routes<'g>,
}

struct Routes<'g> {
    grid: &'g Grid,
    index: Index,
}

enum Index {
    Narrow(Tree<u32>),
    Wide(Tree<usize>),
}

macro_rules! each {
    ($index:expr, $tree:ident => $body:expr) => {
        match $index {
            Index::Narrow($tree) => $body,
            Index::Wide($tree) => $body,
        }
    };
}

// Depth-first numbering makes each subtree a contiguous range of starts
// whose canonical routes pass through the subtree root.
struct Tree<W: Pack> {
    // Distance between vertical neighbors in `ids`, as in `Arrows`.
    stride: usize,
    // Padded cell index to node ID. Cells without a representable route use MAX.
    ids: Vec<W>,
    nodes: Vec<Node<W>>,
    // Exclusive end of each subtree.
    ends: Vec<W>,
    // Alternating maximum increases and decreases, each with a witness start.
    limits: Vec<W::Key>,
}

// A cell on the tree, in depth-first order.
#[derive(Clone, Copy)]
struct Node<W> {
    parent: W,
    // Padded cell index, not the grid's dense index.
    cell: W,
    cost: W,
    // Path length in cells, including the goal.
    depth: W,
}

// Order bounds by amount, then by the witness start's cell index.
trait Pack: Word {
    type Key: Copy + Ord;
    fn key(amount: usize, index: usize) -> Self::Key;
    fn open(key: Self::Key) -> (usize, usize);
}

// Sign extension recovers both small deltas and headroom near usize::MAX.
impl Pack for u32 {
    type Key = u64;
    #[inline(always)]
    fn key(amount: usize, index: usize) -> u64 {
        u64::from(amount as u32) << 32 | u64::from(index as u32)
    }
    #[inline(always)]
    fn open(key: u64) -> (usize, usize) {
        ((key >> 32) as i32 as usize, key as u32 as usize)
    }
}

impl Pack for usize {
    type Key = (usize, usize);
    #[inline(always)]
    fn key(amount: usize, index: usize) -> (usize, usize) {
        (amount, index)
    }
    #[inline(always)]
    fn open(key: (usize, usize)) -> (usize, usize) {
        key
    }
}

impl<W: Pack> Tree<W> {
    fn id(&self, cell: Point) -> usize {
        self.ids[cell.y * self.stride + cell.x].get()
    }

    fn point(&self, cell: usize) -> Point {
        Point::new(cell % self.stride, cell / self.stride)
    }

    // Changing an absent start's own toll cannot make its route affordable:
    // the start is free, and no representable route enters that cell.
    #[inline(always)]
    fn limits(&self, id: usize) -> Limits {
        if id >= self.nodes.len() {
            return Limits::FREE;
        }
        Limits {
            raise: W::open(self.limits[2 * id + RAISE]),
            cut: W::open(self.limits[2 * id + CUT]),
        }
    }

    fn price(&self, start: Point, door: usize) -> Option<(usize, bool)> {
        let start = self.id(start);
        let node = self.nodes.get(start)?;
        // Only strict descendants pay to enter the door.
        let pays = door < start && start < self.ends[door].get();
        Some((node.cost.get(), pays))
    }

    fn steps(&self, start: Point) -> Vec<Point> {
        let mut id = self.id(start);
        let mut steps = Vec::with_capacity(self.nodes[id].depth.get());
        loop {
            let Node { parent, cell, .. } = self.nodes[id];
            steps.push(self.point(cell.get()));
            if parent.get() == id {
                return steps;
            }
            id = parent.get();
        }
    }
}

// Inclusive amount of movement, and a start that changes beyond it. Use deltas
// throughout construction: the same bound can cover cells with different tolls.
#[derive(Clone, Copy)]
struct Limits {
    raise: (usize, usize),
    cut: (usize, usize),
}

impl Limits {
    const FREE: Self = Self {
        raise: (usize::MAX, 0),
        cut: (usize::MAX, 0),
    };
}

/// Inclusive range of route-preserving entry tolls for one open cell.
pub struct TollSlider<'a> {
    routes: &'a Routes<'a>,
    door: usize,
    old: usize,
    limits: Limits,
}

/// An accepted proposal borrowing the prepared [`TollWindows`], not the slider.
/// The start is free even when its own toll changes. An exact `usize::MAX`
/// price is valid; disconnection and higher minimum prices both mean absence.
pub struct TollPreview<'a> {
    routes: &'a Routes<'a>,
    door: usize,
    old: usize,
    toll: usize,
}

impl Routes<'_> {
    #[inline(always)]
    fn start(&self, (_, cell): (usize, usize)) -> Point {
        each!(&self.index, tree => tree.point(cell))
    }
}

impl<'a> TollSlider<'a> {
    /// Inclusive positive tolls preserving all starts' steps or absence.
    #[inline(always)]
    #[must_use]
    pub fn prices(&self) -> RangeInclusive<usize> {
        let old = self.old;
        old.saturating_sub(self.limits.cut.0).max(1)..=old.saturating_add(self.limits.raise.0)
    }

    /// Try an absolute entry toll without changing the map.
    ///
    /// # Errors
    /// Outside [`Self::prices`], returns one start whose steps or route availability
    /// would change. It need not be the first affected start. Search the edited
    /// map for a replacement route, even if the old and new costs are equal.
    #[inline(always)]
    pub fn preview(&self, toll: NonZeroUsize) -> Result<TollPreview<'a>, Point> {
        let prices = self.prices();
        if toll.get() < *prices.start() {
            return Err(self.routes.start(self.limits.cut));
        }
        if toll.get() > *prices.end() {
            return Err(self.routes.start(self.limits.raise));
        }
        Ok(TollPreview {
            routes: self.routes,
            door: self.door,
            old: self.old,
            toll: toll.get(),
        })
    }
}

impl TollPreview<'_> {
    /// Returns the new cost without building a path, or `Ok(None)` if no
    /// representable route exists.
    ///
    /// # Errors
    /// Rejects a blocked or out-of-bounds start.
    #[inline(always)]
    pub fn price(&self, start: Point) -> Result<Option<usize>, GridSearchError> {
        if !self.routes.grid.is_walkable(start) {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        let price = each!(&self.routes.index, tree => tree.price(start, self.door));
        Ok(price.map(|(cost, pays)| {
            if pays {
                // The upper bound already proved this sum fits.
                cost - self.old + self.toll
            } else {
                cost
            }
        }))
    }

    /// Returns the unchanged A* steps and new cost as an owned path, or
    /// `Ok(None)` if no representable route exists.
    ///
    /// # Errors
    /// Rejects a blocked or out-of-bounds start.
    pub fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        let Some(price) = self.price(start)? else {
            return Ok(None);
        };
        let steps = each!(&self.routes.index, tree => tree.steps(start));
        Ok(Some(Path::from_steps_with_cost(steps, price).unwrap()))
    }
}

// Ancestor and tie data used only during construction.
#[derive(Clone, Copy)]
struct Up<W> {
    // The parent, or the result of two equal-length jumps from the parent.
    jump: W,
    // Remaining cost minus Manhattan distance. This cannot decrease in
    // reverse because every entry toll is at least one.
    lag: W,
    // Remaining cost plus entry toll, modulo the word size.
    offer: W,
    // Previous node at this depth in depth-first order.
    before: W,
}

type Links<'a, W> = (&'a [Node<W>], &'a [Up<W>]);

// The way from the goal to the current node, by depth.
struct Trail<W> {
    ids: Vec<W>,
    lags: Vec<W>,
    // First component: run ID by depth. Second: last depth by run ID.
    runs: Vec<(W, W)>,
}

// Each bound is addressed by 2 * node ID + side.
const RAISE: usize = 0;
const CUT: usize = 1;

// One bound along an ancestor chain, including `from` but excluding `end`.
#[derive(Clone, Copy)]
struct Reach<W: Pack> {
    from: W,
    end: W,
    key: W::Key,
}

// Propagation switches to ancestor jumps after this many single steps.
const STEPS: usize = 32;

const BATCH: usize = 64;

struct Build<W: Pack> {
    stride: usize,
    ids: Vec<W>,
    nodes: Vec<Node<W>>,
    // Jump target by depth, then reused for subtree ends.
    jumps: Vec<W>,
    ups: Vec<Up<W>>,
    reaches: Reaches<W>,
}

// Pending bounds over ancestor chains, grouped by direction of the toll change.
struct Reaches<W: Pack> {
    keys: Vec<W::Key>,
    ends: Vec<W>,
    waiting: [Reach<W>; BATCH],
    count: usize,
    // A positive price cannot undercut a unit toll.
    cuts: bool,
    // Per side, store separate bounds for one node and for its entire jump.
    spill: [Vec<[W::Key; 2]>; 2],
}

impl<W: Pack> Reaches<W> {
    fn new(nodes: usize, cuts: bool) -> Self {
        let (zero, free) = (W::pack(0), W::key(usize::MAX, 0));
        let none = Reach {
            from: zero,
            end: zero,
            key: free,
        };
        Self {
            keys: vec![free; 2 * nodes],
            ends: (0..2 * nodes).map(W::pack).collect(),
            waiting: [none; BATCH],
            count: 0,
            cuts,
            spill: [const { Vec::new() }; 2],
        }
    }

    // Keep the tighter bound where two ranges overlap. Only the uncovered
    // tail of the looser bound needs further propagation.
    #[inline(always)]
    fn step(&mut self, Reach { from, end, key }: Reach<W>) -> (Reach<W>, bool) {
        let (old, till) = (&mut self.keys[from.get()], &mut self.ends[from.get()]);
        let tighter = key < *old;
        let looser = Reach {
            key: select_unpredictable(tighter, *old, key),
            end: select_unpredictable(tighter, *till, end),
            from: select_unpredictable(tighter, end, *till),
        };
        *old = select_unpredictable(tighter, key, *old);
        *till = looser.from;
        (looser, looser.end < looser.from)
    }

    // Queue an inclusive bound from `from` up to but not including `end`.
    #[inline(always)]
    fn limit(&mut self, tree: Links<'_, W>, side: usize, from: W, end: W, key: W::Key) {
        if from == end || (side == CUT && !self.cuts) {
            return;
        }
        let [from, end] = [from, end].map(|id| W::pack(2 * id.get() + side));
        let (next, more) = self.step(Reach { from, end, key });
        if !self.cuts && !more {
            return;
        }
        self.waiting[self.count] = next;
        self.count += usize::from(more);
        if self.count == BATCH {
            self.settle(tree);
        }
    }

    // Combining bounds by minimum makes the batch order irrelevant.
    #[inline(never)]
    fn settle(&mut self, tree: Links<'_, W>) {
        for _ in 0..STEPS {
            let mut left = 0;
            for at in 0..self.count {
                let (next, more) = self.step(self.waiting[at]);
                self.waiting[left] = next;
                left += usize::from(more);
            }
            self.count = left;
            if left == 0 {
                return;
            }
        }
        for at in 0..std::mem::take(&mut self.count) {
            self.jump(tree, self.waiting[at]);
        }
    }

    #[cold]
    #[inline(never)]
    fn jump(&mut self, (nodes, ups): Links<'_, W>, Reach { from, end, key }: Reach<W>) {
        let (mut i, side, end) = (from.get() / 2, from.get() % 2, end.get() / 2);
        let spill = &mut self.spill[side];
        if spill.is_empty() {
            *spill = vec![[W::key(usize::MAX, 0); 2]; nodes.len()];
        }
        while i != end {
            let jump = ups[i].jump.get();
            let whole = jump >= end;
            let old = &mut spill[i][usize::from(whole)];
            *old = key.min(*old);
            i = if whole { jump } else { nodes[i].parent.get() };
        }
    }

    // Expand jump bounds in reverse depth-first order, before their ancestors.
    fn finish(self, (nodes, ups): Links<'_, W>) -> Vec<W::Key> {
        let mut keys = self.keys;
        for (side, mut spill) in self.spill.into_iter().enumerate() {
            for i in (0..spill.len()).rev() {
                let (parent, jump) = (nodes[i].parent, ups[i].jump);
                let [alone, whole] = spill[i];
                let old = &mut keys[2 * i + side];
                *old = alone.min(whole).min(*old);
                if jump != parent {
                    // The jump covers as much as the parent's and the one after that.
                    for part in [parent, ups[parent.get()].jump] {
                        let old = &mut spill[part.get()][1];
                        *old = whole.min(*old);
                    }
                }
            }
        }
        keys
    }
}

impl<W: Pack> Build<W> {
    fn new(grid: &Grid, goal: Point, Arrows { stride, codes }: Arrows) -> Self {
        let (width, tolls) = (grid.width(), grid.traversal_costs());
        // In a narrow tree every connected start has a representable route.
        // Only wide trees need to check whether a cut restores an absent route.
        let size = if W::SPARE && grid.is_all_open() {
            grid.cell_count()
        } else {
            codes
                .iter()
                .filter(|&&code| !matches!(code & ARROW, BLOCKED | UNSEEN))
                .count()
        };
        let absent = !W::SPARE && codes.iter().any(|code| code & ARROW == UNSEEN);
        let (zero, none) = (W::pack(0), W::pack(usize::MAX));
        let root = goal.y * stride + goal.x;
        let mut ids = vec![none; codes.len()];
        let mut nodes = Vec::with_capacity(size);
        let mut ups = Vec::with_capacity(size);
        let mut offsets = [0; 16];
        offsets[usize::from(LEFT)] = usize::MAX;
        offsets[usize::from(RIGHT)] = 1;
        offsets[usize::from(UP)] = stride.wrapping_neg();
        offsets[usize::from(DOWN)] = stride;
        ids[root] = zero;
        nodes.push(Node {
            parent: zero,
            cell: W::pack(root),
            cost: zero,
            depth: W::pack(1),
        });
        ups.push(Up {
            jump: zero,
            lag: zero,
            offer: W::pack(tolls[goal.y * width + goal.x]),
            before: zero,
        });
        // At most size - 1 cells wait, plus four slots for the next neighbors.
        let mut stack = vec![(zero, zero); (size + 3).min(64)];
        let mut waiting = 0;
        // Shallower entries are the current node's ancestors in depth-first order.
        let mut latest = vec![zero; size.min(64)];
        let mut jumps = Vec::with_capacity(size);
        jumps.push(zero);
        let (mut cell, mut y) = (root, goal.y);
        loop {
            if stack.len() < waiting + 4 {
                stack.resize(2 * stack.len(), (zero, zero));
            }
            let next = &mut stack[waiting..waiting + 4];
            let mut count = 0;
            for (cell, y, arrow) in [
                (cell.wrapping_sub(stride), y.wrapping_sub(1), DOWN),
                (cell.wrapping_sub(1), y, RIGHT),
                (cell + 1, y, LEFT),
                (cell + stride, y + 1, UP),
            ] {
                next[count & 3] = (W::pack(cell), W::pack(y));
                count += usize::from(codes.get(cell).is_some_and(|code| code & ARROW == arrow));
            }
            waiting += count;
            if waiting == 0 {
                break;
            }
            waiting -= 1;
            (cell, y) = (stack[waiting].0.get(), stack[waiting].1.get());
            let above = offsets[usize::from(codes[cell] & ARROW)];
            let parent = ids[cell.wrapping_add(above)];
            let node: Node<W> = nodes[parent.get()];
            let up: Up<W> = ups[parent.get()];
            let x = cell - y * stride;
            let cost = up.offer.get();
            let h = x.abs_diff(goal.x) + y.abs_diff(goal.y);
            let (id, lag) = (W::pack(nodes.len()), W::pack(cost - h));
            ids[cell] = id;
            let at = node.depth.get();
            if at == jumps.len() {
                // Two jumps of equal length make one. Their lengths depend only on depth.
                let a = jumps[at - 1].get();
                let b = jumps[a].get();
                jumps.push(W::pack(if at - 1 - a == a - b { b } else { at - 1 }));
                if at == latest.len() {
                    latest.resize(2 * at, zero);
                }
            }
            nodes.push(Node {
                parent,
                cell: W::pack(cell),
                cost: up.offer,
                depth: W::pack(at + 1),
            });
            ups.push(Up {
                jump: latest[jumps[at].get()],
                lag,
                offer: W::pack(cost.wrapping_add(tolls[y * width + x])),
                before: std::mem::replace(&mut latest[at], id),
            });
        }
        drop((stack, latest, codes));
        let mut build = Self {
            stride,
            ids,
            nodes,
            jumps,
            ups,
            reaches: Reaches::new(size, !grid.is_unit_cost()),
        };
        build.neighbors();
        if absent {
            build.absent(grid);
        }
        build.reaches.settle((&build.nodes, &build.ups));
        build
    }

    // Finds all neighbors on the tree without an arrow between them, from the later node.
    #[inline(never)]
    fn neighbors(&mut self) {
        let depth = self.jumps.len();
        let zero = W::pack(0);
        let mut trail = Trail {
            ids: vec![zero; depth],
            lags: vec![zero; depth],
            runs: vec![(zero, zero); depth],
        };
        let mut top = 1;
        for i in 1..self.nodes.len() {
            let id = W::pack(i);
            let node = self.nodes[i];
            let at = node.depth.get() - 1;
            let lag = self.ups[i].lag;
            let new = usize::from(lag != trail.lags[at - 1]);
            let run = trail.runs[at - 1].0.get() + new;
            trail.runs[run - new].1 = W::pack(at - new);
            trail.runs[run].1 = W::pack(at);
            trail.runs[at].0 = W::pack(run);
            trail.lags[at] = lag;
            trail.ids[at] = id;
            let (cell, stride) = (node.cell.get(), self.stride);
            let (mut others, mut count) = ([zero; 4], 0);
            for next in [
                cell.wrapping_sub(stride),
                cell.wrapping_sub(1),
                cell + 1,
                cell + stride,
            ] {
                let other = self.ids.get(next).copied().unwrap_or(id);
                others[count & 3] = other;
                count += usize::from((other < id) & (other != node.parent));
            }
            for &other in others.iter().take(count) {
                // Nearby edges often cross between the same two branches. Check the last
                // split depth against the current trail before searching it again.
                if top > at || other < trail.ids[top - 1] || other >= trail.ids[top] {
                    top = trail.ids[..at].partition_point(|&id| id <= other);
                }
                self.pair(&trail, other, at, top);
            }
        }
    }

    // A newly representable route must cross from an absent cell into the tree.
    // A cut that brings its cost down to exactly usize::MAX changes availability.
    #[cold]
    #[inline(never)]
    fn absent(&mut self, grid: &Grid) {
        for (i, &cell) in grid.cells().iter().enumerate() {
            let point = grid.point_from_index(i);
            let i = point.y * self.stride + point.x;
            if cell == Cell::Blocked || self.ids[i].get() < self.nodes.len() {
                continue;
            }
            grid.for_each_neighbor4(point, |next, _| {
                let u = self.ids[next.y * self.stride + next.x];
                if let Some(up) = self.ups.get(u.get()) {
                    // The offer overflowed by construction. Its wrapped value is
                    // the largest cut that still leaves the sum above usize::MAX.
                    let key = W::key(up.offer.get(), i);
                    let tree = (&self.nodes[..], &self.ups[..]);
                    self.reaches.limit(tree, CUT, u, W::pack(0), key);
                    let root = &mut self.reaches.keys[CUT];
                    *root = key.min(*root);
                }
            });
        }
    }

    // Find the nearest ancestor (possibly `id`) whose lag is at most `limit`.
    #[inline(always)]
    fn sink(&self, mut id: W, limit: W) -> W {
        while self.ups[id.get()].lag > limit {
            let jump = self.ups[id.get()].jump;
            let far = self.ups[jump.get()].lag > limit;
            id = select_unpredictable(far, jump, self.nodes[id.get()].parent);
        }
        id
    }

    // At tied cost U the A* key is (U - lag, h, index). The worst differing
    // key has the smallest lag, then the largest Manhattan distance h and
    // cell index. `rank` packs the two tie-breakers after comparing lag.
    #[inline(always)]
    fn rank(&self, id: W) -> W::Key {
        let node = &self.nodes[id.get()];
        W::key(
            node.cost.get() - self.ups[id.get()].lag.get(),
            node.cell.get(),
        )
    }

    // Extra cost of taking the exit through `v`. Changing one positive toll
    // to another can close a gap of at most usize::MAX - 1.
    #[inline(always)]
    fn slack(&self, u: W, v: W) -> Option<usize> {
        let cost = self.nodes[u.get()].cost.get();
        let (entry, offer) = (self.nodes[v.get()].cost, self.ups[v.get()].offer);
        let r = offer.get().wrapping_sub(cost);
        if W::SPARE {
            return Some(r);
        }
        let carry = offer < entry;
        (!(carry & (offer.get() >= cost)) & (r != usize::MAX)).then_some(r)
    }

    // A non-tree edge creates a competing route in each direction. Raising
    // a toll on the chosen branch or cutting one on the rival branch can
    // close the cost gap. The common suffix cancels from both comparisons.
    #[inline(always)]
    fn pair(&mut self, trail: &Trail<W>, v: W, at: usize, top: usize) {
        let Self {
            ref nodes, ref ups, ..
        } = *self;
        let tree = (&nodes[..], &ups[..]);
        let u = trail.ids[at];
        // `end` is the common ancestor. The earlier branch's child of `end`
        // precedes this branch's child in depth-first order.
        let end = trail.ids[top - 1];
        let mut last = ups[trail.ids[top].get()].before;
        while last > v {
            last = ups[last.get()].before;
        }
        let (lag, other) = (trail.lags[top], ups[last.get()].lag);
        // The deepest node of the minimum-lag run has the worst key. Keep
        // a second candidate excluding `v` for the case where `v` is the start.
        let deep = trail.runs[trail.runs[top].0.get()].1.get();
        let Node { parent, cell, .. } = nodes[v.get()];
        let same = ups[v.get()].lag == other;
        let rival = if same {
            parent
        } else if ups[last.get()].offer.get() != nodes[last.get()].cost.get().wrapping_add(1) {
            // Lag strictly increases past a non-unit toll.
            last
        } else {
            self.sink(parent, other)
        };
        let mine = self.rank(trail.ids[deep]);
        let theirs = self.rank(select_unpredictable(same, v, rival));
        let tied = lag == other;
        let (start, base) = (nodes[u.get()].cell, trail.ids[at - 1]);
        // Only nodes strictly before the edited cell pay its changed toll.
        // Each branch therefore splits into ranges where equality at the
        // cost gap either changes the A* winner (tight) or preserves it (loose).
        let (raise, cut, r, who);
        if (lag < other) | (tied & (mine > theirs)) {
            if v != last
                && let Some(r) = self.slack(v, u)
            {
                let key = W::key(r, cell.get());
                self.reaches.limit(tree, RAISE, parent, end, key);
                self.reaches.limit(tree, CUT, u, end, key);
            }
            if at == top {
                return;
            }
            let Some(slack) = self.slack(u, v) else {
                return;
            };
            // `u` itself is not on the branch it would leave.
            let deep = deep.min(at - 1);
            let worst = self.rank(trail.ids[deep]);
            let (mut raised, mut lowered) = (if tied { base } else { end }, v);
            if !tied | (worst > theirs) {
                if tied {
                    // A raise increases lag before the door, improving those
                    // keys. The worst key is at the door or beyond it.
                    let i = deep - (W::open(worst).0 - W::open(theirs).0);
                    raised = trail.ids[i - usize::from(self.rank(trail.ids[i]) > theirs)];
                }
                if self.reaches.cuts {
                    // A cut reduces lag before the door. Find where the rival
                    // branch would first lose the tie.
                    let bound = W::pack(lag.get().saturating_add(slack));
                    let mut node = self.sink(v, bound);
                    if ups[node.get()].lag == bound && self.rank(node) < worst {
                        node = self.sink(node, W::pack(bound.get() - 1));
                    }
                    lowered = if node > end {
                        nodes[node.get()].parent
                    } else {
                        end
                    };
                }
            }
            (raise, cut, r, who) = ((base, raised), (v, lowered), slack, start);
        } else {
            if at != top
                && let Some(r) = self.slack(u, v)
            {
                let key = W::key(r, start.get());
                self.reaches.limit(tree, RAISE, base, end, key);
                self.reaches.limit(tree, CUT, v, end, key);
            }
            if v == last {
                return;
            }
            let Some(slack) = self.slack(v, u) else {
                return;
            };
            let worst = self.rank(rival);
            let (mut raised, mut lowered) = (if tied { parent } else { end }, u);
            if !tied | (worst > mine) {
                if tied {
                    let mut node = rival;
                    let depth =
                        nodes[node.get()].depth.get() - (W::open(worst).0 - W::open(mine).0);
                    while nodes[node.get()].depth.get() > depth {
                        let jump = ups[node.get()].jump;
                        let far = nodes[jump.get()].depth.get() >= depth;
                        node = select_unpredictable(far, jump, nodes[node.get()].parent);
                    }
                    let past = self.rank(node) > mine;
                    raised = select_unpredictable(past, nodes[node.get()].parent, node);
                }
                if self.reaches.cuts {
                    let bound = W::pack(other.get().saturating_add(slack));
                    let mut i = trail.lags[..=at].partition_point(|&lag| lag <= bound) - 1;
                    if (trail.lags[i] == bound) & (self.rank(trail.ids[i]) < worst) {
                        i = trail.runs[trail.runs[i].0.get() - 1].1.get();
                    }
                    lowered = trail.ids[i.max(top) - 1];
                }
            }
            (raise, cut, r, who) = ((parent, raised), (u, lowered), slack, cell);
        }
        let (tight, loose) = (W::key(r.wrapping_sub(1), who.get()), W::key(r, who.get()));
        self.reaches.limit(tree, RAISE, raise.0, raise.1, tight);
        self.reaches.limit(tree, RAISE, raise.1, end, loose);
        self.reaches.limit(tree, CUT, cut.0, cut.1, tight);
        self.reaches.limit(tree, CUT, cut.1, end, loose);
    }

    // Propagate bounds to ancestors while computing exclusive subtree ends.
    fn finish(self) -> Tree<W> {
        let Self {
            stride,
            ids,
            nodes,
            jumps,
            ups,
            mut reaches,
        } = self;
        let tree = (&nodes[..], &ups[..]);
        let free = W::key(usize::MAX, 0);
        // A raise must fit even for the most expensive start that pays the
        // toll. Track the minimum remaining headroom among strict descendants.
        let mut dearest = vec![free; jumps.len() + 2];
        let mut ends = jumps;
        ends.clear();
        ends.extend((1..=nodes.len()).map(W::pack));
        for i in (1..nodes.len()).rev() {
            let Node {
                parent,
                cell,
                cost,
                depth,
            } = nodes[i];
            let end = ends[i];
            let above = &mut ends[parent.get()];
            *above = end.max(*above);
            for side in [RAISE, CUT] {
                let (at, parent) = (2 * i + side, W::pack(2 * parent.get() + side));
                let (key, end) = (reaches.keys[at], reaches.ends[at]);
                if end >= parent {
                    continue;
                }
                let mut next = Reach {
                    from: parent,
                    end,
                    key,
                };
                let mut more = true;
                for _ in 0..STEPS {
                    (next, more) = reaches.step(next);
                    if !more {
                        break;
                    }
                }
                if more {
                    reaches.jump(tree, next);
                }
            }
            let below = std::mem::replace(&mut dearest[depth.get() + 1], free);
            let limit = &mut reaches.keys[2 * i + RAISE];
            *limit = below.min(*limit);
            let own = W::key(usize::MAX - cost.get(), cell.get());
            let level = &mut dearest[depth.get()];
            *level = below.min(own).min(*level);
        }
        reaches.keys[RAISE] = reaches.keys[RAISE].min(dearest[2]);
        Tree {
            stride,
            ids,
            ends,
            limits: reaches.finish(tree),
            nodes,
        }
    }
}

impl<'g> TollWindows<'g> {
    /// Computes the toll windows for one goal on the borrowed grid.
    ///
    /// # Errors
    /// Rejects a blocked or out-of-bounds goal.
    pub fn new(grid: &'g Grid, goal: Point) -> Result<Self, GridSearchError> {
        let arrows = CanonicalAStarField::new(grid, goal)?.arrows;
        // Narrow keys must fit both route costs and signed headroom deltas.
        let bound = arrows.codes.len().checked_mul(grid.max_assigned_cost());
        let index = if bound.is_some_and(|bound| bound <= i32::MAX as usize) {
            Index::Narrow(Build::new(grid, goal, arrows).finish())
        } else {
            Index::Wide(Build::new(grid, goal, arrows).finish())
        };
        Ok(Self {
            routes: Routes { grid, index },
        })
    }

    /// Select any open cell, including the goal or a disconnected cell.
    /// Returns `None` for blocked and out-of-bounds cells.
    #[inline(always)]
    #[must_use]
    pub fn slider(&self, door: Point) -> Option<TollSlider<'_>> {
        let old = self.routes.grid.traversal_cost(door)?;
        let door = each!(&self.routes.index, tree => tree.id(door));
        Some(TollSlider {
            routes: &self.routes,
            door,
            old,
            limits: each!(&self.routes.index, tree => tree.limits(door)),
        })
    }
}

#[cfg(test)]
mod tests;
