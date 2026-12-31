//! Collision-aware multi-agent pathfinding model, validator, and starter planner.
//!
//! Each cardinal step or wait takes one tick, regardless of terrain cost.
//! Agents may follow one another but may not share a cell or swap cells in
//! one tick. [`MapfProblem::validate_plan`] also requires each agent to stay
//! at its goal from first arrival. [`MapfStarterPlanner`] reserves paths in
//! fixed agent order, without guaranteeing a solution or global optimality.
//!
//! [`reroute_after_closure`] minimizes the number of issued tracks changed
//! by a tile closure. [`DepartureWindows`] finds feasible spawn times and
//! earliest arrivals around fixed traffic. For interchangeable goals,
//! [`MapfTargetAssignment`] bounds total movement and [`BayDelays`] schedules
//! the final occupants of bays with deadlines.
//! Use [`crate::flow_field`] for independent routes to a shared goal.

use std::collections::BTreeMap;

use serde::Deserialize;

mod departures;
pub use departures::{DepartureError, DepartureRange, DepartureWindows};

mod reroute;
pub use reroute::{Reroute, RerouteError, reroute_after_closure};

pub use crate::mapf_target_assignment::{
    BayDelayError, BayDelays, BayRescue, MapfTargetAssignment, TargetAssignment,
    TargetAssignmentError,
};
use crate::{Cell, Grid, Point};

/// One MAPF agent with a static start cell and a static goal cell.
///
/// The agent starts at tick zero. If `start` equals `goal`, it must stay
/// there for the entire plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfAgent {
    /// Opaque key used in plans and conflict reports. Use a distinct ID per agent.
    pub agent_id: String,
    /// Required walkable start cell at timestep 0.
    pub start: Point,
    /// Required walkable goal; plans must reach and then stay on this cell.
    pub goal: Point,
}

impl MapfAgent {
    /// Creates an agent with the given identity and static endpoints.
    #[must_use]
    pub fn new(agent_id: impl Into<String>, start: Point, goal: Point) -> Self {
        Self {
            agent_id: agent_id.into(),
            start,
            goal,
        }
    }
}

/// Reporting objective for a MAPF problem.
///
/// Validation computes both metrics. The label does not change agent priority
/// or move selection in [`MapfStarterPlanner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapfObjective {
    /// Latest first arrival among all agents.
    Makespan,
    /// Sum of first-arrival ticks, including waits before arrival.
    SumOfCosts,
}

impl MapfObjective {
    /// Returns the stable artifact slug for this objective.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Makespan => "makespan",
            Self::SumOfCosts => "sum-of-costs",
        }
    }
}

/// Static-grid MAPF problem: grid, agents, and objective label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfProblem {
    /// Stable problem identity for fixtures and capture reports.
    pub problem_id: String,
    /// Shared static map; movement is 4-way with wait-in-place.
    pub grid: Grid,
    /// Agents in planning order for the starter planner.
    pub agents: Vec<MapfAgent>,
    /// Reporting objective label (does not change validation rules).
    pub objective: MapfObjective,
}

impl MapfProblem {
    /// Validates `plan` against this problem's agents, grid, and conflict rules.
    ///
    /// Paths are matched by agent ID, not by position in the plan. Validation
    /// has no separate deadline: shorter nonempty paths hold their last cell
    /// through the longest supplied path. A shared final cell therefore
    /// conflicts at every tick the agents occupy it together.
    #[must_use]
    pub fn validate_plan(&self, plan: &MapfPlan) -> MapfValidationReport {
        validate_mapf_plan(self, plan)
    }
}

/// Deterministic, bounded MAPF planner with fixed agent priorities.
///
/// Each call starts with empty reservations and plans in problem order.
/// Earlier paths are never rerouted, so failure does not rule out a solution
/// with different reservations. Every returned path includes all ticks
/// from zero through [`Self::max_timesteps`], padding with goal waits.
///
/// [`MapfStarterPlannerOutcome::Failed`] retains only the already planned
/// agents unless final validation failed. In that case all paths are retained
/// and [`MapfStarterPlannerFailure::UnvalidatedPlan`] carries the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapfStarterPlanner {
    max_timesteps: usize,
}

impl MapfStarterPlanner {
    /// Largest inclusive horizon accepted by [`Self::new`] without clamping.
    pub const MAX_TIMESTEPS: usize = 1 << 20;

    /// Creates a bounded starter planner with an inclusive maximum timestep.
    ///
    /// Values above [`Self::MAX_TIMESTEPS`] are clamped. A horizon of zero
    /// permits only the starting positions. The default horizon is 64.
    #[must_use]
    pub const fn new(max_timesteps: usize) -> Self {
        let max_timesteps = if max_timesteps > Self::MAX_TIMESTEPS {
            Self::MAX_TIMESTEPS
        } else {
            max_timesteps
        };
        Self { max_timesteps }
    }

    /// Inclusive maximum timestep used for search and path padding.
    #[must_use]
    pub const fn max_timesteps(self) -> usize {
        self.max_timesteps
    }

    /// Builds a plan and validates it before reporting success.
    ///
    /// For each agent the search targets the earliest tick from which it can
    /// hold its goal around earlier reservations. Ties favor smaller Manhattan
    /// distance to the goal at the first differing step, then [`Point`] order.
    /// The search can pass through a goal before it is free to hold. Final
    /// validation rejects such a path with [`MapfConflict::GoalDeparted`]
    /// rather than retrying with a different route.
    #[must_use]
    pub fn plan(&self, problem: &MapfProblem) -> MapfStarterPlannerResult {
        let mut reservations = ReservationTable::new(
            problem.grid.height(),
            problem.grid.cell_count(),
            problem.agents.len(),
        );
        let mut scratch = PlannerScratch::default();
        let mut planned_paths = Vec::with_capacity(problem.agents.len());

        for (index, agent) in problem.agents.iter().enumerate() {
            let path = match self.plan_agent_path(problem, agent, &reservations, &mut scratch) {
                Ok(path) => path,
                Err(reason) => {
                    return MapfStarterPlannerResult::failed(reason, MapfPlan::new(planned_paths));
                }
            };

            if index + 1 < problem.agents.len() {
                reservations.reserve_path(&path);
            }
            planned_paths.push(MapfAgentPath::new(
                agent.agent_id.clone(),
                pad_path_to_horizon(path, self.max_timesteps),
            ));
        }

        let plan = MapfPlan::new(planned_paths);
        let validation = problem.validate_plan(&plan);
        if validation.valid {
            MapfStarterPlannerResult::solved(plan, validation)
        } else {
            MapfStarterPlannerResult::failed(
                MapfStarterPlannerFailure::UnvalidatedPlan { validation },
                plan,
            )
        }
    }

