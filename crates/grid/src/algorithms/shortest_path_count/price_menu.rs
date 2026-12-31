//! A strict drop separating the entire past from the future lets us forget
//! every earlier cell. Between such drops, explicit history needs at most
//! twelve steps. This trades local enumeration for small persistent state.

use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{Grid, GridSearchError, Point, SearchRequest, search::validate_request};

const SPARE: usize = 8;
const STEPS: usize = SPARE + SPARE / 2;

/// Number of simple routes at one exact fare. Only `Exact(0)` rules it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FareCount {
    /// The exact count, including equality with the cap.
    Exact(u128),
    /// Strictly more than the cap, even if the cap is zero or `u128::MAX`.
    AboveCap,
}

impl FareCount {
    // All continuations only add counts. Even after clipping a prefix we
    // know whether each bin is exactly at the cap or strictly above it.
    fn add(&mut self, other: Self, cap: u128) {
        *self = match (*self, other) {
            (Self::Exact(a), Self::Exact(b)) => a
                .checked_add(b)
                .filter(|&n| n <= cap)
                .map_or(Self::AboveCap, Self::Exact),
            _ => Self::AboveCap,
        };
    }
}

/// Nine exact fares for one trip on a snapshot of a four-way grid.
/// Discard the menu after any edit and call [`Self::count`] again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FareMenu {
    /// Minimum fare, even beyond `usize::MAX`.
    pub cheapest: u128,
    /// Entry `i` counts routes costing exactly `cheapest + i`, for `i` from 0 to 8.
    pub routes: [FareCount; 9],
}

/// Why [`FareMenu::count`] could not answer. No error yields a partial menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FareError {
    /// The start or goal is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// Scratch would exceed the allowance, overflow or fail to allocate.
    #[error("insufficient scratch storage to count fares")]
    Storage,
    /// The next queue pop or local prefix would exceed the work allowance.
    #[error("fare counting work limit reached")]
    Work,
}

/// Resource allowances for a single [`FareMenu::count`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FareLimits {
    /// Maximum simultaneous requested heap payload in bytes, including space
    /// for both old and replacement rows during growth, even if growth could
    /// happen in place. Excludes the grid, stack and allocator overhead.
    pub scratch_bytes: usize,
    /// One unit per reverse priority queue pop and per local simple prefix
    /// explored, including singleton prefixes. Does not meter table setup,
    /// scans or elapsed time. Moving trips allocate tables for the entire grid.
    pub work: usize,
}

impl FareLimits {
    fn charge(&mut self) -> Result<(), FareError> {
        self.work = self.work.checked_sub(1).ok_or(FareError::Work)?;
        Ok(())
    }
}

impl FareMenu {
    /// Counts ordered four-way cell sequences without repeated tiles. The
    /// start is free; each move pays the destination tile's traversal cost.
    /// Each fare has its own inclusive `cap`. Use zero to ask only which
    /// fares are possible. This does not reduce the work needed.
    ///
    /// `Ok(None)` proves disconnection. Coincident valid endpoints give one
    /// zero-fare route and consume one work unit and no heap storage.
    ///
    /// This editor query can be expensive on open boards. Prefer
    /// [`crate::ShortestPathCount`] for just the cheapest count when its
    /// machine-sized costs and saturating counts suffice.
    ///
    /// # Errors
    /// Checks the start and then the goal before applying [`FareLimits`].
    /// On [`FareError::Storage`] or [`FareError::Work`], withhold all fares.
    /// Retry from scratch with more resources if available.
    pub fn count(
        grid: &Grid,
        start: Point,
        goal: Point,
        cap: u128,
        mut budget: FareLimits,
    ) -> Result<Option<Self>, FareError> {
        validate_request(grid, SearchRequest::new(start, goal)).map_err(FareError::Endpoint)?;
        let start = grid.index_of(start).unwrap();
        let goal = grid.index_of(goal).unwrap();
        let mut routes = [FareCount::Exact(0); SPARE + 1];
        routes[0].add(FareCount::Exact(1), cap);
        if start == goal {
            budget.charge()?;
            return Ok(Some(Self {
                cheapest: 0,
                routes,
            }));
        }

        let (mut h, order) = remaining_prices(grid, start, goal, &mut budget)?;
        let cheapest = h[start];
        if cheapest == u128::MAX {
            return Ok(None);
        }

        // The priority queue is gone. Only the live frontier needs rows.
        let n = grid.cell_count();
        let tables = n
            .checked_mul(size_of::<u128>() + size_of::<usize>() + size_of::<Vec<Row>>())
            .ok_or(FareError::Storage)?;
        let spare_bytes = budget
            .scratch_bytes
            .checked_sub(tables)
            .ok_or(FareError::Storage)?;
        let mut pending = Vec::new();
        pending
            .try_reserve_exact(n)
            .map_err(|_| FareError::Storage)?;
        pending.resize_with(n, Vec::new);
        let mut blocks = Blocks {
            grid,
            h: &mut h,
            pending,
            rows_left: spare_bytes / size_of::<Row>(),
            budget,
            cap,
            totals: [FareCount::Exact(0); SPARE + 1],
        };
        blocks.row(start, SPARE)?.routes = routes;
        for x in order.into_iter().rev() {
            let rows = std::mem::take(&mut blocks.pending[x]);
            for row in &rows {
                let first = row
                    .routes
                    .iter()
                    .position(|&c| c != FareCount::Exact(0))
                    .unwrap();
                blocks.extend(
                    &row.routes[first..],
                    x,
                    Prefix {
                        len: 0,
                        ceiling: blocks.h[x] + row.gap as u128,
                        low: blocks.h[x],
                        close: 0,
                    },
                )?;
            }
            blocks.rows_left += rows.len();
        }
        Ok(Some(Self {
            cheapest,
            routes: blocks.totals,
        }))
    }
}

