//! Four-connected Dijkstra search with row-major ties within each cost layer.
//!
//! All edges into a cell charge its [entry cost](crate::Grid::traversal_cost).
//! The first visited predecessor therefore fixes a cell's parent, even if
//! the cell itself waits several layers before its visit.
//!
//! # Examples
//!
//! ```
//! use condor_grid::{Dijkstra, Grid, Pathfinder, Point, SearchRequest};
//!
//! let grid = Grid::new(5, 1).expect("grid dimensions are valid");
//! let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
//! let result = Dijkstra.search(&grid, request).expect("endpoints are walkable");
//! assert!(result.is_found());
//! assert_eq!(result.cost(), Some(4));
//! ```
use std::{
    cmp::{Ordering, Reverse},
    collections::BinaryHeap,
    ops::{ControlFlow, Range},
};

use super::{
    bfs::{Parent, append_ancestors, bfs_stride, check_first_expansion},
    jps_cardinal::{manhattan_distance, straight_path},
};
use crate::{
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{BudgetWatch, Pathfinder, SearchBudget, SearchRequest, SearchResult},
};

/// Finds the least total entry cost on a four-connected grid without a heuristic.
///
/// The start is free. Equal-cost visits follow row-major order, including ties
/// between unit steps and more expensive steps queued from earlier layers.
/// Visits count through the goal, which succeeds on the last allowed visit.
/// A total of `usize::MAX` is valid; steps that exceed it are skipped.
#[derive(Debug, Default, Clone, Copy)]
pub struct Dijkstra;

#[derive(Clone, Copy, PartialEq, Eq)]
struct DistanceEntry {
    distance: usize,
    index: usize,
}

impl Ord for DistanceEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare distance then row-major index without narrowing either.
        let rank = |e: &Self| ((e.distance as u128) << usize::BITS) | e.index as u128;
        rank(other).cmp(&rank(self))
    }
}

impl PartialOrd for DistanceEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Queues non-unit steps by total cost. Steps up to 64 can use circular
/// buckets; larger steps always use a heap. The caller merges ties from
/// both sources with unit steps before visiting cells in row-major order.
struct Deferred {
    // Buckets use absolute distance modulo a power of two. Bit i of
    // `occupied` refers instead to distance `cost + i + 1`.
    buckets: Vec<Vec<usize>>,
    occupied: u64,
    packed: BinaryHeap<Reverse<u64>>,
    full: BinaryHeap<DistanceEntry>,
    packable_grid: bool,
    // Minimum combined heap length before the first bucket allocation.
    heap_first: usize,
}

impl Deferred {
    fn new(cell_count: usize, heap_first: usize) -> Self {
        Self {
            buckets: Vec::new(),
            occupied: 0,
            packed: BinaryHeap::new(),
            full: BinaryHeap::new(),
            packable_grid: u32::try_from(cell_count).is_ok(),
            heap_first,
        }
    }

    fn push(&mut self, entry: DistanceEntry, step: usize) {
        if step <= u64::BITS as usize
            && (!self.buckets.is_empty() || self.packed.len() + self.full.len() >= self.heap_first)
        {
            if step > self.buckets.len() {
                self.grow_buckets(entry.distance - step, step);
            }
            let slot = entry.distance & (self.buckets.len() - 1);
            self.buckets[slot].push(entry.index);
            self.occupied |= 1 << (step - 1);
            return;
        }

        // Use one index width for the whole grid. When both heaps are in
        // use, every full-width distance exceeds every packed distance.
        if self.packable_grid && u32::try_from(entry.distance).is_ok() {
            if self.packed.capacity() == 0 {
                self.packed.reserve(32);
            }
            self.packed.push(Reverse(
                ((entry.distance as u64) << 32) | entry.index as u64,
            ));
        } else {
            self.full.push(entry);
        }
    }

    #[cold]
    fn grow_buckets(&mut self, cost: usize, step: usize) {
        let mut buckets = vec![Vec::new(); step.next_power_of_two()];
        let (old, new) = (self.buckets.len(), buckets.len());
        for distance in (1..=old).map(|step| cost.wrapping_add(step)) {
            buckets[distance & (new - 1)] = std::mem::take(&mut self.buckets[distance & (old - 1)]);
        }
        self.buckets = buckets;
    }

    fn advance_buckets(&mut self, cost: usize, next: &mut Vec<usize>) -> Option<usize> {
        // Stop at an earlier unit or heap visit, including an unfinished
        // heap-only layer (advance zero). Skip empty distances in one go.
        let nearest = self.occupied.trailing_zeros() as usize + 1;
        let mut advance = if next.is_empty() { nearest } else { 1 };
        if let Some(distance) = self.heap_distance() {
            advance = advance.min(distance - cost);
        }
        self.occupied = self.occupied.checked_shr(advance as u32).unwrap_or(0);
        if advance < nearest {
            return None;
        }

        // The distance was checked when queued, so it can reach but never exceed MAX.
        let distance = cost + advance;
        let slot = distance & (self.buckets.len() - 1);
        next.append(&mut self.buckets[slot]);
        Some(distance)
    }