    fn plan_agent_path(
        &self,
        problem: &MapfProblem,
        agent: &MapfAgent,
        reservations: &ReservationTable,
        scratch: &mut PlannerScratch,
    ) -> Result<Vec<Point>, MapfStarterPlannerFailure> {
        if !problem.grid.is_walkable(agent.start) {
            return Err(MapfStarterPlannerFailure::InvalidStart {
                agent_id: agent.agent_id.clone(),
                point: agent.start,
            });
        }
        if !problem.grid.is_walkable(agent.goal) {
            return Err(MapfStarterPlannerFailure::InvalidGoal {
                agent_id: agent.agent_id.clone(),
                point: agent.goal,
            });
        }
        if reservations.vertex_reserved(0, agent.start) {
            return Err(MapfStarterPlannerFailure::StartReserved {
                agent_id: agent.agent_id.clone(),
                point: agent.start,
            });
        }

        let no_path = || MapfStarterPlannerFailure::NoPathWithinHorizon {
            agent_id: agent.agent_id.clone(),
            max_timesteps: self.max_timesteps,
        };
        // A shared goal cannot be held through the horizon. A goal crossed
        // but not held by earlier agents is free from `min_hold` onward.
        let distance = manhattan_distance(agent.start, agent.goal);
        let min_hold = reservations.earliest_hold(agent.goal);
        if distance > self.max_timesteps
            || min_hold > self.max_timesteps
            || reservations.is_held(agent.goal)
        {
            return Err(no_path());
        }
        let grid = &problem.grid;
        // Among distance-reducing moves, Point order is left, vertical, right.
        let direct_step = |point: Point, timestep| {
            let legal = |next| {
                grid.is_walkable(next) && reservations.transition_allowed(timestep, point, next)
            };
            if point.x > agent.goal.x {
                let left = Point::new(point.x - 1, point.y);
                if legal(left) {
                    return Some(left);
                }
            }
            if point.y != agent.goal.y {
                let y = if point.y > agent.goal.y {
                    point.y - 1
                } else {
                    point.y + 1
                };
                let vertical = Point::new(point.x, y);
                if legal(vertical) {
                    return Some(vertical);
                }
            }
            if point.x < agent.goal.x {
                let right = Point::new(point.x + 1, point.y);
                return legal(right).then_some(right);
            }
            None
        };
        // On one axis, moving whenever possible reaches each cell as early as
        // any route with just forward steps and waits. Leaving the line costs
        // at least two extra steps and loses the tie to a legal wait.
        let waits = if agent.start.x == agent.goal.x || agent.start.y == agent.goal.y {
            (self.max_timesteps - distance).min(2)
        } else {
            0
        };
        if let Some(path) =
            preferred_shortest_path(agent, reservations, distance, waits, direct_step)
        {
            return Ok(path);
        }

        // If another agent enters the start immediately, waiting is impossible.
        // Check for a legal exit before starting a full search.
        if reservations.vertex_reserved(1, agent.start) {
            let mut can_leave = false;
            grid.for_each_neighbor4(agent.start, |next, _| {
                can_leave = can_leave || reservations.transition_allowed(0, agent.start, next);
            });
            if !can_leave {
                return Err(no_path());
            }
        }

        let xs = agent.start.x.min(agent.goal.x)..=agent.start.x.max(agent.goal.x);
        let mut ys = agent.start.y.min(agent.goal.y)..=agent.start.y.max(agent.goal.y);
        // Each step outside the endpoint rectangle must be undone. Include
        // one extra cell for neighbor probes before the horizon check.
        let margin = (self.max_timesteps - distance) / 2 + 1;
        let left = xs.start().saturating_sub(margin);
        let top = ys.start().saturating_sub(margin);
        let width = grid.width().min(xs.end() + margin + 1) - left;
        let height = grid.height().min(ys.end() + margin + 1) - top;

        // Use the bitset search while one bit per cell and timestep fits in
        // 4 MiB. Prefer the whole grid, whose walkability mask all agents share,
        // over the window above, which still holds every route within the
        // horizon. Larger searches continue with the timed search below.
        const MAX_BITSET_WORDS: usize = 524_288;
        let full_wpr = grid.width().div_ceil(64);
        let full_layer_words = grid.height().saturating_mul(full_wpr);
        let sub_wpr = width.div_ceil(64);
        let sub_layer_words = height.saturating_mul(sub_wpr);
        let layers = self.max_timesteps + 1;
        if full_layer_words > 0
            && full_layer_words
                .checked_mul(layers)
                .is_some_and(|w| w <= MAX_BITSET_WORDS)
        {
            return self
                .plan_agent_bit_parallel(
                    grid,
                    agent,
                    reservations,
                    scratch,
                    0,
                    0,
                    grid.width(),
                    grid.height(),
                    min_hold,
                    true,
                )
                .ok_or_else(no_path);
        }
        if sub_layer_words > 0
            && sub_layer_words
                .checked_mul(layers)
                .is_some_and(|w| w <= MAX_BITSET_WORDS)
        {
            return self
                .plan_agent_bit_parallel(
                    grid,
                    agent,
                    reservations,
                    scratch,
                    left,
                    top,
                    width,
                    height,
                    min_hold,
                    false,
                )
                .ok_or_else(no_path);
        }

        let slot = |p: Point| (p.y - top) * width + (p.x - left);
        scratch.hops.clear();
        // Skip the optional distance field below 64 cells or above 4 MiB.
        // In an open endpoint rectangle it would repeat the direct search.
        if (64..=1 << 20).contains(&(width * height))
            && !ys.all(|y| xs.clone().all(|x| grid.is_walkable(Point::new(x, y))))
        {
            // Ignore reservations to lower-bound the remaining time around walls.
            // At start discovery, any still-unseen cell on a feasible route
            // is at least as far from the goal as the start.
            scratch.hops.resize(width * height, u32::MAX);
            scratch.hops[slot(agent.goal)] = 0;
            scratch.frontier.clear();
            scratch.next.clear();
            scratch.frontier.push(agent.goal);
            let mut distance = 0;
            while scratch.hops[slot(agent.start)] == u32::MAX {
                if scratch.frontier.is_empty() {
                    return Err(no_path());
                }
                distance += 1;
                scratch.next.clear();
                for &point in &scratch.frontier {
                    grid.for_each_neighbor4(point, |neighbor, _| {
                        let neighbor_slot = slot(neighbor);
                        if scratch.hops[neighbor_slot] == u32::MAX
                            && manhattan_distance(agent.start, neighbor) + distance
                                <= self.max_timesteps
                        {
                            scratch.hops[neighbor_slot] = distance as u32;
                            scratch.next.push(neighbor);
                        }
                    });
                }
                std::mem::swap(&mut scratch.frontier, &mut scratch.next);
            }
            let hops = scratch.hops.as_slice();
            let detour_step = |point, timestep| {
                let mut best = None;
                grid.for_each_neighbor4(point, |next, _| {
                    let key = (manhattan_distance(next, agent.goal), next);
                    if hops[slot(next)] as usize == distance - timestep - 1
                        && best.is_none_or(|prior| key < prior)
                        && reservations.transition_allowed(timestep, point, next)
                    {
                        best = Some(key);
                    }
                });
                best.map(|(_, next)| next)
            };
            if let Some(path) =
                preferred_shortest_path(agent, reservations, distance, 0, detour_step)
            {
                return Ok(path);
            }
        }
        // Consult `hops` only below the start's distance, where every viable
        // cell has a label. A zero bound skips the lookup on an empty field.
        let hops = scratch.hops.as_slice();
        let lower_bound = hops.get(slot(agent.start)).copied().unwrap_or_default();
        // Each breadth-first layer is one timestep. Append the next layer in
        // move order and keep earlier entries as stable parent links.
        let states = &mut scratch.states;
        states.clear();
        states.push(SearchNode {
            point: agent.start,
            parent: 0,
        });
        let seen = &mut scratch.seen;
        seen.clear();
        seen.resize(width * height, false);
        // The tentative deadline adds one tick per earlier agent, at least
        // two for a detour. A miss still requires a full-horizon search.
        let min_arrival = distance.max(lower_bound as usize).max(min_hold);
        if min_arrival > self.max_timesteps {
            return Err(no_path());
        }
        let estimate = min_arrival + reservations.held_len().max(2);
        let mut deadline = if estimate < self.max_timesteps
            && !reservations.departures.is_empty()
            && !reservations.has_departure_from(estimate, agent.goal)
        {
            estimate
        } else {
            self.max_timesteps
        };
        loop {
            seen[slot(agent.start)] = true;
            let mut first = 0;
            for timestep in 0..=deadline {
                let end = states.len();
                if first == end {
                    break;
                }
                // While reservations change, deduplicate only within a timestep:
                // a later visit may unlock a move. Once all earlier agents hold
                // their goals, the earliest visit dominates every later one.
                if timestep < reservations.departures.len() {
                    for node in &states[first..end] {
                        seen[slot(node.point)] = false;
                    }
                }
                for index in first..end {
                    let point = states[index].point;
                    if point == agent.goal && !reservations.has_departure_from(timestep, point) {
                        return Ok(reconstruct_timed_path(states, index, timestep));
                    }
                    if timestep == deadline {
                        continue;
                    }

                    let remaining = deadline - timestep - 1;
                    let mut siblings = [(0usize, Point::new(0, 0)); 5];
                    let mut sibling_count = 0usize;
                    let mut enqueue = |next: Point| {
                        let next_slot = slot(next);
                        if !seen[next_slot]
                            && (lower_bound as usize <= remaining
                                || hops[next_slot] as usize <= remaining)
                        {
                            let dist = manhattan_distance(next, agent.goal);
                            if dist <= remaining
                                && reservations.transition_allowed(timestep, point, next)
                            {
                                seen[next_slot] = true;
                                siblings[sibling_count] = (dist, next);
                                sibling_count += 1;
                            }
                        }
                    };
                    enqueue(point); // Wait in place.
                    grid.for_each_neighbor4(point, |next, _| enqueue(next));
                    // Sort only siblings so earlier parents retain priority.
                    for i in 1..sibling_count {
                        let item = siblings[i];
                        let mut j = i;
                        while j > 0 && siblings[j - 1] > item {
                            siblings[j] = siblings[j - 1];
                            j -= 1;
                        }
                        siblings[j] = item;
                    }
                    for &(_, next) in &siblings[..sibling_count] {
                        states.push(SearchNode {
                            point: next,
                            parent: index,
                        });
                    }
                }
                first = end;
            }
            if deadline == self.max_timesteps {
                return Err(no_path());
            }
            deadline = self.max_timesteps;
            states.truncate(1);
            seen.fill(false);
        }
    }

