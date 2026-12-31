//! Booking clearance for changing one supplied walk into another by equal-toll
//! corner swaps. This checks a route edit script, not a joint traffic plan.

use condor_grid::{Booking, BookingBlock, Grid, Point, RouteEdit, RouteEditError, RouteEditLimits};
use serde::Serialize;

use super::{Decision, Request, RoutePoint, route_points, step_from};

pub const CLEARANCE_HELP: &str = "clearance OLD NEW [ID@T:X,Y[DIR] ...]
One Agent to Goal. NESW or - to stay.
10@2:1,1 cell · 20@1:0,1E east step
T from 0 at departure. Park at Goal.
< > edit · Space walk · , . pause IDs
Old/New hits can overlap. Pause all
required IDs. Keep New paused after.
open-64-g0 · A/06c5b7cf
clearance NNEEEEE EENNEEE 30@2:28,33
Simple walks, no waits. Equal entry toll
at swapped corners. No cheapest rule.
Reverse others' steps for head-ons.
Repeated ID pauses all its records.
Shortest scripts only. No traffic plan.
Max 16384 cells, 256 moves per walk,
64 records, 1024 edits, 8192 bytes.";

const LIMITS: RouteEditLimits = RouteEditLimits {
    ranks: 257,
    edits: 1024,
    bookings: 64,
};

pub(crate) struct Query<'a> {
    old: &'a str,
    new: &'a str,
    bookings: Vec<Booking>,
}

pub(super) fn parse(input: &str) -> Result<Request<'_>, String> {
    if input.len() > 8192 {
        return Err("clearance: limit 8192 input bytes".into());
    }
    let mut parts = input.split_whitespace().skip(1);
    let mut walk = || {
        parts
            .next()
            .filter(|w| *w == "-" || w.bytes().all(|b| b"NESWnesw".contains(&b)))
            .ok_or("clearance needs two NESW walks or -")
    };
    let old = walk()?;
    let new = walk()?;
    let mut bookings = Vec::new();
    let usage = "expected ID@T:X,Y or ID@T:X,YD (D = NESW)";
    let number = |s: &str| {
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(usage);
        }
        s.parse::<usize>().map_err(|_| usage)
    };
    for record in parts {
        if bookings.len() == LIMITS.bookings {
            return Err("clearance: limit 64 booking records".into());
        }
        let (id, event) = record.split_once('@').ok_or(usage)?;
        let (tick, xy) = event.split_once(':').ok_or(usage)?;
        let (x, y) = xy.split_once(',').ok_or(usage)?;
        let (y, dir) = y.split_at(y.find(|c: char| !c.is_ascii_digit()).unwrap_or(y.len()));
        let cell = Point::new(number(x)?, number(y)?);
        let block = match dir.as_bytes() {
            [] => BookingBlock::Cell(cell),
            &[d] => BookingBlock::Step(cell, step_from(cell, d)?),
            _ => return Err(usage.into()),
        };
        bookings.push(Booking {
            ticket: number(id)?,
            tick: number(tick)?,
            block,
        });
    }
    Ok(Request::Clearance(Query { old, new, bookings }))
}

/// Ticket ids hit by the original and replacement walks and the set to pause
/// throughout a shortest edit script. Each entry indexes a corner in the
/// current walk, starting from zero. Indices may repeat.
#[derive(Debug, Clone, Serialize)]
pub struct TicketPlan {
    pub start: [usize; 2],
    pub original: Vec<usize>,
    pub replacement: Vec<usize>,
    pub required: Vec<usize>,
    pub edits: usize,
    pub script: Vec<usize>,
    #[serde(skip)]
    pub(crate) ticket: usize,
}

impl Query<'_> {
    pub(super) fn run(self, grid: &Grid, start: Point, goal: Point) -> (Decision, Vec<RoutePoint>) {
        match self.plan(grid, start, goal) {
            Ok((plan, route)) => (Decision::Clearance(Box::new(plan)), route),
            Err(RouteEditError::DifferentClass) => (Decision::Impossible, vec![]),
            Err(RouteEditError::InvalidBooking) => (
                Decision::Invalid {
                    reason: "booking must use open cells".into(),
                },
                vec![],
            ),
            Err(RouteEditError::InvalidRoute) => (
                Decision::Invalid {
                    reason: "need simple open walks to Goal".into(),
                },
                vec![],
            ),
            Err(error) => (
                Decision::Refused {
                    reason: match error {
                        RouteEditError::Limit => "limit 256 moves or 1024 edits".into(),
                        _ => error.to_string(),
                    },
                },
                vec![],
            ),
        }
    }

    fn plan(
        self,
        grid: &Grid,
        start: Point,
        goal: Point,
    ) -> Result<(TicketPlan, Vec<RoutePoint>), RouteEditError> {
        let walk = |word: &str| {
            if word.len() >= LIMITS.ranks {
                return Err(RouteEditError::Limit);
            }
            let mut cell = start;
            let mut points = vec![start];
            if word != "-" {
                for d in word.bytes() {
                    cell = step_from(cell, d).expect("parsed directions");
                    points.push(cell);
                }
            }
            if cell != goal {
                return Err(RouteEditError::InvalidRoute);
            }
            Ok(points)
        };
        // An impossible pair never reaches the API's booking query. Reject
        // invalid records first rather than certifying a malformed request.
        for booking in &self.bookings {
            let valid = match booking.block {
                BookingBlock::Cell(p) => grid.is_walkable(p),
                BookingBlock::Step(p, q) => grid.is_walkable(p) && grid.is_walkable(q),
            };
            if !valid {
                return Err(RouteEditError::InvalidBooking);
            }
        }
        let old = walk(self.old)?;
        let new = walk(self.new)?;
        let pair = RouteEdit::prepare(grid, &old, &new, LIMITS)?;
        let plan = pair.clearance(&self.bookings)?;
        Ok((
            TicketPlan {
                start: [start.x, start.y],
                original: plan.original,
                replacement: plan.replacement,
                required: plan.required,
                edits: plan.edits,
                script: pair.script()?,
                ticket: 0,
            },
            route_points(&old),
        ))
    }
}

impl TicketPlan {
    pub(super) fn step(
        &self,
        selected: &mut usize,
        forward: bool,
        route: &mut [RoutePoint],
    ) -> bool {
        let Some(next) = selected.checked_add_signed(if forward { 1 } else { -1 }) else {
            return false;
        };
        let Some(&t) = self.script.get(next.min(*selected)) else {
            return false;
        };
        // A corner swap is its own inverse, so stepping back needs no saved walk.
        let (ax, ay) = route[t - 1].as_grid_cell().unwrap();
        let (bx, _) = route[t].as_grid_cell().unwrap();
        let (cx, cy) = route[t + 1].as_grid_cell().unwrap();
        route[t] = if ax == bx {
            RoutePoint::grid(t, cx, ay)
        } else {
            RoutePoint::grid(t, ax, cy)
        };
        *selected = next;
        true
    }
}