    fn heap_distance(&self) -> Option<usize> {
        self.packed
            .peek()
            .map(|Reverse(rank)| (rank >> 32) as usize)
            .or_else(|| self.full.peek().map(|entry| entry.distance))
    }

    /// Remaps waiting indices to the whole table without changing row-major order.
    fn rename(&mut self, rename: impl Fn(usize) -> usize) {
        for index in self.buckets.iter_mut().flatten() {
            *index = rename(*index);
        }
        let mut packed = std::mem::take(&mut self.packed).into_vec();
        for Reverse(rank) in &mut packed {
            let index = rename(*rank as u32 as usize);
            *rank = (*rank >> 32 << 32) | index as u64;
        }
        self.packed = packed.into();
        let mut full = std::mem::take(&mut self.full).into_vec();
        for entry in &mut full {
            entry.index = rename(entry.index);
        }
        self.full = full.into();
    }

    fn pop_heap(&mut self) -> Option<DistanceEntry> {
        self.packed
            .pop()
            .map(|Reverse(rank)| DistanceEntry {
                distance: (rank >> 32) as usize,
                index: rank as u32 as usize,
            })
            .or_else(|| self.full.pop())
    }
}

/// Parents for the whole grid, or only for the cells within `reach` rows and
/// columns of the start. Laid out like BFS's: a blocked gap between rows stops
/// horizontal steps from wrapping.
struct Table {
    parents: Vec<Parent>,
    start: Point,
    reach: usize,
    // The covered part of the grid.
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    stride: usize,
    // Rows up to this far from the start have their walls in `parents`.
    depth: usize,
}

impl Table {
    const WHOLE: usize = usize::MAX;

    fn whole(grid: &Grid, start: Point) -> Self {
        Self {
            parents: Parent::for_bfs(grid, start.y),
            start,
            reach: Self::WHOLE,
            left: 0,
            top: 0,
            width: grid.width(),
            height: grid.height(),
            stride: bfs_stride(grid),
            depth: 0,
        }
        .rooted()
    }

    fn near(grid: &Grid, start: Point, reach: usize) -> Self {
        let (left, top) = (start.x.saturating_sub(reach), start.y.saturating_sub(reach));
        let width = grid.width().min(start.x + reach + 1) - left;
        let height = grid.height().min(start.y + reach + 1) - top;
        let stride = width + 1;
        let mut table = Self {
            parents: vec![Parent::Unseen; stride * height],
            start,
            reach,
            left,
            top,
            width,
            height,
            stride,
            depth: 0,
        };
        table.prepare_row(grid, start.y - top);
        table.rooted()
    }

    fn rooted(mut self) -> Self {
        let start = self.index(self.start);
        self.parents[start] = Parent::Root;
        self
    }

    fn layers(&self) -> (Vec<usize>, Vec<usize>) {
        let capacity = self.width.min(self.height).max(4);
        let mut current = Vec::with_capacity(capacity);
        current.push(self.index(self.start));
        (current, Vec::with_capacity(capacity))
    }

    /// Extends the table to the whole grid. Backstep directions remain valid;
    /// the caller must remap queued indices with the returned function.
    #[cold]
    fn grow(self, grid: &Grid) -> (Self, impl Fn(usize) -> usize) {
        let mut whole = Self::whole(grid, self.start);
        while whole.depth < self.depth {
            whole.prepare_rows(grid);
        }
        let first = whole.index(Point::new(self.left, self.top));
        for row in 0..self.height {
            if (self.top + row).abs_diff(self.start.y) <= self.depth {
                let (from, to) = (row * self.stride, first + row * whole.stride);
                whole.parents[to..to + self.width]
                    .copy_from_slice(&self.parents[from..from + self.width]);
            }
        }
        let (from, to) = (self.stride, whole.stride);
        (whole, move |index| first + index / from * to + index % from)
    }

    fn found(&self, goal: Point, cost: usize, visited_nodes: usize) -> SearchResult {
        let mut steps = Vec::with_capacity(manhattan_distance(self.start, goal) + 1);
        steps.push(goal);
        append_ancestors(self.stride, &self.parents, self.index(goal), &mut steps);
        steps.reverse();
        crate::search::found(
            Path::from_steps_with_cost(steps, cost).expect("path contains at least one point"),
            visited_nodes,
        )
    }

    fn index(&self, point: Point) -> usize {
        (point.y - self.top) * self.stride + point.x - self.left
    }

