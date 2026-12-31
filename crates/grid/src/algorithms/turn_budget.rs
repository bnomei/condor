//! Fare thresholds for minimizing bends on one four-way trip.
//!
//! Each layer adds a straight run. A cheaper prefix using no more runs can
//! replace another at a corner regardless of its final heading: the next run
//! adds at most one bend. Optimal walks are simple because removing a loop
//! reduces the fare without increasing the number of bends.

use crate::{Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};
use std::collections::TryReserveError;

// Only a link index, never a price. All usize prices, including MAX, are legal.
const NONE: usize = usize::MAX;

/// Errors preparing fare thresholds or reconstructing a route.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TurnBudgetError {
    /// The start or goal is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// Preparation needs more labels than the caller allowed.
    #[error("turn budget label limit exceeded")]
    LabelLimit,
    /// Working storage, the menu or the returned path could not be reserved.
    #[error("could not reserve space for turn budget")]
    Capacity,
}

impl From<TryReserveError> for TurnBudgetError {
    fn from(_: TryReserveError) -> Self {
        Self::Capacity
    }
}

#[derive(Clone, Copy, Debug)]
struct Link {
    cell: usize,
    parent: usize,
}

#[derive(Clone, Copy, Debug)]
struct Choice {
    price: usize,
    bends: usize,
    tip: usize,
}

impl Choice {
    fn play(self, grid: &Grid, link: impl Fn(usize) -> Link) -> Result<Path, TurnBudgetError> {
        // Sum the run lengths before allocating the full point sequence.
        let width = grid.width();
        let mut count = 1usize;
        let mut node = link(self.tip);
        while node.parent != NONE {
            let parent = link(node.parent);
            let delta = node.cell.abs_diff(parent.cell);
            let length = if delta < width { delta } else { delta / width };
            count = count.checked_add(length).ok_or(TurnBudgetError::Capacity)?;
            node = parent;
        }
        let mut steps = Vec::new();
        steps.try_reserve_exact(count)?;
        steps.resize(count, Point::new(0, 0));
        node = link(self.tip);
        let mut at = grid.point_from_index(node.cell);
        let mut left = steps.as_mut_slice();
        while node.parent != NONE {
            node = link(node.parent);
            let to = grid.point_from_index(node.cell);
            let len = at.x.abs_diff(to.x) + at.y.abs_diff(to.y);
            let (prefix, run) = left.split_at_mut(left.len() - len);
            if to.x != at.x {
                for (i, p) in run.iter_mut().rev().enumerate() {
                    *p = Point::new(if to.x > at.x { at.x + i } else { at.x - i }, at.y);
                }
            } else {
                for (i, p) in run.iter_mut().rev().enumerate() {
                    *p = Point::new(at.x, if to.y > at.y { at.y + i } else { at.y - i });
                }
            }
            left = prefix;
            at = to;
        }
        left[0] = at;
        Ok(Path::from_steps_with_cost(steps, self.price).expect("the goal is always present"))
    }
}

/// Minimizes bends among affordable routes, breaking ties by lowest fare.
///
/// Each change of direction after the first step counts as one bend. Each
/// move pays the destination cell's toll; the start is free. The menu borrows
/// the grid for one four-way trip and must be rebuilt after edits.
#[derive(Debug)]
pub struct TurnBudget<'g> {
    grid: &'g Grid,
    choices: Vec<Choice>,
    links: Vec<Link>,
}

impl<'g> TurnBudget<'g> {
    /// Prepares the fares at which the minimum affordable bend count changes.
    /// Fares through `usize::MAX` are valid. Disconnected trips and trips with
    /// a higher minimum fare have an empty menu. A stationary trip has one
    /// threshold, `(0, 0)`.
    ///
    /// Preparation scans straight runs in layers, visiting sources in cell
    /// order. Space scales with cells plus admitted labels. The menu retains
    /// only the chains needed to reconstruct threshold routes, sharing common
    /// prefixes. With up to one threshold per bend count and one link per run,
    /// the retained link count is at most quadratic in the cell count.
    ///
    /// # Errors
    /// Checks start then goal before the label limit. `label_limit` counts the
    /// seed and each distinct improved (run count, cell) inserted, including
    /// goals. Replacing a pending label in the same layer costs no extra label.
    /// The limit does not bound bytes or time. Exceeding it or failing a storage
    /// reservation returns a [`TurnBudgetError`] without a partial menu.
    pub fn build(
        grid: &'g Grid,
        start: Point,
        goal: Point,
        label_limit: usize,
    ) -> Result<Self, TurnBudgetError> {
        let mut wave = Wave::new(grid, start, goal, label_limit)?;
        let mut choices = Vec::new();
        let mut ceiling = usize::MAX;
        // Every nonempty trip pays the goal toll and at least one per
        // earlier step. Only this lower bound saturates, never a fare.
        let distance = start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y);
        let floor = grid.traversal_costs()[wave.goal].saturating_add(distance.saturating_sub(1));
        loop {
            if let Some(choice) = wave.winner() {
                if choice.price <= floor {
                    choices.try_reserve_exact(1)?;
                    choices.push(choice);
                    break;
                }
                choices.try_reserve(1)?;
                choices.push(choice);
                ceiling = choice.price - 1;
            }
            if !wave.advance(ceiling, floor)? {
                break;
            }
        }
        choices.reverse();
        drop(wave.slots);