    // The window must contain every route within the horizon. Forward masks
    // track reachable cells by tick; backward masks retain continuations to
    // the earliest reachable goal tick at or after `min_hold`. Reservations
    // depend only on cells and time. Whether the agent previously visited
    // its own goal is checked separately by final validation.
    #[allow(clippy::too_many_arguments)]
    fn plan_agent_bit_parallel(
        &self,
        grid: &Grid,
        agent: &MapfAgent,
        reservations: &ReservationTable,
        scratch: &mut PlannerScratch,
        left: usize,
        top: usize,
        sub_w: usize,
        sub_h: usize,
        min_hold: usize,
        use_full_grid: bool,
    ) -> Option<Vec<Point>> {
        let wpr = sub_w.div_ceil(64);
        let layer_words = sub_h * wpr;
        let max_t = self.max_timesteps;

        // Pack walkable cells into row-aligned u64 words (cached across agents for full grid).
        if use_full_grid {
            if !scratch.full_walkable_ready {
                scratch.full_walkable.clear();
                scratch.full_walkable.resize(layer_words, 0);
                let cells = grid.cells();
                for y in 0..sub_h {
                    let row_cells = &cells[y * sub_w..(y + 1) * sub_w];
                    let row_words = &mut scratch.full_walkable[y * wpr..(y + 1) * wpr];
                    for (x, &cell) in row_cells.iter().enumerate() {
                        if cell == crate::grid::Cell::Open {
                            row_words[x >> 6] |= 1u64 << (x & 63);
                        }
                    }
                }
                scratch.full_walkable_ready = true;
            }
            scratch.open_mask.clear();
            scratch.open_mask.extend_from_slice(&scratch.full_walkable);
        } else {
            scratch.open_mask.clear();
            scratch.open_mask.resize(layer_words, 0);
            let grid_w = grid.width();
            let cells = grid.cells();
            for ry in 0..sub_h {
                let row_cells =
                    &cells[(top + ry) * grid_w + left..(top + ry) * grid_w + left + sub_w];
                let row_words = &mut scratch.open_mask[ry * wpr..(ry + 1) * wpr];
                for (rx, &cell) in row_cells.iter().enumerate() {
                    if cell == crate::grid::Cell::Open {
                        row_words[rx >> 6] |= 1u64 << (rx & 63);
                    }
                }
            }
        }

        let in_sub =
            |p: Point| p.x >= left && p.x < left + sub_w && p.y >= top && p.y < top + sub_h;
        let bit_pos = |p: Point| -> (usize, u64) {
            let rx = p.x - left;
            let ry = p.y - top;
            (ry * wpr + (rx >> 6), 1u64 << (rx & 63))
        };

        // A hold removes a cell from the open mask for all subsequent layers.
        scratch.hold_order.clear();
        scratch.hold_order.extend_from_slice(&reservations.holds);
        scratch.hold_order.sort_unstable_by_key(|&(t, _)| t);
        let mut hold_cursor = 0usize;
        while hold_cursor < scratch.hold_order.len() && scratch.hold_order[hold_cursor].0 == 0 {
            let pt = scratch.hold_order[hold_cursor].1;
            if in_sub(pt) {
                let (w, m) = bit_pos(pt);
                scratch.open_mask[w] &= !m;
            }
            hold_cursor += 1;
        }

        let s_ry = agent.start.y - top;
        let g_ry = agent.goal.y - top;
        let (start_word, start_mask) = bit_pos(agent.start);
        let (goal_word, goal_mask) = bit_pos(agent.goal);

        let total_words = layer_words * (max_t + 1);
        scratch.reach_bits.clear();
        scratch.reach_bits.resize(total_words, 0);
        scratch.reach_bits[start_word] = start_mask;

        let mut t_star = None;
        for t in 0..max_t {
            let next_t = t + 1;
            while hold_cursor < scratch.hold_order.len()
                && scratch.hold_order[hold_cursor].0 <= next_t
            {
                let pt = scratch.hold_order[hold_cursor].1;
                if in_sub(pt) {
                    let (w, m) = bit_pos(pt);
                    scratch.open_mask[w] &= !m;
                }
                hold_cursor += 1;
            }

            // Only these rows can be reached by `next_t` and still lead to the
            // goal row within the horizon. All other rows stay zero.
            let rem = max_t - next_t;
            let y_lo = s_ry.saturating_sub(next_t).max(g_ry.saturating_sub(rem));
            let y_hi = (s_ry + next_t).min(g_ry + rem).min(sub_h - 1);
            if y_lo > y_hi {
                return None;
            }

            let base_cur = t * layer_words;
            let base_next = next_t * layer_words;
            let (before, after) = scratch.reach_bits.split_at_mut(base_next);
            let cur_layer = &before[base_cur..base_cur + layer_words];
            let next_layer = &mut after[..layer_words];
            let open = scratch.open_mask.as_slice();

            // Spread each cell to itself and its four neighbors. The open mask
            // also drops bits shifted past the end of a row.
            let mut any_set = 0u64;
            if wpr == 1 {
                for ry in y_lo..=y_hi {
                    let cur = cur_layer[ry];
                    let up = if ry > 0 { cur_layer[ry - 1] } else { 0 };
                    let down = if ry + 1 < sub_h { cur_layer[ry + 1] } else { 0 };
                    let val = (cur | (cur << 1) | (cur >> 1) | up | down) & open[ry];
                    next_layer[ry] = val;
                    any_set |= val;
                }
            } else {
                for ry in y_lo..=y_hi {
                    let row_off = ry * wpr;
                    let cur_row = &cur_layer[row_off..row_off + wpr];
                    let up_row = if ry > 0 {
                        Some(&cur_layer[row_off - wpr..row_off])
                    } else {
                        None
                    };
                    let down_row = if ry + 1 < sub_h {
                        Some(&cur_layer[row_off + wpr..row_off + 2 * wpr])
                    } else {
                        None
                    };
                    let next_row = &mut next_layer[row_off..row_off + wpr];
                    let open_row = &open[row_off..row_off + wpr];
                    for wi in 0..wpr {
                        let cur = cur_row[wi];
                        let left_in = if wi > 0 { cur_row[wi - 1] >> 63 } else { 0 };
                        let right_in = if wi + 1 < wpr {
                            cur_row[wi + 1] << 63
                        } else {
                            0
                        };
                        let up = up_row.map_or(0, |r| r[wi]);
                        let down = down_row.map_or(0, |r| r[wi]);
                        let val = (cur | (cur << 1) | left_in | (cur >> 1) | right_in | up | down)
                            & open_row[wi];
                        next_row[wi] = val;
                        any_set |= val;
                    }
                }
            }

            if any_set == 0 {
                return None;
            }

            // Clear vertex reservations at next_t from moving agents.
            if let Some(next_moves) = reservations.moves_at.get(next_t) {
                for &(from_pt, _) in next_moves {
                    if in_sub(from_pt) {
                        let (w, m) = bit_pos(from_pt);
                        next_layer[w] &= !m;
                    }
                }
            }

            // An earlier agent moves u -> v at timestep t, so v -> u would swap
            // edges. The earlier agent occupies u at t, which also rules out a
            // wait there. Drop u unless another reached neighbor leads into it.
            if let Some(cur_moves) = reservations.moves_at.get(t) {
                for &(u, v) in cur_moves {
                    if u == v || !in_sub(u) || !in_sub(v) {
                        continue;
                    }
                    let (uw, um) = bit_pos(u);
                    if (next_layer[uw] & um) == 0 {
                        continue;
                    }
                    let (vw, vm) = bit_pos(v);
                    if (cur_layer[vw] & vm) == 0 {
                        continue;
                    }
                    let mut supported = false;
                    grid.for_each_neighbor4(u, |w_pt, _| {
                        if !supported && w_pt != v && in_sub(w_pt) {
                            let (ww, wm) = bit_pos(w_pt);
                            if (cur_layer[ww] & wm) != 0 {
                                supported = true;
                            }
                        }
                    });
                    if !supported {
                        next_layer[uw] &= !um;
                    }
                }
            }

            if next_t >= min_hold && (next_layer[goal_word] & goal_mask) != 0 {
                t_star = Some(next_t);
                break;
            }
        }

        let t_star = t_star?;

        // Walk back from the goal at t_star and overwrite each forward layer
        // with its intersection. Rows outside the narrower backward band keep
        // stale forward bits: `prev_lo` and `prev_hi` hide them from the next
        // layer, and the distance test hides them from route extraction.
        scratch.back_tmp.clear();
        scratch.back_tmp.resize(layer_words, 0);
        let goal_base = t_star * layer_words;
        scratch.reach_bits[goal_base..goal_base + layer_words].fill(0);
        scratch.reach_bits[goal_base + goal_word] = goal_mask;

        let mut prev_lo = g_ry;
        let mut prev_hi = g_ry;
        for t in (0..t_star).rev() {
            let rem = t_star - t;
            let y_lo = s_ry.saturating_sub(t).max(g_ry.saturating_sub(rem));
            let y_hi = (s_ry + t).min(g_ry + rem).min(sub_h - 1);

            let base_t = t * layer_words;
            let base_next = (t + 1) * layer_words;
            let (before, after) = scratch.reach_bits.split_at_mut(base_next);
            let fwd_layer = &mut before[base_t..base_t + layer_words];
            let next_back = &after[..layer_words];
            let tmp = scratch.back_tmp.as_mut_slice();

            if wpr == 1 {
                for ry in y_lo..=y_hi {
                    let cur = if ry >= prev_lo && ry <= prev_hi {
                        next_back[ry]
                    } else {
                        0
                    };
                    let up = if ry > prev_lo && ry - 1 <= prev_hi {
                        next_back[ry - 1]
                    } else {
                        0
                    };
                    let down = if ry + 1 < sub_h && ry + 1 >= prev_lo && ry < prev_hi {
                        next_back[ry + 1]
                    } else {
                        0
                    };
                    tmp[ry] = (cur | (cur << 1) | (cur >> 1) | up | down) & fwd_layer[ry];
                }
            } else {
                for ry in y_lo..=y_hi {
                    let row_off = ry * wpr;
                    let cur_row = if ry >= prev_lo && ry <= prev_hi {
                        Some(&next_back[row_off..row_off + wpr])
                    } else {
                        None
                    };
                    let up_row = if ry > prev_lo && ry - 1 <= prev_hi {
                        Some(&next_back[row_off - wpr..row_off])
                    } else {
                        None
                    };
                    let down_row = if ry + 1 < sub_h && ry + 1 >= prev_lo && ry < prev_hi {
                        Some(&next_back[row_off + wpr..row_off + 2 * wpr])
                    } else {
                        None
                    };
                    let fwd_row = &fwd_layer[row_off..row_off + wpr];
                    let tmp_row = &mut tmp[row_off..row_off + wpr];
                    for wi in 0..wpr {
                        let (cur, left_in, right_in) = if let Some(cr) = cur_row {
                            (
                                cr[wi],
                                if wi > 0 { cr[wi - 1] >> 63 } else { 0 },
                                if wi + 1 < wpr { cr[wi + 1] << 63 } else { 0 },
                            )
                        } else {
                            (0, 0, 0)
                        };
                        let up = up_row.map_or(0, |r| r[wi]);
                        let down = down_row.map_or(0, |r| r[wi]);
                        tmp_row[wi] =
                            (cur | (cur << 1) | left_in | (cur >> 1) | right_in | up | down)
                                & fwd_row[wi];
                    }
                }
            }

            // Mirror of the forward swap check. The earlier agent occupies v at
            // t + 1, so a wait there is impossible and v -> u would swap edges.
            // Drop v unless another kept neighbor leads on.
            if let Some(cur_moves) = reservations.moves_at.get(t) {
                for &(u, v) in cur_moves {
                    if u == v || !in_sub(u) || !in_sub(v) {
                        continue;
                    }
                    let v_ry = v.y - top;
                    let u_ry = u.y - top;
                    if v_ry < y_lo || v_ry > y_hi || u_ry < prev_lo || u_ry > prev_hi {
                        continue;
                    }
                    let (vw, vm) = bit_pos(v);
                    if (tmp[vw] & vm) == 0 {
                        continue;
                    }
                    let (uw, um) = bit_pos(u);
                    if (next_back[uw] & um) == 0 {
                        continue;
                    }
                    let mut supported = false;
                    grid.for_each_neighbor4(v, |w_pt, _| {
                        if !supported && w_pt != u && in_sub(w_pt) {
                            let w_ry = w_pt.y - top;
                            if w_ry >= prev_lo && w_ry <= prev_hi {
                                let (ww, wm) = bit_pos(w_pt);
                                if (next_back[ww] & wm) != 0 {
                                    supported = true;
                                }
                            }
                        }
                    });
                    if !supported {
                        tmp[vw] &= !vm;
                    }
                }
            }

            fwd_layer[y_lo * wpr..(y_hi + 1) * wpr]
                .copy_from_slice(&tmp[y_lo * wpr..(y_hi + 1) * wpr]);
            prev_lo = y_lo;
            prev_hi = y_hi;
        }

        // Use the timed search's (distance to goal, cell) tie order. The
        // masks certify a continuation from a cell, not the edge entering
        // it, so each candidate step still needs a swap check.
        let mut path = Vec::with_capacity(t_star + 1);
        let mut cur = agent.start;
        path.push(cur);
        for t in 0..t_star {
            let rem = t_star - (t + 1);
            let next_base = (t + 1) * layer_words;
            let next_layer = &scratch.reach_bits[next_base..next_base + layer_words];
            let mut best: Option<(usize, Point)> = None;
            let mut consider = |cand: Point| {
                let dist = manhattan_distance(cand, agent.goal);
                if dist <= rem && in_sub(cand) {
                    let key = (dist, cand);
                    if best.is_none_or(|prior| key < prior) {
                        let (cw, cm) = bit_pos(cand);
                        if (next_layer[cw] & cm) != 0
                            && reservations.transition_allowed(t, cur, cand)
                        {
                            best = Some(key);
                        }
                    }
                }
            };
            consider(cur);
            grid.for_each_neighbor4(cur, |next, _| consider(next));
            let (_, next) = best?;
            cur = next;
            path.push(cur);
        }
        Some(path)
    }
}