    /// At the reach boundary, an in-bounds neighbor may lie outside the table.
    fn cuts(&self, index: usize) -> bool {
        let (x, y) = (index % self.stride, index / self.stride);
        (self.left + x).abs_diff(self.start.x) == self.reach
            || (self.top + y).abs_diff(self.start.y) == self.reach
    }

    /// Folds the next row's walls on either side of the start into `parents`.
    /// Returns the indices whose vertical neighbors are now prepared.
    #[inline]
    fn prepare_rows(&mut self, grid: &Grid) -> Range<usize> {
        self.depth += 1;
        let (row, depth) = (self.start.y - self.top, self.depth);
        if self.reach == Self::WHOLE {
            Parent::prepare_layer(grid, &mut self.parents, row, depth);
        } else {
            if depth <= row {
                self.prepare_row(grid, row - depth);
            }
            if row + depth < self.height {
                self.prepare_row(grid, row + depth);
            }
        }
        let end = (row + depth).min(self.height);
        (row + 1).saturating_sub(depth) * self.stride..end * self.stride
    }

    fn prepare_row(&mut self, grid: &Grid, row: usize) {
        let cells = &grid.row(self.top + row)[self.left..self.left + self.width];
        let parents = &mut self.parents[row * self.stride..(row + 1) * self.stride];
        parents[self.width] = Parent::Blocked;
        for (parent, cell) in parents.iter_mut().zip(cells) {
            *parent = match cell {
                Cell::Open => Parent::Unseen,
                Cell::Blocked => Parent::Blocked,
            };
        }
    }
}

/// Weighted search state carried across a change of parent-table stride.
struct Search {
    table: Table,
    // Only the current layer is ordered. `next` collects unit steps first.
    current: Vec<usize>,
    next: Vec<usize>,
    later: Deferred,
    cost: usize,
    visited_nodes: usize,
}

impl Search {
    fn new(grid: &Grid, table: Table, heap_first: usize) -> Self {
        let (current, next) = table.layers();
        Self {
            table,
            current,
            next,
            later: Deferred::new(bfs_stride(grid) * grid.height(), heap_first),
            cost: 0,
            visited_nodes: 0,
        }
    }

    fn grow(mut self, grid: &Grid) -> Self {
        let (table, rename) = self.table.grow(grid);
        for index in self.current.iter_mut().chain(&mut self.next) {
            *index = rename(*index);
        }
        self.later.rename(rename);
        Self { table, ..self }
    }

    /// Breaks with the answer, or continues before the first visit that needs
    /// cells outside a `near` table.
    fn run<const WHOLE: bool>(
        self,
        grid: &Grid,
        goal: Point,
        watch: &BudgetWatch,
        check_at: usize,
    ) -> ControlFlow<SearchResult, Self> {
        let Self {
            mut table,
            mut current,
            mut next,
            mut later,
            mut cost,
            mut visited_nodes,
        } = self;
        let stride = table.stride;
        let costs = &grid.traversal_costs()[table.top * grid.width() + table.left..];
        let goal_index = table.index(goal);
        let check = |visited| {
            if visited >= check_at
                && let Err(reason) = watch.check(visited)
            {
                return ControlFlow::Break(Err(crate::search::budget_error(reason)));
            }
            ControlFlow::Continue(())
        };

        let mut inner = 0..0;
        'layers: loop {
            // A parent alone does not place the goal in this layer. Once here,
            // earlier ties consume budget but cannot change the route.
            if table.parents[goal_index] != Parent::Unseen
                && let Some(earlier) = current.iter().position(|&index| index == goal_index)
            {
                for visited in visited_nodes + 1..=visited_nodes + earlier {
                    check(visited)?;
                }
                return ControlFlow::Break(table.found(goal, cost, visited_nodes + earlier + 1));
            }

            if !WHOLE && current.iter().any(|&index| table.cuts(index)) {
                return ControlFlow::Continue(Self {
                    table,
                    current,
                    next,
                    later,
                    cost,
                    visited_nodes,
                });
            }
            // The sorted endpoints bound the rows touched by the whole layer.
            if current[0] < inner.start || current[current.len() - 1] >= inner.end {
                inner = table.prepare_rows(grid);
            }
            let mut expansion = Expansion {
                costs,
                width: grid.width(),
                stride,
                parents: &mut table.parents,
                next: &mut next,
                later: &mut later,
                cost,
            };
            for &index in &current {
                visited_nodes += 1;
                check(visited_nodes)?;
                expansion.expand(index);
            }

            let units = loop {
                let units = next.len();
                if later.occupied != 0
                    && let Some(distance) = later.advance_buckets(cost, &mut next)
                {
                    cost = distance;
                    break units;
                }
                if units > 0 && later.heap_distance() != Some(cost) {
                    cost += 1;
                    break units;
                }

                // A heap-only layer is already ordered. Drain its remaining
                // ties before advancing to any newly discovered unit steps.
                let Some(DistanceEntry { distance, index }) = later.pop_heap() else {
                    return ControlFlow::Break(crate::search::not_found(visited_nodes));
                };
                cost = distance;
                if !WHOLE && table.cuts(index) {
                    // Hand this visit over as a layer of its own.
                    current.clear();
                    current.push(index);
                    continue 'layers;
                }
                visited_nodes += 1;
                if index == goal_index {
                    return ControlFlow::Break(table.found(goal, cost, visited_nodes));
                }
                check(visited_nodes)?;
                if !inner.contains(&index) {
                    inner = table.prepare_rows(grid);
                }
                Expansion {
                    costs,
                    width: grid.width(),
                    stride,
                    parents: &mut table.parents,
                    next: &mut next,
                    later: &mut later,
                    cost,
                }
                .expand(index);
            };

            // Positive costs make the layer complete. Merge all three sources
            // before ordering ties, including large steps from earlier layers.
            while later.heap_distance() == Some(cost) {
                next.push(later.pop_heap().expect("a deferred tie").index);
            }
            current.clear();
            order_layer(&mut next, units, &mut current);
            std::mem::swap(&mut current, &mut next);
        }
    }
}