        let mut links = Vec::new();
        if let Some(cheapest) = choices.first() {
            // Choices retain the fares. Row prices double as marks (only
            // the seed costs zero), then as compacted link indices.
            let mut count = 1;
            for choice in &choices {
                let mut id = choice.tip;
                while wave.rows[id].price != 0 {
                    wave.rows[id].price = 0;
                    count += 1;
                    id = wave.rows[id].link.parent;
                }
            }
            links.try_reserve_exact(count)?;
            // Parents precede children. No retained row follows the cheapest tip.
            for id in 0..=cheapest.tip {
                if wave.rows[id].price == 0 {
                    let mut link = wave.rows[id].link;
                    wave.rows[id].price = links.len();
                    if link.parent != NONE {
                        link.parent = wave.rows[link.parent].price;
                    }
                    links.push(link);
                }
            }
            for choice in &mut choices {
                choice.tip = wave.rows[choice.tip].price;
            }
        }
        Ok(Self {
            grid,
            choices,
            links,
        })
    }

    /// Yields `(fare, bends)` in strictly increasing fare and decreasing bend
    /// count, without allocating. Each threshold applies up to but not
    /// including the next fare.
    pub fn breakpoints(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.choices.iter().map(|c| (c.price, c.bends))
    }

    /// Returns an owned path for the largest affordable threshold, or `Ok(None)`
    /// if none fits. Ties on both bends and fare have no promised step order.
    /// Selection takes logarithmic time in the number of thresholds, plus time
    /// and space linear in the returned path length. A miss allocates nothing.
    ///
    /// # Errors
    /// [`TurnBudgetError::Capacity`] leaves the menu available for retry.
    pub fn route(&self, wallet: usize) -> Result<Option<Path>, TurnBudgetError> {
        let end = self.choices.partition_point(|c| c.price <= wallet);
        self.choices[..end]
            .last()
            .map(|c| c.play(self.grid, |id| self.links[id]))
            .transpose()
    }
}

#[derive(Clone, Copy)]
struct Row {
    link: Link,
    price: usize,
}

#[derive(Clone, Copy)]
struct Slot {
    best: usize,
    // Pending rows follow the seed, so zero means no arrival. A Vec<Row>
    // fits in isize::MAX bytes and each row occupies at least eight bytes
    // on 32/64-bit targets, leaving three bits for the last ray (1..=4).
    arrival: usize,
}

impl Slot {
    const fn frozen(best: usize) -> Self {
        Self { best, arrival: 0 }
    }

    fn pending(self) -> usize {
        self.arrival >> 3
    }
}

struct Wave<'g> {
    grid: &'g Grid,
    goal: usize,
    limit: usize,
    slots: Vec<Slot>,
    rows: Vec<Row>,
    first: usize,
    runs: usize,
}

impl<'g> Wave<'g> {
    fn new(
        grid: &'g Grid,
        start: Point,
        goal: Point,
        limit: usize,
    ) -> Result<Self, TurnBudgetError> {
        validate_request(grid, SearchRequest::new(start, goal))
            .map_err(TurnBudgetError::Endpoint)?;
        if limit == 0 {
            return Err(TurnBudgetError::LabelLimit);
        }
        let cell = grid.index_of(start).expect("validated start");
        let goal = grid.index_of(goal).expect("validated goal");
        let mut slots = Vec::new();
        slots.try_reserve_exact(grid.cell_count())?;
        slots.resize(grid.cell_count(), Slot::frozen(NONE));
        slots[cell] = Slot::frozen(0);
        let mut rows = Vec::new();
        rows.try_reserve(1)?;
        rows.push(Row {
            link: Link { cell, parent: NONE },
            price: 0,
        });
        Ok(Self {
            grid,
            goal,
            limit,
            slots,
            rows,
            first: 0,
            runs: 0,
        })
    }

    fn winner(&self) -> Option<Choice> {
        let tip = self.slots[self.goal].best;
        (tip != NONE && tip >= self.first).then(|| Choice {
            price: self.rows[tip].price,
            bends: self.runs.saturating_sub(1),
            tip,
        })
    }