impl Default for MapfStarterPlanner {
    fn default() -> Self {
        Self::new(64)
    }
}

/// Result from the bounded MAPF starter planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfStarterPlannerResult {
    /// Explicit solved or failed payload.
    pub outcome: MapfStarterPlannerOutcome,
}

impl MapfStarterPlannerResult {
    /// Returns true when the outcome is a validated full plan.
    #[must_use]
    pub const fn is_solved(&self) -> bool {
        matches!(self.outcome, MapfStarterPlannerOutcome::Solved { .. })
    }

    /// Returns only a complete plan that passed validation.
    #[must_use]
    pub const fn solved_plan(&self) -> Option<&MapfPlan> {
        match &self.outcome {
            MapfStarterPlannerOutcome::Solved { plan, .. } => Some(plan),
            MapfStarterPlannerOutcome::Failed { .. } => None,
        }
    }

    /// On failure, returns the planned prefix or all paths if validation failed.
    #[must_use]
    pub const fn partial_plan(&self) -> Option<&MapfPlan> {
        match &self.outcome {
            MapfStarterPlannerOutcome::Solved { .. } => None,
            MapfStarterPlannerOutcome::Failed { partial_plan, .. } => Some(partial_plan),
        }
    }

    /// Both outcomes carry a plan, possibly empty or invalid on failure.
    /// Use [`Self::solved_plan`] to require a validated plan.
    #[must_use]
    pub const fn plan(&self) -> Option<&MapfPlan> {
        match &self.outcome {
            MapfStarterPlannerOutcome::Solved { plan, .. } => Some(plan),
            MapfStarterPlannerOutcome::Failed { partial_plan, .. } => Some(partial_plan),
        }
    }

    /// Returns the validation report when present (solved plans always include one;
    /// failed plans include it only for [`MapfStarterPlannerFailure::UnvalidatedPlan`]).
    #[must_use]
    pub const fn validation_report(&self) -> Option<&MapfValidationReport> {
        match &self.outcome {
            MapfStarterPlannerOutcome::Solved { validation, .. } => Some(validation),
            MapfStarterPlannerOutcome::Failed {
                reason: MapfStarterPlannerFailure::UnvalidatedPlan { validation, .. },
                ..
            } => Some(validation),
            MapfStarterPlannerOutcome::Failed { .. } => None,
        }
    }

    fn solved(plan: MapfPlan, validation: MapfValidationReport) -> Self {
        Self {
            outcome: MapfStarterPlannerOutcome::Solved { plan, validation },
        }
    }

    fn failed(reason: MapfStarterPlannerFailure, partial_plan: MapfPlan) -> Self {
        Self {
            outcome: MapfStarterPlannerOutcome::Failed {
                reason,
                partial_plan,
            },
        }
    }
}

/// A validated plan or the paths retained at the point of failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapfStarterPlannerOutcome {
    /// All agents have paths and the report contains no conflicts.
    Solved {
        plan: MapfPlan,
        validation: MapfValidationReport,
    },
    /// Planning stopped early or post-plan validation failed.
    Failed {
        reason: MapfStarterPlannerFailure,
        /// Planned prefix (possibly empty), or all paths if final validation failed.
        partial_plan: MapfPlan,
    },
}

/// Reason the starter planner stopped without a validated plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapfStarterPlannerFailure {
    /// Agent start is blocked or out of bounds.
    InvalidStart { agent_id: String, point: Point },
    /// Agent goal is blocked or out of bounds.
    InvalidGoal { agent_id: String, point: Point },
    /// Another agent already reserved the start vertex at timestep 0.
    StartReserved { agent_id: String, point: Point },
    /// No path found within the inclusive horizon given earlier reservations.
    NoPathWithinHorizon {
        agent_id: String,
        max_timesteps: usize,
    },
    /// All agents have paths, but final validation found conflicts.
    UnvalidatedPlan { validation: MapfValidationReport },
}

/// Time-indexed path for one agent (`positions[t]` is the cell at timestep `t`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfAgentPath {
    /// Matches a problem agent ID for validation. [`DepartureWindows`] ignores IDs.
    pub agent_id: String,
    /// Positions from timestep 0. Validation treats trailing waits as implicit.
    pub positions: Vec<Point>,
}

impl MapfAgentPath {
    /// Creates a time-indexed path; does not validate geometry or conflicts.
    #[must_use]
    pub fn new(agent_id: impl Into<String>, positions: Vec<Point>) -> Self {
        Self {
            agent_id: agent_id.into(),
            positions,
        }
    }
}

/// Time-stepped multi-agent plan indexed by agent paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfPlan {
    /// One path per planned agent. Order affects swap reports, not ID matching.
    pub agent_paths: Vec<MapfAgentPath>,
}

impl MapfPlan {
    /// Creates a plan from agent paths without running validation.
    #[must_use]
    pub fn new(agent_paths: Vec<MapfAgentPath>) -> Self {
        Self { agent_paths }
    }
}

/// Validation issue or conflict found in a MAPF plan.
///
/// Structural issues (missing paths, illegal moves) are reported alongside
/// multi-agent vertex and edge-swap conflicts. Any non-empty conflict list
/// makes [`MapfValidationReport::valid`] false.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapfConflict {
    /// Problem start is not walkable.
    InvalidStart { agent_id: String, point: Point },
    /// Problem goal is not walkable.
    InvalidGoal { agent_id: String, point: Point },
    /// Agent path has zero positions.
    EmptyAgentPath { agent_id: String },
    /// Problem agent has no path entry in the plan.
    MissingAgentPath { agent_id: String },
    /// Plan path references an unknown agent ID.
    UnknownAgentPath { agent_id: String },
    /// More than one path for the same agent ID.
    DuplicateAgentPath { agent_id: String },
    /// Path timestep 0 does not match the problem start.
    StartMismatch {
        agent_id: String,
        expected: Point,
        actual: Point,
    },
    /// Path visits a cell outside the grid.
    OutOfBoundsCell {
        agent_id: String,
        timestep: usize,
        point: Point,
    },
    /// Path visits a blocked cell.
    BlockedCell {
        agent_id: String,
        timestep: usize,
        point: Point,
    },
    /// The step ending at `timestep` is not a wait or cardinal move on open cells.
    IllegalTransition {
        agent_id: String,
        timestep: usize,
        from: Point,
        to: Point,
    },
    /// Path never occupies the agent goal.
    GoalNotReached {
        agent_id: String,
        expected: Point,
        actual: Point,
    },
    /// Agent left the goal after first arrival.
    GoalDeparted {
        agent_id: String,
        timestep: usize,
        goal: Point,
        actual: Point,
    },
    /// Agents sharing a cell at one tick, with IDs in sorted order.
    Vertex {
        timestep: usize,
        point: Point,
        agent_ids: Vec<String>,
    },
    /// Two agents exchange cells in the step ending at `timestep`.
    /// `from` and `to` describe `agent_a`, the earlier path in plan order.
    EdgeSwap {
        timestep: usize,
        from: Point,
        to: Point,
        agent_a: String,
        agent_b: String,
    },
}