struct Expansion<'a> {
    // Traversal costs from the table's first cell on, in grid rows.
    costs: &'a [usize],
    width: usize,
    stride: usize,
    parents: &'a mut [Parent],
    next: &'a mut Vec<usize>,
    later: &'a mut Deferred,
    cost: usize,
}

impl Expansion<'_> {
    #[inline(always)]
    fn expand(&mut self, index: usize) {
        let (stride, width) = (self.stride, self.width);
        // Convert a padded table offset to an unpadded grid offset. The
        // grid row can be wider or narrower than the local stride.
        let cell = index.wrapping_add((index / stride).wrapping_mul(width.wrapping_sub(stride)));
        self.visit(
            index.wrapping_sub(stride),
            cell.wrapping_sub(width),
            Parent::Down,
        );
        self.visit(index.wrapping_sub(1), cell.wrapping_sub(1), Parent::Right);
        self.visit(index + 1, cell + 1, Parent::Left);
        self.visit(index + stride, cell + width, Parent::Up);
    }

    #[inline(always)]
    fn visit(&mut self, index: usize, cell: usize, backstep: Parent) {
        let Some(parent @ Parent::Unseen) = self.parents.get_mut(index) else {
            return;
        };
        // All incoming edges charge the same destination cost. The first
        // predecessor visited is the cheapest, so its claim is final even when
        // the step overflows: every later one would overflow too.
        *parent = backstep;
        let step = self.costs[cell];
        if let Some(distance) = self.cost.checked_add(step) {
            if step == 1 {
                self.next.push(index);
            } else {
                self.later.push(DistanceEntry { distance, index }, step);
            }
        }
    }
}

#[inline(never)]
fn expand_unit_layer(
    stride: usize,
    layer: &[usize],
    parents: &mut [Parent],
    next: &mut Vec<usize>,
) {
    for &index in layer {
        let mut visit = |index: usize, backstep| {
            if let Some(parent @ Parent::Unseen) = parents.get_mut(index) {
                *parent = backstep;
                next.push(index);
            }
        };
        visit(index.wrapping_sub(stride), Parent::Down);
        visit(index.wrapping_sub(1), Parent::Right);
        visit(index + 1, Parent::Left);
        visit(index + stride, Parent::Up);
    }
}

impl Pathfinder for Dijkstra {
    fn name(&self) -> &'static str {
        "dijkstra"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        let Some(start_index) = grid.index_of(request.start) else {
            return crate::search::not_found(0);
        };
        let Some(goal_index) = grid.index_of(request.goal) else {
            return crate::search::not_found(0);
        };

        if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
            return crate::search::not_found(0);
        }

        if !grid.is_reachable(request.start, request.goal) {
            return crate::search::not_found(0);
        }

        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        if grid.width() == 1 || grid.height() == 1 {
            return search_line(grid, request, start_index, goal_index);
        }

        check_first_expansion(request.budget)?;
        let distance = manhattan_distance(request.start, request.goal);
        if distance == 1
            && let Some(result) = search_adjacent(grid, request, goal_index)
        {
            return result;
        }

        // The one-eighth cutoff estimates window area, not allocation size.
        // A full window spans `2 * reach + 1` cells per axis before padding.
        let reach = 2 * distance.min(64) + 8;
        let side = |cells: usize| cells.min(2 * reach);
        let near =
            distance <= 64 && 8 * side(grid.width()) * side(grid.height()) <= grid.cell_count();
        let table = if near {
            Table::near(grid, request.start, reach)
        } else {
            Table::whole(grid, request.start)
        };
        if grid.is_unit_cost() {
            return search_unit(grid, request, table);
        }

        let check_at = first_budget_check(request.budget);
        // A short Manhattan distance or small grid delays bucket allocation
        // until enough non-unit steps are waiting in the heaps.
        let heap_first = if distance <= 4 || grid.cell_count() <= 256 {
            32
        } else {
            0
        };
        let mut search = Search::new(grid, table, heap_first);
        let watch = BudgetWatch::start(request.budget);
        if near {
            match search.run::<false>(grid, request.goal, &watch, check_at) {
                ControlFlow::Break(result) => return result,
                ControlFlow::Continue(cut) => search = cut.grow(grid),
            }
        }
        match search.run::<true>(grid, request.goal, &watch, check_at) {
            ControlFlow::Break(result) => result,
            ControlFlow::Continue(_) => unreachable!("nothing lies outside the whole grid"),
        }
    }
}