fn neighbors(grid: &Grid, i: usize) -> impl Iterator<Item = usize> {
    let mut ids = [0; 4];
    let mut n = 0;
    grid.for_each_neighbor4(grid.point_from_index(i), |_, j| {
        ids[n] = j;
        n += 1;
    });
    ids.into_iter().take(n)
}

/// h(v) excludes v. Queue by h(v) *including* v's toll: the first popped
/// neighbor gives the minimum h for every newly discovered cell, so discovery
/// order is nondecreasing in h. No decrease-key or stale copies. The grid's
/// allocated Vec<usize> bounds even a whole simple path plus two tolls well
/// below u128::MAX on 32- and 64-bit targets.
fn remaining_prices(
    grid: &Grid,
    start: usize,
    goal: usize,
    budget: &mut FareLimits,
) -> Result<(Vec<u128>, Vec<usize>), FareError> {
    let n = grid.cell_count();
    let per_cell = size_of::<u128>() + size_of::<usize>() + size_of::<(u128, usize)>();
    if n > budget.scratch_bytes / per_cell {
        return Err(FareError::Storage);
    }
    let mut h = Vec::new();
    let mut order = Vec::new();
    let mut heap = BinaryHeap::new();
    h.try_reserve_exact(n).map_err(|_| FareError::Storage)?;
    order.try_reserve_exact(n).map_err(|_| FareError::Storage)?;
    heap.try_reserve_exact(n).map_err(|_| FareError::Storage)?;
    h.resize(n, u128::MAX);
    h[goal] = 0;
    order.push(goal);
    heap.push(Reverse((grid.traversal_costs()[goal] as u128, goal)));
    while let Some(&Reverse((price, u))) = heap.peek() {
        if h[start] != u128::MAX && price > h[start] + SPARE as u128 {
            break;
        }
        budget.charge()?;
        heap.pop();
        for v in neighbors(grid, u) {
            if h[v] == u128::MAX {
                h[v] = price;
                order.push(v);
                heap.push(Reverse((price + grid.traversal_costs()[v] as u128, v)));
            }
        }
    }
    Ok((h, order))
}

/// All prior h values must be strictly above every h in this block. Store
/// their minimum relative to the landing, clipped to eight: a rise of eight
/// alone costs at least nine extra credits. The source has no restriction.
struct Row {
    gap: usize,
    routes: [FareCount; SPARE + 1],
}

// The end of the slice always represents +8. Paying extra truncates the
// right end, thereby shifting the surviving arrivals to the right on deposit.
fn deposit(dest: &mut [FareCount; SPARE + 1], routes: &[FareCount], cap: u128) {
    for (slot, &count) in dest[SPARE + 1 - routes.len()..].iter_mut().zip(routes) {
        slot.add(count, cap);
    }
}

#[derive(Clone, Copy)]
struct Prefix {
    len: usize,
    ceiling: u128,
    low: u128,
    /// Highest prefix minimum still strictly above its entire suffix. A
    /// future rise to this level clears *all* outstanding separator cuts.
    close: u128,
}