impl MapfConflict {
    /// Returns the stable kebab-case kind label for capture/export.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::InvalidStart { .. } => "invalid-start",
            Self::InvalidGoal { .. } => "invalid-goal",
            Self::EmptyAgentPath { .. } => "empty-agent-path",
            Self::MissingAgentPath { .. } => "missing-agent-path",
            Self::UnknownAgentPath { .. } => "unknown-agent-path",
            Self::DuplicateAgentPath { .. } => "duplicate-agent-path",
            Self::StartMismatch { .. } => "start-mismatch",
            Self::OutOfBoundsCell { .. } => "out-of-bounds-cell",
            Self::BlockedCell { .. } => "blocked-cell",
            Self::IllegalTransition { .. } => "illegal-transition",
            Self::GoalNotReached { .. } => "goal-not-reached",
            Self::GoalDeparted { .. } => "goal-departed",
            Self::Vertex { .. } => "vertex",
            Self::EdgeSwap { .. } => "edge-swap",
        }
    }
}

/// Objective metrics count timesteps up to first arrival, excluding goal holds.
///
/// On invalid plans, a nonempty path that misses its goal contributes its
/// last timestep. Missing and empty paths contribute zero. For duplicate
/// paths, only the last entry for a given ID contributes to the metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapfPlanMetrics {
    /// Maximum first-arrival timestep across agents with paths.
    pub makespan: usize,
    /// Sum of first-arrival timesteps across agents with paths.
    pub sum_of_costs: usize,
}

/// Complete MAPF plan validation result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfValidationReport {
    /// True only when `conflicts` is empty.
    pub valid: bool,
    /// Structural issues and multi-agent conflicts in discovery order.
    pub conflicts: Vec<MapfConflict>,
    /// Makespan and sum-of-costs computed from first arrivals.
    pub metrics: MapfPlanMetrics,
}

/// Buffers shared by the agents of one [`MapfStarterPlanner::plan`] call.
///
/// Each search resets what it uses, except `full_walkable`: the grid cannot
/// change during the call. Bit masks start every row on a new word.
#[derive(Default)]
struct PlannerScratch {
    hops: Vec<u32>,
    frontier: Vec<Point>,
    next: Vec<Point>,
    states: Vec<SearchNode>,
    seen: Vec<bool>,
    full_walkable: Vec<u64>,
    full_walkable_ready: bool,
    /// Walkable cells not yet held for good at the current timestep.
    open_mask: Vec<u64>,
    /// Consecutive cell masks, one per timestep from 0 through the horizon.
    reach_bits: Vec<u64>,
    back_tmp: Vec<u64>,
    hold_order: Vec<(usize, Point)>,
}

struct SearchNode {
    point: Point,
    parent: usize,
}

/// Arrival timestep of the agent that holds each goal cell from then on. In the
/// dense form `u32::MAX` marks a cell that nobody holds.
enum HeldTable {
    Dense { times: Vec<u32>, count: usize },
    Sparse(BTreeMap<usize, usize>),
}

impl HeldTable {
    fn len(&self) -> usize {
        match self {
            Self::Dense { count, .. } => *count,
            Self::Sparse(map) => map.len(),
        }
    }

    fn contains(&self, idx: usize) -> bool {
        match self {
            Self::Dense { times, .. } => times[idx] != u32::MAX,
            Self::Sparse(map) => map.contains_key(&idx),
        }
    }

    fn held_at_or_before(&self, idx: usize, timestep: usize) -> bool {
        match self {
            Self::Dense { times, .. } => (times[idx] as usize) <= timestep,
            Self::Sparse(map) => map.get(&idx).is_some_and(|&t| t <= timestep),
        }
    }

    fn insert(&mut self, idx: usize, arrival: usize) {
        match self {
            Self::Dense { times, count } => {
                if times[idx] == u32::MAX {
                    *count += 1;
                }
                times[idx] = arrival as u32;
            }
            Self::Sparse(map) => {
                map.insert(idx, arrival);
            }
        }
    }
}

/// One past the last timestep at which an earlier agent leaves or waits in each
/// cell; zero means never. Unless the cell is held, it is free from then on.
enum LastDeparture {
    Dense(Vec<u32>),
    Sparse(BTreeMap<usize, usize>),
}

impl LastDeparture {
    fn record(&mut self, idx: usize, timestep: usize) {
        let marker = timestep + 1;
        match self {
            Self::Dense(times) => {
                let slot = &mut times[idx];
                if (*slot as usize) < marker {
                    *slot = marker as u32;
                }
            }
            Self::Sparse(map) => {
                map.entry(idx)
                    .and_modify(|prev| *prev = (*prev).max(marker))
                    .or_insert(marker);
            }
        }
    }

    fn has_from(&self, idx: usize, timestep: usize) -> bool {
        match self {
            Self::Dense(times) => (times[idx] as usize) > timestep,
            Self::Sparse(map) => map.get(&idx).is_some_and(|&marker| marker > timestep),
        }
    }

    fn earliest_hold(&self, idx: usize) -> usize {
        match self {
            Self::Dense(times) => times[idx] as usize,
            Self::Sparse(map) => map.get(&idx).copied().unwrap_or(0),
        }
    }
}

const MAX_DENSE_DEPARTURE_BYTES: usize = 4 * 1024 * 1024;

struct ReservationTable {
    height: usize,
    cells: usize,
    dense_bytes: usize,
    // At time t each occupied cell either has a departure at t (including a
    // wait) or a hold starting at or before t. Never reserve padded waits.
    departures: Vec<Departures>,
    // The same departures and holds as lists, so the bitset search can apply
    // one timestep without scanning the tables.
    moves_at: Vec<Vec<(Point, Point)>>,
    holds: Vec<(usize, Point)>,
    held_from: HeldTable,
    last_departure: LastDeparture,
}

// The other end of a move is in a 3x3 neighborhood, so two bits per
// coordinate distinguish it exactly. Zero denotes an unoccupied cell.
fn neighbor_tag(p: Point) -> u8 {
    1 + (p.x as u8 & 3) + ((p.y as u8 & 3) << 2)
}

/// Destination tags for one timestep, keyed by the cell being left.
///
/// A single move needs no table. With multiple moves, a density of at least
/// one per 32 cells triggers `Dense` regardless of [`MAX_DENSE_DEPARTURE_BYTES`].
/// That budget applies only to early conversion at four moves on grids up
/// to 65,536 cells. Otherwise use a sorted `Small` list or a `Sparse` map
/// if the grid cell count exceeds `u32::MAX`.
enum Departures {
    Single(usize, u8),
    Small(Vec<(u32, u8)>),
    Sparse(BTreeMap<usize, u8>),
    Dense(Vec<u8>),
}

impl Departures {
    fn insert(&mut self, from: usize, to: u8, grid_cells: usize, dense_bytes: &mut usize) {
        let can_dense = grid_cells <= 65_536
            && dense_bytes.saturating_add(grid_cells) <= MAX_DENSE_DEPARTURE_BYTES;
        match self {
            Self::Single(cell, tag) => {
                if grid_cells <= 64 {
                    let mut tags = vec![0; grid_cells];
                    tags[*cell] = *tag;
                    tags[from] = to;
                    *dense_bytes = dense_bytes.saturating_add(grid_cells);
                    *self = Self::Dense(tags);
                } else if grid_cells <= u32::MAX as usize {
                    let c0 = *cell as u32;
                    let c1 = from as u32;
                    let entries = match c0.cmp(&c1) {
                        std::cmp::Ordering::Less => vec![(c0, *tag), (c1, to)],
                        std::cmp::Ordering::Greater => vec![(c1, to), (c0, *tag)],
                        std::cmp::Ordering::Equal => vec![(c0, to)],
                    };
                    *self = Self::Small(entries);
                } else {
                    *self = Self::Sparse(BTreeMap::from([(*cell, *tag), (from, to)]));
                }
            }
            Self::Dense(tags) => tags[from] = to,
            Self::Small(entries)
                if (can_dense && entries.len() + 1 >= 4)
                    || entries.len() + 1 >= grid_cells.div_ceil(32) =>
            {
                let mut dense = vec![0; grid_cells];
                for &(cell, tag) in entries.iter() {
                    dense[cell as usize] = tag;
                }
                dense[from] = to;
                *dense_bytes = dense_bytes.saturating_add(grid_cells);
                *self = Self::Dense(dense);
            }
            Self::Small(entries) => {
                let key = from as u32;
                match entries.binary_search_by_key(&key, |&(c, _)| c) {
                    Ok(idx) => entries[idx].1 = to,
                    Err(idx) => entries.insert(idx, (key, to)),
                }
            }
            Self::Sparse(moves) if moves.len() + 1 >= grid_cells.div_ceil(32) => {
                let mut tags = vec![0; grid_cells];
                for (&cell, &tag) in moves.iter() {
                    tags[cell] = tag;
                }
                tags[from] = to;
                *dense_bytes = dense_bytes.saturating_add(grid_cells);
                *self = Self::Dense(tags);
            }
            Self::Sparse(moves) => {
                moves.insert(from, to);
            }
        }
    }

    #[inline(always)]
    fn destination(&self, from: usize) -> u8 {
        match self {
            Self::Dense(tags) => tags[from],
            Self::Single(cell, tag) => {
                if *cell == from {
                    *tag
                } else {
                    0
                }
            }
            Self::Small(entries) => entries
                .binary_search_by_key(&(from as u32), |&(c, _)| c)
                .map_or(0, |idx| entries[idx].1),
            Self::Sparse(moves) => moves.get(&from).copied().unwrap_or_default(),
        }
    }
}