fn search_unit(grid: &Grid, request: SearchRequest, mut table: Table) -> SearchResult {
    let check_at = first_budget_check(request.budget);
    let (mut current, mut next) = table.layers();
    let mut goal = table.index(request.goal);
    let mut visited_nodes = 0;
    let watch = BudgetWatch::start(request.budget);
    while !current.is_empty() {
        // At unit cost a newly assigned goal is always in the next layer.
        // Charge earlier ties without generating another layer.
        if table.parents[goal] != Parent::Unseen {
            let earlier = current.iter().take_while(|&&index| index != goal);
            let last = visited_nodes + earlier.count();
            for visited in check_at.max(visited_nodes + 1)..=last {
                watch.check(visited).map_err(crate::search::budget_error)?;
            }
            return table.found(request.goal, table.depth, last + 1);
        }

        if table.depth == table.reach {
            let (whole, rename) = table.grow(grid);
            table = whole;
            goal = rename(goal);
            for index in &mut current {
                *index = rename(*index);
            }
        }
        table.prepare_rows(grid);
        if visited_nodes + current.len() < check_at {
            visited_nodes += current.len();
            expand_unit_layer(table.stride, &current, &mut table.parents, &mut next);
        } else {
            // The budget can bind within this layer.
            for cell in current.chunks(1) {
                visited_nodes += 1;
                if visited_nodes >= check_at {
                    watch
                        .check(visited_nodes)
                        .map_err(crate::search::budget_error)?;
                }
                expand_unit_layer(table.stride, cell, &mut table.parents, &mut next);
            }
        }
        if !repair_order(&mut next) {
            next.sort_unstable();
        }
        current.clear();
        std::mem::swap(&mut current, &mut next);
    }
    crate::search::not_found(visited_nodes)
}

/// Answers a step to a neighbor when no other neighbor is cheaper. Only the
/// start and earlier ties come before the goal, and none needs a parent.
fn search_adjacent(grid: &Grid, request: SearchRequest, goal: usize) -> Option<SearchResult> {
    let costs = grid.traversal_costs();
    let cost = costs[goal];
    let (mut earlier, mut cheapest) = (1, true);
    grid.for_each_neighbor4(request.start, |_, index| {
        cheapest &= cost <= costs[index];
        earlier += usize::from(costs[index] == cost && index < goal);
    });
    cheapest.then(|| {
        let watch = BudgetWatch::start(request.budget);
        for visited in first_budget_check(request.budget)..=earlier {
            watch.check(visited).map_err(crate::search::budget_error)?;
        }
        let steps = vec![request.start, request.goal];
        crate::search::found(
            Path::from_steps_with_cost(steps, cost).expect("path contains at least one point"),
            earlier + 1,
        )
    })
}

// Only deadlines can expire before the expansion limit. Keep checking them
// after every non-goal visit, including when both limits are set.
pub(super) fn first_budget_check(budget: SearchBudget) -> usize {
    if budget.max_duration.is_some() {
        1
    } else {
        budget.max_expansions.unwrap_or(usize::MAX)
    }
}

// Each side of the start is a single path with strictly increasing costs.
// Merge the two scans, breaking ties toward the lower index as in the heap.
fn search_line(grid: &Grid, request: SearchRequest, start: usize, goal: usize) -> SearchResult {
    let check_at = first_budget_check(request.budget);
    let watch = BudgetWatch::start(request.budget);
    let step = |cost: &mut usize, index| {
        *cost = cost.checked_add(grid.traversal_cost_at_index(index)?)?;
        Some((*cost, index))
    };
    let mut lower = (0..start).rev().scan(0, step).peekable();
    let mut upper = (start + 1..grid.cell_count()).scan(0, step).peekable();
    let mut visited = 1;
    loop {
        if visited >= check_at {
            watch.check(visited).map_err(crate::search::budget_error)?;
        }
        let next = match (lower.peek(), upper.peek()) {
            (Some(a), Some(b)) if a.0 <= b.0 => lower.next(),
            (_, None) => lower.next(),
            _ => upper.next(),
        };
        let Some((cost, index)) = next else {
            return crate::search::not_found(visited);
        };
        visited += 1;
        if index == goal {
            return crate::search::found(straight_path(request.start, request.goal, cost), visited);
        }
    }
}

