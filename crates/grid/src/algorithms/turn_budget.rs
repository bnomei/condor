//! Every affordable minimum-bend choice for one trip.
//!
//! Relax whole straight runs. A cheaper prefix to a corner can always start the
//! next run, whatever its final heading. This is false for a one-step relaxation
//! that charges a bend there. Positive entry prices make every winning walk
//! simple: erasing a loop strictly lowers price and never adds a direction change.

use crate::{Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};
use std::collections::TryReserveError;

// Only a link index, never a price. All usize prices, including MAX, are legal.
const NONE: usize = usize::MAX;

/// Why [`TurnBudget`] could not prepare the menu or play a route.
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
        let mut steps = Vec::new();
        let mut node = link(self.tip);
        let mut at = grid.point_from_index(node.cell);
        steps.try_reserve(1)?;
        steps.push(at);
        while node.parent != NONE {
            node = link(node.parent);
            let to = grid.point_from_index(node.cell);
            steps.try_reserve(at.x.abs_diff(to.x) + at.y.abs_diff(to.y))?;
            while at != to {
                match (at.x.cmp(&to.x), at.y.cmp(&to.y)) {
                    (std::cmp::Ordering::Less, _) => at.x += 1,
                    (std::cmp::Ordering::Greater, _) => at.x -= 1,
                    (_, std::cmp::Ordering::Less) => at.y += 1,
                    _ => at.y -= 1,
                }
                steps.push(at);
            }
        }
        steps.reverse();
        Ok(Path::from_steps_with_cost(steps, self.price).expect("the goal is always present"))
    }
}

/// Fewest direction changes within a wallet, then lowest fare, for one four-way trip.
/// The first step is free of bends. Pay for each entered cell, excluding the start.
/// Drop the menu before editing the grid and rebuild it for the new trip or map.
#[derive(Debug)]
pub struct TurnBudget<'g> {
    grid: &'g Grid,
    choices: Vec<Choice>,
    links: Vec<Link>,
}

impl<'g> TurnBudget<'g> {
    /// Prepares every wallet threshold, including an exact `usize::MAX` fare.
    /// Disconnected trips and trips costing more have an empty menu. Staying
    /// put has one threshold, `(0, 0)`.
    ///
    /// Preparation scans straight runs and sorts each layer by cell. Working
    /// space scales with cells plus admitted labels. Only winning chains are
    /// retained, sharing prefixes, but even these can grow quadratically in
    /// the number of cells. Prefer reuse across different wallets.
    ///
    /// # Errors
    /// Checks start then goal before the label limit. `label_limit` counts the
    /// seed and each distinct improved (run count, cell) inserted, including
    /// goals. Replacing a pending label in the same layer costs no extra label.
    /// The limit does not bound bytes or time. Hitting it or failing a storage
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
        loop {
            if let Some(choice) = wave.winner() {
                choices.try_reserve(1)?;
                choices.push(choice);
                let Some(less) = choice.price.checked_sub(1) else {
                    break;
                };
                ceiling = less;
            }
            if !wave.advance(ceiling)? {
                break;
            }
        }
        choices.reverse();
        drop(wave.slots);

        // Mark the union of winning chains. Parents precede children, so one
        // forward pass relocates them without recursion or duplicating prefixes.
        let mut moved = Vec::new();
        moved.try_reserve_exact(wave.rows.len())?;
        moved.resize(wave.rows.len(), NONE);
        let mut count = 0;
        for choice in &choices {
            let mut id = choice.tip;
            while id != NONE && moved[id] == NONE {
                moved[id] = 0;
                count += 1;
                id = wave.rows[id].link.parent;
            }
        }
        let mut links = Vec::new();
        links.try_reserve_exact(count)?;
        for (id, row) in wave.rows.iter().enumerate() {
            if moved[id] != NONE {
                moved[id] = links.len();
                let mut link = row.link;
                if link.parent != NONE {
                    link.parent = moved[link.parent];
                }
                links.push(link);
            }
        }
        for choice in &mut choices {
            choice.tip = moved[choice.tip];
        }
        Ok(Self {
            grid,
            choices,
            links,
        })
    }

    /// Yields `(fare, bends)` in strictly increasing fare and decreasing bend
    /// count, without allocating. Each choice wins until the next fare.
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
    pending: usize,
    crossed: u8,
}

impl Slot {
    const fn frozen(best: usize) -> Self {
        Self {
            best,
            pending: NONE,
            crossed: 0,
        }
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
    fn advance(&mut self, ceiling: usize) -> Result<bool, TurnBudgetError> {
        let end = self.rows.len();
        let goal = self.grid.point_from_index(self.goal);
        let toll = self.grid.traversal_costs()[self.goal];
        // Row-major order is topological for both east and south; reverse it
        // for west and north. A cheaper ray crossing a later source already
        // covers that source's continuation, but only in this very direction.
        for (dx, dy, direction) in [(1, 0, 1), (0, 1, 2), (-1, 0, 3), (0, -1, 4)] {
            for offset in 0..end - self.first {
                let id = if dx < 0 || dy < 0 {
                    end - 1 - offset
                } else {
                    self.first + offset
                };
                let source = self.rows[id];
                if source.link.cell == self.goal
                    || self.slots[source.link.cell].crossed == direction
                {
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
                let mut point = self.grid.point_from_index(source.link.cell);
                let mut paid = source.price;
                while let (Some(x), Some(y)) = (
                    point.x.checked_add_signed(dx),
                    point.y.checked_add_signed(dy),
                ) {
                    point = Point::new(x, y);
                    let Some(cell) = self.grid.index_of(point) else {
                        break;
                    };
                    let Some(cost) = self.grid.traversal_cost_at_index(cell) else {
                        break;
                    };
                    let Some(price) = paid.checked_add(cost) else {
                        break;
                    };
                    paid = price;
                    let Some(left) = ceiling.checked_sub(paid) else {
                        break;
                    };
                    if cell != self.goal
                        && left
                            .checked_sub(toll)
                            .is_none_or(|r| r < x.abs_diff(goal.x) + y.abs_diff(goal.y) - 1)
                    {
                        break;
                    }
                    let slot = &mut self.slots[cell];
                    // A frozen prefix can itself add a run. A pending prefix
                    // from another ray may still need an extra bend to do so.
                    if slot.best != NONE && self.rows[slot.best].price <= paid {
                        break;
                    }
                    slot.crossed = direction;
                    let row = Row {
                        link: Link { cell, parent: id },
                        price: paid,
                    };
                    if slot.pending == NONE {
                        if self.rows.len() == self.limit {
                            return Err(TurnBudgetError::LabelLimit);
                        }
                        self.rows.try_reserve(1)?;
                        slot.pending = self.rows.len();
                        self.rows.push(row);
                    } else if paid < self.rows[slot.pending].price {
                        self.rows[slot.pending] = row;
                    }
                    if cell == self.goal {
                        break;
                    }
                }
            }
        }
        self.rows[end..].sort_unstable_by_key(|r| r.link.cell);
        for (offset, row) in self.rows[end..].iter().enumerate() {
            self.slots[row.link.cell] = Slot::frozen(end + offset);
        }
        self.first = end;
        self.runs += 1;
        Ok(end < self.rows.len())
    }
}

#[cfg(test)]
mod tests;