impl ReservationTable {
    fn new(height: usize, cells: usize, agent_count: usize) -> Self {
        // Both dense tables together use at most 4 KiB per agent, 512 KiB in all.
        let dense = agent_count > 1 && cells <= 65_536 && cells <= agent_count.saturating_mul(512);
        let (held_from, last_departure) = if dense {
            (
                HeldTable::Dense {
                    times: vec![u32::MAX; cells],
                    count: 0,
                },
                LastDeparture::Dense(vec![0; cells]),
            )
        } else {
            (
                HeldTable::Sparse(BTreeMap::new()),
                LastDeparture::Sparse(BTreeMap::new()),
            )
        };
        Self {
            height,
            cells,
            dense_bytes: 0,
            departures: Vec::new(),
            moves_at: Vec::new(),
            holds: Vec::new(),
            held_from,
            last_departure,
        }
    }

    // Column-major keys preserve Point order in one word. All probes are in bounds.
    #[inline(always)]
    fn index(&self, point: Point) -> usize {
        point.x * self.height + point.y
    }

    fn held_len(&self) -> usize {
        self.held_from.len()
    }

    fn is_held(&self, point: Point) -> bool {
        self.held_from.contains(self.index(point))
    }

    fn earliest_hold(&self, point: Point) -> usize {
        self.last_departure.earliest_hold(self.index(point))
    }

    fn reserve_path(&mut self, path: &[Point]) {
        let arrival = path.len() - 1;
        self.departures
            .reserve(arrival.saturating_sub(self.departures.len()));
        if self.moves_at.len() < arrival {
            self.moves_at.resize_with(arrival, Vec::new);
        }
        let mut prev_pt = path[0];
        let mut from = self.index(prev_pt);
        for (timestep, &point) in path[1..].iter().enumerate() {
            let to = neighbor_tag(point);
            self.moves_at[timestep].push((prev_pt, point));
            if let Some(moves) = self.departures.get_mut(timestep) {
                moves.insert(from, to, self.cells, &mut self.dense_bytes);
            } else {
                self.departures.push(Departures::Single(from, to));
            }
            self.last_departure.record(from, timestep);
            prev_pt = point;
            from = self.index(point);
        }
        self.holds.push((arrival, prev_pt));
        self.held_from.insert(from, arrival);
    }

    #[inline(always)]
    fn vertex_reserved_idx(&self, timestep: usize, idx: usize) -> bool {
        self.held_from.held_at_or_before(idx, timestep)
            || self
                .departures
                .get(timestep)
                .is_some_and(|moves| moves.destination(idx) != 0)
    }

    fn vertex_reserved(&self, timestep: usize, point: Point) -> bool {
        self.vertex_reserved_idx(timestep, self.index(point))
    }

    // Shared goals were rejected up front. Any remaining use of the goal
    // from this timestep onward would prevent a permanent hold there.
    #[inline(always)]
    fn has_departure_from(&self, timestep: usize, point: Point) -> bool {
        self.last_departure.has_from(self.index(point), timestep)
    }

    #[inline(always)]
    fn transition_allowed(&self, timestep: usize, from: Point, to: Point) -> bool {
        let to_idx = self.index(to);
        !self.vertex_reserved_idx(timestep + 1, to_idx)
            && self
                .departures
                .get(timestep)
                .is_none_or(|moves| moves.destination(to_idx) != neighbor_tag(from))
    }
}

// Keep timed BFS sibling order when choosing a distance-reducing move.
fn preferred_shortest_path(
    agent: &MapfAgent,
    reservations: &ReservationTable,
    distance: usize,
    mut waits: usize,
    step: impl Fn(Point, usize) -> Option<Point>,
) -> Option<Vec<Point>> {
    if reservations.has_departure_from(distance, agent.goal) {
        return None;
    }
    let mut path = Vec::with_capacity(distance + waits + 1);
    let mut point = agent.start;
    path.push(point);
    while point != agent.goal {
        let timestep = path.len() - 1;
        if let Some(next) = step(point, timestep) {
            point = next;
        } else if waits > 0 && reservations.transition_allowed(timestep, point, point) {
            waits -= 1;
        } else {
            return None;
        }
        path.push(point);
    }
    Some(path)
}

fn reconstruct_timed_path(states: &[SearchNode], mut index: usize, timestep: usize) -> Vec<Point> {
    let mut path = Vec::with_capacity(timestep + 1);
    while index != 0 {
        path.push(states[index].point);
        index = states[index].parent;
    }
    path.push(states[0].point);
    path.reverse();
    path
}

/// Pads to `max_timesteps + 1` positions (timestep 0 through horizon) by holding the goal.
fn pad_path_to_horizon(mut path: Vec<Point>, max_timesteps: usize) -> Vec<Point> {
    let target_len = max_timesteps + 1;
    let last = path
        .last()
        .copied()
        .expect("planned agent paths always include a start point");
    path.resize(target_len, last);
    path
}

