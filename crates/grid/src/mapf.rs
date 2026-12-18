//! Collision-aware multi-agent pathfinding model, validator, and starter planner.
//!
//! Each cardinal step or wait takes one timestep, regardless of grid traversal
//! costs. [`MapfProblem::validate_plan`] checks path structure, shared vertices
//! and edge swaps. [`MapfStarterPlanner`] reserves paths in fixed agent order;
//! it guarantees neither optimality nor a solution for every solvable problem.
//! Use [`crate::flow_field`] for independent routes to a shared goal.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::{Cell, Grid, Point};

/// One MAPF agent with a static start cell and a static goal cell.
///
/// Plans must occupy `start` at timestep 0, reach `goal`, then wait in place through the
/// planner horizon. Identity strings are opaque keys used in conflict reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfAgent {
    /// Stable agent identity used in plans and conflict reports.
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
    /// Minimize the last agent arrival time.
    Makespan,
    /// Minimize the sum of individual first-arrival times.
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
    /// Paths are matched by agent ID. For collision checks, shorter nonempty
    /// paths hold their last cell through the longest supplied path. A shared
    /// final cell therefore conflicts at every overlapping timestep.
    #[must_use]
    pub fn validate_plan(&self, plan: &MapfPlan) -> MapfValidationReport {
        validate_mapf_plan(self, plan)
    }
}

/// Deterministic, bounded MAPF planner with fixed agent priorities.
///
/// # Contract
///
/// - Each call starts with empty reservations. The planner processes agents
///   in problem order and never reroutes an earlier agent.
/// - Search is bounded by the inclusive [`Self::max_timesteps`] horizon.
/// - Successful agent paths are padded to `max_timesteps + 1` positions
///   (wait-in-place after first arrival).
/// - Failure at any agent yields [`MapfStarterPlannerOutcome::Failed`] with a
///   partial plan for already-planned agents only.
/// - If final validation fails, [`MapfStarterPlannerFailure::UnvalidatedPlan`]
///   carries the report and the failed result retains all agent paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapfStarterPlanner {
    max_timesteps: usize,
}

impl MapfStarterPlanner {
    /// Hard ceiling applied when constructing the planner (prevents runaway horizons).
    pub const MAX_TIMESTEPS: usize = 1 << 20;

