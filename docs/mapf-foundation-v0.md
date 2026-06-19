# MAPF Foundation v0

`condor::mapf` defines the first solver-independent multi-agent pathfinding
foundation for static 4-way grids.

## Rust surface

Use:

- `condor::MapfAgent`
- `condor::MapfProblem`
- `condor::MapfPlan`
- `condor::MapfConflict`
- `condor::MapfObjective`
- `condor::MapfPlanMetrics`
- `condor::MapfValidationReport`
- `condor::MapfFixturePack`
- `condor::load_mapf_fixture_pack()`
- `condor::MapfStarterPlanner`
- `condor::MapfStarterPlannerResult`
- `condor::MapfStarterPlannerOutcome`
- `condor::MapfStarterPlannerFailure`

The fixture pack lives at `fixtures/mapf_fixture_pack_v0.toml` and contains
Condor-owned starter cases only. Fixture `slice` values are `foundation` for
validator cases and `planner` for starter-planner-owned cases.

## Evidence roles

The shipped fixtures have two distinct jobs:

- validation rows exercise the solver-independent model, plan validator,
  conflict detection, and objective metrics for every declared fixture. They
  are not planner wins by themselves.
- `planner-owned` rows are bounded cases for `MapfStarterPlanner`, the
  deterministic fixed-order reservation-table baseline. The first planner
  fixture requires a wait before entering a reserved vertex.

The capture report keeps these roles separate so downstream evidence can cite
the validation substrate without implying complete MAPF solver coverage.

## Starter planner

`MapfStarterPlanner` is a deterministic fixed-order reservation-table starter
baseline. It plans agents in `MapfProblem::agents` order, reserves occupied
vertices and directed edge transitions from earlier agents, permits waits and
4-way cardinal moves, and stops at an explicit finite horizon.

The planner returns an explicit failed outcome when no bounded plan is found.
Solved outcomes carry a normal `MapfPlan` plus the `MapfValidationReport`
returned by the foundation validator. Use `solved_plan()` for solved outcomes
and `partial_plan()` for failed outcomes; `plan()` remains available as a
compatibility accessor for either payload. The baseline is intended as a
conservative starter planner, not a complete, optimal, or benchmark-comparable
MAPF solver.

## Assumptions

- Agents move on a static `Grid`.
- A timestep transition may wait in the same cell or move one 4-way cardinal
  cell.
- Vertex conflicts report multiple agents occupying one point at the same
  timestep.
- Edge-swap conflicts report two agents traversing the same edge in opposite
  directions during the same timestep transition.
- Validation reports blocked cells, out-of-bounds cells, illegal transitions,
  invalid starts, invalid goals, paths that never reach the declared goal, and
  paths that depart the goal after first arrival.
- The starter planner owns only bounded fixed-order baseline behavior. It does
  not backtrack over earlier agents, prove optimality, import third-party
  benchmark corpora, or model lifelong assignment/local avoidance.

## Objective semantics

`makespan` is the maximum first-arrival timestep across agents. If an agent
never reaches its goal, that agent contributes its last occupied timestep.

`sum_of_costs` counts each agent's moves and waits before first arrival. It
excludes trailing waits after first arrival while the agent remains at the
goal.

## Capture report

```sh
cargo run --example capture_mapf_report
```

The example prints JSON with separate row sets for validation fixtures and
starter-planner runs. Validation fixture rows carry `evidence_role:
validation-only` with fixture id, agent count, grid size, validity, conflict
summaries, makespan, sum of costs, and provenance. Planner run rows carry
`evidence_role: planner-owned` with solved status, validation status when
solved, bounded failure labels, and objective metrics when available. The same
report labels the available planner as the fixed-order reservation table
starter baseline with its bounded horizon and non-goal caveat.

## Non-goals

This foundation does not implement CBS, ICBS, ECBS, optimal MAPF planning,
lifelong assignment, local avoidance, or third-party MAPF benchmark import. It
does not claim official Moving AI MAPF benchmark parity.