fn manhattan_distance(from: Point, to: Point) -> usize {
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

fn validate_mapf_plan(problem: &MapfProblem, plan: &MapfPlan) -> MapfValidationReport {
    let mut conflicts = validate_problem(problem);
    let mut paths_by_agent = problem
        .agents
        .iter()
        .map(|agent| (agent.agent_id.as_str(), None))
        .collect::<BTreeMap<_, _>>();

    for agent_path in &plan.agent_paths {
        let Some(slot) = paths_by_agent.get_mut(agent_path.agent_id.as_str()) else {
            conflicts.push(MapfConflict::UnknownAgentPath {
                agent_id: agent_path.agent_id.clone(),
            });
            continue;
        };
        if slot.replace(agent_path).is_some() {
            conflicts.push(MapfConflict::DuplicateAgentPath {
                agent_id: agent_path.agent_id.clone(),
            });
        }
    }

    let mut metrics = MapfPlanMetrics {
        makespan: 0,
        sum_of_costs: 0,
    };
    for agent in &problem.agents {
        let Some(path) = paths_by_agent[agent.agent_id.as_str()] else {
            conflicts.push(MapfConflict::MissingAgentPath {
                agent_id: agent.agent_id.clone(),
            });
            continue;
        };

        let arrival = validate_agent_path(problem, agent, path, &mut conflicts);
        metrics.makespan = metrics.makespan.max(arrival);
        metrics.sum_of_costs += arrival;
    }

    // Only structurally valid paths are known to hold still after arrival.
    let settled_at = conflicts.is_empty().then_some(metrics.makespan);
    if plan.agent_paths.len() > 1
        && !settled_at.is_some_and(|end| proven_collision_free(&problem.grid, plan, end))
    {
        conflicts.extend(vertex_conflicts(plan, settled_at));
        conflicts.extend(edge_swap_conflicts(plan, settled_at));
    }

    let valid = conflicts.is_empty();
    MapfValidationReport {
        valid,
        conflicts,
        metrics,
    }
}

fn validate_problem(problem: &MapfProblem) -> Vec<MapfConflict> {
    let mut conflicts = Vec::new();
    for agent in &problem.agents {
        if !problem.grid.is_walkable(agent.start) {
            conflicts.push(MapfConflict::InvalidStart {
                agent_id: agent.agent_id.clone(),
                point: agent.start,
            });
        }
        if !problem.grid.is_walkable(agent.goal) {
            conflicts.push(MapfConflict::InvalidGoal {
                agent_id: agent.agent_id.clone(),
                point: agent.goal,
            });
        }
    }
    conflicts
}

// Metrics use the last timestep for paths that never reach the goal.
fn validate_agent_path(
    problem: &MapfProblem,
    agent: &MapfAgent,
    path: &MapfAgentPath,
    conflicts: &mut Vec<MapfConflict>,
) -> usize {
    let Some(first) = path.positions.first().copied() else {
        conflicts.push(MapfConflict::EmptyAgentPath {
            agent_id: agent.agent_id.clone(),
        });
        return 0;
    };

    if first != agent.start {
        conflicts.push(MapfConflict::StartMismatch {
            agent_id: agent.agent_id.clone(),
            expected: agent.start,
            actual: first,
        });
    }

    // Keep the arrival step, but skip repeated waits on an open goal. A
    // blocked or out-of-bounds goal still needs a report for every timestep.
    let mut positions = path.positions.as_slice();
    if problem.grid.is_walkable(agent.goal) {
        let hold_start = positions
            .iter()
            .rposition(|&point| point != agent.goal)
            .map_or(0, |index| index + 1);
        positions = &positions[..positions.len().min(hold_start + 1)];
    }

    let before_cells = conflicts.len();
    for (timestep, &point) in positions.iter().enumerate() {
        match problem.grid.cell(point) {
            Some(Cell::Open) => {}
            Some(Cell::Blocked) => conflicts.push(MapfConflict::BlockedCell {
                agent_id: agent.agent_id.clone(),
                timestep,
                point,
            }),
            None => conflicts.push(MapfConflict::OutOfBoundsCell {
                agent_id: agent.agent_id.clone(),
                timestep,
                point,
            }),
        }
    }

    // On open cells only a wait or a cardinal step is legal. If any cell
    // failed, report every transition touching it after the cell errors.
    let all_open = conflicts.len() == before_cells;
    for (transition_index, pair) in positions.windows(2).enumerate() {
        let legal = if all_open {
            manhattan_distance(pair[0], pair[1]) <= 1
        } else {
            problem.grid.segment_is_walkable(pair[0], pair[1])
        };
        if !legal {
            conflicts.push(MapfConflict::IllegalTransition {
                agent_id: agent.agent_id.clone(),
                timestep: transition_index + 1,
                from: pair[0],
                to: pair[1],
            });
        }
    }

    let Some(first_arrival) = positions.iter().position(|&point| point == agent.goal) else {
        conflicts.push(MapfConflict::GoalNotReached {
            agent_id: agent.agent_id.clone(),
            expected: agent.goal,
            actual: *path
                .positions
                .last()
                .expect("non-empty path should still have a last point"),
        });
        return path.positions.len() - 1;
    };

    if let Some((offset, &actual)) = positions[first_arrival + 1..]
        .iter()
        .enumerate()
        .find(|(_, point)| **point != agent.goal)
    {
        conflicts.push(MapfConflict::GoalDeparted {
            agent_id: agent.agent_id.clone(),
            timestep: first_arrival + 1 + offset,
            goal: agent.goal,
            actual,
        });
    }
    first_arrival
}

// A structurally valid path is nonempty, in bounds and holds its last cell.
// On a possible collision, let the reporting passes enumerate every conflict
// in their original order, including repeated collisions after arrival. `false`
// can also mean that the grid exceeds the scratch budget: 16 bytes per path and
// timestep, but at least 4 KiB and at most 256 KiB.
fn proven_collision_free(grid: &Grid, plan: &MapfPlan, end: usize) -> bool {
    let budget = plan
        .agent_paths
        .len()
        .saturating_mul(end.saturating_add(1))
        .saturating_mul(16)
        .clamp(4_096, 262_144);
    if grid.cell_count() > budget {
        return false;
    }
    let width = grid.width();
    let index = |p: Point| p.y * width + p.x;
    let mut arrivals = vec![0u8; grid.cell_count()];
    for t in 0..=end {
        for path in &plan.agent_paths {
            let last = path.positions.len() - 1;
            let from = path.positions[t.saturating_sub(1).min(last)];
            let to = path.positions[t.min(last)];
            let to_idx = index(to);
            // A previous move ended here, or traversed this edge in reverse.
            if arrivals[to_idx] != 0 || arrivals[index(from)] == neighbor_tag(to) {
                return false;
            }
            arrivals[to_idx] = neighbor_tag(from);
        }
        // Clear only the cells touched at this timestep instead of the whole grid.
        for path in &plan.agent_paths {
            let last = path.positions.len() - 1;
            arrivals[index(path.positions[t.min(last)])] = 0;
        }
    }
    true
}

fn vertex_conflicts(plan: &MapfPlan, settled_at: Option<usize>) -> Vec<MapfConflict> {
    let mut conflicts = Vec::new();
    let mut occupancy = Vec::with_capacity(plan.agent_paths.len());
    let horizon = plan
        .agent_paths
        .iter()
        .map(|path| path.positions.len())
        .max()
        .unwrap_or(0);

    for timestep in 0..horizon {
        occupancy.clear();
        for path in &plan.agent_paths {
            if let Some(point) = path_position_at_or_after(path, timestep) {
                occupancy.push((point, &path.agent_id));
            }
        }
        // Preserve report order by point, then agent id within each collision.
        occupancy.sort_unstable();
        for group in occupancy.chunk_by(|a, b| a.0 == b.0) {
            if group.len() > 1 {
                conflicts.push(MapfConflict::Vertex {
                    timestep,
                    point: group[0].0,
                    agent_ids: group.iter().map(|&(_, id)| id.clone()).collect(),
                });
            }
        }
        // A shared final cell still needs a conflict for each padded timestep.
        if Some(timestep) == settled_at && conflicts.is_empty() {
            break;
        }
    }
    conflicts
}

fn edge_swap_conflicts(plan: &MapfPlan, settled_at: Option<usize>) -> Vec<MapfConflict> {
    let mut conflicts = Vec::new();
    // Disjoint path bounds rule out a swap even for malformed moves.
    // With at most three agents there are no more pairs than paths to scan.
    let bounds = (plan.agent_paths.len() > 3).then(|| {
        let limit = settled_at.map_or(usize::MAX, |end| end + 1);
        plan.agent_paths
            .iter()
            .map(|path| {
                let mut min = Point::new(usize::MAX, usize::MAX);
                let mut max = Point::new(0, 0);
                for p in path.positions.iter().take(limit) {
                    min.x = min.x.min(p.x);
                    min.y = min.y.min(p.y);
                    max.x = max.x.max(p.x);
                    max.y = max.y.max(p.y);
                }
                (min, max)
            })
            .collect::<Vec<_>>()
    });
    for (left_index, left) in plan.agent_paths.iter().enumerate() {
        for (right_index, right) in plan.agent_paths.iter().enumerate().skip(left_index + 1) {
            if let Some(bounds) = &bounds {
                let (lo, hi) = bounds[left_index];
                let (min, max) = bounds[right_index];
                if hi.x < min.x || max.x < lo.x || hi.y < min.y || max.y < lo.y {
                    continue;
                }
            }
            // Holding the last cell can cause a vertex conflict, never a swap.
            let moves = left.positions.windows(2).zip(right.positions.windows(2));
            for (index, (a, b)) in moves.take(settled_at.unwrap_or(usize::MAX)).enumerate() {
                if a[0] == b[1] && a[1] == b[0] && a[0] != a[1] {
                    conflicts.push(MapfConflict::EdgeSwap {
                        timestep: index + 1,
                        from: a[0],
                        to: a[1],
                        agent_a: left.agent_id.clone(),
                        agent_b: right.agent_id.clone(),
                    });
                }
            }
        }
    }
    conflicts
}

fn path_position_at_or_after(path: &MapfAgentPath, timestep: usize) -> Option<Point> {
    path.positions
        .get(timestep)
        .copied()
        .or_else(|| path.positions.last().copied())
}

impl<'de> Deserialize<'de> for MapfObjective {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "makespan" => Ok(Self::Makespan),
            "sum-of-costs" => Ok(Self::SumOfCosts),
            _ => Err(serde::de::Error::custom(format!(
                "unsupported MAPF objective '{value}'"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertex_conflicts_include_short_paths_holding_their_goals_in_sorted_order() {
        let left = Point::new(0, 0);
        let right = Point::new(1, 0);
        let problem = MapfProblem {
            problem_id: "held-goals".into(),
            grid: Grid::new(2, 1).unwrap(),
            agents: vec![
                MapfAgent::new("z", right, right),
                MapfAgent::new("b", left, left),
                MapfAgent::new("y", right, right),
                MapfAgent::new("a", left, left),
            ],
            objective: MapfObjective::Makespan,
        };
        let plan = MapfPlan::new(vec![
            MapfAgentPath::new("z", vec![right]),
            MapfAgentPath::new("b", vec![left]),
            MapfAgentPath::new("y", vec![right, right]),
            MapfAgentPath::new("a", vec![left]),
        ]);
        let collision = |timestep, point, ids: [&str; 2]| MapfConflict::Vertex {
            timestep,
            point,
            agent_ids: ids.map(String::from).into(),
        };
        assert_eq!(
            problem.validate_plan(&plan).conflicts,
            [
                collision(0, left, ["a", "b"]),
                collision(0, right, ["y", "z"]),
                collision(1, left, ["a", "b"]),
                collision(1, right, ["y", "z"]),
            ]
        );
    }

    #[test]
    fn validation_reports_extreme_cells_and_both_illegal_transitions() {
        let left = Point::new(0, 0);
        let right = Point::new(1, 0);
        let transition = |timestep, from, to| MapfConflict::IllegalTransition {
            agent_id: "a".into(),
            timestep,
            from,
            to,
        };
        for (start, goal) in [(left, right), (right, left)] {
            let problem = MapfProblem {
                problem_id: "extreme-cell".into(),
                grid: Grid::new(2, 1).unwrap(),
                agents: vec![MapfAgent::new("a", start, goal)],
                objective: MapfObjective::Makespan,
            };
            // On 64-bit targets the high bit alone casts to i64::MIN.
            // Even unsigned differences can overflow when added together.
            let high_bit = 1usize << (usize::BITS - 1);
            for point in [
                Point::new(high_bit, 0),
                Point::new(0, high_bit),
                Point::new(usize::MAX, usize::MAX),
            ] {
                let plan = MapfPlan::new(vec![MapfAgentPath::new("a", vec![start, point, goal])]);
                let report = problem.validate_plan(&plan);
                assert!(!report.valid);
                assert_eq!(
                    report.conflicts,
                    [
                        MapfConflict::OutOfBoundsCell {
                            agent_id: "a".into(),
                            timestep: 1,
                            point,
                        },
                        transition(1, start, point),
                        transition(2, point, goal),
                    ]
                );
            }
        }
    }

    #[test]
    fn validation_reports_a_swap_on_the_last_move_across_a_cell_tag_boundary() {
        let left = Point::new(3, 4);
        let right = Point::new(4, 4);
        let above = Point::new(3, 0);
        let beside = Point::new(0, 4);
        let problem = MapfProblem {
            problem_id: "late-swap".into(),
            grid: Grid::new(5, 5).unwrap(),
            agents: vec![
                MapfAgent::new("a", left, right),
                MapfAgent::new("b", right, left),
                MapfAgent::new("c", above, above),
                MapfAgent::new("d", beside, beside),
            ],
            objective: MapfObjective::Makespan,
        };
        let plan = MapfPlan::new(vec![
            MapfAgentPath::new("c", vec![above]),
            MapfAgentPath::new("b", vec![right, right, left]),
            MapfAgentPath::new("d", vec![beside]),
            MapfAgentPath::new("a", vec![left, left, right]),
        ]);
        assert_eq!(
            problem.validate_plan(&plan).conflicts,
            [MapfConflict::EdgeSwap {
                timestep: 2,
                from: right,
                to: left,
                agent_a: "b".into(),
                agent_b: "a".into(),
            }]
        );
    }

    #[test]
    fn starter_planner_breaks_ties_by_point_and_reconsiders_dead_ends() {
        let start = Point::new(0, 0);
        let goal = Point::new(2, 2);
        let mut problem = MapfProblem {
            problem_id: "tied-routes".into(),
            grid: Grid::new(3, 3).unwrap(),
            agents: vec![MapfAgent::new("alpha", start, goal)],
            objective: MapfObjective::Makespan,
        };
        let planner = MapfStarterPlanner::new(4);
        let result = planner.plan(&problem);
        assert_eq!(
            result.solved_plan().unwrap().agent_paths[0].positions,
            [
                start,
                Point::new(0, 1),
                Point::new(0, 2),
                Point::new(1, 2),
                goal
            ]
        );

        for cell in [Point::new(0, 2), Point::new(1, 1)] {
            problem.grid.set_cell(cell, Cell::Blocked).unwrap();
        }
        let result = planner.plan(&problem);
        assert_eq!(
            result.solved_plan().unwrap().agent_paths[0].positions,
            [
                start,
                Point::new(1, 0),
                Point::new(2, 0),
                Point::new(2, 1),
                goal
            ]
        );
    }

    #[test]
    fn starter_planner_prefers_late_turns_on_equal_length_detours() {
        let mut grid = Grid::new(24, 20).unwrap();
        grid.set_cell(Point::new(10, 9), Cell::Blocked).unwrap();
        let start = Point::new(7, 9);
        let goal = Point::new(16, 9);
        let problem = MapfProblem {
            problem_id: "tied-detours".into(),
            grid,
            agents: vec![MapfAgent::new("alpha", start, goal)],
            objective: MapfObjective::Makespan,
        };
        assert!(!MapfStarterPlanner::new(10).plan(&problem).is_solved());
        let result = MapfStarterPlanner::new(11).plan(&problem);
        assert_eq!(
            result.solved_plan().unwrap().agent_paths[0].positions,
            [
                start,
                Point::new(8, 9),
                Point::new(9, 9),
                Point::new(9, 8),
                Point::new(10, 8),
                Point::new(11, 8),
                Point::new(11, 9),
                Point::new(12, 9),
                Point::new(13, 9),
                Point::new(14, 9),
                Point::new(15, 9),
                goal
            ]
        );
    }

    #[test]
    fn two_waits_win_a_tie_but_a_third_loses_to_a_detour() {
        let p = Point::new;
        let mut problem = MapfProblem {
            problem_id: "crossing-lines".into(),
            grid: Grid::new(9, 6).unwrap(),
            agents: vec![
                MapfAgent::new("a", p(0, 2), p(5, 2)),
                MapfAgent::new("b", p(6, 3), p(0, 3)),
                MapfAgent::new("last", p(2, 0), p(2, 5)),
            ],
            objective: MapfObjective::Makespan,
        };
        assert!(!MapfStarterPlanner::new(6).plan(&problem).is_solved());
        let result = MapfStarterPlanner::new(7).plan(&problem);
        assert_eq!(
            result.solved_plan().unwrap().agent_paths[2].positions,
            [
                p(2, 0),
                p(2, 1),
                p(2, 1),
                p(2, 2),
                p(2, 2),
                p(2, 3),
                p(2, 4),
                p(2, 5)
            ]
        );

        problem
            .agents
            .insert(2, MapfAgent::new("c", p(8, 4), p(1, 4)));
        let result = MapfStarterPlanner::new(8).plan(&problem);
        let positions = &result.solved_plan().unwrap().agent_paths[3].positions;
        assert_eq!(positions[2], p(1, 1));
        assert_eq!(positions[7], p(2, 5));
    }

    #[test]
    fn held_shortcut_can_require_a_longer_detour_within_the_horizon() {
        let p = Point::new;
        let mut grid = Grid::new(8, 8).unwrap();
        for y in [0, 2, 4, 5, 6, 7] {
            grid.set_cell(p(3, y), Cell::Blocked).unwrap();
        }
        let problem = MapfProblem {
            problem_id: "held-shortcut".into(),
            grid,
            agents: vec![
                MapfAgent::new("first", p(2, 3), p(3, 3)),
                MapfAgent::new("second", p(1, 3), p(6, 3)),
            ],
            objective: MapfObjective::Makespan,
        };
        let failed = MapfStarterPlanner::new(8).plan(&problem);
        assert_eq!(failed.partial_plan().unwrap().agent_paths.len(), 1);
        let result = MapfStarterPlanner::new(9).plan(&problem);
        let positions = &result.solved_plan().unwrap().agent_paths[1].positions;
        assert_eq!(positions[4], p(3, 1));
        assert_eq!(positions[9], p(6, 3));
    }

    #[test]
    fn later_agents_still_avoid_the_first_reserved_edge() {
        let left = Point::new(3, 3);
        let right = Point::new(4, 3);
        // Two and three moves suffice for dense storage at heights 8 and 9.
        // At height 13 the same moves stay in the sorted list.
        for height in [8, 9, 13] {
            let problem = MapfProblem {
                problem_id: "reserved-swap".into(),
                grid: Grid::new(8, height).unwrap(),
                agents: vec![
                    MapfAgent::new("a", left, right),
                    MapfAgent::new("b", Point::new(5, 6), Point::new(6, 6)),
                    MapfAgent::new("c", Point::new(2, 7), Point::new(1, 7)),
                    MapfAgent::new("d", right, left),
                ],
                objective: MapfObjective::Makespan,
            };
            let result = MapfStarterPlanner::new(3).plan(&problem);
            assert_eq!(
                result.solved_plan().unwrap().agent_paths[3].positions,
                [right, Point::new(4, 2), Point::new(3, 2), left]
            );
        }
    }

    #[test]
    fn starter_planner_reports_explicit_bounded_failure() {
        let problem = MapfProblem {
            problem_id: "starter-bounded-failure".to_string(),
            grid: Grid::new(3, 1).expect("grid dimensions are valid"),
            agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
            objective: MapfObjective::SumOfCosts,
        };

        let result = MapfStarterPlanner::new(1).plan(&problem);
        assert!(!result.is_solved());
        assert!(result.solved_plan().is_none());
        assert!(
            result
                .partial_plan()
                .expect("failed result carries partial plan")
                .agent_paths
                .is_empty()
        );
        match result.outcome {
            MapfStarterPlannerOutcome::Failed {
                reason:
                    MapfStarterPlannerFailure::NoPathWithinHorizon {
                        agent_id,
                        max_timesteps,
                    },
                partial_plan,
            } => {
                assert_eq!(agent_id, "alpha");
                assert_eq!(max_timesteps, 1);
                assert!(partial_plan.agent_paths.is_empty());
            }
            other => panic!("expected bounded no-path failure, got {other:?}"),
        }
    }

    #[test]
    fn shared_goal_fails_even_when_the_second_agent_can_arrive_first() {
        let goal = Point::new(2, 0);
        let problem = MapfProblem {
            problem_id: "shared-goal".into(),
            grid: Grid::new(4, 1).unwrap(),
            agents: vec![
                MapfAgent::new("alpha", Point::new(0, 0), goal),
                MapfAgent::new("bravo", Point::new(3, 0), goal),
            ],
            objective: MapfObjective::Makespan,
        };
        let result = MapfStarterPlanner::new(3).plan(&problem);
        assert_eq!(result.partial_plan().unwrap().agent_paths.len(), 1);
        assert!(matches!(
            result.outcome,
            MapfStarterPlannerOutcome::Failed {
                reason: MapfStarterPlannerFailure::NoPathWithinHorizon { .. },
                ..
            }
        ));
    }

    #[test]
    fn starter_planner_reports_invalid_start_for_blocked_start_cell() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        grid.set_cell(Point::new(0, 0), Cell::Blocked)
            .expect("grid edit should succeed");
        let problem = MapfProblem {
            problem_id: "starter-invalid-start".to_string(),
            grid,
            agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
            objective: MapfObjective::SumOfCosts,
        };

        match MapfStarterPlanner::new(64).plan(&problem).outcome {
            MapfStarterPlannerOutcome::Failed {
                reason: MapfStarterPlannerFailure::InvalidStart { agent_id, point },
                ..
            } => {
                assert_eq!(agent_id, "alpha");
                assert_eq!(point, Point::new(0, 0));
            }
            other => panic!("expected invalid-start failure, got {other:?}"),
        }
    }

    #[test]
    fn starter_planner_reports_invalid_goal_for_blocked_goal_cell() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        grid.set_cell(Point::new(2, 0), Cell::Blocked)
            .expect("grid edit should succeed");
        let problem = MapfProblem {
            problem_id: "starter-invalid-goal".to_string(),
            grid,
            agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
            objective: MapfObjective::SumOfCosts,
        };

        match MapfStarterPlanner::new(64).plan(&problem).outcome {
            MapfStarterPlannerOutcome::Failed {
                reason: MapfStarterPlannerFailure::InvalidGoal { agent_id, point },
                ..
            } => {
                assert_eq!(agent_id, "alpha");
                assert_eq!(point, Point::new(2, 0));
            }
            other => panic!("expected invalid-goal failure, got {other:?}"),
        }
    }

    #[test]
    fn starter_planner_saturates_unbounded_horizon() {
        let planner = MapfStarterPlanner::new(usize::MAX);
        assert_eq!(planner.max_timesteps(), MapfStarterPlanner::MAX_TIMESTEPS);

        let problem = MapfProblem {
            problem_id: "starter-unbounded-horizon".to_string(),
            grid: Grid::new(5, 5).expect("grid dimensions are valid"),
            agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(4, 4))],
            objective: MapfObjective::SumOfCosts,
        };

        assert!(planner.plan(&problem).is_solved());
    }
}