// Repair short layers as one run. For longer layers, repair unit and deferred
// runs separately and merge. Either run can trigger a full sort.
fn order_layer(layer: &mut Vec<usize>, units: usize, spare: &mut Vec<usize>) {
    let split = if layer.len() <= 20 { 0 } else { units };
    let (units, deferred) = layer.split_at_mut(split);
    if !repair_order(units) || !repair_order(deferred) {
        layer.sort_unstable();
        return;
    }
    if units.is_empty() || deferred.is_empty() {
        return;
    }
    let (mut units, mut deferred) = (&*units, &*deferred);
    while let (Some(&a), Some(&b)) = (units.first(), deferred.first()) {
        // Each cell is claimed once, so the runs never tie.
        spare.push(a.min(b));
        units = &units[usize::from(a < b)..];
        deferred = &deferred[usize::from(b < a)..];
    }
    spare.extend_from_slice(units);
    spare.extend_from_slice(deferred);
    std::mem::swap(layer, spare);
    spare.clear();
}

/// Returns false after shifting more than `run.len()` entries in total.
/// The partially sorted slice still contains every original index.
fn repair_order(run: &mut [usize]) -> bool {
    let mut moves = run.len();
    let mut last = 0;
    for i in 0..run.len() {
        let index = run[i];
        if index >= last {
            last = index;
            continue;
        }
        let mut j = i;
        while j > 0 && run[j - 1] > index {
            run[j] = run[j - 1];
            j -= 1;
        }
        run[j] = index;
        if i - j > moves {
            return false;
        }
        moves -= i - j;
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::dijkstra::Dijkstra,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn finds_a_shortest_path_through_the_only_gap() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let dijkstra = Dijkstra;
        let result = dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(8)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert!(path.steps().contains(&Point::new(2, 2)));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let dijkstra = Dijkstra;
        let result = dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        );

        assert!(!result.as_ref().expect("valid search request").is_found());
        assert_eq!(result.as_ref().expect("valid search request").cost(), None);
        assert!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
                > 0
        );
    }

    #[test]
    fn prefers_a_cheaper_weighted_detour() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(2, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(3, 1), 5), Ok(()));

        let dijkstra = Dijkstra;
        let result = dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 1), Point::new(4, 1)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(6)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert!(
            path.steps().contains(&Point::new(0, 0)) || path.steps().contains(&Point::new(0, 2))
        );
        assert_eq!(path.cost(), 6);
    }

    #[test]
    fn breaks_ties_by_cell_index_across_different_step_costs() {
        let grid = Grid::try_from_rows([".3.", "..."]).expect("valid grid");
        let start = Point::new(0, 0);
        let goal = Point::new(2, 0);
        let result = Dijkstra
            .search(&grid, SearchRequest::new(start, goal))
            .expect("valid request");

        // Both neighbors of the goal cost three to reach. The top one wins
        // even though the last move into the bottom one costs only one.
        let path = result.path().expect("reachable goal");
        assert_eq!(path.steps(), &[start, Point::new(1, 0), goal]);
        assert_eq!(path.cost(), 4);
        assert_eq!(result.stats().visited_nodes, 6);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn merges_unit_steps_with_ties_above_the_packed_distance_limit() {
        let mut grid = Grid::new(2, 2).unwrap();
        let start = Point::new(0, 0);
        let below = Point::new(0, 1);
        let goal = Point::new(1, 1);
        let limit = u32::MAX as usize;
        grid.set_traversal_cost(below, limit).unwrap();
        grid.set_traversal_cost(Point::new(1, 0), limit + 1)
            .unwrap();

        // The right neighbor ties the goal but precedes it in row-major order.
        let result = Dijkstra
            .search(&grid, SearchRequest::new(start, goal))
            .unwrap();
        assert_eq!(result.cost(), Some(limit + 1));
        assert_eq!(result.path().unwrap().steps(), &[start, below, goal]);
        assert_eq!(result.stats().visited_nodes, 4);
    }

    #[test]
    fn merges_bucket_heap_and_unit_ties_at_the_maximum_distance() {
        let mut grid = Grid::new(34, 2).unwrap();
        let start = Point::new(0, 1);

        // Walking the bottom row to x=31 leaves 32 top cells waiting in
        // the heap at MAX, enough to open buckets even on this small grid.
        for x in 0..32 {
            grid.set_traversal_cost(Point::new(x, 0), usize::MAX - x)
                .unwrap();
        }

        // At x=32 the bottom row reaches MAX-64. Stepping up queues a
        // 64-cost bucket entry; stepping right reaches MAX-1, leaving
        // a unit step up that ties the bucket and heap at MAX.
        grid.set_traversal_cost(Point::new(32, 1), usize::MAX - 31 - 64)
            .unwrap();
        grid.set_traversal_cost(Point::new(32, 0), 64).unwrap();
        grid.set_traversal_cost(Point::new(33, 1), 63).unwrap();

        // After all 34 bottom cells, the MAX layer is assembled unit,
        // bucket, heap. Row-major visits must reverse that source order.
        for x in 31..=33 {
            let goal = Point::new(x, 0);
            let result = Dijkstra
                .search(&grid, SearchRequest::new(start, goal))
                .unwrap();
            let mut steps: Vec<_> = (0..=x).map(|i| Point::new(i, 1)).collect();
            steps.push(goal);
            assert_eq!(result.cost(), Some(usize::MAX));
            assert_eq!(result.path().unwrap().steps(), steps);
            assert_eq!(result.stats().visited_nodes, grid.width() + x + 1);
        }
    }

    #[test]
    fn merges_heap_and_unit_ties_below_the_bucket_threshold() {
        let mut grid = Grid::new(3, 2).unwrap();
        let start = Point::new(1, 1);
        let goal = Point::new(1, 0);
        grid.set_traversal_cost(goal, usize::MAX).unwrap();
        grid.set_traversal_cost(Point::new(0, 1), usize::MAX - 64)
            .unwrap();
        grid.set_traversal_cost(Point::new(0, 0), 64).unwrap();
        grid.set_traversal_cost(Point::new(2, 1), usize::MAX - 1)
            .unwrap();

        // The 64-cost step stays in the heap. At MAX it precedes the
        // goal in row-major order, and the unit step follows the goal.
        let result = Dijkstra
            .search(&grid, SearchRequest::new(start, goal))
            .unwrap();
        assert_eq!(result.cost(), Some(usize::MAX));
        assert_eq!(result.path().unwrap().steps(), &[start, goal]);
        assert_eq!(result.stats().visited_nodes, 5);
    }

    #[test]
    fn unit_steps_can_reach_but_not_exceed_the_maximum_distance() {
        let mut grid = Grid::new(2, 2).unwrap();
        let start = Point::new(0, 0);
        let below = Point::new(0, 1);
        let goal = Point::new(1, 1);
        let request = SearchRequest::new(start, goal);
        grid.set_traversal_cost(Point::new(1, 0), usize::MAX)
            .unwrap();
        grid.set_traversal_cost(below, usize::MAX - 1).unwrap();

        let exact = Dijkstra.search(&grid, request).unwrap();
        assert_eq!(exact.cost(), Some(usize::MAX));
        assert_eq!(exact.path().unwrap().steps(), &[start, below, goal]);
        assert_eq!(exact.stats().visited_nodes, 4);

        grid.set_traversal_cost(below, usize::MAX).unwrap();
        let overflow = Dijkstra.search(&grid, request).unwrap();
        assert!(!overflow.is_found());
        assert_eq!(overflow.stats().visited_nodes, 3);
    }

    #[test]
    fn checks_deadlines_before_later_caps_but_after_a_binding_cap() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};
        use std::time::Duration;

        let request = SearchRequest::new(Point::new(0, 0), Point::new(1, 0));
        let expired = SearchBudget::max_duration(Duration::ZERO);
        for height in [1, 2] {
            let grid = Grid::new(2, height).unwrap();
            let search = |limit| {
                Dijkstra.search(
                    &grid,
                    request.with_budget(expired.with_max_expansions(limit)),
                )
            };
            assert_eq!(
                search(1).unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                    limit: 1,
                    expansions: 1,
                })
            );
            assert_eq!(
                search(2).unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Duration {
                    limit: Duration::ZERO
                })
            );
        }
    }

    #[test]
    fn visits_the_lower_index_first_on_a_weighted_line_tie() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows([".3..2"]).unwrap();
        let start = Point::new(2, 0);
        let goal = Point::new(4, 0);
        let request = SearchRequest::new(start, goal);

        // The single step left ties the two steps right at cost three.
        let limited = request.with_budget(SearchBudget::max_expansions(3));
        assert_eq!(
            Dijkstra.search(&grid, limited).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 3,
                expansions: 3,
            })
        );
        let result = Dijkstra.search(&grid, request).unwrap();
        assert_eq!(result.stats().visited_nodes, 4);
        assert_eq!(result.cost(), Some(3));
        assert_eq!(
            result.path().unwrap().steps(),
            &[start, Point::new(3, 0), goal]
        );
    }

    #[test]
    fn stops_at_the_expansion_cap_inside_a_unit_cost_layer() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        // One start and four neighbors come first. The goal is the seventh
        // of the eight cells at distance two in row-major order.
        let grid = Grid::new(5, 5).unwrap();
        let start = Point::new(2, 2);
        let goal = Point::new(3, 3);
        let search = |limit| {
            let budget = SearchBudget::max_expansions(limit);
            Dijkstra.search(&grid, SearchRequest::new(start, goal).with_budget(budget))
        };
        for limit in [4, 5, 8, 11] {
            assert_eq!(
                search(limit).unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                    limit,
                    expansions: limit,
                })
            );
        }
        for limit in [12, 13] {
            let result = search(limit).unwrap();
            assert_eq!(result.stats().visited_nodes, 12);
            let steps = [start, Point::new(3, 2), goal];
            assert_eq!(result.path().unwrap().steps(), &steps);
        }
    }

    #[test]
    fn visits_cells_by_cost_then_row_major_index() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};
        use std::collections::BTreeSet;

        // Pop an ordered set. The first visit next to a cell is its parent.
        fn reference(grid: &Grid, start: Point, goal: Point) -> (Vec<Point>, usize, usize) {
            let mut queue = BTreeSet::from([(0, start.y, start.x)]);
            let mut parents = vec![None; grid.cell_count()];
            parents[grid.index_of(start).unwrap()] = Some(start);
            let mut visited = 0;
            while let Some((cost, y, x)) = queue.pop_first() {
                visited += 1;
                let mut point = Point::new(x, y);
                if point == goal {
                    let mut steps = vec![goal];
                    while point != start {
                        point = parents[grid.index_of(point).unwrap()].unwrap();
                        steps.push(point);
                    }
                    steps.reverse();
                    return (steps, cost, visited);
                }
                for next in grid.neighbors4(point) {
                    let parent = &mut parents[grid.index_of(next).unwrap()];
                    if parent.is_none() {
                        *parent = Some(point);
                        queue.insert((cost + grid.traversal_cost(next).unwrap(), next.y, next.x));
                    }
                }
            }
            panic!("the goal is reachable");
        }

        // Cover unit layers, long ties from one or many earlier layers, steps
        // that need more buckets while others wait, and steps beyond them.
        let menus: [&[usize]; 5] = [
            &[1],
            &[1, 1, 2],
            &[1, 2, 3, 4, 5, 6, 7],
            &[1, 1, 3, 1, 1, 1, 40, 1, 64, 1, 65],
            &[70, 100, 900],
        ];
        // Long trips on a small board, then short ones on a board large enough
        // to begin with a small table. Walls in the given rows send some far
        // beyond that table, first upward and then sideways along a corridor.
        let far = [(0, 0), (47, 3), (5, 39)];
        let near = [(60, 45), (59, 44), (58, 43), (62, 46), (60, 42), (64, 44)];
        let boards = [
            (48, 40, (24, 20), &far[..], &[][..]),
            (120, 90, (60, 44), &near[..], &[43]),
            (120, 90, (60, 44), &[(60, 42)], &[43, 48]),
        ];
        for (menu, &(width, height, start, goals, walls)) in menus
            .iter()
            .flat_map(|menu| boards.iter().map(move |board| (menu, board)))
        {
            let start = Point::new(start.0, start.1);
            let mut grid = Grid::new(width, height).unwrap();
            for index in 0..grid.cell_count() {
                let (point, mixed) = (grid.point_from_index(index), index * index / 7 + index);
                let walled = walls.contains(&point.y) && (20..101).contains(&point.x);
                if mixed % 9 == 4 || walled {
                    grid.set_cell(point, Cell::Blocked).unwrap();
                } else {
                    grid.set_traversal_cost(point, menu[mixed % menu.len()])
                        .unwrap();
                }
            }
            for goal in goals.iter().map(|&(x, y)| Point::new(x, y)) {
                for point in [start, goal] {
                    grid.set_cell(point, Cell::Open).unwrap();
                }
                let request = SearchRequest::new(start, goal);
                let result = Dijkstra.search(&grid, request).unwrap();
                let path = result.path().unwrap();
                let visited = result.stats().visited_nodes;
                assert_eq!(
                    (path.steps().to_vec(), path.cost(), visited),
                    reference(&grid, start, goal),
                    "prices {menu:?} goal {goal:?}"
                );

                let capped = |limit| {
                    let budget = SearchBudget::max_expansions(limit);
                    Dijkstra.search(&grid, request.with_budget(budget))
                };
                assert_eq!(capped(visited), Ok(result));
                let limit = visited - 1;
                assert_eq!(
                    capped(limit),
                    Err(GridSearchError::BudgetExhausted(
                        BudgetExhausted::Expansions {
                            limit,
                            expansions: limit,
                        }
                    ))
                );
            }
        }
    }

    #[test]
    fn supports_maximum_single_edge_cost() {
        let mut grid = Grid::new(2, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(())
        );

        let result = Dijkstra.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(1, 0)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(usize::MAX)
        );
        assert_eq!(
            result
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .cost(),
            usize::MAX
        );
    }
}