struct Blocks<'a> {
    grid: &'a Grid,
    h: &'a mut [u128],
    pending: Vec<Vec<Row>>,
    rows_left: usize,
    budget: FareLimits,
    cap: u128,
    totals: [FareCount; SPARE + 1],
}

impl Blocks<'_> {
    fn row(&mut self, v: usize, gap: usize) -> Result<&mut Row, FareError> {
        let rows = &mut self.pending[v];
        if let Some(i) = rows.iter().position(|r| r.gap == gap) {
            return Ok(&mut rows[i]);
        }
        // Growth may allocate before freeing the old buffer (aligned rows
        // on i686). Admit the full replacement, then retain only its delta.
        if self.rows_left <= rows.len() {
            return Err(FareError::Storage);
        }
        self.rows_left -= 1;
        rows.try_reserve_exact(1).map_err(|_| FareError::Storage)?;
        rows.push(Row {
            gap,
            routes: [FareCount::Exact(0); SPARE + 1],
        });
        Ok(rows.last_mut().unwrap())
    }

    /// Split at *all* strict drops between ranges. Within a block every cut
    /// must be crossed back up in h. If k rising steps other than the first
    /// rise by D in total, net progress toward the goal is at most D. Their
    /// tails cost at least D by the reverse-edge inequality, paid inside the
    /// block. Thus b extra buys at most b+k steps and 2k <= b. In particular
    /// recursion never follows the full trip, even in a very long corridor.
    fn extend(&mut self, routes: &[FareCount], u: usize, p: Prefix) -> Result<(), FareError> {
        self.budget.charge()?;
        let here = self.h[u];
        if here == 0 {
            deposit(&mut self.totals, routes, self.cap);
            return Ok(());
        }

        // Blocked cells already have infinite price. Map missing neighbors
        // to this cell, keeping the same left/right/up/down order.
        let w = self.grid.width();
        let x = u % w;
        let adjacent = [
            if x > 0 { u - 1 } else { u },
            if x + 1 < w { u + 1 } else { u },
            if u >= w { u - w } else { u },
            if u + w < self.h.len() { u + w } else { u },
        ];

        // With no spare credits, only shortest steps remain. Prices strictly
        // decrease, so no more marks are needed and a new low must separate.
        if let [count] = routes {
            debug_assert_eq!(p.close, 0);
            for v in adjacent {
                let next = self.h[v];
                if next >= here || next + self.grid.traversal_costs()[v] as u128 != here {
                    continue;
                }
                if next < p.low {
                    let gap = (p.low - next).min(SPARE as u128) as usize;
                    let cap = self.cap;
                    self.row(v, gap)?.routes[SPARE].add(*count, cap);
                } else if p.len < STEPS {
                    self.extend(
                        routes,
                        v,
                        Prefix {
                            len: p.len + 1,
                            ..p
                        },
                    )?;
                }
            }
            return Ok(());
        }

        // Hide this prefix from descendants. A repeated tile could never be
        // a strict new low, so rejecting it before deposits is equivalent.
        // On error the entire price table is discarded.
        self.h[u] = u128::MAX;
        for v in adjacent {
            let next = self.h[v];
            if next >= p.ceiling {
                continue;
            }
            // Nonnegative and telescoping: at the goal these charges sum to
            // exactly the route price minus h(start).
            let charge = next + self.grid.traversal_costs()[v] as u128 - here;
            if charge >= routes.len() as u128 {
                continue;
            }
            let arrivals = &routes[..routes.len() - charge as usize];
            if p.close == 0 && next < p.low {
                let gap = (p.low - next).min(SPARE as u128) as usize;
                let cap = self.cap;
                deposit(&mut self.row(v, gap)?.routes, arrivals, cap);
            }
            // The goal alone has h = 0. Its incoming step must separate.
            if next == 0 || p.len == STEPS {
                continue;
            }

            // The same step may *not* separate if a later rise erases the
            // gap. Only prune when even that rise cannot fit. On a unit
            // board every level regained costs exactly two extra credits.
            let wanted = p.close.max(p.low);
            let close = if next < wanted {
                let rise = wanted - next;
                let cost = if self.grid.is_unit_cost() {
                    2 * rise
                } else {
                    rise + 1
                };
                if cost >= arrivals.len() as u128 {
                    continue;
                }
                wanted
            } else {
                0
            };
            self.extend(
                arrivals,
                v,
                Prefix {
                    len: p.len + 1,
                    low: p.low.min(next),
                    close,
                    ..p
                },
            )?;
        }
        self.h[u] = here;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