    /// Creates a bounded starter planner with an inclusive maximum timestep.
    ///
    /// Values above [`Self::MAX_TIMESTEPS`] are clamped.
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
    /// Direct routes and optional wall detours use the same move order as
    /// the time-indexed breadth-first search: among siblings, favor smaller
    /// Manhattan distance to the goal, then [`Point`] order.
    #[must_use]
    pub fn plan(&self, problem: &MapfProblem) -> MapfStarterPlannerResult {
        let mut reservations = ReservationTable {
            height: problem.grid.height(),
            cells: problem.grid.cell_count(),
            departures: Vec::new(),
            held_from: BTreeMap::new(),
        };
        let mut planned_paths = Vec::with_capacity(problem.agents.len());

        for (index, agent) in problem.agents.iter().enumerate() {
            let path = match self.plan_agent_path(problem, agent, &reservations) {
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
        // Even an earlier arrival cannot hold a shared goal through the horizon.
        let distance = manhattan_distance(agent.start, agent.goal);
        if distance > self.max_timesteps
            || reservations
                .held_from
                .contains_key(&reservations.index(agent.goal))
        {
            return Err(no_path());
        }
        let grid = &problem.grid;
        // Only two directions can reduce Manhattan distance. In Point order
        // a step left beats the vertical step, which beats a step right.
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
        // Check for a legal exit before allocating either search.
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
        let slot = |p: Point| (p.y - top) * width + (p.x - left);
        // Tiny searches cost less than building a distance field. Cap the
        // optional field at 4 MiB even on maps with a very large horizon.
        let mut hops = Vec::new();
        // In an open rectangle static distances would reproduce the same
        // greedy moves. Go straight to the timed search in that case.
        if (64..=1 << 20).contains(&(width * height))
            && !ys.all(|y| xs.clone().all(|x| grid.is_walkable(Point::new(x, y))))
        {
            // Ignore reservations to lower-bound the remaining time around walls.
            // At start discovery, any still-unseen cell on a feasible route
            // is at least as far from the goal as the start.
            hops = vec![u32::MAX; width * height];
            hops[slot(agent.goal)] = 0;
            // A wave from a corner in an open rectangle spans its short side.
            let mut frontier = Vec::with_capacity(width.min(height));
            let mut next = Vec::with_capacity(width.min(height));
            frontier.push(agent.goal);
            let mut distance = 0;
            while hops[slot(agent.start)] == u32::MAX {
                if frontier.is_empty() {
                    return Err(no_path());
                }
                distance += 1;
                next.clear();
                for &point in &frontier {
                    grid.for_each_neighbor4(point, |neighbor, _| {
                        if hops[slot(neighbor)] == u32::MAX
                            && manhattan_distance(agent.start, neighbor) + distance
                                <= self.max_timesteps
                        {
                            hops[slot(neighbor)] = distance as u32;
                            next.push(neighbor);
                        }
                    });
                }
                std::mem::swap(&mut frontier, &mut next);
            }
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
        let lower_bound = hops.get(slot(agent.start)).copied().unwrap_or_default();
        // Each breadth-first layer is one timestep. Append the next layer in
        // move order and keep earlier entries as stable parent links.
        let mut states = vec![SearchNode {
            point: agent.start,
            parent: 0,
        }];
        let mut seen = vec![false; width * height];
        // First allow a sidestep or one wait per earlier agent. This is
        // only an estimate: retry with the full horizon if it is too short.
        let estimate = distance.max(lower_bound as usize) + reservations.held_from.len().max(2);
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
                        return Ok(reconstruct_timed_path(&states, index, timestep));
                    }
                    if timestep == deadline {
                        continue;
                    }

                    let remaining = deadline - timestep - 1;
                    let begin = states.len();
                    let mut enqueue = |next| {
                        if !seen[slot(next)]
                            && (lower_bound as usize <= remaining
                                || hops[slot(next)] as usize <= remaining)
                            && manhattan_distance(next, agent.goal) <= remaining
                            && reservations.transition_allowed(timestep, point, next)
                        {
                            seen[slot(next)] = true;
                            states.push(SearchNode {
                                point: next,
                                parent: index,
                            });
                        }
                    };
                    enqueue(point); // Wait in place.
                    grid.for_each_neighbor4(point, |next, _| enqueue(next));
                    // Sort only siblings so earlier parents retain priority.
                    states[begin..].sort_unstable_by_key(|node| {
                        (manhattan_distance(node.point, agent.goal), node.point)
                    });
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

    /// Returns the solved plan only when the planner outcome is solved.
    #[must_use]
    pub const fn solved_plan(&self) -> Option<&MapfPlan> {
        match &self.outcome {
            MapfStarterPlannerOutcome::Solved { plan, .. } => Some(plan),
            MapfStarterPlannerOutcome::Failed { .. } => None,
        }
    }

    /// Returns the partial plan only when the planner outcome is failed.
    #[must_use]
    pub const fn partial_plan(&self) -> Option<&MapfPlan> {
        match &self.outcome {
            MapfStarterPlannerOutcome::Solved { .. } => None,
            MapfStarterPlannerOutcome::Failed { partial_plan, .. } => Some(partial_plan),
        }
    }

    /// Returns any plan payload carried by the result.
    ///
    /// Use [`Self::solved_plan`] or [`Self::partial_plan`] when the outcome
    /// distinction matters.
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

/// Explicit solved or failed starter-planner outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapfStarterPlannerOutcome {
    /// Fully planned agents with a validation report that reported no conflicts.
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

/// Explicit bounded-failure reason for the starter planner.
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
    /// All agents planned, but re-validation found conflicts.
    UnvalidatedPlan { validation: MapfValidationReport },
}

/// Time-indexed path for one agent (`positions[t]` is the cell at timestep `t`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfAgentPath {
    /// Must match a problem agent id.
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
    /// One path per planned agent (order is not significant for validation).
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
    /// Plan path references an unknown agent id.
    UnknownAgentPath { agent_id: String },
    /// More than one path for the same agent id.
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
    /// Consecutive positions are not a legal 4-way step or wait.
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
    /// Two or more agents occupy the same cell at the same timestep.
    Vertex {
        timestep: usize,
        point: Point,
        agent_ids: Vec<String>,
    },
    /// Two agents swap edges between consecutive timesteps.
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
/// last timestep. Missing and empty paths contribute zero.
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

struct SearchNode {
    point: Point,
    parent: usize,
}

struct ReservationTable {
    height: usize,
    cells: usize,
    // At time t each occupied cell either has a departure at t (including a
    // wait) or a hold starting at or before t. Never reserve padded waits.
    departures: Vec<Departures>,
    held_from: BTreeMap<usize, usize>,
}

// The other end of a move is in a 3x3 neighborhood, so two bits per
// coordinate distinguish it exactly. Zero denotes an unoccupied cell.
fn neighbor_tag(p: Point) -> u8 {
    1 + (p.x as u8 & 3) + ((p.y as u8 & 3) << 2)
}

enum Departures {
    Single(usize, u8),
    Sparse(BTreeMap<usize, u8>),
    Dense(Vec<u8>),
}

impl Departures {
    fn insert(&mut self, from: usize, to: u8, cells: usize) {
        // Convert only populated timesteps, at most 32 bytes per move.
        match self {
            Self::Single(cell, tag) => {
                if cells <= 64 {
                    let mut tags = vec![0; cells];
                    tags[*cell] = *tag;
                    tags[from] = to;
                    *self = Self::Dense(tags);
                } else {
                    *self = Self::Sparse(BTreeMap::from([(*cell, *tag), (from, to)]));
                }
            }
            Self::Dense(tags) => tags[from] = to,
            Self::Sparse(moves) if moves.len() + 1 >= cells.div_ceil(32) => {
                let mut tags = vec![0; cells];
                for (&cell, &tag) in moves.iter() {
                    tags[cell] = tag;
                }
                tags[from] = to;
                *self = Self::Dense(tags);
            }
            Self::Sparse(moves) => {
                moves.insert(from, to);
            }
        }
    }

    fn destination(&self, from: usize) -> u8 {
        match self {
            Self::Single(cell, tag) => {
                if *cell == from {
                    *tag
                } else {
                    0
                }
            }
            Self::Dense(tags) => tags[from],
            Self::Sparse(moves) => moves.get(&from).copied().unwrap_or_default(),
        }
    }
}

impl ReservationTable {
    // Column-major keys preserve Point order in one word. All probes are in bounds.
    fn index(&self, point: Point) -> usize {
        point.x * self.height + point.y
    }

    fn reserve_path(&mut self, path: &[Point]) {
        let arrival = path.len() - 1;
        self.departures
            .reserve(arrival.saturating_sub(self.departures.len()));
        let mut from = self.index(path[0]);
        for (timestep, &point) in path[1..].iter().enumerate() {
            let to = neighbor_tag(point);
            if let Some(moves) = self.departures.get_mut(timestep) {
                moves.insert(from, to, self.cells);
            } else {
                self.departures.push(Departures::Single(from, to));
            }
            from = self.index(point);
        }
        self.held_from.insert(from, arrival);
    }

    fn vertex_reserved(&self, timestep: usize, point: Point) -> bool {
        let point = self.index(point);
        self.held_from.get(&point).is_some_and(|&t| t <= timestep)
            || self
                .departures
                .get(timestep)
                .is_some_and(|moves| moves.destination(point) != 0)
    }

    // Shared goals were rejected up front. Any remaining use of the goal
    // from this timestep onward would prevent a permanent hold there.
    fn has_departure_from(&self, timestep: usize, point: Point) -> bool {
        let point = self.index(point);
        self.departures
            .iter()
            .skip(timestep)
            .any(|moves| moves.destination(point) != 0)
    }

    fn transition_allowed(&self, timestep: usize, from: Point, to: Point) -> bool {
        !self.vertex_reserved(timestep + 1, to)
            && self
                .departures
                .get(timestep)
                .is_none_or(|moves| moves.destination(self.index(to)) != neighbor_tag(from))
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
// in their original order, including repeated collisions after arrival.
fn proven_collision_free(grid: &Grid, plan: &MapfPlan, end: usize) -> bool {
    // Cap both scratch space and clearing work at 64 bytes per path.
    if grid.cell_count() > plan.agent_paths.len().saturating_mul(64) {
        return false;
    }
    let index = |p: Point| p.y * grid.width() + p.x;
    let mut arrivals = vec![0; grid.cell_count()];
    for t in 0..=end {
        arrivals.fill(0);
        for path in &plan.agent_paths {
            let last = path.positions.len() - 1;
            let from = path.positions[t.saturating_sub(1).min(last)];
            let to = path.positions[t.min(last)];
            // A previous move ended here, or traversed this edge in reverse.
            if arrivals[index(to)] != 0 || arrivals[index(from)] == neighbor_tag(to) {
                return false;
            }
            arrivals[index(to)] = neighbor_tag(from);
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
        // At height 13 the same moves stay sparse.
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