    /// Append one nonempty straight run to each improved source. The ceiling
    /// may only decrease. Never turn at a pending arrival in this same layer.
    fn advance(&mut self, ceiling: usize, floor: usize) -> Result<bool, TurnBudgetError> {
        let end = self.rows.len();
        let goal = self.grid.point_from_index(self.goal);
        let toll = self.grid.traversal_costs()[self.goal];
        // Before entering the goal, budget one per remaining step and
        // reserve the excess cost of the last step once for this layer.
        let budget = ceiling.saturating_sub(toll - 1);
        // Row-major order is topological for both east and south; reverse it
        // for west and north. A cheaper ray crossing a later source already
        // covers that source's continuation in the same direction only.
        for (dx, dy, direction) in [(1, 0, 1), (0, 1, 2), (-1, 0, 3), (0, -1, 4)] {
            for offset in 0..end - self.first {
                let id = if dx < 0 || dy < 0 {
                    end - 1 - offset
                } else {
                    self.first + offset
                };
                let source = self.rows[id];
                // The next step costs at least one. This also excludes the
                // winning goal, whose price just lowered the ceiling.
                if source.price >= budget || self.slots[source.link.cell].arrival & 7 == direction {
                    continue;
                }
                // The incoming ray already tried continuing straight under a
                // ceiling at least this high. Backtracking meets a cheaper
                // frozen prefix. Only the seed needs to launch on both axes.
                if source.link.parent != NONE {
                    let from = self.rows[source.link.parent].link.cell;
                    let horizontal = from.abs_diff(source.link.cell) < self.grid.width();
                    if horizontal == (dx != 0) {
                        continue;
                    }
                }
                let point = self.grid.point_from_index(source.link.cell);
                let (mut moving, axis_goal, fixed_distance, bound, step) = if dx != 0 {
                    (
                        point.x,
                        goal.x,
                        point.y.abs_diff(goal.y),
                        self.grid.width(),
                        1,
                    )
                } else {
                    (
                        point.y,
                        goal.y,
                        point.x.abs_diff(goal.x),
                        self.grid.height(),
                        self.grid.width(),
                    )
                };
                let forward = dx > 0 || dy > 0;
                let mut cell = source.link.cell;
                let mut paid = source.price;
                loop {
                    // Nonzero dimensions and the axis bound keep the dense
                    // index in bounds without wrapping across a row or column.
                    if forward {
                        if moving == bound - 1 {
                            break;
                        }
                        moving += 1;
                        cell += step;
                    } else {
                        if moving == 0 {
                            break;
                        }
                        moving -= 1;
                        cell -= step;
                    }
                    let Some(cost) = self.grid.traversal_cost_at_index(cell) else {
                        break;
                    };
                    let Some(price) = paid.checked_add(cost) else {
                        break;
                    };
                    paid = price;
                    if cell == self.goal {
                        if paid > ceiling {
                            break;
                        }
                    } else if budget.saturating_sub(paid)
                        < moving.abs_diff(axis_goal) + fixed_distance
                    {
                        break;
                    }
                    let slot = &mut self.slots[cell];
                    // A frozen prefix can itself add a run. A pending prefix
                    // from another ray may still need an extra bend to do so.
                    if slot.best != NONE && self.rows[slot.best].price <= paid {
                        break;
                    }
                    let row = Row {
                        link: Link { cell, parent: id },
                        price: paid,
                    };
                    let mut pending = slot.pending();
                    if pending == 0 {
                        if self.rows.len() == self.limit {
                            return Err(TurnBudgetError::LabelLimit);
                        }
                        self.rows.try_reserve(1)?;
                        pending = self.rows.len();
                        self.rows.push(row);
                    } else if paid < self.rows[pending].price {
                        self.rows[pending] = row;
                    }
                    slot.arrival = pending << 3 | direction;
                    if cell == self.goal {
                        break;
                    }
                }
            }
        }
        // Charge the entire layer even if its goal reaches the lower bound.
        // No next-layer label can pass the distance check in that case, so
        // only the winning tip needs to be frozen; its parents precede it.
        let tip = self.slots[self.goal].pending();
        if tip != 0 && self.rows[tip].price <= floor {
            self.slots[self.goal] = Slot::frozen(tip);
        } else if self.rows.len() - end > (self.slots.len() / 8).max(16)
            && !self.rows[end..].is_sorted_by_key(|r| r.link.cell)
        {
            // For dense layers the slots already give the permutation.
            // Move each arrival into place and update the displaced index.
            let mut next = end;
            for cell in 0..self.slots.len() {
                let pending = self.slots[cell].pending();
                if pending != 0 {
                    let displaced = self.rows[next].link.cell;
                    self.rows.swap(next, pending);
                    self.slots[displaced].arrival = pending << 3;
                    self.slots[cell] = Slot::frozen(next);
                    next += 1;
                }
            }
        } else {
            self.rows[end..].sort_unstable_by_key(|r| r.link.cell);
            for (offset, row) in self.rows[end..].iter().enumerate() {
                self.slots[row.link.cell] = Slot::frozen(end + offset);
            }
        }
        self.first = end;
        self.runs += 1;
        Ok(end < self.rows.len())
    }
}

#[cfg(test)]
mod tests;
